---
name: gido:fde:list
description: FDE 프로토타입 목록 및 상태 조회
category: fde
arguments: []
options: []
examples:
  - command: /gido:fde:list
    description: List all FDE prototypes
related:
  - gido:fde:brainstorm
  - gido:fde:generate
  - gido:fde:serve
  - gido:fde:export
workflows:
  - name: "FDE Discovery Workflow"
    steps:
      - gido:fde:list
      - Select prototype
      - gido:fde:serve
---

# FDE 프로토타입 목록 및 상태 조회

생성된 프로토타입 목록을 보여줍니다. Multi-Set 프로토타입의 Variant 정보도 표시합니다.

---

## 실행 흐름

```
사용자: /gido:fde:list

1. .gido/prototypes/ 디렉토리 탐색
2. _vendor/ 디렉토리는 제외
3. 각 프로토타입별 정보 수집
   - 이름, 생성일, 파일 수, 크기
   - Variant 존재 여부 (variant-a/, variant-b/, variant-c/)
   - BRIEF 파일 존재 여부
4. 테이블 형태로 출력
```

## 실행 방법

```bash
for dir in .gido/prototypes/*/; do
  name=$(basename "$dir")
  [ "$name" = "_vendor" ] && continue

  files=$(find "$dir" -type f | wc -l)
  size=$(du -sh "$dir" | cut -f1)
  # macOS/Linux 호환 날짜
  date=$(stat -f "%Sm" -t "%Y-%m-%d" "$dir" 2>/dev/null || stat -c %y "$dir" 2>/dev/null | cut -d' ' -f1)

  # Variant 감지
  variants=""
  [ -d "$dir/variant-a" ] && variants="${variants}A "
  [ -d "$dir/variant-b" ] && variants="${variants}B "
  [ -d "$dir/variant-c" ] && variants="${variants}C "
  [ -z "$variants" ] && variants="-"

  # BRIEF 파일 감지 (날짜 접두사 패턴 YYYY-MM-DD-BRIEF*.md 포함)
  brief=""
  if [ -f "$dir/BRIEF.md" ] || ls "$dir"/[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]-BRIEF.md 2>/dev/null | head -1 | grep -q .; then
    brief="BRIEF"
  fi
  if [ -f "$dir/BRIEF-A.md" ] || ls "$dir"/[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]-BRIEF-A.md 2>/dev/null | head -1 | grep -q .; then
    brief="${brief:+$brief/}BRIEF-A"
  fi
  if [ -f "$dir/BRIEF-B.md" ] || ls "$dir"/[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]-BRIEF-B.md 2>/dev/null | head -1 | grep -q .; then
    brief="${brief:+$brief/}B"
  fi
  if [ -f "$dir/BRIEF-C.md" ] || ls "$dir"/[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]-BRIEF-C.md 2>/dev/null | head -1 | grep -q .; then
    brief="${brief:+$brief/}C"
  fi
  [ -z "$brief" ] && brief="-"

  echo "$name | $date | $variants | ${files}개 | $size | $brief"
done
```

## 출력 형식

```markdown
FDE 프로토타입 목록

| 이름 | 생성일 | Variants | 파일 수 | 크기 | BRIEF |
|------|--------|----------|---------|------|-------|
| hospital-reservation | 2026-03-05 | A B C | 45개 | 12 MB | BRIEF-A/B/C |
| wms-logistics | 2026-03-06 | - | 15개 | 3.2 MB | BRIEF |

총 2개 프로토타입

사용 가능한 명령:
  /gido:fde:serve <이름>              단일 세트 프리뷰
  /gido:fde:serve <이름> --variant A  Variant A 프리뷰
  /gido:fde:export <이름>             ZIP 내보내기
  /gido:fde:export <이름> --all       모든 Variant 개별 ZIP
```

## 프로토타입이 없을 때

```markdown
생성된 프로토타입이 없습니다.

시작하기:
  /gido:fde:brainstorm "시스템 설명"              Design Brief 생성 (1세트)
  /gido:fde:brainstorm "시스템 설명" --sets 3     3세트 Design Brief 생성
  /gido:fde:generate --name 이름                  프로토타입 생성
```
