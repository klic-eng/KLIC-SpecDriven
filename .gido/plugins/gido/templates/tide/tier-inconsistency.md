---
name: tier-inconsistency
maps_to: K-SPEC-003
severity: HIGH
---
## pattern
스펙 A가 MVP 티어인데 의존하는 스펙 B가 RFP 티어여서 MVP 릴리스에서 의존성을 충족할 수 없다.

## evidence_flow
① 각 스펙의 tier 필드 추출 (mvp/core/product/rfp)
② 스펙 간 의존 관계(G-SFR·G-DAR 등에서 다른 스펙 ID 참조) 파악
③ 상위 티어(MVP)가 하위 티어(RFP) 스펙에 의존하면 이슈 생성 — 티어·스펙명 명시
