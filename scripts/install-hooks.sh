#!/bin/sh
# Turns on the repository's git hooks (.githooks/): formatting is checked before each commit,
# and formatting, clippy and tests (the CI checks) before each push. Once per clone.
set -e
cd "$(git rev-parse --show-toplevel)"
git config core.hooksPath .githooks
echo "Git hooks on: .githooks/pre-commit and .githooks/pre-push."
