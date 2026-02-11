---
name: 기도:유틸:내보내기
description: 문서화나 공유를 위해 스펙을 다양한 형식으로 내보낼 때 사용
cli_command: gido util export <format> <spec> [options]
category: util
arguments:
  - name: format
    description: 내보내기 형식 (html, json, csv, pdf, markdown)
    required: true
    type: string
  - name: spec
    description: 내보낼 스펙 이름 (생략 시 모든 스펙 내보내기)
    required: false
    type: string
  - name: --output
    description: 출력 파일 또는 디렉토리 경로
    required: false
    type: string
  - name: --include
    description: 포함할 섹션 (requirements, design, tasks, acceptance, all)
    required: false
    type: string
  - name: --template
    description: 스타일링용 템플릿 이름
    required: false
    type: string
examples:
  - command: gido util export html user-auth
    description: user-auth 스펙을 HTML로 내보내기
  - command: gido util export json --all --output specs.json
    description: 모든 스펙을 JSON으로 내보내기
  - command: gido util export pdf user-auth --template corporate
    description: corporate 템플릿으로 PDF 내보내기
related:
  - gido:spec
  - gido:util:list
  - gido:project:status
workflows:
  - name: "내보내기 워크플로우"
    steps:
      - 스펙 완료
      - gido:util:export
      - 문서 공유
      - 아카이브
---

# /gido:util:export - 스펙 내보내기

## 개요

스펙을 문서화, 공유 또는 보관 목적으로 다양한 형식으로 내보냅니다.

**핵심 원칙**: 스펙은 공유 가능해야 합니다. 내보내기는 협업과 문서화를 가능하게 합니다.

## 사용 시점

**다음 경우에 사용:**
- 문서 작성 시
- 이해관계자와 스펙 공유 시
- 완료된 스펙 아카이빙 시
- 보고서 생성 시
- 다른 도구로 가져오기 시

**다음 경우에는 사용하지 않음:**
- 단순히 스펙 보기 (대신 `/gido:spec` 사용)
- 스펙 편집 (대신 `/gido:spec` 사용)

## CLI 명령어

```bash
gido util export <format> <spec> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `format` | string | 예 | 내보내기 형식: html, json, csv, pdf, markdown |
| `spec` | string | 아니오 | 스펙 이름 (생략 시 모든 스펙) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--output` | string | 출력 파일/디렉토리 경로 | 현재 디렉토리 |
| `--include` | string | 섹션: requirements, design, tasks, acceptance, all | all |
| `--template` | string | 스타일링용 템플릿 이름 | default |
| `--tier` | string | 특정 티어만 내보내기 | 모든 티어 |
| `--pretty` | flag | JSON 예쁘게 출력 | false |
| `--standalone` | flag | 모든 CSS/JS 인라인 포함 (HTML) | false |

## 내보내기 형식

### 1. HTML 내보내기

스타일이 적용된 HTML 문서 생성:

```bash
gido util export html user-auth
```

**출력:** `user-auth.html`

**기능:**
- 반응형 디자인
- 앵커가 있는 목차
- 구문 강조된 코드 블록
- 티어 배지 및 상태 표시기
- 인쇄 친화적

**HTML 구조:**
```html
<!DOCTYPE html>
<html>
<head>
    <title>user-auth - GIDO Spec</title>
    <link rel="stylesheet" href="gido-spec.css">
</head>
<body>
    <nav class="toc">...</nav>
    <main>
        <h1>user-auth</h1>
        <section class="requirements">
            <!-- EARS requirements -->
        </section>
        <section class="design">
            <!-- Architecture design -->
        </section>
    </main>
</body>
</html>
```

### 2. JSON 내보내기

구조화된 JSON으로 내보내기:

```bash
gido util export json user-auth --pretty
```

**출력:**
```json
{
  "spec": {
    "id": "user-auth",
    "name": "User Authentication",
    "version": "1.0.0",
    "tier": "mvp",
    "status": "implemented",
    "created": "2026-01-15T10:00:00Z",
    "updated": "2026-02-09T14:30:00Z"
  },
  "requirements": [
    {
      "id": "G-SFR-AUTH-001",
      "tier": "mvp",
      "category": "SFR",
      "priority": "MUST",
      "ears": "WHEN user submits credentials THE SYSTEM SHALL authenticate (MUST)",
      "implemented": true,
      "test_coverage": 100
    }
  ],
  "design": {
    "architecture": "...",
    "components": [...]
  },
  "tasks": [...],
  "acceptance": [...]
}
```

### 3. CSV 내보내기

요구사항을 CSV로 내보내기:

```bash
gido util export csv user-auth --output requirements.csv
```

**출력:**
```csv
ID,Tier,Category,Priority,Requirement,Status,Coverage
G-SFR-AUTH-001,MVP,SFR,MUST,"WHEN user submits credentials THE SYSTEM SHALL authenticate",Implemented,100%
G-SFR-AUTH-002,MVP,SFR,MUST,"WHEN password provided THE SYSTEM SHALL hash with Argon2id",Implemented,100%
```

**용도:**
- Excel 가져오기
- 요구사항 추적 도구
- 데이터 분석

### 4. PDF 내보내기

PDF 문서 생성:

```bash
gido util export pdf user-auth --template corporate
```

**출력:** `user-auth.pdf`

**템플릿:**
| 템플릿 | 설명 |
|----------|-------------|
| `default` | 깔끔하고 최소한의 디자인 |
| `corporate` | 기업용 헤더/푸터 |
| `technical` | 코드 중심, monospace 폰트 |
| `presentation` | 슬라이드용 큰 폰트 |

### 5. Markdown 내보내기

Markdown으로 내보내기:

```bash
gido util export markdown user-auth --output user-auth.md
```

**출력:** 다음을 포함하는 표준 Markdown:
- 구조를 위한 헤더
- 요구사항용 테이블
- 설계용 코드 블록
- 작업용 체크리스트

## 사용 예시

### 단일 스펙 내보내기

```bash
gido util export html user-auth
```

`user-auth` 스펙을 HTML로 내보냅니다.

### 모든 스펙 내보내기

```bash
gido util export html --all --output docs/
```

모든 스펙을 HTML로 `docs/` 디렉토리에 내보냅니다.

### 요구사항만 내보내기

```bash
gido util export json user-auth --include requirements
```

요구사항 섹션만 내보냅니다.

### 예쁜 JSON

```bash
gido util export json user-auth --pretty --output user-auth.json
```

들여쓰기가 된 사람이 읽기 쉬운 JSON.

### 대량 내보내기

```bash
# Export all MVP specs as HTML
for spec in $(gido util list specs --tier mvp --format json | jq -r '.[].name'); do
    gido util export html "$spec" --output docs/mvp/
done
```

### 사용자 정의 출력

```bash
gido util export html user-auth --output /shared/docs/spec.html
```

특정 위치로 내보냅니다.

## 내보내기 옵션

### 섹션 선택

```bash
gido util export html user-auth --include requirements,acceptance
```

요구사항과 인수 기준만 내보냅니다.

**사용 가능한 섹션:**
- `requirements` - EARS 요구사항
- `design` - 아키텍처 및 설계
- `tasks` - 구현 작업
- `acceptance` - 인수 기준
- `all` - 모든 섹션 (기본값)

### 템플릿 선택

```bash
gido util export pdf user-auth --template corporate
```

PDF용 기업 템플릿 사용.

### 티어 필터링

```bash
gido util export html --all --tier mvp
```

모든 스펙에서 MVP 티어 요구사항만 내보냅니다.

## 내보내기 대상

### 표준 내보내기

```bash
gido util export html user-auth
```

현재 디렉토리에 `user-auth.html` 생성.

### 디렉토리 내보내기

```bash
gido util export html user-auth --output docs/specs/
```

지정된 디렉토리에 파일 생성.

### 사용자 정의 파일명

```bash
gido util export json user-auth --output backup/spec-$(date +%Y%m%d).json
```

타임스탬프가 있는 백업 생성.

### 대량 디렉토리

```bash
gido util export html --all --output exported/
```

디렉토리에 스펙당 파일 하나 생성.

## 내보내기 워크플로우

```mermaid
graph LR
    A[Complete Spec] --> B["/gido:util:export"]
    B --> C{Format?}
    C -->|HTML| D[Documentation]
    C -->|JSON| E[API/Integration]
    C -->|PDF| F[Sharing/Archival]
    C -->|CSV| G[Analysis/Tracking]
    D --> H[Share with Team]
    E --> I[Import to Tools]
    F --> J[Archive]
    G --> K[Track in JIRA]
```

## 템플릿 시스템

### 사용자 정의 템플릿

`.gido/templates/export/`에 사용자 정의 템플릿 생성:

```
.gido/templates/export/
├── html/
│   ├── default.html
│   ├── corporate.html
│   └── technical.html
├── pdf/
│   ├── default.tex
│   └── corporate.tex
└── markdown/
    └── default.md
```

### 템플릿 변수

템플릿에서 사용 가능:
- `{{spec.name}}` - 스펙 이름
- `{{spec.version}}` - 버전
- `{{spec.tier}}` - 티어
- `{{spec.status}}` - 상태
- `{{requirements}}` - 요구사항 목록
- `{{design}}` - 설계 섹션
- `{{tasks}}` - 작업 목록
- `{{acceptance}}` - 인수 기준

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:spec` | 스펙 보기/편집 |
| `/gido:util:list` | 모든 스펙 목록 |
| `/gido:project:status` | 프로젝트 상태 |

## 팁

- **문서화용 HTML**: 비기술 이해관계자와 공유하기에 최적
- **연동용 JSON**: 다른 도구나 시스템으로 가져오기
- **보관용 PDF**: 특정 형식의 영구 기록
- **추적용 CSV**: JIRA, Trello 또는 프로젝트 관리 도구로 가져오기
- **문서용 Markdown**: 기존 문서 시스템에 포함

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "Template not found" | 템플릿 파일을 위해 `.gido/templates/export/` 확인 |
| "Output directory not found" | 먼저 디렉토리를 생성하거나 유효한 경로 사용 |
| "Spec not found" | 올바른 스펙 이름 찾기 위해 `gido util list specs` 사용 |
| "PDF generation failed" | LaTeX 설치 확인 (PDF 내보내기용) |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 내보내기 성공 | 출력 검토 |
| 1 | 스펙을 찾을 수 없음 | 스펙 이름 확인 |
| 2 | 잘못된 형식 | html, json, csv, pdf, markdown 사용 |
| 3 | 템플릿 오류 | 템플릿 구문 확인 |
| 4 | 쓰기 실패 | 출력 경로 권한 확인 |

## 내보내기 사용 사례

### 사용 사례 1: 이해관계자 검토

```bash
# 검토 회의용 모든 스펙 내보내기
gido util export html --all --output review-materials/
```

### 사용 사례 2: 요구사항 추적

```bash
# JIRA 가져오기용 CSV 내보내기
gido util export csv --all --output requirements-tracking.csv
```

### 사용 사례 3: 문서 사이트

```bash
# 문서 사이트용 모든 스펙을 HTML로 내보내기
gido util export html --all --template docs --output docs/specs/
```

### 사용 사례 4: 백업

```bash
# 모든 스펙의 타임스탬프 백업
gido util export json --all --output backups/specs-$(date +%Y%m%d).json
```

### 사용 사례 5: 고객 전달

```bash
# 전문적인 PDF 전달
gido util export pdf project-x --template corporate --output deliveries/
```
