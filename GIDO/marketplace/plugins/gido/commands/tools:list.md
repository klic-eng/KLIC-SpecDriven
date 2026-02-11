---
name: 기도:도구:목록
description: 사용 가능한 GIDO 도구와 분석기를 나열할 때 사용
cli_command: gido tools list [options]
category: tools
arguments:
  - name: --category
    description: 카테고리로 필터링 (analyzer, builder, test, export)
    required: false
    type: string
  - name: --verbose
    description: 상세한 도구 정보 표시
    required: false
    type: boolean
examples:
  - command: gido tools list
    description: 모든 사용 가능한 도구 나열
  - command: gido tools list --category analyzer
    description: 코드 분석 도구 나열
related:
  - gido:util:list
  - gido:help
workflows:
  - name: "도구 발견 워크플로우"
    steps:
      - gido:tools:list
      - 도구 기능 검토
      - 워크플로우에서 도구 사용
---

# /gido:tools:list - 사용 가능한 도구

## 개요

분석기, 빌더, 테스트 러너, 내보내기 도구를 포함한 모든 사용 가능한 GIDO 도구를 나열합니다. 도구 상태, 기능, 버전 정보를 표시합니다.

**핵심 원칙**: 도구를 알세요. 사용 가능한 기능을 이해하면 더 나은 워크플로우 설계가 가능합니다.

## 사용 시기

**다음 경우에 사용:**
- 사용 가능한 도구 발견
- 도구 설치 상태 확인
- 도구 기능 이해
- 워크플로우 계획
- 도구 문제 해결

**다음 경우에 사용하지 마세요:**
- 특정 도구 실행 (대신 도구를 직접 사용)
- 스펙 나열 (대신 `gido util list specs` 사용)

## CLI 명령어

```bash
gido tools list [options]
```

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--category` | string | 필터: analyzer, builder, test, export | 전체 |
| `--verbose` | flag | 상세 도구 정보 | false |
| `--format` | string | 출력: text, json, markdown | text |

## 도구 카테고리

### 1. 분석기

코드 분석 및 구문 분석 도구:

```bash
gido tools list --category analyzer
```

**출력:**
```markdown
## 코드 분석기

| 도구 | 언어 | 상태 | 버전 | 목적 |
|------|----------|--------|---------|---------|
| tree-sitter | 다중 | ✅ 설치됨 | 0.20.0 | AST 구문 분석 |
| syn | Rust | ✅ 설치됨 | 2.0 | 네이티브 Rust AST |
| goblin | 바이너리 | ✅ 설치됨 | 0.7 | 바이너리 분석 |
| capstone | 바이너리 | ✅ 사용 가능 | 4.0 | 디스어셈블리 |
| Rizin | 바이너리 | ⚠️ 선택 사항 | 0.3 | 고급 바이너리 |

### 상세 (Verbose)
- **tree-sitter**: Python, TS, JS, Go, Java, Rust 지원
- **syn**: 네이티브 Rust 구문 분석, 100% 정확
- **goblin**: ELF/PE/Mach-O 바이너리 구문 분석
```

### 2. 빌더

빌드 및 컴파일 도구:

```bash
gido tools list --category builder
```

**출력:**
```markdown
## 빌드 도구

| 도구 | 언어 | 상태 | 목적 |
|------|----------|--------|---------|
| cargo | Rust | ✅ 사용 가능 | Rust 빌드 도구 |
| npm | Node | ✅ 사용 가능 | Node.js 빌드 |
| pytest | Python | ✅ 사용 가능 | Python 테스트 러너 |
| wasm-pack | Rust | ✅ 사용 가능 | WebAssembly 빌드 |
```

### 3. 테스트 도구

테스트 및 검증 도구:

```bash
gido tools list --category test
```

**출력:**
```markdown
## 테스트 도구

| 도구 | 언어 | 상태 | 목적 |
|------|----------|--------|---------|
| cargo-test | Rust | ✅ 사용 가능 | Rust 테스트 |
| pytest | Python | ✅ 사용 가능 | Python 테스트 |
| jest | JS/TS | ✅ 사용 가능 | JS/TS 테스트 |
| playwright | E2E | ✅ 사용 가능 | E2E 테스트 |
```

### 4. 내보내기 도구

문서화 및 내보내기 도구:

```bash
gido tools list --category export
```

**출력:**
```markdown
## 내보내기 도구

| 도구 | 형식 | 상태 | 목적 |
|------|--------|--------|---------|
| pandoc | 전체 | ✅ 사용 가능 | 문서 변환 |
| wkhtmltopdf | HTML/PDF | ⚠️ 선택 사항 | PDF 생성 |
| chromium | HTML/PDF | ✅ 사용 가능 | 헤드리스 PDF |
```

## 상세 정보

### 상세 모드

```bash
gido tools list --verbose
```

**출력:**
```markdown
## GIDO 도구 - 상세

### tree-sitter (분석기)
- **버전**: 0.20.0
- **상태**: ✅ 설치됨
- **언어**: Python, TypeScript, JavaScript, Go, Java, Rust, C, C++
- **정확도**: 95%
- **사용 사례**: AST 구문 분석, 코드 분석, 구문 강조
- **위치**: /usr/lib/tree-sitter/

### syn (분석기)
- **버전**: 2.0.0
- **상태**: ✅ 설치됨 (Rust 네이티브)
- **언어**: Rust
- **정확도**: 100%
- **사용 사례**: 네이티브 Rust AST, proc-macro 구문 분석
- **크레이트**: syn (Rust 의존성)

### goblin (분석기)
- **버전**: 0.7.0
- **상태**: ✅ 설치됨
- **형식**: ELF, PE, Mach-O
- **사용 사례**: 바이너리 구문 분석, 리버스 엔지니어링
- **크레이트**: goblin (Rust 의존성)
```

## 도구 상태

| 상태 | 아이콘 | 설명 |
|--------|------|-------------|
| 설치됨 | ✅ | 도구 사용 가능 및 준비 완료 |
| 사용 가능 | 📦 | 요청 시 설치 가능 |
| 선택 사항 | ⚠️ | 선택적 향상 |
| 누락 | ❌ | 사용 불가 |

## 사용 예시

### 모든 도구 나열

```bash
gido tools list
```

카테고리별 모든 도구를 표시합니다.

### 분석기 찾기

```bash
gido tools list --category analyzer
```

코드 분석 도구를 표시합니다.

### 설치 확인

```bash
gido tools list --verbose | grep Rust
```

모든 Rust 관련 도구를 표시합니다.

### JSON 내보내기

```bash
gido tools list --format json
```

자동화를 위한 기계 판독 가능.

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:util:list` | 프로젝트 리소스 나열 |
| `/gido:help` | 명령어 도움말 |
| `/gido:analyze:reverse` | 분석기 사용 |

## 팁

- **사용 전 확인**: 워크플로우 전에 도구 가용성 확인
- **상세 정보**: 도구 정보에 `--verbose` 사용
- **카테고리 필터**: 특정 도구 타입에 집중
- **상태 확인**: 중요한 도구가 설치되어 있는지 확인
- **목록 내보내기**: 자동화에 `--format json` 사용

## 문제 해결

| 이슈 | 해결책 |
|-------|----------|
| "도구를 찾을 수 없음" | 도구 설치 또는 가용성 확인 |
| "버전 불일치" | 필수 버전으로 도구 업데이트 |
| "선택적 도구 누락" | 도구가 필요하지 않습니다 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 도구 나열됨 | 출력 검토 |
| 1 | 잘못된 카테고리 | 유효한 카테고리 사용 |
| 2 | 도구 검사 실패 | 누락된 도구 설치 |

## 도구 요구사항

### 최소 필수 도구

기본 GIDO 기능을 위해:
- tree-sitter (분석기)
- syn (Rust 분석기)
- cargo (Rust 빌드)

### 선택적 도구

고급 기능:
- Rizin (고급 바이너리 분석)
- pandoc (모든 내보내기 형식)
- wkhtmltopdf (PDF 내보내기)

## 도구 통합

도구는 GIDO 워크플로우에 통합됩니다:

```bash
# 코드 분석은 tree-sitter 사용
gido analyze reverse src/  # tree-sitter 사용

# Rust 분석은 syn 사용
gido analyze reverse src/  # Rust에 syn 사용

# 바이너리 분석은 goblin 사용
gido analyze reverse binary  # goblin 사용
```
