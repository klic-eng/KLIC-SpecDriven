---
name: 기도:검증
description: 스펙 요구사항, 테스트 및 품질 표준에 대한 구현 완전성을 검증할 때 사용
cli_command: gido verify [feature]
category: development
arguments:
  - name: feature
    description: 검증할 기능 이름
    required: false
    type: string
  - name: --quick
    description: 빠른 검증 (테스트만)
    required: false
    type: boolean
  - name: --all
    description: 모든 기능 검증
    required: false
    type: boolean
examples:
  - command: gido verify user-auth
    description: user-auth 구현 검증
  - command: gido verify --quick
    description: 빠른 테스트 전용 검증
related:
  - gido:code:create
  - gido:code:review
  - gido:check:quality
  - gido:analyze:gap
workflows:
  - name: "검증 워크플로우"
    steps:
      - gido:code:create
      - gido:code:review
      - gido:verify
---

# /gido:verify - 구현 검증

## 개요

구현이 완전되고, 테스트되었으며, 병합 준비가 되었는지 검증합니다. 스펙 준수, 테스트 커버리지 및 품질 표준의 포괄적인 확인.

**핵심 원칙**: 검증 없이 병합하지 마십시오.

## 사용 시점

**다음 경우에 사용:**
- 기능 구현 완료 시
- Pull Request 생성 전
- 병합 전 최종 확인
- CI/CD 파이프라인에서 품질 게이트로

**다음 경우에는 사용하지 않음:**
- 단순히 테스트 실행 (직접 테스트 러너 사용)
- 초기 개발 반복 (대신 `/gido:tdd` 사용)
- 코드 검토 (먼저 `/gido:code:review` 사용)

## CLI 명령어

```bash
gido verify [feature] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `feature` | string | 아니오 | 검증할 기능 이름 (생략 시 모두 검증) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--quick` | flag | 빠른 검증 (테스트만) | false |
| `--all` | flag | 모든 구현된 기능 검증 | false |

## 검증 체크리스트

### 1. 테스트 검증

```bash
# 패키지 관리자 자동 감지 및 테스트 실행
# 지원: cargo, npm, pnpm, yarn, bun, pytest
```

| 확인 | 기준 | 상태 |
|-------|----------|--------|
| 모든 테스트 통과 | 100% 통과율 | ⬜ |
| 커버리지 임계값 | ≥ 80% 커버리지 | ⬜ |
| 테스트 스펙 매핑 | 모든 요구사항에 테스트 있음 | ⬜ |
| 테스트 격리 | 테스트 간 상호 의존성 없음 | ⬜ |

### 2. 스펙 준수

| 확인 | 기준 | 상태 |
|-------|----------|--------|
| MUST 요구사항 | 100% 구현됨 | ⬜ |
| SHOULD 요구사항 | 문서화됨 (구현됨 또는 연기됨) | ⬜ |
| 추가 기능 | 0 또는 문서화됨 | ⬜ |
| 요구사항 매핑 | 코드 → 요구사항 추적 가능 | ⬜ |

### 3. 품질 표준

| 확인 | 기준 | 상태 |
|-------|----------|--------|
| 빌드 성공 | `cargo build` / `npm run build` 통과 | ⬜ |
| 린터 통과 | `clippy` / `eslint` 통과 | ⬜ |
| 타입 확인 | `tsc` / `rust-analyzer` 통과 | ⬜ |
| console.log 없음 | 소스에 `console.log` 0개 | ⬜ |
| 함수 크기 | 모든 함수 < 50줄 | ⬜ |
| 파일 크기 | 모든 파일 < 800줄 | ⬜ |

### 4. 헌법 규칙

| 규칙 | 심각도 | 확인 | 상태 |
|------|----------|-------|--------|
| **K-TDD-001** | CRITICAL | 코드 전에 테스트 작성 | ⬜ |
| **K-TDD-002** | CRITICAL | 테스트 없이 병합 금지 | ⬜ |
| **K-SPEC-001** | CRITICAL | 스펙 기능만 구현 | ⬜ |
| **K-SEC-001** | CRITICAL | 하드코딩된 시크릿 없음 | ⬜ |

### 5. 보안 확인

| 확인 | 기준 | 상태 |
|-------|----------|--------|
| 시크릿 없음 | 하드코딩된 시크릿 0개 | ⬜ |
| 입력 검증 | 모든 사용자 입력 검증됨 | ⬜ |
| SQL 인젝션 | 매개변수화된 쿼리 사용 | ⬜ |
| XSS 방지 | 출력 정화됨 | ⬜ |

## 사용 예시

### 단일 기능 검증

```bash
gido verify user-auth
```

**출력:**
```markdown
## Verification: user-auth

### Test Verification
✅ Tests passing: 24/24 (100%)
✅ Coverage: 87%
✅ Requirements mapped: 8/8
✅ Test isolation: PASS

### Spec Compliance
✅ MUST requirements: 5/5 (100%)
✅ SHOULD requirements: 2/2 documented
✅ Extra features: 0
✅ Requirements mapped: Yes

### Quality Standards
✅ Build: PASS
✅ Linter: PASS (0 warnings)
✅ Type check: PASS
✅ No console.log: CONFIRMED

### Constitution
✅ K-TDD-001: Tests first
✅ K-TDD-002: Has tests
✅ K-SPEC-001: Spec-only features
✅ K-SEC-001: No secrets

### Security
✅ No hardcoded secrets
✅ Input validation: Present
✅ SQL injection: Protected
✅ XSS: Protected

### Overall: ✅ VERIFIED - Ready for merge
```

### 빠른 검증

```bash
gido verify --quick
```

테스트만 실행하고 품질 및 보안 확인은 건너뜁니다.

### 모든 기능 검증

```bash
gido verify --all
```

프로젝트의 모든 구현된 기능을 검증합니다.

## 검증 결과

### ✅ VERIFIED - 병합 준비 완료

모든 확인 통과:
- 테스트: 100% 통과, ≥80% 커버리지
- 스펙: 100% MUST 요구사항
- 품질: 모든 표준 충족
- 헌법: 모든 규칙 준수
- 보안: 문제 없음

**다음 단계:**
1. 변경사항 커밋
2. Pull Request 생성
3. main에 병합

### ⚠️ 경고와 함께 검증됨

모든 중요한 확인 통과하지만 경고 존재:
- 테스트 커버리지: 78% (80%에 근접)
- 1개 SHOULD 요구사항 연기됨
- 2개 MEDIUM 품질 문제

**필요한 조치:**
1. 경고 문서화
2. MEDIUM 문제에 대한 승인 받기
3. 주의하며 진행 가능

### ❌ 검증 실패 - 문제 발견

중요한 확인 실패:
- 테스트 실패 또는
- 커버리지 < 80% 또는
- 누락된 MUST 요구사항 또는
- 헌법 규칙 위반

**필요한 조치:**
1. 모든 CRITICAL 문제 수정
2. 검증 재실행
3. 병합 전 통과 필요

## 패키지 관리자 감지

자동으로 적절한 패키지 관리자를 감지하고 사용:

| 언어 | 감지 | 명령어 |
|----------|-----------|----------|
| Rust | `Cargo.toml` | `cargo build`, `cargo test`, `cargo clippy` |
| Node.js | `package.json` | `npm/pnpm/yarn/bun test`, `build`, `lint` |
| Python | `pytest.ini` 또는 `pyproject.toml` | `pytest`, `mypy` |

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:code:create` | 스펙에서 코드 생성 |
| `/gido:code:review` | 검증 전 코드 검토 |
| `/gido:check:quality` | 상세 품질 분석 |
| `/gido:check:security` | 보안 중심 검증 |
| `/gido:analyze:gap` | 스펙 대 코드 갭 분석 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A["/gido:code:create"] --> B["/gido:tdd"]
    B --> C["/gido:code:review"]
    C -->|✅| D["/gido:verify"]
    C -->|❌| B
    D -->|✅| E["Merge Ready"]
    D -->|❌| F["Fix Issues"]
```

## 팁

- **전체 검증 실행**: 속도를 위해 확인 건너뛰지 않기
- **즉시 문제 수정**: 기술 부채 누적하지 않기
- **경고 문서화**: 경고가 수락된 이유 기록 유지
- **CI/CD에서 사용**: `gido verify`를 품질 게이트에 추가
- **커밋 전 검증**: 검증되지 않은 코드 커밋하지 않기

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "Tests failing" | 실패한 테스트 수정, 커버리지 ≥80% 확인 |
| "Build failed" | 검증 전 빌드 오류 수정 |
| "No package manager found" | `Cargo.toml`, `package.json` 또는 `pyproject.toml` 존재 확인 |
| "Spec not found" | 먼저 `/gido:spec`으로 스펙 생성 |
| "Coverage too low" | 커버리지되지 않은 요구사항에 테스트 추가 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 모두 검증됨 | 병합 준비 |
| 1 | 테스트 실패 | 테스트 수정 |
| 2 | 커버리지 < 80% | 더 많은 테스트 추가 |
| 3 | 빌드 실패 | 빌드 수정 |
| 4 | 린터 실패 | 린트 문제 수정 |
| 5 | 스펙을 찾을 수 없음 | 먼저 스펙 생성 |
| 6 | 누락된 MUST 요구사항 | 요구사항 구현 |
| 7 | 헌법 위반 | 위반 수정 |
| 8 | 보안 문제 | 보안 문제 수정 |

## 품질 표준 참조

### 코드 스타일

- **함수 크기**: < 50줄
- **파일 크기**: < 800줄
- **중첩 깊이**: < 4레벨
- **이름 길이**: < 30자
- **복잡도**: < 10

### 오류 처리

- 모든 `Result`/`Option` 적절히 처리됨
- 확인 없이 `unwrap()` 없음
- 모든 오류가 올바르게 전파됨
- 사용자 친화적 오류 메시지

### 문서화

- 모든 공개 함수가 문서화됨
- 복잡한 알고리즘에 주석 있음
- 동작이 변경되면 README 업데이트
