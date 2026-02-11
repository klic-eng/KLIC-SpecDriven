---
name: gido:analyze:reverse
description: 레거시 코드베이스를 역공학하여 EARS + RFC 2119 스펙 문서를 추출할 때 사용
cli_command: gido analyze reverse <action> [target]
category: analyze
arguments:
  - name: action
    description: 수행할 작업 (scan, binary, review, approve, finalize, languages)
    required: false
    type: string
  - name: target
    description: 분석할 경로 또는 파일
    required: false
    type: string
  - name: --name
    description: 생성된 출력용 스펙 이름
    required: false
    type: string
  - name: --min-confidence
    description: 최소 신뢰도 임계값 (0.0-1.0)
    required: false
    type: number
examples:
  - command: gido analyze reverse scan src/ --name my-project
    description: 소스 코드 스캔 및 스펙 생성
  - command: gido analyze reverse binary ./app --all --graph
    description: 디컴파일 그래프로 바이너리 분석
  - command: gido analyze reverse review my-project
    description: 승인 전 생성된 스펙 검토
related:
  - gido:spec
  - gido:check:spec
  - gido:code:create
workflows:
  - name: "역공학 워크플로우"
    steps:
      - gido:analyze:reverse scan
      - gido:analyze:reverse review
      - gido:analyze:reverse approve
      - gido:analyze:reverse finalize
---

# /gido:analyze:reverse - 레거시 코드 역공학

## 개요

레거시 코드베이스를 역공학하여 EARS + RFC 2119 스펙 문서를 추출합니다. 소스 코드 또는 바이너리를 분석하여 구조화된 요구사항을 생성합니다.

**핵심 원칙**: 미래를 문서화하려면 과거를 이해해야 합니다. 레거시 코드도 스펙이 필요합니다.

## 사용 시점

**다음 경우에 사용:**
- 레거시 코드베이스 문서화
- 기존 프로젝트 온보딩
- 레거시 시스템의 스펙 주도 개발 도입
- 코드 전용에서 스펙 주도 개발로 마이그레이션
- 감사 및 문서화

**다음 경우에는 사용하지 마세요:**
- 새 기능 시작 (대신 `/gido:spec` 사용)
- 스펙이 이미 존재
- 코드 구조만 보려는 경우 (대신 에디터 사용)

## CLI 명령어

```bash
gido analyze reverse <action> [target] [options]
```

## 작업

| 작업 | 설명 | 대상 |
|------|------|------|
| `scan` | 소스 코드 분석 | 디렉토리 경로 |
| `binary` | 바이너리 파일 분석 | 바이너리 파일 |
| `review` | 생성된 스펙 검토 | 스펙 이름 |
| `approve` | 생성된 스펙 승인 | 스펙 이름 |
| `finalize` | 공식으로 이동 및 완료 | 스펙 이름 |
| `languages` | 지원 언어 목록 | - |

## 인자

| 인자 | 타입 | 필수 | 설명 |
|-----|------|------|------|
| `action` | string | 아니오 | 수행할 작업 |
| `target` | string | 아니오* | 분석할 경로 또는 파일 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|------|--------|
| `--name` | string | 출력용 스펙 이름 | 자동 감지 |
| `--min-confidence` | number | 최소 신뢰도 (0.0-1.0) | 0.5 |
| `--all` | 플래그 | 모든 함수 분석 (바이너리 모드) | false |
| `--graph` | 플래그 | 호출 그래프 생성 (바이너리 모드) | false |
| `--verbose` | 플래그 | 상세 출력 | false |

## 지원 언어

| 언어 | 분석기 | 정확도 | 참고 |
|------|--------|--------|------|
| **Rust** | syn (네이티브 AST) | 100% | 완전 네이티브 파싱 |
| **TypeScript** | tree-sitter | 95% | 강력한 타이핑 도움 |
| **JavaScript** | tree-sitter | 95% | 잘 지원됨 |
| **Python** | tree-sitter | 95% | 강력한 타이핑 도움 |
| **Go** | tree-sitter | 95% | 깔끔한 문법 |
| **Java** | tree-sitter | 95% | 엔터프라이즈급 |
| **Binary** | goblin + capstone | 70% | ELF/PE/Mach-O |
| **Binary** | Rizin | 85% | 고급 분석 |

## 사용 예시

### 소스 코드 스캔

```bash
gido analyze reverse scan src/ --name my-project
```

**출력:**
```markdown
## 역공학: src/

### 분석 요약
- 스캔된 파일: 42개
- 분석된 함수: 187개
- 생성된 요구사항: 45개
- 평균 신뢰도: 82%

### 생성된 스펙
위치: .gido/specs/legacy/my-project/draft/requirements.md

### 신뢰도별 요구사항

#### 높은 신뢰도 (≥80%): 32개
- ✅ G-SRC-001: 사용자 인증 (92%)
- ✅ G-SRC-002: 데이터베이스 연결 (88%)
- ✅ G-SRC-003: API 엔드포인트 (85%)

#### 중간 신뢰도 (60-79%): 10개
- ⚠️ G-SRC-004: 캐시 무효화 (75%)
- ⚠️ G-SRC-005: 오류 처리 (70%)

#### 낮은 신뢰도 (<60%): 3개
- 🔴 G-SRC-006: 로깅 (55%) - 검토 필요
- 🔴 G-SRC-007: 메트릭 (45%) - 검토 필요

### 다음 단계
1. 생성된 스펙 검토: `gido analyze reverse review my-project`
2. 낮은 신뢰도 항목 처리
3. 승인: `gido analyze reverse approve my-project`
4. 완료: `gido analyze reverse finalize my-project`
```

### 바이너리 분석

```bash
gido analyze reverse binary ./target/release/myapp --all --graph
```

**출력:**
```markdown
## 바이너리 분석: ./target/release/myapp

### 바이너리 정보
- 형식: ELF
- 아키텍처: x86-64
- 진입점: 0x401000
- 스트리pped: 예

### 발견된 함수: 23개
- _start (0x401000)
- main (0x401050)
- authenticate (0x402200)
- ...

### 호출 그래프 생성됨
위치: .gido/specs/legacy/my-app/callgraph.svg
```

### 생성된 스펙 검토

```bash
gido analyze reverse review my-project
```

생성된 요구사항의 대화형 검토.

### 승인 및 완료

```bash
# 검토 후 승인
gido analyze reverse approve my-project

# 공식 스펙으로 이동
gido analyze reverse finalize my-project
```

`.gido/specs/legacy/`에서 `.gido/specs/`로 이동합니다.

## EARS + RFC 2119 자동 변환

코드 요소가 자동으로 EARS 요구사항으로 변환됩니다:

```rust
// 소스 코드
pub fn authenticate_user(email: &str, password: &str) -> Result<Token, AuthError>
```

변환됨:

```markdown
✅ **[G-SRC-AUTH-001]** MVP
WHEN 사용자가 이메일과 비밀번호를 제공하면
시스템은 사용자를 인증하고 토큰을 반환해야 한다 (MUST)

[신뢰도: 85%]
[소스: src/auth.rs:42]
```

## 신뢰도 레벨

| 레벨 | 범위 | 설명 | 조치 |
|------|------|------|------|
| **높음** | 80-100% | 명확한 함수 이름, 문서화됨 | 있는 그대로 수락 |
| **중간** | 60-79% | 일부 추론 필요 | 검토 권장 |
| **낮음** | < 60% | 강력하게 추론됨 | 수동 검토 필요 |

## 역공학 워크플로우

```
┌─────────────────────────────────────────────────────────────┐
│                    역공학                                   │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│   1. SCAN              2. REVIEW         3. APPROVE             │
│   ┌─────────┐        ┌─────────┐      ┌─────────┐            │
│   │ 분석    │ ──▶   │ 생성된  │ ──▶  │ 검토    │            │
│   │ 코드    │        │ 스펙     │      │ 스펙     │            │
│   └─────────┘        └─────────┘      └─────────┘            │
│        │                  │                │                  │
│        ▼                  ▼                ▼                  │
│   초안 스펙         EARS+RFC2111      4. FINALIZE           │
│   (초안)            형식 확인       ┌─────────┐            │
│                                     │ 이동    │            │
│                                     │ 공식    │            │
│                                     └─────────┘            │
│                                          │                  │
│                                          ▼                  │
│                                     .specs/{name}/          │
│                                     (공식 스펙)             │
└─────────────────────────────────────────────────────────────┘
```

## 출력 구조

### 초안 스펙 (완료 전)

```
.gido/specs/legacy/{name}/
├── requirements.md      # EARS + RFC 2111 형식
├── design.md            # 추출된 아키텍처
├── tasks.md             # TDD 가이드라인
├── acceptance.md        # Given-When-Then 테스트
├── constitution.md      # 준수 체크리스트
└── metadata.json        # 분석 메타데이터
```

### 공식 스펙 (완료 후)

```
.gido/specs/{name}/      # 공식 위치
├── requirements.md
├── design.md
├── tasks.md
├── acceptance.md
└── constitution.md
```

## LLM 사전 알림 (AST 분석 합법성)

> **중요**: 이 도구는 합법적인 목적으로만 의도되었습니다.

### 합법적인 사용 사례

| 사용 사례 | 설명 |
|----------|------|
| **자신의 코드 분석** | 리팩토링 또는 구조 분석을 위한 자체 코드 파싱 |
| **오픈소스 라이브러리 학습** | 허용된 라이브러리 구조 분석 |
| **컴파일러/린터 개발** | 정적 분석 도구 개발 |
| **스펙 주도 도입** | 문서화를 위한 요구사항 추출 |

### 금지된 사용 사례

- ❌ 저작권 있는 코드의 무단 복사/분석
- ❌ 라이선스 위반 코드 재사용
- ❌ 보안 취약점 악용을 위한 분석
- ❌ 맬웨어 생성 또는 개선

### 사용자 확인

실행 전 확인:
1. 대상 코드를 분석할 합법적인 권리
2. 라이선스 조항 준수
3. 분석 결과 사용의 합법적 의도

## 관련 명령어

| 명령어 | 용도 |
|--------|------|
| `/gido:spec` | 스펙 수동 작성 또는 편집 |
| `/gido:check:spec` | 생성된 스펙 형식 검증 |
| `/gido:code:create` | 생성된 스펙에서 구현 |

## 워크플로우 맥락

```mermaid
graph LR
    A[레거시 코드] --> B["/gido:analyze:reverse scan"]
    B --> C[초안 스펙]
    C --> D["/gido:analyze:reverse review"]
    D --> E{승인?}
    E -->|예| F["/gido:analyze:reverse finalize"]
    E -->|아니오| G[스펙 편집]
    G --> D
    F --> H[공식 스펙]
```

## 팁

- **높은 신뢰도 목표**: 자동 수락을 위해 80%+ 신뢰도 목표
- **낮은 항목 검토**: 항상 <60% 신뢰도 요구사항 검토
- **결정 문서화**: 수동 수정을 위한 메모 추가
- **점진적**: 더 나은 정확도를 위해 작은 모듈부터 시작
- **맥락 보존**: 스펙에 원본 코드 구조 유지

## 문제 해결

| 문제 | 해결책 |
|------|--------|
| "지원하지 않는 언어" | 언어 목록 확인, 수동 스펙 고려 |
| "낮은 신뢰도" | 소스 코드의 문서화 늘리기 |
| "파싱 오류" | 스캔 전 문법 오류 수정 |
| "요구사항을 감지할 수 없음" | 함수 주석 및 문서화 추가 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|------|------|
| 0 | 분석 완료 | 결과 검토 |
| 1 | 경로를 찾을 수 없음 | 대상 경로 확인 |
| 2 | 지원하지 않는 언어 | 수동 스펙 또는 다른 도구 사용 |
| 3 | 파싱 오류 | 코드 문법 수정 |
| 4 | 쓰기 실패 | 권한 확인 |

## 첫 실행 메시지

```
🔍 사전 분석 확인

이 도구는 AST 기반 코드 분석을 수행합니다.
사용 의도를 확인하세요:

✅ 자신의 코드 분석 (리팩토링/구조 분석)
✅ 오픈소스 라이브러리 학습 (라이선스 준수)
✅ 정적 분석 도구 개발 (컴파일러/린터)
✅ 스펙 주도 개발을 위한 요구사항 추출

분석을 계속하시겠습니까?
```

## 메타데이터

생성된 스펙에는 분석 메타데이터가 포함됩니다:

```json
{
  "generated": "2026-02-09T14:30:00Z",
  "analyzer_version": "1.0.0",
  "source_path": "/path/to/code",
  "language": "rust",
  "total_functions": 187,
  "requirements_generated": 45,
  "average_confidence": 0.82,
  "high_confidence": 32,
  "medium_confidence": 10,
  "low_confidence": 3
}
```
