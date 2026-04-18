# Sponte Session — spec track

## 설정
- **트랙**: spec
- **대상 스펙**: kr-pms
- **시작 시각**: 2026-04-18T09:20:00+09:00
- **KEEP 임계값**: 0.0
- **전략 사이클**: 30회

## 실험 로그

| # | 가설 | 결과 | 판정 | 점수 변화 |
|---|------|------|------|----------|
| 1 | 분모에서 테이블 행 제외 → Readable 개선 | Overall 80.3→81.6, Readable 56.1→62.3 | KEEP | +1.3 / +6.2 |
| 2 | 분모를 total_requirements로 단순화 | Overall 81.6→87.1, Readable 62.3→90.0 | KEEP | +5.5 / +27.7 |
| 3 | ID 커버리지 regex 버그 수정 | Overall 87.1→89.1, Trackable 56→76 | KEEP | +2.0 / +20.0 |

## 전략 로그

| 사이클 | 전략 | 근거 | 결과 |
|--------|------|------|------|
| 0 | Readable/Trackable 집중 개선 | 현재 최대 약점 (56.1, 56.0) | Round 1: Readable +6.2 |
