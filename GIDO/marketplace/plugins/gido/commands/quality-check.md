---
name: gido:quality-check
description: 코드 품질 검사
arguments:
  - name: path
    description: 검사할 파일 또는 디렉토리 (기본: .)
    required: false
  - name: --max-complexity
    description: 최대 순환 복잡도 (기본: 10)
    required: false
  - name: --verbose
    description: 상세 출력
    required: false
---

# /gido:quality-check - 코드 품질 검사

10개 규칙으로 코드 품질을 검사합니다. CLI `gido quality check`를 실행하고 결과를 분석합니다.

## 실행 단계

### 1단계: CLI로 코드 스캔

```bash
# 프로젝트 전체 스캔
cd GIDO && cargo run -- quality check {path} --max-complexity {max}

# 또는 빌드된 바이너리로
gido quality check {path}
```

### 2단계: 결과 분석

CLI 결과를 파싱하여 심각도별로 분류합니다.

### 3단계: 개선 조언 생성

각 위반 사항에 대해 구체적인 수정 방법을 제시합니다.

## 검사 규칙 (10개)

### Critical (즉시 수정 필요)

| 규칙 | 패턴 | 수정 방법 |
|------|------|-----------|
| 하드코딩된 시크릿 | `password = "xxx"` | 환경변수로 교체 |
| SQL 인젝션 | `format!("SELECT ... {}")` | 파라미터화된 쿼리 사용 |
| Command 인젝션 | `Command::new("sh").arg("-c").arg(format!(...))` | 입력 검증 추가 |
| XSS 취약점 | `.innerHTML = userInput` | DOMPurify 또는 이스케이핑 |

### High (빠른 수정 권장)

| 규칙 | 기준 | 수정 방법 |
|------|------|-----------|
| 깊은 중첩 | 4단계 초과 | Early return, Guard clause |
| 긴 함수 | 50줄 초과 | Extract Method |

### Medium (개선 권장)

| 규칙 | 기준 | 수정 방법 |
|------|------|-----------|
| 높은 복잡도 | 10 초과 | 조건문 분리, 전략 패턴 |
| 파라미터 과다 | 5개 초과 | Parameter Object |

### Low (정리 권장)

| 규칙 | 패턴 | 수정 방법 |
|------|------|-----------|
| TODO/FIXME | `// TODO:` | 이슈 등록 후 제거 |
| console.log | `console.log()` | `/gido:quality-fix`로 자동 제거 |

## 출력 형식

```markdown
## 코드 품질 검사 결과

### 요약
- 스캔 파일: 42개
- 위반 사항: 7건
  - Critical: 1건
  - High: 2건
  - Medium: 1건
  - Low: 3건

### 위반 상세
| 파일 | 라인 | 규칙 | 심각도 | 메시지 |
|------|------|------|--------|--------|
| src/auth.rs | 15 | no-hardcoded-secrets | Critical | Hardcoded secret detected |
| src/db.rs | 42 | max-nesting-depth | High | Nesting depth 6 exceeds maximum 4 |

### 수정 권장
1. src/auth.rs:15 - 환경변수로 교체: `std::env::var("AUTH_SECRET")`
2. src/db.rs:42 - Early return 패턴 적용
```

## 사용 예시

```bash
# 프로젝트 전체 검사
/gido:quality-check

# 특정 디렉토리
/gido:quality-check src/commands/

# 복잡도 기준 변경
/gido:quality-check src/ --max-complexity 8

# 상세 출력
/gido:quality-check . --verbose
```

## 다음 단계

1. Critical/High 즉시 수정
2. `/gido:quality-fix` - 자동 수정 가능 항목 처리
3. `/gido:review` - 코드 리뷰
