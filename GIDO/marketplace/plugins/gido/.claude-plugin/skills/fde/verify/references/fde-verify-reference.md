## 검증 범위

1. **BRIEF 준수 검증**
   - 화면 수, 화면 이름, 핵심 데이터/필터, 팔레트, 레이아웃 구조 누락 여부
   - BRIEF의 테마/폰트 지정 반영 여부
   - BRIEF의 금기사항 위반 여부

   **테마/폰트 세부 검증:**
   - `팔레트: {{한글명}} ({{palette-id}})`가 있으면 해당 theme CSS가 실제 `<head>`에 연결되었는지
   - BRIEF 또는 작업 요청에 폰트 요구가 있으면 Pretendard / Noto Sans KR / 혼합 구성이 실제 `<head>`와 스타일에 반영되었는지
   - 결과 보고 또는 산출물 메타에서 테마/폰트 선택이 추적 가능한지

2. **fde-designer 가이드 준수 검증**
   - FDE fixed head block 구조
   - `_vendor/fde/` 프레임워크 사용 여부
   - custom CSS 파일 수 제한 (`layout.css`, `pages.css`)
   - `variant-*` 구조, 오프라인 로컬 자원 참조 여부
   - Driver.js 가이드 투어 포함 여부
   - 다크모드 기준 `data-theme="dark"` 준수 여부
   - 존재하지 않는 FDE 토큰 사용 여부
   - UMD 전역 객체 안전 사용 여부 (`window.tippy`, `window.Notyf` 등)
   - 테마/폰트 반영 규칙 준수 여부

3. **오프라인 자산 검증**
   - CDN 링크 존재 여부
   - 참조된 `_vendor/js`, `_vendor/css`, `_vendor/fonts`, `_vendor/fde` 파일 실제 존재 여부
   - favicon, js/css 엔트리 파일 누락 여부

4. **논리/UX 일관성 검증**
   - 내비게이션과 실제 섹션의 매핑 일치 여부
   - BRIEF 상 화면 순서와 index.html 섹션 구조의 정합성
   - 필터/차트/테이블/드로어/투어가 BRIEF 흐름과 맞는지
   - 다크모드/툴팁/토스트/차트 초기화가 충돌 없이 동작 가능한지
   - 테마/폰트 변경이 전체 화면 일관성을 깨지 않는지

5. **Context7 검증 (선택적이지만 권장)**
   - 사용된 외부 라이브러리(Tom Select, Tabulator, ECharts, Chart.js, Driver.js 등)의 최신 문서 기준으로
     브라우저 직접 사용법, 전역 객체명, CSS/JS 로딩 요구사항이 맞는지 확인
   - theme/font 관련 라이브러리 또는 로딩 규칙이 있으면 문서 기준과 비교
   - 문서와 불일치 시 "문서 기준 위반"으로 보고

---

## 추가 테마/폰트 판정 규칙

### PASS
- BRIEF의 palette-id가 정확한 theme CSS로 연결됨
- 요구된 폰트 링크와 실제 적용 방식이 일치함
- 다크모드 전환 시 배경/표면/텍스트가 함께 반응함

### WARN
- 기본값으로 동작하지만 BRIEF의 폰트/테마 의도가 약하게 반영됨
- 링크는 있으나 실제 적용 범위가 불명확함

### FAIL
- BRIEF의 팔레트와 다른 theme CSS를 사용함
- 폰트 요구가 있는데 `<head>`/스타일에 반영되지 않음
- 다크모드에서 테마 토큰과 화면 실제 배경/텍스트가 분리됨

---

## FDE Verify Report

| 항목 | 결과 | 메모 |
|------|------|------|
| BRIEF 준수 | PASS/WARN/FAIL | ... |
| Designer 가이드 준수 | PASS/WARN/FAIL | ... |
| 오프라인 자산 | PASS/WARN/FAIL | ... |
| 논리/UX 정합성 | PASS/WARN/FAIL | ... |
| Context7 문서 검증 | PASS/WARN/FAIL | ... |

### 누락/위반 목록
1. ...
2. ...

### 권장 수정 순서
1. 치명적 위반
2. BRIEF 누락
3. 라이브러리/UX 보정
```

`--strict`가 켜져 있으면 WARN도 실패로 간주한다.

---

## 판정 기준

### PASS
- BRIEF 핵심 요구사항이 모두 반영됨
- fde-designer 규칙 위반 없음
- 외부 CDN 없음
- 참조 자산 모두 로컬에 존재
- 주요 라이브러리 사용법이 문서와 충돌하지 않음

### WARN
- 동작은 가능하지만 BRIEF 일부 축약/약화
- 발표 품질 저하 가능성 있음
- 문서 권장 방식과는 다르지만 치명적 오류는 아님

### FAIL
- 화면/데이터/필터/투어/자산의 핵심 누락
- CDN 참조
- 없는 토큰 사용
- 다크모드 기준 위반
- index/section/nav 구조 불일치
- 라이브러리 사용이 문서와 명백히 충돌

---

## 수정 요청 처리

검증 후 수정이 필요하면:
1. 작은 수정은 직접 Read -> Edit로 고친다
2. 구조적 누락(화면 추가, 전체 레이아웃 수정, 테마/폰트 전면 재적용 등)이면 `gido:fde:generate` 또는 `fde-designer` 재호출 여부를 판단한다
3. 수정 후 반드시 `/gido:fde:verify`를 다시 실행한다
