# Git workflow

We use a simplified **Git Flow** with three branch levels:
`develop` → **feature** → **task** (sub-branch).

```
main ─────────────●──────────────────────────●────────  (releases only, tagged vX.Y.Z)
                   \                        /
develop ────────────●──────●───────────────●──────────  (integration)
                     \    /                 \
feature/03-markdown-parser ●──●──●           ...
                       \   /  \  /
task/03.1-pulldown-wrapper ●    ●  task/03.2-span-model
```

## Permanent branches

| Branch | Purpose | Who writes to it |
|---|---|---|
| `main` | Released code. Every commit on `main` is a tagged version. | Only merges from `develop` (or `hotfix/*`) |
| `develop` | Integration: contains every finished feature. Must always build. | Only merges from `feature/*` |

## Temporary branches

| Type | Name | Branches off | Merges into |
|---|---|---|---|
| Feature | `feature/<ID>-<name>` | `develop` | `develop` |
| Task (sub-branch) | `task/<ID>.<n>-<name>` | its `feature/*` | its `feature/*` |
| Fix on develop | `fix/<name>` | `develop` | `develop` |
| Hotfix on a release | `hotfix/<version>-<name>` | `main` | `main` **and** `develop` |

- `<ID>` is the feature identifier in the [roadmap](roadmap.md) (e.g. `03`), `<n>` is the task number (e.g. `03.2`).
- Names are lowercase, words separated by `-`. Examples:
  `feature/03-markdown-parser`, `task/03.2-span-model`.

> **Why `task/` instead of `feature/03-markdown-parser/span-model`?**
> Git cannot hold a branch `a/b` and a branch `a/b/c` at the same time: the first would have to be both a file
> and a directory inside `.git/refs`. A different prefix for tasks avoids the problem.

## Feature lifecycle

```sh
# 1. Create the feature from develop
git switch develop && git pull
git switch -c feature/03-markdown-parser

# 2. Create a task from the feature
git switch -c task/03.1-pulldown-wrapper
# ... work and commit ...

# 3. Task done: merge it into the feature
git switch feature/03-markdown-parser
git merge --no-ff task/03.1-pulldown-wrapper
git branch -d task/03.1-pulldown-wrapper

# 4. Repeat 2-3 for every task of the feature

# 5. Feature done (all tasks closed, roadmap updated): merge it into develop
git switch develop
git merge --no-ff feature/03-markdown-parser
git branch -d feature/03-markdown-parser
```

Once the repository is on GitHub, steps 3 and 5 happen through a Pull Request instead of a local merge.

### Rules

- Always use `--no-ff`: every task and feature stays visible in the history as its own block.
- If `develop` moves on while a feature is open, merge `develop` into the feature (`git merge develop`)
  before the final merge, and resolve conflicts there.
- A task must be small: ideally a few hours to a couple of days of work.
- A branch is deleted after it is merged.

## Pre-merge checklist

- [ ] `cargo fmt --check` reports no differences
- [ ] `cargo clippy --all-targets -- -D warnings` reports no warnings
- [ ] `cargo test` passes
- [ ] The app starts (`cargo run`) and the change has been tried by hand
- [ ] [roadmap.md](roadmap.md) updated (checkboxes, status, development log)

## Commit messages

[Conventional Commits](https://www.conventionalcommits.org/) format:

```
<type>(<scope>): <short description in the imperative mood>
```

| Type | When |
|---|---|
| `feat` | New functionality |
| `fix` | Bug fix |
| `refactor` | Code change that does not alter behavior |
| `test` | Adding or changing tests |
| `docs` | Documentation only |
| `style` | Formatting, no logic change |
| `perf` | Performance improvement |
| `chore` | Build, dependencies, configuration |

Examples: `feat(markdown): map heading spans to text styles`, `docs(roadmap): close task 03.1`.

## Releases

1. When a roadmap milestone is complete, merge `develop` into `main`.
2. Update `version` in `Cargo.toml` and create the tag: `git tag -a v0.1.0 -m "v0.1.0"`.
3. Versions follow [SemVer](https://semver.org/): while below `1.0.0`, the minor version (`0.X.0`)
   matches a milestone.
