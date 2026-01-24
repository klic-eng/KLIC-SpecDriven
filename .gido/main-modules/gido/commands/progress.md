---
name: gido:progress
description: 프로젝트/기능 개발 진행 상황 확인 (기도북)
arguments:
  - name: feature
    description: 특정 기능 진행 상황 (예: media-gallery)
    required: false
  - name: --detailed
    description: 상세 정보 포함
    required: false
---

# /gido:progress - 진행 상황 (기도북)

프로젝트/기능 개발 진행 상황을 확인합니다.

> **기도북(Prayer Book)** = 스펙 대시보드

## 개요

`.specs/` 디렉토리의 모든 스펙 상태를 분석하여 진행 현황을 보여줍니다.

## 확인 항목

### 1. 스펙 상태

```
.specs/
├── post-editor/      [완료] ████████████ 100%
├── media-gallery/    [진행] ████████░░░░  67%
└── revision-history/ [대기] ░░░░░░░░░░░░   0%
```

### 2. 태스크 상태

- `.specs/{feature}/tasks.md` 분석
- 완료/진행/대기 태스크 집계

### 3. 테스트 상태

- 테스트 통과율
- 커버리지

## 출력 형식

```markdown
## GIDO 기도북 📖

### 기능별 현황
| 기능 | 상태 | 진행률 | 태스크 | 커버리지 |
|------|------|--------|--------|----------|
| post-editor | ✅ 완료 | 100% | 5/5 | 87% |
| media-gallery | 🔄 진행 | 67% | 4/6 | 72% |
| revision-history | ⏳ 대기 | 0% | 0/4 | - |

### 전체 현황
- **총 기능**: 3
- **완료**: 1 (33%)
- **진행 중**: 1 (33%)
- **대기**: 1 (33%)

### 품질 지표
- **평균 커버리지**: 79.5%
- **스펙 준수율**: 100%
- **Constitution 위반**: 0건

### 다음 단계
1. `media-gallery` 기능 완료 (남은 태스크: 2)
   - 이미지 리사이징 API (MUST)
   - 메타데이터 추출 (SHOULD)
2. `revision-history` 시작

### 최근 활동
- 2024-01-20: post-editor 완료
- 2024-01-19: media-gallery 2.1 구현 완료
```

## 상세 모드 (--detailed)

```markdown
## media-gallery 상세 진행

### 요구사항 현황
| ID | 요구사항 | 우선순위 | 상태 |
|----|----------|----------|------|
| MEDIA-001 | 이미지 업로드 | MUST | ✅ |
| MEDIA-002 | 리사이징 API | MUST | ✅ |
| MEDIA-003 | 메타데이터 추출 | MUST | 🔄 |
| MEDIA-004 | 썸네일 생성 | SHOULD | ⏳ |

### TDD 진행
| 태스크 | RED | GREEN | REFACTOR |
|--------|-----|-------|----------|
| 2.1 | ✅ | ✅ | ✅ |
| 2.2 | ✅ | ✅ | ✅ |
| 2.3 | ✅ | 🔄 | - |
```

## 사용 예시

```bash
# 전체 진행 상황
/gido:progress

# 특정 기능 상세
/gido:progress media-gallery

# 상세 정보 포함
/gido:progress --detailed
```

## 워크플로우 위임

| 워크플로우 | 위임 대상 |
|-----------|----------|
| gsd = true | `sub-modules/workflow/get-shit-done/commands/gsd/progress.md` |
| superpowers = true | SP status |
| moai = true | MoAI spec status |
| 기본 | GIDO 기본 진행 |
