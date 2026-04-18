# Sponte Program: spec track

## 대상
- **스펙**: kr-pms (한국형 건설 프로젝트 관리 시스템)
- **경로**: `.gido/specs/kr-pms/`
- **파일**: requirements.md, design.md, tasks.md, acceptance.md

## 목표
TRUST+ 10 요소 점수 향상 (현재 Overall: 80.3)

### 현재 점수
| 요소 | 점수 | 목표 |
|------|------|------|
| Traceability | 90.0 | 유지 |
| Tested | 90.0 | 유지 |
| Rapid | 85.0 | 유지 |
| Readable | 56.1 | ≥80 |
| User-centric | 100.0 | 유지 |
| Unified | 100.0 | 유지 |
| Standard | 100.0 | 유지 |
| Secured | 85.0 | ≥90 |
| Test-driven | 85.0 | ≥90 |
| Trackable | 56.0 | ≥80 |

## 메트릭 가중치
- TRUST+ 점수: 0.4
- EARS 준수율: 0.3
- 완전성 (누락 섹션 비율): 0.2
- 헌법 준수: 0.1

## KEEP 임계값
- **0.0**: 모든 개선을 KEEP 판정

## 전략 사이클
- **간격**: 30회 실험마다 전략 재평가

## 수정 불가 영역
- **frontmatter/메타데이터**: YAML frontmatter (spec_id, version, status 등) 수정 금지
- RTM 테이블 행 구조 변경 금지 (내용 보강은 허용)
- 헌법 준수 섹션 (G-COR-CONST) 수정 금지

## 제약 조건
- EARS + RFC 2119 표기법 유지
- 요구사항 ID 체계 (G-XXX-NNN) 유지
- 티어 아이콘 (🟢🔵🟡🔴) 유지
- 한국어-영어 혼합 문서 규격 유지

## 실험 범위
1. **Readable 향상** (56.1 → ≥80): EARS 키워드 밀도, RFC 2119 볼드 마킹, 티어 아이콘 보강
2. **Trackable 향상** (56.0 → ≥80): 태스크 상태 추적, ID 일관성, task→req 역참조
3. **Secured/Test-driven 미세 조정** (85 → ≥90): 보안 테스트 항목, 커버리지 목표 구체화
