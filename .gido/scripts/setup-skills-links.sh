#!/bin/bash
# GIDO Skills 심볼릭 링크 설정 스크립트
# Usage: ./setup-skills-links.sh [project_root]

set -e

PROJECT_ROOT="${1:-.}"
CLAUDE_SKILLS="$PROJECT_ROOT/.claude/skills"
GIDO_ROOT="$PROJECT_ROOT/.gido"

echo "🔗 GIDO Skills 링크 설정 시작..."

# 1. .claude/skills 디렉토리 준비
if [ -L "$CLAUDE_SKILLS" ]; then
    echo "  기존 심볼릭 링크 제거: $CLAUDE_SKILLS"
    rm "$CLAUDE_SKILLS"
fi

mkdir -p "$CLAUDE_SKILLS/gido"
cd "$CLAUDE_SKILLS/gido"

# 2. 기존 링크 정리
rm -f core gsd moai sp ecc 2>/dev/null || true

# 3. 심볼릭 링크 생성
echo "  core → main-modules/gido"
ln -s ../../../.gido/main-modules/gido core

echo "  gsd → sub-modules/workflow/get-shit-done"
ln -s ../../../.gido/sub-modules/workflow/get-shit-done gsd

echo "  moai → sub-modules/workflow/moai-adk"
ln -s ../../../.gido/sub-modules/workflow/moai-adk moai

echo "  sp → sub-modules/workflow/superpowers"
ln -s ../../../.gido/sub-modules/workflow/superpowers sp

echo "  ecc → sub-modules/workflow/everything-claude-code"
ln -s ../../../.gido/sub-modules/workflow/everything-claude-code ecc

echo ""
echo "✅ GIDO Skills 링크 설정 완료!"
echo ""
echo "구조:"
echo "  .claude/skills/gido/"
echo "  ├── core/  → GIDO 코어 (commands, skills)"
echo "  ├── gsd/   → Get-Shit-Done 워크플로우"
echo "  ├── moai/  → MoAI 멀티에이전트"
echo "  ├── sp/    → Superpowers 스킬"
echo "  └── ecc/   → Everything Claude Code"
echo ""
echo "네임스페이스: /gido:core:*, /gido:gsd:*, /gido:moai:*, ..."
