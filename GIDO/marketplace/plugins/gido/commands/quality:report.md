---
name: 기도:품질:보고서
description: TRUST+ 5 지표, 스펙 준수, 권장사항이 포함된 포괄적인 품질 보고서를 생성할 때 사용
cli_command: gido quality report [options]
category: quality
arguments:
  - name: --format
    description: 출력 형식 (json, markdown, html)
    required: false
    type: string
  - name: --output
    description: 출력 파일 경로
    required: false
    type: string
  - name: --path
    description: 분석할 스펙 디렉토리
    required: false
    type: string
  - name: --include-details
    description: 상세 위반 목록 포함
    required: false
    type: boolean
examples:
  - command: gido quality report
    description: 마크다운 품질 보고서 생성
  - command: gido quality report --format html --output report.html
    description: HTML 보고서 파일 생성
  - command: gido quality report --format json --output quality.json
    description: CI/CD용 JSON 내보내기
related:
  - gido:check:quality
  - gido:check:compliance
  - gido:check:security
  - gido:code:review
workflows:
  - name: "품질 보고 워크플로우"
    steps:
      - gido:check:quality
      - gido:quality:report
      - 팀과 보고서 공유
      - 시간 경과에 따른 개선 추적
---

# /gido:quality:report - 품질 보고서 생성

## 개요

TRUST+ 5 지표, 스펙 준수 분석, 실행 가능한 권장사항이 포함된 포괄적인 품질 보고서를 생성합니다. 다양한 사용 사례를 위한 여러 출력 형식을 지원합니다.

**핵심 원칙**: 측정해서 개선하세요. 품질 보고서는 지속적인 개선을 주도합니다.

## 사용 시기

**다음 경우에 사용:**
- 스프린트 검토 및 회고
- 경영진 보고
- 풀 리퀘스트 요약
- 시간 경과에 따른 추세 분석
- CI/CD 품질 추적
- 이해관계자 커뮤니케이션

**다음 경우에 사용하지 마세요:**
- 빠른 품질 검사 (대신 `/gido:check:quality` 사용)
- 실시간 검증 (대신 `/gido:verify` 사용)

## CLI 명령어

```bash
gido quality report [options]
```

## 인자

위치 인자 없음. 모든 옵션은 플래그입니다.

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--format` | string | 출력 형식: json, markdown, html | markdown |
| `--output` | string | 출력 파일 경로 | stdout |
| `--path` | string | 분석할 스펙 디렉토리 | .gido/specs |
| `--include-details` | flag | 상세 위반 목록 포함 | false |

## 보고서 구조

### 1. 경영진 요약
- 전체 점수 (0-100)
- 스펙 수
- 총 위반 수
- 상태 (우수/양호/보통/미흡)

### 2. TRUST+ 10 상세 점수
- Traceability (요구사항 → 코드 매핑)
- Tested (테스트 커버리지)
- Rapid (CI/CD 속도)
- Readable (명확성)
- User-centric (사용자 가치 중심)
- Unified (일관된 패턴)
- Standard (EARS + RFC 2119)
- Secured (보안 요구사항)
- Test-driven (TDD 준수)
- Trackable (진행률 추적)

### 3. TRUST+ 5 가중 점수 (각 20%)
| 카테고리 | 가중치 | 설명 |
|----------|--------|-------------|
| **T_map** | 20% | 추적 가능성 - 코드에 매핑된 요구사항 |
| **R_syntax** | 20% | EARS + RFC 2119 구문 준수 |
| **U_std** | 20% | 표준 템플릿 및 구조 |
| **S_sec** | 20% | 보안 요구사항 커버리지 |
| **T_cov** | 20% | 테스트 커버리지 및 품질 |

### 4. 스펙별 상세
- 스펙 ID, 이름, 티어
- 개별 TRUST+ 5 점수
- 심각도별 위반 수

### 5. 권장사항
- 우선순위별 개선 동작
- 낮은 점수 카테고리 집중
- 모범 사례 제안

## 사용 예시

### 마크다운 보고서 (기본값)

```bash
gido quality report
```

**출력:**
```markdown
# 품질 보고서

**생성일**: 2026-02-09 14:30:00
**프로젝트**: MyProject
**분석된 스펙**: 8개

## 경영진 요약

### 전체 점수: 72/100 (보통)

| 지표 | 점수 |
|--------|-------|
| 총 스펙 | 8 |
| 위반 | 15 (CRITICAL: 2, HIGH: 5, MEDIUM: 5, LOW: 3) |
| 상태 | ⚠️ 보통 - 개선 필요 |

## TRUST+ 5 가중 점수

| 카테고리 | 점수 | 가중치 | 기여도 | 상태 |
|----------|-------|--------|--------------|--------|
| **T_map** (추적 가능성) | 85 | 20% | 17.0 | ✅ 양호 |
| **R_syntax** (EARS 구문) | 90 | 20% | 18.0 | ✅ 우수 |
| **U_std** (표준) | 65 | 20% | 13.0 | ⚠️ 보통 |
| **S_sec** (보안) | 40 | 20% | 8.0 | 🔴 미흡 |
| **T_cov** (커버리지) | 80 | 20% | 16.0 | ✅ 양호 |

**전체**: 72/100

## TRUST+ 10 상세 점수

| 카테고리 | 점수 | 상태 |
|----------|-------|--------|
| Traceability | 85 | ✅ 양호 |
| Tested | 80 | ✅ 양호 |
| Rapid | 75 | ⚠️ 보통 |
| Readable | 70 | ⚠️ 보통 |
| User-centric | 85 | ✅ 양호 |
| Unified | 60 | ⚠️ 보통 |
| Standard | 90 | ✅ 우수 |
| Secured | 40 | 🔴 미흡 |
| Test-driven | 85 | ✅ 양호 |
| Trackable | 80 | ✅ 양호 |

## 스펙 상세

| 스펙 | 티어 | T_map | R_syntax | U_std | S_sec | T_cov | 전체 |
|------|------|-------|----------|-------|-------|-------|-------|
| user-auth | MVP | 90 | 95 | 85 | 30 | 85 | 77 |
| payment-api | Core | 80 | 90 | 70 | 40 | 80 | 72 |
| admin-panel | Product | 70 | 85 | 60 | 45 | 70 | 66 |

## 주요 이슈

1. **보안 (S_sec: 40/100)** - 중요
   - 2개 CRITICAL 보안 위반
   - OWASP Top 10 요구사항 누락
   - **조치**: G-SER-* 보안 요구사항 추가

2. **표준 (U_std: 65/100)** - 높음
   - 일관성 없는 템플릿 사용
   - 5개 스펙 메타데이터 누락
   - **조치**: 표준 템플릿 적용

3. **통합 (Unified: 60/100)** - 높음
   - 혼합된 명명 규칙
   - 일관성 없는 티어 아이콘
   - **조치**: 명명 표준화

## 권장사항

### 우선순위 1: 보안 (중요)
- [ ] G-SER-AUTH-001: 입력 검증 추가
- [ ] G-SER-AUTH-002: OWASP Top 10 준수
- [ ] G-SER-PII-001: PII 보호

### 우선순위 2: 표준 (높음)
- [ ] 모든 스펙에 EARS 템플릿 적용
- [ ] 5개 스펙에 메타데이터 추가
- [ ] 티어 아이콘 표준화

### 우선순위 3: 일관성 (중간)
- [ ] 명명 규칙 통합
- [ ] ID 형식 표준화
- [ ] 헌법 준수 추가

## 추세 분석

| 날짜 | 점수 | 변화 |
|------|-------|--------|
| 2026-02-09 | 72 | +5 ↑ |
| 2026-02-08 | 67 | -2 ↓ |
| 2026-02-07 | 69 | 기준선 |
```

### HTML 보고서

```bash
gido quality report --format html --output quality-report.html
```

다음이 포함된 스타일된 HTML 보고서 생성:
- 대화형 차트
- 색상 코드 점수
- 확장 가능한 섹션
- 인쇄 친화적 레이아웃

### JSON 보고서 (CI/CD)

```bash
gido quality report --format json --output quality.json
```

**출력:**
```json
{
  "generated": "2026-02-09T14:30:00Z",
  "project": "MyProject",
  "summary": {
    "overall_score": 72,
    "total_specs": 8,
    "violations": {
      "critical": 2,
      "high": 5,
      "medium": 5,
      "low": 3
    },
    "status": "fair"
  },
  "trust5": {
    "T_map": { "score": 85, "weight": 20, "contribution": 17.0 },
    "R_syntax": { "score": 90, "weight": 20, "contribution": 18.0 },
    "U_std": { "score": 65, "weight": 20, "contribution": 13.0 },
    "S_sec": { "score": 40, "weight": 20, "contribution": 8.0 },
    "T_cov": { "score": 80, "weight": 20, "contribution": 16.0 }
  },
  "recommendations": [
    {
      "priority": "critical",
      "category": "Security",
      "action": "G-SER-* 보안 요구사항 추가"
    }
  ]
}
```

### 상세 보고서

```bash
gido quality report --include-details
```

파일 위치 및 줄 번호가 포함된 전체 위반 목록을 포함합니다.

## Web API

```bash
# REST API 엔드포인트
curl http://localhost:5555/api/quality/report?format=markdown
curl http://localhost:5555/api/quality/report?format=html
curl http://localhost:5555/api/quality/report?format=json
```

## 점수 해석

| 점수 | 등급 | 색상 | 조치 |
|-------|--------|-------|--------|
| 90-100 | 우수 | 🟢 | 유지 |
| 75-89 | 양호 | 🟢 | 모니터링 |
| 60-74 | 보통 | 🟡 | 개선 |
| < 60 | 미흡 | 🔴 | 중요 |

## TRUST+ 5 계산

```
전체 점수 = T_map × 0.2 + R_syntax × 0.2 + U_std × 0.2 + S_sec × 0.2 + T_cov × 0.2

예시:
T_map: 85 × 0.2 = 17.0
R_syntax: 90 × 0.2 = 18.0
U_std: 65 × 0.2 = 13.0
S_sec: 40 × 0.2 = 8.0
T_cov: 80 × 0.2 = 16.0
────────────────────────
전체: 72.0 / 100
```

## 보고서 형식 비교

| 형식 | 최적 용도 | 기능 |
|--------|----------|----------|
| **Markdown** | GitHub, 문서, 코드 검토 | 일반 텍스트, diff 친화적 |
| **HTML** | 프레젠테이션, 공유, 보관 | 스타일, 대화형, 인쇄 가능 |
| **JSON** | CI/CD, API 통합, 자동화 | 기계 판독 가능, 구문 분석 가능 |

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:check:quality` | 상세 품질 분석 |
| `/gido:check:compliance` | 헌법 준수 |
| `/gido:code:review` | 품질 검사 후 코드 검토 |
| `/gido:code:fix` | 품질 이슈 자동 수정 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A[코드 변경] --> B[품질 검사]
    B --> C[보고서 생성]
    C --> D[팀 공유]
    C --> E[추세 추적]
    D --> F[개선 계획]
    F --> A
```

## 팁

- **정기 보고서 예약**: 추세 추적을 위해 주간 또는 월간
- **이해관계자용 HTML**: 프레젠테이션에 최적
- **CI/CD용 JSON**: 파이프라인 통합
- **추세 추적**: 시간 경과에 따른 점수 비교
- **낮은 점수 집중**: 개선 영역 우선순위 지정

## 문제 해결

| 이슈 | 해결책 |
|-------|----------|
| "스펙을 찾을 수 없음" | `.gido/specs/` 디렉토리 존재 확인 |
| "점수가 잘못된 것 같음" | 가중치 계산 확인 (각 20%) |
| "세부 정보 누락" | `--include-details` 플래그 사용 |
| "HTML 파일 비어있음" | 출력 경로 쓰기 권한 확인 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 보고서 생성됨 | 모두 정상 |
| 1 | 스펙을 찾을 수 없음 | 먼저 스펙 생성 |
| 2 | 잘못된 형식 | json, markdown, 또는 html 사용 |
| 3 | 쓰기 실패 | 출력 경로 권한 확인 |

## 보고서 자동화

### 주간 예약 보고서

```yaml
# .github/workflows/weekly-quality-report.yml
name: 주간 품질 보고서
on:
  schedule:
    - cron: '0 9 * * 1'  # 월요일 오전 9시
  workflow_dispatch:

jobs:
  report:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: 보고서 생성
        run: |
          cargo install gido
          gido quality report --format html --output reports/quality-$(date +%Y%m%d).html
      - name: 보고서 업로드
        uses: actions/upload-artifact@v4
        with:
          name: quality-report
          path: reports/*.html
```

### PR 코멘트 보고서

```yaml
# .github/workflows/pr-quality-comment.yml
name: PR 품질 코멘트
on: [pull_request]

jobs:
  comment:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: 보고서 생성
        run: |
          cargo install gido
          gido quality report --format markdown --output pr-quality.md
      - name: PR에 코멘트
        uses: actions/github-script@v7
        with:
          script: |
            const fs = require('fs');
            const report = fs.readFileSync('pr-quality.md', 'utf8');
            github.rest.issues.createComment({
              issue_number: context.issue.number,
              owner: context.repo.owner,
              repo: context.repo.repo,
              body: report
            });
```

## 품질 추세 추적

시간 경과에 따른 개선을 추적하기 위해 보고서 저장:

```bash
# 추세 분석을 위해 JSON 보고서 저장
gido quality report --format json --output reports/trend-$(date +%Y%m%d).json

# 추세 분석
ls -lt reports/*.json | head -10  # 최근 10개 보고서
```
