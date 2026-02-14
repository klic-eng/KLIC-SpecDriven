#!/bin/sh
# GIDO Pre-Push Hook - Full quality gate
# Source: .gido/hooks/git/pre-push.sh

echo "Running quality gate before push..."
gido check gate check --continue-on-fail

# Note: do not block push here.
# The quality gate still prints a full report and should be enforced in CI.
echo "✓ Quality gate completed"
