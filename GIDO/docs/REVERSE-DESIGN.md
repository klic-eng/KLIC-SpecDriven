# Phase 5: Reverse Engineering 상세 설계

> 언어별 최적 분석기를 사용한 레거시 코드 → 스펙 추출

---

## 1. 언어별 분석기 매핑

### 1.1 분석기 선택 기준

| 기준 | 설명 |
|------|------|
| **정확도** | AST 기반 > 정규식 기반 |
| **성능** | 네이티브 파서 > tree-sitter > 정규식 |
| **유지보수** | tree-sitter (통합) > 개별 파서 |

### 1.2 Tier별 분석기

```
┌─────────────────────────────────────────────────────────────────┐
│                    Language Analyzer Registry                   │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  Tier 1 (AI-Native) - 최고 정밀도 필요                          │
│  ┌─────────────┬────────────────┬──────────────────────────┐   │
│  │ Language    │ Analyzer       │ Crate                    │   │
│  ├─────────────┼────────────────┼──────────────────────────┤   │
│  │ Python      │ tree-sitter    │ tree-sitter-python       │   │
│  │ TypeScript  │ swc            │ swc_ecma_parser          │   │
│  │ JavaScript  │ swc            │ swc_ecma_parser          │   │
│  └─────────────┴────────────────┴──────────────────────────┘   │
│                                                                 │
│  Tier 2 (Mainstream) - 높은 정밀도                              │
│  ┌─────────────┬────────────────┬──────────────────────────┐   │
│  │ Rust        │ syn (native)   │ syn                      │   │
│  │ Go          │ tree-sitter    │ tree-sitter-go           │   │
│  │ Dart        │ tree-sitter    │ tree-sitter-dart         │   │
│  │ Svelte      │ swc + custom   │ swc + regex              │   │
│  └─────────────┴────────────────┴──────────────────────────┘   │
│                                                                 │
│  Tier 3 (Domain Specific) - 표준 정밀도                         │
│  ┌─────────────┬────────────────┬──────────────────────────┐   │
│  │ Java        │ tree-sitter    │ tree-sitter-java         │   │
│  │ Kotlin      │ tree-sitter    │ tree-sitter-kotlin       │   │
│  │ Swift       │ tree-sitter    │ tree-sitter-swift        │   │
│  │ C/C++       │ tree-sitter    │ tree-sitter-c/cpp        │   │
│  └─────────────┴────────────────┴──────────────────────────┘   │
│                                                                 │
│  Tier 4 (Legacy) - 기본 정밀도                                  │
│  ┌─────────────┬────────────────┬──────────────────────────┐   │
│  │ PHP         │ tree-sitter    │ tree-sitter-php          │   │
│  │ Ruby        │ tree-sitter    │ tree-sitter-ruby         │   │
│  │ C#          │ tree-sitter    │ tree-sitter-c-sharp      │   │
│  └─────────────┴────────────────┴──────────────────────────┘   │
│                                                                 │
│  Fallback - 정규식 기반                                         │
│  ┌─────────────┬────────────────┬──────────────────────────┐   │
│  │ Unknown     │ regex          │ 기본 함수/클래스 추출     │   │
│  └─────────────┴────────────────┴──────────────────────────┘   │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

---

## 2. 아키텍처

### 2.1 모듈 구조

```
src/
├── analyzers/
│   ├── mod.rs              # Analyzer trait, registry
│   ├── traits.rs           # 공통 인터페이스
│   ├── rust_analyzer.rs    # syn 기반
│   ├── ts_analyzer.rs      # swc 기반
│   ├── python_analyzer.rs  # tree-sitter
│   ├── go_analyzer.rs      # tree-sitter
│   ├── java_analyzer.rs    # tree-sitter
│   ├── treesitter.rs       # tree-sitter 통합 래퍼
│   └── regex_fallback.rs   # 정규식 폴백
│
└── commands/
    └── reverse.rs          # CLI 명령어
```

### 2.2 Analyzer Trait

```rust
// src/analyzers/traits.rs

use std::path::Path;

/// 언어별 분석기 공통 인터페이스
pub trait LanguageAnalyzer: Send + Sync {
    /// 지원하는 파일 확장자
    fn extensions(&self) -> &[&str];

    /// 언어 이름
    fn language_name(&self) -> &str;

    /// 파일 분석
    fn analyze_file(&self, path: &Path, content: &str) -> Result<FileAnalysis, AnalyzerError>;

    /// 분석기 정확도 (0.0 ~ 1.0)
    fn accuracy(&self) -> f64;
}

/// 파일 분석 결과
#[derive(Debug, Clone)]
pub struct FileAnalysis {
    pub path: PathBuf,
    pub language: String,
    pub functions: Vec<FunctionInfo>,
    pub classes: Vec<ClassInfo>,
    pub imports: Vec<ImportInfo>,
    pub exports: Vec<ExportInfo>,
    pub comments: Vec<CommentInfo>,
    pub complexity: ComplexityMetrics,
}

/// 함수 정보
#[derive(Debug, Clone)]
pub struct FunctionInfo {
    pub name: String,
    pub line_start: usize,
    pub line_end: usize,
    pub params: Vec<ParamInfo>,
    pub return_type: Option<String>,
    pub visibility: Visibility,
    pub is_async: bool,
    pub doc_comment: Option<String>,
    pub complexity: u32,           // Cyclomatic complexity
    pub calls: Vec<String>,        // 호출하는 함수들
}

/// 클래스/구조체 정보
#[derive(Debug, Clone)]
pub struct ClassInfo {
    pub name: String,
    pub line_start: usize,
    pub line_end: usize,
    pub kind: ClassKind,           // Class, Struct, Interface, Trait
    pub visibility: Visibility,
    pub extends: Option<String>,
    pub implements: Vec<String>,
    pub methods: Vec<FunctionInfo>,
    pub fields: Vec<FieldInfo>,
    pub doc_comment: Option<String>,
}

#[derive(Debug, Clone)]
pub enum ClassKind {
    Class,
    Struct,
    Interface,
    Trait,
    Enum,
    Protocol,  // Swift
}

#[derive(Debug, Clone)]
pub enum Visibility {
    Public,
    Private,
    Protected,
    Internal,
    Package,   // Go
}

/// 복잡도 메트릭
#[derive(Debug, Clone, Default)]
pub struct ComplexityMetrics {
    pub cyclomatic: u32,           // 순환 복잡도
    pub cognitive: u32,            // 인지 복잡도
    pub lines_of_code: usize,
    pub lines_of_comments: usize,
    pub halstead: Option<HalsteadMetrics>,
}
```

### 2.3 분석기 레지스트리

```rust
// src/analyzers/mod.rs

use std::collections::HashMap;
use std::path::Path;

/// 분석기 레지스트리
pub struct AnalyzerRegistry {
    analyzers: HashMap<String, Box<dyn LanguageAnalyzer>>,
    extension_map: HashMap<String, String>,
}

impl AnalyzerRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            analyzers: HashMap::new(),
            extension_map: HashMap::new(),
        };

        // 분석기 등록
        registry.register(Box::new(RustAnalyzer::new()));      // syn
        registry.register(Box::new(TypeScriptAnalyzer::new())); // swc
        registry.register(Box::new(PythonAnalyzer::new()));    // tree-sitter
        registry.register(Box::new(GoAnalyzer::new()));        // tree-sitter
        registry.register(Box::new(JavaAnalyzer::new()));      // tree-sitter
        // ... 기타 언어

        // 폴백 (정규식)
        registry.register(Box::new(RegexFallbackAnalyzer::new()));

        registry
    }

    /// 파일 확장자로 적절한 분석기 선택
    pub fn get_analyzer(&self, path: &Path) -> Option<&dyn LanguageAnalyzer> {
        let ext = path.extension()?.to_str()?;
        let lang = self.extension_map.get(ext)?;
        self.analyzers.get(lang).map(|a| a.as_ref())
    }

    /// 프로젝트 전체 분석
    pub fn analyze_project(&self, root: &Path) -> ProjectAnalysis {
        // ... 구현
    }
}
```

---

## 3. 언어별 분석기 구현

### 3.1 Rust 분석기 (syn)

```rust
// src/analyzers/rust_analyzer.rs

use syn::{parse_file, Item, ItemFn, ItemStruct, ItemImpl, ItemTrait};

pub struct RustAnalyzer;

impl LanguageAnalyzer for RustAnalyzer {
    fn extensions(&self) -> &[&str] {
        &["rs"]
    }

    fn language_name(&self) -> &str {
        "Rust"
    }

    fn accuracy(&self) -> f64 {
        0.99  // syn은 Rust 공식 파서와 동일
    }

    fn analyze_file(&self, path: &Path, content: &str) -> Result<FileAnalysis, AnalyzerError> {
        let ast = parse_file(content)?;

        let mut analysis = FileAnalysis::new(path);

        for item in ast.items {
            match item {
                Item::Fn(func) => {
                    analysis.functions.push(self.analyze_function(&func));
                }
                Item::Struct(s) => {
                    analysis.classes.push(self.analyze_struct(&s));
                }
                Item::Impl(impl_block) => {
                    self.analyze_impl(&impl_block, &mut analysis);
                }
                Item::Trait(t) => {
                    analysis.classes.push(self.analyze_trait(&t));
                }
                Item::Use(u) => {
                    analysis.imports.push(self.analyze_use(&u));
                }
                _ => {}
            }
        }

        Ok(analysis)
    }
}
```

### 3.2 TypeScript 분석기 (swc)

```rust
// src/analyzers/ts_analyzer.rs

use swc_ecma_parser::{parse_file_as_module, Syntax, TsConfig};
use swc_ecma_ast::*;

pub struct TypeScriptAnalyzer;

impl LanguageAnalyzer for TypeScriptAnalyzer {
    fn extensions(&self) -> &[&str] {
        &["ts", "tsx", "js", "jsx", "mjs"]
    }

    fn language_name(&self) -> &str {
        "TypeScript"
    }

    fn accuracy(&self) -> f64 {
        0.98  // swc는 매우 정확
    }

    fn analyze_file(&self, path: &Path, content: &str) -> Result<FileAnalysis, AnalyzerError> {
        let syntax = if path.extension().map(|e| e == "ts" || e == "tsx").unwrap_or(false) {
            Syntax::Typescript(TsConfig::default())
        } else {
            Syntax::Es(Default::default())
        };

        let module = parse_file_as_module(content, syntax)?;

        let mut analysis = FileAnalysis::new(path);

        for item in module.body {
            match item {
                ModuleItem::ModuleDecl(decl) => {
                    self.analyze_module_decl(&decl, &mut analysis);
                }
                ModuleItem::Stmt(stmt) => {
                    self.analyze_stmt(&stmt, &mut analysis);
                }
            }
        }

        Ok(analysis)
    }
}
```

### 3.3 Tree-sitter 통합 래퍼

```rust
// src/analyzers/treesitter.rs

use tree_sitter::{Parser, Language, Tree, Node};

/// Tree-sitter 기반 범용 분석기
pub struct TreeSitterAnalyzer {
    language: Language,
    lang_name: String,
    extensions: Vec<&'static str>,
    query_functions: &'static str,
    query_classes: &'static str,
}

impl TreeSitterAnalyzer {
    pub fn python() -> Self {
        Self {
            language: tree_sitter_python::language(),
            lang_name: "Python".to_string(),
            extensions: vec!["py", "pyw"],
            query_functions: r#"
                (function_definition
                    name: (identifier) @name
                    parameters: (parameters) @params
                    body: (block) @body
                ) @function
            "#,
            query_classes: r#"
                (class_definition
                    name: (identifier) @name
                    body: (block) @body
                ) @class
            "#,
        }
    }

    pub fn go() -> Self {
        Self {
            language: tree_sitter_go::language(),
            lang_name: "Go".to_string(),
            extensions: vec!["go"],
            query_functions: r#"
                (function_declaration
                    name: (identifier) @name
                    parameters: (parameter_list) @params
                    body: (block) @body
                ) @function
            "#,
            query_classes: r#"
                (type_declaration
                    (type_spec
                        name: (type_identifier) @name
                        type: (struct_type) @body
                    )
                ) @struct
            "#,
        }
    }

    pub fn java() -> Self {
        Self {
            language: tree_sitter_java::language(),
            lang_name: "Java".to_string(),
            extensions: vec!["java"],
            // ... queries
        }
    }
}

impl LanguageAnalyzer for TreeSitterAnalyzer {
    fn extensions(&self) -> &[&str] {
        &self.extensions
    }

    fn language_name(&self) -> &str {
        &self.lang_name
    }

    fn accuracy(&self) -> f64 {
        0.95  // tree-sitter는 대부분 정확
    }

    fn analyze_file(&self, path: &Path, content: &str) -> Result<FileAnalysis, AnalyzerError> {
        let mut parser = Parser::new();
        parser.set_language(self.language)?;

        let tree = parser.parse(content, None)
            .ok_or(AnalyzerError::ParseFailed)?;

        let mut analysis = FileAnalysis::new(path);

        // Query로 함수/클래스 추출
        self.extract_functions(&tree, content, &mut analysis)?;
        self.extract_classes(&tree, content, &mut analysis)?;

        Ok(analysis)
    }
}
```

---

## 4. 스펙 생성기

### 4.1 EARS 변환 로직

```rust
// src/reverse/spec_generator.rs

pub struct SpecGenerator {
    templates: EarsTemplates,
}

impl SpecGenerator {
    /// 분석 결과 → EARS 요구사항 생성
    pub fn generate(&self, analysis: &ProjectAnalysis) -> GeneratedSpec {
        let mut spec = GeneratedSpec::new(&analysis.name);

        // 1. 함수 → 기능 요구사항
        for func in &analysis.all_functions() {
            if func.visibility == Visibility::Public {
                spec.requirements.push(self.function_to_requirement(func));
            }
        }

        // 2. 클래스 → 컴포넌트 요구사항
        for class in &analysis.all_classes() {
            spec.requirements.push(self.class_to_requirement(class));
        }

        // 3. 의존성 → 인터페이스 요구사항
        for dep in &analysis.dependencies {
            spec.requirements.push(self.dependency_to_requirement(dep));
        }

        spec
    }

    fn function_to_requirement(&self, func: &FunctionInfo) -> InferredRequirement {
        // Doc comment가 있으면 활용
        let description = func.doc_comment.as_ref()
            .map(|c| self.parse_doc_comment(c))
            .unwrap_or_else(|| self.infer_from_name(&func.name));

        // EARS 형식 생성
        let ears_text = if func.is_async {
            format!(
                "WHEN the system needs to {} THE SYSTEM SHALL asynchronously {}",
                self.action_from_name(&func.name),
                description
            )
        } else {
            format!(
                "WHEN {} is called THE SYSTEM SHALL {}",
                func.name,
                description
            )
        };

        InferredRequirement {
            id: self.generate_req_id(),
            ears_text,
            confidence: self.calculate_confidence(func),
            evidence: vec![
                format!("Source: {}:{}", func.file, func.line_start),
                format!("Signature: {}", self.format_signature(func)),
            ],
        }
    }

    /// 함수명에서 동작 추론
    fn infer_from_name(&self, name: &str) -> String {
        // get_user → "retrieve user information"
        // create_order → "create a new order"
        // validate_input → "validate the input data"

        let parts: Vec<&str> = name.split('_').collect();

        match parts.first() {
            Some(&"get") | Some(&"fetch") | Some(&"load") => {
                format!("retrieve {}", parts[1..].join(" "))
            }
            Some(&"create") | Some(&"add") | Some(&"insert") => {
                format!("create a new {}", parts[1..].join(" "))
            }
            Some(&"update") | Some(&"modify") | Some(&"set") => {
                format!("update the {}", parts[1..].join(" "))
            }
            Some(&"delete") | Some(&"remove") => {
                format!("remove the {}", parts[1..].join(" "))
            }
            Some(&"validate") | Some(&"check") | Some(&"verify") => {
                format!("validate the {}", parts[1..].join(" "))
            }
            Some(&"is") | Some(&"has") | Some(&"can") => {
                format!("check if {}", parts.join(" "))
            }
            _ => format!("perform {} operation", name.replace('_', " "))
        }
    }

    /// 신뢰도 계산
    fn calculate_confidence(&self, func: &FunctionInfo) -> f64 {
        let mut confidence = 0.5;  // 기본 50%

        // Doc comment 있으면 +30%
        if func.doc_comment.is_some() {
            confidence += 0.3;
        }

        // 명확한 네이밍 패턴이면 +10%
        if self.has_clear_naming_pattern(&func.name) {
            confidence += 0.1;
        }

        // 타입 정보가 있으면 +10%
        if func.return_type.is_some() && !func.params.is_empty() {
            confidence += 0.1;
        }

        confidence.min(1.0)
    }
}
```

---

## 5. Cargo.toml 의존성

```toml
[dependencies]
# Rust 분석 (네이티브)
syn = { version = "2.0", features = ["full", "parsing"] }

# TypeScript/JavaScript 분석
swc_ecma_parser = "0.143"
swc_ecma_ast = "0.112"
swc_common = "0.33"

# Tree-sitter (범용)
tree-sitter = "0.22"
tree-sitter-python = "0.21"
tree-sitter-go = "0.21"
tree-sitter-java = "0.21"
tree-sitter-c = "0.21"
tree-sitter-cpp = "0.21"
tree-sitter-ruby = "0.21"
tree-sitter-php = "0.22"

# 정규식 폴백
regex = "1.10"
```

---

## 6. CLI 사용법

```bash
# 프로젝트 전체 스캔
gido reverse scan

# 특정 경로만
gido reverse scan src/services/

# 언어 필터
gido reverse scan --lang rust,typescript

# 스펙 생성
gido reverse generate --output .specs/legacy/

# 리뷰 (대화형)
gido reverse review

# 승인
gido reverse approve user-service

# 전체 자동화
gido reverse auto src/ --output .specs/legacy/
```

---

## 7. 출력 예시

### 7.1 생성된 requirements.md

```markdown
---
name: user-service
version: "1.0"
status: draft
generated_by: gido reverse
confidence: 0.78
source_files:
  - src/services/user.rs
  - src/models/user.rs
---

# User Service Requirements (Auto-Generated)

> ⚠️ 이 문서는 자동 생성되었습니다. 검토 후 승인이 필요합니다.
> 신뢰도: 78%

## 1. 기능 요구사항

### REQ-001: 사용자 조회 (confidence: 92%)
**WHEN** `get_user` is called with a valid user ID
**THE SYSTEM SHALL** retrieve user information from the database

**Evidence:**
- Source: `src/services/user.rs:45`
- Signature: `pub async fn get_user(id: UserId) -> Result<User, Error>`
- Doc: "Retrieves a user by their unique identifier"

### REQ-002: 사용자 생성 (confidence: 85%)
**WHEN** `create_user` is called with valid user data
**THE SYSTEM SHALL** create a new user record

**Evidence:**
- Source: `src/services/user.rs:78`
- Signature: `pub async fn create_user(data: CreateUserDto) -> Result<User, Error>`

### REQ-003: 이메일 검증 (confidence: 70%)
**WHEN** user email needs validation
**THE SYSTEM SHALL** validate the email format

**Evidence:**
- Source: `src/services/user.rs:120`
- Signature: `fn validate_email(email: &str) -> bool`
- ⚠️ No documentation found

## 2. 검토 필요 항목

- [ ] REQ-003: Doc comment 없음, 수동 검토 필요
- [ ] 에러 처리 요구사항 추가 필요
- [ ] 보안 요구사항 검토 필요
```

---

## 8. 구현 우선순위

| 순서 | 작업 | 의존성 |
|------|------|--------|
| 1 | `traits.rs` - 공통 인터페이스 | 없음 |
| 2 | `rust_analyzer.rs` - syn 기반 | traits |
| 3 | `ts_analyzer.rs` - swc 기반 | traits |
| 4 | `treesitter.rs` - 통합 래퍼 | traits |
| 5 | `spec_generator.rs` - EARS 생성 | analyzers |
| 6 | `reverse.rs` - CLI 명령어 | 전체 |
| 7 | Python/Go/Java 분석기 | treesitter |
