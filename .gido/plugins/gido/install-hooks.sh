#!/bin/bash
# Install Git hooks for automatic skills sync

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GIT_ROOT="$(git rev-parse --show-toplevel)"
HOOKS_DIR="$GIT_ROOT/.git/hooks"

echo "📦 Installing GIDO Git hooks..."

# Create symlink for pre-commit hook
ln -sf "$SCRIPT_DIR/.githook/pre-commit" "$HOOKS_DIR/pre-commit-gido-sync"

# Add to existing pre-commit or create new
PRE_COMMIT="$HOOKS_DIR/pre-commit"
if [ -f "$PRE_COMMIT" ]; then
    if ! grep -q "gido-sync" "$PRE_COMMIT"; then
        echo "" >> "$PRE_COMMIT"
        echo "# GIDO skills sync" >> "$PRE_COMMIT"
        echo ".git/hooks/pre-commit-gido-sync" >> "$PRE_COMMIT"
        echo "✅ Added to existing pre-commit hook"
    fi
else
    echo "#!/bin/bash" > "$PRE_COMMIT"
    echo "# GIDO skills sync" >> "$PRE_COMMIT"
    echo ".git/hooks/pre-commit-gido-sync" >> "$PRE_COMMIT"
    chmod +x "$PRE_COMMIT"
    echo "✅ Created new pre-commit hook"
fi

echo ""
echo "🎉 Git hooks installed!"
echo "   Skills will auto-sync when committing changes to commands/"
