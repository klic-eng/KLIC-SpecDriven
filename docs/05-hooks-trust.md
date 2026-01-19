# 5. Agent Hooks & TRUST 5

## 6. Agent Hooks

### 6.1 개요

파일 이벤트 기반으로 자동 작업을 실행한다.

### 6.2 on_save.yaml

```yaml
# .hooks/on_save.yaml
name: on_save
description: 파일 저장 시 자동 실행

triggers:
  - pattern: "**/*.py"
    actions:
      - type: lint
        command: ruff check {file}
      - type: format
        command: black {file}
      - type: typecheck
        command: mypy {file}

  - pattern: "**/*.ts"
    actions:
      - type: lint
        command: eslint {file}
      - type: format
        command: prettier --write {file}

  - pattern: "**/*.tsx"
    actions:
      - type: lint
        command: eslint {file}
      - type: format
        command: prettier --write {file}
```

### 6.3 on_task_complete.yaml

```yaml
# .hooks/on_task_complete.yaml
name: on_task_complete
description: 태스크 완료 시 자동 실행

triggers:
  - event: task_complete
    actions:
      - type: test
        command: pytest --cov --cov-fail-under=85
      - type: security
        command: bandit -r src/
      - type: update_coverage
        command: coverage report
```

### 6.4 on_commit.yaml

```yaml
# .hooks/on_commit.yaml
name: on_commit
description: 커밋 시 자동 실행

triggers:
  - event: pre_commit
    actions:
      - type: lint
        command: ruff check .
      - type: test
        command: pytest
      - type: security
        command: detect-secrets scan
```

---

## 7. TRUST 5 품질 프레임워크

### 7.1 5가지 원칙

| 원칙 | 의미 | 기준 |
|------|------|------|
| **T**est-first | 테스트 우선 | 커버리지 ≥85%, RED-GREEN-REFACTOR |
| **R**eadable | 가독성 | 복잡도 ≤10, 타입힌트 100% |
| **U**nified | 일관성 | 아키텍처/테스트/문서 패턴 통일 |
| **S**ecured | 보안 | OWASP Top 10 준수 |
| **T**rackable | 추적성 | Conventional Commits, SPEC-REQ 매핑 |

### 7.2 config.toml

```toml
# .trust/config.toml
[trust5]
enabled = true

[trust5.thresholds]
overall = 0.85
testable = 0.85
readable = 0.80
unified = 0.85
secured = 0.90
trackable = 0.80

[trust5.tools]
testable = ["pytest --cov"]
readable = ["pylint --fail-under=8.0", "mypy --strict"]
unified = ["isort --check-only", "black --check"]
secured = ["bandit -r src/", "pip-audit", "detect-secrets scan"]
trackable = ["commitlint"]
```

### 7.3 검증 명령어

```bash
# KLIC
/klic-trust validate              # 전체 TRUST 5 검증
/klic-trust validate --testable   # 개별 원칙 검증
/klic-trust validate --secured
/klic-trust report                # 리포트 생성

# GIDO
/gido-trust validate              # 전체 TRUST 5 검증
/gido-trust validate --testable   # 개별 원칙 검증
/gido-trust validate --secured
/gido-trust report                # 리포트 생성
```

---

[← 파일 구조](./04-file-structure.md) | [목차](../SKILL-DESIGN.md) | [Superpowers →](./06-superpowers.md)
