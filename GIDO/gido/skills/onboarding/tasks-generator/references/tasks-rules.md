# TASKS 문서 생성 규칙

이 문서는 TASKS (06-tasks.md) 생성 시 반드시 따라야 하는 규칙입니다.

---

## 1. Phase 번호 규칙 (필수!)

**모든 태스크 ID에는 반드시 Phase 접두사를 포함해야 합니다!**

오케스트레이터가 서브에이전트를 호출할 때 Phase 번호로 Git Worktree 생성 여부를 결정합니다:
- **Phase 0** → main 브랜치에서 작업 (Worktree 불필요)
- **Phase 1+** → Git Worktree 생성 후 작업

| 올바른 형식 | 잘못된 형식 |
|-------------|-------------|
| `Phase 0, T0.1: 프로젝트 초기화` | `T0.1: 프로젝트 초기화` |
| `Phase 0, T0.5.2: 테스트 작성` | `T0.5.2: 테스트 작성` |
| `Phase 1, T1.1: 인증 API` | `T1.1: 인증 API` |
| `Phase 2, T2.1: 게시글 API` | `T2.1: 게시글 API` |

### Phase 번호 매핑

| 마일스톤 | Phase | 예시 |
|----------|-------|------|
| M0 (프로젝트 셋업) | Phase 0 | `Phase 0, T0.1` ~ `Phase 0, T0.4` |
| M0.5 (계약 & 테스트) | Phase 0 | `Phase 0, T0.5.1` ~ `Phase 0, T0.5.3` |
| M1 (FEAT-0 공통흐름) | Phase 1 | `Phase 1, T1.1` ~ `Phase 1, T1.3` |
| M2 (FEAT-1 핵심기능) | Phase 2 | `Phase 2, T2.1` ~ `Phase 2, T2.3` |
| ... | Phase N | `Phase N, TN.X` |

---

## 2. TDD 워크플로우 규칙 (필수!)

**모든 태스크(Phase 1+)에는 반드시 TDD 사이클을 포함해야 합니다!**

### 태스크 필수 포함 요소

| 요소 | 설명 | 예시 |
|------|------|------|
| **TDD 상태** | RED → GREEN 표기 | `T2.1: API 구현 RED→GREEN` |
| **테스트 파일 경로** | 먼저 작성할 테스트 위치 | `tests/api/test_auth.py` |
| **구현 파일 경로** | 테스트 통과를 위한 구현 위치 | `app/routes/auth.py` |
| **TDD 사이클 명령어** | 실행할 테스트 명령어 | `pytest tests/api/test_auth.py` |
| **인수 조건** | 완료 판단 기준 | `[ ] 모든 테스트 통과` |
| **Git Worktree 명령어** | Phase 1+에서 worktree 생성 | `git worktree add ...` |

---

## 3. 태스크 템플릿

### Phase 0 태스크 (Worktree 불필요)

```markdown
### [] Phase 0, T0.X: {태스크명}

**담당**: {specialist-type}

**작업 내용**:
- {작업 1}
- {작업 2}

**산출물**:
- `{파일 경로}`

**완료 조건**:
- [ ] {조건 1}
- [ ] {조건 2}
```

### Phase 1+ 태스크 (Worktree + TDD 필수)

```markdown
### [] Phase N, TN.X: {태스크명} RED→GREEN

**담당**: {specialist-type}

**Git Worktree 설정**:
```bash
# 1. Worktree 생성
git worktree add ../project-phase{N}-{feature} -b phase/{N}-{feature}
cd ../project-phase{N}-{feature}

# 2. 작업 완료 후 병합 (사용자 승인 필요)
# git checkout main
# git merge phase/{N}-{feature}
# git worktree remove ../project-phase{N}-{feature}
```

**TDD 사이클**:

1. **RED**: 테스트 작성 (실패 확인)
   ```bash
   # 테스트 파일: {테스트 경로}
   pytest {테스트 경로} -v  # Expected: FAILED
   ```

2. **GREEN**: 최소 구현 (테스트 통과)
   ```bash
   # 구현 파일: {구현 경로}
   pytest {테스트 경로} -v  # Expected: PASSED
   ```

3. **REFACTOR**: 리팩토링 (테스트 유지)
   - 코드 정리
   - 중복 제거
   - 테스트 계속 통과 확인

**산출물**:
- `{테스트 파일 경로}` (테스트)
- `{구현 파일 경로}` (구현)

**인수 조건**:
- [ ] 테스트 먼저 작성됨 (RED 확인)
- [ ] 모든 테스트 통과 (GREEN)
- [ ] 커버리지 >= 80%

**완료 시**:
- [ ] 사용자 승인 후 main 브랜치에 병합
- [ ] worktree 정리: `git worktree remove ../project-phase{N}-{feature}`
```

---

## 4. 태스크 독립성 규칙 (필수!)

**각 태스크는 다른 태스크에 영향을 주지 않고 독립적으로 실행 가능해야 합니다.**

### 독립성 보장 원칙

| 원칙 | 설명 |
|------|------|
| **격리된 테스트** | 각 태스크의 테스트는 다른 태스크 완료 여부와 무관하게 실행 가능 |
| **Mock/Stub 활용** | 의존하는 기능은 Mock으로 대체하여 독립 개발 |
| **계약 기반 개발** | API 계약(interface)만 있으면 구현 없이도 테스트 작성 가능 |
| **Git Worktree 분리** | 각 Phase는 별도 worktree에서 작업하여 충돌 방지 |

### 의존성 있는 태스크 처리

의존성이 있는 경우, **Mock을 먼저 정의**하여 독립 개발 가능하게 합니다:

```markdown
### [] Phase 2, T2.3: TransactionForm 컴포넌트 RED→GREEN

**의존성**: T2.2 (TransactionRepository) - **Mock 사용으로 독립 개발 가능**

**Mock 설정**:
```typescript
// src/mocks/transactionMock.ts
export const mockTransactionRepository = {
  create: vi.fn().mockResolvedValue({ id: 1, amount: 1000 }),
  getAll: vi.fn().mockResolvedValue([]),
};
```

**TDD 사이클**: (위 템플릿과 동일)
```

---

## 5. 생성 전 필수 체크리스트

**TASKS 문서 생성 직전에 반드시 확인하세요!**

```
+---------------------------------------------------------------------+
|  TASKS 문서 생성 전 필수 체크                                         |
+---------------------------------------------------------------------+
|                                                                     |
|  [ ] 1. 모든 태스크 ID에 Phase 접두사가 포함되었는가?                 |
|         - Phase 0, T0.1 / Phase 1, T1.1 / Phase 2, T2.1            |
|                                                                     |
|  [ ] 2. 모든 Phase 1+ 태스크에 다음이 포함되었는가?                  |
|         - [ ] Git Worktree 설정 명령어                               |
|         - [ ] TDD 사이클 (RED → GREEN → REFACTOR)                   |
|         - [ ] 테스트 파일 경로                                       |
|         - [ ] 구현 파일 경로                                         |
|         - [ ] 테스트 실행 명령어                                     |
|         - [ ] 인수 조건 체크리스트                                   |
|                                                                     |
|  [ ] 3. 의존성 있는 태스크에 Mock 설정이 포함되었는가?               |
|                                                                     |
|  [ ] 4. 각 태스크가 독립적으로 실행 가능한가?                        |
|                                                                     |
|  [ ] 5. 병렬 실행 가능 태스크 테이블이 있는가?                       |
|                                                                     |
|  [ ] 6. 의존성 그래프(Mermaid)가 있는가?                             |
|                                                                     |
+---------------------------------------------------------------------+
```

---

## 6. 담당자 매핑

| 태스크 유형 | 담당 에이전트 |
|------------|--------------|
| 프로젝트 구조, 빌드 설정 | frontend-specialist |
| DB 스키마, 마이그레이션 | database-specialist |
| API 엔드포인트, 비즈니스 로직 | backend-specialist |
| UI 컴포넌트, 상태관리 | frontend-specialist |
| 테스트 작성, 품질 검증 | test-specialist |

---

## 7. 오케스트레이터 → 서브에이전트 호출 형식

오케스트레이터가 서브에이전트를 호출할 때 다음 정보를 전달합니다:

```markdown
## 태스크 정보
- Phase: {N}
- 태스크 ID: {TN.X}
- 담당: {specialist-type}

## Git Worktree (Phase 1+ 시)
- 브랜치: phase/{N}-{feature}
- 경로: ../project-phase{N}-{feature}

## TDD 요구사항
- 테스트 파일: {테스트 경로}
- 구현 파일: {구현 경로}
- 테스트 명령어: {pytest/vitest 명령어}

## 작업 내용
{상세 작업 지시}

## 완료 조건
- [ ] {조건들}
```

서브에이전트는 이 정보를 받아 자동으로:
1. Git Worktree 생성 (Phase 1+)
2. 테스트 먼저 작성 (RED)
3. 구현 (GREEN)
4. 리팩토링 (REFACTOR)
5. **자동 커밋 및 병합** (아래 규칙 참조)

---

## 8. 태스크 완료 시 자동 커밋 & 병합 규칙 (필수!)

**Phase 1+ 태스크 완료 시, 커밋과 병합을 한글로 자동 수행합니다.**

### 자동 실행 워크플로우

```
태스크 완료 (테스트 통과)
    ↓
자동 커밋 (한글 메시지)
    ↓
main 브랜치로 자동 병합
    ↓
worktree 자동 정리
    ↓
사용자에게 완료 보고
```

### 한글 커밋 메시지 형식

```bash
# 커밋 메시지 형식
git commit -m "$(cat <<'EOF'
{타입}: {태스크 설명}

- {변경 사항 1}
- {변경 사항 2}

태스크: {Phase N, TN.X}
EOF
)"
```

### 커밋 타입 (한글)

| 타입 | 설명 | 예시 |
|------|------|------|
| `기능` | 새로운 기능 추가 | `기능: 사용자 인증 API 구현` |
| `수정` | 버그 수정 | `수정: 로그인 토큰 만료 오류 해결` |
| `리팩토링` | 코드 개선 (기능 변경 없음) | `리팩토링: 인증 서비스 분리` |
| `테스트` | 테스트 추가/수정 | `테스트: 인증 API 단위 테스트 추가` |
| `문서` | 문서 수정 | `문서: API 스펙 업데이트` |
| `설정` | 설정/빌드 변경 | `설정: Docker Compose 환경 추가` |
| `스타일` | 코드 포맷팅 | `스타일: ESLint 규칙 적용` |

### 자동 병합 스크립트

```bash
# 태스크 완료 후 자동 실행되는 명령어 (Phase 1+)

# 1. 변경사항 스테이징
git add -A

# 2. 한글 커밋 (예시: Phase 2, T2.1 상품 API 구현)
git commit -m "$(cat <<'EOF'
기능: 상품 CRUD API 구현

- 상품 목록 조회 엔드포인트 추가
- 상품 상세 조회 엔드포인트 추가
- 페이지네이션 적용
- 단위 테스트 작성 완료

태스크: Phase 2, T2.1
EOF
)"

# 3. main 브랜치로 이동 및 병합
cd "$(git worktree list | grep ' main ' | awk '{print $1}')" || cd ..
git checkout main
git merge phase/{N}-{feature} --no-ff -m "$(cat <<'EOF'
병합: Phase {N} - {기능명}

{Phase N, TN.X} 태스크 완료
EOF
)"

# 4. worktree 정리
git worktree remove ../project-phase{N}-{feature}
git branch -d phase/{N}-{feature}

# 5. 완료 메시지
echo "✅ 태스크 완료 및 main 브랜치 병합 완료!"
```

### Phase 1+ 태스크 템플릿 (자동 병합 포함)

```markdown
### [] Phase N, TN.X: {태스크명} RED→GREEN

**담당**: {specialist-type}

**Git Worktree 설정**:
```bash
# Worktree 생성
git worktree add ../project-phase{N}-{feature} -b phase/{N}-{feature}
cd ../project-phase{N}-{feature}
```

**TDD 사이클**:
1. **RED**: 테스트 작성 (실패 확인)
2. **GREEN**: 최소 구현 (테스트 통과)
3. **REFACTOR**: 리팩토링

**완료 시 자동 실행**:
```bash
# 1. 커밋 (한글)
git add -A && git commit -m "$(cat <<'EOF'
기능: {태스크 설명}

- {변경사항}

태스크: Phase {N}, T{N}.{X}
EOF
)"

# 2. main 브랜치 병합
git checkout main && git merge phase/{N}-{feature} --no-ff -m "병합: Phase {N} - {기능명}"

# 3. 정리
git worktree remove ../project-phase{N}-{feature} && git branch -d phase/{N}-{feature}
```

**인수 조건**:
- [ ] 모든 테스트 통과
- [ ] main 브랜치 병합 완료
- [ ] worktree 정리 완료
```

### 사용자 개입 불필요

> **중요**: 태스크가 성공적으로 완료되면 (모든 테스트 통과) 사용자 확인 없이 자동으로 커밋, 병합, 정리가 수행됩니다.
>
> 실패 시에만 사용자에게 보고하고 대기합니다.
