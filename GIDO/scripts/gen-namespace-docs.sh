#!/usr/bin/env bash
# gen-namespace-docs.sh
# Generates docs/<namespace>/README.md from command source frontmatter.
# Single source of truth: GIDO/marketplace/plugins/gido/commands/<ns>/*.md
# Run manually whenever command files change: ./GIDO/scripts/gen-namespace-docs.sh

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
CMD_DIR="$REPO_ROOT/GIDO/marketplace/plugins/gido/commands"
DOC_DIR="$REPO_ROOT/docs"

# Namespace → role description (mirrors docs/COMMANDS.md index table)
declare -A NS_ROLE=(
  [spec]="스펙 CRUD·검증·인터뷰"
  [code]="TDD·디버깅·리뷰·출하"
  [check]="품질·보안·규제·합리화 검사"
  [analyze]="갭·영향·매핑·리뷰 분석"
  [project]="초기화·상태·진행률·워크트리"
  [harness]="자연어 요청 → 트랙 자동 라우팅"
  [fde]="UI 프로토타입 생성·검증"
  [sponte]="가설→실험→판정 자율 루프"
  [muse]="코드 패턴 학습·스킬 자동 생성"
  [hooks]="이벤트 훅 등록·실행"
  [util]="검색·목록·내보내기"
  [quality]="통합 품질 리포트"
  [tools]="사용 가능 도구·스킬 목록"
)

# Namespace whitelist — only generate for these (skips help/, init/, etc.)
NAMESPACES=(spec code check analyze project harness fde sponte muse hooks util quality tools)

# Extract a single frontmatter field value from a markdown file.
# Frontmatter is delimited by --- ... --- at the top.
extract_field() {
  local file="$1"
  local field="$2"
  awk -v fld="$field" '
    BEGIN { in_fm=0; found=0 }
    /^---$/ { in_fm++; if (in_fm==2) exit; next }
    in_fm==1 && $0 ~ "^"fld":" {
      sub("^"fld":[[:space:]]*", "")
      gsub(/^["\047]|["\047]$/, "")
      print
      exit
    }
  ' "$file"
}

generated_count=0

for ns in "${NAMESPACES[@]}"; do
  ns_dir="$CMD_DIR/$ns"
  if [ ! -d "$ns_dir" ]; then
    echo "WARN: $ns_dir not found, skipping $ns"
    continue
  fi

  out_dir="$DOC_DIR/$ns"
  mkdir -p "$out_dir"
  out_file="$out_dir/README.md"

  # Count actual command files
  shopt -s nullglob
  files=("$ns_dir"/*.md)
  shopt -u nullglob
  count=${#files[@]}

  role="${NS_ROLE[$ns]:-}"

  {
    echo "# \`/gido:$ns\` namespace"
    echo
    [ -n "$role" ] && { echo "**역할**: $role"; echo; }
    echo "**커맨드 수**: $count"
    echo
    echo "> ⚠️ Auto-generated from \`GIDO/marketplace/plugins/gido/commands/$ns/*.md\` frontmatter."
    echo "> 편집은 소스 파일에서 하고 \`./GIDO/scripts/gen-namespace-docs.sh\`를 다시 실행하세요."
    echo
    echo "| 커맨드 | CLI 형식 | 설명 |"
    echo "|--------|----------|------|"

    # Sort files alphabetically for deterministic output
    IFS=$'\n' sorted=($(printf '%s\n' "${files[@]}" | sort))
    unset IFS

    for f in "${sorted[@]}"; do
      name=$(extract_field "$f" "name")
      desc=$(extract_field "$f" "description")
      cli=$(extract_field "$f" "cli_command")
      [ -z "$name" ] && continue
      cli_disp="${cli:--}"
      desc_disp="${desc:--}"
      # Escape pipe characters in description (table-safe)
      desc_disp="${desc_disp//|/\\|}"
      cli_disp="${cli_disp//|/\\|}"
      echo "| \`/$name\` | \`$cli_disp\` | $desc_disp |"
    done

    echo
    echo "---"
    echo
    echo "**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)"
  } > "$out_file"

  echo "Generated: docs/$ns/README.md ($count commands)"
  generated_count=$((generated_count + 1))
done

echo ""
echo "Done. Generated $generated_count namespace README files."
echo "Note: docs/copula/README.md is hand-maintained (CLI-only, no command source)."
