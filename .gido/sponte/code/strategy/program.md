# Sponte Code Track - Agent Harness Code Review

## 목표
KLIC Works AI (agent-harness) 코드베이스에 대한 종합 코드 리뷰 리포트를 생성한다.
리포트의 품질(커버리지, 심각도 분류, 실행 가능성)을 반복 개선한다.

## 메트릭
- **이름**: review_quality
- **방향**: higher_is_better
- **측정**: 리포트 커버리지(파일%), 이슈 분류 수, 심각도 분포, 실행 가능 제안 비율의 가중 평균

## 타겟 (READ-ONLY — 수정 절대 금지)
- 대상 코드베이스: `/mnt/d/DEV/KLIC-Works/agent-harness/`
- Rust CLI: `src/` (44파일) — cli.rs, guardrail.rs, permission.rs, services/17개, transport/, formatter/
- Rust Tauri: `src-tauri/src/` (40파일) — ai/, commands/, tools/, prompts/
- React Frontend: `src-ui/src/` — App.jsx, components/, hooks/
- Tests: `tests/` (15파일)

## 수정 가능한 파일 (리포트만)
- `.gido/sponte/code/reports/agent-harness-review.md`

## 제약 조건
1. agent-harness 코드 수정 절대 금지 (READ-ONLY 리뷰)
2. 리포트는 한국어로 작성
3. 이슈 분류: CRITICAL / HIGH / MEDIUM / LOW
4. 각 이슈에 파일 경로 + 라인 번호 + 근거 + 제안 포함
5. 리뷰 카테고리: 보안, 성능, 아키텍처, 에러 처리, 테스트 커버리지, 코드 품질
6. **하드코딩된 API 키/시크릿은 의도된 설계 — 리뷰 대상에서 제외**

## 리뷰 관점
1. **보안**: 하드코딩된 시크릿, SQL 인젝션, XSS, CSRF, ChaCha20 키 파생 안전성
2. **에러 처리**: unwrap() 남용, panic 경로, anyhow vs thiserror 혼용
3. **아키텍처**: CLI/Tauri 코드 중복, TransportClient 공유 패턴, tool 모듈 구조
4. **성능**: 불필요한 clone, blocking vs async 혼용, SSE 스트리밍 효율
5. **테스트**: wiremock 테스트 커버리지, 미테스트 모듈, edge case
6. **코드 품질**: 36KB cli.rs 분할 필요성, dead code, 미사용 import

## 가설 후보
1. 보안 리뷰 (시크릿, 암호화, 권한 체계)
2. 에러 처리 패턴 리뷰 (unwrap, panic, Result 일관성)
3. 아키텍처 리뷰 (모듈 구조, 중복, 의존성)
4. 성능 리뷰 (async, clone, SSE)
5. 테스트 리뷰 (커버리지, 누락 모듈)
6. 프론트엔드 리뷰 (React 훅, XSS, 상태 관리)

## 베이스라인
- 현재 리포트: 없음 (초기 상태)
- 목표: 커버리지 80%+, 이슈 20개+, 실행 가능 제안 90%+
