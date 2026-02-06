#!/bin/bash
# GIDO Plugin Postinstall Hook
# 플러그인 설치 후 gido init 안내

set -e

echo ""
echo "╔═══════════════════════════════════════════════════════════════╗"
echo "║  🙏 GIDO 플러그인 설치 완료!                                  ║"
echo "╠═══════════════════════════════════════════════════════════════╣"
echo "║                                                               ║"
echo "║  플러그인 기능:                                               ║"
echo "║    • /gido:spec   - 스펙 작성 (EARS + RFC 2119)              ║"
echo "║    • /gido:plan   - 구현 계획                                 ║"
echo "║    • /gido:tdd    - TDD 구현                                  ║"
echo "║    • /gido:verify - 검증                                      ║"
echo "║                                                               ║"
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
