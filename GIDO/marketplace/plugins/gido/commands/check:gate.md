---
name: gido:check:gate
description: 머지 전 코드가 모든 표준을 충족하는지 확인하는 CI/CD 품질 게이트 실행 시 사용
cli_command: gido check gate [options]
category: check
arguments:
  - name: --tier
    description: 대상 티어 (mvp, core, product, all)
    required: false
    type: string
  - name: --block
    description: 실패 시 즉시 종료 모드
    required: false
    type: boolean
  - name: --coverage
    description: 최소 커버리지 임계값 (기본값: 80)
    required: false
    type: number
  - name: --skip-tests
    description: 테스트 실행 건너뛰기 (커버리지만 확인)
    required: false
    type: boolean
examples:
  - command: gido check gate
    description: 모든 품질 게이트 실행
  - command: gido check gate --tier mvp --block
    description: MVP 티어 실패 시 차단
  - command: gido check gate --coverage 90
    description: 90% 커버리지 요구
related:
  - gido:check:quality
  - gido:check:compliance
  - gido:check:security
  - gido:verify
workflows:
  - name: "CI/CD 품질 게이트"
    steps:
      - gido:check:gate
      - (통과) → 빌드 및 배포
      - (실패) → 머지 차단
---

# /gido:check:gate - CI/CD 품질 게이트

## 개요

머지 전 코드가 모든 표준을 충족하는지 확인하는 CI/CD 품질 게이트를 실행합니다. 자동화된 파이프라인을 위한 통과/실패 결과를 제공합니다.

**핵심 원칙**: 모든 게이트 통과 없이 머지하지 마세요. 품질 게이트가 프로덕션을 보호합니다.

## 사용 시점

**다음 경우에 사용:**
- CI/CD 파이프라인 (프리머지)
- 풀 리퀘스트 생성 전
- 자동화된 품질 강제
- 릴리스 차단
- 배포 전 검증

**다음 경우에 사용하지 마세요:**
- 개발 반복 (대신 개별 검사 사용)
- 로컬 디버깅 (특정 검사 실행)
- 결과만 보기 (`--block` false 사용)

## CLI 명령어

```bash
gido check gate [options]
```

## 인자

위치 인자 없음. 모든 옵션은 플래그입니다.

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--tier` | string | 대상 티어 (mvp, core, product, all) | all |
| `--block` | flag | 실패 시 즉시 종료 모드 (실패 시 종료 코드 1) | false |
| `--coverage` | number | 최소 커버리지 임계값 (0-100) | 80 |
| `--skip-tests` | flag | 테스트 실행 건너뛰기, 커버리지만 확인 | false |

## 품질 게이트

### 핵심 게이트 (모든 티어)

| 게이트 | 메트릭 | 임계값 | MVP | Core | Product |
|------|--------|-----------|-----|------|---------|
| **커버리지** | 테스트 커버리지 | ≥ 80% | ✓ | ✓ | ✓ |
| **복잡도** | 순환 복잡도 | < 10 | ✓ | ✓ | ✓ |
| **스펙 준수** | 스펙 내 기능 | 100% | ✓ | ✓ | ✓ |
| **TDD** | 테스트 우선 | 예 | ✓ | ✓ | ✓ |
| **보안** | OWASP Top 10 | 통과 | ✓ | ✓ | ✓ |
| **시크릿** | 하드코딩된 시크릿 | 0 | ✓ | ✓ | ✓ |
| **빌드** | 빌드 성공 | 통과 | ✓ | ✓ | ✓ |
| **린트** | 린터 통과 | 통과 | ✓ | ✓ | ✓ |

### 추가 게이트 (상위 티어)

| 게이트 | 메트릭 | 임계값 | Core | Product |
|------|--------|-----------|------|---------|
| **성능** | 응답 시간 | < 200ms | ✓ | ✓ |
| **접근성** | WCAG 레벨 | AA | ✓ | ✓ |
| **문서화** | API 문서 | 완료 | | ✓ |
| **E2E 테스트** | 중요 경로 | 통과 | ✓ | ✓ |

## 사용 예시

### 전체 게이트 검사

```bash
gido check gate
```

**출력:**
```markdown
## 품질 게이트 결과

### 핵심 게이트
| 게이트 | 상태 | 메트릭 | 임계값 | 실제 |
|------|--------|--------|-----------|--------|
| 커버리지 | ✅ 통과 | 85% | ≥ 80% | 85% |
| 복잡도 | ✅ 통과 | 7.2 | < 10 | 7.2 |
| 스펙 준수 | ✅ 통과 | 100% | 100% | 100% |
| TDD | ✅ 통과 | 예 | 예 | 예 |
| 보안 | ✅ 통과 | 0 이슈 | 0 | 0 |
| 시크릿 | ✅ 통과 | 0 발견 | 0 | 0 |
| 빌드 | ✅ 통과 | 성공 | 성공 | 성공 |
| 린트 | ✅ 통과 | 0 경고 | 0 | 2 |

### 전체 결과: ✅ 모든 게이트 통과
```

### MVP 티어 실패 시 차단

```bash
gido check gate --tier mvp --block
```

MVP 요구사항만 확인합니다. 실패 시 종료 코드 1로 종료합니다 (CI/CD 차단).

### 사용자 정의 커버리지 임계값

```bash
gido check gate --coverage 90
```

기본값 80% 대신 90% 테스트 커버리지를 요구합니다.

### 테스트 건너뛰기 (커버리지만)

```bash
gido check gate --skip-tests
```

테스트를 실행하지 않고 기존 커버리지 보고서를 확인합니다.

## 게이트 실행 순서

```
1. 빌드 게이트
   ↓ (통과)
2. 테스트 게이트 (커버리지)
   ↓ (통과)
3. 린트 게이트
   ↓ (통과)
4. 복잡도 게이트
   ↓ (통과)
5. 스펙 준수 게이트
   ↓ (통과)
6. 보안 게이트
   ↓ (통과)
7. 시크릿 게이트
   ↓ (통과)
8. 모두 통과 → 종료 코드 0
```

## 종료 코드

| 코드 | 의미 | CI/CD 동작 |
|------|---------|--------------|
| 0 | 모든 게이트 통과 | 머지 계속 |
| 1 | 하나 이상 게이트 실패 | 머지 차단, 실패 표시 |
| 2 | 빌드 실패 | 파이프라인 중지 |
| 3 | 테스트 실패 | 파이프라인 중지 |
| 4 | 린트 실패 | 파이프라인 중지 |
| 5 | 커버리지 미달 | 파이프라인 중지 |
| 6 | 스펙 준수 실패 | 파이프라인 중지 |
| 7 | 보안 이슈 발견 | 파이프라인 중지 |
| 8 | 시크릿 감지됨 | 파이프라인 중지 |

## CI/CD 통합

### GitHub Actions

```yaml
# .github/workflows/quality-gate.yml
name: GIDO 품질 게이트
on: [pull_request]

jobs:
  quality-gate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: GIDO 설치
        run: cargo install gido

      - name: 품질 게이트 실행
        run: gido check gate --tier ${{ matrix.tier }} --block

    strategy:
      matrix:
        tier: [mvp]
```

### GitLab CI

```yaml
# .gitlab-ci.yml
quality-gate:
  stage: test
  script:
    - cargo install gido
    - gido check gate --tier mvp --block
  only:
    - merge_requests
```

### Jenkins

```groovy
// Jenkinsfile
pipeline {
    stages {
        stage('품질 게이트') {
            steps {
                sh 'cargo install gido'
                sh 'gido check gate --tier mvp --block'
            }
        }
    }
}
```

## 게이트 메트릭

### 티어별 커버리지 임계값

| 티어 | 최소 | 목표 | 우수 |
|------|---------|--------|------------|
| MVP | 80% | 85% | 90%+ |
| Core | 80% | 85% | 90%+ |
| Product | 80% | 90% | 95%+ |

### 복잡도 임계값

| 메트릭 | 양호 | 경고 | 위험 |
|--------|------|---------|----------|
| 순환 복잡도 | < 10 | 10-20 | > 20 |
| 중첩 깊이 | < 4 | 4-6 | > 6 |
| 함수 크기 | < 50 | 50-100 | > 100 |

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:check:quality` | 상세 품질 분석 |
| `/gido:check:compliance` | 헌법 준수 |
| `/gido:check:security` | 보안 취약점 스캔 |
| `/gido:verify` | 머지 전 전체 검증 |

## 워크플로우 맥락

```mermaid
graph LR
    A[코드 푸시] --> B[빌드 게이트]
    B -->|통과| C[테스트 게이트]
    B -->|실패| Z[파이프라인 차단]
    C -->|통과| D[린트 게이트]
    C -->|실패| Z
    D -->|통과| E[품질 게이트]
    D -->|실패| Z
    E -->|통과| F[보안 게이트]
    E -->|실패| Z
    F -->|통과| G[✅ 모두 통과]
    F -->|실패| Z
    G --> H[머지 허용]
```

## 팁

- **--block 사용**: CI/CD용 항상 실패 시 차단 모드 사용
- **MVP로 시작**: MVP 티어가 가장 빠르고 중요한 이슈를 잡음
- **커버리지 모니터링**: 임계값 이상 유지
- **빠른 수정**: 게이트 실패는 진행을 차단함
- **사용자 정의 임계값**: 프로젝트 요구에 맞게 `--coverage` 조정

## 문제 해결

| 이슈 | 해결책 |
|-------|----------|
| "빌드 게이트 실패" | 먼저 빌드 오류 수정 |
| "커버리지 미달" | 커버리지 되지 않은 코드에 테스트 추가 |
| "린트 실패" | 린트 이슈 자동 수정 |
| "스펙 준수 실패" | 스펙 외 기능 제거 |
| "시크릿 감지됨" | 하드코딩된 시크릿 제거 |

## 게이트 구성

### 프로젝트 수준 구성 (`.gido/config/quality-gate.toml`)

```toml
[tier.mvp]
coverage_min = 80
complexity_max = 10
require_tdd = true
require_security = true

[tier.core]
coverage_min = 85
complexity_max = 10
require_performance = true
require_a11y = true

[tier.product]
coverage_min = 90
complexity_max = 8
require_docs = true
require_e2e = true
```

## 게이트 결과 해석

### ✅ 모든 게이트 통과

모든 메트릭이 임계값을 충족하거나 초과합니다. 머지해도 안전합니다.

### ⚠️ 경고와 통과

모든 게이트 통과했지만 일부 메트릭이 임계값에 근접합니다. 이들을 모니터링하세요.

### ❌ 게이트 실패

하나 이상의 게이트 실패. 출력을 검토하고 재시도 전 수정하세요.

## 점진적 롤아웃

### 1단계: MVP만 (1-2주차)

```yaml
quality-gate:
  tier: mvp
  gates:
    - build
    - test
    - lint
```

### 2단계: Core 추가 (3-4주차)

```yaml
quality-gate:
  tier: core
  gates:
    - build
    - test
    - lint
    - security
    - spec-compliance
```

### 3단계: 전체 롤아웃 (5주차 이후)

```yaml
quality-gate:
  tier: product
  gates:
    - all-core
    - performance
    - accessibility
    - documentation
```
