#!/bin/bash
# Install Git hooks - creates symlinks from .git/hooks/ to .gido/hooks/git/
set -e

GIT_ROOT="$(git rev-parse --show-toplevel)"
HOOKS_SRC="$GIT_ROOT/.gido/hooks/git"
HOOKS_DST="$GIT_ROOT/.git/hooks"

echo "📦 Installing GIDO Git hooks..."

# pre-commit
if [ -f "$HOOKS_SRC/pre-commit.sh" ]; then
    ln -sf "$HOOKS_SRC/pre-commit.sh" "$HOOKS_DST/pre-commit"
    echo "  ✅ pre-commit → .gido/hooks/git/pre-commit.sh"
fi

# pre-push
if [ -f "$HOOKS_SRC/pre-push.sh" ]; then
    ln -sf "$HOOKS_SRC/pre-push.sh" "$HOOKS_DST/pre-push"
    echo "  ✅ pre-push → .gido/hooks/git/pre-push.sh"
fi

# Clean up legacy
rm -f "$HOOKS_DST/pre-commit-gido-sync"

echo ""
echo "🎉 Git hooks installed!"
echo "   All hooks managed in .gido/hooks/git/"
