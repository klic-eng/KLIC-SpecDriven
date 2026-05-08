#!/bin/bash
# Build script to materialize command files into Claude Code skill layout.

set -euo pipefail
shopt -s nullglob globstar

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
COMMANDS_DIR="$SCRIPT_DIR/commands"
SKILLS_DIR="$SCRIPT_DIR/skills"

echo "🔨 Building GIDO skills..."

legacy_files=(
  "$SKILLS_DIR"/*.md
  "$SKILLS_DIR"/chobo/*.md
)
for legacy_file in "${legacy_files[@]}"; do
  if [ -f "$legacy_file" ]; then
    rm -f "$legacy_file"
    echo "  - removed legacy $(realpath --relative-to="$SCRIPT_DIR" "$legacy_file")"
  fi
done

built_count=0
declare -A built_paths
for cmd_file in "$COMMANDS_DIR"/**/*.md "$COMMANDS_DIR"/*.md; do
  if [ ! -f "$cmd_file" ]; then
    continue
  fi

  rel_path="${cmd_file#$COMMANDS_DIR/}"
  if [ "$rel_path" = "SKILL.md" ]; then
    continue
  fi

  skill_dir="$SKILLS_DIR/${rel_path%.md}"
  # Dedup by path (prevents double-build from overlapping globs)
  if [[ -n "${built_paths[$skill_dir]:-}" ]]; then
    continue
  fi
  built_paths["$skill_dir"]=1

  mkdir -p "$skill_dir"
  cp "$cmd_file" "$skill_dir/SKILL.md"
  echo "  ✓ ${rel_path} -> ${skill_dir#$SKILLS_DIR/}/SKILL.md"
  built_count=$((built_count + 1))
done

cmd_count=$(find "$COMMANDS_DIR" -name "*.md" -type f ! -name 'SKILL.md' | wc -l | tr -d ' ')
skill_count=$(find "$SKILLS_DIR" -name 'SKILL.md' -type f | wc -l | tr -d ' ')

# Remove .claude-plugin/commands if present — skills/ is the sole skill source
CLAUDE_PLUGIN_COMMANDS="$SCRIPT_DIR/.claude-plugin/commands"
if [ -L "$CLAUDE_PLUGIN_COMMANDS" ] || [ -d "$CLAUDE_PLUGIN_COMMANDS" ]; then
  rm -rf "$CLAUDE_PLUGIN_COMMANDS"
  echo "🗑  removed .claude-plugin/commands (skills/ is the sole source)"
fi

# Ensure .claude-plugin/skills is a symlink to ../skills (not a separate directory)
CLAUDE_PLUGIN_SKILLS="$SCRIPT_DIR/.claude-plugin/skills"
if [ ! -L "$CLAUDE_PLUGIN_SKILLS" ]; then
  echo ""
  echo "🔗 Fixing .claude-plugin/skills symlink..."
  # Copy any unique files from the stale directory before removing
  if [ -d "$CLAUDE_PLUGIN_SKILLS" ]; then
    for entry in "$CLAUDE_PLUGIN_SKILLS"/*/; do
      dir_name="$(basename "$entry")"
      if [ ! -d "$SKILLS_DIR/$dir_name" ]; then
        cp -r "$entry" "$SKILLS_DIR/$dir_name"
        echo "   rescued: $dir_name"
      fi
    done
    rm -rf "$CLAUDE_PLUGIN_SKILLS"
  fi
  ln -s ../skills "$CLAUDE_PLUGIN_SKILLS"
  echo "   ✓ .claude-plugin/skills -> ../skills"
fi

echo ""
echo "✅ Build complete!"
echo "   Commands: $cmd_count files"
echo "   Skills:   $skill_count files"
echo "   Built:    $built_count files"
