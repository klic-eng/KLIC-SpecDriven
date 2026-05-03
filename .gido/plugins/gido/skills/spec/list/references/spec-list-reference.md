## 개요

`.gido/specs/` 디렉토리의 모든 스펙 목록을 조회합니다.

## 스펙 목록 (5개)

| 스펙명 | 티어 | 상태 | 요구사항 |
|--------|------|------|----------|
| user-auth | MVP | approved | 12 |
| payment-api | Core | review | 18 |
| data-sync | Product | draft | 8 |
| notification | MVP | implemented | 6 |
| dashboard | Core | approved | 15 |
```

### 상세 정보

```bash
gido spec list --verbose
```

```markdown
## 스펙 상세 목록

### user-auth (MVP) ✅
- 상태: approved
- 요구사항: 12개 (MUST 9, SHOULD 3)
- 작업: 8개 (완료 5, 진행 2, 대기 1)
- 마지막 수정: 2026-04-05

### payment-api (Core) 🔄
- 상태: review
- 요구사항: 18개 (MUST 14, SHOULD 4)
- 작업: 12개 (완료 0, 진행 0, 대기 12)
- 마지막 수정: 2026-04-04
```

### 필터링

```bash
gido spec list --filter auth
```

```markdown
## 'auth' 검색 결과 (2개)

| 스펙명 | 티어 | 상태 |
|--------|------|------|
| user-auth | MVP | approved |
| auth-middleware | Core | draft |
```

