---
id: TASK-16
title: Fix five real-world linting and log ergonomics issues from production usage
status: Done
assignee: []
created_date: '2026-12-05T21:52:00Z'
updated_date: '2026-12-05T21:56:00Z'
labels:
  - linter
  - lifecycle
  - dx
dependencies: []
modified_files:
  - src/linter.rs
  - src/lifecycle.rs
  - src/reader.rs
  - tests/cli_lifecycle.rs
  - README.md
priority: high
type: bug
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Real-world usage of writer on a production repository surfaced five ergonomics and lint issues: (1) section-length sums entire H2 logs instead of individual `###` entries, (2) `writer decision add` merges Context/Decision/Trade-offs into one long paragraph that trips paragraph-length, (3) open-question checklists hit the 6-item list cap on the 7th question, (4) backdated entries in `updates.md` append below `Feature Started` instead of sorting chronologically, and (5) bare `<placeholder>` tokens outside code break Markdown/Obsidian rendering as unclosed HTML tags.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 `section-length` counts words per `###` subsection when an H2 section contains `###` entries (checking each entry and any lead-in prose individually against `max_section_words`), while preserving full-section counting for H2 sections without `###` entries
- [x] #2 `writer decision add` formats Context, Decision, and Trade-offs as separate labelled paragraphs (`**Context:**`, `**Decision:**`, `**Trade-offs:**`), and `paragraph-length` allows concise 1-sentence structured label paragraphs without false minimum-sentence warnings while still enforcing `max_paragraph_sentences`
- [x] #3 Task/open-question checklists (`- [ ]` / `- [x]`) and `Questions` sections are exempt from `max_bullets_per_list`, allowing 7+ open questions without failing `bullet-hygiene`
- [x] #4 Dated `### YYYY-MM-DD | ...` entries added via `update add`, `decision add`, and `feature finish` are inserted in chronological date order so older dated entries appear before newer entries such as `Feature Started`
- [x] #5 New `raw-angle-placeholders` lint rule (default `error`, TOML-configurable) flags bare `<placeholder>` tokens outside code fences and inline code (such as `ztp-<lowercase serial>`) while allowing `<details>`, `<summary>`, safe inline tags, HTML comments, and autolinks, with actionable backtick fix hints
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Update `src/linter.rs`: (a) store heading/line on `SectionBlock::SubHeading` and count `section-length` per `###` subsection when present; (b) track `is_structured_label` on `SectionBlock::Paragraph` to skip min-sentence floor on `**Context:**`/`**Decision:**`/`**Trade-offs:**` while preserving max-sentence check; (c) track `task_item_count` on `ActiveList` and exempt pure task checklists and `Questions` sections from `max_bullets_per_list`; (d) add `raw_html_placeholders` (`raw-angle-placeholders`) rule with TOML override support.
2. Update `src/lifecycle.rs`: (a) format `writer decision add` with separate labelled paragraphs (`**Context:**`, `**Decision:**`, `**Trade-offs:**`); (b) add chronological `insert_dated_subsection_in_order` helper and use it in `add_feature_update`, `add_decision`, and `finish_feature`.
3. Update `src/reader.rs` to expose `raw-angle-placeholders` in `writer rules` and mention it in `writer instructions`.
4. Add unit and CLI integration tests covering all five fixes and verify zero false positives across all existing vault notes.
5. Run cargo test, cargo clippy, reinstall `writer`, document & finish `11-linter-and-log-fixes`, finalize TASK-16, commit, and push.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implemented all five production fixes: (1) per-H3 word budget in section-length when H3 subsections exist, (2) separate labelled paragraphs in writer decision add with min-sentence floor exemption for structured labels, (3) task-checklist and Questions exemption from max_bullets_per_list, (4) chronological insertion of dated H3 entries in updates.md, changelog, and decisions, and (5) raw-angle-placeholders lint rule catching bare <placeholder> tags outside code. Verified 44 passing tests, zero clippy warnings, updated release binary, 37/37 strict pass on writer.md, and 62 files checked on ztp (0 errors, 1 real 417-word H3 warning).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Resolved all five production linting and log ergonomics issues from real-world usage across src/linter.rs, src/lifecycle.rs, and src/reader.rs. Verified with 44 passing tests, clean clippy, reinstalled release binary, and live checks across both writer.md (37 files, 0 errors, 0 warnings) and ztp (62 files, 0 errors).
<!-- SECTION:FINAL_SUMMARY:END -->
