## Core Concepts

```
기도 (Prayer) = 스펙/요구사항  →  gido spec
아멘 (Amen)   = 코드 구현      →  gido code create
기도북        = 스펙 대시보드   →  gido project status
```

## Command Categories

### Spec Management

| Command | Description |
|---------|-------------|
| `gido spec new <name>` | Create new spec |
| `gido spec validate` | Validate spec format |
| `gido spec edit <name>` | Edit existing spec |
| `gido spec delete <name>` | Delete spec |

### Code Management

| Command | Description |
|---------|-------------|
| `gido code create <spec>` | Implement from spec (TDD) |
| `gido code review [target]` | Review code |
| `gido code fix [name]` | Auto-fix issues |
| `gido code analyze <path>` | Analyze code structure |

### Quality & Compliance

| Command | Description |
|---------|-------------|
| `gido check compliance <file>` | AI Basic Law compliance |
| `gido check quality <path>` | Code quality analysis |
| `gido check security <path>` | Security vulnerability scan |
| `gido check spec [name]` | Spec validation |
| `gido check gate` | CI/CD quality gates |

### Analysis

| Command | Description |
|---------|-------------|
| `gido analyze gap <spec>` | Spec vs implementation gap |
| `gido analyze impact <target>` | Change impact analysis |
| `gido analyze sync [spec]` | Spec-code sync status |
| `gido analyze diff <spec>` | Git-based spec diff |
| `gido analyze mapping` | Spec-to-code mapping |
| `gido analyze reverse <path>` | Legacy code → spec |
| `gido analyze muse` | MUSE pattern analysis |

### Utilities

| Command | Description |
|---------|-------------|
| `gido util search <query>` | Search specs/code |
| `gido util list <target>` | List resources |
| `gido util export <format>` | Export specs |

### Project Management

| Command | Description |
|---------|-------------|
| `gido project init <name>` | Initialize project |
| `gido project status` | Project status |
| `gido project workflow <action>` | Workflow management |
| `gido project plan <spec>` | Create implementation plan |

### Workflow Orchestration

| Command | Description |
|---------|-------------|
| `gido harness [topic]` | Route work through triage, plan, build, ux, verify, and review |

## 빠른 시작
1. gido project init my-project    # 초기화
2. gido spec new user-auth         # 스펙 생성
3. gido code create user-auth      # 구현 (TDD)
4. gido verify                     # 검증

## 명령어 카테고리
- spec: 스펙 관리
- code: 코드 관리
- check: 품질 및 준수
- analyze: 분석 도구
- util: 유틸리티
- project: 프로젝트 관리

## 도움말
gido help <command>    # 상세 명령어 도움말
gido help --examples   # 예제 표시
```

### Command-Specific Help

```bash
gido help spec
```

**출력:**
```markdown
# gido spec - 스펙 관리

## 사용법
gido spec <action> [arguments]

## 동작
- new <name>     새 스펙 생성
- validate       스펙 검증
- edit <name>    스펙 편집
- delete <name>  스펙 삭제
- list           모든 스펙 목록

## 예제
gido spec new user-auth
gido spec validate user-auth
gido spec edit user-auth

## EARS + RFC 2119 Reference

### EARS Format

```
WHEN [condition/event] THE SYSTEM SHALL [behavior] (MUST/SHOULD/MAY)
```

### RFC 2119 Keywords

| Keyword | Meaning | Exceptions |
|---------|---------|------------|
| MUST/SHALL | Absolute requirement | Not allowed |
| SHOULD | Strongly recommended | Valid reasons to skip |
| MAY | Optional | - |

## Tier System

| Icon | Tier | Priority |
|------|------|----------|
| ✅ | MVP | 1st - Must have |
| 🔵 | Core | 2nd - Should have |
| 🟡 | Product | 3rd - Nice to have |
| 🔴 | RFP | 4th - Future |

## Constitution Rules

| Rule | Description | Severity |
|------|-------------|----------|
| K-TDD-001 | Tests before code | CRITICAL |
| K-TDD-002 | No merge without tests | CRITICAL |
| K-SPEC-001 | Only spec features | CRITICAL |
| K-SEC-001 | No hardcoded secrets | CRITICAL |

## Learning Path

### Beginner

```bash
# 1. Overview
gido help

# 2. Create first spec
gido help spec new

# 3. Implement
gido help code create

# 4. Verify
gido help verify
```

### Intermediate

```bash
# 1. Analysis
gido help --category analyze

# 2. Quality
gido help --category check

# 3. Workflow
gido help project workflow
```

### Advanced

```bash
# 1. All commands
gido help --verbose

# 2. Specific help
gido help analyze reverse

# 3. Integration
gido help util export
```

> 📎 [Exit Codes](references/exit-codes.md)
