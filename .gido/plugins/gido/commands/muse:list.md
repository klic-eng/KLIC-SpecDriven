---
name: gido:muse:list
description: MUSE 메모리 파일과 내용 나열 시 사용
cli_command: gido muse list [options]
category: muse
arguments: []
options:
  - name: --content
    description: 파일 내용 미리보기 표시
    required: false
    type: boolean
  - name: --format
    description: 출력 형식 (text, json, markdown)
    required: false
    type: string
  - name: --type
    description: 유형별 필터링 (soul, memory, heartbeat, instincts, skills, rules, hooks)
    required: false
    type: string
examples:
  - command: gido muse list
    description: 모든 MUSE 파일 나열
  - command: gido muse list --type skills
    description: 스킬 파일 나열
  - command: gido muse list --content
    description: 파일 내용 표시
related:
  - gido:muse:read
  - gido:muse:init
  - gido:muse:analyze
workflows:
  - name: "MUSE 발견 워크플로우"
    steps:
      - gido:muse:list
      - 읽을 파일 선택
      - gido:muse:read
      - 업데이트 또는 추가
---

# /gido:muse:list - MUSE 파일 나열

## 개요

모든 MUSE 메모리 파일과 메타데이터를 나열합니다. 파일 크기, 수정 시간, 내용 미리보기를 표시합니다.

**핵심 원칙**: MUSE 메모리 내용 파악. 학습된 패턴과 지식에 대한 가시성 확보.

## 사용 시기

**다음 경우에 사용:**
- MUSE 메모리 내용 탐색 시
- 특정 패턴 파일 검색 시
- 메모리 크기와 상태 확인 시
- 읽기 전 파일 내용 미리보기 시

**다음 경우에 사용하지 마세요:**
- 특정 파일 읽기 시 (`/gido:muse:read` 사용)
- 새 엔트리 추가 시 (`/gido:muse:append` 사용)
- 분석 실행 시 (`/gido:muse:analyze` 사용)

## CLI 명령어

```bash
gido muse list [options]
```

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|-------------|---------|
| `--content` | flag | 파일 내용 미리보기 표시 | false |
| `--format` | string | 출력: text, json, markdown | text |
| `--type` | string | 필터: soul, memory, heartbeat, instincts, skills, rules, hooks | 모두 |

## 사용 예시

### 모든 파일 나열

```bash
gido muse list
```

**출력:**
```markdown
## MUSE 메모리 파일

### 핵심 파일 (3개)
| 파일 | 크기 | 마지막 수정 | 엔트리 |
|------|------|---------------|---------|
| soul.md | 1.2 KB | 2026-02-09 14:30 | 1 |
| memory.md | 8.5 KB | 2026-02-09 16:45 | 142 |
| heartbeat.md | 2.1 KB | 2026-02-09 17:00 | 12 |

### 패턴 파일
| 파일 | 크기 | 엔트리 | 마지막 수정 |
|------|------|---------|---------------|
| instincts.jsonl | 45 KB | 156 | 2026-02-09 17:00 |

### 스킬 (5개)
| 파일 | 크기 | 도메인 | 마지막 수정 |
|------|------|--------|---------------|
| authentication.md | 2.3 KB | auth | 2026-02-08 |
| database.md | 3.1 KB | db | 2026-02-08 |
| testing.md | 1.8 KB | test | 2026-02-07 |
| api-endpoint.md | 2.7 KB | api | 2026-02-09 |
| error-handling.md | 1.5 KB | general | 2026-02-09 |

### 규칙 (3개)
| 파일 | 심각도 | 마지막 수정 |
|------|----------|---------------|
| quality.toml | high | 2026-02-05 |
| security.toml | critical | 2026-02-06 |
| performance.toml | medium | 2026-02-07 |

### 훅 (4개)
| 파일 | 이벤트 | 활성화 | 마지막 수정 |
|------|-------|---------|---------------|
| pre-commit.json | pre_commit | ✅ | 2026-02-09 |
| post-edit.json | post_tool_use | ✅ | 2026-02-09 |
| session-start.json | session_start | ✅ | 2026-02-05 |
| session-end.json | session_end | ✅ | 2026-02-05 |

### 요약
- 전체 파일: 13개
- 전체 크기: 71.2 KB
- 학습된 패턴: 156개 직관
- 추출된 스킬: 5개
```

### 유형별 나열

```bash
gido muse list --type skills
```

**출력:**
```markdown
## MUSE 스킬 (5개)

| 이름 | 도메인 | 패턴 | 신뢰도 | 마지막 업데이트 |
|------|--------|----------|------------|--------------|
| authentication | auth | 12 | 85% | 2026-02-08 |
| database | db | 18 | 92% | 2026-02-08 |
| testing | test | 8 | 78% | 2026-02-07 |
| api-endpoint | api | 15 | 88% | 2026-02-09 |
| error-handling | general | 9 | 95% | 2026-02-09 |

### 전체 스킬: 5개
### 평균 신뢰도: 87%
```

### 내용 미리보기와 나열

```bash
gido muse list --content
```

**출력:**
```markdown
## 내용 미리보기와 함께 MUSE 파일

### soul.md (1.2 KB)
```markdown
# 프로젝트 Soul

## 비전
TDD를 모두에게 접근 가능하게 하는 스펙 주도 개발 도구.

## 철학
- 간단한 스펙, 공식적 구현
- PM이 Chobo 생성 → 개발자가 GIDO 구현
- 자동화를 통한 품질

## 정체성
GIDO CLI: Get It Done with Order
Rust 기반, EARS + RFC 2119, TDD 워크플로우

## 가치
- 품질 우선
- 모든 곳에 자동화
- 지속적 학습
```

### memory.md (8.5 KB)
```markdown
# MUSE 메모리

[... 142개 패턴 문서화됨 ...]
```

### heartbeat.md (2.1 KB)
```markdown
# MUSE Heartbeat

[... 12개 활동 이벤트 ...]
```
```

### JSON 형식

```bash
gido muse list --format json
```

**출력:**
```json
{
  "total_files": 13,
  "total_size_bytes": 71200,
  "files": {
    "core": [
      {
        "name": "soul.md",
        "size_bytes": 1200,
        "last_modified": "2026-02-09T14:30:00Z",
        "entries": 1
      },
      {
        "name": "memory.md",
        "size_bytes": 8500,
        "last_modified": "2026-02-09T16:45:00Z",
        "entries": 142
      }
    ],
    "patterns": {
      "instincts": {
        "file": "instincts.jsonl",
        "size_bytes": 45000,
        "entries": 156
      }
    },
    "skills": [
      {
        "name": "authentication.md",
        "domain": "auth",
        "size_bytes": 2300,
        "last_modified": "2026-02-08T10:00:00Z"
      }
    ]
  }
}
```

## 파일 유형

| 유형 | 설명 | 파일 |
|------|-------------|-------|
| soul | 프로젝트 정체성 | soul.md |
| memory | 학습된 지식 | memory.md |
| heartbeat | 활동 추적 | heartbeat.md |
| instincts | 원자적 패턴 | instincts.jsonl |
| skills | 재사용 스킬 | skills/*.md |
| rules | 코딩 규칙 | rules/*.toml |
| hooks | 이벤트 훅 | hooks/*.json |

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:muse:read` | 특정 MUSE 파일 읽기 |
| `/gido:muse:write` | MUSE 파일 직접 쓰기 |
| `/gido:muse:append` | MUSE 파일에 엔트리 추가 |
| `/gido:muse:analyze` | 패턴 분석 및 학습 |

## 팁

- **필터 사용**: `--type`으로 특정 파일 유형 집중
- **내용 미리보기**: `--content`로 파일 내용 확인
- **JSON 스크립트**: 자동화에 `--format json` 사용
- **정기 확인**: 메모리 성장과 학습 속도 모니터링

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "파일을 찾을 수 없음" | 먼저 `gido muse init` 실행 |
| "파일을 읽을 수 없음" | 파일 권한 확인 |
| "빈 목록" | MUSE가 초기화되지 않았거나 아직 데이터 없음 |

## 종료 코드

| 코드 | 의미 | 작업 |
|------|---------|--------|
| 0 | 파일 나열됨 | 출력 검토 |
| 1 | MUSE가 초기화되지 않음 | `gido muse init` 실행 |
| 2 | 유형을 찾을 수 없음 | 유효한 유형 이름 사용 |

## 메모리 통계

```bash
# 메모리 통계 얻기
gido muse list --format json | jq '{
  total_files: .total_files,
  total_size: .total_size_bytes,
  instincts: .files.patterns.instincts.entries,
  skills: (.files.skills | length),
  rules: (.files.rules | length),
  hooks: (.files.hooks | length)
}'
```

**출력:**
```json
{
  "total_files": 13,
  "total_size": 71200,
  "instincts": 156,
  "skills": 5,
  "rules": 3,
  "hooks": 4
}
```
