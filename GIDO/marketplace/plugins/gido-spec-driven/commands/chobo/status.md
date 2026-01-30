---
name: chobo:status
description: Chobo 스펙 상태 확인 (PDCA 진행률)
argument-hint: <spec-name>
allowed-tools: Read, Glob
model: haiku
skills: gido
---

# /chobo:status - Chobo 스펙 상태

특정 Chobo 스펙의 PDCA 진행 상태를 확인합니다.

## 출력 형식

```markdown
## Chobo 상태: user-login

### PDCA 진행률

| 단계 | 파일 | 상태 | 완료율 |
|------|------|------|--------|
| (P) Plan | requirements.md | ✅ 완료 | 100% |
| (D) Design | design.md | ✅ 완료 | 100% |
| (C) Check | tasks.md | 🔄 진행중 | 60% |
| (A) Act | acceptance.md | ⬜ 대기 | 0% |
| 보고서 | report.md | ⬜ 대기 | 0% |

### 전체 진행률: 52%

### 다음 단계
tasks.md 작업 목록을 완료하세요.
```

## 사용 예시

```bash
/chobo:status user-login
```
