---
name: duplicate-requirement-id
maps_to: K-SPEC-001
severity: CRITICAL
---
## pattern
동일한 요구사항 ID([G-XXX-YYY-NNN] 형식)가 둘 이상의 스펙에 정의되어 있다.

## evidence_flow
① 모든 스펙에서 [대문자-숫자-하이픈] 형식의 요구사항 ID 추출
② ID별로 등장하는 스펙 목록을 집계
③ 동일 ID가 2개 이상의 스펙에 존재하면 중복 이슈 생성 — 관련 스펙 경로·의미 충돌 가능성 명시
