# 8. 사용자 설정 & 헌법

## 12. 사용자 설정 (User Preferences)

### 12.1 개요

사용자별 코드 스타일, 성향, 원칙을 설정할 수 있는 구조를 제공한다.

### 12.2 파일 구조

```
프로젝트/
├── .klic/                   # KLIC 테마
│   ├── preferences.toml
│   └── constitution.toml
│
└── .gido/                   # GIDO 테마
    ├── preferences.toml
    └── constitution.toml
```

### 12.3 preferences.toml 전체 구조

```toml
# .klic/preferences.toml 또는 .gido/preferences.toml

[user]
name = "홍길동"
language = "ko"
experience_level = "intermediate"

[code_style.naming]
variables = "camelCase"
functions = "camelCase"
classes = "PascalCase"
files = "kebab-case"
components = "PascalCase"
constants = "UPPER_SNAKE_CASE"

[code_style.formatting]
indent = 2
quotes = "single"
semicolons = false

[testing]
framework = "jest"
coverage_target = 85

[git]
commit_style = "conventional"
commit_language = "en"

principles = [
  "모든 함수는 단일 책임 원칙을 따른다",
  "any 타입 사용을 지양한다",
]
```

### 12.4 설정 초기화

```bash
# KLIC
klic init

# GIDO
gido init
```

---

## 13. 헌법 (Constitution)

### 13.1 개요

헌법은 **모든 상황에서 절대 위반할 수 없는 규칙**을 정의한다.

### 13.2 기본 헌법

```toml
# .klic/constitution.toml 또는 .gido/constitution.toml

version = "1.0.0"

# 제1조: 테스트 우선
[[article_1.rules]]
id = "TEST_001"
rule = "프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성한다"
severity = "critical"

[[article_1.rules]]
id = "TEST_002"
rule = "테스트 없이 머지하지 않는다"
severity = "critical"

# 제2조: 스펙 준수
[[article_2.rules]]
id = "SPEC_001"
rule = "requirements.md에 없는 기능은 구현하지 않는다"
severity = "critical"

# 제3조: 보안
[[article_3.rules]]
id = "SEC_001"
rule = "시크릿을 코드에 하드코딩하지 않는다"
severity = "critical"

# 제4조: 코드 품질
[[article_4.rules]]
id = "QUAL_001"
rule = "순환 복잡도 10을 초과하지 않는다"
severity = "high"

# 위반 시 처리
[enforcement]
critical = { action = "block", message = "CRITICAL 위반 - 진행 불가" }
high = { action = "warn_and_confirm", message = "HIGH 위반 - 사용자 확인 필요" }
medium = { action = "warn", message = "MEDIUM 위반 - 권고 사항" }
```

### 13.3 Preferences vs Constitution

| 항목 | Preferences | Constitution |
|------|-------------|--------------|
| 필수 여부 | 선택 | 필수 |
| 위반 시 | 무시 가능 | 블로킹/경고 |
| 목적 | 스타일 맞춤 | 품질 보장 |

---

[← 명령어](./07-commands.md) | [목차](../SKILL-DESIGN.md) | [내장 스킬 →](./09-builtin-skills.md)
