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
  # Copy and strip gido: prefix from name field (commands/ use full path, skills/ use local name)
  sed 's/^name: gido:/name: /' "$cmd_file" > "$skill_dir/SKILL.md"
  echo "  ✓ ${rel_path} -> ${skill_dir#$SKILLS_DIR/}/SKILL.md"
  built_count=$((built_count + 1))
done

cmd_count=$(find "$COMMANDS_DIR" -name "*.md" -type f ! -name 'SKILL.md' | wc -l | tr -d ' ')
skill_count=$(find "$SKILLS_DIR" -name 'SKILL.md' -type f | wc -l | tr -d ' ')

echo ""
echo "✅ Build complete!"
echo "   Commands: $cmd_count files"
echo "   Skills:   $skill_count files"
echo "   Built:    $built_count files"
