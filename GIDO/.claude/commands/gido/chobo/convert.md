---
name: chobo:convert
description: Chobo 스펙을 GIDO 스펙으로 변환
arguments:
  - name: spec-name
    description: 스펙 이름
    required: true
  - name: --validate
    description: 변환 후 EARS 형식 검증
    required: false
---

# /chobo:convert - Chobo → GIDO 변환

Chobo 스펙을 EARS + RFC 2119 형식의 정식 GIDO 스펙으로 변환합니다.

## 변환 매핑

```
Chobo (PDCA)           →    GIDO (EARS + RFC 2119)
─────────────────────────────────────────────────
requirements.md  (P)   →    requirements.md (EARS 형식)
design.md       (D)   →    design.md (아키텍처)
tasks.md        (C)   →    tasks.md (티어별 분류)
acceptance.md   (A)   →    수용 기준으로 통합
report.md             →    status.toml
```

## 변환 예시

### Chobo 원본 (requirements.md)
```markdown
## 요구사항
- 사용자가 로그인할 수 있어야 함
- 비밀번호는 암호화해야 함
```

### GIDO 변환 결과
```markdown
## Functional Requirements

(MVP) **[G-SFR-AUTH-001]** User Login
- WHEN user submits valid credentials
  THE SYSTEM SHALL authenticate and return session token (MUST)

(MVP) **[G-SFR-SEC-001]** Password Security
- THE SYSTEM SHALL encrypt all passwords using bcrypt (MUST)
```

## 사용 예시

```bash
# 기본 변환
/chobo:convert user-login

# 변환 후 검증
/chobo:convert user-login --validate
```

## 다음 단계

변환 후 GIDO 워크플로우 사용:
1. `/gido:validate` - 스펙 검증
2. `/gido:plan` - 구현 계획
3. `/gido:amen` - TDD 구현
