# Analysis Report: Rev.3 Design ↔ Implementation Consistency Verification

> Generated: 2026-03-06
> Analyst: Ratio (논리)
> Target: `docs/plans/2026-03-06-fde-css-framework-design.md` (Rev.3) + `docs/plans/2026-03-06-fde-css-framework-impl.md` (Rev.3)

---

## A. vendor-overrides unlayered 정합성 (C1 fix 검증)

### A1. 설계 Section 2.1 @layer 순서에 vendor-overrides 없는지

PASS. 설계 문서 line 37:
```
@layer reset, tokens, typography, utilities, components, animations, theme, custom;
```
`vendor-overrides`는 해당 선언에 존재하지 않는다. 8개 layer만 선언됨.

### A2. 설계 문서에 vendor-overrides.css unlayered 설명

PASS. 설계 문서 lines 50-54 명시:
> "vendor-overrides.css는 의도적으로 @layer 밖에 둔다 (unlayered)."
> "따라서 vendor-overrides.css는 unlayered로 두고, HTML 로드 순서(vendor CSS 뒤)로 우선순위를 확보한다."

### A3. 구현 Task 1 @layer 선언에서 vendor-overrides 없는지

PASS. 구현 Task 1 line 42:
```css
@layer reset, tokens, typography, utilities, components, animations, theme, custom;
```
`vendor-overrides` 없음. 추가로 line 33에 CRITICAL 주석 명시:
> "vendor-overrides`는 포함하지 않는다. vendor-overrides.css는 의도적으로 unlayered"

### A4. 구현 Task 8이 @layer 래퍼 없이 작성하는지

PASS. Task 8 Step 1 명시 (line 537):
> "CRITICAL: NO `@layer` wrapper. vendor-overrides.css는 의도적으로 unlayered이다."
CSS 코드 블록도 최상위 선택자 직접 작성 (no @layer wrapper).

### A5. 구현 Task 8에 "NO @layer" 검증 스크립트

PASS. Task 8 Step 2 (lines 582-587):
```bash
grep '@layer' .gido/prototypes/_vendor/fde/vendor-overrides.css && echo "FAIL: @layer found" || echo "PASS: No @layer"
```

### A6. Task 17 Step 5에서 vendor-overrides.css를 unlayered 예외로 처리

PASS. Task 17 Step 5 스크립트 (lines 1195-1204):
```bash
if [ "$bn" = "vendor-overrides.css" ]; then
  has=$(grep -c '@layer' "$f")
  echo "$bn: @layer=$has (expected: 0, intentionally unlayered)"
else
  layer=$(grep -oP '@layer [\w-]+' "$f" | head -1)
  ...
fi
```
`vendor-overrides.css`를 명시적으로 예외 처리하고, @layer=0을 기대값으로 선언.

**A 항목 종합: 6/6 PASS**

---

## B. components.css Task 5/6 분할 정합성 (C2 fix 검증)

### B1. Task 5에서 @layer components { 를 열고 닫지 않는다는 지시

PASS. Task 5 Step 1 상단 (line 338):
> "CRITICAL: `@layer components {`를 열되 닫는 `}`를 쓰지 않는다. Task 6에서 Part 2를 추가한 후 닫는다."

CSS 블록 끝에도 주석 명시 (line 381):
```css
/* DO NOT close @layer here - Task 6 will append Part 2 and close it */
```

### B2. Task 6에서 append 후 닫는 } 지시

PASS. Task 6 Step 1 (line 414):
> "Since Task 5 left `@layer components {` open, simply append to the file end. **Close the `@layer` block with `}` at the very end.**"

### B3. Batch 테이블에서 Batch 5 → Batch 4 의존 명시

PASS. 구현 문서 Batch 테이블 (lines 1276-1277):
```
| Batch 4 | Batch 1 | Task 5 (components pt1, leaves @layer open) | ...
| Batch 5 | **Batch 4** | Task 6 (components pt2, closes @layer) | Must append to Task 5's open block |
```
`Batch 5`의 선행 Batch 컬럼에 `**Batch 4**`가 볼드로 명시됨. 추가로 line 1283:
> "IMPORTANT: Batch 5 MUST wait for Batch 4."

### B4. Task 6에 "Prerequisite: Task 5 must be complete" 명시

PASS. Task 6 헤더 바로 아래 (line 407):
> "Prerequisite: Task 5 must be complete. Verify `components.css` exists and `@layer components {` is open (no closing `}`)."

**B 항목 종합: 4/4 PASS**

---

## C. @layer 순서 일관성

### C1. 설계 문서 layer 순서 (8개, vendor-overrides 없음)

PASS. 설계 Section 2.1 (line 37):
```
reset, tokens, typography, utilities, components, animations, theme, custom
```
정확히 8개. `vendor-overrides` 없음.

### C2. 구현 Task 1 코드 순서 일치

PASS. 구현 Task 1 (line 42):
```css
@layer reset, tokens, typography, utilities, components, animations, theme, custom;
```
설계와 동일한 8개, 동일한 순서.

### C3. 에이전트 CSS가 @layer custom 사용하라는 지시가 Task 12에 있는지

PASS. Task 12 Step 2 항목 1 (lines 882-883):
> "layout.css와 pages.css는 `@layer custom { ... }` 안에 작성"

그리고 추가된 섹션에도 명시 (lines 967-968):
> "layout.css: `@layer custom { ... }` - 사이드바/탑바 배치..."
> "pages.css: `@layer custom { ... }` - 페이지별 고유 스타일..."

**C 항목 종합: 3/3 PASS**

---

## D. 검증 스크립트 정확성

### D1. Task 17 Step 5 regex가 `[\w-]+`인지

PASS. 구현 line 1201:
```bash
layer=$(grep -oP '@layer [\w-]+' "$f" | head -1)
```
`[\w-]+` 패턴 사용. Rev.3 변경사항 표에도 확인 (line 1291): "H1 fix | Task 17 Step 5 regex `[\w-]+`"

### D2. Task 17 Step 1: 파일 수가 18인지

PASS. Task 17 Step 1 (line 1164):
> "Expected: 18 files (7 CSS + 1 JS + 9 themes + 1 test.html)"
Rev.3 변경사항 표 (line 1299): "L1 fix | File count 18 (not 19) | themes dir excluded from find -type f"

### D3. Task 4/6 Step 2: grep 패턴이 `^\s*\.`인지

PASS. Task 4 Step 2 (line 318):
```bash
grep -cP '^\s*\.' .gido/prototypes/_vendor/fde/utilities.css
```
Task 6 Step 3 (line 466):
```bash
grep -cP '^\s*\.' .gido/prototypes/_vendor/fde/components.css
```
두 곳 모두 `^\s*\.` 패턴 사용. Rev.3 변경사항 표 (line 1300): "L2 fix | grep `^\s*\.` for @layer-indented classes"

### D4. Task 17 Step 7: 미정의 변수 검출 스크립트

PASS. Task 17 Step 7 (lines 1238-1244):
```bash
grep -oP 'var\(--color-[\w-]+\)' .gido/prototypes/_vendor/fde/components.css | \
  sed 's/var(--color-//;s/)//' | sort -u | while read v; do
    echo "$REQUIRED_VARS" | tr ' ' '\n' | grep -qx "$v" || echo "UNDEFINED: --color-$v"
  done
```
components.css에서 사용된 `--color-*` 변수 중 REQUIRED_VARS에 없는 것을 UNDEFINED로 출력. Rev.3 변경사항 표 (line 1298): "M4 fix | Task 17 Step 7 checks undefined variables"

**D 항목 종합: 4/4 PASS**

---

## E. 문서 수정 방식 검증

### E1. Task 12/13이 줄번호 대신 콘텐츠 패턴 기반으로 수정하는지

PASS. Task 12 Step 2 서두 (lines 873-875):
> "수정은 파일 끝에서 역순으로 적용하거나, 콘텐츠 패턴으로 위치를 찾아 수정한다. 줄번호는 참고용이며, 순차 삭제 시 shift될 수 있으므로 반드시 내용으로 매칭한다."

Task 12 항목들도 패턴 명시: "(패턴: `### CSS` 다음 `-` 리스트)", "(패턴: `reset.css` 또는 `basic.css`~`responsive.css` 목록)" 등.

Task 13 Step 2 서두 (line 987): "Apply changes (content-pattern based)"
Task 13 항목들: "패턴: `| 옵션 | BRIEF 파일 | 출력 경로 |`", "패턴: `생성 순서:` 이후 목록" 등.

Rev.3 변경사항 표 (line 1292): "H2 fix | Task 12/13 content-pattern based (not line numbers)"

### E2. Task 13이 frontmatter options에서 --variant/--all/--offline 삭제를 명시하는지

PASS. Task 13 Step 2 항목 1 (line 989):
> "Frontmatter options 배열: `--variant`, `--all` 옵션 항목 삭제. `--offline` 항목도 삭제 (프레임워크 도입 후 모든 것이 오프라인). examples 섹션에서 `--variant A`, `--all` 예시도 삭제/교체."

Rev.3 변경사항 표 (line 1294): "H4 fix | Task 13 updates frontmatter options + examples | Removes --variant/--all/--offline"

### E3. Task 14가 brainstorm 출력 템플릿의 --variant/--all 참조 제거를 명시하는지

PASS. Task 14 Step 2 항목 3 (lines 1066-1068):
> "Update output template (패턴: "다음 단계:" 안내):
> - `--variant A`, `--all` 참조 제거
> - `/gido:fde:generate --name {{name}}`으로 통일"

Rev.3 변경사항 표 (line 1296): "M1 fix | Task 14 updates brainstorm output template | Removes --variant/--all references"

**E 항목 종합: 3/3 PASS**

---

## F. Batch 의존성 테이블

### F1. 선행 Batch 컬럼이 있는지

PASS. 구현 문서 Batch 테이블 헤더 (line 1271):
```
| Batch | 선행 Batch | Tasks | Rationale |
```
"선행 Batch" 컬럼 존재. Rev.3 변경사항 표 (line 1295): "H5 fix | Batch table has explicit 선행 Batch column"

### F2. Batch 5 → Batch 4 의존 명시

PASS. Batch 테이블 (line 1277):
```
| Batch 5 | **Batch 4** | Task 6 (components pt2, closes @layer) | Must append to Task 5's open block |
```
`**Batch 4**` 볼드 강조. 별도 IMPORTANT 주석도 존재 (line 1283).

### F3. Batch 7 → Batch 2-6 의존 명시

PASS. Batch 테이블 (line 1279):
```
| Batch 7 | **Batch 2-6 all** | Task 11 (test page) | Needs all CSS/JS files |
```

### F4. Batch 9 → Batch 7+8 의존 명시

PASS. Batch 테이블 (line 1281):
```
| Batch 9 | **Batch 7+8** | Task 17 (verification) | Must be last |
```

**F 항목 종합: 4/4 PASS**

---

## 전체 요약

| 항목 | 검증 내용 | 결과 |
|------|-----------|------|
| A1 | 설계 @layer 순서에 vendor-overrides 없음 | PASS |
| A2 | 설계에 unlayered 설명 있음 | PASS |
| A3 | Task 1 @layer 선언에 vendor-overrides 없음 | PASS |
| A4 | Task 8이 NO @layer 래퍼로 작성 | PASS |
| A5 | Task 8에 NO @layer 검증 스크립트 있음 | PASS |
| A6 | Task 17 Step 5에서 vendor-overrides 예외 처리 | PASS |
| B1 | Task 5에서 @layer 열되 닫지 않는다는 지시 명확 | PASS |
| B2 | Task 6에서 append 후 닫는 } 지시 명확 | PASS |
| B3 | Batch 5 → Batch 4 의존 명시 | PASS |
| B4 | Task 6에 "Prerequisite: Task 5 must be complete" 명시 | PASS |
| C1 | 설계 layer 순서 8개, vendor-overrides 없음 | PASS |
| C2 | Task 1 코드 순서와 설계 일치 | PASS |
| C3 | Task 12에 @layer custom 지시 있음 | PASS |
| D1 | Task 17 Step 5 regex `[\w-]+` 사용 | PASS |
| D2 | Task 17 Step 1 파일 수 18개 | PASS |
| D3 | Task 4/6 Step 2 grep 패턴 `^\s*\.` | PASS |
| D4 | Task 17 Step 7 미정의 변수 검출 스크립트 | PASS |
| E1 | Task 12/13 콘텐츠 패턴 기반 수정 | PASS |
| E2 | Task 13 --variant/--all/--offline 삭제 명시 | PASS |
| E3 | Task 14 brainstorm 출력 템플릿 --variant/--all 제거 | PASS |
| F1 | 선행 Batch 컬럼 있음 | PASS |
| F2 | Batch 5 → Batch 4 의존 명시 | PASS |
| F3 | Batch 7 → Batch 2-6 의존 명시 | PASS |
| F4 | Batch 9 → Batch 7+8 의존 명시 | PASS |

**최종 판정: 24/24 PASS. Rev.2에서 발견된 모든 이슈가 Rev.3에서 올바르게 수정되었음.**

### Logical Conclusion

Rev.2의 핵심 결함 두 가지 (C1: vendor-overrides @layer 포함, C2: components.css Part 2 unlayered 누출)는 설계 문서와 구현 계획 양쪽에서 일관되게 수정됨. 설계의 의도(unlayered 이유 설명)와 구현의 강제장치(CRITICAL 주석, 검증 스크립트, Prerequisite 명시)가 서로를 보강하는 구조. 문서 수정 방식도 줄번호 취약성을 제거한 콘텐츠 패턴 기반으로 전환됨.
