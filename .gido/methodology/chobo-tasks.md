# Chobo PDCA 구현 작업 목록

> **기준일**: 2026-01-31
> **목표**: 초보자용 간소화 PDCA 방법론 구현

---

## Phase 1: 기본 구조

- [ ] **1.1** `src/commands/chobo.rs` 모듈 스캐폴드 생성
- [ ] **1.2** `Cargo.toml`에 의존성 추가 (chrono, whoami)
- [ ] **1.3** `src/commands/mod.rs`에 모듈 등록
- [ ] **1.4** `src/main.rs`에 CLI 명령어 연결

## Phase 2: 핵심 기능

- [ ] **2.1** `run_plan()` 함수 구현
- [ ] **2.2** `run_design()` 함수 구현
- [ ] **2.3** `run_check()` 함수 구현
- [ ] **2.4** `run_report()` 함수 구현
- [ ] **2.5** `run_list()` 함수 구현
- [ ] **2.6** `run_archive()` 함수 구현

## Phase 3: 템플릿

- [ ] **3.1** `.gido/templates/chobo-plan.template.md` 작성
- [ ] **3.2** `.gido/templates/chobo-design.template.md` 작성
- [ ] **3.3** `.gido/templates/chobo-check.template.md` 작성
- [ ] **3.4** `.gido/templates/chobo-report.template.md` 작성

## Phase 4: 설정

- [ ] **4.1** `.gido/config/chobo.toml` 생성
- [ ] **4.2** 설정 로드 함수 구현
- [ ] **4.3** 설정 기본값 처리

## Phase 5: 문서

- [ ] **5.1** `.gido/modules/main/gido/commands/chobo.md` 작성
- [ ] **5.2** README에 chobo 섹션 추가
- [ ] **5.3** 예제 프로젝트 생성

## Phase 6: 테스트

- [ ] **6.1** 단위 테스트 작성
- [ ] **6.2** 통합 테스트 작성
- [ ] **6.3** 엔드투엔드 테스트

---

## 진행률

| Phase | 완료 | 진행률 |
|-------|:----:|:------:|
| Phase 1 | 0/4 | 0% |
| Phase 2 | 0/6 | 0% |
| Phase 3 | 0/4 | 0% |
| Phase 4 | 0/3 | 0% |
| Phase 5 | 0/3 | 0% |
| Phase 6 | 0/3 | 0% |
| **전체** | **0/23** | **0%** |

---

## 참고

- 계획서: [.gido/methodology/chobo-pdca-plan.md](./chobo-pdca-plan.md)
