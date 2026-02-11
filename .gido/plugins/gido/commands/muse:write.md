---
name: gido:muse:write
description: MUSE 메모리 파일 전체 내용을 작성할 때 사용
cli_command: gido muse write --type <type> --content <content>
category: muse
arguments:
  - name: --type
    description: 파일 타입 (soul, memory, heartbeat)
    required: true
    type: string
  - name: --content
    description: 파일 내용 (마크다운 형식)
    required: true
    type: string
  - name: --file
    description: 내용 파일 경로 (--content 대안)
    required: false
    type: string
examples:
  - command: gido muse write --type soul --content "# Project Soul\n\n## Vision\n..."
    description: 프로젝트 소울 직접 작성
  - command: gido muse write --type memory --file memory-backup.md
    description: 파일에서 메모리 작성
related:
  - gido:muse:read
  - gido:muse:append
  - gido:muse:list
workflows:
  - name: "MUSE 복원 워크플로우"
    steps:
      - 백업 파일 읽기
      - gido:muse:write
      - 내용 복원 확인
  - name: "MUSE 대량 업데이트 워크플로우"
    steps:
      - 내용 준비
      - gido:muse:write
      - gido:muse:read
      - 업데이트 확인
---

# /gido:muse:write - MUSE 파일 작성

## 개요

MUSE 메모리 파일의 전체 내용을 작성합니다. 기존 파일 내용을 새 내용으로 대체합니다.

**핵심 원칙**: 직접적인 파일 제어. 전체 교체가 필요할 때 전체 MUSE 파일을 작성합니다.

## 사용 시기

**다음 경우에 사용:**
- 백업에서 MUSE 복원
- 메모리 내용 대량 업데이트
- 전체 파일 내용 교체
- 다른 시스템에서 마이그레이션

**다음 경우에 사용하지 않음:**
- 단일 항목 추가 (대신 `/gido:muse:append` 사용)
- 파일 읽기 (대신 `/gido:muse:read` 사용)
- 패턴 분석 실행 (대신 `/gido:muse:analyze` 사용)

## CLI 명령어

```bash
gido muse write --type <type> --content <content> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `--type` | string | 예 | 파일 타입: soul, memory, heartbeat |
| `--content` | multi | 예* | 파일 내용 (마크다운) |
| `--file` | path | 예* | 내용 파일 경로 |

*`--content` 또는 `--file` 중 하나가 필수

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--backup` | flag | 작성 전 기존 파일 백업 | true |
| `--validate` | flag | 내용 형식 검증 | true |
| `--dry-run` | flag | 작성될 내용 표시 | false |

## 파일 타입

| 타입 | 파일 | 목적 |
|------|------|---------|
| soul | soul.md | 프로젝트 정체성, 비전, 철학 |
| memory | memory.md | 학습된 패턴과 지식 |
| heartbeat | heartbeat.md | 활동 추적 및 상태 |

## 사용 예시

### 소울 내용 작성

```bash
gido muse write --type soul --content '# Project Soul

## Vision
TDD를 모두에게 접근 가능하게 만드는 도구 구축

## Philosophy
- 품질 우선
- 모든 곳에 자동화
- 지속적 학습

## Identity
GIDO CLI: 스펙 주도 개발 도구
'
```

**출력:**
```markdown
✅ soul.md에 작성 중...

### 백업 생성됨
  → soul.md.backup

### 내용 작성 중 (245 bytes)
  ✅ 형식 검증됨
  ✅ 내용 작성됨

### 파일 업데이트됨
  타입: soul
  크기: 245 bytes
  백업: soul.md.backup
```

### 파일에서 메모리 작성

```bash
gido muse write --type memory --file memory-backup.md
```

**출력:**
```markdown
✅ 파일에서 memory.md에 작성 중...

### 소스 읽기
  파일: memory-backup.md
  크기: 8.5 KB

### 백업 생성됨
  → memory.md.backup

### 내용 작성 중
  ✅ 8,432 bytes 작성됨

### 파일 업데이트됨
  타입: memory
  크기: 8.4 KB
  항목: 142 패턴
```

### 미리보기 (Dry Run)

```bash
gido muse write --type soul --content '# New Soul' --dry-run
```

**출력:**
```markdown
⚠️  미리보기 모드 - 변경사항 없음

### soul.md에 작성될 내용:

```markdown
# New Soul
```

### 파일 정보:
  크기: 10 bytes
  라인: 1

### 변경사항 적용을 위해 --no-dry-run 사용
```

### 하트비트 대량 업데이트

```bash
gido muse write --type heartbeat --content '# MUSE Heartbeat

## Activity Log

| Date | Event | Details | Impact |
|------|-------|---------|--------|
| 2026-02-09 | Pattern Learning | 12개 새 패턴 학습 | +12 instincts |
| 2026-02-09 | Skill Extraction | error-handling 스킬 추출 | +1 skill |
'
```

**출력:**
```markdown
✅ heartbeat.md에 작성 중...

### 내용 작성 중 (312 bytes)
  ✅ 테이블 형식 검증됨
  ✅ 내용 작성됨

### 파일 업데이트됨
  타입: heartbeat
  크기: 312 bytes
  항목: 2 활동
```

## 내용 형식

### soul.md 형식

```markdown
# Project Soul

## Vision
이 프로젝트가 달성하고자 하는 것은?

## Philosophy
우리의 핵심 원칙은?

## Identity
우리는 누구인가? 무엇이 우리를 독특하게 만드는가?

## Values
우리가 중요하게 생각하는 것은?

## Goals
- 단기 (0-3개월)
- 중기 (3-6개월)
- 장기 (6개월 이상)
```

### memory.md 형식

```markdown
# MUSE Memory

## Learning Statistics

- **Total Patterns**: 142
- **Skills Extracted**: 5
- **Rules Established**: 3

## Domain Knowledge

### Authentication (42 patterns)
### Database (38 patterns)
### API Design (35 patterns)

## Code Patterns

### Rust Patterns (67 patterns)
### TypeScript Patterns (28 patterns)

## Lessons Learned

### Session 2026-02-09
**Pattern Learned**: 향상된 스킬 템플릿 형식
**Key Insight**: 사용자는 명확한 안내가 필요함
```

### heartbeat.md 형식

```markdown
# MUSE Heartbeat

## Activity Log

| Date | Event | Details | Impact |
|------|-------|---------|--------|
| 2026-02-09 | Pattern Learning | 12 패턴 학습 | +12 |

## Learning Velocity

| Period | Patterns | Skills | Average Confidence |
|--------|----------|--------|-------------------|
| Week 1 | 45 | 2 | 82% |

## Milestones

- [x] MUSE 시스템 초기화됨
- [x] 첫 번째 패턴 학습됨
- [ ] 200 패턴 마일스톤
```

## 백업 동작

기본적으로 `gido muse write`는 백업을 생성합니다:

```
.gido/muse/
├── soul.md          # 현재 파일
├── soul.md.backup   # 작성 전 백업
├── memory.md
├── memory.md.backup
├── heartbeat.md
└── heartbeat.md.backup
```

백업 비활성화:
```bash
gido muse write --type soul --content '...' --no-backup
```

## 검증

### 형식 검증

```bash
gido muse write --type memory --content 'Invalid format' --validate
```

검증 항목:
- 마크다운 구문
- 필수 섹션 존재
- 테이블 형식 (heartbeat)
- 헤더 구조

### 검증 오류

```markdown
❌ 검증 실패

### 오류:
  - 필수 섹션 누락: ## Learning Statistics
  - heartbeat에서 잘못된 테이블 형식
  - 15번째 줄에 마크다운 구문 오류

### 문제를 수정하거나 --no-validate로 건너뛰기
```

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:muse:read` | MUSE 파일 읽기 |
| `/gido:muse:append` | 파일에 항목 추가 |
| `/gido:muse:list` | MUSE 파일 나열 |
| `/gido:muse:analyze` | 패턴 분석 |

## 팁

- **항상 백업**: 안전을 위해 백업 활성화 유지
- **먼저 검증**: 형식 확인을 위해 `--validate` 사용
- **미리보기**: `--dry-run`으로 변경사항 미리보기
- **파일 사용**: 큰 내용의 경우 `--content` 대신 `--file` 사용
- **버전 관리**: 기록을 위해 백업 커밋

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "검증 실패" | 내용 형식 확인 또는 `--no-validate` 사용 |
| "파일이 너무 큼" | 인라인 내용 대신 `--file` 사용 |
| "작성 실패" | 권한 및 디스크 공간 확인 |
| "백업 실패" | 사용 가능한 공간 확인 또는 `--no-backup` 사용 |

## 종료 코드

| 코드 | 의미 | 동작 |
|------|---------|--------|
| 0 | 파일 작성됨 | 작업 계속 |
| 1 | 파일을 찾을 수 없음 | MUSE 초기화 확인 |
| 2 | 잘못된 타입 | 유효한 타입 사용: soul, memory, heartbeat |
| 3 | 검증 실패 | 내용 수정 또는 검증 건너뛰기 |
| 4 | 작성 오류 | 권한 및 디스크 공간 확인 |

## 백업에서 복원

```bash
# 백업 복원
mv .gido/muse/soul.md.backup .gido/muse/soul.md

# 또는 작성 명령어 사용
gido muse write --type soul --file .gido/muse/soul.md.backup
```

## 다른 시스템에서 마이그레이션

```bash
# 이전 시스템에서 내보내기
old-system export > my-memory.md

# MUSE로 가져오기
gido muse write --type memory --file my-memory.md

# 가져오기 확인
gido muse read --type memory
```

## 내용 템플릿

### 최소 소울

```bash
gido muse write --type soul --content '# Project Soul

## Vision
<!-- 여기에 비전 작성 -->

## Philosophy
<!-- 여기에 원칙 작성 -->

## Identity
<!-- 여기에 정체성 작성 -->

## Values
<!-- 여기에 가치 작성 -->'
```

### 최소 메모리

```bash
gido muse write --type memory --content '# MUSE Memory

## Learning Statistics

- **Total Patterns**: 0
- **Skills Extracted**: 0

## Domain Knowledge

<!-- 학습 시 도메인 추가 -->'
```

### 최소 하트비트

```bash
gido muse write --type heartbeat --content '# MUSE Heartbeat

## Activity Log

| Date | Event | Details | Impact |
|------|-------|---------|--------|
| $(date +%Y-%m-%d) | Init | MUSE 초기화됨 | 시스템 준비됨 |'
```
