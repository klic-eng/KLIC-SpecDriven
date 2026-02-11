---
name: gido:progress
description: 프로젝트 진행률, 스펙 구현 상태를 볼 때 사용 (기도북)
cli_command: gido project status [feature] [options]
category: project
arguments:
  - name: feature
    description: 상세 진행률을 위한 특정 기능
    required: false
    type: string
  - name: --detailed
    description: 작업 분해와 함께 상세 진행률 표시
    required: false
    type: boolean
  - name: --format
    description: 출력 형식 (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido progress
    description: 전체 프로젝트 진행률 표시
  - command: gido progress media-gallery --detailed
    description: media-gallery 상세 진행률 표시
  - command: gido progress --format json
    description: 진행률을 JSON으로 내보내기
related:
  - gido:project:status
  - gido:util:list
  - gido:spec
workflows:
  - name: "진행률 워크플로우"
    steps:
      - gido:progress
      - 미완료 항목 식별
      - 다음 단계 계획
      - 구현 계속
---

# /gido:progress - 프로젝트 진행률 (기도북)

## 개요

프로젝트 및 기능 진행률을 확인합니다. 스펙 구현 상태, 작업 완료도, 테스트 커버리지를 추적합니다.

**핵심 원칙**: 가시성이 진행을 이끕니다. 완료된 것과 다음 것을 확인하세요.

**기도북 (Prayer Book)** = 스펙 대시보드

## 사용 시기

**다음 경우에 사용:**
- 프로젝트 상태 확인
- 기능 진행률 검토
- 다음 단계 계획
- 스프린트 리뷰
- 상태 미팅

**다음 경우에 사용하지 않음:**
- 모든 스펙 나열 (대신 `gido util list specs` 사용)
- 품질 확인 (대신 `gido quality` 사용)

## CLI 명령어

```bash
gido project status [feature] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `feature` | string | 아니오 | 상세 진행률을 위한 특정 기능 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--detailed` | flag | 상세 작업 분해 표시 | false |
| `--format` | string | 출력: text, json, markdown | text |
| `--tier` | string | 티어로 필터링 (mvp, core, product, rfp) | 전체 |
| `--sort` | string | 정렬 기준: name, status, progress | status |

## 진행률 표시

### 전체 진행률

```bash
gido progress
```

**출력:**
```markdown
## GIDO 기도북 (Prayer Book) - 프로젝트 진행률

### 기능 개요

| 기능 | 티어 | 상태 | 진행률 | 작업 | 커버리지 |
|---------|------|--------|----------|-------|----------|
| user-auth | MVP | ✅ 완료 | 100% | 5/5 | 87% |
| database | MVP | ✅ 완료 | 100% | 3/3 | 92% |
| api-core | MVP | 🔄 진행 중 | 80% | 12/15 | 72% |
| media-gallery | MVP | 🔄 진행 중 | 67% | 4/6 | 65% |
| payment | Core | 📝 초안 | 0% | 0/8 | - |
| admin-panel | Core | 📝 초안 | 0% | 0/10 | - |
| notifications | Product | ⏳ 계획됨 | 0% | 0/6 | - |
| analytics | Product | ⏳ 계획됨 | 0% | 0/4 | - |

### 요약
- **전체 기능**: 8
- **완료**: 2 (25%)
- **진행 중**: 2 (25%)
- **대기 중**: 4 (50%)
- **전체 진행률**: 43%

### 티어별 진행률
| 티어 | 기능 | 완료 | 진행 중 | 대기 중 |
|------|----------|----------|-------------|--------|
| MVP | 4 | 2 (50%) | 2 (50%) | 0 |
| Core | 2 | 0 | 0 | 2 (100%) |
| Product | 2 | 0 | 0 | 2 (100%) |

### 품질 지표
- **평균 커버리지**: 79%
- **스펙 준수**: 100%
- **헌법 위반**: 0
- **TRUST+ 5 점수**: 82/100

### 다음 단계
1. api-core 완료 (3개 작업 남음)
2. media-gallery 완료 (2개 작업 남음)
3. payment 구현 시작
```

### 상세 기능 진행률

```bash
gido progress media-gallery --detailed
```

**출력:**
```markdown
## media-gallery - 상세 진행률

### 상태: 🔄 진행 중 (67%)

### 요구사항 상태
| ID | 티어 | 요구사항 | 상태 | 구현 |
|----|------|-------------|--------|----------------|
| G-SFR-MEDIA-001 | MVP | 이미지 업로드 | ✅ | src/upload.rs:42 |
| G-SFR-MEDIA-002 | MVP | 이미지 리사이즈 | ✅ | src/resize.rs:15 |
| G-SFR-MEDIA-003 | MVP | 메타데이터 추출 | 🔄 | src/metadata.rs:8 |
| G-SFR-MEDIA-004 | MVP | 썸네일 생성 | ⏳ | - |
| G-DAR-MEDIA-001 | MVP | 저장소 스키마 | ✅ | migrations/001.sql |
| G-SER-MEDIA-001 | MVP | 파일 크기 제한 | 🔄 | src/validate.rs:22 |

### 작업 분해
| 작업 | 상태 | RED | GREEN | REFACTOR | 커버리지 |
|------|--------|-----|-------|----------|----------|
| 1. 업로드 엔드포인트 | ✅ | ✅ | ✅ | ✅ | 85% |
| 2. 리사이즈 서비스 | ✅ | ✅ | ✅ | ✅ | 92% |
| 3. 메타데이터 파서 | 🔄 | ✅ | 🔄 | - | 45% |
| 4. 썸네일 생성기 | ⏳ | ❌ | - | - | 0% |
| 5. 저장소 백엔드 | ✅ | ✅ | ✅ | ✅ | 88% |
| 6. 검증 미들웨어 | 🔄 | ✅ | ✅ | - | 72% |

### TDD 진행률
- **RED**: 6/6 테스트 작성됨 ✅
- **GREEN**: 4/6 테스트 통과 (67%)
- **REFACTOR**: 3/6 리팩토링됨 (50%)

### 차단 요소
- ⚠️ 작업 3: 이미지 형식 명세 대기 중
- ⚠️ 작업 4: 작업 3에 의해 차단됨

### 예상 완료
- **남은 작업**: 2
- **예상 노력**: 4시간
- **목표 날짜**: 2026-02-11
```

## 상태 표시기

| 상태 | 아이콘 | 설명 |
|--------|------|-------------|
| 완료 | ✅ | 모든 요구사항 구현됨 |
| 진행 중 | 🔄 | 구현 진행 중 |
| 초안 | 📝 | 스펙 작성됨, 시작되지 않음 |
| 계획됨 | ⏳ | 예약됨, 시작되지 않음 |
| 차단됨 | 🚫 | 의존성으로 차단됨 |

## 진행률 계산

```
기능 진행률 = (구현된 요구사항 / 전체 요구사항) × 100
작업 진행률 = (완료된 작업 / 전체 작업) × 100
전체 진행률 = (기능 진행률 합계 / 전체 기능)
```

## 사용 예시

### 빠른 개요

```bash
gido progress
```

모든 기능을 한눈에 표시합니다.

### MVP 진행률만

```bash
gido progress --tier mvp
```

MVP 티어 진행률을 표시합니다.

### 상태별 정렬

```bash
gido progress --sort progress
```

완료 순서대로 기능을 표시합니다.

### 진행률 내보내기

```bash
gido progress --format json --output progress.json
```

보고 대시보드용으로 내보냅니다.

### 마크다운 보고서

```bash
gido progress --format markdown --output PROGRESS.md
```

문서를 생성합니다.

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:project:status` | 프로젝트 상태 요약 |
| `/gido:util:list` | 스펙 및 리소스 나열 |
| `/gido:spec` | 스펙 보기/편집 |

## 팁

- **정기적으로 검토**: 매주 또는 격주로 진행률 확인
- **상세 모드 사용**: 기능의 전체 작업 분해 확인
- **차단 요소 추적**: 의존성 식별 및 해결
- **보고서 내보내기**: 대시보드용 `--format json` 사용
- **진행률별 정렬**: 완료가 가까운 것 확인

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "진행률 데이터 없음" | 먼저 `gido project init` 실행 |
| "작업 표시 안됨" | 스펙 디렉토리의 tasks.md 확인 |
| "커버리지를 찾을 수 없음" | 먼저 테스트 실행 |
| "진행률 오래됨" | 업데이트를 위해 `gido analyze sync` 실행 |

## 종료 코드

| 코드 | 의미 | 동작 |
|------|---------|--------|
| 0 | 진행률 표시됨 | 출력 검토 |
| 1 | 기능을 찾을 수 없음 | 기능 이름 확인 |
| 2 | 진행률 데이터 없음 | 먼저 프로젝트 초기화 |

## 진행률 추적

### 자동 업데이트

진행률은 다음 때 자동 업데이트:
- 테스트 통과 (GREEN 상태)
- 요구사항 구현됨
- 스펙 검증됨

### 수동 업데이트

`tasks.md`에서 작업 상태 업데이트:
```markdown
## 작업
- [x] 작업 1 - 완료
- [ ] 작업 2 - 진행 중
- [ ] 작업 3 - 대기 중
```

### 진행률 데이터 소스

진행률 데이터는 다음에서 가져옵니다:
1. **스펙 파일** - 요구사항 및 상태
2. **tasks.md** - 작업 완료
3. **테스트 결과** - 커버리지 데이터
4. **매핑 데이터** - 구현 상태

## 대시보드 통합

웹 대시보드에서 실시간 진행률 표시:
```bash
gido web start
# http://localhost:5555 방문
```

대시보드 포함:
- 진행률 차트
- 번다운 그래프
- 트렌드 분석
- 차단 요소 알림
