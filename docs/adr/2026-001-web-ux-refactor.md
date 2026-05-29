# ADR 2026-001: GIDO Web UX Refactor — Operations Center IA

- **Status**: Accepted
- **Date**: 2026-05-23
- **Deciders**: acc0mplish (llm-claude@klic.co.kr)
- **Related**: `.gido/specs/gido-ux-refactor/design.md`

## Context

GIDO 웹 대시보드는 31개 페이지가 평탄하게 분산되어, 플랫폼 운영자 시점의 통합 조망과 개발자 시점의 작업 동선이 모두 약하다. 사용자가 첨부한 100.png는 단일 화면에 KPI 8개, 9단계 워크플로우, AI 엔진 상태, 프로젝트 분포, 로그 스트림을 통합한 "관제센터" 패러다임을 제시한다.

## Decision

1. 최상위 IA를 **5뷰(Overview / Workflow / Quality & Compliance / AI Engines / Projects)** 로 통폐합한다.
2. 사용자 시점은 **Operator / Developer 이중 모드 헤더 토글**로 처리하며, 모드 분리는 IA가 아니라 위젯 밀도·표시 정보 적응으로 구현한다.
3. **9단계 표준 워크플로우 띠**를 Overview 영구 위젯으로 채택, 클릭 드릴다운 + 호버 미니맵 인터랙션을 제공한다.
4. 컴포넌트 라이브러리로 **shadcn/ui**를 도입한다 (코드 직접 소유, Radix 접근성).
5. 디자인 토큰은 **5-tier(Primitive → Reference → System → Component → Variant)** 로 CSS Variable 구현, 다크 모드 기본. 멀티브랜드·화이트라벨·크로스플랫폼(Native 포팅) 확장 대비.
6. 마이그레이션은 **빅뱅 전환**이며, 격리 브랜치(`feature/ux-v2`)에서 일괄 PR로 진행한다.

## Considered Alternatives

| 대안 | 기각 사유 |
|---|---|
| 도메인 기반 IA (Specs/Engines/Compliance/Analytics) | 운영자 KPI가 흩어져 관제센터 패러다임과 충돌 |
| Operator/Developer 완전 분리 IA | 공통 데이터 이중 노출, 인지부하 증가 |
| 헤드리스 + 자체 컴포넌트 | 일관성 보장 비용이 31→5 통폐합 일정과 충돌 |
| 3-tier 토큰 | 향후 멀티브랜드·화이트라벨·Native 포팅 시 Reference·Variant 레이어 사후 도입 비용이 큼 |
| basic 토큰 | 테마·브랜드 교체 불가 |
| 점진 마이그레이션(/v2/* 병존) | 라우팅·테스트·내부 링크 이중 유지보수 비용이 빅뱅 회귀 폭보다 큼 |

## Consequences

### Positive
- 단일 관제센터로 GIDO 가치 제안(스펙→코드→검증 흐름)의 가시화
- 9단계 워크플로우가 시각적 정체성으로 고정
- shadcn 도입으로 향후 컴포넌트 표준화 비용 감소
- 5-tier 토큰으로 라이트 모드 추가는 System 레이어 교체, 브랜드 교체는 Reference 레이어 교체, Native 포팅은 Primitive·Reference·System JSON export로 처리 가능

### Negative / Risks
- **빅뱅 회귀 폭**: 라우팅·북마크·내부 링크·테스트가 동시 영향. 격리 브랜치 + 라우트 매핑 표 필수
- 31→5 통폐합 시 일부 기존 페이지 기능이 누락될 수 있어, 매핑 표를 requirements 추적성으로 관리
- shadcn 초기 학습·구성 비용 (1~2일)
- Operator/Developer 두 모드에서 동일 위젯의 다른 표현을 각각 유지해야 함

## Verification

- 본 ADR을 참조한 PR 설명은 K-INV-007(설계우선)을 충족한다
- `gido-ux-refactor` 스펙(EARS+RFC 2119)이 본 결정의 요구사항 추적성을 담는다
