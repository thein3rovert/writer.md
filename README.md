# writer.md

Agent-first Rust CLI (`writer`) for managing standardized Markdown project and feature documentation across any Markdown knowledge base (Obsidian, VS Code, Logseq, Foam, GitHub, MkDocs, or plain folders).

Every mutating command validates the full document through a deterministic `pulldown-cmark` Markdown AST linter before writing to disk—so AI agents get line-level fix hints instead of writing messy, inconsistent notes.

![writer CLI](assets/writer-cli.png)

## Install

Requires Rust (`cargo`):

```bash
git clone git@github.com:thein3rovert/writer.md.git
cd writer.md
cargo install --path .
```

This installs the `writer` binary into `~/.cargo/bin/writer`.

## Quick Start

1. **Set your Markdown knowledge base root once:**

```bash
writer config set --kb /path/to/your/notes --projects-dir project
# (`--vault` and `--root` are aliases for `--kb`)
```

2. **Initialize a project and link your code repository:**

```bash
cd /path/to/your/repo
writer init my-app --title "My App" --link
```

Use `--dir` to place a project inside a nested vault subdirectory (persisted into `.writer.toml` automatically when paired with `--link`), or `--adopt` if the project folder already exists with draft notes:

```bash
writer init ztp --dir "work/projects/Network Automation" --link
writer init my-app --adopt --link
```

`--link` writes a lightweight `.writer.toml` pointer and appends a fenced `WRITER.MD GUIDELINES` block to `AGENTS.md` (preserving any existing `backlog.md` or team instructions; pass `--no-agents` to skip).

## Project Layout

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

## Core Commands

### Orient & Read
```bash
writer status --plain
writer list --projects --plain
writer outline architecture --plain
writer view overview --section Stack
writer rules --plain
```

### Scaffold & Edit (AST Lint-Gated)
```bash
writer feature new auth-flow --title "Auth Flow"
writer fix new token-expiry --feature auth-flow

writer section set architecture --section Flow < flow.md
writer section append feature:auth-flow/overview --section Usage --content "..."
writer check --strict
```

### Structured Logs, Decisions & Lifecycle
```bash
writer update add auth-flow --title "Added Refresh Rotation" --summary "..."
writer decision add --title "Ed25519 Tokens" --context "..." --decision "..." --tradeoffs "..."
writer question add "Should retries back off exponentially?" --feature auth-flow
writer question resolve "back off" --feature auth-flow --answer "Yes, 3 attempts max" --promote-decision "Retry Backoff Policy"
writer feature finish auth-flow --summary "Shipped auth flow with refresh rotation."
```

## Enforced Writing Standards

`writer` enforces 12 deterministic AST lint rules (`error` blocks writes; `warn` reports advisories and blocks under `--strict`):

- **Structure:** required YAML frontmatter (`frontmatter-schema`), ordered H2 sections per doc type (`required-sections`), and `Category | Clear Title` headings (`heading-format`).
- **Readability:** prose-first narrative openings (`prose-first`), scannable bullet limits on narrative lists while allowing open-question checklists (`bullet-hygiene`), adjacent prose on diagrams (`diagram-context`), sentence bounds (`paragraph-length`), and per-section / per-`###` word budgets (`section-length`).
- **Callouts, Placeholders & Examples:** approved callout types with no `**Warning:**` bold hacks (`callout-types`), collapsible `> [!example]- <Title>` callouts (`collapsible-examples`), bare `<placeholder>` detection outside code (`raw-angle-placeholders`), and concrete examples on Concepts/Definitions/Usage sections via code blocks, `[!example]-` callouts, or `<details><summary>` (`require-examples`).

### Customizing Rules in TOML

Override any rule severity (`"error" | "warn" | "off"`) or threshold in `~/.config/writer-md/config.toml`, a sibling `rules.toml`, or a repo's `.writer.toml`:

```toml
project = "my-app"

[rules]
paragraph_length = "warn"
collapsible_examples = "error"
example_collapse_mode = "collapsed" # "collapsed" | "any"
example_style = "any"               # "any" | "callout" | "details"
max_bullets_per_list = 6
```

## Pairing with Backlog.md

`writer.md` is designed to sit cleanly alongside [`backlog.md`](https://github.com/MrLesk/Backlog.md):

- Use **`backlog`** for tasks, acceptance criteria, and execution plans.
- Use **`writer`** for all project, architecture, feature, decision, and fix documentation.

Run `writer instructions --apply` in any existing Backlog.md repo to append the fenced `WRITER.MD GUIDELINES` block cleanly into `AGENTS.md` without touching `BACKLOG.MD GUIDELINES`.
