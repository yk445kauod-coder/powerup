#!/bin/sh
# Print review targets without assuming a git diff.
# Usage: review-targets.sh [path ...]
# With paths, prints the paths (recursing into directories).
# Without paths, falls back to changed files in the current worktree.
set -eu

if [ "$#" -eq 0 ]; then
  git diff --name-only
  exit 0
fi

for target in "$@"; do
  if [ -d "$target" ]; then
    find "$target" -type f -not -path '*/.git/*' -print
  else
    printf '%s\n' "$target"
  fi
done
