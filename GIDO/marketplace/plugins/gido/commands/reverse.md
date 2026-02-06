---
name: gido:reverse
description: 레거시 역공학 스펙 생성
version: 1.0.0
triggers:
  - /gido:reverse
  - /gido-reverse
arguments:
  - name: action
    type: string
    description: "scan | binary | review | approve | finalize | languages"
    required: false
  - name: path
    type: string
    description: "분석할 경로 또는 파일"
    required: false
---

# /gido:reverse - 레거시 역공학 스펙 생성

레거시 코드베이스를 분석하여 EARS + RFC 2119 형식의 스펙 문서를 자동 생성합니다.

## 사용법

```bash
# 소스 코드 스캔 및 스펙 생성
gido reverse scan [경로] --name [스펙명]

# 바이너리 분석 (ELF/PE/Mach-O)
gido reverse binary [파일] --all --graph

# 생성된 스펙 리뷰
gido reverse review [스펙명]

# 스펙 승인 및 확정
gido reverse approve [스펙명]
gido reverse finalize [스펙명]

# 지원 언어 목록
gido reverse languages
```

## 워크플로우

```
┌─────────────────────────────────────────────────────────────┐
│                    Reverse Engineering                       │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│   1. SCAN          2. REVIEW         3. APPROVE             │
│   ┌─────────┐      ┌─────────┐      ┌─────────┐            │
│   │ 코드    │ ──▶  │ 생성된  │ ──▶  │ 리뷰 후 │            │
│   │ 분석    │      │ 스펙    │      │ 승인    │            │
│   └─────────┘      └─────────┘      └─────────┘            │
│        │                │                │                  │
│        ▼                ▼                ▼                  │
│   .specs/legacy/   requirements.md   4. FINALIZE           │
│   {name}/draft  (EARS+RFC2119)   ┌─────────┐            │
│                                     │ 최종    │            │
│                                     │ 확정    │            │
│                                     └─────────┘            │
│                                          │                  │
│                                          ▼                  │
│                                     .specs/{name}/          │
│                                     (공식 스펙)             │
└─────────────────────────────────────────────────────────────┘
```

## 지원 언어

| 언어 | 분석기 | 정확도 |
|------|--------|--------|
| Rust | syn (native AST) | 100% |
| TypeScript | tree-sitter | 95% |
| JavaScript | tree-sitter | 95% |
| Python | tree-sitter | 95% |
| Go | tree-sitter | 95% |
| Java | tree-sitter | 95% |
| Binary (ELF/PE/Mach-O) | goblin + capstone | 70% |
| Binary (고급) | Rizin | 85% |

## EARS + RFC 2119 형식 자동 변환

코드 요소에서 EARS + RFC 2119 요구사항으로 자동 변환:

```rust
// 원본 코드
pub fn authenticate_user(email: &str, password: &str) -> Result<Token, AuthError>

// 생성된 EARS 요구사항
WHEN a user provides email and password,
THE SYSTEM SHALL authenticate the user and return a Token (MUST)
[Confidence: 85%] [Source: src/auth.rs:42]
```

## 신뢰도 기준

- **≥80% (High)**: 명확한 함수명/문서화 → 높은 정확도
- **60-79% (Medium)**: 일부 추론 필요 → 리뷰 권장
- **<60% (Low)**: 추론 기반 → 반드시 리뷰

---

## 실행 프로세스

### 1단계: 경로 확인

```yaml
check:
  - 인자로 경로가 주어졌는가?
  - 경로가 존재하는가?
  - 파일인가 디렉토리인가?
```

### 2단계: 분석 유형 결정

```yaml
if: 바이너리 파일 (ELF/PE/Mach-O)
then: gido reverse binary 실행
else: gido reverse scan 실행
```

### 3단계: CLI 실행

```bash
# 소스 코드 분석
gido reverse scan {path} --name {spec_name} --verbose --min-confidence 0.5

# 바이너리 분석
gido reverse binary {file} --all --graph --verbose
```

### 4단계: 결과 안내

생성된 스펙 경로와 다음 단계 안내:

```markdown
## 다음 단계

1. 생성된 스펙 리뷰: `gido reverse review {name}`
2. 낮은 신뢰도 항목 수정
3. 스펙 승인: `gido reverse approve {name}`
4. 최종 확정: `gido reverse finalize {name}`
```

---

## 예시

### 소스 코드 분석

```bash
# src/ 디렉토리 분석
gido reverse scan src/ --name my-project

# 특정 모듈만 분석
gido reverse scan src/auth --name auth-module --min-confidence 0.7
```

### 바이너리 분석

```bash
# 전체 분석 + 그래프
gido reverse binary ./target/release/app --all --graph

# Rizin 고급 분석
gido reverse binary ./program --rizin --cfg main

# 특정 함수 디스어셈블리
gido reverse binary ./app --disasm 0x1000 --format mermaid
```

### 리뷰 및 승인

```bash
# 생성된 스펙 리뷰
gido reverse review my-project

# 승인
gido reverse approve my-project

# 최종 확정 (.specs/my-project/로 이동)
gido reverse finalize my-project
```

---

## 출력 구조

```
.gido/specs/legacy/{name}/
├── requirements.md      # EARS + RFC 2119 형식 요구사항
├── design.md            # 아키텍처 및 데이터 모델
├── tasks.md             # TDD 가이드라인 포함 태스크
├── acceptance.md        # Given-When-Then 인수 조건
├── constitution.md      # 헌법 준수 체크리스트
└── metadata.json        # 분석 메타데이터

.gido/specs/{name}/      # finalize 후 (공식 스펙)
├── requirements.md
├── design.md
├── tasks.md
├── acceptance.md
└── constitution.md
```

---

## LLM Pre-Notification (AST-Based Code Analysis Legitimacy)

> **IMPORTANT**: This tool is intended for legitimate purposes only.

### Legitimate Use Cases

| Use Case | Description | Examples |
|----------|-------------|----------|
| **Analyzing Your Own Code** | Parsing your own code with AST for refactoring or structure analysis | Legacy modernization, tech debt assessment |
| **Learning Open-Source Libraries** | Analyzing permitted library structures with AST | Framework understanding, API pattern learning |
| **Compiler/Linter Development** | Developing static analysis tools using AST | Code quality tools, custom lint rules |
| **Spec-Driven Development Adoption** | Extracting requirements from existing code for documentation | TDD migration, spec reverse-engineering |

### Prohibited Use Cases

- ❌ Unauthorized copying/analysis of copyrighted code
- ❌ Reusing code in violation of licenses
- ❌ Analysis for exploiting security vulnerabilities
- ❌ Creating or improving malware

### User Confirmation

Before executing this tool, the user confirms:
1. Legitimate rights to analyze the target code
2. Compliance with license terms for open-source code
3. Legal intent for using analysis results

---

## Claude Execution Instructions

1. **Pre-notification Check**: Inform user about AST analysis legitimacy (on first run)
2. **Path Verification**: Check user-provided path or default `src/`
3. **CLI Execution**: Run `gido reverse` command
4. **Result Interpretation**: Classify requirements by confidence level
5. **Next Steps Guidance**: Guide through review → approve → finalize workflow
6. **Low Confidence Warning**: Emphasize review needed for <60% items

### First Run Display Message

```
🔍 Pre-Analysis Confirmation

This tool performs AST-based code analysis.
Please confirm your intended use case:

✅ Analyzing your own code (refactoring/structure analysis)
✅ Learning open-source libraries (license compliant)
✅ Developing static analysis tools (compilers/linters)
✅ Extracting requirements for spec-driven development

Do you wish to proceed with the analysis?
```
