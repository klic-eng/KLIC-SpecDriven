#!/bin/bash
# Build script to copy command files to skills directory
# This ensures all skills are discoverable by Claude Code

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
COMMANDS_DIR="$SCRIPT_DIR/commands"
SKILLS_DIR="$SCRIPT_DIR/skills"

echo "🔨 Building GIDO skills..."

# Ensure skills directory exists
mkdir -p "$SKILLS_DIR/chobo"

# Copy all command files to skills directory (overwrite existing)
for cmd_file in "$COMMANDS_DIR"/*.md; do
    if [ -f "$cmd_file" ]; then
        filename=$(basename "$cmd_file")
        cp "$cmd_file" "$SKILLS_DIR/$filename"
        echo "  ✓ $filename"
    fi
done

# Copy chobo subdirectory files
for cmd_file in "$COMMANDS_DIR"/chobo/*.md; do
    if [ -f "$cmd_file" ]; then
        filename=$(basename "$cmd_file")
        cp "$cmd_file" "$SKILLS_DIR/chobo/$filename"
        echo "  ✓ chobo/$filename"
    fi
done

# Count files
CMD_COUNT=$(find "$COMMANDS_DIR" -name "*.md" -type f | wc -l)
SKILL_COUNT=$(find "$SKILLS_DIR" -name "*.md" -type f | wc -l)

echo ""
echo "✅ Build complete!"
echo "   Commands: $CMD_COUNT files"
echo "   Skills:   $SKILL_COUNT files"
echo ""
echo "Note: Run this script after modifying commands/ directory"
echo "      Commit both commands/ and skills/ to git"
