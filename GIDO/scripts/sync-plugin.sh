#!/usr/bin/env bash
# GIDO Plugin Sync Script
# Usage:
#   sync-plugin.sh           → marketplace → .gido (normal forward sync)
#   sync-plugin.sh --reverse → .gido → marketplace (emergency back-propagation)
#   sync-plugin.sh --check   → dry run drift check only

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SOURCE_DIR="${ROOT_DIR}/marketplace/plugins/gido"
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
}

case "$MODE" in
  check)
    bash "${ROOT_DIR}/scripts/check-plugin-drift.sh" 2>&1
    ;;
  forward)
    echo "=== GIDO Plugin Sync: marketplace → .gido ==="
    do_sync "${SOURCE_DIR}" "${MIRROR_DIR}"
    echo ""
    echo "✅ Forward sync complete"
    echo "   Run: bash GIDO/scripts/check-plugin-drift.sh"
    ;;
  reverse)
    echo "=== GIDO Plugin REVERSE Sync: .gido → marketplace ==="
    echo "⚠️  Use only to back-propagate emergency .gido edits"
    read -p "Confirm reverse sync? [y/N] " -n1 ans; echo
    [[ "$ans" =~ ^[Yy]$ ]] || { echo "Aborted"; exit 0; }
    do_sync "${MIRROR_DIR}" "${SOURCE_DIR}"
    echo ""
    echo "✅ Reverse sync complete — commit GIDO/marketplace/ changes"
    ;;
esac
