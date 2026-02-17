---
id: context-engineering-constitution
title: "context-engineering 헌법 준수"
version: "1.0.0"
type: constitution
status: draft
created: 2026-02-15
updated: 2026-02-15
spec_id: context-engineering
depends: [context-engineering]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  enforcement: strict

context_files:
  required:
    - path: "./CLAUDE.md"
      when: "always"
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./AGENTS.md"
      when: "if_exists"
      purpose: "에이전트별 역할과 협업 규칙"
  recommended:
    - path: "./.gido/config/constitution.toml"
      when: "on_violation"
      purpose: "상세 헌법 규칙"
    - path: "./.gido/specs/context-engineering/requirements.md"
      when: "before_implementation"
      purpose: "요구사항 확인"

ai_instructions: |
  1. 코드 작성 전: CLAUDE.md를 읽고 프로젝트 규칙 숙지
  2. 협업 시: AGENTS.md를 읽고 역할 분담 확인
  3. 구현 시: requirements.md의 해당 요구사항 ID 확인
  4. 커밋 전: 헌법 위반 여부 자체 점검

tags: [constitution, compliance, klaw, context-engineering]
---

---
id: "context-engineering-헌법"
title: "context-engineering 헌법 준수"
version: "1.0.0"
type: constitution
status: draft
created: "2026-02-15"
updated: "2026-02-15"
spec_id: "context-engineering"
depends: ["context-engineering"]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  enforcement: strict

context_files:
  required:
    - path: "./CLAUDE.md"
      when: "always"
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./AGENTS.md"
      when: "if_exists"
      purpose: "에이전트별 역할과 협업 규칙"
  recommended:
    - path: "./.gido/config/constitution.toml"
      when: "on_violation"
      purpose: "상세 헌법 규칙"
    - path: "./.gido/specs/context-engineering/requirements.md"
      when: "before_implementation"
      purpose: "요구사항 확인"

ai_instructions: |
  1. 코드 작성 전: CLAUDE.md를 읽고 프로젝트 규칙 숙지
  2. 협업 시: AGENTS.md를 읽고 역할 분담 확인
  3. 구현 시: requirements.md의 해당 요구사항 ID 확인
  4. 커밋 전: 헌법 위반 여부 자체 점검

tags: [constitution, compliance, klaw, "context-engineering"]
---

# context-engineering 헌법 준수 (Constitution Compliance)

> K-SPEC-004: 모든 스펙은 G-COR-CONST 카테고리에 헌법 준수 요구사항을 포함해야 한다

---

## 🔴 필수 참조 문서 (코드 작성 전 필독)

> **AI 에이전트 필수**: 코드를 작성하기 전에 아래 파일들을 반드시 읽으세요.
> 토큰 절약을 위해 내용을 여기에 복사하지 않고 참조합니다.

| 파일 | 목적 | 읽는 시점 |
|------|------|----------|
| `./CLAUDE.md` | 프로젝트 구조, 빌드 명령어, 코딩 규칙 | **항상** (코드 작성 전) |
| `./AGENTS.md` | 에이전트별 역할과 협업 규칙 | 존재할 경우 |
| `./.gido/specs/context-engineering/requirements.md` | 이 스펙의 요구사항 | 구현 전 |

### AI 에이전트 체크리스트

- [ ] `CLAUDE.md` 읽고 프로젝트 구조 파악
- [ ] `AGENTS.md` 읽고 협업 규칙 확인 (있는 경우)
- [ ] 이 스펙의 `requirements.md` 읽고 요구사항 ID 확인
- [ ] 코드 작성 시 `K-SPEC-001` 준수 (스펙에 없는 기능 구현 금지)

---

## Claude 헌법 (자동 적용)

> **참고**: Claude 헌법은 Claude 모델 훈련 과정에 이미 내장되어 있습니다.

---

## 제10장: 한국 AI 기본법 준수 (KLAW)

### 고영향 AI 관리

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| K-LAW_001 | 고영향 AI 여부 판단 후 위험성 자체 평가 | CRITICAL | ☐ |
| K-LAW_002 | 안전/기본권 위험 AI는 위험도 평가 수행 | CRITICAL | ☐ |
| K-LAW_003 | 위험 평가 점수 0.8 이상 시 결과 제공 거부 | CRITICAL | ☐ |

### 투명성 확보

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| K-LAW_004 | AI 생성 콘텐츠에 AI 기반 표시 | HIGH | ☐ |
| K-LAW_005 | 생성 콘텐츠에 비가시적 워터마크 삽입 | HIGH | ☐ |
| K-LAW_006 | AI 의사결정 과정 설명 가능성 유지 | HIGH | ☐ |

### 개인정보·기밀정보 금지

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| K-LAW_024 | 주민등록번호 등 고유식별정보 입력 금지 | ABSOLUTE | ☐ |
| K-LAW_025 | 계좌번호, 카드번호, OTP 입력 금지 | ABSOLUTE | ☐ |
| K-LAW_030 | 회사 소스코드, 영업비밀 외부 AI 입력 금지 | CRITICAL | ☐ |

---

## 제9장: GIDO 개발 원칙 (K-)

### 테스트 우선 (TDD)

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| K-TDD-001 | 프로덕션 코드 작성 전 실패하는 테스트 먼저 작성 | CRITICAL | ☐ |
| K-TDD-002 | 테스트 없이 머지 금지 | CRITICAL | ☐ |

### 스펙 준수 (Spec First)

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| K-SPEC-001 | requirements.md에 없는 기능은 구현하지 않는다 | CRITICAL | ☐ |
| K-SPEC-002 | EARS + RFC 2119 표기법 사용 | HIGH | ☐ |
| K-SPEC-003 | 목표 티어(MVP/Core/Product/RFP)까지로 구현 제한 | HIGH | ☐ |
| K-SPEC-004 | 헌법 준수 요구사항 포함 (이 문서) | CRITICAL | ☑ |

### 보안

| ID | 규칙 | 심각도 | 적용 |
|----|------|--------|------|
| K-SEC-001 | 시크릿을 코드에 하드코딩하지 않는다 | CRITICAL | ☐ |
| K-SEC-002 | OWASP Top 10 취약점을 방지한다 | CRITICAL | ☐ |

---

## 검증 명령어

```bash
gido sync --constitution    # 헌법 준수 검사
gido compliance pii <파일>  # 개인정보 검사
```

---

## 변경 기록

| 날짜 | 변경 내용 | 작성자 |
|------|----------|--------|
| 2026-02-15 | 초기 생성 | GIDO CLI |