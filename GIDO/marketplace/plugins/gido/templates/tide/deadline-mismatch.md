---
name: deadline-mismatch
maps_to: K-INV-003
severity: HIGH
---
## pattern
동일한 마일스톤·릴리스·데드라인이 복수의 스펙에 서로 다른 날짜 또는 조건으로 기재되어 있다.

## evidence_flow
① 각 스펙에서 날짜(YYYY-MM-DD), 버전 태그, 마일스톤 키워드 추출
② 동일 마일스톤 키가 복수 스펙에 다른 값으로 등장하는지 비교
③ 충돌하는 날짜/조건이 있으면 이슈 생성 — 스펙명·키·값 명시
