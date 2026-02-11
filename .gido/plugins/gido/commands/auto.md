---
name: gido:auto
description: 스펙에서 구현까지 완전 자동화된 워크플로우를 실행할 때 사용
cli_command: gido auto <feature> [options]
category: automation
arguments:
  - name: feature
    description: 기능 이름 (예: category-tree)
    required: true
    type: string
  - name: --dry-run
    description: 실행하지 않고 계획만 미리보기
    required: false
    type: boolean
  - name: --confirm-each
    description: 각 단계마다 확인 요청
    required: false
    type: boolean
  - name: --continue
    description: 중단된 지점부터 계속 진행
    required: false
    type: boolean
examples:
  - command: gido auto category-tree
    description: 완전 자동화 구현 실행
  - command: gido auto category-tree --dry-run
    description: 실행 없이 계획 미리보기
related:
  - gido:plan
  - gido:amen
  - gido:verify
  - gido:review
workflows:
  - name: "완전 자동화 워크플로우"
    steps:
      - gido auto <feature> --dry-run
      - 계획 검토 및 승인
      - gido auto <feature>
      - 구현 및 테스트 결과 검토
---

# /gido:auto - 완전 자동화 실행

## 개요

스펙 검증부터 구현, 테스트, 코드 리뷰까지 전체 워크플로우를 실행합니다. 완전 자동화된 TDD 기반 개발을 제공합니다.

**핵심 원칙**: 전체 개발 수명 주기를 자동화합니다. 검증된 스펙부터 테스트되고 리뷰된 코드까지.

## 사용 시점

**다음 경우에 사용:**
- 잘 정의된 기능을 구현할 때
- 완전한 TDD 워크플로우를 실행할 때
- 검증된 스펙이 준비되었을 때
- 자동화된 테스트와 리뷰가 필요할 때

**다음 경우에 사용하지 마세요:**
- 구현 계획 수립 (대신 `/gido:plan` 사용)
- 수동 제어가 필요할 때 (대신 `/gido:amen` 사용)
- 스펙이 검증되지 않음 (먼저 `/gido:validate` 사용)
- 탐색적 개발 (대신 `/gido:implement` 사용)

## CLI 명령어

```bash
gido auto <feature> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `feature` | string | 예 | 스펙 디렉토리의 기능 이름 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--dry-run` | flag | 실행하지 않고 계획만 미리보기 | false |
| `--confirm-each` | flag | 각 단계마다 확인 요청 | false |
| `--continue` | flag | 마지막 체크포인트부터 재개 | false |
| `--skip-review` | flag | 코드 리뷰 단계 건너뛰기 | false |
| `--stop-on-error` | flag | 첫 번째 오류에서 중지 | true |

## 실행 흐름

```
1. 스펙 검증
   ↓ (유효한 경우)
2. 구현 계획 생성
   ↓ (계획 준비됨)
3. TDD 구현 (RED-GREEN-REFACTOR)
   ↓ (테스트 통과)
4. 구현 검증
   ↓ (검증됨)
5. 코드 리뷰
   ↓ (승인됨)
6. 완료 보고서
```

## 사용 예시

### 완전 자동화

```bash
gido auto category-tree
```

**출력:**
```markdown
✅ 완전 자동화 워크플로우 시작: category-tree

## 1단계: 스펙 검증

### 스펙 읽기
  파일: .gido/specs/category-tree/requirements.md
  요구사항: 8개
  제약조건: 3개

### EARS 형식 검증
  ✅ WHEN 패턴 감지됨
  ✅ THE SYSTEM SHALL 패턴 감지됨
  ✅ RFC 2119 키워드 올바르게 사용됨

### 검증 결과: ✅ 통과
  모든 요구사항이 EARS 형식을 따름
  구현 준비 완료

## 2단계: 구현 계획

### 계획 생성
  식별된 작업: 5개
  예상 복잡도: 중간
  예상 시간: 45분

### 계획 요약
  1. 카테고리 모델 생성 (15분)
  2. CRUD 작업 구현 (20분)
  3. 검증 레이어 추가 (10분)

### 계획 생성됨: ✅

## 3단계: TDD 구현

### 작업 1: 카테고리 모델 생성
  1.1 ✅ RED: 테스트 작성됨 (3개 단언)
  1.2 ✅ GREEN: 구현 완료
  1.3 ✅ REFACTOR: 코드 최적화

### 작업 2: CRUD 작업 구현
  2.1 ✅ RED: 테스트 작성됨 (8개 단언)
  2.2 ✅ GREEN: 구현 완료
  2.3 ✅ REFACTOR: 코드 최적화

### 작업 3: 검증 레이어 추가
  3.1 ✅ RED: 테스트 작성됨 (5개 단언)
  3.2 ✅ GREEN: 구현 완료
  3.3 ✅ REFACTOR: 코드 최적화

### 구현 완료: ✅
  생성된 파일: 6개
  작성된 테스트: 16개 단언
  통과한 테스트: 16/16 (100%)

## 4단계: 검증

### 스펙 준수 확인
  ✅ 모든 요구사항 구현됨
  ✅ 추가 기능 없음
  ✅ 헌법 준수

### 테스트 커버리지 확인
  커버리지: 87%
  임계값: 80%
  결과: ✅ 통과

### 검증 결과: ✅ 통과

## 5단계: 코드 리뷰

### 구현 리뷰
  코드 품질: 양호
  오류 처리: 포괄적
  문서화: 완료

### 헌법 준수 확인
  ✅ K-TDD-001: 테스트 먼저 작성됨
  ✅ K-SPEC-001: 스펙 기능만 구현됨
  ✅ K-SEC-001: 보안 이슈 없음

### 리뷰 결과: ✅ 승인됨

## 6단계: 완료 보고서

### 구현 요약
  기능: category-tree
  상태: ✅ 완료
  소요 시간: 42.3초
  생성된 파일: 6개
  테스트: 16개 단언
  커버리지: 87%

### 품질 메트릭
  - 모든 요구사항 구현됨: ✅
  - 테스트 커버리지 (87%): ✅
  - 헌법 준수: ✅
  - 코드 리뷰: ✅

### 변경된 파일
  src/models/category.rs (생성됨)
  src/models/category.test.rs (생성됨)
  src/services/category_service.rs (생성됨)
  src/handlers/category_handlers.rs (생성됨)
  src/validators/category_validator.rs (생성됨)
  docs/api/category.md (생성됨)

### 다음 단계
  ✅ PR 준비 완료
  ✅ 통합 준비 완료
  ✅ 모든 테스트 통과

### 🎉 완전 자동화 실행 완료!
```

### 드라이 런 (미리보기)

```bash
gido auto category-tree --dry-run
```

**출력:**
```markdown
⚠️  드라이 런 모드 - 변경사항 없음

## 실행 계획: category-tree

### 1단계: 스펙 검증
  파일: .gido/specs/category-tree/requirements.md
  예상 시간: 2초

### 2단계: 구현 계획
  작업: 5개
  예상 시간: 5초

### 3단계: TDD 구현
  예상 시간: 35초
  생성할 파일: 6개
  작성할 테스트: 16개 단언

### 4단계: 검증
  예상 시간: 8초

### 5단계: 코드 리뷰
  예상 시간: 12초

### 총 예상 시간: 62초

### 체크포인트
  1. 스펙 검증 후
  2. 구현 계획 후
  3. 각 작업 후
  4. 검증 후
  5. 코드 리뷰 후

### 실행하려면 --dry-run 없이 사용하세요
```

### 각 단계 확인

```bash
gido auto category-tree --confirm-each
```

**출력:**
```markdown
✅ 확인 기반 자동화 워크플로우 시작

## 체크포인트 1: 스펙 검증

### 스펙 검증 중: .gido/specs/category-tree/requirements.md
  요구사항: 8개
  EARS 형식: 유효함
  RFC 2119: 준수함

### 결과: ✅ 스펙이 유효함

### 구현 계획으로 진행하시겠습니까? [Y/n/q]
> Y

## 체크포인트 2: 구현 계획

### 생성된 계획
  작업: 5개
  예상 시간: 45분

### 계획 상세:
  1. 카테고리 모델 생성 (15분)
  2. CRUD 작업 구현 (20분)
  3. 검증 레이어 추가 (10분)

### TDD 구현으로 진행하시겠습니까? [Y/n/q]
> Y

## 체크포인트 3: 작업 1 완료

### 카테고리 모델 생성됨
  파일: 2개
  테스트: 3개 단언
  커버리지: 92%

### 다음 작업으로 계속하시겠습니까? [Y/n/q]
> Y

... (모든 단계 계속)
```

### 체크포인트에서 계속

```bash
gido auto category-tree --continue
```

**출력:**
```markdown
✅ 자동화 워크플로우 재개: category-tree

### 체크포인트 상태
  마지막 체크포인트: 3단계, 작업 2
  진행률: 40% 완료
  경과 시간: 18.5초

### 완료된 단계:
  ✅ 스펙 검증
  ✅ 구현 계획
  ✅ 작업 1: 카테고리 모델
  ✅ 작업 2.1: 테스트 작성됨
  ⏳ 작업 2.2: 구현 (재개 중)

### 작업 2.2에서 재개...
  [구현 계속]
```

## 사전 요구사항

`gido auto` 실행 전:

1. **유효한 스펙 필요**
   ```bash
   .gido/specs/{feature}/requirements.md 파일이 존재해야 함
   EARS + RFC 2119 형식을 따라야 함
   ```

2. **테스트 환경**
   ```bash
   테스트 프레임워크 구성됨
   커버리지 도구 사용 가능
   ```

3. **Git 상태**
   ```bash
   커밋되지 않은 변경 없음 (권장)
   깨끗한 작업 트리
   ```

## 중지 조건

다음 경우 워크플로우가 자동으로 중지됨:

| 조건 | 설명 | 조치 |
|-----------|-------------|--------|
| **스펙 검증 실패** | EARS 형식을 따르지 않음 | 스펙 수정 |
| **테스트 실패** | 커버리지 < 80% 또는 실패한 테스트 | 구현 수정 |
| **빌드 실패** | 컴파일 또는 타입 오류 | 코드 수정 |
| **헌법 위반** | 스펙 외 기능 | 추가 코드 제거 |
| **리뷰 실패** | 중요한 이슈 발견 | 수정 후 재제출 |

## 품질 게이트

각 단계는 진행 전 통과해야 함:

### 1단계: 스펙 검증
- EARS 형식 준수
- RFC 2119 키워드 사용
- 모호한 요구사항 없음

### 3단계: TDD 구현
- 모든 테스트 통과 (100%)
- 코드 커버리지 ≥ 80%
- 컴파일 오류 없음

### 4단계: 검증
- 모든 요구사항 구현됨
- 추가 기능 없음
- 헌법 준수

### 5단계: 코드 리뷰
- 중요한 이슈 없음
- 보안 취약점 없음
- 코드 품질 양호

## 출력 형식

### 성공 출력

```markdown
## 🎉 자동화 실행 완료

기능: {feature}
소요 시간: {time}
파일: {count}
테스트: {assertions}
커버리지: {percentage}

품질: ✅ 모든 검사 통과
상태: PR 준비 완료
```

### 실패 출력

```markdown
## ❌ 자동화 실행 실패

단계: {phase}
사유: {reason}

오류 세부정보:
{error_details}

수정 필요:
{fix_suggestions}

다음으로 재개: gido auto {feature} --continue
```

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:validate` | 스펙 먼저 검증 |
| `/gido:plan` | 구현 계획 생성 |
| `/gido:amen` | 수동 TDD 구현 |
| `/gido:verify` | 구현 검증 |
| `/gido:review` | 코드 리뷰 |

## 팁

- **드라이 런 먼저**: 미리보기를 위해 항상 `--dry-run` 사용
- **각 단계 확인**: 감독을 위해 `--confirm-each` 사용
- **Git 상태 확인**: 깨끗한 작업 트리 권장
- **재개 기능**: 중단된 경우 `--continue` 사용
- **출력 검토**: 이슈 확인을 위해 완전 보고서 검토

## 문제 해결

| 이슈 | 해결책 |
|-------|----------|
| "스펙을 찾을 수 없음" | `.gido/specs/{feature}/` 존재 확인 |
| "스펙 검증 실패" | EARS/RFC 2119 형식 수정 |
| "테스트 실패" | 테스트 환경 확인, 구현 수정 |
| "빌드 실패" | 컴파일 오류 수정 |
| "헌법 위반" | 스펙 외 기능 제거 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 실행 완료 | 출력 검토 |
| 1 | 스펙을 찾을 수 없음 | 기능 이름 확인 |
| 2 | 검증 실패 | 스펙 형식 수정 |
| 3 | 구현 실패 | 코드 수정 |
| 4 | 검증 실패 | 요구사항 확인 |
| 5 | 리뷰 실패 | 이슈 수정 |
| 130 | 사용자 취소 | 없음 |

## 고급 옵션

### 코드 리뷰 건너뛰기

```bash
gido auto feature --skip-review
```

빠른 반복에 유용하지만, 커밋 전 항상 리뷰하세요.

### 오류 시 계속

```bash
gido auto feature --no-stop-on-error
```

치명적이지 않은 오류를 계속 진행 (권장하지 않음).

### 사용자 정의 테스트 임계값

```bash
gido auto feature --coverage-threshold 90
```

기본값 80% 대신 90% 커버리지 요구.

## 통합 워크플로우

```bash
# 1. 스펙 생성
/gido:spec category-tree

# 2. 스펙 검증
/gido:validate category-tree

# 3. 자동화 미리보기
gido auto category-tree --dry-run

# 4. 자동화 실행
gido auto category-tree

# 5. 결과 검토
cat .gido/specs/category-tree/auto-report.md

# 6. PR 생성
git checkout -b feature/category-tree
git add .
git commit -m "feat: category tree (gido auto)"
git push origin feature/category-tree
gh pr create --title "feat: Category Tree"
```

## 체크포인트 복구

실행이 중단된 경우:

```bash
# 체크포인트 상태 확인
gido auto category-tree --status

# 체크포인트부터 재개
gido auto category-tree --continue

# 초기화하고 다시 시작
gido auto category-tree --reset
```
