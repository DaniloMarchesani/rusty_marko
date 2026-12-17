# Releasing

How versions are numbered, how the changelog is kept, and how a release is made.

## Versions

- [Semantic Versioning](https://semver.org/): `MAJOR.MINOR.PATCH`.
- One version for the whole workspace: `[workspace.package] version` in the root `Cargo.toml`; every crate
  uses `version.workspace = true`.
- Below `1.0.0`, the minor version matches a roadmap milestone (`0.1.0` = M1, `0.2.0` = M2…); a patch
  (`0.1.1`) only fixes bugs.
- Every release is an annotated tag `vX.Y.Z` on `main`.

## Changelog

[`CHANGELOG.md`](../CHANGELOG.md) follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/):

- It is written for **users**: what changed for them, not how the code changed.
- Sections per version: `Added`, `Changed`, `Fixed` (and `Removed`, `Security` when needed).
- `## [Unreleased]` at the top collects changes not released yet. **Every feature or fix that users can
  notice adds a line there in its own merge** (see the pre-merge checklist in [git-workflow.md](git-workflow.md)).
- At release time `Unreleased` becomes `## [X.Y.Z] - YYYY-MM-DD` and a new empty `Unreleased` starts.

Optional: [git-cliff](https://git-cliff.org/) drafts a section from the Conventional Commits since the last
tag, using [`cliff.toml`](../cliff.toml). Use it to check nothing was forgotten, then rewrite the lines for
users:

```sh
cargo install git-cliff        # once
git cliff --unreleased --tag v0.2.0
```

## Making a release

Releases go through a `release/X.Y.Z` branch, so `develop` keeps moving while the release is prepared.

```sh
# 1. From an up-to-date develop
git switch develop
git switch -c release/0.2.0

# 2. Prepare
#    - Cargo.toml: [workspace.package] version = "0.2.0"
#    - cargo check            (updates Cargo.lock)
#    - CHANGELOG.md: Unreleased → [0.2.0] - date; update the links at the bottom
#    - docs/roadmap.md: milestone status and a development log row
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
git commit -am "chore(release): 0.2.0"

# 3. Publish on main and tag
git switch main
git merge --no-ff release/0.2.0 -m "Release v0.2.0"
git tag -a v0.2.0 -m "v0.2.0"

# 4. Bring the release commit back to develop, then clean up
git switch develop
git merge --no-ff release/0.2.0
git branch -d release/0.2.0
```

Only bug fixes, version and changelog changes go on a release branch; features wait for the next one.

A bug found in a released version is fixed on `hotfix/<name>` from `main`, released as a patch
(`0.2.1`) with the same steps 2-4.

## On GitHub

Once the repository is on GitHub:

The repository is [DaniloMarchesani/rusty_marko](https://github.com/DaniloMarchesani/rusty_marko).

1. Keep the compare links at the bottom of `CHANGELOG.md` up to date at each release.
2. Push the permanent branches and the tags:

   ```sh
   git push -u origin main develop
   git push origin --tags
   ```

3. For each tag, create a GitHub Release whose notes are that version's changelog section:

   ```sh
   gh release create v0.1.0 --title "v0.1.0" --notes-file <(sed -n '/^## \[0.1.0\]/,/^## \[/p' CHANGELOG.md | sed '$d')
   ```

Planned, with CI (roadmap F15 · Distribution):

- [dist](https://axodotdev.github.io/cargo-dist/) builds the macOS (and later Windows/Linux) binaries
  on every `v*` tag and attaches them to the GitHub Release.
- [release-plz](https://release-plz.dev/) can later open a "release PR" that bumps the version and drafts
  the changelog automatically from Conventional Commits.
