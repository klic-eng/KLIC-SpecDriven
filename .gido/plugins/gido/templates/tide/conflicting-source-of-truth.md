---
name: conflicting-source-of-truth
maps_to: K-INV-001
severity: CRITICAL
---
## pattern
동일 설정/데이터/요구사항 ID가 둘 이상의 스펙에 서로 다른 값으로 존재한다.

## evidence_flow
① 모든 스펙에서 설정 키·데이터 정의(backtick KEY=value 패턴) 추출
② 동일 키가 복수 스펙에 등장하는지 매칭
③ 값이 서로 다르면 충돌 이슈 생성 — 관련 스펙 경로·값·K-INV-001 위반 명시
