#!/bin/sh
# GIDO Pre-Commit Hook - Quality gate + skills sync
# Source: .gido/hooks/git/pre-commit.sh
# Linked from: .git/hooks/pre-commit

# 1. Quality gate (secrets check)
gido check gate check --max-critical 0 --continue-on-fail || {
    echo "⚠️  Critical issues found (secrets, etc.)"
    echo "Run 'gido check gate check' for details"
    exit 1
}

# 2. Skills sync (commands/ → skills/)
GIDO_ROOT="$(git rev-parse --show-toplevel)"
SYNC_SCRIPT="$GIDO_ROOT/.gido/hooks/scripts/build-skills.sh"

if git diff --cached --name-only | grep -q "^\.gido/plugins/gido/commands/"; then
    if [ -x "$SYNC_SCRIPT" ]; then
        echo "🔄 Commands changed, syncing to skills/..."
        cd "$GIDO_ROOT/.gido/plugins/gido" && "$SYNC_SCRIPT"
        git add skills/
        echo "✅ Skills synced and added to commit"
    fi
fi
