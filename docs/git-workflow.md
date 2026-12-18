# Git workflow

We use a simplified **Git Flow** with three branch levels:
`develop` → **feature** → **task** (sub-branch).

```
main ───────●───────────────────────────────●──────  (releases only, tagged vX.Y.Z)
             \                             /
develop ──────●───────────●───────────────●────────  (integration)
               \         /                 \
feat/parser     ●──●──●──●                  ...
                 \ /  \ /
     parser/core  ●    ●  parser/spans
```

## Branch names

Short, lowercase, words separated by `-`, readable at a glance:

| Type | Pattern | Branches off | Merges into | Example |
|---|---|---|---|---|
| Feature | `feat/<area>` | `develop` | `develop` | `feat/parser` |
| Task | `<area>/<task>` | `feat/<area>` | `feat/<area>` | `parser/spans` |
| Fix on develop | `fix/<name>` | `develop` | `develop` | `fix/title-flicker` |
| Release | `release/<version>` | `develop` | `main` **and** `develop` | `release/0.2.0` |
| Hotfix on a release | `hotfix/<name>` | `main` | `main` **and** `develop` | `hotfix/save-crash` |

- `<area>` is one short word (two at most) naming the feature: `shell`, `editor`, `parser`, `render`, `files`...
  The list lives in the [roadmap](roadmap.md).
- `<task>` says what the task does, in one or two words: `theme`, `undo`, `open-save`.
- A task branch reads as "*area* / *what*": `editor/undo` is the undo task of the editor feature.
- Roadmap IDs (`F02`, `02.3`) are not part of branch names.
- An `<area>` can never be `feat`, `fix`, `hotfix`, `main` or `develop`.

> **Why not `feat/parser/spans`?**
> Git cannot hold a branch `a/b` and a branch `a/b/c` at the same time: the first would have to be both a file
> and a directory inside `.git/refs`. Using the area as the task prefix avoids the problem.

## Permanent branches

| Branch | Purpose | Who writes to it |
|---|---|---|
| `main` | Released code. Every commit on `main` is a tagged version. | Only merges from `release/*` (or `hotfix/*`) |
| `develop` | Integration: contains every finished feature. Must always build. | Only merges from `feat/*`, `fix/*`, `release/*` and `hotfix/*` |

## Feature lifecycle

```sh
# 1. Create the feature from develop
git switch develop
git switch -c feat/parser

# 2. Create a task from the feature
git switch -c parser/core
# ... work and commit ...

# 3. Task done: merge it into the feature
git switch feat/parser
git merge --no-ff parser/core
git branch -d parser/core

# 4. Repeat 2-3 for every task of the feature

# 5. Feature done (all tasks closed, roadmap updated): merge it into develop
git switch develop
git merge --no-ff feat/parser
git branch -d feat/parser
```

Once the repository is on GitHub, steps 3 and 5 happen through a Pull Request instead of a local merge.

### Rules

- Always use `--no-ff`: every task and feature stays visible in the history as its own block.
- If `develop` moves on while a feature is open, merge `develop` into the feature (`git merge develop`)
  before the final merge, and resolve conflicts there.
- A task must be small: ideally a few hours to a couple of days of work.
- A branch is deleted after it is merged.

## Automatic checks

Git hooks in `.githooks/`, turned on once per clone with `./scripts/install-hooks.sh`:

| Hook | When | Checks | Time |
|---|---|---|---|
| `pre-commit` | every commit | `cargo fmt --check` | under a second |
| `pre-push` | every push | fmt, clippy `-D warnings`, `cargo test`: the CI checks | seconds; longer after big changes, which recompile |

A failing check stops the commit or push. `pre-push` checks the working tree, so uncommitted changes are
checked too (it warns). `--no-verify` skips the hooks, only for emergencies. GitHub CI (`ci.yml`) runs
the same checks again on every push and pull request, for clones without the hooks.

## Pre-merge checklist

- [ ] `cargo fmt --check` reports no differences
- [ ] `cargo clippy --all-targets -- -D warnings` reports no warnings
- [ ] `cargo test` passes
- [ ] The app starts (`cargo run`) and the change has been tried by hand
- [ ] [roadmap.md](roadmap.md) updated (checkboxes, status, development log)
- [ ] Changes users can notice have a line under `Unreleased` in [CHANGELOG.md](../CHANGELOG.md)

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

Examples: `feat(markdown): map heading spans to text styles`, `docs(roadmap): close parser/core`.

## Releases

When a roadmap milestone is complete, it is released from a `release/X.Y.Z` branch: version bump and
changelog there, then a merge into `main` with a `vX.Y.Z` tag, and `main` merged back into `develop`.
The full procedure, versioning rules and changelog rules are in [releasing.md](releasing.md).

## History

Branches merged before 2026-12-17 used the older `feature/<ID>-<name>` and `task/<ID>.<n>-<name>` names;
they still appear that way in old merge commits.
