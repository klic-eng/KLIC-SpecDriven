---
name: fde:verify
description: Use when an FDE prototype has been generated and you need to check for missing BRIEF requirements, fde-designer rule violations, offline asset gaps, library usage mismatches, or logical inconsistencies before sign-off
---

# FDE Verify

생성된 FDE 프로토타입이 브리프된 내용과 `fde-designer.md` 규칙을 빠짐없이 반영했는지 검증한다.

핵심 원칙:
- **브리프 누락보다 더 큰 문제는 없다**
- **오프라인 프로토타입은 CDN 없이 완결되어야 한다**
- **문서와 다르면 동작해도 잠재 결함으로 본다**

## 언제 쓰나
- `/gido:fde:generate` 직후
- 수정 요청 반영 후 회귀 점검할 때
- 다크모드, 툴팁, 차트, 투어, 벤더 로딩 이슈가 반복될 때
- “빠진 게 없는지”, “designer.md대로 했는지”, “논리적으로 맞는지” 확인할 때

## 반드시 검증할 6가지

1. **BRIEF 충족**
   - 화면 수 / 화면명 / 데이터 / 필터 / 팔레트 / 레이아웃 / 금기사항
   - BRIEF가 요구한 정보 위계 / 핵심 CTA / 주 사용자 흐름이 실제 화면에 반영되었는지

2. **fde-designer 규칙 충족**
   - fixed head block
   - `_vendor/fde/` 사용
   - custom CSS 2개 제한
   - `data-theme="dark"` 기준
   - 존재하지 않는 토큰 금지
   - Driver.js 가이드 포함

3. **오프라인 완결성**
   - CDN 없음
   - 참조 자산 실제 존재
   - 상대 경로 일치

4. **논리/UX 정합성**
   - nav ↔ section ↔ data-page 매핑
   - BRIEF 흐름 ↔ 화면 구조 일치
   - 차트/툴팁/드로어/필터/투어 논리 충돌 없음
   - brand-landing / product-story / utility-app / dashboard 모드에 맞지 않는 화면 구조 혼합이 없는지

5. **프론트엔드 디자인 품질**
   - 첫 뷰포트가 하나의 컴포지션으로 읽히는지
   - 브랜드/핵심 작업이 첫 화면에서 즉시 식별되는지
   - clutter(pill cluster, 의미 없는 stat strip, 경쟁하는 텍스트 블록)가 과도하지 않은지
   - visual hierarchy, typography hierarchy, spacing rhythm이 명확한지
   - 색상 사용이 semantic role 중심인지, accent가 남발되지 않았는지
   - 카드/차트/테이블/KPI가 BRIEF의 시연 포인트를 강화하는지, filler UI가 아닌지
   - variant 간 차이가 구조/톤/시선 흐름 수준에서 충분한지
   - 결과물이 프레젠테이션급 프로토타입으로 보이는지, 기본 admin 템플릿처럼 평평하지 않은지

6. **Context7 문서 교차 검증**
   - 라이브러리 전역 객체명
   - 브라우저 직접 로드 방식
   - CSS/JS 동반 요구사항
   - 초기화 패턴이 공식 문서와 맞는지

## 금지 패턴
- `classList.add('dark')`
- `classList.contains('dark')`
- `--color-bg-base`
- `--color-bg-elevated`
- `--color-text-primary`
- `tippy(` 직접 호출
- `new Notyf(` 직접 호출
- 외부 CDN 링크

## 빠른 판정표

| 상태 | 의미 |
|------|------|
| PASS | 핵심 요구사항과 가이드 위반 없음 |
| WARN | 동작은 되지만 일부 축약/비권장 구현 존재 |
| FAIL | 핵심 누락, 규칙 위반, 오프라인 결함, 문서 충돌 존재 |

### 프론트엔드 디자인 품질 절대 기준

**다음 중 하나라도 해당하면 최소 `FAIL` 처리:**
- `brand-landing` 또는 `product-story`인데 첫 화면이 대시보드/관리도구처럼 보이고, 하나의 컴포지션으로 읽히지 않음
- 브랜드 페이지인데 브랜드/제품명보다 일반 headline, stat strip, 카드 묶음이 더 강하게 보임
- 첫 화면에 의미 없는 카드, stat strip, badge, pill cluster, 메타데이터 행이 과도하게 들어가 hero budget을 무너뜨림
- BRIEF의 핵심 CTA 또는 핵심 작업이 첫 화면/주요 뷰포트에서 즉시 식별되지 않음
- visual hierarchy가 무너져 모든 박스/텍스트가 비슷한 무게로 경쟁함
- 카드/차트/KPI/테이블이 BRIEF의 시연 포인트를 강화하지 못하고 filler UI처럼 보임
- `utility-app` 또는 `dashboard`인데 반대로 마케팅 랜딩처럼 과장되어 실제 작업 흐름, 상태 가시성, 탐색 구조가 약해짐
- variant가 2개 이상인데 구조/톤/시선 흐름 차이가 약해서 사실상 색만 바꾼 복사본에 가까움

**다음은 보통 `WARN` 처리:**
- 전반 동작은 맞지만 accent 색이 과하거나 semantic role이 흐림
- spacing rhythm / typography hierarchy가 전반적으로 맞지만 일부 섹션에서만 평평함이 남음
- 카드 사용이 완전히 틀리진 않지만 줄일 수 있는 카드가 여러 개 보임
- motion이 존재하지만 위계 강화보다 장식에 가까움

## 권장 출력 형식

```markdown
## FDE Verify Report

| 항목 | 결과 | 메모 |
|------|------|------|
| BRIEF 준수 | PASS/WARN/FAIL | ... |
| Designer 가이드 준수 | PASS/WARN/FAIL | ... |
| 오프라인 자산 | PASS/WARN/FAIL | ... |
| 논리/UX 정합성 | PASS/WARN/FAIL | ... |
| 프론트엔드 디자인 품질 | PASS/WARN/FAIL | ... |
| Context7 문서 검증 | PASS/WARN/FAIL | ... |

### 누락/위반 목록
1. ...
2. ...

### 권장 수정 순서
1. 치명적 위반
2. BRIEF 누락
3. 라이브러리/UX 보정
```

## 실행 메모
- 작은 문제는 바로 Edit로 수정
- 구조적 누락은 `gido:fde:generate` 재생성 여부 판단
- 수정 후에는 반드시 다시 검증
