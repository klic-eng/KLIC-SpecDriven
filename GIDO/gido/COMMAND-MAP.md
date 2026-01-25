# GIDO 플러그인 명령어 네임스페이스

> **플러그인 형태로 배포: 모든 명령어는 `/gido:*` 형식**

---

## 플러그인 설치

```bash
# 마켓플레이스에서 설치
/plugin install gido

# 또는 로컬 개발 모드
claude --plugin-dir ./GIDO/main-modules/gido
```

---

## 명령어 체계

### 핵심 워크플로우

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:start` | 통합 진입점 | `skills/start/` |
| `/gido:plan` | 21개 질문 기획 | `skills/plan/` |
| `/gido:spec` | 스펙 작성 (EARS + RFC 2119) | `skills/spec/` |
| `/gido:amen` | TDD 기반 코드 생성 | `skills/amen/` |
| `/gido:validate` | 스펙 검증 | `skills/validate/` |
| `/gido:reverse` | 레거시 역추출 | `skills/reverse/` |
| `/gido:progress` | 기도북 (진행 상황) | `skills/progress/` |
| `/gido:help` | 도움말 | `skills/help/` |

---

### 시스템 관리

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:init` | 프로젝트 초기화 | `skills/init/` |
| `/gido:tool` | 외부 도구 관리 | `skills/tool/` |
| `/gido:deps` | 의존성 관리 | `skills/deps/` |
| `/gido:update` | 서브모듈 업데이트 | `skills/update/` |

---

### 분석 도구

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:gap` | 설계-구현 Gap 분석 | `skills/gap/` |
| `/gido:impact` | 영향 분석 | `skills/impact/` |
| `/gido:compliance` | AI 기본법 준수 검사 | `skills/compliance/` |

---

### 통합 도구

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:ci` | CI/CD 통합 | `skills/ci/` |
| `/gido:lsp` | LSP 에디터 통합 | `skills/lsp/` |
| `/gido:watch` | 파일 감시 모드 | `skills/watch/` |

---

### 개발 도구 (`dev-*`)

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:dev-tdd` | TDD 사이클 관리 | `skills/dev-tdd/` |
| `/gido:dev-review` | 2단계 코드 리뷰 | `skills/dev-review/` |
| `/gido:dev-verify` | 최종 검증 | `skills/dev-verify/` |
| `/gido:dev-worktree` | Git Worktree 격리 개발 | `skills/dev-worktree/` |

---

### 문제 해결 (`fix-*`)

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:fix-build` | 빌드 오류 수정 | `skills/fix-build/` |
| `/gido:fix-debug` | 4단계 체계적 디버깅 | `skills/fix-debug/` |
| `/gido:fix-auto` | 자동 수정 루프 | `skills/fix-auto/` |

---

### 아이디어 (`idea-*`)

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:idea-brainstorm` | 아이디어 탐색 | `skills/idea-brainstorm/` |
| `/gido:idea-hada` | 10개 도메인 창의적 연결 | `skills/idea-hada/` |
| `/gido:idea-tasks` | 기획 → 태스크 자동 생성 | `skills/idea-tasks/` |

---

### 품질 관리 (`quality-*`)

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:quality-trust` | TRUST 5 검증 | `skills/quality-trust/` |
| `/gido:quality-ddd` | DDD 사이클 실행 | `skills/quality-ddd/` |
| `/gido:quality-security` | 보안 분석 | `skills/quality-security/` |

---

### 9단계 파이프라인 (`phase-*`)

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:phase-1` | Schema/Terminology | `skills/phase-1/` |
| `/gido:phase-2` | Coding Convention | `skills/phase-2/` |
| `/gido:phase-3` | Mockup Development | `skills/phase-3/` |
| `/gido:phase-4` | API Design/Impl | `skills/phase-4/` |
| `/gido:phase-5` | Design System | `skills/phase-5/` |
| `/gido:phase-6` | UI Integration | `skills/phase-6/` |
| `/gido:phase-7` | SEO/Security | `skills/phase-7/` |
| `/gido:phase-8` | Review | `skills/phase-8/` |
| `/gido:phase-9` | Deployment | `skills/phase-9/` |

---

### 에이전트 (`agent-*`)

| 명령어 | 설명 | 스킬 위치 |
|--------|------|-----------|
| `/gido:agent-planner` | 구현 계획 수립 | `skills/agent-planner/` |
| `/gido:agent-architect` | 시스템 설계 | `skills/agent-architect/` |
| `/gido:agent-tdd` | TDD 가이드 | `skills/agent-tdd/` |
| `/gido:agent-reviewer` | 코드 리뷰 | `skills/agent-reviewer/` |
| `/gido:agent-security` | 보안 리뷰 | `skills/agent-security/` |

---

## SDD 도메인 에이전트

> Claude가 컨텍스트에 따라 자동으로 적절한 에이전트를 선택합니다.

| 에이전트 | 도메인 | 포함 스킬 | 모델 |
|----------|--------|----------|------|
| `spec-agent` | 스펙 관리 | plan, spec, validate, reverse, progress | sonnet |
| `dev-agent` | TDD 개발 | dev-tdd, dev-review, dev-verify, dev-worktree, amen | inherit |
| `fix-agent` | 문제 해결 | fix-build, fix-debug, fix-auto | sonnet |
| `quality-agent` | 품질 관리 | quality-trust, quality-ddd, quality-security | sonnet |
| `pipeline-agent` | 파이프라인 | phase-1 ~ phase-9 | inherit |
| `idea-agent` | 아이디어 | idea-brainstorm, idea-hada, idea-tasks | haiku |

### 에이전트 활성화 키워드

```
spec-agent:     "스펙", "요구사항", "EARS", "역추출", "21개 질문"
dev-agent:      "TDD", "테스트", "구현", "아멘", "worktree"
fix-agent:      "에러", "버그", "빌드 실패", "디버그"
quality-agent:  "품질", "TRUST", "DDD", "보안"
pipeline-agent: "Phase", "파이프라인", "단계"
idea-agent:     "아이디어", "브레인스토밍", "hada"
```

---

## 플러그인 구조

```
GIDO/main-modules/gido/
├── .claude-plugin/
│   └── plugin.json         # 플러그인 매니페스트
├── skills/                  # 슬래시 커맨드 (SKILL.md)
│   ├── start/SKILL.md      → /gido:start
│   ├── plan/SKILL.md       → /gido:plan
│   ├── spec/SKILL.md       → /gido:spec
│   ├── amen/SKILL.md       → /gido:amen
│   ├── dev-tdd/SKILL.md    → /gido:dev-tdd
│   ├── fix-debug/SKILL.md  → /gido:fix-debug
│   ├── quality-trust/SKILL.md → /gido:quality-trust
│   └── ...
├── agents/                  # 에이전트 정의
├── hooks/                   # 이벤트 훅
│   └── hooks.json
└── rules/                   # 품질 규칙
```

---

## 사용 예시

### 신규 프로젝트 (비개발자)

```bash
/gido:start                  # 상태 확인
/gido:plan                   # 21개 질문으로 기획
/gido:idea-tasks             # 태스크 자동 생성
/gido:amen AUTH-001          # TDD로 구현
```

### 레거시 분석 (개발자)

```bash
/gido:reverse src/           # 역추출
/gido:quality-ddd src/       # DDD 사이클
/gido:quality-trust          # TRUST 5 검증
```

### 전체 파이프라인

```bash
/gido:phase-1                # Schema
/gido:phase-2                # Convention
...
/gido:phase-9                # Deployment
```

---

**Version:** 1.0.0
**Plugin Name:** gido
**Last Updated:** 2026-01-24
