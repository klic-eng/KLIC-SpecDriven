#!/usr/bin/env bash
# GIDO Plugin Sync Script
# Usage:
#   sync-plugin.sh           → marketplace → .gido (normal forward sync)
#   sync-plugin.sh --reverse → .gido → marketplace (emergency back-propagation)
#   sync-plugin.sh --check   → dry run drift check only

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MARKETPLACE_DIR="${ROOT_DIR}/marketplace"
SOURCE_DIR="${ROOT_DIR}/marketplace/plugins/gido"
PLUGIN_REF="gido@gido-marketplace"
MIRROR_DIR=""

for candidate in "${ROOT_DIR}/../.gido/plugins/gido" "${ROOT_DIR}/.gido/plugins/gido"; do
  if [[ -d "${candidate}" ]]; then
    MIRROR_DIR="${candidate}"
    break
  fi
done

if [[ ! -d "${SOURCE_DIR}" ]]; then
  echo "ERROR: source not found: ${SOURCE_DIR}" >&2; exit 2
fi
if [[ -z "${MIRROR_DIR}" ]]; then
  echo "ERROR: mirror .gido/plugins/gido not found" >&2; exit 2
fi

MODE="forward"
[[ "${1:-}" == "--reverse" ]] && MODE="reverse"
[[ "${1:-}" == "--check"   ]] && MODE="check"

# ── Helper ────────────────────────────────────────────────────────────────────

ensure_marketplace_and_plugin() {
  echo "  🔌 Ensuring Claude marketplace + plugin..."

  # Rebuild marketplace source skills and .claude-plugin/skills/ so the install
  # picks up the latest commands/ edits (not the previously built cache).
  bash "${SOURCE_DIR}/build-skills.sh" >/dev/null
  local cp_skills="${SOURCE_DIR}/.claude-plugin/skills"
  while IFS= read -r skill_md; do
    local rel_path="${skill_md#${SOURCE_DIR}/skills/}"
    local skill_path="${rel_path%/SKILL.md}"
    local dest="${cp_skills}/${skill_path}/SKILL.md"
    mkdir -p "${cp_skills}/${skill_path}/"
    [[ "$(realpath "$skill_md" 2>/dev/null)" == "$(realpath "$dest" 2>/dev/null)" ]] && continue
    cp "$skill_md" "$dest"
  done < <(find "${SOURCE_DIR}/skills" -name "SKILL.md")
  echo "  ✓ source .claude-plugin/skills/ rebuilt"

  if ! claude plugins marketplace list 2>/dev/null | grep -Fq "gido-marketplace"; then
    claude plugins marketplace add "${MARKETPLACE_DIR}" >/dev/null
    echo "  ✓ marketplace added"
  else
    echo "  ✓ marketplace present"
  fi

  if claude plugins list 2>/dev/null | grep -Fq "❯ ${PLUGIN_REF}"; then
    claude plugins uninstall "${PLUGIN_REF}" >/dev/null
    echo "  ✓ stale plugin cache removed"
  fi

  claude plugins install "${PLUGIN_REF}" >/dev/null
  echo "  ✓ plugin installed"

  # Expose all 81 commands globally via ~/.claude/commands/gido symlink
  # Without this, only root-level skills (~11) appear in global tab-complete
  local cache_commands
  cache_commands="$(claude plugins list 2>/dev/null | grep -o '/[^ ]*gido[^ ]*/[0-9][0-9.]*' | head -1)/commands" || true
  if [[ -z "$cache_commands" || ! -d "$cache_commands" ]]; then
    cache_commands="$(find ~/.claude/plugins/cache/gido-marketplace/gido -maxdepth 2 -name commands -type d 2>/dev/null | head -1)"
  fi
  if [[ -d "$cache_commands" ]]; then
    mkdir -p ~/.claude/commands
    ln -sf "$cache_commands" ~/.claude/commands/gido
    echo "  ✓ ~/.claude/commands/gido → global slash commands ($(find "$cache_commands" -name "*.md" ! -name "SKILL.md" | wc -l | tr -d ' ') cmds)"
  fi
}

do_sync() {
  local SRC="$1" DST="$2"
  echo "Syncing: ${SRC} → ${DST}"

  # Sync non-generated dirs (skip skills/ — rebuilt by build-skills.sh)
  for sub in .claude-plugin agents commands config hooks rules templates build-skills.sh BUILD.md Makefile install-hooks.sh; do
    local s="${SRC}/${sub}" d="${DST}/${sub}"
    [[ -e "$s" ]] || continue
    if [[ -f "$s" ]]; then
      cp "$s" "$d" && echo "  ✓ ${sub}"
    else
      rsync -a --delete "$s/" "$d/" && echo "  ✓ ${sub}/"
    fi
  done

  # Rebuild skills from commands
  echo "  🔨 Rebuilding skills..."
  bash "${DST}/build-skills.sh" 2>&1 | grep -E "^(✅|  ✓|  -)" || true
  echo "  ✓ skills/ rebuilt"

  # Sync shared references (_shared/references/)
  if [[ -d "${SRC}/_shared/references" ]]; then
    mkdir -p "${DST}/_shared/references/"
    rsync -a --delete "${SRC}/_shared/references/" "${DST}/_shared/references/"
    echo "  ✓ _shared/references/"
  fi

  # Sync reference subdirectories (handles nested paths like skills/analyze/learn-full/references/)
  # --delete: clean stale references and broken symlinks in mirror
  while IFS= read -r ref_dir; do
    if [[ -d "$ref_dir" ]]; then
      local rel_path
      rel_path="${ref_dir#${SRC}/skills/}"
      local skill_path="${rel_path%/references}"
      mkdir -p "${DST}/skills/${skill_path}/references/"
      rsync -a --delete "$ref_dir/" "${DST}/skills/${skill_path}/references/"
      echo "  ✓ skills/${skill_path}/references/"
    fi
  done < <(find "${SRC}/skills" -type d -name "references")

  # Sync reference files into .claude-plugin/skills/ for Claude Code cache
  local cp_skills="${DST}/.claude-plugin/skills"
  if [[ -d "$cp_skills" ]]; then
    while IFS= read -r ref_dir; do
      if [[ -d "$ref_dir" ]]; then
        local rel_path="${ref_dir#${SRC}/skills/}"
        local skill_path="${rel_path%/references}"
        mkdir -p "${cp_skills}/${skill_path}/references/"
        rsync -a --delete "$ref_dir/" "${cp_skills}/${skill_path}/references/"
      fi
    done < <(find "${SRC}/skills" -type d -name "references")
    if [[ -d "${SRC}/_shared/references" ]]; then
      mkdir -p "${cp_skills}/_shared/references/"
      rsync -a --delete "${SRC}/_shared/references/" "${cp_skills}/_shared/references/"
    fi
    echo "  ✓ .claude-plugin/skills/ references synced"

    # Sync SKILL.md files into .claude-plugin/skills/ (fixes cache drift)
    while IFS= read -r skill_md; do
      local rel_path="${skill_md#${DST}/skills/}"
      local skill_path="${rel_path%/SKILL.md}"
      local dest="${cp_skills}/${skill_path}/SKILL.md"
      mkdir -p "${cp_skills}/${skill_path}/"
      # Skip if source and dest resolve to the same file (symlink overlap)
      [[ "$(realpath "$skill_md" 2>/dev/null)" == "$(realpath "$dest" 2>/dev/null)" ]] && continue
      cp "$skill_md" "$dest"
    done < <(find "${DST}/skills" -name "SKILL.md")
    echo "  ✓ .claude-plugin/skills/ SKILL.md synced"
  fi

  # Sync manual-only skill SKILL.md files (not built from commands/)
  # Uses find to handle nested directories (e.g., skills/analyze/learn-full/)
  while IFS= read -r skill_md; do
    local rel_path
    rel_path="${skill_md#${SRC}/skills/}"
    local skill_path="${rel_path%/SKILL.md}"
    # Skip only if there's a flat command file (it gets rebuilt by build-skills.sh)
    # Don't skip for directory-only matches: root group skills (e.g. skills/quality/SKILL.md)
    # are manual even when commands/quality/ directory exists
    if [[ -f "${SRC}/commands/${skill_path}.md" ]]; then
      continue
    fi
    mkdir -p "${DST}/skills/${skill_path}/"
    cp "$skill_md" "${DST}/skills/${skill_path}/SKILL.md"
    echo "  ✓ skills/${skill_path}/SKILL.md (manual)"
  done < <(find "${SRC}/skills" -name "SKILL.md")
}

case "$MODE" in
  check)
    bash "${ROOT_DIR}/scripts/check-plugin-drift.sh" 2>&1
    ;;
  forward)
    echo "=== GIDO Plugin Sync: marketplace → .gido ==="
    do_sync "${SOURCE_DIR}" "${MIRROR_DIR}"
    ensure_marketplace_and_plugin
    echo ""
    echo "✅ Forward sync complete"
    echo "   Run: bash GIDO/scripts/check-plugin-drift.sh"
    ;;
  reverse)
    echo "=== GIDO Plugin REVERSE Sync: .gido → marketplace ==="
    echo "⚠️  Use only to back-propagate emergency .gido edits"
    read -p "Confirm reverse sync? [y/N] " -n1 ans </dev/tty || true; echo
    [[ "$ans" =~ ^[Yy]$ ]] || { echo "Aborted"; exit 0; }
    do_sync "${MIRROR_DIR}" "${SOURCE_DIR}"
    echo ""
    echo "✅ Reverse sync complete — commit GIDO/marketplace/ changes"
    ;;
esac
