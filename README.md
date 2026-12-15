<div align="center">

<img src="assets/icon.svg" alt="writer.md icon" width="132" height="132" />

<h1>writer.md</h1>

An agent-first Rust CLI for structured Markdown documentation.<br/>
Every edit is lint-checked against your writing rules before it touches a file.

<br/>

<img alt="Rust" src="https://img.shields.io/badge/Rust-2024-1c1917?style=for-the-badge&logo=rust&logoColor=white" />
&nbsp;
<img alt="Binary: writer" src="https://img.shields.io/badge/CLI-writer-d97706?style=for-the-badge" />
&nbsp;
<img alt="AST Linter: pulldown-cmark" src="https://img.shields.io/badge/AST%20Linter-15%20rules-1d63ed?style=for-the-badge" />
&nbsp;
<img alt="Markdown" src="https://img.shields.io/badge/Works%20With-Any%20Markdown%20Tool-3aa55d?style=for-the-badge&logo=markdown&logoColor=white" />
&nbsp;
<img alt="Backlog.md friendly" src="https://img.shields.io/badge/Pairs%20With-Backlog.md-555555?style=for-the-badge" />

<br/>
<br/>

</div>

<div align="center">
  <img src="assets/writer-cli.png" alt="writer CLI commands and options" width="760" />
</div>

<br/>

## 💭 Why I made it

AI agents are good at writing code, but bad at keeping documentation readable over time. Left to edit Markdown files directly, they dump walls of bullets, invent a different folder structure in every repository, skip concrete examples, and leave raw placeholders that break rendering.

I built `writer.md` (installed as the `writer` binary) to put a deterministic Rust guardrail between AI agents and my Markdown knowledge base. Code repositories only keep a small `.writer.toml` pointer, while all project notes live in plain YAML-fronted Markdown that opens cleanly in Obsidian, VS Code, Logseq, GitHub, MkDocs, or any editor. Every write runs through a `pulldown-cmark` AST linter in memory first. If a note breaks a rule, nothing is written to disk and the agent gets the exact line number and fix hint to try again.

<br/>

## Install

Requires Rust (`cargo`):

```bash
git clone git@github.com:thein3rovert/writer.md.git
cd writer.md
cargo install --path .
```

This installs the `writer` binary into `~/.cargo/bin/writer`.

## Quick start

1. **Set your Markdown knowledge base root once:**

```bash
writer config set --kb /path/to/your/notes --projects-dir project
# --vault and --root are aliases for --kb
```

2. **Initialize a project and link your code repository:**

```bash
cd /path/to/your/repo
writer init my-app --title "My App" --link
```

Use `--dir` to place a project inside a nested subfolder (saved into `.writer.toml` automatically with `--link`), or `--adopt` when the folder already holds draft notes:

```bash
writer init ztp --dir "work/projects/Network Automation" --link
writer init my-app --adopt --link
```

`--link` writes `.writer.toml` and appends a fenced `WRITER.MD GUIDELINES` block to `AGENTS.md` without touching existing `backlog.md` or team instructions (pass `--no-agents` to skip).

## Project layout

```text
<kb>/<projects_dir>/<project-slug>/
├── 00-overview.md
├── 01-architecture.md
├── 02-changelog.md
├── 03-decisions.md
├── fixes/
│   └── YYYY-MM-DD-<slug>.md
└── features/
    └── 01-<feature-slug>/
        ├── overview.md
        ├── implementation.md
        └── updates.md
```

Feature folders are auto-numbered (`01-`, `02-`, ...) so sidebars sort chronologically, while every CLI command still resolves short unnumbered names like `feature:auth-flow`.

## Core commands

### Orient and read
```bash
writer status --plain
writer question list --plain
writer list --projects --plain
writer outline architecture --plain
writer view overview --section Stack
writer rules --plain
```

### Scaffold and edit (AST lint-gated)
```bash
writer feature new auth-flow --title "Auth Flow"
writer fix new token-expiry --feature auth-flow

writer section set architecture --section Flow < flow.md
writer section append feature:auth-flow/overview --section Usage --content "..."
writer check --strict
```

### Logs, decisions, and feature lifecycle
```bash
writer update add auth-flow --title "Added Refresh Rotation" --summary "..."
writer decision add --title "Ed25519 Tokens" --context "..." --decision "..." --tradeoffs "..."
writer question add "Should retries back off exponentially?" --feature auth-flow --priority high --reason "Prevents thundering-herd spikes on upstream outages."
writer question resolve "back off" --feature auth-flow --answer "Yes, 3 attempts max" --promote-decision "Retry Backoff Policy" --tradeoffs "Caps total wait time while risking early failure during longer outages."
writer question sync   # refreshes the auto-synced feature questions index in 03-decisions.md
writer feature finish auth-flow --summary "Shipped auth flow with refresh rotation."
```

## Writing rules

`writer` enforces 15 deterministic AST lint rules (`error` blocks writes; `warn` prints advisories and blocks under `--strict`):

- **Structure:** required YAML frontmatter (`frontmatter-schema`), ordered H2 sections per doc type (`required-sections`), `Category | Clear Title` headings (`heading-format`), strict `**Context:**` / `**Decision:**` / `**Trade-offs:**` paragraphs on dated decision entries (`decision-structure`), collapsible `> [!question]-` callouts + `**Why:**` reasons on questions (`question-structure`), and synced feature-question index checks against `03-decisions.md` (`questions-index-sync`).
- **Readability:** prose-first narrative openings (`prose-first`), scannable bullet limits on narrative lists with checklists exempt (`bullet-hygiene`), adjacent prose on diagrams (`diagram-context`), sentence bounds (`paragraph-length`), and per-section or per-`###` word budgets (`section-length`).
- **Callouts, placeholders, and examples:** approved callout types with no `**Warning:**` bold hacks (`callout-types`), collapsible `> [!example]- <Title>` callouts (`collapsible-examples`), bare `<placeholder>` detection outside code (`raw-angle-placeholders`), and concrete examples on Concepts, Definitions, and Usage sections via code blocks, `[!example]-` callouts, or `<details><summary>` (`require-examples`).

### Customizing rules in TOML

Override any rule severity (`"error" | "warn" | "off"`) or threshold in `~/.config/writer-md/config.toml`, a sibling `rules.toml`, or a repository's `.writer.toml`:

```toml
project = "my-app"
projects_dir = "work/projects/Network Automation" # optional vault-relative subfolder

[rules]
paragraph_length = "warn"
collapsible_examples = "error"
example_collapse_mode = "collapsed" # "collapsed" | "any"
example_style = "any"               # "any" | "callout" | "details"
raw_angle_placeholders = "error"
decision_structure = "error"
question_structure = "error"
questions_index_sync = "error"
max_bullets_per_list = 6
```

## Pairing with Backlog.md

`writer.md` sits alongside [`backlog.md`](https://github.com/MrLesk/Backlog.md) with a clear split:

- Use **`backlog`** for tasks, acceptance criteria, and execution plans.
- Use **`writer`** for all project, architecture, feature, decision, and fix documentation.

Run `writer instructions --apply` in any existing Backlog.md repo to append the fenced `WRITER.MD GUIDELINES` block into `AGENTS.md` while leaving `BACKLOG.MD GUIDELINES` intact.
