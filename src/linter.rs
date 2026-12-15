use crate::markdown::{QuestionFormat, extract_questions, parse_frontmatter};
use crate::schema::{DocStatus, DocType};
use chrono::NaiveDate;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    Error,
    Warn,
    Off,
}

impl Severity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Off => "off",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExampleCollapseMode {
    /// Example callouts must be collapsed by default (`[!example]-`).
    Collapsed,
    /// Example callouts must be collapsible (`[!example]-` or `[!example]+`).
    Any,
}

impl ExampleCollapseMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Collapsed => "collapsed",
            Self::Any => "any",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExampleStyle {
    /// Accept fenced code blocks, collapsible `[!example]-` callouts, or standard `<details><summary>` blocks.
    Any,
    /// Require fenced code blocks or collapsible `[!example]-` callouts (do not count `<details>`).
    Callout,
    /// Require fenced code blocks or universal `<details><summary>` blocks (do not count callouts).
    Details,
}

impl ExampleStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::Callout => "callout",
            Self::Details => "details",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct LintConfig {
    pub frontmatter_schema: Severity,
    pub required_sections: Severity,
    pub heading_format: Severity,
    pub callout_types: Severity,
    pub collapsible_examples: Severity,
    pub prose_first: Severity,
    pub require_examples: Severity,
    pub diagram_context: Severity,
    pub bullet_hygiene: Severity,
    #[serde(alias = "angle_placeholders")]
    pub raw_angle_placeholders: Severity,
    pub decision_structure: Severity,
    pub question_structure: Severity,
    pub questions_index_sync: Severity,
    pub paragraph_length: Severity,
    pub section_length: Severity,

    pub approved_callouts: Vec<String>,
    pub example_collapse_mode: ExampleCollapseMode,
    pub example_style: ExampleStyle,
    pub diagram_languages: Vec<String>,
    pub max_bullets_per_list: usize,
    pub max_bullet_nesting: usize,
    pub max_words_per_bullet: usize,
    pub min_paragraph_sentences: usize,
    pub max_paragraph_sentences: usize,
    pub max_section_words: usize,
}

impl Default for LintConfig {
    fn default() -> Self {
        Self {
            frontmatter_schema: Severity::Error,
            required_sections: Severity::Error,
            heading_format: Severity::Error,
            callout_types: Severity::Error,
            collapsible_examples: Severity::Error,
            prose_first: Severity::Error,
            require_examples: Severity::Error,
            diagram_context: Severity::Error,
            bullet_hygiene: Severity::Error,
            raw_angle_placeholders: Severity::Error,
            decision_structure: Severity::Error,
            question_structure: Severity::Error,
            questions_index_sync: Severity::Error,
            paragraph_length: Severity::Warn,
            section_length: Severity::Warn,
            approved_callouts: vec![
                "tip".to_string(),
                "note".to_string(),
                "warning".to_string(),
                "important".to_string(),
                "example".to_string(),
                "question".to_string(),
            ],
            example_collapse_mode: ExampleCollapseMode::Collapsed,
            example_style: ExampleStyle::Any,
            diagram_languages: vec![
                "mermaid".to_string(),
                "d2".to_string(),
                "dot".to_string(),
                "graphviz".to_string(),
                "plantuml".to_string(),
                "ascii".to_string(),
                "diagram".to_string(),
            ],
            max_bullets_per_list: 6,
            max_bullet_nesting: 2,
            max_words_per_bullet: 25,
            min_paragraph_sentences: 2,
            max_paragraph_sentences: 5,
            max_section_words: 400,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LintRuleOverrides {
    pub frontmatter_schema: Option<Severity>,
    pub required_sections: Option<Severity>,
    pub heading_format: Option<Severity>,
    pub callout_types: Option<Severity>,
    pub collapsible_examples: Option<Severity>,
    pub prose_first: Option<Severity>,
    pub require_examples: Option<Severity>,
    pub diagram_context: Option<Severity>,
    pub bullet_hygiene: Option<Severity>,
    #[serde(alias = "angle_placeholders")]
    pub raw_angle_placeholders: Option<Severity>,
    pub decision_structure: Option<Severity>,
    pub question_structure: Option<Severity>,
    pub questions_index_sync: Option<Severity>,
    pub paragraph_length: Option<Severity>,
    pub section_length: Option<Severity>,

    pub approved_callouts: Option<Vec<String>>,
    pub example_collapse_mode: Option<ExampleCollapseMode>,
    pub example_style: Option<ExampleStyle>,
    pub diagram_languages: Option<Vec<String>>,
    pub max_bullets_per_list: Option<usize>,
    pub max_bullet_nesting: Option<usize>,
    pub max_words_per_bullet: Option<usize>,
    pub min_paragraph_sentences: Option<usize>,
    pub max_paragraph_sentences: Option<usize>,
    pub max_section_words: Option<usize>,
}

impl LintConfig {
    pub fn apply_overrides(&mut self, overrides: &LintRuleOverrides) {
        if let Some(v) = overrides.frontmatter_schema {
            self.frontmatter_schema = v;
        }
        if let Some(v) = overrides.required_sections {
            self.required_sections = v;
        }
        if let Some(v) = overrides.heading_format {
            self.heading_format = v;
        }
        if let Some(v) = overrides.callout_types {
            self.callout_types = v;
        }
        if let Some(v) = overrides.collapsible_examples {
            self.collapsible_examples = v;
        }
        if let Some(v) = overrides.prose_first {
            self.prose_first = v;
        }
        if let Some(v) = overrides.require_examples {
            self.require_examples = v;
        }
        if let Some(v) = overrides.diagram_context {
            self.diagram_context = v;
        }
        if let Some(v) = overrides.bullet_hygiene {
            self.bullet_hygiene = v;
        }
        if let Some(v) = overrides.raw_angle_placeholders {
            self.raw_angle_placeholders = v;
        }
        if let Some(v) = overrides.decision_structure {
            self.decision_structure = v;
        }
        if let Some(v) = overrides.question_structure {
            self.question_structure = v;
        }
        if let Some(v) = overrides.questions_index_sync {
            self.questions_index_sync = v;
        }
        if let Some(v) = overrides.paragraph_length {
            self.paragraph_length = v;
        }
        if let Some(v) = overrides.section_length {
            self.section_length = v;
        }
        if let Some(ref v) = overrides.approved_callouts {
            self.approved_callouts = v.clone();
        }
        if let Some(v) = overrides.example_collapse_mode {
            self.example_collapse_mode = v;
        }
        if let Some(v) = overrides.example_style {
            self.example_style = v;
        }
        if let Some(ref v) = overrides.diagram_languages {
            self.diagram_languages = v.clone();
        }
        if let Some(v) = overrides.max_bullets_per_list {
            self.max_bullets_per_list = v;
        }
        if let Some(v) = overrides.max_bullet_nesting {
            self.max_bullet_nesting = v;
        }
        if let Some(v) = overrides.max_words_per_bullet {
            self.max_words_per_bullet = v;
        }
        if let Some(v) = overrides.min_paragraph_sentences {
            self.min_paragraph_sentences = v;
        }
        if let Some(v) = overrides.max_paragraph_sentences {
            self.max_paragraph_sentences = v;
        }
        if let Some(v) = overrides.max_section_words {
            self.max_section_words = v;
        }
    }

    pub fn validate(&self) -> std::result::Result<(), String> {
        if self.max_bullets_per_list == 0 {
            return Err("`max_bullets_per_list` must be at least 1".to_string());
        }
        if self.max_bullet_nesting == 0 {
            return Err("`max_bullet_nesting` must be at least 1".to_string());
        }
        if self.max_words_per_bullet == 0 {
            return Err("`max_words_per_bullet` must be at least 1".to_string());
        }
        if self.min_paragraph_sentences == 0 {
            return Err("`min_paragraph_sentences` must be at least 1".to_string());
        }
        if self.min_paragraph_sentences > self.max_paragraph_sentences {
            return Err(format!(
                "`min_paragraph_sentences` ({}) cannot exceed `max_paragraph_sentences` ({})",
                self.min_paragraph_sentences, self.max_paragraph_sentences
            ));
        }
        if self.max_section_words == 0 {
            return Err("`max_section_words` must be at least 1".to_string());
        }
        if self.approved_callouts.is_empty() {
            return Err("`approved_callouts` must contain at least one callout type".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Diagnostic {
    pub file: String,
    pub line: usize,
    pub rule: String,
    pub severity: Severity,
    pub message: String,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LintReport {
    pub file: String,
    pub diagnostics: Vec<Diagnostic>,
    pub error_count: usize,
    pub warning_count: usize,
}

impl LintReport {
    pub fn has_blocking_errors(&self, strict: bool) -> bool {
        self.error_count > 0 || (strict && self.warning_count > 0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DecisionField {
    Context,
    Decision,
    TradeOffs,
}

#[derive(Debug, Clone)]
enum SectionBlock {
    SubHeading {
        heading: String,
        line: usize,
    },
    Paragraph {
        text: String,
        raw_text_for_sentences: String,
        starts_with_bold_label: Option<String>,
        is_structured_label: bool,
        decision_field: Option<DecisionField>,
        line: usize,
    },
    BlockQuote {
        callout_kind: Option<String>,
        word_count: usize,
    },
    CodeBlock {
        language: Option<String>,
        line: usize,
    },
    CollapsibleDetails,
    List {
        line: usize,
        word_count: usize,
    },
    Other,
}

#[derive(Debug, Clone)]
struct SectionGroup {
    heading: String,
    line: usize,
    blocks: Vec<SectionBlock>,
}

#[derive(Debug)]
struct ActiveList {
    start_line: usize,
    depth: usize,
    item_count: usize,
    task_item_count: usize,
    section_category: String,
}

#[derive(Debug)]
struct ActiveItem {
    start_line: usize,
    own_text: String,
    section_category: String,
    is_task_item: bool,
}

pub fn lint_markdown(file: &str, markdown: &str, config: &LintConfig) -> LintReport {
    let mut diagnostics = Vec::new();
    let fm = parse_frontmatter(markdown);

    let parsed_doc_type = check_frontmatter(file, &fm, config, &mut diagnostics);

    // Slice body after frontmatter so pulldown-cmark parses only Markdown content
    // while keeping accurate 1-based line offsets relative to the full document.
    let (body_slice, line_offset) = split_body_after_frontmatter(markdown, fm.body_start_line);
    let line_starts = compute_line_starts(body_slice);

    let options = Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS;
    let parser = Parser::new_ext(body_slice, options).into_offset_iter();

    let mut sections: Vec<SectionGroup> = Vec::new();
    let mut all_headings: Vec<(u8, String, usize)> = Vec::new();

    // AST traversal state
    let mut heading_state: Option<(u8, usize, String)> = None;
    let mut blockquote_depth: usize = 0;
    let mut blockquote_start_line: usize = 0;
    let mut blockquote_text = String::new();

    let mut list_stack: Vec<ActiveList> = Vec::new();
    let mut item_stack: Vec<ActiveItem> = Vec::new();
    let mut top_list_words: usize = 0;
    let mut top_list_line: usize = 0;

    let mut para_active = false;
    let mut para_line: usize = 0;
    let mut para_text = String::new();
    let mut para_sentence_text = String::new();
    let mut para_strong_depth: usize = 0;
    let mut para_leading_strong = String::new();
    let mut para_seen_non_strong_text = false;

    let mut in_code_block = false;
    let mut code_block_lang: Option<String> = None;
    let mut code_block_line: usize = 0;
    let mut details_depth: usize = 0;

    let current_section_category = |sections: &[SectionGroup]| -> String {
        sections
            .last()
            .map(|s| heading_category(&s.heading))
            .unwrap_or_default()
    };

    for (event, range) in parser {
        let line = byte_offset_to_line(&line_starts, range.start) + line_offset;

        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                heading_state = Some((heading_level_num(level), line, String::new()));
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((level, h_line, raw_text)) = heading_state.take() {
                    let text = raw_text.trim().to_string();
                    all_headings.push((level, text.clone(), h_line));

                    if level == 2 {
                        sections.push(SectionGroup {
                            heading: text,
                            line: h_line,
                            blocks: Vec::new(),
                        });
                    } else if level >= 3
                        && let Some(sec) = sections.last_mut()
                    {
                        sec.blocks.push(SectionBlock::SubHeading {
                            heading: text,
                            line: h_line,
                        });
                    }
                }
            }
            Event::Start(Tag::BlockQuote(_)) => {
                if blockquote_depth == 0 {
                    blockquote_start_line = line;
                    blockquote_text.clear();
                }
                blockquote_depth += 1;
            }
            Event::End(TagEnd::BlockQuote(_)) => {
                blockquote_depth = blockquote_depth.saturating_sub(1);
                if blockquote_depth == 0 {
                    let callout = parse_obsidian_callout(&blockquote_text);
                    let word_count = count_words(&blockquote_text);

                    if let Some((kind, collapse)) = &callout {
                        if !config
                            .approved_callouts
                            .iter()
                            .any(|allowed| allowed.eq_ignore_ascii_case(kind))
                        {
                            push_diag(
                                &mut diagnostics,
                                file,
                                blockquote_start_line,
                                "callout-types",
                                config.callout_types,
                                format!("Unapproved Obsidian callout type `[!{kind}]`."),
                                format!(
                                    "Use one of the approved callout types: {}.",
                                    config
                                        .approved_callouts
                                        .iter()
                                        .map(|c| format!("[!{c}]"))
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                ),
                            );
                        } else if kind.eq_ignore_ascii_case("example") {
                            let valid_collapse = match config.example_collapse_mode {
                                ExampleCollapseMode::Collapsed => {
                                    *collapse == CalloutCollapse::Collapsed
                                }
                                ExampleCollapseMode::Any => {
                                    matches!(
                                        collapse,
                                        CalloutCollapse::Collapsed | CalloutCollapse::Expanded
                                    )
                                }
                            };
                            if !valid_collapse {
                                let (msg, hint) = match config.example_collapse_mode {
                                    ExampleCollapseMode::Collapsed => (
                                        "Example callout must be collapsed by default (`> [!example]- <Title>`).".to_string(),
                                        "Add `-` right after `[!example]` (e.g. `> [!example]- Starter Example`) so examples toggle open cleanly in Markdown viewers that support callouts, or use `<details><summary>...</summary></details>`.".to_string(),
                                    ),
                                    ExampleCollapseMode::Any => (
                                        "Example callout must use collapsible callout syntax (`[!example]-` or `[!example]+`).".to_string(),
                                        "Add `-` (collapsed) or `+` (expanded) right after `[!example]` (e.g. `> [!example]- Starter Example`).".to_string(),
                                    ),
                                };
                                push_diag(
                                    &mut diagnostics,
                                    file,
                                    blockquote_start_line,
                                    "collapsible-examples",
                                    config.collapsible_examples,
                                    msg,
                                    hint,
                                );
                            }
                        }
                    }

                    if list_stack.is_empty()
                        && let Some(sec) = sections.last_mut()
                    {
                        sec.blocks.push(SectionBlock::BlockQuote {
                            callout_kind: callout.map(|(k, _)| k),
                            word_count,
                        });
                    }
                    blockquote_text.clear();
                }
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                in_code_block = true;
                code_block_line = line;
                code_block_lang = match kind {
                    CodeBlockKind::Fenced(info) => {
                        let lang = info.split_whitespace().next().unwrap_or("").trim();
                        if lang.is_empty() {
                            None
                        } else {
                            Some(lang.to_ascii_lowercase())
                        }
                    }
                    CodeBlockKind::Indented => None,
                };
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code_block = false;
                if list_stack.is_empty()
                    && blockquote_depth == 0
                    && let Some(sec) = sections.last_mut()
                {
                    sec.blocks.push(SectionBlock::CodeBlock {
                        language: code_block_lang.take(),
                        line: code_block_line,
                    });
                } else {
                    code_block_lang = None;
                }
            }
            Event::Start(Tag::List(_)) => {
                let depth = list_stack.len() + 1;
                let cat = current_section_category(&sections);
                if depth == 1 && blockquote_depth == 0 {
                    top_list_line = line;
                    top_list_words = 0;
                }
                if depth > config.max_bullet_nesting {
                    push_diag(
                        &mut diagnostics,
                        file,
                        line,
                        "bullet-hygiene",
                        config.bullet_hygiene,
                        format!(
                            "Bullet list nesting depth {depth} exceeds maximum of {}.",
                            config.max_bullet_nesting
                        ),
                        "Flatten deeply nested bullets or convert multi-level detail into short prose paragraphs."
                            .to_string(),
                    );
                }
                list_stack.push(ActiveList {
                    start_line: line,
                    depth,
                    item_count: 0,
                    task_item_count: 0,
                    section_category: cat,
                });
            }
            Event::End(TagEnd::List(_)) => {
                if let Some(finished) = list_stack.pop() {
                    let is_task_checklist =
                        finished.task_item_count > 0 && finished.task_item_count == finished.item_count;
                    if !is_task_checklist
                        && !is_bullet_cap_exempt(&finished.section_category)
                        && finished.item_count > config.max_bullets_per_list
                    {
                        push_diag(
                            &mut diagnostics,
                            file,
                            finished.start_line,
                            "bullet-hygiene",
                            config.bullet_hygiene,
                            format!(
                                "List has {} items (max {} allowed at depth {}).",
                                finished.item_count, config.max_bullets_per_list, finished.depth
                            ),
                            format!(
                                "Trim this list to {} or fewer scannable items, or split into prose subsections.",
                                config.max_bullets_per_list
                            ),
                        );
                    }

                    if list_stack.is_empty()
                        && blockquote_depth == 0
                        && let Some(sec) = sections.last_mut()
                    {
                        sec.blocks.push(SectionBlock::List {
                            line: top_list_line,
                            word_count: top_list_words,
                        });
                    }
                }
            }
            Event::Start(Tag::Item) => {
                if let Some(top) = list_stack.last_mut() {
                    top.item_count += 1;
                }
                let cat = current_section_category(&sections);
                item_stack.push(ActiveItem {
                    start_line: line,
                    own_text: String::new(),
                    section_category: cat,
                    is_task_item: false,
                });
            }
            Event::TaskListMarker(_) => {
                if let Some(item) = item_stack.last_mut() {
                    item.is_task_item = true;
                }
                if let Some(list) = list_stack.last_mut() {
                    list.task_item_count += 1;
                }
            }
            Event::End(TagEnd::Item) => {
                if let Some(item) = item_stack.pop() {
                    let words = count_words(&item.own_text);
                    if blockquote_depth == 0 {
                        top_list_words += words;
                    }
                    if !item.is_task_item
                        && !is_bullet_cap_exempt(&item.section_category)
                        && words > config.max_words_per_bullet
                    {
                        push_diag(
                            &mut diagnostics,
                            file,
                            item.start_line,
                            "bullet-hygiene",
                            config.bullet_hygiene,
                            format!(
                                "Bullet item has {words} words (max {} allowed).",
                                config.max_words_per_bullet
                            ),
                            format!(
                                "Keep bullets scannable (<= {} words) or rewrite multi-sentence explanations as a normal paragraph.",
                                config.max_words_per_bullet
                            ),
                        );
                    }
                }
            }
            Event::Start(Tag::Paragraph) => {
                if blockquote_depth == 0
                    && details_depth == 0
                    && list_stack.is_empty()
                    && heading_state.is_none()
                {
                    para_active = true;
                    para_line = line;
                    para_text.clear();
                    para_sentence_text.clear();
                    para_strong_depth = 0;
                    para_leading_strong.clear();
                    para_seen_non_strong_text = false;
                }
            }
            Event::End(TagEnd::Paragraph) => {
                if para_active {
                    para_active = false;
                    let starts_with_bold_label = detect_bold_callout_hack(
                        &para_leading_strong,
                        &para_text,
                    );
                    let is_structured_label = is_structured_label_paragraph(&para_leading_strong);
                    let decision_field = detect_decision_field(&para_leading_strong, &para_text);
                    if let Some(sec) = sections.last_mut() {
                        sec.blocks.push(SectionBlock::Paragraph {
                            text: para_text.trim().to_string(),
                            raw_text_for_sentences: para_sentence_text.trim().to_string(),
                            starts_with_bold_label,
                            is_structured_label,
                            decision_field,
                            line: para_line,
                        });
                    }
                }
            }
            Event::Start(Tag::Strong) => {
                if para_active && !para_seen_non_strong_text {
                    para_strong_depth += 1;
                }
            }
            Event::End(TagEnd::Strong) => {
                if para_active && para_strong_depth > 0 {
                    para_strong_depth -= 1;
                    if para_strong_depth == 0 {
                        para_seen_non_strong_text = true;
                    }
                }
            }
            Event::Start(Tag::Table(_)) => {
                if list_stack.is_empty()
                    && blockquote_depth == 0
                    && let Some(sec) = sections.last_mut()
                {
                    sec.blocks.push(SectionBlock::Other);
                }
            }
            Event::Text(text) => {
                if let Some((_, _, ref mut buf)) = heading_state {
                    buf.push_str(&text);
                } else if in_code_block {
                    // Ignore code block body words for prose checks
                } else if blockquote_depth > 0 {
                    blockquote_text.push_str(&text);
                } else if let Some(item) = item_stack.last_mut() {
                    item.own_text.push_str(&text);
                    item.own_text.push(' ');
                } else if para_active {
                    if para_strong_depth > 0 && !para_seen_non_strong_text {
                        para_leading_strong.push_str(&text);
                    } else if !text.trim().is_empty() {
                        para_seen_non_strong_text = true;
                    }
                    para_text.push_str(&text);
                    para_sentence_text.push_str(&text);
                }
            }
            Event::Code(code) => {
                if let Some((_, _, ref mut buf)) = heading_state {
                    buf.push_str(&code);
                } else if blockquote_depth > 0 {
                    blockquote_text.push_str(&code);
                } else if let Some(item) = item_stack.last_mut() {
                    item.own_text.push_str(&code);
                    item.own_text.push(' ');
                } else if para_active {
                    para_seen_non_strong_text = true;
                    para_text.push_str(&code);
                    // Replace inline code with a placeholder word so dots in `foo.rs` or `writer.md`
                    // never get miscounted as sentence boundaries!
                    para_sentence_text.push_str("code");
                }
            }
            Event::Html(html) | Event::InlineHtml(html) => {
                let lower = html.to_ascii_lowercase();
                if lower.contains("<details") {
                    if details_depth == 0
                        && list_stack.is_empty()
                        && blockquote_depth == 0
                        && let Some(sec) = sections.last_mut()
                    {
                        sec.blocks.push(SectionBlock::CollapsibleDetails);
                    }
                    if !lower.contains("</details>") {
                        details_depth += 1;
                    }
                } else if lower.contains("</details>") {
                    details_depth = details_depth.saturating_sub(1);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if blockquote_depth > 0 {
                    blockquote_text.push('\n');
                } else if let Some(item) = item_stack.last_mut() {
                    item.own_text.push(' ');
                } else if para_active {
                    para_text.push(' ');
                    para_sentence_text.push(' ');
                }
            }
            _ => {}
        }
    }

    // Rule 3: heading-format (H2 and H3 must match `Category | Clear Title`)
    for (level, text, line) in &all_headings {
        if (*level == 2 || *level == 3) && !is_valid_category_heading(text) {
            push_diag(
                &mut diagnostics,
                file,
                *line,
                "heading-format",
                config.heading_format,
                format!("Heading `{text}` does not match `Category | Clear Title` format."),
                "Rewrite this heading as `<Category> | <Clear human-readable title>` (for example, `Overview | Purpose & Scope`)."
                    .to_string(),
            );
        }
    }

    // Rule 2: required-sections (present & in order)
    if let Some(doc_type) = parsed_doc_type {
        check_required_sections(file, doc_type, &sections, config, &mut diagnostics);
    }

    // Section-scoped rules: callout bold hacks, prose-first, require-examples, diagram-context,
    // paragraph-length, and section-length
    for sec in &sections {
        check_section_rules(file, sec, config, &mut diagnostics);
    }

    // Raw angle-bracket placeholder check outside fenced code blocks and inline code spans
    check_raw_angle_placeholders(file, body_slice, line_offset, config, &mut diagnostics);

    // Question structure check: require collapsible `<details>` block and `**Why:**` reason
    check_question_structure(file, markdown, config, &mut diagnostics);

    diagnostics.sort_by(|a, b| a.line.cmp(&b.line).then_with(|| a.rule.cmp(&b.rule)));

    let error_count = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    let warning_count = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Warn)
        .count();

    LintReport {
        file: file.to_string(),
        diagnostics,
        error_count,
        warning_count,
    }
}

fn check_frontmatter(
    file: &str,
    fm: &crate::markdown::Frontmatter,
    config: &LintConfig,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<DocType> {
    if !fm.has_frontmatter {
        push_diag(
            diagnostics,
            file,
            1,
            "frontmatter-schema",
            config.frontmatter_schema,
            "Missing YAML frontmatter block (`--- ... ---`).".to_string(),
            "Add YAML frontmatter with title, type, project, status, created, updated, and tags."
                .to_string(),
        );
        return None;
    }

    for (name, value) in [
        ("title", fm.title.as_deref()),
        ("type", fm.doc_type.as_deref()),
        ("project", fm.project.as_deref()),
        ("status", fm.status.as_deref()),
        ("created", fm.created.as_deref()),
        ("updated", fm.updated.as_deref()),
    ] {
        if value.is_none_or(|v| v.trim().is_empty()) {
            push_diag(
                diagnostics,
                file,
                1,
                "frontmatter-schema",
                config.frontmatter_schema,
                format!("Missing required frontmatter field `{name}`."),
                format!("Add a non-empty `{name}: ...` field in the YAML frontmatter."),
            );
        }
    }

    if fm.tags.is_empty() {
        push_diag(
            diagnostics,
            file,
            1,
            "frontmatter-schema",
            config.frontmatter_schema,
            "Frontmatter `tags` must contain at least one tag.".to_string(),
            "Add one or more tags under `tags:` in YAML frontmatter.".to_string(),
        );
    }

    if let Some(status) = fm.status.as_deref()
        && DocStatus::from_str(status).is_err()
    {
        push_diag(
            diagnostics,
            file,
            1,
            "frontmatter-schema",
            config.frontmatter_schema,
            format!("Invalid frontmatter status `{status}`."),
            "Use one of: `draft`, `in-progress`, `done`, `archived`.".to_string(),
        );
    }

    for (field, date_val) in [("created", fm.created.as_deref()), ("updated", fm.updated.as_deref())] {
        if let Some(val) = date_val
            && !val.trim().is_empty()
            && NaiveDate::parse_from_str(val.trim(), "%Y-%m-%d").is_err()
        {
            push_diag(
                diagnostics,
                file,
                1,
                "frontmatter-schema",
                config.frontmatter_schema,
                format!("Frontmatter `{field}` date `{val}` is not valid YYYY-MM-DD."),
                format!("Format `{field}` as YYYY-MM-DD (e.g. `2026-12-05`)."),
            );
        }
    }

    let parsed_doc_type = match fm.doc_type.as_deref() {
        Some(raw) if !raw.trim().is_empty() => match DocType::from_str(raw) {
            Ok(dt) => Some(dt),
            Err(()) => {
                push_diag(
                    diagnostics,
                    file,
                    1,
                    "frontmatter-schema",
                    config.frontmatter_schema,
                    format!("Unknown frontmatter doc type `{raw}`."),
                    "Use one of: project-overview, architecture, changelog, decisions, fix, feature-overview, feature-implementation, feature-updates."
                        .to_string(),
                );
                None
            }
        },
        _ => None,
    };

    if let Some(dt) = parsed_doc_type
        && dt.is_feature_doc()
        && fm.feature.as_deref().is_none_or(|v| v.trim().is_empty())
    {
        push_diag(
            diagnostics,
            file,
            1,
            "frontmatter-schema",
            config.frontmatter_schema,
            format!(
                "Frontmatter field `feature` is required for doc type `{}`.",
                dt.as_str()
            ),
            "Add `feature: <feature-slug>` to the YAML frontmatter.".to_string(),
        );
    }

    parsed_doc_type
}

fn check_required_sections(
    file: &str,
    doc_type: DocType,
    sections: &[SectionGroup],
    config: &LintConfig,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let required = doc_type.required_sections();
    let mut last_found_idx: Option<usize> = None;

    for req in required {
        match sections.iter().position(|s| s.heading == *req) {
            Some(idx) => {
                if let Some(prev) = last_found_idx
                    && idx < prev
                {
                    push_diag(
                        diagnostics,
                        file,
                        sections[idx].line,
                        "required-sections",
                        config.required_sections,
                        format!("Required section `## {req}` is out of order."),
                        format!(
                            "Order required H2 sections for `{}` as: {}.",
                            doc_type.as_str(),
                            required.join(" -> ")
                        ),
                    );
                }
                last_found_idx = Some(idx);
            }
            None => {
                push_diag(
                    diagnostics,
                    file,
                    1,
                    "required-sections",
                    config.required_sections,
                    format!(
                        "Missing required section `## {req}` for doc type `{}`.",
                        doc_type.as_str()
                    ),
                    format!("Add `## {req}` in the required order: {}.", required.join(" -> ")),
                );
            }
        }
    }
}

fn check_section_rules(
    file: &str,
    sec: &SectionGroup,
    config: &LintConfig,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let category = heading_category(&sec.heading);

    // Rule 5: prose-first on narrative sections
    if !is_prose_first_exempt(&category) {
        let mut skipped_lead_quote = false;
        for block in &sec.blocks {
            match block {
                SectionBlock::BlockQuote {
                    callout_kind: None, ..
                } if !skipped_lead_quote => {
                    skipped_lead_quote = true;
                }
                SectionBlock::Paragraph { .. } | SectionBlock::SubHeading { .. } => break,
                SectionBlock::List { line, .. } => {
                    push_diag(
                        diagnostics,
                        file,
                        *line,
                        "prose-first",
                        config.prose_first,
                        format!(
                            "Narrative section `## {}` opens with a list instead of prose.",
                            sec.heading
                        ),
                        "Start narrative sections with a concise explanatory paragraph before introducing bullet points."
                            .to_string(),
                    );
                    break;
                }
                _ => break,
            }
        }
    }

    // Rule 6: require-examples on Concepts / Definitions / Usage sections
    if matches!(category.as_str(), "concepts" | "definitions" | "usage") {
        let has_example = sec.blocks.iter().any(|b| match b {
            SectionBlock::CodeBlock { .. } => true,
            SectionBlock::BlockQuote {
                callout_kind: Some(kind),
                ..
            } if kind.eq_ignore_ascii_case("example") => {
                matches!(config.example_style, ExampleStyle::Any | ExampleStyle::Callout)
            }
            SectionBlock::CollapsibleDetails => {
                matches!(config.example_style, ExampleStyle::Any | ExampleStyle::Details)
            }
            _ => false,
        });
        if !has_example {
            let hint = match config.example_style {
                ExampleStyle::Any => {
                    "Add a fenced code block, a collapsible `> [!example]- <Title>` callout, or a `<details><summary>...</summary></details>` block demonstrating this concept or usage."
                }
                ExampleStyle::Callout => {
                    "Add a fenced code block or a collapsible `> [!example]- <Title>` callout demonstrating this concept or usage."
                }
                ExampleStyle::Details => {
                    "Add a fenced code block or a `<details><summary>...</summary></details>` block demonstrating this concept or usage."
                }
            };
            push_diag(
                diagnostics,
                file,
                sec.line,
                "require-examples",
                config.require_examples,
                format!(
                    "Section `## {}` requires at least one concrete example.",
                    sec.heading
                ),
                hint.to_string(),
            );
        }
    }

    // Rule 7 (diagram-context), Rule 4 (bold callout hacks), Rule 9 (paragraph-length), Rule 10 (section-length)
    let has_subheadings = sec
        .blocks
        .iter()
        .any(|b| matches!(b, SectionBlock::SubHeading { .. }));
    let mut chunk_words: usize = 0;
    let mut current_subheading: Option<(&str, usize)> = None;

    let flush_word_budget = |chunk_words: usize,
                             current_subheading: Option<(&str, usize)>,
                             diagnostics: &mut Vec<Diagnostic>| {
        if chunk_words > config.max_section_words {
            let (diag_line, label) = match current_subheading {
                Some((sub_heading, sub_line)) => (sub_line, format!("### {sub_heading}")),
                None => (sec.line, format!("## {}", sec.heading)),
            };
            push_diag(
                diagnostics,
                file,
                diag_line,
                "section-length",
                config.section_length,
                format!(
                    "Section `{label}` has {chunk_words} words (max {} recommended).",
                    config.max_section_words
                ),
                "Tighten prose, remove repetition, or split long technical walkthroughs into focused subsections."
                    .to_string(),
            );
        }
    };

    for (idx, block) in sec.blocks.iter().enumerate() {
        match block {
            SectionBlock::SubHeading { heading, line } => {
                if has_subheadings {
                    flush_word_budget(chunk_words, current_subheading, diagnostics);
                    chunk_words = 0;
                    current_subheading = Some((heading.as_str(), *line));
                }
            }
            SectionBlock::Paragraph {
                text,
                raw_text_for_sentences,
                starts_with_bold_label,
                is_structured_label,
                line,
                ..
            } => {
                chunk_words += count_words(text);

                if let Some(label) = starts_with_bold_label {
                    let lower = label.to_ascii_lowercase();
                    push_diag(
                        diagnostics,
                        file,
                        *line,
                        "callout-types",
                        config.callout_types,
                        format!(
                            "Plain bold callout hack `**{label}:**` used instead of a structured callout."
                        ),
                        format!("Replace `**{label}:**` with a structured callout block (`> [!{lower}]`)."),
                    );
                } else {
                    let sentences = count_sentences(raw_text_for_sentences);
                    let too_short = !*is_structured_label && sentences < config.min_paragraph_sentences;
                    let too_long = sentences > config.max_paragraph_sentences;
                    if sentences > 0 && (too_short || too_long) {
                        push_diag(
                            diagnostics,
                            file,
                            *line,
                            "paragraph-length",
                            config.paragraph_length,
                            format!(
                                "Paragraph has {sentences} sentence(s) (recommended {}-{} sentences).",
                                config.min_paragraph_sentences, config.max_paragraph_sentences
                            ),
                            format!(
                                "Aim for {}-{} clear sentences following Context -> Explanation -> Outcome.",
                                config.min_paragraph_sentences, config.max_paragraph_sentences
                            ),
                        );
                    }
                }
            }
            SectionBlock::BlockQuote {
                callout_kind,
                word_count,
            } => {
                let is_question_callout = callout_kind
                    .as_deref()
                    .is_some_and(|k| k.eq_ignore_ascii_case("question"));
                if !is_question_callout {
                    chunk_words += word_count;
                }
            }
            SectionBlock::List { word_count, .. } => {
                chunk_words += word_count;
            }
            SectionBlock::CodeBlock { language, line } => {
                if let Some(lang) = language
                    && config
                        .diagram_languages
                        .iter()
                        .any(|d| d.eq_ignore_ascii_case(lang))
                {
                    let prev_is_para = idx > 0
                        && matches!(sec.blocks[idx - 1], SectionBlock::Paragraph { .. });
                    let next_is_para = idx + 1 < sec.blocks.len()
                        && matches!(sec.blocks[idx + 1], SectionBlock::Paragraph { .. });
                    if !prev_is_para && !next_is_para {
                        push_diag(
                            diagnostics,
                            file,
                            *line,
                            "diagram-context",
                            config.diagram_context,
                            format!(
                                "Diagram block (`{lang}`) has no adjacent explanatory paragraph."
                            ),
                            "Add a short explanatory paragraph directly before or after this diagram."
                                .to_string(),
                        );
                    }
                }
            }
            SectionBlock::CollapsibleDetails | SectionBlock::Other => {}
        }
    }

    flush_word_budget(chunk_words, current_subheading, diagnostics);

    if category == "decisions" {
        check_decision_structure(file, sec, config, diagnostics);
    }
}

fn check_decision_structure(
    file: &str,
    sec: &SectionGroup,
    config: &LintConfig,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if config.decision_structure == Severity::Off {
        return;
    }

    let mut current_decision: Option<(&str, usize, Vec<DecisionField>)> = None;

    let flush_decision = |entry: Option<(&str, usize, Vec<DecisionField>)>,
                          diagnostics: &mut Vec<Diagnostic>| {
        let Some((heading, line, fields)) = entry else {
            return;
        };

        let ctx_pos = fields.iter().position(|f| *f == DecisionField::Context);
        let dec_pos = fields.iter().position(|f| *f == DecisionField::Decision);
        let trd_pos = fields.iter().position(|f| *f == DecisionField::TradeOffs);

        let mut missing = Vec::new();
        if ctx_pos.is_none() {
            missing.push("**Context:**");
        }
        if dec_pos.is_none() {
            missing.push("**Decision:**");
        }
        if trd_pos.is_none() {
            missing.push("**Trade-offs:**");
        }

        let hint = "Format every dated decision entry with three separate paragraphs in order: `**Context:** ...`, `**Decision:** ...` (note rejected options when relevant), and `**Trade-offs:** ...` (note risks or revisit triggers).".to_string();

        if !missing.is_empty() {
            push_diag(
                diagnostics,
                file,
                line,
                "decision-structure",
                config.decision_structure,
                format!(
                    "Decision entry `### {heading}` is missing required paragraph(s): {}.",
                    missing.join(", ")
                ),
                hint,
            );
        } else if let (Some(c), Some(d), Some(t)) = (ctx_pos, dec_pos, trd_pos)
            && !(c < d && d < t)
        {
            push_diag(
                diagnostics,
                file,
                line,
                "decision-structure",
                config.decision_structure,
                format!(
                    "Decision entry `### {heading}` must order paragraphs as **Context:** -> **Decision:** -> **Trade-offs:**."
                ),
                hint,
            );
        }
    };

    for block in &sec.blocks {
        match block {
            SectionBlock::SubHeading { heading, line } => {
                flush_decision(current_decision.take(), diagnostics);
                if is_dated_decision_heading(heading) {
                    current_decision = Some((heading.as_str(), *line, Vec::new()));
                }
            }
            SectionBlock::Paragraph { decision_field, .. } => {
                if let Some((_, _, ref mut fields)) = current_decision
                    && let Some(field) = decision_field
                {
                    fields.push(*field);
                }
            }
            _ => {}
        }
    }

    flush_decision(current_decision, diagnostics);
}

fn check_question_structure(
    file: &str,
    markdown: &str,
    config: &LintConfig,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if config.question_structure == Severity::Off {
        return;
    }

    for q in extract_questions(markdown, file, None) {
        if q.format == QuestionFormat::LegacyChecklist {
            push_diag(
                diagnostics,
                file,
                q.line,
                "question-structure",
                config.question_structure,
                format!(
                    "Question `{}` must use a collapsible `> [!question]-` callout (or `<details><summary>`) with a `**Why:**` reason.",
                    q.text
                ),
                "Record questions via `writer question add \"<question>\" --reason \"<why>\"` (which emits a collapsible `> [!question]-` callout with `> **Why:** <reason>`)."
                    .to_string(),
            );
        } else if q.reason.is_none() {
            push_diag(
                diagnostics,
                file,
                q.line,
                "question-structure",
                config.question_structure,
                format!(
                    "Question `{}` is missing a `**Why:**` reason inside its collapsible question block.",
                    q.text
                ),
                "Add a `**Why:** <reason>` line inside the collapsible question block explaining why this question matters."
                    .to_string(),
            );
        }
    }
}

fn is_dated_decision_heading(heading: &str) -> bool {
    let Some((left, _)) = heading.split_once('|') else {
        return false;
    };
    let date = left.trim();
    date.len() == 10 && NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok()
}

fn detect_decision_field(leading_strong: &str, full_para_text: &str) -> Option<DecisionField> {
    let strong = leading_strong.trim();
    if strong.is_empty() {
        return None;
    }
    let rest = full_para_text.trim().strip_prefix(strong)?.trim_start();
    let body = if strong.ends_with(':') {
        rest
    } else if let Some(after_colon) = rest.strip_prefix(':') {
        after_colon.trim_start()
    } else {
        return None;
    };
    if body.is_empty() {
        return None;
    }
    let normalized = strong.trim_end_matches(':').trim().to_ascii_lowercase();
    match normalized.as_str() {
        "context" => Some(DecisionField::Context),
        "decision" => Some(DecisionField::Decision),
        "trade-offs" => Some(DecisionField::TradeOffs),
        _ => None,
    }
}

fn push_diag(
    diagnostics: &mut Vec<Diagnostic>,
    file: &str,
    line: usize,
    rule: &str,
    severity: Severity,
    message: String,
    hint: String,
) {
    if severity == Severity::Off {
        return;
    }
    diagnostics.push(Diagnostic {
        file: file.to_string(),
        line,
        rule: rule.to_string(),
        severity,
        message,
        hint,
    });
}

fn heading_level_num(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn is_valid_category_heading(text: &str) -> bool {
    let Some((left, right)) = text.split_once('|') else {
        return false;
    };
    !left.trim().is_empty() && !right.trim().is_empty() && text.contains(" | ")
}

fn heading_category(text: &str) -> String {
    text.split_once('|')
        .map(|(cat, _)| cat.trim().to_ascii_lowercase())
        .unwrap_or_else(|| text.trim().to_ascii_lowercase())
}

fn is_prose_first_exempt(category: &str) -> bool {
    matches!(
        category,
        "features" | "questions" | "changelog" | "updates" | "related"
    )
}

fn is_bullet_cap_exempt(category: &str) -> bool {
    matches!(category, "features" | "related" | "questions")
}

fn is_structured_label_paragraph(leading_strong: &str) -> bool {
    let trimmed = leading_strong.trim().trim_end_matches(':').trim();
    matches!(
        trimmed.to_ascii_lowercase().as_str(),
        "context" | "decision" | "trade-offs" | "tradeoffs" | "rationale" | "outcome"
    )
}

fn check_raw_angle_placeholders(
    file: &str,
    body_slice: &str,
    line_offset: usize,
    config: &LintConfig,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if config.raw_angle_placeholders == Severity::Off {
        return;
    }

    let mut active_fence: Option<(char, usize)> = None;

    for (idx, raw_line) in body_slice.lines().enumerate() {
        let line_num = line_offset + idx + 1;

        // Strip leading blockquote markers (`>`) and whitespace to detect fences even inside callouts
        let mut stripped = raw_line.trim_start();
        while let Some(rest) = stripped.strip_prefix('>') {
            stripped = rest.trim_start();
        }

        if let Some((fence_char, fence_len)) = active_fence {
            let count = stripped.chars().take_while(|&c| c == fence_char).count();
            if count >= fence_len && stripped[count..].trim().is_empty() {
                active_fence = None;
            }
            continue;
        }

        if stripped.starts_with("```") {
            let count = stripped.chars().take_while(|&c| c == '`').count();
            active_fence = Some(('`', count));
            continue;
        }
        if stripped.starts_with("~~~") {
            let count = stripped.chars().take_while(|&c| c == '~').count();
            active_fence = Some(('~', count));
            continue;
        }

        scan_line_for_angle_placeholders(file, raw_line, line_num, config, diagnostics);
    }
}

fn scan_line_for_angle_placeholders(
    file: &str,
    line: &str,
    line_num: usize,
    config: &LintConfig,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let bytes = line.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        // Skip inline code spans (matching exact backtick run length)
        if bytes[i] == b'`' {
            let start = i;
            while i < bytes.len() && bytes[i] == b'`' {
                i += 1;
            }
            let tick_len = i - start;
            let mut found_close = false;
            while i < bytes.len() {
                if bytes[i] == b'`' {
                    let close_start = i;
                    while i < bytes.len() && bytes[i] == b'`' {
                        i += 1;
                    }
                    if i - close_start == tick_len {
                        found_close = true;
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            if !found_close {
                break;
            }
            continue;
        }

        // Skip HTML comments `<!-- ... -->`
        if bytes[i..].starts_with(b"<!--") {
            if let Some(end_rel) = line[i + 4..].find("-->") {
                i = i + 4 + end_rel + 3;
                continue;
            }
            break;
        }

        if bytes[i] == b'<'
            && i + 1 < bytes.len()
            && bytes[i + 1].is_ascii_alphabetic()
        {
            // Find matching `>` on the same line (stop if another `<` or backtick appears first)
            let mut j = i + 1;
            let mut found_gt = None;
            while j < bytes.len() {
                if bytes[j] == b'>' {
                    found_gt = Some(j);
                    break;
                }
                if bytes[j] == b'<' || bytes[j] == b'`' {
                    break;
                }
                j += 1;
            }

            if let Some(gt) = found_gt {
                let inner = &line[i + 1..gt];
                if !is_allowed_angle_token(inner) {
                    // Capture any immediately attached identifier prefix like `ztp-` for a helpful hint
                    let mut prefix_start = i;
                    while prefix_start > 0 {
                        let b = bytes[prefix_start - 1];
                        if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'/' || b == b':' {
                            prefix_start -= 1;
                        } else {
                            break;
                        }
                    }
                    let token_with_prefix = &line[prefix_start..=gt];
                    let raw_tag = &line[i..=gt];
                    push_diag(
                        diagnostics,
                        file,
                        line_num,
                        "raw-angle-placeholders",
                        config.raw_angle_placeholders,
                        format!(
                            "Bare angle-bracket placeholder `{raw_tag}` outside code can be parsed as an unclosed HTML tag."
                        ),
                        format!(
                            "Wrap placeholders in backticks (e.g. `` `{token_with_prefix}` ``) so Markdown does not parse them as raw HTML."
                        ),
                    );
                }
                i = gt + 1;
                continue;
            }
        }

        i += 1;
    }
}

fn is_allowed_angle_token(inner: &str) -> bool {
    let trimmed = inner.trim();
    if trimmed.is_empty() {
        return true;
    }
    let lower = trimmed.to_ascii_lowercase();

    // Standard Markdown autolinks (`<https://...>`, `<mailto:...>`, `<user@example.com>`)
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("mailto:")
        || lower.starts_with("ftp://")
        || lower.starts_with("ssh://")
    {
        return true;
    }
    if !trimmed.contains(char::is_whitespace)
        && let Some((_, domain)) = trimmed.split_once('@')
        && domain.contains('.')
    {
        return true;
    }

    // Safe Markdown HTML tags (`<details>`, `<summary>`, `<br>`, `<hr>`, `<kbd>`, `<sub>`, `<sup>`)
    let tag_name = lower
        .split(|c: char| c.is_whitespace() || c == '/')
        .next()
        .unwrap_or("");
    matches!(
        tag_name,
        "details" | "summary" | "br" | "hr" | "kbd" | "sub" | "sup"
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CalloutCollapse {
    None,
    Collapsed,
    Expanded,
}

fn parse_obsidian_callout(blockquote_text: &str) -> Option<(String, CalloutCollapse)> {
    let first_line = blockquote_text.lines().next()?.trim();
    let rest = first_line.strip_prefix("[!")?;
    let end = rest.find(']')?;
    let kind = rest[..end].trim();
    if kind.is_empty() {
        return None;
    }
    let after = &rest[end + 1..];
    let collapse = if after.starts_with('-') {
        CalloutCollapse::Collapsed
    } else if after.starts_with('+') {
        CalloutCollapse::Expanded
    } else {
        CalloutCollapse::None
    };
    Some((kind.to_ascii_lowercase(), collapse))
}

fn detect_bold_callout_hack(leading_strong: &str, full_para: &str) -> Option<String> {
    let strong = leading_strong.trim();
    if strong.is_empty() {
        return None;
    }

    let keywords = ["warning", "note", "tip", "important", "example"];

    // Pattern 1: `**Warning:** ...`
    if let Some(stripped) = strong.strip_suffix(':') {
        let candidate = stripped.trim();
        if keywords.iter().any(|k| k.eq_ignore_ascii_case(candidate)) {
            return Some(candidate.to_string());
        }
    }

    // Pattern 2: `**Warning**: ...`
    if keywords.iter().any(|k| k.eq_ignore_ascii_case(strong)) {
        let trimmed_para = full_para.trim_start();
        if let Some(after) = trimmed_para.strip_prefix(strong)
            && after.trim_start().starts_with(':')
        {
            return Some(strong.to_string());
        }
    }

    None
}

fn count_words(text: &str) -> usize {
    text.split_whitespace()
        .filter(|w| w.chars().any(|c| c.is_alphanumeric()))
        .count()
}

pub fn count_sentences(text: &str) -> usize {
    let cleaned = text.trim();
    if cleaned.is_empty() {
        return 0;
    }

    // Replace common abbreviations & URLs so internal dots don't count as sentence endings
    let sanitized = cleaned
        .replace("e.g.", "eg")
        .replace("i.e.", "ie")
        .replace("vs.", "vs")
        .replace("etc.", "etc");

    let chars: Vec<char> = sanitized.chars().collect();
    let mut sentences = 0usize;
    let mut has_word_chars = false;
    let mut i = 0usize;

    while i < chars.len() {
        let c = chars[i];
        if c.is_alphanumeric() {
            has_word_chars = true;
        }
        if matches!(c, '.' | '!' | '?') && has_word_chars {
            // Skip decimals/versions like `0.1` or `2.0`
            let prev_is_digit = i > 0 && chars[i - 1].is_ascii_digit();
            let next_is_digit = i + 1 < chars.len() && chars[i + 1].is_ascii_digit();
            let next_is_alnum = i + 1 < chars.len() && chars[i + 1].is_alphanumeric();
            if c == '.' && (prev_is_digit && next_is_digit || next_is_alnum) {
                i += 1;
                continue;
            }
            // Consume consecutive punctuation like `...` or `?!`
            while i + 1 < chars.len() && matches!(chars[i + 1], '.' | '!' | '?') {
                i += 1;
            }
            sentences += 1;
            has_word_chars = false;
        }
        i += 1;
    }

    if has_word_chars {
        sentences += 1;
    }

    sentences
}

fn split_body_after_frontmatter(markdown: &str, body_start_line: usize) -> (&str, usize) {
    if body_start_line <= 1 {
        return (markdown, 0);
    }

    let mut current_line = 1usize;
    for (idx, ch) in markdown.char_indices() {
        if current_line == body_start_line {
            return (&markdown[idx..], body_start_line - 1);
        }
        if ch == '\n' {
            current_line += 1;
        }
    }

    ("", body_start_line.saturating_sub(1))
}

fn compute_line_starts(s: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (idx, b) in s.bytes().enumerate() {
        if b == b'\n' {
            starts.push(idx + 1);
        }
    }
    starts
}

fn byte_offset_to_line(line_starts: &[usize], offset: usize) -> usize {
    match line_starts.binary_search(&offset) {
        Ok(idx) => idx + 1,
        Err(idx) => idx,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{
        render_feature_implementation, render_feature_overview, render_feature_updates,
        render_fix_note, render_project_architecture, render_project_changelog,
        render_project_decisions, render_project_overview,
    };

    #[test]
    fn all_eight_scaffold_templates_pass_linter_cleanly() {
        let cfg = LintConfig::default();
        let samples = [
            (
                "00-overview.md",
                render_project_overview("writer.md", "Writer MD", "2026-12-05"),
            ),
            (
                "01-architecture.md",
                render_project_architecture("writer.md", "Writer MD", "2026-12-05"),
            ),
            (
                "02-changelog.md",
                render_project_changelog("writer.md", "Writer MD", "2026-12-05"),
            ),
            (
                "03-decisions.md",
                render_project_decisions("writer.md", "Writer MD", "2026-12-05"),
            ),
            (
                "features/linter/overview.md",
                render_feature_overview("writer.md", "linter", "AST Linter", "2026-12-05"),
            ),
            (
                "features/linter/implementation.md",
                render_feature_implementation("writer.md", "linter", "AST Linter", "2026-12-05"),
            ),
            (
                "features/linter/updates.md",
                render_feature_updates("writer.md", "linter", "AST Linter", "2026-12-05"),
            ),
            (
                "fixes/2026-12-05-parser.md",
                render_fix_note(
                    "writer.md",
                    "parser",
                    "Parser Bug",
                    Some("linter"),
                    DocStatus::Done,
                    "2026-12-05",
                ),
            ),
        ];

        for (name, content) in samples {
            let report = lint_markdown(name, &content, &cfg);
            assert_eq!(
                report.diagnostics,
                Vec::new(),
                "expected template {name} to pass cleanly, got: {:?}",
                report.diagnostics
            );
        }
    }

    #[test]
    fn flags_missing_frontmatter_and_out_of_order_sections_and_bad_headings() {
        let md = "\
---
title: Broken
type: feature-overview
project: demo
status: bad-status
created: 2026-12-05
updated: not-a-date
tags:
  - feature
---

# Broken

## Usage | How It Works

This explains usage clearly. Here is a second sentence.

```bash
echo ok
```

## Bad Heading Without Pipe

This paragraph explains something. It has two sentences.

## Overview | Purpose & Scope

This overview comes after usage. That breaks required order.
";
        let report = lint_markdown("features/x/overview.md", md, &LintConfig::default());
        assert!(report.diagnostics.iter().any(|d| d.rule == "frontmatter-schema" && d.message.contains("feature")));
        assert!(report.diagnostics.iter().any(|d| d.rule == "frontmatter-schema" && d.message.contains("bad-status")));
        assert!(report.diagnostics.iter().any(|d| d.rule == "frontmatter-schema" && d.message.contains("not-a-date")));
        assert!(report.diagnostics.iter().any(|d| d.rule == "heading-format" && d.message.contains("Bad Heading Without Pipe")));
        assert!(report.diagnostics.iter().any(|d| d.rule == "required-sections" && d.message.contains("Concepts | Key Terms & Examples")));
        assert!(report.diagnostics.iter().any(|d| d.rule == "required-sections" && d.message.contains("out of order")));
    }

    #[test]
    fn flags_prose_first_bullet_hygiene_and_paragraph_length() {
        let md = "\
---
title: Test — Overview
type: project-overview
project: demo
status: in-progress
created: 2026-12-05
updated: 2026-12-05
tags:
  - demo
---

# Test — Overview

## Overview | What This Project Does

- Bullet 1
- Bullet 2
- Bullet 3
- Bullet 4
- Bullet 5
- Bullet 6
- Bullet 7

## Stack | Core Technologies

Only one sentence here.

- This single bullet point is intentionally way too long because it contains far more than twenty five words in one list item so it turns a scannable list into a disguised mini essay.
  - Level two is okay.
    - Level three exceeds nesting cap.

## Features | Active & Planned

No features yet. Add one when ready.
";
        let report = lint_markdown("00-overview.md", md, &LintConfig::default());
        assert!(report.diagnostics.iter().any(|d| d.rule == "prose-first" && d.severity == Severity::Error));
        assert!(report.diagnostics.iter().any(|d| d.rule == "bullet-hygiene" && d.message.contains("7 items")));
        assert!(report.diagnostics.iter().any(|d| d.rule == "bullet-hygiene" && d.message.contains("nesting depth 3")));
        assert!(report.diagnostics.iter().any(|d| d.rule == "bullet-hygiene" && d.message.contains("words (max 25")));
        assert!(report.diagnostics.iter().any(|d| d.rule == "paragraph-length" && d.severity == Severity::Warn));
    }

    #[test]
    fn flags_callouts_bold_hacks_missing_examples_and_naked_diagrams() {
        let md = "\
---
title: Auth — Overview
type: feature-overview
project: demo
feature: auth
status: in-progress
created: 2026-12-05
updated: 2026-12-05
tags:
  - auth
---

# Auth — Overview

## Overview | Purpose & Scope

Auth protects all API endpoints. It uses short-lived tokens.

> [!danger] Not Approved
> This callout type is not on the approved list.

**Warning:** Never log secrets to stdout.

## Concepts | Key Terms & Examples

Tokens represent authenticated sessions. Refresh rotation prevents replay attacks.

## Usage | How It Works

```mermaid
graph LR
  A --> B
```
";
        let report = lint_markdown("features/auth/overview.md", md, &LintConfig::default());
        assert!(report.diagnostics.iter().any(|d| d.rule == "callout-types" && d.message.contains("[!danger]")));
        assert!(report.diagnostics.iter().any(|d| d.rule == "callout-types" && d.message.contains("**Warning:**")));
        assert!(report.diagnostics.iter().any(|d| d.rule == "require-examples" && d.message.contains("Concepts")));
        assert!(report.diagnostics.iter().any(|d| d.rule == "diagram-context" && d.message.contains("mermaid")));
        // Every diagnostic includes file, non-zero line, and concrete fix hint
        for diag in &report.diagnostics {
            assert_eq!(diag.file, "features/auth/overview.md");
            assert!(diag.line >= 1);
            assert!(!diag.hint.trim().is_empty());
        }
    }

    #[test]
    fn flags_section_length_warning_when_exceeding_word_budget() {
        let long_para = "Rust makes markdown validation fast and reliable. ".repeat(60);
        let md = format!(
            "\
---
title: Changelog
type: changelog
project: demo
status: in-progress
created: 2026-12-05
updated: 2026-12-05
tags:
  - demo
---

# Changelog

## Changelog | Release & Feature History

{long_para}
"
        );
        let report = lint_markdown("02-changelog.md", &md, &LintConfig::default());
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.rule == "section-length" && d.severity == Severity::Warn)
        );
        assert!(!report.has_blocking_errors(false));
        assert!(report.has_blocking_errors(true));
    }

    #[test]
    fn passes_diagram_with_adjacent_prose_and_respects_severity_off() {
        let md = "\
---
title: Architecture
type: architecture
project: demo
status: in-progress
created: 2026-12-05
updated: 2026-12-05
tags:
  - demo
---

# Architecture

## Overview | System Shape

The CLI validates markdown before persisting notes. Every write flows through one deterministic pipeline.

## Components | Core Modules

Each module owns a focused responsibility. Keeping parsing separate from IO simplifies automated testing.

## Flow | End-to-End Execution

Requests enter through the CLI parser and resolve the active vault project. The diagram below summarizes the pipeline stages.

```mermaid
graph LR
  CLI --> Linter --> Vault
```

> [!important] Zero Partial Writes
> Rejected writes exit non-zero before touching the vault.

## Boundaries | External Dependencies

The tool writes directly to local Obsidian vault folders. No network services are required during execution.
";
        let report = lint_markdown("01-architecture.md", md, &LintConfig::default());
        assert_eq!(report.diagnostics, Vec::new());

        // Disabling a rule via Severity::Off suppresses diagnostics
        let relaxed = LintConfig {
            heading_format: Severity::Off,
            ..Default::default()
        };
        let bad_heading = md.replace(
            "## Boundaries | External Dependencies",
            "## Boundaries | External Dependencies\n\n### Subheading Without Pipe\n\nTwo sentences keep paragraph checks happy. This second sentence confirms it.",
        );
        let relaxed_report = lint_markdown("01-architecture.md", &bad_heading, &relaxed);
        assert!(!relaxed_report.diagnostics.iter().any(|d| d.rule == "heading-format"));
    }

    #[test]
    fn enforces_collapsible_example_callouts_and_modes() {
        let base_doc = |callout_header: &str| {
            format!(
                "\
---
title: Verbosity — Overview
type: feature-overview
project: demo
feature: verbosity
status: in-progress
created: 2026-12-05
updated: 2026-12-05
tags:
  - demo
---

# Verbosity — Overview

## Overview | Purpose & Scope

Debug messages should define a verbosity level appropriate for the message. Filtering verbose output keeps production logs readable and focused.

## Concepts | Key Terms & Examples

Verbosity controls when diagnostic messages print during playbook runs. Defining levels explicitly separates troubleshooting detail from normal status output.

> {callout_header}
> Debug messages help during development while staying quiet in production runs.
>
> ```yaml
> verbosity: 2
> ```

## Usage | How It Works

Pass `-vv` when debugging a failing task so diagnostic messages appear. Normal runs omit that flag to keep logs clean.

```bash
ansible-playbook site.yml -vv
```
"
            )
        };

        // Default `collapsed` mode: `[!example]-` passes cleanly
        let collapsed_ok = lint_markdown(
            "features/verbosity/overview.md",
            &base_doc("[!example]- Debug Message Verbosity"),
            &LintConfig::default(),
        );
        assert_eq!(collapsed_ok.diagnostics, Vec::new());

        // Non-collapsible `[!example]` fails with actionable fix hint
        let non_collapsible = lint_markdown(
            "features/verbosity/overview.md",
            &base_doc("[!example] Debug Message Verbosity"),
            &LintConfig::default(),
        );
        assert!(
            non_collapsible
                .diagnostics
                .iter()
                .any(|d| d.rule == "collapsible-examples"
                    && d.severity == Severity::Error
                    && d.hint.contains("[!example]-"))
        );

        // `[!example]+` fails under default `collapsed` mode, but passes under `any` mode
        let expanded_default = lint_markdown(
            "features/verbosity/overview.md",
            &base_doc("[!example]+ Debug Message Verbosity"),
            &LintConfig::default(),
        );
        assert!(
            expanded_default
                .diagnostics
                .iter()
                .any(|d| d.rule == "collapsible-examples")
        );

        let any_mode_cfg = LintConfig {
            example_collapse_mode: ExampleCollapseMode::Any,
            ..Default::default()
        };
        let expanded_any = lint_markdown(
            "features/verbosity/overview.md",
            &base_doc("[!example]+ Debug Message Verbosity"),
            &any_mode_cfg,
        );
        assert_eq!(expanded_any.diagnostics, Vec::new());
    }

    #[test]
    fn supports_standard_markdown_details_summary_examples_and_example_style_override() {
        let details_doc = "\
---
title: Verbosity — Overview
type: feature-overview
project: demo
feature: verbosity
status: in-progress
created: 2026-12-05
updated: 2026-12-05
tags:
  - demo
---

# Verbosity — Overview

## Overview | Purpose & Scope

Debug messages should define a verbosity level appropriate for the message. Filtering verbose output keeps production logs readable and focused.

## Concepts | Key Terms & Examples

Verbosity controls when diagnostic messages print during runs. Defining levels explicitly separates troubleshooting detail from normal status output.

<details>
<summary>Example: Debug Message Verbosity</summary>

Debug messages help during development while staying quiet in production runs.

</details>

## Usage | How It Works

Pass the verbose flag when debugging a failing task so diagnostic messages appear. Normal runs omit that flag to keep logs clean.

```bash
my-cli run --verbose
```
";

        // Default `example_style = Any` accepts standard Markdown `<details><summary>` blocks
        let report_any = lint_markdown(
            "features/verbosity/overview.md",
            details_doc,
            &LintConfig::default(),
        );
        assert_eq!(report_any.diagnostics, Vec::new());

        // `example_style = Callout` rejects `<details>` when no callout/code block is present
        let callout_only = LintConfig {
            example_style: ExampleStyle::Callout,
            ..Default::default()
        };
        let report_callout = lint_markdown(
            "features/verbosity/overview.md",
            details_doc,
            &callout_only,
        );
        assert!(
            report_callout
                .diagnostics
                .iter()
                .any(|d| d.rule == "require-examples")
        );
    }

    #[test]
    fn counts_section_length_per_h3_entry_and_exempts_question_checklists_and_flags_raw_angle_placeholders() {
        // 1. Multiple H3 entries totaling > 400 words pass when each entry stays under 400 words
        let medium_body = "word ".repeat(180);
        let many_decisions = format!(
            "\
---
title: Demo — Decisions
type: decisions
project: demo
status: in-progress
created: 2026-12-05
updated: 2026-12-05
tags:
  - demo
---

# Demo — Decisions

## Questions | Open Questions

- [ ] Question one?
- [ ] Question two?
- [ ] Question three?
- [ ] Question four?
- [ ] Question five?
- [ ] Question six?
- [ ] Question seven?
- [ ] Question eight?

## Decisions | Recorded Choices

### 2026-12-01 | Decision One

**Context:** {medium_body}done.

**Decision:** Keep each entry concise.

**Trade-offs:** Long context must stay focused.

### 2026-12-02 | Decision Two

**Context:** {medium_body}done.

**Decision:** Count words per H3 entry.

**Trade-offs:** Allows long logs while keeping individual entries readable.

### 2026-12-03 | Decision Three

**Context:** {medium_body}done.

**Decision:** Preserve full-section limits when no H3 exists.

**Trade-offs:** Prose sections still stay concise.
"
        );
        // Legacy checklist test: turn off `question_structure` here so we specifically assert
        // zero `bullet-hygiene` and zero `section-length` diagnostics for 8 checklist items + 3x180w H3s
        let legacy_q_cfg = LintConfig {
            question_structure: Severity::Off,
            ..Default::default()
        };
        let ok_report = lint_markdown("03-decisions.md", &many_decisions, &legacy_q_cfg);
        assert_eq!(
            ok_report.diagnostics,
            Vec::new(),
            "Expected 0 diagnostics for 8 open questions + 3x180-word H3 entries"
        );

        // 2. A single H3 entry exceeding 400 words DOES trigger section-length on that H3 line
        let huge_entry = "word ".repeat(420);
        let oversized_h3 = format!(
            "\
---
title: Demo — Decisions
type: decisions
project: demo
status: in-progress
created: 2026-12-05
updated: 2026-12-05
tags:
  - demo
---

# Demo — Decisions

## Questions | Open Questions

- [ ] Tracked elsewhere.

## Decisions | Recorded Choices

### 2026-12-01 | Oversized Entry

**Context:** {huge_entry}done.
"
        );
        let huge_report = lint_markdown("03-decisions.md", &oversized_h3, &LintConfig::default());
        assert!(
            huge_report
                .diagnostics
                .iter()
                .any(|d| d.rule == "section-length" && d.message.contains("### 2026-12-01 | Oversized Entry"))
        );

        // 3. Bare `<placeholder>` tokens outside code are flagged, while backticked, fenced,
        // `<details><summary>`, HTML comments, and autolinks are allowed
        let placeholder_doc = "\
---
title: Demo — Architecture
type: architecture
project: demo
status: in-progress
created: 2026-12-05
updated: 2026-12-05
tags:
  - demo
---

# Demo — Architecture

## Overview | System Shape

The bootstrap hostname follows ztp-<lowercase serial> during onboarding. Backticked `ztp-<lowercase serial>` and <https://example.com> are safe, and x <= 6 is fine.

<!-- internal note -->

## Components | Core Modules

Each switch reads `<device-id>` from DHCP options. See details below for a safe collapsible tag.

<details>
<summary>Safe HTML Example</summary>

Inside details `<placeholder>` stays safe when backticked.

</details>

## Flow | End-to-End Execution

Requests pass through a single pipeline. Fenced code blocks allow raw `<tag>` freely.

```text
hostname ztp-<lowercase serial>
```

## Boundaries | External Dependencies

All configuration stays local to the vault. Avoid raw <port> placeholders in prose.
";
        let ph_report = lint_markdown("01-architecture.md", placeholder_doc, &LintConfig::default());
        let ph_diags: Vec<&Diagnostic> = ph_report
            .diagnostics
            .iter()
            .filter(|d| d.rule == "raw-angle-placeholders")
            .collect();
        assert_eq!(ph_diags.len(), 2, "unexpected diagnostics: {ph_diags:?}");
        assert!(ph_diags[0].message.contains("<lowercase serial>"));
        assert!(ph_diags[0].hint.contains("`ztp-<lowercase serial>`"));
        assert!(ph_diags[1].message.contains("<port>"));
        assert!(ph_diags[1].hint.contains("`<port>`"));
    }

    #[test]
    fn enforces_strict_decision_structure_on_dated_entries_only() {
        // 1. Valid dated decision in feature implementation alongside a `### Questions | ...` group passes cleanly
        let valid_impl = "\
---
title: Lab Onboarding — Implementation
type: feature-implementation
project: ztp
feature: 01-lab-onboarding
status: in-progress
created: 2026-12-05
updated: 2026-12-07
tags:
  - ztp
---

# Lab Onboarding — Implementation

## Walkthrough | End-to-End Flow

Switches download the target image and apply the base template during onboarding. Each step validates cleanly before saving state.

## Details | Key Files & Edge Cases

The installer prompts depend on release family rather than upgrade direction. Keep lab logs updated after each run.

## Decisions | Choices & Open Questions

Record dated decisions below alongside open questions. Promote project-wide choices to `03-decisions.md`.

### 2026-12-07 | No separate same-family upgrade run on lab 010

**Context:** The ZTP install is proven as a downgrade on lab 010, and the image download ran on 2026-12-05. An upgrade run from 17.15.03 to 17.15.6 was offered.

**Decision:** Owner, 2026-12-07: skip the 17.15.03 upgrade run because it is the same release family. Rejected raising the target to 17.18.04 for a test run.

**Trade-offs:** No lab run has gone upward through ZTP yet. Revisit if the factory version turns out to be 17.15.6 or newer.

### Questions | AAA and RADIUS

<details>
<summary>[ ] [high] Confirm factory image version on new switches.</summary>

**Why:** Determines whether ZTP runs an upgrade or downgrade path.

</details>
";
        let ok_report = lint_markdown(
            "features/01-lab-onboarding/implementation.md",
            valid_impl,
            &LintConfig::default(),
        );
        assert_eq!(ok_report.diagnostics, Vec::new());

        // 2. Missing Trade-offs, wrong order, and unlabelled decision all trigger `decision-structure`
        let bad_decisions = "\
---
title: Demo — Decisions
type: decisions
project: demo
status: in-progress
created: 2026-12-05
updated: 2026-12-07
tags:
  - demo
---

# Demo — Decisions

## Questions | Open Questions

- [ ] Tracked here.

## Decisions | Recorded Choices

### 2026-12-05 | Missing Trade-offs

**Context:** Background context for the first entry.

**Decision:** Picked option A over option B.

### 2026-12-06 | Wrong Order

**Decision:** Put decision first by mistake.

**Context:** Context came second.

**Trade-offs:** Harder to scan quickly.

### 2026-12-07 | Unlabelled Blob

Everything was merged into one plain paragraph without any bold labels. That makes it hard to tell context from trade-offs.
";
        let bad_report = lint_markdown("03-decisions.md", bad_decisions, &LintConfig::default());
        let dec_diags: Vec<&Diagnostic> = bad_report
            .diagnostics
            .iter()
            .filter(|d| d.rule == "decision-structure")
            .collect();
        assert_eq!(dec_diags.len(), 3, "unexpected diagnostics: {dec_diags:?}");
        assert!(dec_diags[0].message.contains("**Trade-offs:**"));
        assert!(dec_diags[1].message.contains("**Context:** -> **Decision:** -> **Trade-offs:**"));
        assert!(
            dec_diags[2]
                .message
                .contains("**Context:**, **Decision:**, **Trade-offs:**")
        );

        // 3. TOML severity override `off` silences `decision-structure`
        let mut off_cfg = LintConfig::default();
        off_cfg.apply_overrides(&LintRuleOverrides {
            decision_structure: Some(Severity::Off),
            ..Default::default()
        });
        let off_report = lint_markdown("03-decisions.md", bad_decisions, &off_cfg);
        assert!(
            !off_report
                .diagnostics
                .iter()
                .any(|d| d.rule == "decision-structure")
        );
    }

    #[test]
    fn enforces_question_structure_with_collapsible_details_and_why() {
        let doc = "\
---
title: Demo — Decisions
type: decisions
project: demo
status: in-progress
created: 2026-12-05
updated: 2026-12-15
tags:
  - demo
---

# Demo — Decisions

## Questions | Open Questions

Track active questions below. Promote durable answers to Decisions.

<details>
<summary>[ ] [high] Valid question with reason?</summary>

**Why:** Blocks production rollout until answered.

</details>

<details>
<summary>[ ] [low] Missing reason inside details?</summary>

</details>

- [ ] Bare legacy checklist question?

## Decisions | Recorded Choices

Record durable choices below with Context, Decision, and Trade-offs.
";
        let report = lint_markdown("03-decisions.md", doc, &LintConfig::default());
        let q_diags: Vec<&Diagnostic> = report
            .diagnostics
            .iter()
            .filter(|d| d.rule == "question-structure")
            .collect();
        assert_eq!(q_diags.len(), 2, "unexpected diagnostics: {q_diags:?}");
        assert!(q_diags[0].message.contains("Missing reason inside details?"));
        assert!(q_diags[0].message.contains("**Why:**"));
        assert!(q_diags[1].message.contains("Bare legacy checklist question?"));
        assert!(q_diags[1].message.contains("[!question]-"));
    }
}
