---
id: doc-1
title: writer.md v1 Design Specification
type: specification
created_date: '2026-12-05T16:07:00Z'
updated_date: '2026-12-05T16:14:00Z'
tags:
  - brainstorm
  - spec
  - v1
  - final
---
# writer.md v1 Design Specification

## Goal
Build a Rust CLI tool (`writer.md`) inspired by `backlog.md` that manages standardized project and feature documentation directly inside an Obsidian vault. Primary operators in v1 are AI agents, with clean CLI commands for human viewing and inspection.

The tool acts as a strict contract and guardrail layer so agents cannot dump unstructured walls of text or bullet floods into project notes.

## Locked Decisions

### 1. CLI Identity & Primary Operator
- **CLI command / binary name:** `writer.md` (Rust package `writer-md`, binary `writer.md`).
- **Agent-first** workflow: deterministic, non-interactive commands with actionable line-level validation diagnostics so agents can self-correct before any invalid note reaches the vault.
- Ergonomic read commands (`status`, `list`, `view`, `outline`, `rules`) support both agents (`--plain` / `--json`) and humans.

### 2. Vault & Project Resolution
- **Global config** (e.g., `~/.config/writer-md/config.toml`) points to the Obsidian vault's projects root (supporting both Linux and Windows paths).
- **Lightweight repo pointer** (`.writer.toml`, e.g., `project = "my-app"`) in each code repo enables zero-guesswork auto-targeting.
- `--project <slug>` overrides repo detection from any directory.

### 3. Standardized Folder & File Layout
```text
<vault>/<projects-root>/<project-slug>/
├── 00-overview.md        # Project purpose, stack, feature index
├── 01-architecture.md    # End-to-end system design, components, data flow
├── 02-changelog.md       # Append-only timeline of completed features & releases
├── 03-decisions.md       # Project-wide Open Questions + Decisions (Context -> Decision -> Trade-offs)
├── fixes/                # Non-trivial bug/incident writeups
│   └── YYYY-MM-DD-<slug>.md
└── features/
    └── <feature-slug>/
        ├── overview.md         # What the feature does, concepts + examples
        ├── implementation.md   # End-to-end technical walkthrough, edge cases, feature Decisions & Open Questions
        └── updates.md          # Append-only log of extensions & fixes to this feature
```

### 4. Frontmatter & Required Section Schemas
**Shared Frontmatter (all docs):**
- `title` (string)
- `type` (`project-overview` | `architecture` | `changelog` | `decisions` | `fix` | `feature-overview` | `feature-implementation` | `feature-updates`)
- `project` (string, project slug)
- `status` (`draft` | `in-progress` | `done` | `archived`)
- `created` (`YYYY-MM-DD`)
- `updated` (`YYYY-MM-DD`)
- `tags` (string array)
- `feature` (string, required on all `features/<slug>/*.md` docs)

**Ordered Required `##` Sections per Doc Type:**

| Doc Type | Ordered Required `##` Sections |
| :--- | :--- |
| `00-overview.md` | `Overview | What This Project Does` -> `Stack | Core Technologies` -> `Features | Active & Planned` |
| `01-architecture.md` | `Overview | System Shape` -> `Components | Core Modules` -> `Flow | End-to-End Execution` -> `Boundaries | External Dependencies` |
| `02-changelog.md` | `Changelog | Release & Feature History` *(structured dated entries)* |
| `03-decisions.md` | `Questions | Open Questions` -> `Decisions | Recorded Choices` |
| `fixes/YYYY-MM-DD-<slug>.md` | `Problem | What Broke` -> `Cause | Root Cause` -> `Fix | What Changed` -> `Prevention | Guardrails Added` |
| `features/<slug>/overview.md` | `Overview | Purpose & Scope` -> `Concepts | Key Terms & Examples` -> `Usage | How It Works` |
| `features/<slug>/implementation.md` | `Walkthrough | End-to-End Flow` -> `Details | Key Files & Edge Cases` -> `Decisions | Choices & Open Questions` |
| `features/<slug>/updates.md` | `Updates | Feature History` *(structured dated entries)* |

### 5. Enforcement Model, Severity Tiers & Measurable Rules
- **Hybrid write model:** structured CLI commands for logs, decisions, open questions, fixes, and lifecycle transitions; section-aware editing (`section set`, `section append`) and full-doc `write` gated by a deterministic Rust Markdown AST linter.
- **Severity & customization (Option A):** `error` vs `warn` tiers with built-in defaults compiled into the binary and optional global (`config.toml` / `rules.toml`) and per-project (`.writer.toml`) TOML overrides. Any `error` blocks writes with zero vault changes; `warn` prints diagnostics without blocking (unless `--strict` is set).

**Default AST Lint Rules (Source: Obsidian `project/writer.md/Note Writer.md`):**

| Rule ID | Check | Default Threshold | Default Severity |
| :--- | :--- | :--- | :--- |
| `frontmatter-schema` | Required YAML fields present & valid types | All shared + doc-type fields | `error` |
| `required-sections` | Required `##` sections present in order | Per doc-type schema above | `error` |
| `heading-format` | Every `##` and `###` matches `Category | Clear Title` | Non-empty category & title around `|` | `error` |
| `callout-types` | Only approved Obsidian callouts; reject `**Warning:**` / `**Note:**` bold hacks | `[!tip]`, `[!note]`, `[!warning]`, `[!important]`, `[!example]` | `error` |
| `prose-first` | Narrative sections open with prose (optional 1-sentence `>` lead-in quote allowed), not a bullet list | Applies to narrative `##` sections | `error` |
| `require-examples` | Concept/definition & usage sections include concrete examples | >= 1 fenced code block or `[!example]` callout | `error` |
| `diagram-context` | Diagram code blocks (`mermaid` / diagram fences) have surrounding prose | Explanatory paragraph immediately before or after | `error` |
| `bullet-hygiene` | Prevent bullet floods and mini-essay bullets | Max 6 bullets/list, max 2 nesting levels, max 25 words/bullet | `error` |
| `paragraph-length` | Keep paragraphs focused and readable | 2–5 sentences per paragraph | `warn` |
| `section-length` | Prevent AI info-dumps inside a single section | Max 400 words per `##` section | `warn` |

**Agent-Contract Prose Guidance (`writer.md rules`):**
- One concept per paragraph, opening with the subject being explained.
- Flow: Context -> Explanation -> Outcome.
- Explain *why* something exists, not just *what* it does.
- Simple, direct language; avoid repeating information that already exists.

### 6. Status-Driven Update Lifecycle
- **Project init:** create `00-overview`, `01-architecture`, `02-changelog`, `03-decisions`, and optionally write `.writer.toml`.
- **Feature start:** scaffold `features/<slug>/{overview,implementation,updates}.md`, link from `00-overview.md`, set status `in-progress`.
- **During build/extend:** update `implementation.md` / `overview.md` via section commands, append to `updates.md`, log decisions/questions.
- **Bug/issue fix:** small fix appends to `updates.md`; non-trivial fix creates `fixes/YYYY-MM-DD-<slug>.md`.
- **Feature finish:** `writer.md feature finish <slug>` checks unresolved open questions, requires a changelog summary, updates feature status to `done`, appends summary to `02-changelog.md`, and flags `01-architecture.md` review when indicated.
