#!/bin/sh
# GIDO Pre-Commit Hook - Quality gate + skills sync
# Source: .gido/hooks/git/pre-commit.sh
# Linked from: .git/hooks/pre-commit

# 1. Quality gate (기본 모드: 시크릿만 차단, --strict로 엄격 모드)
GATE_OUT=$(gido check gate check 2>&1)
GATE_STATUS=$?

if [ "$GATE_STATUS" -ne 0 ]; then
    # 시크릿/보안 위반은 결정론적이므로 우회 불가 (K-SEC-001 CRITICAL block 정합).
    # 휴리스틱 규칙(K-TDD/K-SPEC, 위양성 가능)만 bypass 메뉴 유지.
    if echo "$GATE_OUT" | grep -qiE "secret|시크릿|K-SEC|password|api[_-]?key|token|credential"; then
        echo ""
        echo "═══════════════════════════════════════════════════════════"
        echo "🔴 보안(시크릿) 위반 감지 — K-SEC CRITICAL, 우회 불가"
        echo "═══════════════════════════════════════════════════════════"
        echo "$GATE_OUT" | grep -iE "secret|시크릿|K-SEC|password|api[_-]?key|token|credential" | head -10
        echo ""
        echo "❌ 커밋 중단 — 시크릿을 제거/외부화(.env) 후 재시도하세요"
        exit 1
    fi

    echo "$GATE_OUT"
    echo ""
    echo "═══════════════════════════════════════════════════════════"
    echo "⚠️  품질 게이트 실패 - 다음 옵션 중 선택하세요"
    echo "  (시크릿 위반은 우회 불가 — 위 case에서 차단됨)"
    echo "═══════════════════════════════════════════════════════════"
    echo "  [y] 계속 진행 (무시하고 커밋)"
    echo "  [d] 상세 보기 (gido check gate check --strict)"
    echo "  [f] 자동 수정 시도 (gido code fix)"
    echo "  [n] 중단 (기본값)"
    echo "═══════════════════════════════════════════════════════════"
    printf "선택 [y/d/f/n]: "
    read -r choice

    case "$choice" in
        y|Y|yes|YES)
            echo "⚠️  품질 게이트 무시하고 계속 진행합니다"
            ;;
        d|D|detail|DETAIL)
            echo "📋 상세 결과 출력 중..."
            gido check gate check --strict
            printf "계속 진행하시겠습니까? [y/n]: "
            read -r choice2
            if [ "$choice2" = "y" ] || [ "$choice2" = "Y" ]; then
                echo "⚠️  계속 진행합니다"
            else
                echo "❌ 커밋이 중단되었습니다"
                exit 1
            fi
            ;;
        f|F|fix|FIX)
            echo "🔧 자동 수정 시도 중..."
            gido code fix
            if gido check gate check; then
                echo "✅ 자동 수정 완료, 다시 커밋해주세요"
            else
                echo "❌ 자동 수정 실패, 수동으로 해결해주세요"
            fi
            exit 1
            ;;
        *)
            echo "❌ 커밋이 중단되었습니다"
            exit 1
            ;;
    esac
fi

# 2. Skills sync (commands/ → skills/)
GIDO_ROOT="$(git rev-parse --show-toplevel)"
SYNC_SCRIPT="$GIDO_ROOT/.gido/hooks/scripts/build-skills.sh"

if git diff --cached --name-only | grep -q "^\.gido/plugins/gido/commands/"; then
    if [ -x "$SYNC_SCRIPT" ]; then
        echo "🔄 Commands changed, syncing to skills/..."
        cd "$GIDO_ROOT/.gido/plugins/gido" && "$SYNC_SCRIPT"
        git add skills/
        echo "✅ Skills synced and added to commit"
    fi
fi

# 3. Lex check (final staged state)
gido lex check --staged || exit 1
