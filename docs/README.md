# Rusty Marko documentation

Rusty Marko is a desktop editor for Markdown files, as lightweight as a notepad, written in Rust.
Markdown is rendered **as you type**: `## Title` immediately becomes a heading, `**text**` becomes bold,
and the saved file is always plain, standard Markdown.

## Index

| Document | Content |
|---|---|
| [roadmap.md](roadmap.md) | Milestones, features, tasks, progress and development log |
| [git-workflow.md](git-workflow.md) | Branches, naming, merges, commits |
| [releasing.md](releasing.md) | Versions, changelog, release procedure, GitHub releases |
| [project-structure.md](project-structure.md) | Folder layout and module responsibilities |
| [coding-guidelines.md](coding-guidelines.md) | Coding rules, testing, quality |
| [tech-stack.md](tech-stack.md) | Chosen libraries and the reasons behind them |
| [markdown-support.md](markdown-support.md) | Supported Markdown syntax and live rendering behavior |

## Golden rules

1. Every piece of work starts from an item in the [roadmap](roadmap.md) and has its own branch.
2. No direct work on `main` or `develop`: always go through a branch and a merge.
3. Before every merge, `cargo fmt`, `cargo clippy` and `cargo test` must pass.
4. When a task or feature is done, the roadmap is updated in the same merge.
5. When a decision changes (library, structure, rule), the related document is updated.
6. All Markdown files are written in **English**.
