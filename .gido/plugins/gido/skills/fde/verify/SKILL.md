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

## 반드시 검증할 5가지

1. **BRIEF 충족**
   - 화면 수 / 화면명 / 데이터 / 필터 / 팔레트 / 레이아웃 / 금기사항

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

5. **Context7 문서 교차 검증**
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

## 권장 출력 형식

```markdown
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

## 실행 메모
- 작은 문제는 바로 Edit로 수정
- 구조적 누락은 `gido:fde:generate` 재생성 여부 판단
- 수정 후에는 반드시 다시 검증
