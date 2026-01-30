---
name: chobo:next
description: 다음 PDCA 단계 안내
argument-hint: <spec-name>
allowed-tools: Read, Glob
model: haiku
skills: gido
---

# /chobo:next - 다음 단계 안내

현재 PDCA 진행 상태를 확인하고 다음 단계를 안내합니다.

## PDCA 순서

```
1. Plan (requirements.md)
   ↓
2. Design (design.md)
   ↓
3. Check (tasks.md)
   ↓
4. Act (acceptance.md)
   ↓
5. Report (report.md)
```

## 출력 예시

```markdown
## 다음 단계: user-login

### 현재 단계
✅ Plan 완료
✅ Design 완료
🔄 **Check 진행중**

### 다음 할 일
tasks.md에서 다음 작업을 진행하세요:
- [ ] 로그인 폼 UI 구현
- [ ] 유효성 검사 로직

### 예상 완료율
Check 완료 시: 60% → 80%
```

## 사용 예시

```bash
/chobo:next user-login
```
