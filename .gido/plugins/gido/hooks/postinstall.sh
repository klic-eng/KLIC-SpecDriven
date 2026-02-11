#!/bin/bash
# GIDO Plugin Postinstall Hook
# 플러그인 설치 후 전역 스킬 복사 및 gido init 안내

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SKILLS_SRC="$SCRIPT_DIR/../skills"
GLOBAL_SKILLS="$HOME/.claude/skills/gido"

echo ""
echo "╔═══════════════════════════════════════════════════════════════╗"
echo "║  🙏 GIDO 플러그인 설치 완료!                                  ║"
echo "╠═══════════════════════════════════════════════════════════════╣"
echo "║                                                               ║"
echo "║  전역 스킬 설치 중...                                        ║"
echo "╚═══════════════════════════════════════════════════════════════╝"
echo ""

# Create global skills directory
mkdir -p "$GLOBAL_SKILLS"

# Copy all skills to global directory
if [ -d "$SKILLS_SRC" ]; then
    cp -r "$SKILLS_SRC"/* "$GLOBAL_SKILLS/" 2>/dev/null || true

    # Count installed skills
    SKILL_COUNT=$(find "$GLOBAL_SKILLS" -name "*.md" -type f | wc -l)

    echo "✅ 전역 스킬 설치 완료!"
    echo "   위치: $GLOBAL_SKILLS"
    echo "   스킬 수: $SKILL_COUNT"
    echo ""
else
    echo "⚠ 스펙 디렉토리를 찾을 수 없습니다: $SKILLS_SRC"
    echo ""
fi

echo "╔═══════════════════════════════════════════════════════════════╗"
echo "║  플러그인 기능:                                               ║"
echo "╠═══════════════════════════════════════════════════════════════╣"
echo "║    • /gido:spec   - 스펙 작성 (EARS + RFC 2119)              ║"
echo "║    • /gido:plan   - 구현 계획                                 ║"
echo "║    • /gido:tdd    - TDD 구현                                  ║"
echo "║    • /gido:verify - 검증                                      ║"
echo "║    • /gido:chobo  - 초보자용 PDCA 스펙 (PM/기획자)           ║"
echo "╠═══════════════════════════════════════════════════════════════╣"
echo "║  📦 프로젝트 초기화                                           ║"
echo "╚═══════════════════════════════════════════════════════════════╝"
echo ""

# gido CLI 설치 확인
if command -v gido &> /dev/null; then
    echo "✓ gido CLI 발견: $(which gido)"
    echo ""
    echo "프로젝트에서 GIDO를 사용하려면:"
    echo "  cd your-project"
    echo "  gido init ."
    echo ""
    echo "또는 Claude에서:"
    echo "  /gido:init"
    echo ""
else
    echo "⚠ gido CLI가 설치되어 있지 않습니다."
    echo ""
    echo "CLI 설치 방법:"
    echo ""
    echo "  # Cargo (Rust)"
    echo "  cargo install gido"
    echo ""
    echo "  # 또는 소스에서 빌드"
    echo "  git clone https://github.com/klic-sdd/gido"
    echo "  cd gido && cargo install --path ."
    echo ""
    echo "CLI 없이도 플러그인 기능은 사용 가능합니다."
    echo "하지만 프로젝트 초기화(/gido:init)에는 CLI가 필요합니다."
    echo ""
fi

echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo "문서: https://github.com/klic-sdd/gido"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
