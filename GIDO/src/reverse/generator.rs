//! # EARS Spec Generator - Core Logic
//!
//! 코드 분석 결과를 EARS 형식 스펙으로 변환하는 핵심 로직

use std::collections::HashMap;

use chrono::Local;

use crate::analyzers::{FileAnalysis, FunctionInfo, StructInfo, TraitInfo, Visibility};

use super::framework::{
    get_framework_patterns, is_boilerplate, is_utility_class, FrameworkFilter, FrameworkType,
};
use super::types::{
    ConfidenceBreakdown,
    // Phase 6: SDD-tool 개선 포인트
    Domain,
    DomainGroup,
    EarsPattern,
    ElementType,
    ExtractedSymbol,
    ExtractionResult,
    GeneratedRequirement,
    GeneratedSpec,
    RequirementCategory,
    RequirementSource,
    RequirementTier,
    Rfc2119Keyword,
    SpecStatus,
};

/// EARS 스펙 생성기
pub struct SpecGenerator {
    /// 카테고리별 다음 요구사항 ID
    next_ids: HashMap<RequirementCategory, u32>,
    /// 최소 신뢰도 임계값
    min_confidence: f64,
    /// 영문 출력 모드 (한글 문제시 사용)
    use_english: bool,
    /// 감지된 프레임워크 타입
    framework: FrameworkType,
    /// Phase 6: 감지된 도메인 목록
    detected_domains: HashMap<Domain, usize>,
    /// Phase 6: 테스트 파일 목록 (신뢰도 계산용)
    test_files: Vec<String>,
    /// 필터링된 보일러플레이트 수
    skipped_boilerplate: usize,
}

impl SpecGenerator {
    pub fn new() -> Self {
        let mut next_ids = HashMap::new();
        next_ids.insert(RequirementCategory::Functional, 1);
        next_ids.insert(RequirementCategory::Interface, 1);
        next_ids.insert(RequirementCategory::Data, 1);
        next_ids.insert(RequirementCategory::Performance, 1);
        next_ids.insert(RequirementCategory::Security, 1);
        next_ids.insert(RequirementCategory::Constraint, 1);

        Self {
            next_ids,
            min_confidence: 0.5,
            use_english: false,
            framework: FrameworkType::Generic,
            detected_domains: HashMap::new(),
            test_files: Vec::new(),
            skipped_boilerplate: 0,
        }
    }

    /// 필터링된 보일러플레이트 수 반환
    pub fn skipped_count(&self) -> usize {
        self.skipped_boilerplate
    }

    /// 프레임워크 감지 (파일 분석 결과 기반) - 50+ 프레임워크 지원
    pub fn detect_framework(&mut self, analyses: &[FileAnalysis]) {
        let mut scores: HashMap<FrameworkType, usize> = HashMap::new();
        let patterns = get_framework_patterns();

        for analysis in analyses {
            let path_lower = analysis.path.to_lowercase();

            for (framework, import_patterns, path_patterns) in &patterns {
                // 파일 경로에서 감지
                for pattern in path_patterns {
                    if path_lower.contains(pattern) {
                        *scores.entry(*framework).or_insert(0) += 1;
                    }
                }

                // import 문에서 감지
                for import in &analysis.imports {
                    let imp_lower = import.path.to_lowercase();
                    for pattern in import_patterns {
                        if imp_lower.contains(&pattern.to_lowercase()) {
                            *scores.entry(*framework).or_insert(0) += 3; // import는 더 높은 가중치
                        }
                    }
                }
            }
        }

        // 가장 높은 점수의 프레임워크 선택 (최소 5점 이상)
        if let Some((framework, score)) = scores.iter().max_by_key(|(_, s)| *s) {
            if *score >= 5 {
                self.framework = *framework;
            }
        }
    }

    /// 현재 감지된 프레임워크 반환
    pub fn detected_framework(&self) -> FrameworkType {
        self.framework
    }

    // ========================================================================
    // Phase 6: 도메인 자동 감지
    // ========================================================================

    /// 도메인 자동 감지 (파일 경로 기반)
    pub fn detect_domains(&mut self, analyses: &[FileAnalysis]) {
        self.detected_domains.clear();
        self.test_files.clear();

        for analysis in analyses {
            let domain = Domain::from_path(&analysis.path);
            *self.detected_domains.entry(domain).or_insert(0) += 1;

            // 테스트 파일 추적
            if domain == Domain::Test {
                self.test_files.push(analysis.path.clone());
            }
        }
    }

    /// 감지된 도메인 목록 반환
    pub fn detected_domains(&self) -> Vec<(Domain, usize)> {
        let mut domains: Vec<_> = self
            .detected_domains
            .iter()
            .map(|(d, c)| (*d, *c))
            .collect();
        domains.sort_by_key(|(_, count)| std::cmp::Reverse(*count)); // 파일 수 내림차순
        domains
    }

    /// 주요 도메인 반환 (가장 많은 파일을 가진 도메인)
    pub fn primary_domain(&self) -> Domain {
        self.detected_domains
            .iter()
            .filter(|(d, _)| **d != Domain::Test && **d != Domain::Utility)
            .max_by_key(|(_, count)| *count)
            .map(|(d, _)| *d)
            .unwrap_or(Domain::Other)
    }

    /// 요구사항을 도메인별로 그룹화
    pub fn group_by_domain(&self, spec: &GeneratedSpec) -> Vec<DomainGroup> {
        let mut groups: HashMap<Domain, Vec<GeneratedRequirement>> = HashMap::new();

        for req in &spec.requirements {
            let domain = Domain::from_path(&req.source.file);
            groups.entry(domain).or_default().push(req.clone());
        }

        let mut result: Vec<DomainGroup> = groups
            .into_iter()
            .map(|(domain, requirements)| {
                let file_count = self.detected_domains.get(&domain).copied().unwrap_or(0);
                DomainGroup {
                    domain,
                    requirements,
                    file_count,
                }
            })
            .collect();

        // 요구사항 수 내림차순 정렬
        result.sort_by_key(|domain| std::cmp::Reverse(domain.requirements.len()));
        result
    }

    // ========================================================================
    // Phase 6: 세분화된 신뢰도 계산
    // ========================================================================

    /// 상세 신뢰도 계산 (SDD-tool 방식: 구조 30%, 문서 25%, 테스트 25%, 네이밍 20%)
    fn calculate_detailed_confidence(
        &self,
        func: &FunctionInfo,
        file_path: &str,
    ) -> ConfidenceBreakdown {
        let mut breakdown = ConfidenceBreakdown::new();

        // 1. 구조 분석 (30%) - 타입 정보 완성도
        breakdown.structure = self.score_structure(func);

        // 2. 문서화 (25%) - doc comment 존재 및 품질
        breakdown.documentation = self.score_documentation(func);

        // 3. 테스트 (25%) - 관련 테스트 존재 여부
        breakdown.testing = self.score_testing(func, file_path);

        // 4. 네이밍 (20%) - 명명 규칙 준수
        breakdown.naming = self.score_naming(func);

        breakdown
    }

    /// 구조 점수 계산 (타입 정보 완성도)
    fn score_structure(&self, func: &FunctionInfo) -> f64 {
        let mut score: f64 = 0.3; // 기본점수

        // 반환 타입 있음
        if func.return_type.is_some() {
            score += 0.25;
        }

        // 파라미터 있음
        if !func.params.is_empty() {
            score += 0.15;
            // 모든 파라미터에 타입 정보가 있으면 추가 점수
            let typed_params = func
                .params
                .iter()
                .filter(|p| p.type_annotation.is_some())
                .count();
            if typed_params == func.params.len() {
                score += 0.2;
            } else if typed_params > 0 {
                score += 0.1;
            }
        } else {
            // 파라미터 없는 getter/checker 함수
            score += 0.1;
        }

        score.min(1.0)
    }

    /// 문서화 점수 계산
    fn score_documentation(&self, func: &FunctionInfo) -> f64 {
        match &func.doc_comment {
            Some(doc) => {
                let mut score: f64 = 0.5; // doc comment 존재 기본 점수

                // 문서 길이에 따른 추가 점수
                if doc.len() > 50 {
                    score += 0.2;
                }
                if doc.len() > 100 {
                    score += 0.15;
                }

                // 예제 코드 포함 여부
                if doc.contains("```") || doc.contains("# Example") {
                    score += 0.15;
                }

                score.min(1.0)
            }
            None => 0.0,
        }
    }

    /// 테스트 점수 계산
    fn score_testing(&self, func: &FunctionInfo, file_path: &str) -> f64 {
        // 테스트 파일 자체는 테스트 점수 만점
        if file_path.contains("test") || file_path.contains("spec") {
            return 1.0;
        }

        // 관련 테스트 파일 존재 여부 확인
        let func_name_lower = func.name.to_lowercase();
        let has_related_test = self.test_files.iter().any(|test_path| {
            let test_lower = test_path.to_lowercase();
            // 함수명이 테스트 파일에 포함되어 있거나
            // 모듈명이 일치하는 테스트 파일이 있으면
            test_lower.contains(&func_name_lower)
                || test_lower.contains(
                    &file_path
                        .replace(".rs", "")
                        .replace(".py", "")
                        .replace(".ts", ""),
                )
        });

        if has_related_test {
            0.8
        } else if !self.test_files.is_empty() {
            // 프로젝트에 테스트가 있으면 기본 점수
            0.3
        } else {
            0.0
        }
    }

    /// 네이밍 점수 계산
    fn score_naming(&self, func: &FunctionInfo) -> f64 {
        let name = &func.name;
        let name_lower = name.to_lowercase();
        let mut score: f64 = 0.3; // 기본점수

        // 적절한 길이 (5-30자)
        if name.len() >= 5 && name.len() <= 30 {
            score += 0.2;
        } else if name.len() >= 3 && name.len() <= 40 {
            score += 0.1;
        }

        // 좋은 동사 접두사
        let good_prefixes = [
            "get", "set", "create", "update", "delete", "find", "search", "validate", "process",
            "handle", "send", "receive", "is_", "has_", "can_", "should_", "with_", "from_", "to_",
            "into_", "as_",
        ];
        if good_prefixes.iter().any(|p| name_lower.starts_with(p)) {
            score += 0.3;
        }

        // snake_case 또는 camelCase 준수
        let is_snake = name
            .chars()
            .all(|c| c.is_lowercase() || c == '_' || c.is_numeric());
        let is_camel = name
            .chars()
            .next()
            .map(|c| c.is_lowercase())
            .unwrap_or(false)
            && !name.contains('_');
        if is_snake || is_camel {
            score += 0.2;
        }

        score.min(1.0)
    }

    // ========================================================================
    // Phase 6: 심볼 추출 전용 모드 (extract-only)
    // ========================================================================

    /// 심볼만 추출 (스펙 생성 없이)
    pub fn extract_symbols(
        &mut self,
        spec_name: &str,
        analyses: &[FileAnalysis],
    ) -> ExtractionResult {
        let mut symbols = Vec::new();

        // 도메인 먼저 감지
        self.detect_domains(analyses);

        for analysis in analyses {
            let file_domain = Domain::from_path(&analysis.path);

            // 함수 추출
            for func in &analysis.functions {
                if func.visibility == Visibility::Public {
                    let signature = func
                        .return_type
                        .as_ref()
                        .map(|ret| format!("fn {}(...) -> {}", func.name, ret))
                        .or_else(|| Some(format!("fn {}(...)", func.name)));

                    symbols.push(ExtractedSymbol {
                        name: func.name.clone(),
                        kind: ElementType::Function,
                        file: analysis.path.clone(),
                        line: func.line_start,
                        domain: Domain::from_function_name(&func.name),
                        visibility: "public".to_string(),
                        signature,
                        doc_comment: func.doc_comment.clone(),
                    });
                }
            }

            // 구조체 추출
            for struct_info in &analysis.structs {
                if struct_info.visibility == Visibility::Public {
                    symbols.push(ExtractedSymbol {
                        name: struct_info.name.clone(),
                        kind: ElementType::Struct,
                        file: analysis.path.clone(),
                        line: struct_info.line_start,
                        domain: file_domain,
                        visibility: "public".to_string(),
                        signature: Some(format!(
                            "struct {} {{ {} fields }}",
                            struct_info.name,
                            struct_info.fields.len()
                        )),
                        doc_comment: struct_info.doc_comment.clone(),
                    });

                    // 메서드 추출
                    for method in &struct_info.methods {
                        if method.visibility == Visibility::Public {
                            symbols.push(ExtractedSymbol {
                                name: format!("{}::{}", struct_info.name, method.name),
                                kind: ElementType::Method,
                                file: analysis.path.clone(),
                                line: method.line_start,
                                domain: Domain::from_function_name(&method.name),
                                visibility: "public".to_string(),
                                signature: method
                                    .return_type
                                    .as_ref()
                                    .map(|ret| format!("fn {}(...) -> {}", method.name, ret)),
                                doc_comment: method.doc_comment.clone(),
                            });
                        }
                    }
                }
            }

            // 트레이트 추출
            for trait_info in &analysis.traits {
                if trait_info.visibility == Visibility::Public {
                    symbols.push(ExtractedSymbol {
                        name: trait_info.name.clone(),
                        kind: ElementType::Trait,
                        file: analysis.path.clone(),
                        line: trait_info.line_start,
                        domain: file_domain,
                        visibility: "public".to_string(),
                        signature: Some(format!(
                            "trait {} {{ {} methods }}",
                            trait_info.name,
                            trait_info.methods.len()
                        )),
                        doc_comment: trait_info.doc_comment.clone(),
                    });
                }
            }

            // Enum 추출
            for enum_info in &analysis.enums {
                if enum_info.visibility == Visibility::Public {
                    symbols.push(ExtractedSymbol {
                        name: enum_info.name.clone(),
                        kind: ElementType::Enum,
                        file: analysis.path.clone(),
                        line: enum_info.line_start,
                        domain: file_domain,
                        visibility: "public".to_string(),
                        signature: Some(format!(
                            "enum {} {{ {} variants }}",
                            enum_info.name,
                            enum_info.variants.len()
                        )),
                        doc_comment: enum_info.doc_comment.clone(),
                    });
                }
            }
        }

        let domains: Vec<Domain> = self.detected_domains.keys().copied().collect();

        ExtractionResult {
            spec_name: spec_name.to_string(),
            symbols,
            domains,
            file_count: analyses.len(),
            total_symbols: 0, // will be set below
            extracted_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        }
        .with_total()
    }

    // ========================================================================
    // Phase 6: 증분 업데이트 (merge 모드)
    // ========================================================================

    /// 기존 스펙과 병합 (새 요소만 추가)
    pub fn merge_with_existing(
        &self,
        existing: &GeneratedSpec,
        new_spec: &GeneratedSpec,
    ) -> GeneratedSpec {
        let mut merged_requirements = existing.requirements.clone();

        // 기존 요구사항의 소스 위치 집합
        let existing_sources: std::collections::HashSet<_> = existing
            .requirements
            .iter()
            .map(|r| (&r.source.file, &r.source.element_name))
            .collect();

        // 새 요구사항 중 기존에 없는 것만 추가
        for req in &new_spec.requirements {
            let key = (&req.source.file, &req.source.element_name);
            if !existing_sources.contains(&key) {
                merged_requirements.push(req.clone());
            }
        }

        // 병합된 파일 목록
        let mut merged_files: Vec<String> = existing.analyzed_files.clone();
        for file in &new_spec.analyzed_files {
            if !merged_files.contains(file) {
                merged_files.push(file.clone());
            }
        }

        // 전체 신뢰도 재계산
        let overall_confidence = if merged_requirements.is_empty() {
            0.0
        } else {
            merged_requirements
                .iter()
                .map(|r| r.confidence)
                .sum::<f64>()
                / merged_requirements.len() as f64
        };

        GeneratedSpec {
            name: existing.name.clone(),
            requirements: merged_requirements,
            overall_confidence,
            analyzed_files: merged_files,
            generated_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            status: existing.status,
        }
    }

    /// 최소 신뢰도 설정
    pub fn with_min_confidence(mut self, confidence: f64) -> Self {
        self.min_confidence = confidence;
        self
    }

    /// 영문 출력 모드 설정
    pub fn with_english(mut self, use_english: bool) -> Self {
        self.use_english = use_english;
        self
    }

    /// 영문 모드 여부 반환
    pub fn is_english(&self) -> bool {
        self.use_english
    }

    /// 다음 ID 생성
    fn next_id(&mut self, category: RequirementCategory) -> String {
        let id = *self.next_ids.get(&category).unwrap_or(&1);
        self.next_ids.insert(category, id + 1);
        format!("{}-{:03}", category.prefix(), id)
    }

    /// 키워드 기반 티어 결정
    fn determine_tier(&self, keyword: Rfc2119Keyword, confidence: f64) -> RequirementTier {
        match keyword {
            Rfc2119Keyword::Must | Rfc2119Keyword::MustNot => {
                if confidence >= 0.8 {
                    RequirementTier::Mvp
                } else {
                    RequirementTier::Core
                }
            }
            Rfc2119Keyword::Should | Rfc2119Keyword::ShouldNot => RequirementTier::Core,
            Rfc2119Keyword::May => RequirementTier::Product,
        }
    }

    /// 함수 이름 기반 카테고리 결정
    fn determine_category(&self, func: &FunctionInfo) -> RequirementCategory {
        let name = func.name.to_lowercase();

        // 보안 관련
        if name.contains("auth")
            || name.contains("secure")
            || name.contains("encrypt")
            || name.contains("password")
            || name.contains("token")
            || name.contains("permission")
        {
            return RequirementCategory::Security;
        }

        // 인터페이스 관련
        if name.starts_with("handle_")
            || name.starts_with("on_")
            || name.contains("_handler")
            || name.contains("controller")
            || name.contains("endpoint")
            || name.contains("api")
        {
            return RequirementCategory::Interface;
        }

        // 데이터 관련
        if name.contains("save")
            || name.contains("load")
            || name.contains("store")
            || name.contains("fetch")
            || name.contains("query")
            || name.contains("database")
            || name.contains("dao")
            || name.contains("repository")
        {
            return RequirementCategory::Data;
        }

        // 성능 관련
        if name.contains("cache")
            || name.contains("optimize")
            || name.contains("batch")
            || name.contains("async")
            || name.contains("parallel")
        {
            return RequirementCategory::Performance;
        }

        // 기본: 기능 요구사항
        RequirementCategory::Functional
    }

    /// 다중 파일 분석 결과에서 스펙 생성
    pub fn generate(&mut self, spec_name: &str, analyses: &[FileAnalysis]) -> GeneratedSpec {
        let mut requirements = Vec::new();
        self.skipped_boilerplate = 0;

        // Phase 6: 프레임워크 및 도메인 자동 감지
        self.detect_framework(analyses);
        self.detect_domains(analyses);
        let filter = FrameworkFilter::new(self.framework);

        for analysis in analyses {
            // 유틸리티 클래스 경로 필터링
            let is_util_class = is_utility_class(&analysis.path);

            // Public 함수에서 요구사항 추출
            for func in &analysis.functions {
                if func.visibility == Visibility::Public {
                    // 유틸리티 클래스의 모든 메서드는 스킵
                    if is_util_class {
                        self.skipped_boilerplate += 1;
                        continue;
                    }
                    // 프레임워크 특화 필터링
                    if self.framework.has_special_filter()
                        && filter.is_skippable(&analysis.path, func)
                    {
                        self.skipped_boilerplate += 1;
                        continue;
                    }
                    // 보일러플레이트 필터링
                    if is_boilerplate(func) {
                        self.skipped_boilerplate += 1;
                        continue;
                    }
                    if let Some(req) =
                        self.generate_function_requirement(func, &analysis.path, false)
                    {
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
                    if let Some(req) = self.generate_struct_requirement(struct_info, &analysis.path)
                    {
                        if req.confidence >= self.min_confidence {
                            requirements.push(req);
                        }
                    }

                    // 메서드 요구사항
                    for method in &struct_info.methods {
                        if method.visibility == Visibility::Public {
                            // 유틸리티 클래스는 스킵
                            if is_util_class {
                                self.skipped_boilerplate += 1;
                                continue;
                            }
                            // 프레임워크 특화 필터링
                            if self.framework.has_special_filter()
                                && filter.is_skippable(&analysis.path, method)
                            {
                                self.skipped_boilerplate += 1;
                                continue;
                            }
                            // 보일러플레이트 필터링
                            if is_boilerplate(method) {
                                self.skipped_boilerplate += 1;
                                continue;
                            }
                            if let Some(req) =
                                self.generate_function_requirement(method, &analysis.path, true)
                            {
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
        // 카테고리 결정
        let category = self.determine_category(func);
        let id = self.next_id(category);

        // 동작 추론 (영어 모드일 때는 항상 영어로 재추론)
        let behavior = if self.use_english {
            self.infer_behavior_en(func)
        } else {
            func.inferred_behavior
                .as_ref()
                .map(|b| b.to_string())
                .unwrap_or_else(|| self.infer_behavior_kr(func))
        };

        // EARS 텍스트 생성
        let (text, keyword, confidence) = self.build_ears_text(func, &behavior, is_method);

        // 티어 결정
        let tier = self.determine_tier(keyword, confidence);

        Some(GeneratedRequirement {
            id,
            text,
            keyword,
            confidence,
            source: RequirementSource {
                file: file.to_string(),
                line_start: func.line_start,
                line_end: func.line_end,
                element_type: if is_method {
                    ElementType::Method
                } else {
                    ElementType::Function
                },
                element_name: func.name.clone(),
            },
            category,
            tier,
        })
    }

    /// 구조체에서 요구사항 생성
    fn generate_struct_requirement(
        &mut self,
        struct_info: &StructInfo,
        file: &str,
    ) -> Option<GeneratedRequirement> {
        let category = RequirementCategory::Data;
        let id = self.next_id(category);

        let text = if self.use_english {
            format!(
                "THE SYSTEM SHALL provide `{}` data structure with {} fields for managing {}",
                struct_info.name,
                struct_info.fields.len(),
                struct_info.name.to_lowercase()
            )
        } else {
            format!(
                "THE SYSTEM SHALL `{}` 데이터 구조체를 제공하며, {} 개의 필드로 {} 데이터를 관리해야 한다",
                struct_info.name,
                struct_info.fields.len(),
                struct_info.name
            )
        };

        let confidence = if struct_info.doc_comment.is_some() {
            0.8
        } else {
            0.6
        };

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
            category,
            tier: RequirementTier::Core,
        })
    }

    /// Trait에서 요구사항 생성
    fn generate_trait_requirements(
        &mut self,
        trait_info: &TraitInfo,
        file: &str,
    ) -> Vec<GeneratedRequirement> {
        let mut reqs = Vec::new();

        // Trait 자체의 요구사항
        let category = RequirementCategory::Interface;
        let id = self.next_id(category);

        let text = if self.use_english {
            format!(
                "THE SYSTEM SHALL implement `{}` interface defining {} methods",
                trait_info.name,
                trait_info.methods.len()
            )
        } else {
            format!(
                "THE SYSTEM SHALL `{}` 인터페이스를 구현하며, {} 개의 메서드를 정의해야 한다",
                trait_info.name,
                trait_info.methods.len()
            )
        };

        let confidence = if trait_info.doc_comment.is_some() {
            0.8
        } else {
            0.65
        };

        reqs.push(GeneratedRequirement {
            id,
            text,
            keyword: Rfc2119Keyword::Must,
            confidence,
            source: RequirementSource {
                file: file.to_string(),
                line_start: trait_info.line_start,
                line_end: trait_info.line_end,
                element_type: ElementType::Trait,
                element_name: trait_info.name.clone(),
            },
            category,
            tier: RequirementTier::Core,
        });

        reqs
    }

    /// 향상된 신뢰도 계산 (Phase 6: 세분화된 신뢰도 사용)
    fn calculate_enhanced_confidence(&self, func: &FunctionInfo) -> f64 {
        // 기본 계산 (하위 호환성)
        let mut score = 0.5;

        // 1. 문서화 여부
        if func.doc_comment.is_some() {
            score += 0.15;
        }

        // 2. 추론된 동작 여부
        if func.inferred_behavior.is_some() {
            score += 0.1;
        }

        // 3. 함수 시그니처 완성도
        if func.return_type.is_some() {
            score += 0.05;
        }
        if !func.params.is_empty() {
            score += 0.03;
            if func.params.iter().any(|p| p.type_annotation.is_some()) {
                score += 0.02;
            }
        }

        // 4. 함수명 품질
        let name_lower = func.name.to_lowercase();
        if func.name.len() >= 5 && func.name.len() <= 30 {
            score += 0.02;
        }

        // 5. 공개 API 패턴
        let good_prefixes = [
            "get", "set", "create", "update", "delete", "find", "search", "validate", "process",
            "handle", "send", "receive",
        ];
        if good_prefixes.iter().any(|p| name_lower.starts_with(p)) {
            score += 0.03;
        }

        // 6. 프레임워크별 패턴 보너스
        score += self.framework_pattern_bonus(func);

        score.min(1.0)
    }

    /// 향상된 신뢰도 계산 (상세 breakdown 포함)
    pub fn calculate_confidence_with_breakdown(
        &self,
        func: &FunctionInfo,
        file_path: &str,
    ) -> (f64, ConfidenceBreakdown) {
        let breakdown = self.calculate_detailed_confidence(func, file_path);
        (breakdown.total(), breakdown)
    }

    /// 프레임워크별 패턴 보너스
    fn framework_pattern_bonus(&self, func: &FunctionInfo) -> f64 {
        let name_lower = func.name.to_lowercase();
        let mut score: f64 = 0.0;

        match self.framework {
            FrameworkType::SpringBoot | FrameworkType::SpringMvc | FrameworkType::EgovFrame => {
                // Spring 패턴: Service, Controller 메서드
                let spring_patterns = ["service", "controller", "repository"];
                if spring_patterns.iter().any(|p| name_lower.contains(p)) {
                    score += 0.02;
                }
            }
            FrameworkType::Django | FrameworkType::Flask | FrameworkType::FastApi => {
                // Python 웹 패턴: view, api 함수
                let py_patterns = ["view", "api", "endpoint", "route"];
                if py_patterns.iter().any(|p| name_lower.contains(p)) {
                    score += 0.02;
                }
            }
            FrameworkType::React | FrameworkType::Nextjs | FrameworkType::Vue => {
                // 프론트엔드: 컴포넌트, 훅
                let fe_patterns = ["component", "hook", "use", "render"];
                if fe_patterns.iter().any(|p| name_lower.contains(p)) {
                    score += 0.02;
                }
            }
            _ => {
                // 일반적인 좋은 패턴 (함수명이 충분히 길고 의미있으면)
                if name_lower.len() >= 8
                    && !name_lower.contains("temp")
                    && !name_lower.contains("test")
                {
                    score += 0.01;
                }
            }
        }

        // 어노테이션/데코레이터 힌트 (doc comment에서 추론)
        if let Some(doc) = &func.doc_comment {
            let doc_lower = doc.to_lowercase();
            let annotations = [
                "@controller",
                "@service",
                "@repository",
                "@component",
                "@transactional",
                "@requestmapping",
                "@getmapping",
                "@postmapping",
                "@api",
                "@endpoint",
                "@route",
                "@handler",
            ];
            if annotations.iter().any(|a| doc_lower.contains(a)) {
                score += 0.01;
            }
        }

        score.min(0.03)
    }

    /// 시그니처에서 동작 추론
    #[allow(dead_code)]
    fn infer_behavior_from_signature(&self, func: &FunctionInfo) -> String {
        if self.use_english {
            self.infer_behavior_en(func)
        } else {
            self.infer_behavior_kr(func)
        }
    }

    pub(crate) fn infer_behavior_en(&self, func: &FunctionInfo) -> String {
        // 반환 타입 기반 추론
        if let Some(ret) = &func.return_type {
            if ret.contains("Result") {
                return "return result and handle errors".to_string();
            }
            if ret.contains("Option") {
                return "return optional value".to_string();
            }
            if ret.contains("Vec") || ret.contains("Iterator") || ret.contains("List") {
                return "return collection".to_string();
            }
            if ret == "bool" || ret == "boolean" {
                return "check condition".to_string();
            }
            if ret == "()" || ret == "void" || ret == "Self" {
                return "perform operation".to_string();
            }
        }

        // 함수명 기반 추론
        let name = func.name.to_lowercase();
        if name.starts_with("get") || name.starts_with("find") || name.starts_with("select") {
            return "retrieve data".to_string();
        }
        if name.starts_with("set") || name.starts_with("update") {
            return "update data".to_string();
        }
        if name.starts_with("create") || name.starts_with("insert") || name.starts_with("add") {
            return "create new resource".to_string();
        }
        if name.starts_with("delete") || name.starts_with("remove") {
            return "delete resource".to_string();
        }
        if name.starts_with("validate") || name.starts_with("check") {
            return "validate input".to_string();
        }

        // 파라미터 기반 추론
        if func.params.is_empty() {
            return "retrieve value or return state".to_string();
        }

        format!("perform {} operation", func.name)
    }

    pub(crate) fn infer_behavior_kr(&self, func: &FunctionInfo) -> String {
        // 반환 타입 기반 추론
        if let Some(ret) = &func.return_type {
            if ret.contains("Result") {
                return "결과를 반환하고 오류를 처리".to_string();
            }
            if ret.contains("Option") {
                return "선택적 값을 반환".to_string();
            }
            if ret.contains("Vec") || ret.contains("Iterator") || ret.contains("List") {
                return "컬렉션을 반환".to_string();
            }
            if ret == "bool" || ret == "boolean" {
                return "조건을 확인".to_string();
            }
            if ret == "()" || ret == "void" || ret == "Self" {
                return "작업을 수행".to_string();
            }
        }

        // 함수명 기반 추론
        let name = func.name.to_lowercase();
        if name.starts_with("get") || name.starts_with("find") || name.starts_with("select") {
            return "데이터를 조회".to_string();
        }
        if name.starts_with("set") || name.starts_with("update") {
            return "데이터를 수정".to_string();
        }
        if name.starts_with("create") || name.starts_with("insert") || name.starts_with("add") {
            return "새 리소스를 생성".to_string();
        }
        if name.starts_with("delete") || name.starts_with("remove") {
            return "리소스를 삭제".to_string();
        }
        if name.starts_with("validate") || name.starts_with("check") {
            return "입력을 검증".to_string();
        }

        // 파라미터 기반 추론
        if func.params.is_empty() {
            return "값을 조회하거나 상태를 반환".to_string();
        }

        format!("{} 작업을 수행", func.name)
    }

    /// EARS 형식 텍스트 빌드
    fn build_ears_text(
        &self,
        func: &FunctionInfo,
        behavior: &str,
        is_method: bool,
    ) -> (String, Rfc2119Keyword, f64) {
        // 향상된 신뢰도 계산
        let confidence = self.calculate_enhanced_confidence(func);

        // EARS 패턴 결정
        let (pattern, keyword) = self.determine_ears_pattern(func);

        // 파라미터 설명 생성
        let param_desc = if func.params.is_empty() {
            String::new()
        } else {
            let params: Vec<String> = func
                .params
                .iter()
                .map(|p| {
                    if let Some(ty) = &p.type_annotation {
                        format!("{}: {}", p.name, ty)
                    } else {
                        p.name.clone()
                    }
                })
                .collect();
            if self.use_english {
                format!(" with parameters [{}]", params.join(", "))
            } else {
                format!(" (입력: {})", params.join(", "))
            }
        };

        // 반환 타입 설명
        let return_desc = func
            .return_type
            .as_ref()
            .map(|t| format!(" -> {}", t))
            .unwrap_or_default();

        // EARS 텍스트 생성
        let text = if self.use_english {
            self.build_ears_text_en(
                func,
                behavior,
                is_method,
                &pattern,
                &param_desc,
                &return_desc,
            )
        } else {
            self.build_ears_text_kr(
                func,
                behavior,
                is_method,
                &pattern,
                &param_desc,
                &return_desc,
            )
        };

        (text, keyword, confidence.min(1.0))
    }

    fn build_ears_text_en(
        &self,
        func: &FunctionInfo,
        behavior: &str,
        _is_method: bool,
        pattern: &EarsPattern,
        param_desc: &str,
        return_desc: &str,
    ) -> String {
        match pattern {
            EarsPattern::Ubiquitous => {
                format!(
                    "THE SYSTEM SHALL {}{} via `{}`{}",
                    behavior, param_desc, func.name, return_desc
                )
            }
            EarsPattern::EventDriven => {
                let trigger = self.infer_trigger_en(&func.name);
                format!(
                    "WHEN {}, THE SYSTEM SHALL {} via `{}`{}",
                    trigger, behavior, func.name, return_desc
                )
            }
            EarsPattern::StateDriven => {
                let state = self.infer_state_condition_en(&func.name);
                format!(
                    "WHILE {}, THE SYSTEM SHALL {} via `{}`{}",
                    state, behavior, func.name, return_desc
                )
            }
            EarsPattern::Optional => {
                format!(
                    "THE SYSTEM MAY {}{} via `{}`{}",
                    behavior, param_desc, func.name, return_desc
                )
            }
        }
    }

    fn build_ears_text_kr(
        &self,
        func: &FunctionInfo,
        behavior: &str,
        is_method: bool,
        pattern: &EarsPattern,
        param_desc: &str,
        return_desc: &str,
    ) -> String {
        let element_type = if is_method { "메서드" } else { "함수" };
        match pattern {
            EarsPattern::Ubiquitous => {
                format!(
                    "THE SYSTEM SHALL `{}`{} {}를 통해 {}해야 한다{}",
                    func.name, element_type, param_desc, behavior, return_desc
                )
            }
            EarsPattern::EventDriven => {
                let trigger = self.infer_trigger(&func.name);
                format!(
                    "WHEN {}, THE SYSTEM SHALL `{}`를 호출하여 {}해야 한다{}",
                    trigger, func.name, behavior, return_desc
                )
            }
            EarsPattern::StateDriven => {
                let state = self.infer_state_condition(&func.name);
                format!(
                    "WHILE {}, THE SYSTEM SHALL `{}`를 통해 {}해야 한다{}",
                    state, func.name, behavior, return_desc
                )
            }
            EarsPattern::Optional => {
                format!(
                    "THE SYSTEM MAY `{}`{} {}를 통해 {}할 수 있다{}",
                    func.name, element_type, param_desc, behavior, return_desc
                )
            }
        }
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

    /// 트리거 추론 (한글)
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

    /// 트리거 추론 (영문)
    fn infer_trigger_en(&self, func_name: &str) -> String {
        if func_name.contains("click") {
            "user clicks".to_string()
        } else if func_name.contains("submit") {
            "form is submitted".to_string()
        } else if func_name.contains("load") {
            "data is loaded".to_string()
        } else if func_name.contains("error") {
            "error occurs".to_string()
        } else if func_name.contains("connect") {
            "connection is established".to_string()
        } else if func_name.contains("disconnect") {
            "connection is closed".to_string()
        } else if func_name.contains("request") {
            "request is received".to_string()
        } else {
            format!("{} event occurs", func_name)
        }
    }

    /// 상태 조건 추론 (한글)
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

    /// 상태 조건 추론 (영문)
    fn infer_state_condition_en(&self, func_name: &str) -> String {
        if func_name.contains("active") {
            "system is active".to_string()
        } else if func_name.contains("running") {
            "process is running".to_string()
        } else if func_name.contains("connected") {
            "connection is maintained".to_string()
        } else {
            format!("{} state is active", func_name)
        }
    }
}

impl Default for SpecGenerator {
    fn default() -> Self {
        Self::new()
    }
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
    fn test_tier_assignment() {
        let mut generator = SpecGenerator::new();

        let analysis = FileAnalysis {
            path: "test.rs".to_string(),
            language: "Rust".to_string(),
            imports: Vec::new(),
            functions: vec![FunctionInfo {
                name: "important_function".to_string(),
                visibility: Visibility::Public,
                params: Vec::new(),
                return_type: None,
                is_async: false,
                doc_comment: Some("Important documented function".to_string()),
                line_start: 1,
                line_end: 5,
                inferred_behavior: Some("perform critical operation".to_string()),
            }],
            structs: Vec::new(),
            traits: Vec::new(),
            enums: Vec::new(),
            module_doc: None,
            total_lines: 10,
            code_lines: 8,
            confidence: 1.0,
        };

        let spec = generator.generate("test-spec", &[analysis]);

        // 높은 신뢰도 함수는 MVP 티어로 할당되어야 함
        assert!(!spec.requirements.is_empty());
        let req = &spec.requirements[0];
        assert!(req.confidence >= 0.5);
        assert_eq!(req.tier, RequirementTier::Core);
    }
}
