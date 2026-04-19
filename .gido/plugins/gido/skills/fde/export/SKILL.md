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

# /gido:fde:export - FDE 프로토타입 내보내기

프로토타입을 ZIP 파일로 압축하여 고객에게 전달할 수 있게 합니다.
`_vendor/` 공유 라이브러리도 함께 포함하여 오프라인 실행 가능한 패키지를 생성합니다.

---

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

## 사전 조건

- `.gido/prototypes/<name>/` 디렉토리가 존재해야 함
- `zip` 명령어가 설치되어 있어야 함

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

# 임시 디렉토리에 variant + _vendor 복사
TMPDIR=$(mktemp -d)
cp -r ".gido/prototypes/${NAME}/variant-${VARIANT}" "${TMPDIR}/${NAME}-variant-${VARIANT}"
cp -r ".gido/prototypes/_vendor" "${TMPDIR}/_vendor"

# ZIP 생성
cd "${TMPDIR}" && zip -r "${NAME}-variant-${VARIANT}-${DATE}.zip" .
mv "${NAME}-variant-${VARIANT}-${DATE}.zip" "/path/to/.gido/prototypes/"

# 정리
rm -rf "${TMPDIR}"
```

### 모든 Variant 개별 내보내기 (--all)

```bash
NAME="<name>"
DATE=$(date +%Y-%m-%d)

for variant_dir in .gido/prototypes/${NAME}/variant-*/; do
  VARIANT=$(basename "$variant_dir" | sed 's/variant-//')
  # 위 단일 내보내기와 동일 로직 반복
done
```

## zip 미설치 시 fallback

```bash
cd .gido/prototypes && tar -czf "${NAME}-${DATE}.tar.gz" "${NAME}/" "_vendor/"
```

## 출력 예시

**단일 세트:**
```markdown
내보내기 완료!

  파일: .gido/prototypes/hospital-reservation-2026-03-05.zip
  크기: 4.2 MB (prototype 2.8 MB + vendor 1.4 MB)
  포함: index.html 외 14개 파일 + _vendor/ 82개 파일

고객 안내:
  "ZIP 파일을 풀고 index.html을 브라우저로 열면 됩니다."
```

**Multi-Set (--all):**
```markdown
내보내기 완료! (3개 Variant)

  Variant A: hospital-reservation-variant-a-2026-03-05.zip (3.8 MB)
  Variant B: hospital-reservation-variant-b-2026-03-05.zip (4.1 MB)
  Variant C: hospital-reservation-variant-c-2026-03-05.zip (3.9 MB)

각 ZIP에 _vendor/ 라이브러리가 포함되어 오프라인 실행 가능합니다.

고객 안내:
  "각 ZIP 파일을 풀고 index.html을 브라우저로 열어 비교해보세요."
```
