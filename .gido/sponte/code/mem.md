# Sponte Memory

## Confirmed Facts
- WORKS AI: Tauri 2 데스크톱 AI 어시스턴트, Cargo workspace 2 멤버 (works CLI + klic-ai-assistant)
- Rust 84파일 (CLI 44 + Tauri 40), React JS 프론트엔드, 테스트 15파일
- 이원화 구조: 클릭웍스 (OpenAI/Claude, tool use) + KLIC AI (Monica, 텍스트만)
- ChaCha20-Poly1305 암호화 (session.json, monica-models.json)
- cli.rs 36KB (분할 후보), ChatWindow.jsx 45KB (분할 후보)
- [R1] 초기 리포트 생성 완료: review_score=71 (coverage=65, issues=100, categories=100, depth=9)
- [R1] CRITICAL 8건 발견: 하드코딩 키 4건, XSS 1건, 테스트 부재 3건
- [R1] 보안 점수 2/10 — 즉시 키 로테이션 필요
- [R1] 커버리지 13/20 핵심 파일 — safety.rs, pathing.rs, feed.rs, engine.rs, types.rs, ModelSelector.jsx, SettingsModal.jsx 미포함
- [R1] depth 점수 최저(9점) — 리포트 분량 465줄 / 목표 5000줄
- [R2] 아키텍처 리뷰 통합으로 review_score 71→78: coverage 65→85%, issues 27→41, depth 465→686줄
- [R2] 새 CRITICAL 2건 발견: Path Traversal (files.rs), Casdoor 시크릿 하드코딩 (casdoor.rs)
- [R2] 미커버 3파일: MarkdownRenderer.jsx, Sidebar.jsx, ToolCallCard.jsx

## Active Hypotheses

## Rejected Hypotheses

## Bad Patterns (반복 방지)

## Useful Patterns (재활용)
- [P1] 3에이전트 병렬 디스패치가 초기 리포트에 효과적 (보안+코드+테스트 동시)
- [P2] CRITICAL 이슈가 보안과 테스트에 집중 — 아키텍처/성능은 MEDIUM 수준

## Strategy Skills (검증된 전략 패턴)
- [S1] infrastructure_first: 인프라 복구를 최적화보다 항상 우선
- [S2] false_positive_check: crash 반복 시 crash_pattern 자체를 의심
- [S3] direct_execution_debug: 스크립트 직접 실행으로 false positive 식별
- [S4] parallel_review: 보안/코드/테스트 3관점 병렬 에이전트로 초기 커버리지 극대화 (R1에서 검증)

## Open Questions
- guardrail.rs와 safety.rs의 역할 차이는? → R2에서 직접 읽어 확인
- Monica 세션 배정 로직의 보안 취약점은? → R1에서 부분 확인 (round-robin, rate limit 미관리)
- permission.rs의 권한 체계는 충분히 세분화되었는가? → R1에서 부분 확인 (클라이언트 사이드 변조 가능)
- depth 점수를 어떻게 올릴 것인가? → 파일별 상세 분석 + 코드 인용 추가
