---
name: gido:fde:export
description: FDE 프로토타입 ZIP 내보내기 - 고객 전달용 압축 파일 생성
category: fde
arguments:
  - name: name
    description: 프로토타입 이름 (예: hospital-reservation)
    required: false
    type: string
options:
  - name: --variant
    description: "특정 Variant만 내보내기 (A, B, C)"
    required: false
    type: string
  - name: --all
    description: "모든 Variant를 개별 ZIP으로 내보내기"
    required: false
    type: boolean
examples:
  - command: /gido:fde:export hospital-reservation
    description: Export entire prototype (including all variants)
  - command: /gido:fde:export hospital-reservation --variant A
    description: Export Variant A only
  - command: /gido:fde:export hospital-reservation --all
    description: Export each variant as separate ZIP
related:
  - gido:fde:list
  - gido:fde:generate
  - gido:fde:serve
workflows:
  - name: "FDE Delivery Workflow"
    steps:
      - gido:fde:list
      - gido:fde:export
      - Deliver ZIP to client
---

# FDE 프로토타입 ZIP 내보내기 - 고객 전달용 압축 파일 생성


## 실행 흐름

```
사용자: /gido:fde:export [name] [--variant A|B|C] [--all]

1. 프로토타입 존재 확인
   └─ .gido/prototypes/<name>/ 디렉토리 확인

2. name 미지정 시 → 프로토타입 목록 표시 후 선택 요청

3. 내보내기 대상 결정

   | 옵션 | 대상 경로 | ZIP 파일명 |
   |------|----------|-----------|
   | (없음) | <name>/ 전체 | <name>-YYYY-MM-DD.zip |
   | --variant A | <name>/variant-a/ | <name>-variant-a-YYYY-MM-DD.zip |
   | --all | 각 variant 개별 | <name>-variant-{a,b,c}-YYYY-MM-DD.zip |

4. _vendor/ 포함 여부 결정
   ├─ variant 내보내기: _vendor/ 복사 후 ZIP에 포함
   └─ 전체 내보내기: 상대경로 그대로 포함

5. ZIP 생성 → 결과 안내
```

## 실행 방법

### 전체 내보내기 (기본)

```bash
NAME="<name>"
DATE=$(date +%Y-%m-%d)
cd .gido/prototypes

# _vendor/ 와 프로토타입을 함께 ZIP
zip -r "${NAME}-${DATE}.zip" "${NAME}/" "_vendor/"
```

### Variant 단일 내보내기

```bash
NAME="<name>"
VARIANT="a"  # a, b, c
DATE=$(date +%Y-%m-%d)
PROJECT_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
OUTPUT_DIR="${PROJECT_ROOT}/.gido/prototypes"

# 임시 디렉토리에 variant + _vendor 복사
TMPDIR=$(mktemp -d)
cp -r "${OUTPUT_DIR}/${NAME}/variant-${VARIANT}" "${TMPDIR}/${NAME}-variant-${VARIANT}"
cp -r "${OUTPUT_DIR}/_vendor" "${TMPDIR}/_vendor"

# ZIP 생성 (절대경로 사용)
cd "${TMPDIR}" && zip -r "${OUTPUT_DIR}/${NAME}-variant-${VARIANT}-${DATE}.zip" .

# 정리
rm -rf "${TMPDIR}"
echo "✓ 출력: ${OUTPUT_DIR}/${NAME}-variant-${VARIANT}-${DATE}.zip"
```

### 모든 Variant 개별 내보내기 (--all)

```bash
NAME="<name>"
DATE=$(date +%Y-%m-%d)
PROJECT_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
OUTPUT_DIR="${PROJECT_ROOT}/.gido/prototypes"
TMPDIR=$(mktemp -d)

for variant in variant-a variant-b variant-c; do
  [ -d "${OUTPUT_DIR}/${NAME}/${variant}" ] || continue
  cp -r "${OUTPUT_DIR}/${NAME}/${variant}" "${TMPDIR}/${NAME}-${variant}"
  cp -r "${OUTPUT_DIR}/_vendor" "${TMPDIR}/_vendor"
  (cd "${TMPDIR}" && zip -r "${OUTPUT_DIR}/${NAME}-${variant}-${DATE}.zip" "${NAME}-${variant}" "_vendor")
  rm -rf "${TMPDIR}/${NAME}-${variant}" "${TMPDIR}/_vendor"
  echo "✓ ${variant} → ${OUTPUT_DIR}/${NAME}-${variant}-${DATE}.zip"
done

rm -rf "${TMPDIR}"
```


프로토타입을 ZIP 파일로 압축하여 고객에게 전달할 수 있게 합니다.
`_vendor/` 공유 라이브러리도 함께 포함하여 오프라인 실행 가능한 패키지를 생성합니다.

---

> 📎 [Reference](references/fde-export-reference.md)
