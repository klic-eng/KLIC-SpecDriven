---
name: chobo:list
description: Chobo 스펙 목록 조회
argument-hint: [--status <draft|review|approved|done>]
allowed-tools: Read, Glob, Grep
model: haiku
skills: gido
---

# /chobo:list - Chobo 스펙 목록

모든 Chobo 스펙의 목록과 상태를 조회합니다.

## 출력 형식

```markdown
## Chobo 스펙 목록

| 이름 | 상태 | 진행률 | 수정일 |
|------|------|--------|--------|
| user-login | 🟢 approved | 80% | 2026-01-31 |
| payment | 🟡 review | 60% | 2026-01-30 |
| dashboard | ⚪ draft | 20% | 2026-01-29 |
```

## 사용 예시

```bash
# 전체 목록
/chobo:list

# 상태별 필터링
/chobo:list --status review
/chobo:list --status approved
```
