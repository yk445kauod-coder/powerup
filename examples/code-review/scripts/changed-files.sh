#!/bin/sh
set -eu
git diff --name-only "${1:-HEAD~1}" 2>/dev/null || git status --short
