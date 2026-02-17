#!/bin/sh
# GIDO Pre-Commit Hook - Quality gate + skills sync
# Source: .gido/hooks/git/pre-commit.sh
# Linked from: .git/hooks/pre-commit

# 1. Quality gate (기본 모드: 시크릿만 차단, --strict로 엄격 모드)
gido check gate check || {
    echo "⚠️  시크릿 하드코딩 등 치명적 이슈가 발견되었습니다"
    echo "Run 'gido check gate check' for details"
    echo "Tip: 엄격 검사는 'gido check gate check --strict'"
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
