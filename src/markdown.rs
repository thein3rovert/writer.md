use crate::error::{Result, WriterError};
use clap::ValueEnum;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct Frontmatter {
    pub title: Option<String>,
    pub doc_type: Option<String>,
    pub project: Option<String>,
    pub feature: Option<String>,
    pub status: Option<String>,
    pub created: Option<String>,
    pub updated: Option<String>,
    pub tags: Vec<String>,
    #[serde(skip_serializing)]
    pub raw_fields: BTreeMap<String, String>,
    /// 1-based line number where the markdown body begins (after closing `---`).
    #[serde(skip_serializing)]
    pub body_start_line: usize,
    #[serde(skip_serializing)]
    pub has_frontmatter: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct HeadingEntry {
    pub level: u8,
    pub text: String,
    pub start_line: usize,
    pub end_line: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SectionSlice {
    pub heading: String,
    pub level: u8,
    pub start_line: usize,
    pub end_line: usize,
    pub content: String,
}

pub const QUESTIONS_INDEX_START: &str = "<!-- WRITER:QUESTIONS-INDEX START -->";
pub const QUESTIONS_INDEX_END: &str = "<!-- WRITER:QUESTIONS-INDEX END -->";

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord, Default, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum QuestionPriority {
    High,
    #[default]
    Low,
}

impl QuestionPriority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Low => "low",
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct OpenQuestion {
    pub text: String,
    pub priority: QuestionPriority,
    pub line: usize,
    pub source: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionFormat {
    Callout,
    Details,
    LegacyChecklist,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct QuestionItem {
    pub text: String,
    pub priority: QuestionPriority,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
    pub line: usize,
    #[serde(skip_serializing)]
    pub end_line: usize,
    #[serde(skip_serializing)]
    pub format: QuestionFormat,
    pub source: String,
    pub feature: Option<String>,
    pub resolved: bool,
}

pub fn parse_frontmatter(markdown: &str) -> Frontmatter {
    let lines: Vec<&str> = markdown.lines().collect();
    if lines.first().map(|l| l.trim()) != Some("---") {
        return Frontmatter {
            body_start_line: 1,
            has_frontmatter: false,
            ..Frontmatter::default()
        };
    }

    let Some(close_idx) = lines.iter().enumerate().skip(1).find_map(|(idx, line)| {
        if line.trim() == "---" {
            Some(idx)
        } else {
            None
        }
    }) else {
        return Frontmatter {
            body_start_line: 1,
            has_frontmatter: false,
            ..Frontmatter::default()
        };
    };

    let mut fm = Frontmatter {
        body_start_line: close_idx + 2,
        has_frontmatter: true,
        ..Frontmatter::default()
    };

    let mut in_tags_list = false;
    for line in &lines[1..close_idx] {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        if in_tags_list {
            if let Some(item) = trimmed.strip_prefix("- ") {
                let tag = strip_yaml_quotes(item.trim());
                if !tag.is_empty() {
                    fm.tags.push(tag);
                }
                continue;
            }
            if !line.starts_with(' ') && !line.starts_with('\t') {
                in_tags_list = false;
            }
        }

        if let Some((key_raw, val_raw)) = line.split_once(':') {
            let key = key_raw.trim();
            let val = val_raw.trim();
            in_tags_list = false;

            if key == "tags" {
                if val.is_empty() {
                    in_tags_list = true;
                } else if val.starts_with('[') && val.ends_with(']') {
                    let inner = &val[1..val.len() - 1];
                    for part in inner.split(',') {
                        let tag = strip_yaml_quotes(part.trim());
                        if !tag.is_empty() {
                            fm.tags.push(tag);
                        }
                    }
                } else {
                    let tag = strip_yaml_quotes(val);
                    if !tag.is_empty() {
                        fm.tags.push(tag);
                    }
                }
                fm.raw_fields.insert(key.to_string(), val.to_string());
                continue;
            }

            let cleaned = strip_yaml_quotes(val);
            fm.raw_fields.insert(key.to_string(), cleaned.clone());
            match key {
                "title" => fm.title = Some(cleaned),
                "type" => fm.doc_type = Some(cleaned),
                "project" => fm.project = Some(cleaned),
                "feature" => fm.feature = Some(cleaned),
                "status" => fm.status = Some(cleaned),
                "created" => fm.created = Some(cleaned),
                "updated" => fm.updated = Some(cleaned),
                _ => {}
            }
        }
    }

    fm
}

fn strip_yaml_quotes(s: &str) -> String {
    if s.len() >= 2
        && ((s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')))
    {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

pub fn extract_outline(markdown: &str) -> Vec<HeadingEntry> {
    let lines: Vec<&str> = markdown.lines().collect();
    if lines.is_empty() {
        return Vec::new();
    }

    let fm = parse_frontmatter(markdown);
    let start_idx = fm.body_start_line.saturating_sub(1);

    let mut raw_headings: Vec<(u8, String, usize)> = Vec::new();
    let mut fence_char: Option<char> = None;
    let mut fence_len: usize = 0;

    for (idx, line) in lines.iter().enumerate().skip(start_idx) {
        let trimmed = line.trim_start();
        if let Some((ch, len)) = detect_fence_marker(trimmed) {
            match fence_char {
                None => {
                    fence_char = Some(ch);
                    fence_len = len;
                }
                Some(open_ch) if open_ch == ch && len >= fence_len => {
                    fence_char = None;
                    fence_len = 0;
                }
                _ => {}
            }
            continue;
        }

        if fence_char.is_some() {
            continue;
        }

        if let Some((level, text)) = parse_atx_heading(trimmed) {
            raw_headings.push((level, text, idx + 1));
        }
    }

    let total_lines = lines.len();
    let mut entries = Vec::with_capacity(raw_headings.len());
    for (i, (level, text, start_line)) in raw_headings.iter().enumerate() {
        let end_line = raw_headings
            .iter()
            .skip(i + 1)
            .find(|(next_level, _, _)| *next_level <= *level)
            .map(|(_, _, next_start)| next_start.saturating_sub(1))
            .unwrap_or(total_lines);

        entries.push(HeadingEntry {
            level: *level,
            text: text.clone(),
            start_line: *start_line,
            end_line: end_line.max(*start_line),
        });
    }

    entries
}

pub fn extract_section(markdown: &str, query: &str, path: &Path) -> Result<SectionSlice> {
    let trimmed_query = query.trim().trim_start_matches('#').trim();
    let query_lower = trimmed_query.to_ascii_lowercase();
    let outline = extract_outline(markdown);

    let exact_matches: Vec<&HeadingEntry> = outline
        .iter()
        .filter(|h| h.text.to_ascii_lowercase() == query_lower)
        .collect();

    let chosen = if exact_matches.len() == 1 {
        exact_matches[0]
    } else if exact_matches.len() > 1 {
        let joined = exact_matches
            .iter()
            .map(|h| format!("{} (L{})", h.text, h.start_line))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(WriterError::AmbiguousSection {
            query: trimmed_query.to_string(),
            path: path.to_path_buf(),
            matches: joined,
        });
    } else {
        // Fallback: match heading category prefix before `|` (e.g. "Overview" -> "Overview | ...")
        let prefix_matches: Vec<&HeadingEntry> = outline
            .iter()
            .filter(|h| {
                h.text
                    .split_once('|')
                    .map(|(cat, _)| cat.trim().to_ascii_lowercase() == query_lower)
                    .unwrap_or(false)
            })
            .collect();

        if prefix_matches.len() == 1 {
            prefix_matches[0]
        } else if prefix_matches.len() > 1 {
            let joined = prefix_matches
                .iter()
                .map(|h| format!("{} (L{})", h.text, h.start_line))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(WriterError::AmbiguousSection {
                query: trimmed_query.to_string(),
                path: path.to_path_buf(),
                matches: joined,
            });
        } else {
            return Err(WriterError::MissingSection {
                section: trimmed_query.to_string(),
                path: path.to_path_buf(),
            });
        }
    };

    let lines: Vec<&str> = markdown.lines().collect();
    let slice_lines = &lines[chosen.start_line - 1..chosen.end_line];
    let mut content = slice_lines.join("\n").trim_end().to_string();
    content.push('\n');

    Ok(SectionSlice {
        heading: chosen.text.clone(),
        level: chosen.level,
        start_line: chosen.start_line,
        end_line: chosen.end_line,
        content,
    })
}

pub fn extract_questions(
    markdown: &str,
    source_label: &str,
    feature: Option<&str>,
) -> Vec<QuestionItem> {
    let lines: Vec<&str> = markdown.lines().collect();
    let outline = extract_outline(markdown);
    let mut results = Vec::new();

    for heading in outline {
        if heading.level != 2 {
            continue;
        }
        let lower = heading.text.to_ascii_lowercase();
        if !lower.contains("question") {
            continue;
        }

        let mut active_fence: Option<(char, usize)> = None;
        let mut in_synced_index = false;
        let mut idx = heading.start_line;
        let limit = heading.end_line.min(lines.len());

        while idx < limit {
            let trimmed = lines[idx].trim_start();
            let trimmed_both = trimmed.trim_end();
            if in_synced_index {
                if trimmed_both == QUESTIONS_INDEX_END {
                    in_synced_index = false;
                }
                idx += 1;
                continue;
            }
            if trimmed_both == QUESTIONS_INDEX_START {
                in_synced_index = true;
                idx += 1;
                continue;
            }
            if let Some((fence_char, fence_len)) = active_fence {
                if let Some((c, len)) = detect_fence_marker(trimmed)
                    && c == fence_char
                    && len >= fence_len
                    && trimmed[len..].trim().is_empty()
                {
                    active_fence = None;
                }
                idx += 1;
                continue;
            }
            if let Some(marker) = detect_fence_marker(trimmed) {
                active_fence = Some(marker);
                idx += 1;
                continue;
            }

            // 1. Native collapsible `> [!question]-` / `> [!question]+` callout question block
            if let Some(after_gt) = trimmed.strip_prefix('>') {
                let header_trim = after_gt.trim_start();
                let header_lower = header_trim.to_ascii_lowercase();
                if header_lower.starts_with("[!question]-")
                    || header_lower.starts_with("[!question]+")
                {
                    let mut end_idx = idx;
                    while end_idx + 1 < limit && lines[end_idx + 1].trim_start().starts_with('>') {
                        end_idx += 1;
                    }
                    if let Some(item) =
                        parse_callout_question(&lines, idx, end_idx, source_label, feature)
                    {
                        results.push(item);
                    }
                    idx = end_idx + 1;
                    continue;
                }
            }

            // 2. Collapsible `<details><summary>[ ]|[x] [high|low] ...</summary>...</details>` question block
            let trimmed_lower = trimmed.to_ascii_lowercase();
            if (trimmed_lower.starts_with("<details>") || trimmed_lower.starts_with("<details "))
                && let Some(close_idx) = find_closing_details(&lines, idx, limit)
            {
                if let Some(item) =
                    parse_details_question(&lines, idx, close_idx, source_label, feature)
                {
                    results.push(item);
                }
                idx = close_idx + 1;
                continue;
            }

            // 3. Legacy `- [ ]` / `- [x]` checklist question item
            let parsed = trimmed
                .strip_prefix("- [ ] ")
                .or_else(|| trimmed.strip_prefix("* [ ] "))
                .map(|rest| (false, rest))
                .or_else(|| {
                    trimmed
                        .strip_prefix("- [x] ")
                        .or_else(|| trimmed.strip_prefix("- [X] "))
                        .or_else(|| trimmed.strip_prefix("* [x] "))
                        .or_else(|| trimmed.strip_prefix("* [X] "))
                        .map(|rest| (true, rest))
                });

            if let Some((resolved, rest)) = parsed {
                let (priority, cleaned) = parse_priority_prefix(rest.trim());
                let (text, answer) = if resolved {
                    split_legacy_resolved(cleaned)
                } else {
                    (cleaned, None)
                };
                if !text.is_empty() {
                    results.push(QuestionItem {
                        text: text.to_string(),
                        priority,
                        reason: None,
                        answer: answer.map(ToOwned::to_owned),
                        line: idx + 1,
                        end_line: idx + 1,
                        format: QuestionFormat::LegacyChecklist,
                        source: source_label.to_string(),
                        feature: feature.map(ToOwned::to_owned),
                        resolved,
                    });
                }
            }

            idx += 1;
        }
    }

    results
}

fn parse_callout_question(
    lines: &[&str],
    start_idx: usize,
    end_idx: usize,
    source_label: &str,
    feature: Option<&str>,
) -> Option<QuestionItem> {
    let header_raw = lines[start_idx].trim_start().strip_prefix('>')?.trim_start();
    // Strip `[!question]-` or `[!question]+` (12 ASCII bytes)
    let mut rest = header_raw.get(12..)?.trim();
    if rest.is_empty() {
        return None;
    }

    let mut resolved = false;
    let mut priority = QuestionPriority::Low;

    // Accept status (`[resolved]` / `[x]` / `[ ]`) and priority (`[high]` / `[low]`) in any order,
    // with or without inline code backticks.
    for _ in 0..2 {
        if let Some((is_res, after)) = strip_callout_status_prefix(rest) {
            if is_res {
                resolved = true;
            }
            rest = after;
            continue;
        }
        let (p, after) = parse_priority_prefix(rest);
        if after.len() < rest.len() {
            priority = p;
            rest = after;
            continue;
        }
        break;
    }

    let mut text = rest.trim();
    if resolved {
        text = strip_resolved_suffix(text);
    }
    if text.is_empty() {
        return None;
    }

    let mut reason = None;
    let mut answer = None;

    for line in lines.iter().take(end_idx + 1).skip(start_idx + 1) {
        let trimmed = line
            .trim_start()
            .strip_prefix('>')
            .unwrap_or(line)
            .trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if reason.is_none()
            && let Some(val) = strip_bold_field(trimmed, &lower, "**why:**")
        {
            reason = Some(val.to_string());
        } else if answer.is_none()
            && lower.starts_with("**answer")
            && let Some(colon_end) = trimmed.find(":**")
        {
            let val = trimmed[colon_end + 3..].trim();
            if !val.is_empty() {
                answer = Some(val.to_string());
            }
        }
    }

    Some(QuestionItem {
        text: text.to_string(),
        priority,
        reason,
        answer,
        line: start_idx + 1,
        end_line: end_idx + 1,
        format: QuestionFormat::Callout,
        source: source_label.to_string(),
        feature: feature.map(ToOwned::to_owned),
        resolved,
    })
}

fn strip_callout_status_prefix(input: &str) -> Option<(bool, &str)> {
    let trimmed = input.trim_start();
    let lower = trimmed.to_ascii_lowercase();
    for (prefix, is_resolved) in [
        ("`[resolved]`", true),
        ("[resolved]", true),
        ("`[x]`", true),
        ("[x]", true),
        ("`[ ]`", false),
        ("[ ]", false),
    ] {
        if lower.starts_with(prefix) {
            let after = &trimmed[prefix.len()..];
            if after.is_empty() || after.starts_with(char::is_whitespace) {
                return Some((is_resolved, after.trim_start()));
            }
        }
    }
    None
}

fn find_closing_details(lines: &[&str], start_idx: usize, limit: usize) -> Option<usize> {
    (start_idx..limit).find(|&i| lines[i].to_ascii_lowercase().contains("</details>"))
}

fn parse_details_question(
    lines: &[&str],
    start_idx: usize,
    close_idx: usize,
    source_label: &str,
    feature: Option<&str>,
) -> Option<QuestionItem> {
    let mut summary_line_idx = None;
    let mut summary_inner = None;

    for (i, line) in lines.iter().enumerate().take(close_idx + 1).skip(start_idx) {
        let lower = line.to_ascii_lowercase();
        if let Some(open_pos) = lower.find("<summary>") {
            let after_open = open_pos + "<summary>".len();
            if let Some(close_rel) = lower[after_open..].find("</summary>") {
                summary_line_idx = Some(i);
                summary_inner = Some(line[after_open..after_open + close_rel].trim());
                break;
            }
        }
    }

    let summary_idx = summary_line_idx?;
    let inner = summary_inner?;

    let (resolved, rest) = if let Some(r) = inner.strip_prefix("[ ]") {
        (false, r.trim_start())
    } else if let Some(r) = inner
        .strip_prefix("[x]")
        .or_else(|| inner.strip_prefix("[X]"))
    {
        (true, r.trim_start())
    } else {
        // Not a question `<details>` block (e.g. a regular collapsible example)
        return None;
    };

    let (priority, mut text) = parse_priority_prefix(rest);
    if resolved {
        text = strip_resolved_suffix(text);
    }
    if text.is_empty() {
        return None;
    }

    let mut reason = None;
    let mut answer = None;

    for line in lines.iter().take(close_idx).skip(summary_idx + 1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if reason.is_none()
            && let Some(val) = strip_bold_field(trimmed, &lower, "**why:**")
        {
            reason = Some(val.to_string());
        } else if answer.is_none()
            && lower.starts_with("**answer")
            && let Some(colon_end) = trimmed.find(":**")
        {
            let val = trimmed[colon_end + 3..].trim();
            if !val.is_empty() {
                answer = Some(val.to_string());
            }
        }
    }

    Some(QuestionItem {
        text: text.to_string(),
        priority,
        reason,
        answer,
        line: summary_idx + 1,
        end_line: close_idx + 1,
        format: QuestionFormat::Details,
        source: source_label.to_string(),
        feature: feature.map(ToOwned::to_owned),
        resolved,
    })
}

fn strip_bold_field<'a>(trimmed: &'a str, lower: &str, prefix_lower: &str) -> Option<&'a str> {
    if lower.starts_with(prefix_lower) {
        let val = trimmed[prefix_lower.len()..].trim();
        if !val.is_empty() {
            return Some(val);
        }
    }
    None
}

fn parse_priority_prefix(input: &str) -> (QuestionPriority, &str) {
    let trimmed = input.trim_start();
    let lower = trimmed.to_ascii_lowercase();
    for (prefix, prio) in [
        ("`[high]`", QuestionPriority::High),
        ("[high]", QuestionPriority::High),
        ("`[low]`", QuestionPriority::Low),
        ("[low]", QuestionPriority::Low),
    ] {
        if lower.starts_with(prefix) {
            let after = &trimmed[prefix.len()..];
            if after.is_empty() || after.starts_with(char::is_whitespace) {
                return (prio, after.trim());
            }
        }
    }
    (QuestionPriority::Low, trimmed)
}

fn strip_resolved_suffix(text: &str) -> &str {
    let trimmed = text.trim();
    if let Some(idx) = trimmed.rfind("(Resolved ")
        && trimmed.ends_with(')')
    {
        return trimmed[..idx].trim_end();
    }
    trimmed
}

fn split_legacy_resolved(text: &str) -> (&str, Option<&str>) {
    if let Some((q, tail)) = text.split_once(" — Resolved (")
        && let Some((_, ans)) = tail.split_once("): ")
    {
        let ans_trimmed = ans.trim();
        return (
            q.trim(),
            if ans_trimmed.is_empty() {
                None
            } else {
                Some(ans_trimmed)
            },
        );
    }
    (text, None)
}

pub fn extract_open_questions(markdown: &str, source_label: &str) -> Vec<OpenQuestion> {
    extract_questions(markdown, source_label, None)
        .into_iter()
        .filter(|q| !q.resolved)
        .map(|q| OpenQuestion {
            text: q.text,
            priority: q.priority,
            line: q.line,
            source: q.source,
        })
        .collect()
}

pub fn detect_fence_marker(trimmed_line: &str) -> Option<(char, usize)> {
    let first = trimmed_line.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let count = trimmed_line.chars().take_while(|&c| c == first).count();
    if count >= 3 {
        Some((first, count))
    } else {
        None
    }
}

pub fn parse_atx_heading(trimmed_line: &str) -> Option<(u8, String)> {
    let hashes = trimmed_line.chars().take_while(|&c| c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &trimmed_line[hashes..];
    if !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    let text = rest.trim().trim_end_matches('#').trim();
    if text.is_empty() {
        return None;
    }
    Some((hashes as u8, text.to_string()))
}

pub fn update_frontmatter_field(markdown: &str, key: &str, new_value: &str) -> String {
    let mut lines: Vec<String> = markdown.lines().map(ToOwned::to_owned).collect();
    if lines.first().map(|l| l.trim()) != Some("---") {
        return markdown.to_string();
    }

    let Some(close_idx) = lines.iter().enumerate().skip(1).find_map(|(idx, line)| {
        if line.trim() == "---" {
            Some(idx)
        } else {
            None
        }
    }) else {
        return markdown.to_string();
    };

    let prefix = format!("{key}:");
    let mut replaced = false;
    for line in &mut lines[1..close_idx] {
        if line.starts_with(&prefix) {
            *line = format!("{key}: {new_value}");
            replaced = true;
            break;
        }
    }

    if !replaced {
        lines.insert(close_idx, format!("{key}: {new_value}"));
    }

    let mut out = lines.join("\n");
    if markdown.ends_with('\n') || !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_frontmatter_and_ignores_code_fence_headings() {
        let md = "\
---
title: Demo — Overview
type: feature-overview
project: demo
feature: auth
status: in-progress
created: 2026-12-05
updated: 2026-12-06
tags:
  - feature
  - auth
---

# Demo — Overview

## Overview | Purpose & Scope

Some intro text.

```bash
# Not a markdown heading
## Also not a heading
```

## Usage | How It Works

More text.
";
        let fm = parse_frontmatter(md);
        assert!(fm.has_frontmatter);
        assert_eq!(fm.title.as_deref(), Some("Demo — Overview"));
        assert_eq!(fm.doc_type.as_deref(), Some("feature-overview"));
        assert_eq!(fm.feature.as_deref(), Some("auth"));
        assert_eq!(fm.tags, vec!["feature", "auth"]);

        let outline = extract_outline(md);
        assert_eq!(outline.len(), 3);
        assert_eq!(outline[0].text, "Demo — Overview");
        assert_eq!(outline[1].text, "Overview | Purpose & Scope");
        assert_eq!(outline[2].text, "Usage | How It Works");

        let slice = extract_section(md, "Usage", Path::new("overview.md")).unwrap();
        assert_eq!(slice.heading, "Usage | How It Works");
        assert!(slice.content.contains("More text."));
    }

    #[test]
    fn extracts_unchecked_open_questions() {
        let md = "\
## Questions | Open Questions

- [ ] Should tokens rotate every 15 minutes?
- [x] Resolved question
- [ ] How should offline retries behave?

## Decisions | Recorded Choices

- [ ] Not in questions section
";
        let questions = extract_open_questions(md, "03-decisions.md");
        assert_eq!(questions.len(), 2);
        assert_eq!(questions[0].text, "Should tokens rotate every 15 minutes?");
        assert_eq!(questions[1].text, "How should offline retries behave?");
    }

    #[test]
    fn extracts_open_and_resolved_questions_skipping_code_fences() {
        let md = "\
## Decisions | Choices & Open Questions

- [ ] Open one?
- [x] Closed one — Resolved (2026-12-07): Done.
- [X] Closed uppercase?

```markdown
- [ ] Fake checklist inside code fence
```
";
        let items = extract_questions(
            md,
            "features/01-auth/implementation.md",
            Some("01-auth"),
        );
        assert_eq!(items.len(), 3);
        assert!(!items[0].resolved);
        assert_eq!(items[0].feature.as_deref(), Some("01-auth"));
        assert!(items[1].resolved);
        assert!(items[2].resolved);
    }

    #[test]
    fn extracts_collapsible_details_questions_with_priority_reason_and_answer() {
        let md = "\
## Decisions | Choices & Open Questions

<details>
<summary>[ ] [high] What is the production ZTP server IP?</summary>

**Why:** DHCP option 67 and firewall rules need it.

</details>

<details>
<summary>[x] [low] Should metrics use port 9100? (Resolved 2026-12-15)</summary>

**Why:** Keep Prometheus scraping predictable.

**Answer (2026-12-15):** Use 9100 on localhost only.

</details>

<details>
<summary>Not a question example</summary>

Regular collapsible example block.

</details>

- [ ] [high] Legacy high-priority checklist question?
- [ ] Legacy default-priority question?
";
        let items = extract_questions(
            md,
            "features/01-ztp/implementation.md",
            Some("01-ztp"),
        );
        assert_eq!(items.len(), 4);

        assert!(!items[0].resolved);
        assert_eq!(items[0].format, QuestionFormat::Details);
        assert_eq!(items[0].priority, QuestionPriority::High);
        assert_eq!(items[0].text, "What is the production ZTP server IP?");
        assert_eq!(
            items[0].reason.as_deref(),
            Some("DHCP option 67 and firewall rules need it.")
        );
        assert_eq!(items[0].answer, None);

        assert!(items[1].resolved);
        assert_eq!(items[1].format, QuestionFormat::Details);
        assert_eq!(items[1].priority, QuestionPriority::Low);
        assert_eq!(items[1].text, "Should metrics use port 9100?");
        assert_eq!(
            items[1].reason.as_deref(),
            Some("Keep Prometheus scraping predictable.")
        );
        assert_eq!(
            items[1].answer.as_deref(),
            Some("Use 9100 on localhost only.")
        );

        assert_eq!(items[2].format, QuestionFormat::LegacyChecklist);
        assert_eq!(items[2].priority, QuestionPriority::High);
        assert_eq!(items[2].text, "Legacy high-priority checklist question?");

        assert_eq!(items[3].format, QuestionFormat::LegacyChecklist);
        assert_eq!(items[3].priority, QuestionPriority::Low);
        assert_eq!(items[3].text, "Legacy default-priority question?");
    }

    #[test]
    fn extracts_collapsible_question_callouts_with_priority_reason_and_answer() {
        let md = "\
## Decisions | Choices & Open Questions

> [!question]- `[high]` What is the production ZTP server IP?
> **Why:** DHCP option 67 and firewall rules need it.

> [!question]- `[resolved]` `[low]` Should metrics use port 9100? (Resolved 2026-12-15)
> **Why:** Keep Prometheus scraping predictable.
>
> **Answer (2026-12-15):** Use 9100 on localhost only.
";
        let items = extract_questions(
            md,
            "features/01-ztp/implementation.md",
            Some("01-ztp"),
        );
        assert_eq!(items.len(), 2);

        assert!(!items[0].resolved);
        assert_eq!(items[0].format, QuestionFormat::Callout);
        assert_eq!(items[0].priority, QuestionPriority::High);
        assert_eq!(items[0].text, "What is the production ZTP server IP?");
        assert_eq!(
            items[0].reason.as_deref(),
            Some("DHCP option 67 and firewall rules need it.")
        );
        assert_eq!(items[0].answer, None);

        assert!(items[1].resolved);
        assert_eq!(items[1].format, QuestionFormat::Callout);
        assert_eq!(items[1].priority, QuestionPriority::Low);
        assert_eq!(items[1].text, "Should metrics use port 9100?");
        assert_eq!(
            items[1].reason.as_deref(),
            Some("Keep Prometheus scraping predictable.")
        );
        assert_eq!(
            items[1].answer.as_deref(),
            Some("Use 9100 on localhost only.")
        );
    }

    #[test]
    fn extract_questions_skips_synced_index_block_to_prevent_double_counting() {
        let md = "\
## Questions | Open Questions

<details>
<summary>[ ] [high] Project-wide question?</summary>

</details>

<!-- WRITER:QUESTIONS-INDEX START -->
### Feature Questions | Synced Index

<details>
<summary>[ ] [high] Feature question mirrored here? (01-auth)</summary>

**Source:** [[features/01-auth/implementation|01-auth]] (L42)

</details>
<!-- WRITER:QUESTIONS-INDEX END -->
";
        let items = extract_questions(md, "03-decisions.md", None);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].text, "Project-wide question?");
    }
}
