# GIDO Chobo PDCA 설계서

> **작성일**: 2026-01-31
> **상태**: 확정
> **버전**: 1.0

---

## 1. 개요

### 1.1 목적
비개발자, PM, 기획자를 위한 간소화 PDCA 방법론을 기존 GIDO 시스템과 완전히 통합하여 구현한다.

### 1.2 핵심 원칙
- 기존 GIDO 시스템과 완전 호환
- EARS + RFC 2119 형식 유지 (품질 점수 호환)
- 초보자를 위한 풍부한 예시와 가이드 제공

---

## 2. 파일 구조

```
.gido/specs/chobo/
├── {project-name}/
│   ├── requirements.md    # Plan (기획) - EARS+RFC2119 형식
│   ├── design.md          # Design (설계)
│   ├── tasks.md           # 작업 목록
│   ├── acceptance.md      # Check (검증)
│   └── report.md          # Report (완료보고) ← NEW
└── _archive/
    └── {archived-project}/
```

### 2.1 파일 매핑

| PDCA 단계 | 파일명 | 역할 |
|-----------|--------|------|
| Plan | requirements.md | 기획 - 무엇을 만들지 |
| Design | design.md | 설계 - 어떻게 만들지 |
| (Tasks) | tasks.md | 작업 목록 |
| Check | acceptance.md | 검증 - 완료 기준 |
| Act/Report | report.md | 완료 보고 (NEW) |

### 2.2 템플릿 특징
- Frontmatter: 기존 GIDO 형식 완전 호환
- Body: 6-7개 중간 섹션으로 간소화
- 형식: EARS + RFC 2119 유지
- 예시: 초보자용 풍부한 예시 포함

---

## 3. CLI 명령어

### 3.1 미러링 명령어 (gido spec과 동일 기능)

```bash
gido chobo new {name}         # chobo 스펙 생성
gido chobo list               # chobo 프로젝트 목록
gido chobo status {name}      # 상태 확인
gido chobo validate {name}    # 검증
gido chobo export {name}      # 내보내기
gido chobo scan               # chobo 폴더 스캔
```

### 3.2 chobo 전용 명령어

```bash
gido chobo next {name}        # 다음 PDCA 단계 안내
gido chobo guide              # PDCA 워크플로우 가이드 출력
gido chobo archive {name}     # 완료 프로젝트 → _archive 이동
gido chobo convert {name}     # 정식 스펙으로 승격
```

### 3.3 기존 명령어 플래그

```bash
gido spec new {name} --chobo  # = gido chobo new {name}
```

---

## 4. 워크플로우

### 4.1 PDCA 흐름

```
① Plan (requirements.md)
    ↓
② Design (design.md)
    ↓
③ Tasks (tasks.md)
    ↓
④ Check (acceptance.md)
    ↓
⑤ Report (report.md)
    ↓
┌───────────┴───────────┐
↓                       ↓
archive                 convert
(_archive/)        (.gido/specs/{name}/)
```

### 4.2 next 판단 로직

파일 존재 + `status: done` 모두 충족해야 다음 단계 진행:

| 현재 상태 | 다음 안내 |
|----------|----------|
| 파일 없음 | → `new` 안내 |
| requirements.md 있음, status≠done | → 기획서 완성 안내 |
| requirements.md done | → Design 단계 |
| design.md done | → Tasks 작성 |
| tasks.md done | → Check 단계 |
| acceptance.md done | → Report 단계 |
| report.md done | → 완료! archive/convert 안내 |

### 4.3 convert 프로세스

```
gido chobo convert {name}
  │
  ├─ 1. validate 실행 → 실패 시 중단
  │
  ├─ 2. 누락 섹션 자동 추가 (빈 상태)
  │
  ├─ 3. .gido/specs/{name}/ 로 복사
  │
  └─ 4. 원본 → .gido/specs/chobo/_archive/{name}/ 이동
```

---

## 5. 구현 계획

### 5.1 Rust 파일 구조

```
src/commands/
├── chobo/
│   ├── mod.rs              # 모듈 진입점
│   ├── new.rs              # chobo new
│   ├── list.rs             # chobo list
│   ├── status.rs           # chobo status
│   ├── validate.rs         # chobo validate
│   ├── export.rs           # chobo export
│   ├── scan.rs             # chobo scan
│   ├── next.rs             # chobo next (전용)
│   ├── guide.rs            # chobo guide (전용)
│   ├── archive.rs          # chobo archive (전용)
│   └── convert.rs          # chobo convert (전용)
└── spec/
    └── new.rs              # --chobo 플래그 추가
```

### 5.2 템플릿 파일

```
.gido/templates/chobo/
├── requirements.md         # 6-7개 섹션, 예시 풍부
├── design.md               # 간소화 + 예시
├── tasks.md                # 간소화 + 예시
├── acceptance.md           # 간소화 + 예시
└── report.md               # NEW - 완료보고 템플릿
```

### 5.3 Phase 별 작업

| Phase | 작업 | 파일 수 |
|-------|------|:-------:|
| 1 | 기반 구조 (모듈, CLI 등록) | 3 |
| 2 | 미러링 명령어 (new, list, status, validate, export, scan) | 6 |
| 3 | 전용 명령어 (next, guide, archive, convert) | 4 |
| 4 | 템플릿 작성 (5개) | 5 |
| 5 | 통합 (--chobo 플래그, 테스트) | 2 |
| **합계** | | **20** |

---

## 6. 변경 이력

| 버전 | 날짜 | 변경 내용 |
|------|------|----------|
| 1.0 | 2026-01-31 | 초기 설계 확정 |
