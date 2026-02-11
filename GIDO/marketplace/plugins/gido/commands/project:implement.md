---
name: gido:implement
description: TDD로 계획된 작업을 순차적으로 구현할 때 사용
cli_command: gido implement [feature] [options]
category: implementation
arguments:
  - name: feature
    description: 기능 이름 (예: draft-publish)
    required: false
    type: string
  - name: --task
    description: 특정 작업에서 시작 (예: 2.1)
    required: false
    type: string
  - name: --continue
    description: 이전 작업에서 계속
    required: false
    type: boolean
examples:
  - command: gido implement draft-publish
    description: 모든 작업을 순차적으로 구현
  - command: gido implement --task 2.1
    description: 특정 작업에서 시작
related:
  - gido:plan
  - gido:amen
  - gido:verify
  - gido:review
workflows:
  - name: "순차적 구현 워크플로우"
    steps:
      - gido plan <feature>
      - gido implement <feature>
      - 각 작업마다 진행률 검토
      - gido verify
      - gido review
---

# /gido:implement - 순차적 구현

## 개요

TDD 방법론을 사용하여 계획된 작업을 순차적으로 구현합니다. RED-GREEN-REFACTOR 사이클로 작업을 하나씩 실행하며 진행 상황을 업데이트합니다.

**핵심 원칙**: 체계적인 순차적 구현. 완전한 테스트 커버리지로 한 번에 하나의 작업.

## 사용 시기

**다음 경우에 사용:**
- `/gido:plan`에서 작업 목록을 따를 때
- 순차적, 제어된 구현을 선호할 때
- 계속하기 전에 각 작업을 검토하고 싶을 때
- 체크포인트가 있는 대화형 개발

**다음 경우에 사용하지 않음:**
- 완전한 자동화 원함 (대신 `gido auto` 사용)
- 구현 계획 중 (먼저 `/gido:plan` 사용)
- 빠른 탐색 필요 (대신 `/gido:amen` 사용)

## CLI 명령어

```bash
gido implement [feature] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `feature` | string | 아니오* | 기능 이름 (생략 시 현재 디렉토리 사용) |

*생략 시 현재 디렉토리에서 작업 파일 검색

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--task` | string | 특정 작업에서 시작 (예: 2.1) | 첫 대기 중 |
| `--continue` | flag | 마지막 체크포인트에서 계속 | false |
| `--list` | flag | 모든 작업 및 상태 나열 | false |
| `--skip-to` | string | 작업으로 건너뛰기 (중간 실행 안 함) | - |

## 작업 발견

```bash
# 다음 위치에서 작업 검색:
.gido/specs/{feature}/tasks.md
# 또는 현재 디렉토리:
./tasks.md
```

## 사용 예시

### 구현 시작

```bash
gido implement draft-publish
```

**출력:**
```markdown
✅ 순차적 구현 시작: draft-publish

### 작업 로딩
  파일: .gido/specs/draft-publish/tasks.md
  전체 작업: 7
  대기 중: 7
  완료됨: 0

### 현재 진행률

#### 완료됨
  (아직 없음)

#### 대기 중
  - [ ] 1.1 초안 데이터 모델
  - [ ] 1.2 초안 저장소
  - [ ] 2.1 초안 생성 API
  - [ ] 2.2 초안 업데이트 API
  - [ ] 2.3 초안 삭제 API
  - [ ] 3.1 초안 검증

### 작업 1.1 시작: 초안 데이터 모델

**요구사항**: DRAFT-001
WHEN 사용자가 초안 콘텐츠 생성
THE SYSTEM SHALL 버전과 함께 콘텐츠 저장 및 Draft ID 반환 (MUST)

### TDD 사이클

#### 1. RED: 실패하는 테스트 작성
  파일: src/content/draft.test.ts
  테스트: 'should create draft with ID'
  상태: ✅ 작성됨

#### 2. GREEN: 최소 코드 구현
  파일: src/content/draft.ts
  구현: ID 생성이 있는 Draft 모델
  상태: ✅ 구현됨

#### 3. REFACTOR: 코드 최적화
  변경사항: 검증 추출, 타입 안전성 추가
  상태: ✅ 리팩토링됨

### 작업 1.1 완료: ✅

**결과**:
  생성된 파일: 2
  테스트: 3 단언
  커버리지: 91%

### 다음 작업: 1.2 초안 저장소

계속하시겠습니까? [Y/n/q]
```

### 마지막 작업에서 계속

```bash
gido implement --continue
```

**출력:**
```markdown
✅ 구현 재개: draft-publish

### 체크포인트 상태
  마지막 완료: 작업 1.1
  현재: 작업 1.2
  진행률: 14% (1/7 작업)

### 현재 작업: 1.2 초안 저장소

**요구사항**: DRAFT-002
WHEN 초안이 저장됨
THE SYSTEM SHALL 타임스탬프와 함께 데이터베이스에 저장 (MUST)

### TDD 사이클

#### 1. RED: 실패하는 테스트 작성
  파일: src/content/storage.test.ts
  테스트: 'should persist draft to database'
  상태: ✅ 작성됨

#### 2. GREEN: 최소 코드 구현
  파일: src/content/storage.ts
  구현: 데이터베이스 저장소 레이어
  상태: ✅ 구현됨

#### 3. REFACTOR: 코드 최적화
  변경사항: 연결 풀링 추가, 오류 처리
  상태: ✅ 리팩토링됨

### 작업 1.2 완료: ✅

**결과**:
  생성된 파일: 2
  테스트: 4 단언
  커버리지: 88%

### 다음 작업: 2.1 초안 생성 API

계속하시겠습니까? [Y/n/q]
```

### 특정 작업에서 시작

```bash
gido implement draft-publish --task 2.1
```

**출력:**
```markdown
✅ 작업에서 시작: 2.1

### 작업 로딩
  파일: .gido/specs/draft-publish/tasks.md
  전체 작업: 7

### 작업 상태
  [✓] 1.1 초안 데이터 모델
  [✓] 1.2 초안 저장소
  [ ] 2.1 초안 생성 API ← 현재
  [ ] 2.2 초안 업데이트 API
  [ ] 2.3 초안 삭제 API
  [ ] 3.1 초안 검증

### 현재 작업: 2.1 초안 생성 API

**요구사항**: DRAFT-010
WHEN 클라이언트 POST /api/draft
THE SYSTEM SHALL 초안 생성 및 Draft ID 반환 (MUST)

### TDD 사이클

#### 1. RED: 실패하는 테스트 작성
  파일: src/api/draft.test.ts
  테스트: 'POST /api/draft should create draft'
  상태: ✅ 작성됨

#### 2. GREEN: 최소 코드 구현
  파일: src/api/handlers.ts
  구현: POST 엔드포인트 핸들러
  상태: ✅ 구현됨

#### 3. REFACTOR: 코드 최적화
  변경사항: 핸들러 추출, 미들웨어 추가
  상태: ✅ 리팩토링됨

### 작업 2.1 완료: ✅

**결과**:
  생성된 파일: 2
  테스트: 5 단언
  커버리지: 85%

### 다음 작업: 2.2 초안 업데이트 API

계속하시겠습니까? [Y/n/q]
```

### 모든 작업 나열

```bash
gido implement --list
```

**출력:**
```markdown
## 구현 상태: draft-publish

### 작업 개요
  전체: 7 작업
  완료됨: 3 (43%)
  대기 중: 4 (57%)

### 작업 목록

#### 1. 데이터 레이어 (2 작업)
  [✓] 1.1 초안 데이터 모델
    - 상태: 완료
    - 파일: 2
    - 테스트: 3 단언
    - 커버리지: 91%

  [✓] 1.2 초안 저장소
    - 상태: 완료
    - 파일: 2
    - 테스트: 4 단언
    - 커버리지: 88%

#### 2. API 레이어 (3 작업)
  [✓] 2.1 초안 생성 API
    - 상태: 완료
    - 파일: 2
    - 테스트: 5 단언
    - 커버리지: 85%

  [ ] 2.2 초안 업데이트 API
    - 상태: 대기 중
    - 요구사항: DRAFT-011

  [ ] 2.3 초안 삭제 API
    - 상태: 대기 중
    - 요구사항: DRAFT-012

#### 3. 검증 (1 작업)
  [ ] 3.1 초안 검증
    - 상태: 대기 중
    - 요구사항: DRAFT-020

### 다음 단계
  계속: gido implement --continue
  건너뛰기: gido implement --task 2.2
```

### 작업으로 건너뛰기

```bash
gido implement --skip-to 3.1
```

**출력:**
```markdown
⚠️  작업으로 건너뜀: 3.1

### 건너뛰는 작업:
  - 2.2 초안 업데이트 API (대기 상태 유지)
  - 2.3 초안 삭제 API (대기 상태 유지)

### 현재 작업: 3.1 초안 검증

**요구사항**: DRAFT-020
WHEN 초안이 저장됨
THE SYSTEM SHALL 필수 필드 검증 (MUST)

### TDD 사이클

#### 1. RED: 실패하는 테스트 작성
  파일: src/validators/draft.test.ts
  테스트: 'should validate required fields'
  상태: ✅ 작성됨

#### 2. GREEN: 최소 코드 구현
  파일: src/validators/draft.ts
  구현: 필수 필드 검증
  상태: ✅ 구현됨

#### 3. REFACTOR: 코드 최적화
  변경사항: 검증기 패턴 추출
  상태: ✅ 리팩토링됨

### 작업 3.1 완료: ✅

**결과**:
  생성된 파일: 2
  테스트: 4 단언
  커버리지: 89%

### 참고: 작업 2.2와 2.3은 대기 상태 유지
```

## TDD 사이클 상세

각 작업은 TDD 사이클을 따릅니다:

### RED 단계
```typescript
// 실패하는 테스트 작성
describe('Draft API', () => {
  it('should create draft and return ID', () => {
    const result = createDraft(content);
    expect(result.id).toBeDefined();
    expect(result.status).toBe('draft');
  });
});
```

### GREEN 단계
```typescript
// 통과를 위한 최소 구현
function createDraft(content: string): Draft {
  return {
    id: generateId(),
    status: 'draft',
    content,
    createdAt: new Date()
  };
}
```

### REFACTOR 단계
```typescript
// 최적화된 구현
interface DraftRepository {
  save(draft: Draft): Promise<Draft>;
  findById(id: string): Promise<Draft | null>;
}

class DraftServiceImpl implements DraftService {
  async createDraft(content: string): Promise<Draft> {
    const draft = new Draft(content);
    await this.repository.save(draft);
    return draft;
  }
}
```

## 진행률 추적

작업 진행률은 `tasks.md`에 추적됩니다:

```markdown
## 구현 작업

### 1. 데이터 레이어
- [x] 1.1 초안 데이터 모델
- [x] 1.2 초안 저장소

### 2. API 레이어
- [x] 2.1 초안 생성 API
- [ ] 2.2 초안 업데이트 API
- [ ] 2.3 초안 삭제 API

### 3. 검증
- [ ] 3.1 초안 검증
```

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:plan` | 작업 목록 생성 |
| `/gido:amen` | 완전 자동화 |
| `/gido:verify` | 구현 검증 |
| `/gido:review` | 코드 리뷰 |

## 다른 명령어와 비교

| 명령어 | 자동화 | 제어 | 사용 사례 |
|----------|-----------|---------|----------|
| `gido auto` | 전체 (6단계) | 없음 | 프로덕션 준비 기능 |
| `/gido:amen` | 전체 (TDD만) | 낮음 | 빠른 프로토타이핑 |
| `/gido:implement` | 순차적 (작업별) | 높음 | 체계적 개발 |
| 수동 | 없음 | 전체 | 탐색, 복잡한 로직 |

## 팁

- **`--list` 사용**: 시작 전 모든 작업 검토
- **특정 시작**: `--task`로 특정 작업에서 시작
- **체크포인트**: 각 작업은 자연스러운 체크포인트
- **계속**: 중단 후 `--continue` 사용
- **검토**: 계속하기 전 코드 검토

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "작업을 찾을 수 없음" | tasks.md 생성 또는 먼저 `/gido:plan` 실행 |
| "작업을 찾을 수 없음" | 유효한 작업 번호를 보려면 `--list` 사용 |
| "테스트 실패" | 계속하기 전 구현 수정 |
| "커버리지 낮음" | 완료 표시 전 더 많은 테스트 추가 |

## 종료 코드

| 코드 | 의미 | 동작 |
|------|---------|--------|
| 0 | 작업 완료 | 계속 또는 검토 |
| 1 | 작업을 찾을 수 없음 | 먼저 `/gido:plan` 실행 |
| 2 | 작업을 찾을 수 없음 | 작업 번호 확인 |
| 3 | 테스트 실패 | 구현 수정 |
| 4 | 사용자 취소 | 없음 |

## 작업 명명 규칙

작업은 계층적 번호를 사용합니다:

```
1. 데이터 레이어
  1.1 모델 정의
  1.2 저장소 구현

2. API 레이어
  2.1 생성 엔드포인트
  2.2 업데이트 엔드포인트
  2.3 삭제 엔드포인트

3. 검증
  3.1 입력 검증
  3.2 비즈니스 규칙
```

## 작업 파일 형식

`tasks.md` 형식:

```markdown
# 구현 작업

## 1. 데이터 레이어

### 1.1 초안 데이터 모델
**요구사항**: DRAFT-001
**상태**: 대기 중
**테스트**: 3 단언

### 1.2 초안 저장소
**요구사항**: DRAFT-002
**상태**: 대기 중
**테스트**: 4 단언

## 2. API 레이어

### 2.1 초안 생성 API
**요구사항**: DRAFT-010
**상태**: 대기 중
**테스트**: 5 단언
```

## 대화형 프롬프트

구현 중 다음 프롬프트가 표시됩니다:

```markdown
다음 작업으로 계속하시겠습니까? [Y/n/q]
  Y - 예, 다음 작업으로 계속
  n - 아니오, 여기서 중지
  q - 종료하고 진행률 저장

계속하기 전 코드 검토? [Y/n]
  Y - 코드 검토를 위해 편집기 열기
  n - 검토 없이 계속
```

## 통합 워크플로우

```bash
# 1. 작업 생성
/gido:plan draft-publish

# 2. 작업 검토
gido implement --list

# 3. 구현 시작
gido implement draft-publish

# 4. 각 작업 후 검토
# (코드, 테스트, 커버리지 검토)

# 5. 계속 또는 수정
gido implement --continue

# 6. 모든 작업 완료 시
/gido:verify draft-publish
/gido:review draft-publish
```

## 구현 재개

중단 후:

```bash
# 현재 상태 확인
gido implement --list

# 체크포인트에서 재개
gido implement --continue

# 또는 특정 작업으로 이동
gido implement --task 2.3
```
