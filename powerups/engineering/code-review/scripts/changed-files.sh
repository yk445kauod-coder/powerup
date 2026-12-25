#!/bin/sh
# List changed paths without printing file contents.
git diff --name-only "$@"
