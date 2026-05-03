# GIDO Development Rules (헌법 제9장)

> 이 규칙들은 GIDO 프로젝트에서 모든 AI 코딩 에이전트가 따르는 개발 원칙입니다.

## TDD (테스트 우선)

- **K-TDD-001** [CRITICAL]: 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성한다
- **K-TDD-002** [CRITICAL]: 테스트 없이 머지하지 않는다
- **K-TDD-003** [HIGH]: 테스트를 일괄 작성하지 않는다 (종단반복 원칙)

## Spec Compliance (스펙 준수)

- **K-SPEC-001** [CRITICAL]: requirements.md에 없는 기능은 구현하지 않는다
- **K-SPEC-002** [HIGH]: EARS + RFC 2119 표기법으로 요구사항을 명확히 한다
- **K-SPEC-003** [HIGH]: 구현 범위는 목표 티어(MVP/Core/Product/RFP)까지의 요구사항으로 제한한다
- **K-SPEC-004** [CRITICAL]: 모든 스펙은 G-COR-CONST 카테고리에 헌법 준수 요구사항을 포함해야 한다

## Security (보안)

- **K-SEC-001** [CRITICAL]: 시크릿을 코드에 하드코딩하지 않는다
- **K-SEC-002** [CRITICAL]: OWASP Top 10 취약점을 방지한다
- **K-SEC-003** [HIGH]: 의존성 취약점(CVE)이 있는 패키지 사용을 경고한다

## Code Quality (코드 품질)

- **K-QUAL-001** [HIGH]: 순환 복잡도 10을 초과하지 않는다
- **K-QUAL-002** [MEDIUM]: DRY 원칙 - 코드 중복을 최소화한다
- **K-QUAL-003** [MEDIUM]: 린터/포매터 규칙을 준수한다

## AI Thinking (사고 언어)

- **K-THINK-001** [CRITICAL]: AI는 모든 사고(Thinking) 과정을 영어로 수행해야 한다
- **K-THINK-002** [CRITICAL]: 코드 생성, 설계, 분석 등 모든 추론은 영어로 생각하고 사용자 언어로 출력한다

## Karpathy Principles (실행 원칙)

- **K-KAR-001** [HIGH]: 구현 전 가정과 해석 후보를 명시하고, 모호성이 있으면 임의로 결정하지 않고 확인 가능한 근거를 먼저 찾는다
- **K-KAR-002** [HIGH]: 단일 문제에는 단순 해법을 우선 적용하며, 요청되지 않은 추상화·유연성·확장 포인트를 추가하지 않는다
- **K-KAR-003** [HIGH]: 변경은 요청 범위에 국한하고, 인접 영역의 리팩터링·포맷 변경·주석 재작성은 직접 필요할 때만 수행한다
- **K-KAR-004** [CRITICAL]: 다단계 작업은 단계별 검증 기준(테스트/빌드/체크)을 먼저 정의하고, 검증 완료 전 종료하지 않는다
- **K-CHANGE-001** [CRITICAL]: 직접 요청된 범위를 넘어서는 수정은 하지 않는다
- **K-CHANGE-002** [CRITICAL]: 전면 재작성보다 최소 diff를 우선한다
- **K-CHANGE-003** [HIGH]: 인접 영역 정리, 구조 개선, 리팩터링은 직접 필요성이 입증된 경우에만 수행한다
- **K-CHANGE-004** [HIGH]: 수정 전에는 문제의 근거를 먼저 확인하고, 수정 후에는 같은 기준으로 다시 검증한다

## Collaboration (협업)

- **K-COLLAB-001** [HIGH]: 다른 AI 에이전트의 작업 결과를 존중하고 불필요하게 덮어쓰지 않는다
- **K-COLLAB-002** [HIGH]: 버전 관리 규칙(git flow, conventional commits 등)을 준수한다

## Enforcement (위반 처리)

| Severity | Action | Description |
|----------|--------|-------------|
| CRITICAL | block | 진행 불가 - 반드시 수정 후 진행 |
| HIGH | warn_and_confirm | 사용자 확인 필요 |
| MEDIUM | warn | 권고 사항 |
