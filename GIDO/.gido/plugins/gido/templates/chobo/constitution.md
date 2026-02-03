---
id: "{{PROJECT_NAME}}-constitution"
title: "{{PROJECT_NAME}} 헌법 준수"
version: "1.0.0"
type: constitution
workflow: chobo
status: draft
created: "{{DATE}}"
updated: "{{DATE}}"
spec_id: "{{PROJECT_NAME}}"
depends: ["{{PROJECT_NAME}}"]

# ═══════════════════════════════════════════════════════════════════════════════
# AI Agent Context Files (토큰 절약을 위한 참조 방식)
# 코드 작성 전 반드시 읽어야 하는 파일들
# ═══════════════════════════════════════════════════════════════════════════════
context_files:
  required:                              # 코드 작성 전 필수 읽기
    - path: "./CLAUDE.md"
      when: "always"                     # 항상
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./AGENTS.md"
      when: "if_exists"                  # 존재할 경우
      purpose: "에이전트별 역할과 협업 규칙"
  recommended:                           # 권장 읽기
    - path: "./.gido/chobo/{{PROJECT_NAME}}/requirements.md"
      when: "before_implementation"      # 구현 전
      purpose: "요구사항 확인"

# AI 에이전트 지시사항
ai_instructions: |
  1. 코드 작성 전: CLAUDE.md를 읽고 프로젝트 규칙 숙지
  2. 협업 시: AGENTS.md를 읽고 역할 분담 확인
  3. 구현 시: requirements.md의 해당 요구사항 ID 확인
  4. 커밋 전: 헌법 위반 여부 자체 점검

tags: [constitution, compliance, chobo, "{{PROJECT_NAME}}"]
---

# {{PROJECT_NAME}} 헌법 준수

> 비개발자(PM, 기획자)를 위한 간소화된 헌법 준수 문서

---

## 🔴 AI 에이전트 필수 읽기

> 코드를 작성하기 전에 아래 파일들을 반드시 읽으세요.

| 파일 | 목적 | 언제 읽나요? |
|------|------|-------------|
| `./CLAUDE.md` | 프로젝트 규칙 | **항상** |
| `./AGENTS.md` | 협업 규칙 | 있으면 |

### 체크리스트

- [ ] `CLAUDE.md` 읽음
- [ ] `AGENTS.md` 읽음 (있는 경우)
- [ ] `requirements.md` 확인함

---

## 핵심 규칙 (5가지만 기억하세요)

### 1. 스펙 준수

> 기획서(requirements.md)에 없는 기능은 만들지 않습니다.

### 2. 개인정보 금지

> 주민번호, 계좌번호, 비밀번호 등 민감정보를 AI에 입력하지 않습니다.

### 3. AI 표시

> AI가 생성한 내용에는 "AI 생성"을 표시합니다.

### 4. 테스트

> 코드를 만들기 전에 테스트를 먼저 작성합니다.

### 5. 보안

> 비밀번호나 API 키를 코드에 직접 적지 않습니다.

---

## 검증 방법

```bash
gido sync --constitution    # 헌법 준수 확인
gido compliance pii <파일>   # 개인정보 검사
```

---

## 변경 기록

| 날짜 | 변경 내용 | 작성자 |
|------|----------|--------|
| {{DATE}} | 초기 생성 | GIDO CLI |
