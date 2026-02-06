---
name: gido:quality
description: 품질 관리 허브 (DEPRECATED - use /gido:check-quality)
arguments:
  - name: action
    description: "trust|check|fix|report|ddd|security"
    required: false
  - name: path
    description: 대상 파일 또는 디렉토리
    required: false
  - name: --strict
    description: 엄격 모드 (80점 미만 시 실패)
    required: false
  - name: --json
    description: JSON 출력
    required: false
---

# /gido:quality - 품질 관리 허브

> **⚠️ DEPRECATED** (0.3.0에서 제거 예정)
>
> 새로운 명령어를 사용해주세요: **/gido:check-quality**
>
> CLI: `gido check quality <path>` (기존: `gido quality check <path>`)

TRUST+ 5 프레임워크 기반 코드 및 스펙 품질 분석, 자동 수정, 리포트 생성을 수행합니다.

## 액션 목록

| 액션 | 설명 | CLI |
|------|------|-----|
| `trust` | TRUST+ 5 스펙 품질 검증 | `gido quality trust` |
| `check` | 코드 품질 검사 (10개 규칙) | `gido quality check` |
| `fix` | 자동 수정 (console.log, TODO 제거) | `gido quality fix` |
| `report` | 품질 리포트 생성 | `gido quality report` |
| `ddd` | DDD 사이클 가이드 | `gido quality ddd` |
| `security` | OWASP Top 10 보안 분석 | `gido quality security` |

## 실행 워크플로우

```
/gido:quality trust      → 스펙 품질 점수 확인
         ↓
/gido:quality-check      → 코드 위반 사항 탐지
         ↓
/gido:quality-fix        → 자동 수정 가능 항목 처리
         ↓
/gido:quality-report     → 리포트 생성 및 공유
```

## TRUST+ 5 프레임워크

| 카테고리 | 가중치 | 구성 |
|----------|--------|------|
| T_map (추적 매핑) | 0.2 | (Traceability + Trackable) / 2 |
| R_syntax (EARS 문법) | 0.2 | Readable |
| U_std (표준 템플릿) | 0.2 | Unified |
| S_sec (보안 요구사항) | 0.2 | Secured |
| T_cov (테스트 커버리지) | 0.2 | (Tested + Test_driven) / 2 |

## 코드 품질 10개 규칙

| ID | 규칙 | 심각도 |
|----|------|--------|
| no-hardcoded-secrets | 하드코딩된 시크릿 | Critical |
| no-sql-injection | SQL 인젝션 | Critical |
| no-command-injection | Command 인젝션 | Critical |
| no-xss | XSS 취약점 | Critical |
| max-complexity | 순환 복잡도 >10 | Medium |
| max-nesting-depth | 중첩 깊이 >4 | High |
| max-function-length | 함수 길이 >50줄 | High |
| max-params | 파라미터 >5개 | Medium |
| no-todo-fixme | TODO/FIXME 잔존 | Low |
| no-console-log | console.log/println! | Low |

## 사용 예시

```bash
# TRUST+ 5 스펙 품질 검증
/gido:quality trust

# 코드 품질 검사
/gido:quality check src/

# 엄격 모드 (80점 미만 시 실패)
/gido:quality trust --strict

# 전체 워크플로우 실행
/gido:quality
```

## CLI 연동

```bash
gido quality trust                    # 스펙 TRUST+ 5 검증
gido quality check .                  # 코드 품질 검사
gido quality fix . --dry-run          # 자동 수정 미리보기
gido quality report -f html -o report.html  # HTML 리포트
gido quality security                 # OWASP Top 10 보안
gido quality ddd . --phase analyze    # DDD 사이클
```

## 다음 단계

1. 위반 사항 수정 → `/gido:quality-fix`
2. 리포트 생성 → `/gido:quality-report`
3. 최종 검증 → `/gido:verify`
