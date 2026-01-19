# 8. 사용자 설정 & 헌법

## 8.1 사용자 설정 (User Preferences)

### 개요

사용자별 코드 스타일, 성향, 원칙을 설정할 수 있는 구조를 제공한다.

### 파일 구조

```
프로젝트/
└── .gido/
    ├── preferences.toml
    └── constitution.toml
```

### preferences.toml 전체 구조

```toml
# .gido/preferences.toml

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

### 설정 초기화

```bash
gido init
```

```
Claude: 프로젝트를 초기화합니다.

        [1/4] 사용자 경험 수준은?
        [1] 초보 개발자/비개발자
        [2] 주니어 개발자
        [3] 중급 개발자
        [4] 시니어 개발자

        [2/4] 주 언어/프레임워크는?
        [1] TypeScript + React
        [2] TypeScript + Next.js
        [3] Python + FastAPI
        [4] Go + Fiber
        [5] Rust + Axum

        [3/4] 코드 스타일 프리셋은?
        [1] Airbnb Style Guide
        [2] Standard Style
        [3] Google Style Guide
        [4] 사용자 정의

        [4/4] TRUST 5 품질 수준은?
        [1] 엄격 (90점 이상)
        [2] 표준 (80점 이상)
        [3] 관대 (70점 이상)

        ✅ 초기화 완료!
```

---

## 8.2 헌법 (Constitution)

### 개요

헌법은 **모든 상황에서 절대 위반할 수 없는 규칙**을 정의한다.

### 기본 헌법

```toml
# .gido/constitution.toml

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

# 제5조: 사고 언어 (AI Thinking)
[[article_5.rules]]
id = "THINK_001"
rule = "LLM은 모든 사고(Thinking) 과정을 영어로 수행해야 한다"
severity = "critical"

[[article_5.rules]]
id = "THINK_002"
rule = "코드 생성, 설계, 분석 등 모든 추론은 영어로 생각하고 한국어로 출력한다"
severity = "critical"

# 위반 시 처리
[enforcement]
critical = { action = "block", message = "CRITICAL 위반 - 진행 불가" }
high = { action = "warn_and_confirm", message = "HIGH 위반 - 사용자 확인 필요" }
medium = { action = "warn", message = "MEDIUM 위반 - 권고 사항" }
```

### Preferences vs Constitution

| 항목 | Preferences | Constitution |
|------|-------------|--------------|
| 필수 여부 | 선택 | 필수 |
| 위반 시 | 무시 가능 | 블로킹/경고 |
| 목적 | 스타일 맞춤 | 품질 보장 |

---

[← 명령어](./07-commands.md) | [목차](../SKILL-DESIGN.md) | [내장 스킬 →](./09-builtin-skills.md)
