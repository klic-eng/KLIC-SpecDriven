---
name: gido:analyze:diff
description: Git 기록에서 스펙 변경사항을 비교하고 시간에 따른 변화를 추적할 때 사용
cli_command: gido analyze diff <spec>
category: analyze
arguments:
  - name: spec
    description: 비교할 스펙 이름
    required: true
    type: string
  - name: --commit
    description: 특정 커밋과 비교 (기본값: HEAD~1)
    required: false
    type: string
  - name: --format
    description: 출력 형식 (text, json, html)
    required: false
    type: string
  - name: --stat
    description: 요약 통계만 표시
    required: false
    type: boolean
examples:
  - command: gido analyze diff user-auth
    description: user-auth 스펙을 이전 커밋과 비교
  - command: gido analyze diff user-auth --commit HEAD~3
    description: 3개 커밋 전과 비교
  - command: gido analyze diff user-auth --format html
    description: HTML diff 보고서 생성
related:
  - gido:analyze:gap
  - gido:analyze:sync
  - gido:util:export
workflows:
  - name: "스펙 Diff 워크플로우"
    steps:
      - 스펙 변경
      - gido:analyze:diff
      - 변경사항 검토
      - 커밋 또는 조정
---

# /gido:analyze:diff - Git 기반 스펙 변경 비교

## 개요

Git 기록에서 스펙 변경사항을 비교합니다. 요구사항 추가, 수정, 삭제를 시간 경과에 따라 추적합니다.

**핵심 원칙**: 기록이 중요합니다. 스펙이 어떻게 진화했는지 이해하세요.

## 사용 시점

**다음 경우에 사용:**
- 커밋 전 스펙 변경사항 검토
- 스펙 진화 과정 이해
- 요구사항 기록 추적
- 변경 시점 조사
- 릴리스 노트 생성

**다음 경우에는 사용하지 마세요:**
- 현재 스펙만 보려는 경우 (대신 `/gido:spec` 사용)
- 스펙과 코드 비교 (대신 `/gido:analyze:gap` 사용)

## CLI 명령어

```bash
gido analyze diff <spec> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|-----|------|------|------|
| `spec` | string | 예 | 비교할 스펙 이름 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|------|--------|
| `--commit` | string | 비교 대상 커밋 (HEAD~1, 해시, 태그) | HEAD~1 |
| `--format` | string | 출력 형식: text, json, html | text |
| `--stat` | 플래그 | 요약 통계만 표시 | false |

## 변경 카테고리

### 추가된 요구사항

비교 시점 이후에 새로 추가된 요구사항:

```markdown
### 추가됨 (2개)

+ ✅ **[G-SFR-AUTH-006]** MVP
+ WHEN 사용자가 비밀번호 재설정을 요청하면
+ 시스템은 재설정 이메일을 발송해야 한다 (MUST)

+ 🔵 **[G-SFR-AUTH-007]** Core
+ WHEN 사용자가 유효한 TOTP 코드를 제공하면
+ 시스템은 2FA를 활성화해야 한다 (SHOULD)
```

### 수정된 요구사항

비교 시점 이후에 변경된 요구사항:

```markdown
### 수정됨 (1개)

~ ✅ **[G-SFR-AUTH-002]** MVP
- WHEN 사용자가 자격증명을 제출하면
- 시스템은 비밀번호를 검증해야 한다 (MUST)
+ WHEN 사용자가 자격증명을 제출하면
+ 시스템은 Argon2id로 비밀번호를 검증해야 한다 (MUST)

**변경**: 특정 알고리즘 요구사항 추가
```

### 삭제된 요구사항

비교 시점 이후에 삭제된 요구사항:

```markdown
### 삭제됨 (1개)

- 🔵 **[G-SFR-AUTH-005]** Core
- WHEN 사용자가 30일 동안 비활성화되면
- 시스템은 계정을 정지해야 한다 (SHOULD)

**사유**: 기능을 Product 티어로 연기
```

## 사용 예시

### 기본 Diff

```bash
gido analyze diff user-auth
```

**출력:**
```markdown
## 스펙 Diff: user-auth

**비교**: HEAD vs HEAD~1
**날짜**: 2026-02-09 14:30:00

### 요약
| 변경 | 수량 |
|------|------|
| 추가됨 | 2 |
| 수정됨 | 1 |
| 삭제됨 | 1 |
| 변경 없음 | 5 |

### 상세

#### 추가된 요구사항

+ ✅ **[G-SFR-AUTH-006]** MVP
  WHEN 사용자가 비밀번호 재설정을 요청하면
  시스템은 재설정 이메일을 발송해야 한다 (MUST)

+ 🔵 **[G-SFR-AUTH-007]** Core
  WHEN 사용자가 유효한 TOTP 코드를 제공하면
  시스템은 2FA를 활성화해야 한다 (SHOULD)

#### 수정된 요구사항

~ ✅ **[G-SFR-AUTH-002]** MVP
  - WHEN 사용자가 자격증명을 제출하면
  - 시스템은 비밀번호를 검증해야 한다 (MUST)
  + WHEN 사용자가 자격증명을 제출하면
  + 시스템은 Argon2id로 비밀번호를 검증해야 한다 (MUST)

**변경**: Argon2id 사양 추가

#### 삭제된 요구사항

- 🔵 **[G-SFR-AUTH-005]** Core
  WHEN 사용자가 30일 동안 비활성화되면
  시스템은 계정을 정지해야 한다 (SHOULD)

**사유**: Product 티어로 이동
```

### 특정 커밋과 비교

```bash
gido analyze diff user-auth --commit abc1234
```

특정 커밋 해시와 비교합니다.

### 여러 커밋 이전과 비교

```bash
gido analyze diff user-auth --commit HEAD~5
```

5개 커밋 이전의 변경사항을 표시합니다.

### 통계만 표시

```bash
gido analyze diff user-auth --stat
```

**출력:**
```markdown
## 스펙 Diff 통계: user-auth

| 메트릭 | 수량 |
|--------|------|
| 전체 요구사항 | 8 |
| 추가됨 | 2 |
| 수정됨 | 1 |
| 삭제됨 | 1 |
| 변경 없음 | 5 |
| 순변화 | +1 |

### 티어 변경
| 티어 | 이전 | 이후 | 변경 |
|------|------|------|------|
| MVP | 3 | 3 | 0 |
| Core | 2 | 3 | +1 |
| Product | 1 | 2 | +1 |
| RFP | 0 | 0 | 0 |
```

### HTML 출력

```bash
gido analyze diff user-auth --format html --output diff.html
```

나란히 비교가 가능한 스타일이 적용된 HTML을 생성합니다.

### JSON 출력

```bash
gido analyze diff user-auth --format json
```

**출력:**
```json
{
  "spec": "user-auth",
  "from_commit": "abc1234",
  "to_commit": "HEAD",
  "summary": {
    "added": 2,
    "modified": 1,
    "deleted": 1,
    "unchanged": 5
  },
  "changes": [
    {
      "id": "G-SFR-AUTH-006",
      "type": "added",
      "tier": "mvp",
      "requirement": "WHEN 사용자가 비밀번호 재설정을 요청하면 시스템은 재설정 이메일을 발송해야 한다 (MUST)"
    }
  ]
}
```

## Diff 형식

### 텍스트 형식

사람이 읽기 쉬운 텍스트와 기호:
- `+` 추가됨
- `~` 수정됨
- `-` 삭제됨
- ` ` 변경 없음

### JSON 형식

자동화를 위한 기계 판독 가능 형식:
```json
{
  "changes": [
    { "id": "G-SFR-001", "type": "added", "tier": "mvp" }
  ]
}
```

### HTML 형식

다음 기능으로 스타일링:
- 나란히 비교
- 색상 코딩 (녹색=추가, 적색=삭제, 황색=수정)
- 접을 수 있는 섹션
- 인쇄 친화적

## 커밋 참조

| 참조 | 의미 | 예시 |
|------|------|------|
| `HEAD~1` | 이전 커밋 | 기본값 |
| `HEAD~3` | 3개 커밋 전 | |
| `abc1234` | 커밋 해시 | 특정 커밋 |
| `v1.0.0` | 태그 | 릴리스 태그 |
| `main` | 브랜치 | 브랜치 끝 |

## 관련 명령어

| 명령어 | 용도 |
|--------|------|
| `/gido:analyze:gap` | 스펙 vs 구현 갭 분석 |
| `/gido:analyze:sync` | 동기화 상태 확인 |
| `/gido:util:export` | 기록과 함께 스펙 내보내기 |

## 워크플로우 맥락

```mermaid
graph LR
    A[스펙 편집] --> B["/gido:analyze:diff"]
    B --> C{변경사항 검토}
    C -->|승인| D[커밋]
    C -->|거부| E[조정]
    E --> B
```

## 팁

- **커밋 전 검토**: 스펙 변경사항을 커밋하기 전에 diff를 확인하세요
- **검토용 HTML**: 팀과 공유하기 가장 좋습니다
- **진화 추적**: 릴리스 기록을 위해 태그와 비교하세요
- **먼저 통계**: 빠른 개요를 위해 `--stat`를 사용하세요
- **맥락 이해**: 요구사항이 왜 변경되었는지 이해하세요

## 문제 해결

| 문제 | 해결책 |
|------|--------|
| "스펙이 Git 기록에 없음" | 스펙이 새로운 것일 수 있음, 대상 커밋에 존재하는지 확인 |
| "Diff 출력 없음" | 커밋 간에 변경사항 없음 |
| "잘못된 커밋" | 커밋 해시나 참조 확인 |
| "병합 충돌" | 먼저 충돌 해결 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|------|------|
| 0 | Diff 완료 | 변경사항 검토 |
| 1 | 스펙을 찾을 수 없음 | 스펙 이름 확인 |
| 2 | 잘못된 커밋 | 커밋 참조 확인 |
| 3 | Git 오류 | Git 저장소 확인 |

## 사용 사례

### 사용 사례 1: 커밋 전 검토

```bash
# 커밋 전 스펙 변경사항 검토
gido analyze diff user-auth

# 결과: 1개 수정, 2개 추가 표시
# 결정: 변경사항이 좋아 보임, 커밋 진행
```

### 사용 사례 2: 릴리스 기록

```bash
# 마지막 릴리스 이후 무엇이 변경되었나?
gido analyze diff user-auth --commit v1.0.0

# 결과: v1.0.0 태그 이후 모든 변경사항 표시
# 용도: 릴리스 노트 작성
```

### 사용 사례 3: 조사

```bash
# 이 요구사항이 언제 추가되었나?
gido analyze diff user-auth --commit HEAD~10

# 결과: 출력에서 요구사항 스캔
# 발견: HEAD~5에서 추가됨
```

## Diff 기반 워크플로우

### 1. 스펙 편집

```bash
gido spec edit user-auth
# 새 요구사항 G-SFR-AUTH-006 추가
```

### 2. Diff 검토

```bash
gido analyze diff user-auth
# 추가된 요구사항 표시
```

### 3. 커밋

```bash
git add .gido/specs/user-auth/
git commit -m "feat: 비밀번호 재설정 요구사항 추가"
```

### 4. 진화 추적

```bash
# 나중에 변경사항 확인
gido analyze diff user-auth --commit HEAD~5
```

## HTML Diff 기능

`--format html` 사용 시:

- **나란히 보기**: 이전/이후 비교
- **통합 보기**: 전통적인 diff 형식
- **색상 코딩**:
  - 녹색 배경: 추가됨
  - 적색 배경: 삭제됨
  - 황색 배경: 수정됨
- **줄 번호**: 쉬운 참조를 위해
- **접을 수 있는 섹션**: 요구사항 ID별로
- **인쇄 친화적**: PDF 내보내기 최적화

## 통계 메트릭

### 요구사항 메트릭

| 메트릭 | 설명 |
|--------|------|
| 전체 | 현재 스펙의 전체 요구사항 |
| 추가됨 | 새로 추가된 요구사항 |
| 수정됨 | 변경된 요구사항 |
| 삭제됨 | 삭제된 요구사항 |
| 변경 없음 | 변경되지 않은 요구사항 |
| 순변화 | (+/-) 전체 수 |

### 티어 메트릭

| 티어 | 이전 | 이후 | 변경 |
|------|------|------|------|
| MVP | 수량 | 수량 | +/- |
| Core | 수량 | 수량 | +/- |
| Product | 수량 | 수량 | +/- |
| RFP | 수량 | 수량 | +/- |

### 우선순위 메트릭

| 우선순위 | 이전 | 이후 | 변경 |
|----------|------|------|------|
| MUST | 수량 | 수량 | +/- |
| SHOULD | 수량 | 수량 | +/- |
| MAY | 수량 | 수량 | +/- |
