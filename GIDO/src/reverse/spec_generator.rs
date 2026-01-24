//! # EARS Spec Generator
//!
//! 코드 분석 결과를 EARS 형식 스펙으로 변환

use chrono::Local;

use crate::analyzers::{FileAnalysis, FunctionInfo, StructInfo, TraitInfo, Visibility};

/// 생성된 요구사항
#[derive(Debug, Clone)]
pub struct GeneratedRequirement {
    /// 요구사항 ID (예: REQ-001)
    pub id: String,
    /// EARS 형식 요구사항 텍스트
    pub text: String,
    /// RFC 2119 키워드 (MUST, SHOULD, MAY)
    pub keyword: Rfc2119Keyword,
    /// 신뢰도 점수 (0.0 - 1.0)
    pub confidence: f64,
    /// 소스 정보
    pub source: RequirementSource,
}

/// RFC 2119 키워드
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rfc2119Keyword {
    Must,
    MustNot,
    Should,
    ShouldNot,
    May,
}

impl Rfc2119Keyword {
    pub fn as_str(&self) -> &'static str {
        match self {
            Rfc2119Keyword::Must => "MUST",
            Rfc2119Keyword::MustNot => "MUST NOT",
            Rfc2119Keyword::Should => "SHOULD",
            Rfc2119Keyword::ShouldNot => "SHOULD NOT",
            Rfc2119Keyword::May => "MAY",
        }
    }
}

/// 요구사항 소스 정보
#[derive(Debug, Clone)]
pub struct RequirementSource {
    pub file: String,
    pub line_start: usize,
    pub line_end: usize,
    pub element_type: ElementType,
    pub element_name: String,
}

/// 소스 요소 타입
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementType {
    Function,
    Method,
    Struct,
    Trait,
    Enum,
    Module,
}

impl ElementType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ElementType::Function => "function",
            ElementType::Method => "method",
            ElementType::Struct => "struct",
            ElementType::Trait => "trait",
            ElementType::Enum => "enum",
            ElementType::Module => "module",
        }
    }
}

/// 생성된 스펙 문서
#[derive(Debug, Clone)]
pub struct GeneratedSpec {
    /// 스펙 이름
    pub name: String,
    /// 요구사항 목록
    pub requirements: Vec<GeneratedRequirement>,
    /// 전체 신뢰도
    pub overall_confidence: f64,
    /// 분석된 파일 목록
    pub analyzed_files: Vec<String>,
    /// 생성 시간
    pub generated_at: String,
    /// 상태
    pub status: SpecStatus,
}

/// 스펙 상태
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecStatus {
    /// 초안 - 리뷰 필요
    Draft,
    /// 리뷰 완료
    Reviewed,
    /// 승인됨
    Approved,
}

impl SpecStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            SpecStatus::Draft => "draft",
            SpecStatus::Reviewed => "reviewed",
            SpecStatus::Approved => "approved",
        }
    }
}

/// EARS 스펙 생성기
pub struct SpecGenerator {
    /// 다음 요구사항 ID
    next_req_id: u32,
    /// 최소 신뢰도 임계값
    min_confidence: f64,
}

impl SpecGenerator {
    pub fn new() -> Self {
        Self {
            next_req_id: 1,
            min_confidence: 0.5,
        }
    }

    /// 최소 신뢰도 설정
    pub fn with_min_confidence(mut self, confidence: f64) -> Self {
        self.min_confidence = confidence;
        self
    }

    /// 다중 파일 분석 결과에서 스펙 생성
    pub fn generate(&mut self, spec_name: &str, analyses: &[FileAnalysis]) -> GeneratedSpec {
        let mut requirements = Vec::new();

        for analysis in analyses {
            // Public 함수에서 요구사항 추출
            for func in &analysis.functions {
                if func.visibility == Visibility::Public {
                    if let Some(req) = self.generate_function_requirement(func, &analysis.path, false) {
                        if req.confidence >= self.min_confidence {
                            requirements.push(req);
                        }
                    }
                }
            }

            // 구조체에서 요구사항 추출
            for struct_info in &analysis.structs {
                if struct_info.visibility == Visibility::Public {
                    // 구조체 자체의 요구사항
                    if let Some(req) = self.generate_struct_requirement(struct_info, &analysis.path) {
                        if req.confidence >= self.min_confidence {
                            requirements.push(req);
                        }
                    }

                    // 메서드 요구사항
                    for method in &struct_info.methods {
                        if method.visibility == Visibility::Public {
                            if let Some(req) = self.generate_function_requirement(
                                method,
                                &analysis.path,
                                true,
                            ) {
                                if req.confidence >= self.min_confidence {
                                    requirements.push(req);
                                }
                            }
                        }
                    }
                }
            }

            // Trait에서 요구사항 추출
            for trait_info in &analysis.traits {
                if trait_info.visibility == Visibility::Public {
                    let reqs = self.generate_trait_requirements(trait_info, &analysis.path);
                    for req in reqs {
                        if req.confidence >= self.min_confidence {
                            requirements.push(req);
                        }
                    }
                }
            }
        }

        // 전체 신뢰도 계산 (가중 평균)
        let overall_confidence = if requirements.is_empty() {
            0.0
        } else {
            requirements.iter().map(|r| r.confidence).sum::<f64>() / requirements.len() as f64
        };

        GeneratedSpec {
            name: spec_name.to_string(),
            requirements,
            overall_confidence,
            analyzed_files: analyses.iter().map(|a| a.path.clone()).collect(),
            generated_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            status: SpecStatus::Draft,
        }
    }

    /// 함수에서 요구사항 생성
    fn generate_function_requirement(
        &mut self,
        func: &FunctionInfo,
        file: &str,
        is_method: bool,
    ) -> Option<GeneratedRequirement> {
        let id = format!("REQ-{:03}", self.next_req_id);
        self.next_req_id += 1;

        // 동작 추론
        let behavior = func.inferred_behavior.as_ref()
            .map(|b| b.to_string())
            .unwrap_or_else(|| self.infer_behavior_from_signature(func));

        // EARS 텍스트 생성
        let (text, keyword, confidence) = self.build_ears_text(func, &behavior, is_method);

        Some(GeneratedRequirement {
            id,
            text,
            keyword,
            confidence,
            source: RequirementSource {
                file: file.to_string(),
                line_start: func.line_start,
                line_end: func.line_end,
                element_type: if is_method { ElementType::Method } else { ElementType::Function },
                element_name: func.name.clone(),
            },
        })
    }

    /// 구조체에서 요구사항 생성
    fn generate_struct_requirement(
        &mut self,
        struct_info: &StructInfo,
        file: &str,
    ) -> Option<GeneratedRequirement> {
        let id = format!("REQ-{:03}", self.next_req_id);
        self.next_req_id += 1;

        // doc comment에서 설명 추출
        let description = struct_info.doc_comment.as_ref()
            .map(|d| d.lines().next().unwrap_or("").to_string())
            .unwrap_or_else(|| format!("{} 데이터 구조", struct_info.name));

        // 필수 필드 확인
        let required_fields: Vec<&str> = struct_info.fields
            .iter()
            .filter(|f| f.visibility == Visibility::Public && !f.is_optional)
            .map(|f| f.name.as_str())
            .collect();

        let text = if required_fields.is_empty() {
            format!(
                "THE SYSTEM SHALL {} 타입을 정의하여 {}해야 한다",
                struct_info.name,
                description
            )
        } else {
            format!(
                "THE SYSTEM SHALL {} 타입을 정의하고, 필수 필드 [{}]를 포함해야 한다",
                struct_info.name,
                required_fields.join(", ")
            )
        };

        // 신뢰도: doc comment 있으면 높음
        let confidence = if struct_info.doc_comment.is_some() { 0.85 } else { 0.65 };

        Some(GeneratedRequirement {
            id,
            text,
            keyword: Rfc2119Keyword::Must,
            confidence,
            source: RequirementSource {
                file: file.to_string(),
                line_start: struct_info.line_start,
                line_end: struct_info.line_end,
                element_type: ElementType::Struct,
                element_name: struct_info.name.clone(),
            },
        })
    }

    /// Trait에서 요구사항 생성
    fn generate_trait_requirements(
        &mut self,
        trait_info: &TraitInfo,
        file: &str,
    ) -> Vec<GeneratedRequirement> {
        let mut reqs = Vec::new();

        // Trait 자체 요구사항
        let id = format!("REQ-{:03}", self.next_req_id);
        self.next_req_id += 1;

        let description = trait_info.doc_comment.as_ref()
            .map(|d| d.lines().next().unwrap_or("").to_string())
            .unwrap_or_else(|| format!("{} 인터페이스", trait_info.name));

        let method_names: Vec<&str> = trait_info.methods.iter().map(|m| m.name.as_str()).collect();

        let text = format!(
            "THE SYSTEM SHALL {} 트레이트를 정의하고, [{}] 메서드를 구현해야 한다 ({})",
            trait_info.name,
            method_names.join(", "),
            description
        );

        reqs.push(GeneratedRequirement {
            id,
            text,
            keyword: Rfc2119Keyword::Must,
            confidence: if trait_info.doc_comment.is_some() { 0.9 } else { 0.7 },
            source: RequirementSource {
                file: file.to_string(),
                line_start: trait_info.line_start,
                line_end: trait_info.line_end,
                element_type: ElementType::Trait,
                element_name: trait_info.name.clone(),
            },
        });

        // 각 메서드에 대한 요구사항
        for method in &trait_info.methods {
            if let Some(req) = self.generate_function_requirement(method, file, true) {
                reqs.push(req);
            }
        }

        reqs
    }

    /// 시그니처에서 동작 추론
    fn infer_behavior_from_signature(&self, func: &FunctionInfo) -> String {
        // 반환 타입 기반 추론
        if let Some(ret) = &func.return_type {
            if ret.contains("Result") {
                return "결과를 반환하고 오류를 처리".to_string();
            }
            if ret.contains("Option") {
                return "선택적 값을 반환".to_string();
            }
            if ret.contains("Vec") || ret.contains("Iterator") {
                return "컬렉션을 반환".to_string();
            }
            if ret == "bool" {
                return "조건을 확인".to_string();
            }
            if ret == "()" || ret == "Self" {
                return "작업을 수행".to_string();
            }
        }

        // 파라미터 기반 추론
        if func.params.is_empty() {
            return "값을 조회하거나 상태를 반환".to_string();
        }

        // 기본값
        format!("{} 작업을 수행", func.name)
    }

    /// EARS 형식 텍스트 빌드
    fn build_ears_text(
        &self,
        func: &FunctionInfo,
        behavior: &str,
        is_method: bool,
    ) -> (String, Rfc2119Keyword, f64) {
        let mut confidence: f64 = 0.6;

        // doc comment가 있으면 신뢰도 증가
        if func.doc_comment.is_some() {
            confidence += 0.2;
        }

        // 동작 추론이 있으면 신뢰도 증가
        if func.inferred_behavior.is_some() {
            confidence += 0.1;
        }

        // EARS 패턴 결정
        let (pattern, keyword) = self.determine_ears_pattern(func);

        // 파라미터 설명 생성
        let param_desc = if func.params.is_empty() {
            String::new()
        } else {
            let params: Vec<String> = func.params
                .iter()
                .map(|p| {
                    if let Some(ty) = &p.type_annotation {
                        format!("{}: {}", p.name, ty)
                    } else {
                        p.name.clone()
                    }
                })
                .collect();
            format!(" (입력: {})", params.join(", "))
        };

        // 반환 타입 설명
        let return_desc = func.return_type.as_ref()
            .map(|t| format!(" -> {}", t))
            .unwrap_or_default();

        // EARS 텍스트 생성
        let element_type = if is_method { "메서드" } else { "함수" };
        let text = match pattern {
            EarsPattern::Ubiquitous => {
                format!(
                    "THE SYSTEM SHALL `{}`{} {}를 통해 {}해야 한다{}",
                    func.name, element_type, param_desc, behavior, return_desc
                )
            }
            EarsPattern::EventDriven => {
                let trigger = self.infer_trigger(&func.name);
                format!(
                    "WHEN {} THE SYSTEM SHALL `{}`를 호출하여 {}해야 한다{}",
                    trigger, func.name, behavior, return_desc
                )
            }
            EarsPattern::StateDriven => {
                let state = self.infer_state_condition(&func.name);
                format!(
                    "WHILE {} THE SYSTEM SHALL `{}`를 통해 {}해야 한다{}",
                    state, func.name, behavior, return_desc
                )
            }
            EarsPattern::Optional => {
                format!(
                    "THE SYSTEM MAY `{}`{} {}를 통해 {}할 수 있다{}",
                    func.name, element_type, param_desc, behavior, return_desc
                )
            }
        };

        (text, keyword, confidence.min(1.0))
    }

    /// EARS 패턴 결정
    fn determine_ears_pattern(&self, func: &FunctionInfo) -> (EarsPattern, Rfc2119Keyword) {
        let name = &func.name.to_lowercase();

        // 이벤트 기반 패턴
        if name.starts_with("on_") || name.starts_with("handle_") || name.contains("_event") {
            return (EarsPattern::EventDriven, Rfc2119Keyword::Must);
        }

        // 상태 기반 패턴
        if name.starts_with("while_") || name.contains("_active") || name.contains("_running") {
            return (EarsPattern::StateDriven, Rfc2119Keyword::Must);
        }

        // 선택적 패턴
        if name.starts_with("try_") || name.contains("_optional") || name.ends_with("_or_default") {
            return (EarsPattern::Optional, Rfc2119Keyword::May);
        }

        // 기본: Ubiquitous
        (EarsPattern::Ubiquitous, Rfc2119Keyword::Must)
    }

    /// 트리거 추론
    fn infer_trigger(&self, func_name: &str) -> String {
        if func_name.contains("click") {
            "사용자가 클릭하면".to_string()
        } else if func_name.contains("submit") {
            "폼이 제출되면".to_string()
        } else if func_name.contains("load") {
            "데이터가 로드되면".to_string()
        } else if func_name.contains("error") {
            "오류가 발생하면".to_string()
        } else if func_name.contains("connect") {
            "연결이 수립되면".to_string()
        } else if func_name.contains("disconnect") {
            "연결이 해제되면".to_string()
        } else {
            format!("{} 이벤트가 발생하면", func_name)
        }
    }

    /// 상태 조건 추론
    fn infer_state_condition(&self, func_name: &str) -> String {
        if func_name.contains("active") {
            "시스템이 활성 상태일 때".to_string()
        } else if func_name.contains("running") {
            "프로세스가 실행 중일 때".to_string()
        } else if func_name.contains("connected") {
            "연결이 유지되는 동안".to_string()
        } else {
            format!("{} 상태일 때", func_name)
        }
    }

    /// 마크다운 형식으로 스펙 출력
    pub fn to_markdown(&self, spec: &GeneratedSpec) -> String {
        let mut output = String::new();

        // 프론트매터
        output.push_str("---\n");
        output.push_str(&format!("spec_name: {}\n", spec.name));
        output.push_str(&format!("status: {}\n", spec.status.as_str()));
        output.push_str(&format!("confidence: {:.1}%\n", spec.overall_confidence * 100.0));
        output.push_str(&format!("generated_at: {}\n", spec.generated_at));
        output.push_str("source: auto-reverse\n");
        output.push_str("---\n\n");

        // 제목
        output.push_str(&format!("# {} Requirements (Auto-Generated)\n\n", spec.name));

        // 경고
        output.push_str("> ⚠️ **Draft Status**: 이 스펙은 자동 생성되었습니다. 리뷰 후 승인하세요.\n\n");

        // 분석된 파일
        output.push_str("## Analyzed Files\n\n");
        for file in &spec.analyzed_files {
            output.push_str(&format!("- `{}`\n", file));
        }
        output.push_str("\n");

        // 요구사항
        output.push_str("## Functional Requirements\n\n");

        // 신뢰도별 그룹화
        let mut high_confidence: Vec<&GeneratedRequirement> = Vec::new();
        let mut medium_confidence: Vec<&GeneratedRequirement> = Vec::new();
        let mut low_confidence: Vec<&GeneratedRequirement> = Vec::new();

        for req in &spec.requirements {
            if req.confidence >= 0.8 {
                high_confidence.push(req);
            } else if req.confidence >= 0.6 {
                medium_confidence.push(req);
            } else {
                low_confidence.push(req);
            }
        }

        // 카운트 저장
        let high_count = high_confidence.len();
        let medium_count = medium_confidence.len();
        let low_count = low_confidence.len();

        // 높은 신뢰도 요구사항
        if !high_confidence.is_empty() {
            output.push_str("### High Confidence (≥80%)\n\n");
            for req in &high_confidence {
                output.push_str(&self.format_requirement(req));
            }
        }

        // 중간 신뢰도 요구사항
        if !medium_confidence.is_empty() {
            output.push_str("### Medium Confidence (60-79%)\n\n");
            for req in &medium_confidence {
                output.push_str(&self.format_requirement(req));
            }
        }

        // 낮은 신뢰도 요구사항
        if !low_confidence.is_empty() {
            output.push_str("### Low Confidence (<60%)\n\n");
            for req in &low_confidence {
                output.push_str(&self.format_requirement(req));
            }
        }

        // 요약
        output.push_str("## Summary\n\n");
        output.push_str(&format!("| Metric | Value |\n"));
        output.push_str(&format!("|--------|-------|\n"));
        output.push_str(&format!("| Total Requirements | {} |\n", spec.requirements.len()));
        output.push_str(&format!("| High Confidence | {} |\n", high_count));
        output.push_str(&format!("| Medium Confidence | {} |\n", medium_count));
        output.push_str(&format!("| Low Confidence | {} |\n", low_count));
        output.push_str(&format!("| Overall Confidence | {:.1}% |\n", spec.overall_confidence * 100.0));

        output
    }

    /// 개별 요구사항 포맷
    fn format_requirement(&self, req: &GeneratedRequirement) -> String {
        format!(
            "**{}** [{}] _(confidence: {:.0}%)_\n\n{}\n\n> Source: `{}` - {} `{}`\n\n",
            req.id,
            req.keyword.as_str(),
            req.confidence * 100.0,
            req.text,
            req.source.file,
            req.source.element_type.as_str(),
            req.source.element_name
        )
    }
}

impl Default for SpecGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// EARS 패턴 유형
#[derive(Debug, Clone, Copy)]
enum EarsPattern {
    /// 항상 적용 (THE SYSTEM SHALL)
    Ubiquitous,
    /// 이벤트 기반 (WHEN ... THE SYSTEM SHALL)
    EventDriven,
    /// 상태 기반 (WHILE ... THE SYSTEM SHALL)
    StateDriven,
    /// 선택적 (THE SYSTEM MAY)
    Optional,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyzers::{FileAnalysis, FunctionInfo, ParamInfo, Visibility};

    #[test]
    fn test_generate_simple_spec() {
        let mut generator = SpecGenerator::new();

        let analysis = FileAnalysis {
            path: "test.rs".to_string(),
            language: "Rust".to_string(),
            imports: Vec::new(),
            functions: vec![FunctionInfo {
                name: "create_user".to_string(),
                visibility: Visibility::Public,
                params: vec![ParamInfo {
                    name: "name".to_string(),
                    type_annotation: Some("String".to_string()),
                    default_value: None,
                    is_optional: false,
                }],
                return_type: Some("Result<User, Error>".to_string()),
                is_async: false,
                doc_comment: Some("새 사용자를 생성합니다".to_string()),
                line_start: 10,
                line_end: 20,
                inferred_behavior: Some("새 리소스를 생성".to_string()),
            }],
            structs: Vec::new(),
            traits: Vec::new(),
            enums: Vec::new(),
            module_doc: None,
            total_lines: 100,
            code_lines: 80,
            confidence: 1.0,
        };

        let spec = generator.generate("test-spec", &[analysis]);
        assert!(!spec.requirements.is_empty());
        assert_eq!(spec.status, SpecStatus::Draft);
    }

    #[test]
    fn test_markdown_output() {
        let mut generator = SpecGenerator::new();

        let analysis = FileAnalysis {
            path: "lib.rs".to_string(),
            language: "Rust".to_string(),
            imports: Vec::new(),
            functions: vec![FunctionInfo {
                name: "process".to_string(),
                visibility: Visibility::Public,
                params: Vec::new(),
                return_type: None,
                is_async: false,
                doc_comment: None,
                line_start: 1,
                line_end: 5,
                inferred_behavior: None,
            }],
            structs: Vec::new(),
            traits: Vec::new(),
            enums: Vec::new(),
            module_doc: None,
            total_lines: 10,
            code_lines: 8,
            confidence: 1.0,
        };

        let spec = generator.generate("my-feature", &[analysis]);
        let markdown = generator.to_markdown(&spec);

        assert!(markdown.contains("# my-feature Requirements"));
        assert!(markdown.contains("REQ-"));
        assert!(markdown.contains("Draft Status"));
    }
}
