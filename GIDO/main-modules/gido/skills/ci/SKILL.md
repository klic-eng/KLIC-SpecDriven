---
name: ci
description: CI/CD 통합. 자동화 검증 및 리포트 생성.
disable-model-invocation: true
argument-hint: "<check|report|gate|init> [options]"
---

# GIDO CI - CI/CD 통합

CI/CD 파이프라인에서 사용할 수 있는 자동화 명령어입니다.

## 사용법

```bash
/gido:ci <subcommand> [options]

# 서브커맨드
check             전체 검증 (exit code 반환)
report            리포트 생성
gate              품질 게이트 검증
init [platform]   워크플로우 템플릿 생성

# 옵션
--format <fmt>      리포트 형식 (json, junit, markdown)
--threshold <n>     품질 게이트 기준 (0-100, 기본: 70)
--spec <name>       특정 스펙만 검증
--allow-failure     실패해도 exit 0
```

## 리포트 형식

| 형식 | 설명 | 용도 |
|------|------|------|
| `json` | JSON 형식 | 프로그래매틱 처리 |
| `junit` | JUnit XML | CI 도구 통합 |
| `markdown` | 마크다운 | PR 코멘트 |

## 지원 플랫폼

| 플랫폼 | 템플릿 파일 |
|--------|------------|
| `github` | `.github/workflows/gido.yml` |
| `gitlab` | `.gitlab-ci.yml` |
| `jenkins` | `Jenkinsfile` |
| `azure` | `azure-pipelines.yml` |

## 예시

```bash
# 전체 검증
/gido:ci check

# JUnit 리포트 생성
/gido:ci report --format junit

# 80% 기준 품질 게이트
/gido:ci gate --threshold 80

# GitHub Actions 템플릿 생성
/gido:ci init github

# GitLab CI 템플릿 생성
/gido:ci init gitlab
```

## 출력 예시

```
🔄 GIDO CI Check
═══════════════════════════════════════════════

  검증 결과:
  ─────────────────────────────────────────────
  스펙 검증          ✅ 5/5 통과
  EARS 형식          ✅ 모두 유효
  RFC 2119           ✅ 키워드 일관성
  Gap 분석           ⚠️ 2개 스펙 70% 미만
  테스트 커버리지    ❌ 65% (목표: 80%)

  품질 게이트: ❌ FAILED (72%)
  ─────────────────────────────────────────────
  기준: 80%
  현재: 72%

  Exit code: 1
```

## GitHub Actions 예시

```yaml
# .github/workflows/gido.yml
name: GIDO CI

on: [push, pull_request]

jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install GIDO
        run: cargo install gido
      - name: Run GIDO Check
        run: gido ci check
      - name: Generate Report
        run: gido ci report --format junit > report.xml
      - name: Upload Report
        uses: actions/upload-artifact@v4
        with:
          name: gido-report
          path: report.xml
```

## CLI 동일 명령어

```bash
gido ci check
gido ci report --format junit
gido ci gate --threshold 80
gido ci init github
gido ci init gitlab
```
