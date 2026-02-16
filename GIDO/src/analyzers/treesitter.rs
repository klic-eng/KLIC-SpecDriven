//! # Tree-sitter Analyzer
//!
//! tree-sitter 기반 다중 언어 분석기
//! 지원 언어: Python, TypeScript, JavaScript, Go, Java
//! 정확도: 0.95 (incremental parsing)

use std::path::Path;
use tree_sitter::{Language, Node, Parser, Tree};

use super::traits::*;

/// Tree-sitter 기반 분석기
pub struct TreeSitterAnalyzer {
    language: SupportedLanguage,
    parser: Parser,
}

/// 지원 언어
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportedLanguage {
    Python,
    TypeScript,
    JavaScript,
    Go,
    Java,
}

impl SupportedLanguage {
    /// 언어 이름
    pub fn name(&self) -> &'static str {
        match self {
            SupportedLanguage::Python => "Python",
            SupportedLanguage::TypeScript => "TypeScript",
            SupportedLanguage::JavaScript => "JavaScript",
            SupportedLanguage::Go => "Go",
            SupportedLanguage::Java => "Java",
        }
    }

    /// 지원 확장자
    pub fn extensions(&self) -> &[&'static str] {
        match self {
            SupportedLanguage::Python => &["py"],
            SupportedLanguage::TypeScript => &["ts", "tsx"],
            SupportedLanguage::JavaScript => &["js", "jsx", "mjs", "cjs"],
            SupportedLanguage::Go => &["go"],
            SupportedLanguage::Java => &["java"],
        }
    }

    /// tree-sitter Language 가져오기
    pub fn get_language(&self) -> Language {
        match self {
            SupportedLanguage::Python => tree_sitter_python::LANGUAGE.into(),
            SupportedLanguage::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            SupportedLanguage::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            SupportedLanguage::Go => tree_sitter_go::LANGUAGE.into(),
            SupportedLanguage::Java => tree_sitter_java::LANGUAGE.into(),
        }
    }

    /// 함수 정의 노드 종류
    fn function_node_kinds(&self) -> &[&'static str] {
        match self {
            SupportedLanguage::Python => &["function_definition", "async_function_definition"],
            SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => &[
                "function_declaration",
                "method_definition",
                "arrow_function",
                "function_expression",
            ],
            SupportedLanguage::Go => &["function_declaration", "method_declaration"],
            SupportedLanguage::Java => &["method_declaration", "constructor_declaration"],
        }
    }

    /// 클래스/구조체 노드 종류
    fn class_node_kinds(&self) -> &[&'static str] {
        match self {
            SupportedLanguage::Python => &["class_definition"],
            SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => {
                &["class_declaration", "interface_declaration"]
            }
            SupportedLanguage::Go => &["type_declaration"],
            SupportedLanguage::Java => &[
                "class_declaration",
                "interface_declaration",
                "enum_declaration",
            ],
        }
    }
}

impl TreeSitterAnalyzer {
    /// 새 분석기 생성
    pub fn new(language: SupportedLanguage) -> Result<Self, AnalyzerError> {
        let mut parser = Parser::new();
        parser
            .set_language(&language.get_language())
            .map_err(|e| AnalyzerError::ParseError(format!("Failed to set language: {}", e)))?;

        Ok(Self { language, parser })
    }

    /// Python 분석기
    pub fn python() -> Result<Self, AnalyzerError> {
        Self::new(SupportedLanguage::Python)
    }

    /// TypeScript 분석기
    pub fn typescript() -> Result<Self, AnalyzerError> {
        Self::new(SupportedLanguage::TypeScript)
    }

    /// JavaScript 분석기
    pub fn javascript() -> Result<Self, AnalyzerError> {
        Self::new(SupportedLanguage::JavaScript)
    }

    /// Go 분석기
    pub fn go() -> Result<Self, AnalyzerError> {
        Self::new(SupportedLanguage::Go)
    }

    /// Java 분석기
    pub fn java() -> Result<Self, AnalyzerError> {
        Self::new(SupportedLanguage::Java)
    }

    /// AST 파싱
    fn parse(&mut self, content: &str) -> Result<Tree, AnalyzerError> {
        self.parser
            .parse(content, None)
            .ok_or_else(|| AnalyzerError::ParseError("Failed to parse content".to_string()))
    }

    /// 노드에서 텍스트 추출
    fn node_text<'a>(&self, node: Node<'a>, content: &'a str) -> &'a str {
        &content[node.byte_range()]
    }

    /// 자식 노드 중 특정 종류 찾기
    fn find_child_by_kind<'a>(&self, node: Node<'a>, kind: &str) -> Option<Node<'a>> {
        let mut cursor = node.walk();
        let found = node
            .children(&mut cursor)
            .find(|child| child.kind() == kind);
        found
    }

    /// 재귀적으로 특정 종류 노드 수집
    fn collect_nodes_by_kinds<'a>(
        &self,
        node: Node<'a>,
        kinds: &[&str],
        results: &mut Vec<Node<'a>>,
    ) {
        if kinds.contains(&node.kind()) {
            results.push(node);
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.collect_nodes_by_kinds(child, kinds, results);
        }
    }

    /// 함수 정보 추출
    fn extract_function(&self, node: Node<'_>, content: &str) -> Option<FunctionInfo> {
        let name = self.extract_function_name(node, content)?;
        let params = self.extract_parameters(node, content);
        let return_type = self.extract_return_type(node, content);
        let doc_comment = self.extract_doc_comment(node, content);
        let visibility = self.extract_visibility(node, content);
        let is_async = self.is_async_function(node, content);

        Some(FunctionInfo {
            name,
            visibility,
            params,
            return_type,
            is_async,
            doc_comment,
            line_start: node.start_position().row + 1,
            line_end: node.end_position().row + 1,
            inferred_behavior: None, // 나중에 추론
        })
    }

    /// 함수 이름 추출
    fn extract_function_name(&self, node: Node<'_>, content: &str) -> Option<String> {
        match self.language {
            SupportedLanguage::Python => self
                .find_child_by_kind(node, "identifier")
                .map(|n| self.node_text(n, content).to_string()),
            SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => {
                // function_declaration: name is identifier
                // method_definition: name is property_identifier
                self.find_child_by_kind(node, "identifier")
                    .or_else(|| self.find_child_by_kind(node, "property_identifier"))
                    .map(|n| self.node_text(n, content).to_string())
            }
            SupportedLanguage::Go => self
                .find_child_by_kind(node, "identifier")
                .map(|n| self.node_text(n, content).to_string()),
            SupportedLanguage::Java => self
                .find_child_by_kind(node, "identifier")
                .map(|n| self.node_text(n, content).to_string()),
        }
    }

    /// 파라미터 추출
    fn extract_parameters(&self, node: Node<'_>, content: &str) -> Vec<ParamInfo> {
        let mut params = Vec::new();

        let params_node = match self.language {
            SupportedLanguage::Python => self.find_child_by_kind(node, "parameters"),
            SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => {
                self.find_child_by_kind(node, "formal_parameters")
            }
            SupportedLanguage::Go => self.find_child_by_kind(node, "parameter_list"),
            SupportedLanguage::Java => self.find_child_by_kind(node, "formal_parameters"),
        };

        if let Some(params_node) = params_node {
            let mut cursor = params_node.walk();
            for child in params_node.children(&mut cursor) {
                if let Some(param) = self.extract_single_parameter(child, content) {
                    params.push(param);
                }
            }
        }

        params
    }

    /// 단일 파라미터 추출
    fn extract_single_parameter(&self, node: Node<'_>, content: &str) -> Option<ParamInfo> {
        let kind = node.kind();

        match self.language {
            SupportedLanguage::Python => {
                if kind == "identifier" {
                    return Some(ParamInfo {
                        name: self.node_text(node, content).to_string(),
                        type_annotation: None,
                        default_value: None,
                        is_optional: false,
                    });
                }
                if kind == "typed_parameter" || kind == "default_parameter" {
                    let name = self
                        .find_child_by_kind(node, "identifier")
                        .map(|n| self.node_text(n, content).to_string())?;
                    let type_annotation = self
                        .find_child_by_kind(node, "type")
                        .map(|n| self.node_text(n, content).to_string());
                    return Some(ParamInfo {
                        name,
                        type_annotation,
                        default_value: None,
                        is_optional: kind == "default_parameter",
                    });
                }
            }
            SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => {
                if kind == "required_parameter" || kind == "optional_parameter" {
                    let name = self
                        .find_child_by_kind(node, "identifier")
                        .map(|n| self.node_text(n, content).to_string())?;
                    let type_annotation = self
                        .find_child_by_kind(node, "type_annotation")
                        .map(|n| self.node_text(n, content).to_string());
                    return Some(ParamInfo {
                        name,
                        type_annotation,
                        default_value: None,
                        is_optional: kind == "optional_parameter",
                    });
                }
            }
            SupportedLanguage::Go => {
                if kind == "parameter_declaration" {
                    let name = self
                        .find_child_by_kind(node, "identifier")
                        .map(|n| self.node_text(n, content).to_string())?;
                    // Go의 타입은 마지막 자식
                    let type_annotation = node
                        .child(node.child_count() - 1)
                        .map(|n| self.node_text(n, content).to_string());
                    return Some(ParamInfo {
                        name,
                        type_annotation,
                        default_value: None,
                        is_optional: false,
                    });
                }
            }
            SupportedLanguage::Java => {
                if kind == "formal_parameter" {
                    let name = self
                        .find_child_by_kind(node, "identifier")
                        .map(|n| self.node_text(n, content).to_string())?;
                    // Java 타입은 첫 번째 자식
                    let type_annotation = node
                        .child(0)
                        .filter(|n| n.kind() != "modifiers")
                        .map(|n| self.node_text(n, content).to_string());
                    return Some(ParamInfo {
                        name,
                        type_annotation,
                        default_value: None,
                        is_optional: false,
                    });
                }
            }
        }

        None
    }

    /// 반환 타입 추출
    fn extract_return_type(&self, node: Node<'_>, content: &str) -> Option<String> {
        match self.language {
            SupportedLanguage::Python => self
                .find_child_by_kind(node, "type")
                .map(|n| self.node_text(n, content).to_string()),
            SupportedLanguage::TypeScript => self
                .find_child_by_kind(node, "type_annotation")
                .map(|n| self.node_text(n, content).to_string()),
            SupportedLanguage::JavaScript => None, // JS에는 타입 없음
            SupportedLanguage::Go => self
                .find_child_by_kind(node, "result")
                .map(|n| self.node_text(n, content).to_string()),
            SupportedLanguage::Java => {
                // Java 메서드의 반환 타입은 'void' 또는 타입 노드
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    let kind = child.kind();
                    if kind != "modifiers"
                        && kind != "identifier"
                        && kind != "formal_parameters"
                        && kind != "block"
                    {
                        return Some(self.node_text(child, content).to_string());
                    }
                }
                None
            }
        }
    }

    /// doc comment 추출
    fn extract_doc_comment(&self, node: Node<'_>, content: &str) -> Option<String> {
        // 이전 형제 노드에서 주석 찾기
        let mut prev = node.prev_sibling();
        while let Some(sibling) = prev {
            let kind = sibling.kind();
            if kind == "comment" || kind == "docstring" || kind == "string" {
                let text = self.node_text(sibling, content);
                // Python docstring
                if text.starts_with("\"\"\"") || text.starts_with("'''") {
                    return Some(text.trim_matches(&['"', '\''][..]).trim().to_string());
                }
                // 일반 주석
                if text.starts_with("//") || text.starts_with("#") || text.starts_with("/*") {
                    return Some(
                        text.trim_start_matches(&['/', '*', '#', ' '][..])
                            .trim()
                            .to_string(),
                    );
                }
            }
            if kind != "comment" && kind != "string" {
                break;
            }
            prev = sibling.prev_sibling();
        }
        None
    }

    /// 가시성 추출
    fn extract_visibility(&self, node: Node<'_>, content: &str) -> Visibility {
        match self.language {
            SupportedLanguage::Python => {
                // Python: _로 시작하면 private
                if let Some(name) = self.extract_function_name(node, content) {
                    if name.starts_with("__") && !name.ends_with("__") {
                        return Visibility::Private;
                    }
                    if name.starts_with('_') {
                        return Visibility::Internal;
                    }
                }
                Visibility::Public
            }
            SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => {
                // export 키워드 확인
                if let Some(parent) = node.parent() {
                    if parent.kind() == "export_statement" {
                        return Visibility::Public;
                    }
                }
                // TS/JS에서 private 키워드
                let text = self.node_text(node, content);
                if text.contains("private ") {
                    return Visibility::Private;
                }
                Visibility::Internal
            }
            SupportedLanguage::Go => {
                // Go: 대문자로 시작하면 public
                if let Some(name) = self.extract_function_name(node, content) {
                    if name
                        .chars()
                        .next()
                        .map(|c| c.is_uppercase())
                        .unwrap_or(false)
                    {
                        return Visibility::Public;
                    }
                }
                Visibility::Private
            }
            SupportedLanguage::Java => {
                // Java: public/private/protected 키워드
                if let Some(modifiers) = self.find_child_by_kind(node, "modifiers") {
                    let text = self.node_text(modifiers, content);
                    if text.contains("public") {
                        return Visibility::Public;
                    }
                    if text.contains("private") {
                        return Visibility::Private;
                    }
                    if text.contains("protected") {
                        return Visibility::Protected;
                    }
                }
                Visibility::Internal // package-private
            }
        }
    }

    /// async 함수 여부
    fn is_async_function(&self, node: Node<'_>, content: &str) -> bool {
        match self.language {
            SupportedLanguage::Python => {
                // 노드 종류 확인 또는 텍스트에서 async 키워드 확인
                node.kind() == "async_function_definition" || {
                    let text = self.node_text(node, content);
                    text.trim_start().starts_with("async ")
                }
            }
            SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => {
                let text = self.node_text(node, content);
                text.trim_start().starts_with("async ")
            }
            SupportedLanguage::Go => false,   // Go는 async 없음
            SupportedLanguage::Java => false, // Java는 async 없음
        }
    }

    /// 클래스/구조체 정보 추출
    fn extract_struct(&self, node: Node<'_>, content: &str) -> Option<StructInfo> {
        let name = self.extract_class_name(node, content)?;
        let visibility = self.extract_class_visibility(node, content);
        let doc_comment = self.extract_doc_comment(node, content);

        // 메서드 추출
        let mut methods = Vec::new();
        let function_kinds = self.language.function_node_kinds();
        let mut function_nodes = Vec::new();
        self.collect_nodes_by_kinds(node, function_kinds, &mut function_nodes);

        for func_node in function_nodes {
            if let Some(func) = self.extract_function(func_node, content) {
                methods.push(func);
            }
        }

        // 필드 추출 (간소화)
        let fields = self.extract_fields(node, content);

        Some(StructInfo {
            name,
            visibility,
            fields,
            methods,
            doc_comment,
            line_start: node.start_position().row + 1,
            line_end: node.end_position().row + 1,
            extends: None,
            implements: Vec::new(),
        })
    }

    /// 클래스 이름 추출
    fn extract_class_name(&self, node: Node<'_>, content: &str) -> Option<String> {
        match self.language {
            SupportedLanguage::Python => self
                .find_child_by_kind(node, "identifier")
                .map(|n| self.node_text(n, content).to_string()),
            SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => self
                .find_child_by_kind(node, "type_identifier")
                .or_else(|| self.find_child_by_kind(node, "identifier"))
                .map(|n| self.node_text(n, content).to_string()),
            SupportedLanguage::Go => {
                // type_declaration > type_spec > type_identifier
                if let Some(type_spec) = self.find_child_by_kind(node, "type_spec") {
                    return self
                        .find_child_by_kind(type_spec, "type_identifier")
                        .map(|n| self.node_text(n, content).to_string());
                }
                None
            }
            SupportedLanguage::Java => self
                .find_child_by_kind(node, "identifier")
                .map(|n| self.node_text(n, content).to_string()),
        }
    }

    /// 클래스 가시성 추출
    fn extract_class_visibility(&self, node: Node<'_>, content: &str) -> Visibility {
        match self.language {
            SupportedLanguage::Python => {
                if let Some(name) = self.extract_class_name(node, content) {
                    if name.starts_with('_') {
                        return Visibility::Private;
                    }
                }
                Visibility::Public
            }
            SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => {
                if let Some(parent) = node.parent() {
                    if parent.kind() == "export_statement" {
                        return Visibility::Public;
                    }
                }
                Visibility::Internal
            }
            SupportedLanguage::Go => {
                if let Some(name) = self.extract_class_name(node, content) {
                    if name
                        .chars()
                        .next()
                        .map(|c| c.is_uppercase())
                        .unwrap_or(false)
                    {
                        return Visibility::Public;
                    }
                }
                Visibility::Private
            }
            SupportedLanguage::Java => {
                if let Some(modifiers) = self.find_child_by_kind(node, "modifiers") {
                    let text = self.node_text(modifiers, content);
                    if text.contains("public") {
                        return Visibility::Public;
                    }
                }
                Visibility::Internal
            }
        }
    }

    /// 필드 추출 (간소화)
    fn extract_fields(&self, node: Node<'_>, content: &str) -> Vec<FieldInfo> {
        let mut fields = Vec::new();

        match self.language {
            SupportedLanguage::Python => {
                // Python __init__ 에서 self.xxx 패턴 찾기 (복잡해서 생략)
            }
            SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => {
                // class body에서 property_definition 찾기
                if let Some(body) = self.find_child_by_kind(node, "class_body") {
                    let mut cursor = body.walk();
                    for child in body.children(&mut cursor) {
                        if child.kind() == "public_field_definition"
                            || child.kind() == "field_definition"
                        {
                            if let Some(name_node) =
                                self.find_child_by_kind(child, "property_identifier")
                            {
                                fields.push(FieldInfo {
                                    name: self.node_text(name_node, content).to_string(),
                                    type_annotation: self
                                        .find_child_by_kind(child, "type_annotation")
                                        .map(|n| self.node_text(n, content).to_string()),
                                    visibility: Visibility::Public,
                                    is_optional: false,
                                    default_value: None,
                                    doc_comment: None,
                                });
                            }
                        }
                    }
                }
            }
            SupportedLanguage::Go => {
                // Go struct 필드
                if let Some(type_spec) = self.find_child_by_kind(node, "type_spec") {
                    if let Some(struct_type) = self.find_child_by_kind(type_spec, "struct_type") {
                        if let Some(field_list) =
                            self.find_child_by_kind(struct_type, "field_declaration_list")
                        {
                            let mut cursor = field_list.walk();
                            for child in field_list.children(&mut cursor) {
                                if child.kind() == "field_declaration" {
                                    if let Some(name_node) =
                                        self.find_child_by_kind(child, "field_identifier")
                                    {
                                        let name = self.node_text(name_node, content).to_string();
                                        let visibility = if name
                                            .chars()
                                            .next()
                                            .map(|c| c.is_uppercase())
                                            .unwrap_or(false)
                                        {
                                            Visibility::Public
                                        } else {
                                            Visibility::Private
                                        };
                                        fields.push(FieldInfo {
                                            name,
                                            type_annotation: child
                                                .child(1)
                                                .map(|n| self.node_text(n, content).to_string()),
                                            visibility,
                                            is_optional: false,
                                            default_value: None,
                                            doc_comment: None,
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
            SupportedLanguage::Java => {
                // Java 필드
                if let Some(body) = self.find_child_by_kind(node, "class_body") {
                    let mut cursor = body.walk();
                    for child in body.children(&mut cursor) {
                        if child.kind() == "field_declaration" {
                            if let Some(declarator) =
                                self.find_child_by_kind(child, "variable_declarator")
                            {
                                if let Some(name_node) =
                                    self.find_child_by_kind(declarator, "identifier")
                                {
                                    let visibility = if let Some(modifiers) =
                                        self.find_child_by_kind(child, "modifiers")
                                    {
                                        let text = self.node_text(modifiers, content);
                                        if text.contains("private") {
                                            Visibility::Private
                                        } else if text.contains("protected") {
                                            Visibility::Protected
                                        } else {
                                            Visibility::Public
                                        }
                                    } else {
                                        Visibility::Internal
                                    };
                                    fields.push(FieldInfo {
                                        name: self.node_text(name_node, content).to_string(),
                                        type_annotation: child
                                            .child(0)
                                            .filter(|n| n.kind() != "modifiers")
                                            .map(|n| self.node_text(n, content).to_string()),
                                        visibility,
                                        is_optional: false,
                                        default_value: None,
                                        doc_comment: None,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        fields
    }
}

impl LanguageAnalyzer for TreeSitterAnalyzer {
    fn extensions(&self) -> &[&str] {
        self.language.extensions()
    }

    fn language_name(&self) -> &str {
        self.language.name()
    }

    fn accuracy(&self) -> f64 {
        0.95 // tree-sitter incremental parsing
    }

    fn analyze_file(&self, path: &Path, content: &str) -> Result<FileAnalysis, AnalyzerError> {
        // Parser는 mutable이 필요하므로 새로 생성
        let mut parser = Parser::new();
        parser
            .set_language(&self.language.get_language())
            .map_err(|e| AnalyzerError::ParseError(format!("Failed to set language: {}", e)))?;

        let tree = parser
            .parse(content, None)
            .ok_or_else(|| AnalyzerError::ParseError("Failed to parse content".to_string()))?;

        let root = tree.root_node();

        let mut analysis =
            FileAnalysis::new(path.to_str().unwrap_or("unknown"), self.language_name());

        // 라인 수 계산
        analysis.total_lines = content.lines().count();
        analysis.code_lines = content
            .lines()
            .filter(|l| {
                let trimmed = l.trim();
                !trimmed.is_empty() && !trimmed.starts_with("//") && !trimmed.starts_with("#")
            })
            .count();

        // 함수 추출
        let function_kinds = self.language.function_node_kinds();
        let mut function_nodes = Vec::new();
        self.collect_nodes_by_kinds(root, function_kinds, &mut function_nodes);

        for func_node in function_nodes {
            // 클래스 내부 메서드는 제외 (클래스에서 처리)
            let parent_kind = func_node.parent().map(|p| p.kind()).unwrap_or("");
            let in_class = match self.language {
                SupportedLanguage::Python => {
                    parent_kind == "block"
                        && func_node
                            .parent()
                            .and_then(|p| p.parent())
                            .map(|p| p.kind())
                            == Some("class_definition")
                }
                SupportedLanguage::TypeScript | SupportedLanguage::JavaScript => {
                    parent_kind == "class_body"
                }
                SupportedLanguage::Go => false, // Go 메서드는 별도로 처리
                SupportedLanguage::Java => parent_kind == "class_body",
            };

            if !in_class {
                if let Some(mut func) = self.extract_function(func_node, content) {
                    // 동작 추론
                    func.inferred_behavior = infer_behavior_from_name(&func.name);
                    analysis.functions.push(func);
                }
            }
        }

        // 클래스/구조체 추출
        let class_kinds = self.language.class_node_kinds();
        let mut class_nodes = Vec::new();
        self.collect_nodes_by_kinds(root, class_kinds, &mut class_nodes);

        for class_node in class_nodes {
            if let Some(mut struct_info) = self.extract_struct(class_node, content) {
                // 메서드 동작 추론
                for method in &mut struct_info.methods {
                    method.inferred_behavior = infer_behavior_from_name(&method.name);
                }
                analysis.structs.push(struct_info);
            }
        }

        analysis.confidence = self.accuracy();
        Ok(analysis)
    }
}

/// 함수 이름에서 동작 추론 (Rust analyzer와 공유)
fn infer_behavior_from_name(name: &str) -> Option<String> {
    let name_lower = name.to_lowercase();

    let patterns = [
        ("new", "새 인스턴스를 생성"),
        ("create", "새 리소스를 생성"),
        ("build", "객체를 구축"),
        ("init", "초기화를 수행"),
        ("get", "값을 조회"),
        ("set", "값을 설정"),
        ("is_", "상태를 확인"),
        ("has", "존재 여부를 확인"),
        ("can", "가능 여부를 확인"),
        ("should", "필요 여부를 확인"),
        ("add", "항목을 추가"),
        ("remove", "항목을 제거"),
        ("delete", "항목을 삭제"),
        ("update", "항목을 갱신"),
        ("save", "데이터를 저장"),
        ("load", "데이터를 로드"),
        ("read", "데이터를 읽기"),
        ("write", "데이터를 쓰기"),
        ("parse", "데이터를 파싱"),
        ("validate", "유효성을 검증"),
        ("convert", "형식을 변환"),
        ("transform", "데이터를 변환"),
        ("calculate", "값을 계산"),
        ("compute", "결과를 계산"),
        ("process", "처리를 수행"),
        ("handle", "이벤트를 처리"),
        ("execute", "작업을 실행"),
        ("run", "동작을 실행"),
        ("start", "시작을 수행"),
        ("stop", "중지를 수행"),
        ("open", "연결을 열기"),
        ("close", "연결을 닫기"),
        ("connect", "연결을 수립"),
        ("disconnect", "연결을 해제"),
        ("send", "데이터를 전송"),
        ("receive", "데이터를 수신"),
        ("fetch", "원격 데이터를 가져옴"),
        ("find", "항목을 검색"),
        ("search", "검색을 수행"),
        ("filter", "필터링을 수행"),
        ("sort", "정렬을 수행"),
        ("render", "렌더링을 수행"),
        ("display", "표시를 수행"),
    ];

    for (pattern, behavior) in patterns {
        if name_lower.starts_with(pattern) || name_lower.contains(&format!("_{}", pattern)) {
            return Some(behavior.to_string());
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_python_analyzer_creation() {
        let analyzer = TreeSitterAnalyzer::python();
        assert!(analyzer.is_ok());
        let analyzer = analyzer.unwrap();
        assert_eq!(analyzer.language_name(), "Python");
        assert!(analyzer.extensions().contains(&"py"));
    }

    #[test]
    fn test_typescript_analyzer_creation() {
        let analyzer = TreeSitterAnalyzer::typescript();
        assert!(analyzer.is_ok());
        let analyzer = analyzer.unwrap();
        assert_eq!(analyzer.language_name(), "TypeScript");
        assert!(analyzer.extensions().contains(&"ts"));
    }

    #[test]
    fn test_python_function_analysis() {
        let analyzer = TreeSitterAnalyzer::python().unwrap();
        let code = r#"
def add_numbers(a: int, b: int) -> int:
    """두 숫자를 더합니다"""
    return a + b

async def fetch_data(url: str):
    pass
"#;

        let result = analyzer.analyze_file(Path::new("test.py"), code).unwrap();
        assert_eq!(result.functions.len(), 2);
        assert_eq!(result.functions[0].name, "add_numbers");
        assert_eq!(result.functions[1].name, "fetch_data");
        // async 함수 확인 (이름으로 찾아서 확인)
        let async_func = result.functions.iter().find(|f| f.name == "fetch_data");
        assert!(async_func.is_some());
        assert!(async_func.unwrap().is_async, "fetch_data should be async");
    }

    #[test]
    fn test_go_function_analysis() {
        let analyzer = TreeSitterAnalyzer::go().unwrap();
        let code = r#"
package main

func Add(a, b int) int {
    return a + b
}

func privateFunc() {
}
"#;

        let result = analyzer.analyze_file(Path::new("test.go"), code).unwrap();
        assert_eq!(result.functions.len(), 2);
        assert_eq!(result.functions[0].name, "Add");
        assert_eq!(result.functions[0].visibility, Visibility::Public);
        assert_eq!(result.functions[1].visibility, Visibility::Private);
    }

    #[test]
    fn test_java_class_analysis() {
        let analyzer = TreeSitterAnalyzer::java().unwrap();
        let code = r#"
public class User {
    private String name;

    public String getName() {
        return name;
    }

    public void setName(String name) {
        this.name = name;
    }
}
"#;

        let result = analyzer.analyze_file(Path::new("User.java"), code).unwrap();
        assert_eq!(result.structs.len(), 1);
        assert_eq!(result.structs[0].name, "User");
        assert_eq!(result.structs[0].methods.len(), 2);
    }

    #[test]
    fn test_infer_behavior() {
        assert_eq!(
            infer_behavior_from_name("create_user"),
            Some("새 리소스를 생성".to_string())
        );
        assert_eq!(
            infer_behavior_from_name("getName"),
            Some("값을 조회".to_string())
        );
        assert_eq!(
            infer_behavior_from_name("is_valid"),
            Some("상태를 확인".to_string())
        );
        assert!(infer_behavior_from_name("foo").is_none());
    }
}
