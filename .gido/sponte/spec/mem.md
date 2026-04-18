# Sponte Memory — spec track

## 초기 상태 (2026-04-18)

### 대상 스펙: kr-pms
- Overall: 80.3 → 81.6 (R1) → 87.1 (R2 KEEP)
- Readable: 56.1 → 62.3 (R1) → 90.0 (R2 KEEP) ✓ 목표달성
- EARS 준수율: 58.2% → 68.2% → 100.0%
- Trackable: 56.0 (미개선, 다음 타겟)

### 알려진 패턴
- EARS 준수율 분모가 요구사항 라인 기준으로 변경됨 (total_lines → req_lines)
- Round 1: 테이블 행(`|`)을 분모에서 제외 → Readable +6.2, EARS 준수율 +10%
- Round 2: 분모를 total_requirements로 단순화 → Readable +27.7 (62.3→90.0)
- Readable 점수는 7개 세부 항목 합산 (EARS 20 + RFC2119 20 + Tier 15 + ID 15 + 섹션 10 + 용어 10 + 표 10)
- Trackable 점수는 6개 세부 항목 합산 (ID 일관성 20 + 커버리지 20 + 상태추적 20 + task-req 20 + 진행률 10 + 다양성 10)

### 확인된 사실
- [RN-1] kr-pms 요구사항 라인은 이미 100% 볼드+티어 적용됨. Readable 낮은 점수는 분모 팽창이 원인
- [RN-2] RTM 테이블(14줄), EARS 가이드(6줄)가 분모 포함 → 테이블 행 제외로 6.2pt 개선
- [RN-3] 분모에서 테이블 제거 후에도 62.3 → 아직 80 미만. total_requirements로 단순화 → 90.0 달성
- [RN-4] 긍정적 정의(total_requirements)가 부정적 배제(테이블/YAML/코드블록 제거)보다 유지보수 용이

### 기각된 가설
- (없음)

### Crash 기록
- (없음)

### 실험 제약
- frontmatter 수정 금지
- G-COR-CONST 섹션 수정 금지
- 요구사항 ID 체계 변경 금지
