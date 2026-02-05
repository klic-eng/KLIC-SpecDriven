# GIDO Quality System 설계 문서

> **작성일**: 2026-02-05
> **목표**: QualityGate 기능을 GIDO로 이식하여 spec → 스펙품질 → 코드구현 → 코드품질 전체 워크플로우 지원

---

## 1. 개요

### 1.1 목표

**전체 워크플로우 통합:**
```
스펙 작성 (requirements.md)
  ↓ 검증
스펙 품질 (EARS + RFC 2119, TRUST 점수)
  ↓ 구현
코드 구현 (gido amen 또는 수동)
  ↓ 매핑
스펙 ↔ 코드 추적성 (.gido/mappings/requirements.toml)
  ↓ 검증
코드 품질 (rust-code-analysis 기반 린트)
  ↓ 시각화
웹 대시보드 (통합 품질 현황)
```

### 1.2 핵심 요구사항

1. **Rust 단일 바이너리**: 외부 도구 설치 불필요
2. **스펙 ↔ 코드 매핑**: 요구사항과 구현 추적성 유지
3. **매핑 기반 품질 검사**: 스펙별 맞춤 린트 규칙 적용
4. **기존 GIDO 통합**: 웹 대시보드, LLM, Tree-sitter 활용

### 1.3 참고 프로젝트

- **mozilla/rust-code-analysis**: Tree-sitter 기반 메트릭 수집
- **QualityGate**: 322개 도구 지원 (Swift 기반, 참고만)
- **Trunk.io**: 플러그인 아키텍처 패턴 참고

---

## 2. 전체 아키텍처

### 2.1 시스템 구성

```
┌─────────────────────────────────────────────────┐
│ GIDO (Rust 단일 바이너리, ~50MB)                  │
├─────────────────────────────────────────────────┤
│ 기존 모듈                                         │
│  ├─ spec: 스펙 CRUD                              │
│  ├─ amen: 스펙→코드 TDD 생성                      │
│  ├─ reverse: 코드→스펙 추출                       │
│  ├─ gap: 스펙↔코드 갭 분석                        │
│  ├─ impact: 변경 영향 분석                        │
│  ├─ web: Axum 웹서버 + React SPA                 │
│  └─ llm: Claude/OpenAI/Gemini API               │
├─────────────────────────────────────────────────┤
│ 신규 모듈 (Quality System)                       │
│  ├─ quality-spec: 스펙 품질 검사 (기존 확장)      │
│  ├─ quality-code: 코드 품질 검사 (NEW)           │
│  ├─ map: 스펙↔코드 매핑 관리 (NEW)               │
│  └─ quality: 통합 품질 검사 (NEW)                │
├─────────────────────────────────────────────────┤
│ 공통 인프라                                       │
│  ├─ tree-sitter: Python, TS, JS, Go, Java, Rust │
│  ├─ rust-code-analysis: 메트릭 + AST            │
│  └─ 린트 규칙 엔진 (Rust 코드)                    │
└─────────────────────────────────────────────────┘
```

### 2.2 데이터 흐름

```mermaid
graph LR
    A[requirements.md] -->|gido quality-spec| B[스펙 품질 점수]
    A -->|gido amen| C[코드 생성]
    C -->|자동| D[mappings.toml]
    D -->|gido quality-code| E[코드 품질 보고서]
    B --> F[웹 대시보드]
    E --> F
```

---

## 3. 매핑 시스템 설계

### 3.1 매핑 파일 구조

**위치**: `.gido/mappings/requirements.toml`

```toml
[G-SFR-AUTH-001]
files = [
    "src/auth/login.rs",
    "src/middleware/jwt.rs"
]
functions = ["authenticate_user", "verify_token"]  # Tree-sitter 자동 감지
tests = ["tests/auth/login_test.rs"]
quality_rules = [
    "no-hardcoded-secrets",
    "secure-random",
    "error-handling-required",
    "max-complexity:10"
]

[G-SER-SEC-003]
files = ["src/auth/login.rs"]
quality_rules = [
    "no-sql-injection",
    "input-validation-required",
    "no-eval"
]
```

### 3.2 매핑 생성 방법

**1) 자동 생성 (gido amen)**
```bash
$ gido amen G-SFR-AUTH-001

# 1. requirements.md 읽기
# 2. LLM으로 코드 생성 (src/auth/login.rs, tests/auth/login_test.rs)
# 3. mappings.toml 자동 업데이트
# 4. quality_rules는 스펙 티어/카테고리 기반 선택:
#    - G-SER-* → 보안 규칙 (no-hardcoded-secrets, no-sql-injection)
#    - G-SFR-* → 기능 규칙 (error-handling-required)
#    - tier=mvp → 기본 규칙만
```

**2) 수동 추가**
```bash
$ gido map add G-SFR-AUTH-002 src/auth/oauth.rs
$ gido map add G-SFR-AUTH-002 tests/auth/oauth_test.rs --test
```

**3) Tree-sitter 자동 스캔**
```bash
$ gido map scan

# 파일의 모든 함수 스캔 후 mappings.toml에 functions 필드 추가
# 주석 기반(@spec) 힌트가 있으면 우선 사용
```

### 3.3 매핑 유지보수

```bash
# 파일 존재 검증
$ gido map sync
✅ G-SFR-AUTH-001: 2 files exist
❌ G-SFR-AUTH-005: src/auth/oauth.rs not found (파일 삭제됨)

# 매핑 정보 표시
$ gido map show G-SFR-AUTH-001
[G-SFR-AUTH-001] JWT 토큰 기반 사용자 인증
Files:
  - src/auth/login.rs (145 lines)
  - src/middleware/jwt.rs (89 lines)
Functions:
  - authenticate_user (src/auth/login.rs:23)
  - verify_token (src/middleware/jwt.rs:12)
Tests:
  - tests/auth/login_test.rs (3 tests)
Quality Rules:
  - no-hardcoded-secrets (critical)
  - error-handling-required (warning)
```

---

## 4. 코드 품질 엔진 설계

### 4.1 기반 기술

**rust-code-analysis 확장**
- Tree-sitter로 AST 파싱 (GIDO가 이미 사용 중)
- 메트릭 수집: 복잡도, LOC, Halstead 등
- 커스텀 린트 규칙 추가 (Rust 함수로 구현)

### 4.2 린트 규칙 카테고리

**보안 (Security)**
- `no-hardcoded-secrets`: API 키, 비밀번호 하드코딩 금지
- `no-sql-injection`: SQL 인젝션 패턴 감지
- `no-eval`: eval() 사용 금지
- `secure-random`: 보안 난수 생성기 사용
- `input-validation-required`: 사용자 입력 검증 필수

**품질 (Quality)**
- `error-handling-required`: 에러 처리 필수 (.unwrap() 금지)
- `max-complexity:N`: 순환 복잡도 제한
- `max-function-length:N`: 함수 길이 제한
- `no-dead-code`: 사용되지 않는 코드 경고
- `consistent-naming`: 네이밍 컨벤션 검사

**성능 (Performance)**
- `no-blocking-calls`: 비동기 컨텍스트에서 블로킹 호출 금지
- `avoid-clone`: 불필요한 clone() 경고
- `use-cow`: Copy-on-Write 권장

**테스트 (Testing)**
- `test-coverage-required`: 테스트 필수
- `no-panic-in-tests`: 테스트에서 panic 금지

### 4.3 규칙 구현 예시

```rust
// GIDO/src/quality/rules/security.rs

use tree_sitter::Node;

pub fn check_hardcoded_secrets(node: &Node, source: &str) -> Vec<Violation> {
    let mut violations = Vec::new();

    // 문자열 리터럴 검사
    if node.kind() == "string_literal" {
        let text = node.utf8_text(source.as_bytes()).unwrap();

        // API 키 패턴
        if text.contains("sk-") || text.contains("api_key") {
            violations.push(Violation {
                rule: "no-hardcoded-secrets",
                severity: Severity::Critical,
                line: node.start_position().row + 1,
                message: "Hardcoded secret detected".to_string(),
            });
        }
    }

    violations
}
```

### 4.4 실행 흐름

```rust
// 1. 매핑 파일 읽기
let mapping = load_mapping("G-SFR-AUTH-001")?;

// 2. 각 파일에 대해 품질 검사
for file_path in mapping.files {
    // Tree-sitter로 파싱
    let ast = parse_file(file_path)?;

    // 스펙별 규칙 적용
    let mut violations = Vec::new();
    for rule_name in &mapping.quality_rules {
        let rule = get_rule(rule_name)?;
        violations.extend(rule.check(&ast, file_path));
    }

    // 보고서에 추가
    report.add_file_violations(file_path, violations);
}

// 3. 결과 반환
report.summary(); // "2 files, 3 issues (1 critical, 2 warnings)"
```

---

## 5. CLI 명령어 사양

### 5.1 스펙 품질 (`gido quality-spec`)

```bash
# 스펙 검증 (EARS + RFC 2119)
gido quality-spec validate [spec-id]
  --tier [mvp|core|product|rfp]  # 특정 티어만
  --category [SFR|DAR|SER|...]   # 특정 카테고리만

# TRUST 점수 계산
gido quality-spec score [spec-id]
  --output [text|json]

# 전체 스펙 품질 보고서
gido quality-spec report
  --format [text|json|html|pdf]
  --output [파일명]
```

### 5.2 코드 품질 (`gido quality-code`)

```bash
# 코드 품질 검사
gido quality-code check [file/directory]
  --spec [spec-id]               # 특정 스펙 관련 코드만
  --rules [rule1,rule2,...]      # 특정 규칙만
  --severity [critical|warning|info]  # 심각도 필터

# 자동 수정 (가능한 것만)
gido quality-code fix [file]
  --dry-run                      # 미리보기만

# 코드 품질 보고서
gido quality-code report
  --format [text|json|html|pdf]
  --output [파일명]
  --group-by [file|spec|rule]   # 그룹화 기준
```

### 5.3 매핑 관리 (`gido map`)

```bash
# 매핑 추가
gido map add <spec-id> <file>
  --test                         # 테스트 파일로 추가
  --rules [rule1,rule2,...]      # 품질 규칙 지정

# 매핑 제거
gido map remove <spec-id> <file>

# 파일 존재 검증
gido map sync
  --fix                          # 존재하지 않는 파일 자동 제거

# Tree-sitter 자동 스캔
gido map scan [directory]
  --update                       # mappings.toml 업데이트

# 매핑 정보 표시
gido map show [spec-id]
  --verbose                      # 상세 정보 (함수 목록 등)

# 전체 매핑 목록
gido map list
  --format [text|json|table]
  --filter [implemented|missing] # 필터
```

### 5.4 통합 품질 (`gido quality`)

```bash
# 스펙 + 코드 전체 검사
gido quality check-all
  --tier [mvp|core|product|rfp]

# 웹 대시보드 시작
gido quality dashboard
  --port [포트]
  --host [호스트]

# 통합 보고서 생성
gido quality report
  --format [html|pdf|json]
  --output [파일명]
```

---

## 6. 데이터 구조

### 6.1 매핑 파일 (requirements.toml)

```toml
[G-SFR-AUTH-001]
files = ["src/auth/login.rs", "src/middleware/jwt.rs"]
functions = ["authenticate_user", "verify_token"]
tests = ["tests/auth/login_test.rs"]
quality_rules = ["no-hardcoded-secrets", "error-handling-required"]
```

### 6.2 품질 보고서 (JSON)

```json
{
  "summary": {
    "total_files": 12,
    "total_violations": 25,
    "by_severity": {
      "critical": 3,
      "warning": 15,
      "info": 7
    }
  },
  "specs": [
    {
      "spec_id": "G-SFR-AUTH-001",
      "files": [
        {
          "path": "src/auth/login.rs",
          "violations": [
            {
              "rule": "no-hardcoded-secrets",
              "severity": "critical",
              "line": 23,
              "column": 15,
              "message": "Hardcoded API key detected",
              "suggestion": "Use environment variable instead"
            }
          ]
        }
      ],
      "summary": {
        "total_violations": 3,
        "critical": 1,
        "warning": 2
      }
    }
  ]
}
```

### 6.3 웹 API 응답

```json
// GET /api/quality/specs/{spec-id}
{
  "spec_id": "G-SFR-AUTH-001",
  "spec_quality": 85,  // TRUST 점수
  "code_quality": {
    "files": 2,
    "violations": 3,
    "critical": 1,
    "warning": 2
  },
  "mapping": {
    "files": ["src/auth/login.rs", "src/middleware/jwt.rs"],
    "functions": ["authenticate_user", "verify_token"],
    "tests": ["tests/auth/login_test.rs"]
  }
}
```

---

## 7. 웹 대시보드 통합

### 7.1 신규 페이지

**`/quality` - 통합 품질 대시보드**
- 스펙 품질 vs 코드 품질 비교 차트
- 스펙별 품질 현황 테이블
- 위반 사항 심각도별 분포

**`/quality/specs/:id` - 스펙별 상세**
- 스펙 품질 점수 (TRUST)
- 매핑된 파일 목록
- 파일별 위반 사항 목록
- 코드 스니펫 + 인라인 경고

**`/quality/code` - 코드 품질 리스트**
- 파일별 품질 점수
- 위반 사항 필터링 (심각도, 규칙)
- 자동 수정 가능 항목 표시

### 7.2 기존 페이지 확장

**`/specs/:id` - 스펙 상세 페이지**
- 기존: 요구사항, 설계, 작업
- 추가: **품질 탭**
  - 스펙 품질 점수
  - 매핑된 코드 파일
  - 코드 품질 위반 사항

**`/` - 대시보드**
- 기존: 프로젝트 현황, 진행률
- 추가: **품질 메트릭 카드**
  - 평균 스펙 품질 점수
  - 코드 품질 위반 통계
  - 미매핑 스펙 수

### 7.3 REST API 추가

```
GET  /api/quality/summary           # 전체 품질 요약
GET  /api/quality/specs              # 스펙별 품질 목록
GET  /api/quality/specs/{id}         # 스펙별 상세
GET  /api/quality/code               # 파일별 품질 목록
GET  /api/quality/code/{path}        # 파일별 상세
POST /api/quality/check              # 품질 검사 실행
POST /api/quality/fix                # 자동 수정 실행
GET  /api/map/list                   # 매핑 목록
POST /api/map/add                    # 매핑 추가
DELETE /api/map/remove               # 매핑 제거
```

---

## 8. GitHub Actions 통합

### 8.1 워크플로우 예시

```yaml
# .github/workflows/quality.yml
name: Quality Check

on:
  pull_request:
  push:
    branches: [main, master]

jobs:
  quality:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install GIDO
        run: |
          curl -fsSL https://gido.sh/install.sh | sh
          echo "$HOME/.gido/bin" >> $GITHUB_PATH

      - name: Check Spec Quality
        run: gido quality-spec validate --tier mvp

      - name: Check Code Quality
        run: gido quality-code check --severity critical

      - name: Generate Report
        if: always()
        run: |
          gido quality report --format json --output quality-report.json

      - name: Upload Report
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: quality-report
          path: quality-report.json

      - name: Comment PR
        if: github.event_name == 'pull_request'
        uses: actions/github-script@v7
        with:
          script: |
            const report = require('./quality-report.json');
            const comment = `## Quality Check Results

            📊 Spec Quality: ${report.spec_quality_avg}/100
            💻 Code Quality: ${report.code_violations.critical} critical, ${report.code_violations.warning} warnings

            ${report.code_violations.critical > 0 ? '❌ Critical issues must be fixed!' : '✅ No critical issues'}
            `;

            github.rest.issues.createComment({
              issue_number: context.issue.number,
              owner: context.repo.owner,
              repo: context.repo.repo,
              body: comment
            });
```

### 8.2 CodeRabbit 없이 완전한 품질 관리

**GIDO Quality만으로 충분한 이유:**

GIDO는 CodeRabbit과 같은 외부 AI 리뷰 도구 없이도 완전한 품질 관리를 제공합니다.

**차별화 포인트:**

| 항목 | CodeRabbit | GIDO Quality | 전통적 린터 |
|------|-----------|--------------|------------|
| **프라이버시** | ❌ 외부 API 전송 | ✅ 로컬 실행 | ✅ 로컬 실행 |
| **비용** | 💰 $12-24/월 | 🆓 무료 (오픈소스) | 🆓 무료 |
| **스펙 추적** | ❌ 불가능 | ✅ 핵심 기능 | ❌ 불가능 |
| **커스터마이징** | ⚠️ 제한적 | ✅ 완전 제어 | ✅ 완전 제어 |
| **AI 리뷰** | ✅ 강력함 | ⚠️ LLM 선택적 | ❌ 없음 |
| **설치** | 클릭 1번 | cargo install | 각각 설치 |
| **데이터 주권** | ❌ 외부 저장 | ✅ 완전 보호 | ✅ 완전 보호 |

**프라이버시 & 보안 우려 (CodeRabbit/AI 도구):**

- 📊 **AI 생성 코드 취약점**: 40% 취약점 포함
- 🔓 **시크릿 노출**: Copilot 사용 시 6.4% 노출 (일반: 4.6%)
- 🏢 **실제 사례**: 삼성 직원들이 ChatGPT로 코드 리뷰 → 소스코드 유출
- ⚖️ **규제 준수**: GDPR, 금융/의료 규제 이슈

**GIDO의 고유 가치:**

```
┌────────────────────────────────────────┐
│ CodeRabbit: 일반 코드 품질              │
│ - 버그, 보안, 베스트 프랙티스            │
│ - 하지만 스펙 추적 불가                 │
│ - 외부 API 의존성                       │
└────────────────────────────────────────┘
                 vs
┌────────────────────────────────────────┐
│ GIDO Quality: 스펙 기반 품질            │
│ ✅ EARS + RFC 2119 준수 검증            │
│ ✅ 요구사항 ↔ 코드 매핑 추적성          │
│ ✅ 티어별 품질 기준 적용                │
│ ✅ 프라이버시 완벽 보호 (로컬 실행)     │
│ ✅ 비용 없음 (Rust 단일 바이너리)       │
│ ✅ 커스텀 규칙 완전 제어                │
└────────────────────────────────────────┘
```

### 8.3 추천 품질 관리 구성

#### **옵션 1: GIDO만 사용 (충분함)** ⭐

```yaml
# .github/workflows/gido-quality.yml
name: GIDO Quality Check

on:
  pull_request:
  push:
    branches: [main, master]

jobs:
  gido-quality:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0  # 전체 히스토리 (스펙 변경 감지)

      - name: Install GIDO
        run: |
          curl -fsSL https://gido.sh/install.sh | sh
          echo "$HOME/.gido/bin" >> $GITHUB_PATH

      - name: Validate Spec Quality
        run: gido quality-spec validate --tier mvp

      - name: Check Mapping Coverage
        run: gido map sync

      - name: Code Quality Check
        run: gido quality-code check --severity critical

      - name: Generate Report
        if: always()
        run: gido quality report --format json --output gido-report.json

      - name: Upload Report
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: gido-quality-report
          path: gido-report.json

      - name: Comment PR
        if: github.event_name == 'pull_request'
        uses: actions/github-script@v7
        with:
          script: |
            const fs = require('fs');
            const report = JSON.parse(fs.readFileSync('gido-report.json'));

            const body = `## 🤖 GIDO Quality Report

            ### 📋 스펙 준수
            - **평균 점수**: ${report.spec_quality_avg}/100
            - **매핑 커버리지**: ${report.mapping_coverage}%

            ### 💻 코드 품질
            - **Critical**: ${report.code_violations.critical}
            - **Warnings**: ${report.code_violations.warning}

            ### ⚠️ 주요 이슈
            ${report.top_issues.map(i => \`- \${i.spec_id}: \${i.message}\`).join('\\n')}

            ${report.code_violations.critical > 0 ? '❌ Critical issues must be fixed!' : '✅ No critical issues'}
            `;

            github.rest.issues.createComment({
              issue_number: context.issue.number,
              owner: context.repo.owner,
              repo: context.repo.repo,
              body: body
            });

      - name: Fail on Critical Violations
        if: always()
        run: |
          CRITICAL=$(jq '.code_violations.critical' gido-report.json)
          if [ "$CRITICAL" -gt 0 ]; then
            echo "❌ $CRITICAL critical spec violations found!"
            exit 1
          fi
```

**적합한 프로젝트:**
- ✅ 스펙 주도 개발 (SDD) 프로젝트
- ✅ 프라이버시 중요 (금융, 의료, 국방, 정부)
- ✅ 비용 절감이 필요한 프로젝트
- ✅ 자체 품질 기준이 명확한 팀

#### **옵션 2: GIDO + Super-Linter (일반 린팅 추가)**

```yaml
# .github/workflows/quality-complete.yml
name: Complete Quality Check

on: [pull_request]

jobs:
  # 일반 코드 품질 (50+ 린터)
  super-linter:
    name: Super-Linter
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: super-linter/super-linter@v5
        env:
          VALIDATE_ALL_CODEBASE: false
          DEFAULT_BRANCH: main
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}

  # 스펙 기반 품질
  gido-quality:
    name: GIDO Spec Quality
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install GIDO
        run: curl -fsSL https://gido.sh/install.sh | sh
      - name: Full Quality Check
        run: gido quality check-all
```

**장점:**
- ✅ Super-Linter: 일반 코드 품질 (ESLint, Clippy, Rubocop 등)
- ✅ GIDO: 스펙 추적성 + 요구사항 검증
- ✅ 완전 무료, 프라이버시 보호
- ✅ 설정 간단

#### **옵션 3: GIDO + SonarQube (엔터프라이즈)**

```yaml
# .github/workflows/quality-enterprise.yml
name: Enterprise Quality

on: [pull_request]

jobs:
  sonarqube:
    name: SonarQube Analysis
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: sonarsource/sonarqube-scan-action@master
        env:
          SONAR_TOKEN: ${{ secrets.SONAR_TOKEN }}
          SONAR_HOST_URL: ${{ secrets.SONAR_HOST_URL }}

  gido-quality:
    name: GIDO Spec Quality
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: curl -fsSL https://gido.sh/install.sh | sh
      - run: gido quality check-all
```

**장점:**
- ✅ SonarQube: 코드 품질 + 보안 + 기술 부채
- ✅ GIDO: 스펙 준수 검증
- ✅ 엔터프라이즈급 품질 관리
- ✅ Self-hosted 옵션 (프라이버시 보호)

### 8.4 CodeRabbit 대안 비교

**Self-Hosted 오픈소스 도구:**

| 도구 | 특징 | 장점 | 단점 |
|-----|------|------|------|
| **GIDO Quality** | 스펙 기반 품질 | 요구사항 추적성, 무료 | 일반 린팅 제한적 |
| **SonarQube** | 코드 품질 + SAST | 성숙함, 30+ 언어 | 서버 운영 필요 |
| **Super-Linter** | 50+ 린터 통합 | 설정 간단, 무료 | 스펙 추적 없음 |
| **Semgrep** | 커스텀 SAST | 규칙 작성 가능 | 학습 곡선 |
| **Qodo** | AI 리뷰 (self-hosted) | 프라이버시 보호 | 유료 |

**권장 조합:**

```
프라이버시 최우선:
  → GIDO + Super-Linter (완전 무료, 로컬 실행)

엔터프라이즈:
  → GIDO + SonarQube (품질 관리 + 기술 부채)

스펙 중심 팀:
  → GIDO만 사용 (충분함)

AI 원하지만 프라이버시 필요:
  → GIDO + Qodo (self-hosted AI)
```

---

## 9. 구현 계획

### Phase 1: 매핑 시스템 (2주)

**목표**: 스펙 ↔ 코드 추적성 구축

**작업:**
1. `mappings.toml` 파일 구조 정의
2. `gido map` CLI 명령어 구현
   - `add`, `remove`, `show`, `list`, `sync`
3. `gido amen` 수정: 매핑 자동 생성
4. Tree-sitter 함수 스캔 (`map scan`)
5. 웹 API: `/api/map/*` 엔드포인트
6. 웹 UI: 매핑 정보 표시

**산출물:**
- `GIDO/src/commands/map.rs`
- `GIDO/src/mapping/manager.rs`
- `.gido/mappings/requirements.toml` (템플릿)

### Phase 2: 코드 품질 엔진 (3주)

**목표**: rust-code-analysis 기반 린트 시스템

**작업:**
1. rust-code-analysis 의존성 추가
2. 린트 규칙 엔진 구현
   - 보안 규칙 5개 (no-hardcoded-secrets, no-sql-injection 등)
   - 품질 규칙 5개 (error-handling, max-complexity 등)
3. `gido quality-code` CLI 명령어
   - `check`, `fix`, `report`
4. 매핑 기반 규칙 적용 로직
5. 웹 API: `/api/quality/code/*`
6. 웹 UI: 코드 품질 페이지

**산출물:**
- `GIDO/src/quality/engine.rs`
- `GIDO/src/quality/rules/*.rs`
- `GIDO/src/commands/quality_code.rs`

### Phase 3: 통합 & 대시보드 (2주)

**목표**: 스펙 + 코드 통합 품질 시스템

**작업:**
1. `gido quality-spec` CLI (기존 `spec validate` 확장)
2. `gido quality check-all` 통합 검사
3. 웹 대시보드 `/quality` 페이지
4. 스펙 상세 페이지에 품질 탭 추가
5. 통합 보고서 생성 (HTML, PDF)
6. GitHub Actions 워크플로우 예시

**산출물:**
- `GIDO/web/src/pages/Quality*.tsx`
- `GIDO/src/commands/quality.rs`
- `.github/workflows/quality.yml` (예시)

### Phase 4 (선택): 고급 기능

- LLM 기반 자동 매핑 (`gido map auto`)
- 더 많은 린트 규칙 (20+ → 50+)
- 자동 수정 고도화 (`quality-code fix`)
- 라인 범위 추적 (`files = ["src/auth/login.rs:23-45"]`)
- VS Code 확장 (인라인 경고 표시)

---

## 10. 마이그레이션 가이드

### 10.1 기존 GIDO 프로젝트

```bash
# 1. GIDO 업그레이드
cargo install gido --version 2.0.0

# 2. 매핑 초기화
cd your-project
gido map scan  # 기존 코드 스캔

# 3. 주석 추가 (선택)
# 코드에 @spec 주석 추가하면 더 정확한 매핑

# 4. 품질 검사 실행
gido quality check-all

# 5. 웹 대시보드 확인
gido quality dashboard
```

### 10.2 QualityGate 사용자

**차이점:**
- QualityGate: 322개 외부 도구 오케스트레이션
- GIDO Quality: Rust 단일 바이너리, 내장 규칙

**마이그레이션:**
1. GIDO 설치: `cargo install gido`
2. 스펙 작성: requirements.md (EARS + RFC 2119)
3. 매핑 생성: `gido map add`
4. 품질 검사: `gido quality-code check`

---

## 11. 참고 자료

### 코드 분석 & 품질 도구

- [mozilla/rust-code-analysis](https://github.com/mozilla/rust-code-analysis) - Tree-sitter 기반 메트릭 수집
- [Tree-sitter Documentation](https://tree-sitter.github.io/) - AST 파싱 라이브러리
- [Super-Linter](https://github.com/super-linter/super-linter) - 50+ 린터 통합 GitHub Action
- [SonarQube](https://www.sonarqube.org/) - 코드 품질 & SAST 플랫폼
- [Semgrep](https://semgrep.dev/) - 커스텀 SAST 규칙 엔진

### AI 코드 리뷰 & 대안

- [Best Code Review Tools 2026](https://www.aikido.dev/blog/best-code-review-tools) - 코드 리뷰 도구 비교
- [Open Source AI Code Review Tools](https://www.augmentcode.com/tools/open-source-ai-code-review-tools-worth-trying) - 오픈소스 AI 리뷰 도구
- [CodeRabbit Documentation](https://docs.coderabbit.ai/) - CodeRabbit 공식 문서
- [CodeRabbit vs GitHub Copilot](https://pullflow.com/blog/coderabbit-vs-copilot-vs-gemini-ai-code-review-2025/) - AI 리뷰 도구 비교

### 프라이버시 & 보안

- [AI Code Privacy Risks](https://www.cyera.com/blog/the-5-legal-and-data-security-risks-of-ai-use-in-software-development) - AI 코드 도구의 법적/보안 위험
- [Security Risks of AI-Generated Code](https://www.techtarget.com/searchsecurity/tip/Security-risks-of-AI-generated-code-and-how-to-manage-them) - AI 생성 코드의 보안 위험
- [AI Privacy Concerns](https://www.f5.com/company/blog/top-ai-and-data-privacy-concerns) - AI 데이터 프라이버시 우려

### 스펙 & 요구사항

- [EARS 표기법](https://alistairmavin.com/ears/) - Easy Approach to Requirements Syntax
- [RFC 2119 키워드](https://www.rfc-editor.org/rfc/rfc2119) - MUST, SHOULD, MAY 정의

### CI/CD 통합

- [GitHub Actions Code Quality](https://www.incredibuild.com/blog/enhancing-code-quality-through-your-ci-with-github-actions) - GitHub Actions 품질 관리
- [Self-Hosted Runners](https://docs.github.com/en/actions/hosting-your-own-runners) - GitHub Actions self-hosted 실행

---

**작성자**: Claude Code + 사용자
**버전**: 1.1
**최종 수정**: 2026-02-05
**상태**: 설계 완료, 구현 대기

**변경 이력:**
- v1.1 (2026-02-05): CodeRabbit 대안 및 프라이버시 고려사항 추가 (섹션 8.2-8.4)
- v1.0 (2026-02-05): 초기 설계 완료
