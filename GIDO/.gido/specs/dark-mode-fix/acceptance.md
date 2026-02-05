---
spec_id: "dark-mode-fix"
version: "1.0.0"
tier: "mvp"
status: "draft"

# 자동화용 테이블
acceptance:
  - { id: AC-DARK-001, requirement: G-SFR-DARK-001, status: pending }
  - { id: AC-DARK-002, requirement: G-SFR-DARK-002, status: pending }
  - { id: AC-DARK-003, requirement: G-SFR-DARK-003, status: pending }
  - { id: AC-UIR-001, requirement: G-UIR-DARK-001, status: pending }
  - { id: AC-UIR-002, requirement: G-UIR-DARK-002, status: pending }

definition_of_done:
  - { item: "모든 테스트 통과", status: pending }
  - { item: "코드 리뷰 완료", status: pending }
  - { item: "다크모드 전환 기능 작동", status: pending }
  - { item: "플래시 발생하지 않음", status: pending }
  - { item: "localStorage에 테마 저장됨", status: pending }
