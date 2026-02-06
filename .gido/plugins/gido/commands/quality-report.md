---
name: gido:quality-report
description: 품질 리포트 생성
arguments:
  - name: --format
    description: "출력 포맷: json, markdown, html (기본: markdown)"
    required: false
  - name: --output
    description: 저장 경로 (예: report.html)
    required: false
  - name: --path
    description: 스펙 디렉토리 (기본: .gido/specs)
    required: false
---

# /gido:quality-report - 품질 리포트 생성

TRUST+ 5 분석 결과를 포맷별 리포트로 생성합니다.

## 리포트 구성

### 1. 요약 (Summary)
- 전체 스펙 수
- 종합 점수 (0-100)
- 위반 사항 총 건수 (Critical/High)

### 2. TRUST+ 10 항목별 점수
- Traceability, Tested, Rapid, Readable
- User-centric, Unified, Standard, Secured
- Test-driven, Trackable

### 3. TRUST+ 5 가중 점수
- T_map, R_syntax, U_std, S_sec, T_cov (각 20%)

### 4. 스펙별 현황
- 스펙 ID, 제목, TRUST5 점수, 위반 건수

### 5. 추천사항
- 50점 미만 항목에 대한 개선 가이드

## 출력 포맷

| 포맷 | 확장자 | 용도 |
|------|--------|------|
| JSON | .json | API 연동, CI/CD |
| Markdown | .md | GitHub, 문서화 |
| HTML | .html | 브라우저 공유, 프레젠테이션 |

## 실행 단계

### 1단계: 리포트 생성

```bash
# CLI 실행
gido quality report --format markdown
gido quality report --format html --output quality-report.html
gido quality report --format json --output quality.json
```

### 2단계: 결과 확인

생성된 리포트를 읽고 핵심 내용을 요약합니다.

### 3단계: 개선 가이드

점수가 낮은 항목에 대해 구체적인 개선 방안을 제시합니다.

## 출력 형식

```markdown
## 품질 리포트 요약

### 종합 점수: 72/100 (Fair)

### TRUST+ 5 점수
| 카테고리 | 점수 | 상태 |
|----------|------|------|
| T_map (추적 매핑) | 85 | 양호 |
| R_syntax (EARS 문법) | 90 | 양호 |
| U_std (표준 템플릿) | 65 | 보통 |
| S_sec (보안 요구사항) | 40 | 개선 필요 |
| T_cov (테스트 커버리지) | 80 | 양호 |

### 추천사항
1. 보안 강화: G-SER-* 보안 요구사항 정의 필요
2. 통일성 확보: 템플릿 사용하여 일관된 구조 유지

### 리포트 저장
- 파일: quality-report.html
```

## 웹 API 연동

```bash
# REST API로도 조회 가능
curl http://localhost:5555/api/quality/report?format=json
curl http://localhost:5555/api/quality/report?format=markdown
curl http://localhost:5555/api/quality/report?format=html
```

## 사용 예시

```bash
# Markdown 리포트 (기본)
/gido:quality-report

# HTML 리포트 저장
/gido:quality-report --format html --output report.html

# JSON 리포트 (CI/CD 용)
/gido:quality-report --format json --output quality.json

# 특정 스펙 디렉토리
/gido:quality-report --path .gido/specs
```

## 다음 단계

1. 낮은 점수 항목 개선
2. `/gido:quality-fix` - 자동 수정
3. `/gido:quality-check` - 재검사
4. 리포트 공유 (PR 첨부, 팀 공유)
