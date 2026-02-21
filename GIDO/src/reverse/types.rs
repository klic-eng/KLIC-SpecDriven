//! # EARS Spec Generator Types
//!
//! 스펙 생성에 사용되는 타입 및 열거형 정의

/// 요구사항 카테고리 (G-* ID prefix)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequirementCategory {
    /// 기능 요구사항 (G-SFR-*)
    Functional,
    /// 인터페이스 요구사항 (G-INR-*)
    Interface,
    /// 데이터 요구사항 (G-DAR-*)
    Data,
    /// 성능 요구사항 (G-PRR-*)
    Performance,
    /// 보안 요구사항 (G-SER-*)
    Security,
    /// 제약 조건 (G-CNR-*)
    Constraint,
}

impl RequirementCategory {
    pub fn prefix(&self) -> &'static str {
        match self {
            RequirementCategory::Functional => "G-SFR",
            RequirementCategory::Interface => "G-INR",
            RequirementCategory::Data => "G-DAR",
            RequirementCategory::Performance => "G-PRR",
            RequirementCategory::Security => "G-SER",
            RequirementCategory::Constraint => "G-CNR",
        }
    }

    pub fn section_name(&self) -> &'static str {
        match self {
            RequirementCategory::Functional => "Functional Requirements",
            RequirementCategory::Interface => "Interface Requirements",
            RequirementCategory::Data => "Data Requirements",
            RequirementCategory::Performance => "Performance Requirements",
            RequirementCategory::Security => "Security Requirements",
            RequirementCategory::Constraint => "Constraints",
        }
    }

    pub fn section_name_kr(&self) -> &'static str {
        match self {
            RequirementCategory::Functional => "기능 요구사항",
            RequirementCategory::Interface => "인터페이스 요구사항",
            RequirementCategory::Data => "데이터 요구사항",
            RequirementCategory::Performance => "성능 요구사항",
            RequirementCategory::Security => "보안 요구사항",
            RequirementCategory::Constraint => "제약 조건",
        }
    }
}

/// 요구사항 티어
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequirementTier {
    /// 🟢 MVP - 최소 기능, 필수 구현
    Mvp,
    /// 🔵 Core - 핵심 기능, 1차 출시
    Core,
    /// 🟡 Product - 제품 기능, 차후 추가
    Product,
    /// 🔴 RFP - 제안서 수준, 미래 계획
    Rfp,
}

impl RequirementTier {
    pub fn icon(&self) -> &'static str {
        match self {
            RequirementTier::Mvp => "🟢",
            RequirementTier::Core => "🔵",
            RequirementTier::Product => "🟡",
            RequirementTier::Rfp => "🔴",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            RequirementTier::Mvp => "MVP",
            RequirementTier::Core => "Core",
            RequirementTier::Product => "Product",
            RequirementTier::Rfp => "RFP",
        }
    }
}

/// 생성된 요구사항
#[derive(Debug, Clone)]
pub struct GeneratedRequirement {
    /// 요구사항 ID (예: G-SFR-001)
    pub id: String,
    /// EARS 형식 요구사항 텍스트
    pub text: String,
    /// RFC 2119 키워드 (MUST, SHOULD, MAY)
    pub keyword: Rfc2119Keyword,
    /// 신뢰도 점수 (0.0 - 1.0)
    pub confidence: f64,
    /// 소스 정보
    pub source: RequirementSource,
    /// 요구사항 카테고리
    pub category: RequirementCategory,
    /// 요구사항 티어
    pub tier: RequirementTier,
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

/// EARS 패턴 유형
#[derive(Debug, Clone, Copy)]
pub enum EarsPattern {
    /// 항상 적용 (THE SYSTEM SHALL)
    Ubiquitous,
    /// 이벤트 기반 (WHEN ... THE SYSTEM SHALL)
    EventDriven,
    /// 상태 기반 (WHILE ... THE SYSTEM SHALL)
    StateDriven,
    /// 선택적 (THE SYSTEM MAY)
    Optional,
}

// ============================================================================
// Phase 6: SDD-tool 개선 포인트 도입
// ============================================================================

/// 도메인 유형 (자동 감지)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Domain {
    /// 인증/인가 (auth, login, permission, token)
    Auth,
    /// API/엔드포인트 (api, endpoint, controller, route)
    Api,
    /// 데이터/저장소 (data, repository, database, store)
    Data,
    /// UI/프론트엔드 (ui, view, component, page)
    Ui,
    /// 비즈니스 로직 (service, business, domain)
    Business,
    /// 유틸리티 (util, helper, common)
    Utility,
    /// 설정/구성 (config, settings, env)
    Config,
    /// 테스트 (test, spec, mock)
    Test,
    /// 인프라/DevOps (infra, deploy, ci, docker)
    Infra,
    /// 기타/미분류
    Other,
}

impl Domain {
    pub fn as_str(&self) -> &'static str {
        match self {
            Domain::Auth => "auth",
            Domain::Api => "api",
            Domain::Data => "data",
            Domain::Ui => "ui",
            Domain::Business => "business",
            Domain::Utility => "utility",
            Domain::Config => "config",
            Domain::Test => "test",
            Domain::Infra => "infra",
            Domain::Other => "other",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Domain::Auth => "Authentication & Authorization",
            Domain::Api => "API & Endpoints",
            Domain::Data => "Data & Storage",
            Domain::Ui => "UI & Frontend",
            Domain::Business => "Business Logic",
            Domain::Utility => "Utilities",
            Domain::Config => "Configuration",
            Domain::Test => "Testing",
            Domain::Infra => "Infrastructure",
            Domain::Other => "Other",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Domain::Auth => "🔐",
            Domain::Api => "🌐",
            Domain::Data => "💾",
            Domain::Ui => "🎨",
            Domain::Business => "⚙️",
            Domain::Utility => "🔧",
            Domain::Config => "⚙️",
            Domain::Test => "🧪",
            Domain::Infra => "🏗️",
            Domain::Other => "📦",
        }
    }

    /// 경로/파일명에서 도메인 추론
    pub fn from_path(path: &str) -> Self {
        let path_lower = path.to_lowercase();

        // 테스트 파일 먼저 체크
        if path_lower.contains("test") || path_lower.contains("spec") || path_lower.contains("mock")
        {
            return Domain::Test;
        }

        // 인증 관련
        if path_lower.contains("auth")
            || path_lower.contains("login")
            || path_lower.contains("permission")
            || path_lower.contains("token")
            || path_lower.contains("session")
            || path_lower.contains("oauth")
        {
            return Domain::Auth;
        }

        // API 관련
        if path_lower.contains("api")
            || path_lower.contains("endpoint")
            || path_lower.contains("controller")
            || path_lower.contains("route")
            || path_lower.contains("handler")
            || path_lower.contains("rest")
        {
            return Domain::Api;
        }

        // 데이터 관련
        if path_lower.contains("data")
            || path_lower.contains("repository")
            || path_lower.contains("database")
            || path_lower.contains("store")
            || path_lower.contains("dao")
            || path_lower.contains("model")
            || path_lower.contains("entity")
            || path_lower.contains("schema")
        {
            return Domain::Data;
        }

        // UI 관련
        if path_lower.contains("ui")
            || path_lower.contains("view")
            || path_lower.contains("component")
            || path_lower.contains("page")
            || path_lower.contains("layout")
            || path_lower.contains("widget")
            || path_lower.contains("template")
        {
            return Domain::Ui;
        }

        // 설정 관련
        if path_lower.contains("config")
            || path_lower.contains("setting")
            || path_lower.contains("env")
            || path_lower.contains("constant")
        {
            return Domain::Config;
        }

        // 인프라 관련
        if path_lower.contains("infra")
            || path_lower.contains("deploy")
            || path_lower.contains("docker")
            || path_lower.contains("ci")
            || path_lower.contains("k8s")
            || path_lower.contains("terraform")
        {
            return Domain::Infra;
        }

        // 유틸리티 관련
        if path_lower.contains("util")
            || path_lower.contains("helper")
            || path_lower.contains("common")
            || path_lower.contains("lib")
            || path_lower.contains("shared")
        {
            return Domain::Utility;
        }

        // 비즈니스 로직 (service 키워드)
        if path_lower.contains("service")
            || path_lower.contains("business")
            || path_lower.contains("domain")
            || path_lower.contains("usecase")
            || path_lower.contains("logic")
        {
            return Domain::Business;
        }

        Domain::Other
    }

    /// 함수명에서 도메인 추론
    pub fn from_function_name(name: &str) -> Self {
        let name_lower = name.to_lowercase();

        if name_lower.contains("auth")
            || name_lower.contains("login")
            || name_lower.contains("logout")
            || name_lower.contains("verify")
            || name_lower.contains("token")
            || name_lower.contains("permission")
        {
            return Domain::Auth;
        }

        if name_lower.starts_with("handle_")
            || name_lower.starts_with("on_")
            || name_lower.contains("endpoint")
            || name_lower.contains("route")
            || name_lower.contains("api")
        {
            return Domain::Api;
        }

        if name_lower.contains("save")
            || name_lower.contains("load")
            || name_lower.contains("fetch")
            || name_lower.contains("query")
            || name_lower.contains("store")
            || name_lower.contains("delete")
            || name_lower.starts_with("get_")
            || name_lower.starts_with("set_")
        {
            return Domain::Data;
        }

        if name_lower.contains("render")
            || name_lower.contains("display")
            || name_lower.contains("show")
            || name_lower.contains("view")
            || name_lower.contains("component")
        {
            return Domain::Ui;
        }

        if name_lower.starts_with("test_")
            || name_lower.starts_with("it_")
            || name_lower.contains("mock")
            || name_lower.contains("stub")
        {
            return Domain::Test;
        }

        Domain::Business // 기본값
    }
}

/// 신뢰도 상세 분류 (SDD-tool 방식)
#[derive(Debug, Clone)]
pub struct ConfidenceBreakdown {
    /// 구조 분석 점수 (30%) - 타입, 시그니처 완성도
    pub structure: f64,
    /// 문서화 점수 (25%) - doc comment 존재 및 품질
    pub documentation: f64,
    /// 테스트 점수 (25%) - 관련 테스트 존재 여부
    pub testing: f64,
    /// 네이밍 점수 (20%) - 명명 규칙 준수
    pub naming: f64,
}

impl ConfidenceBreakdown {
    pub fn new() -> Self {
        Self {
            structure: 0.0,
            documentation: 0.0,
            testing: 0.0,
            naming: 0.0,
        }
    }

    /// 가중 평균 계산 (structure 30%, docs 25%, tests 25%, naming 20%)
    pub fn total(&self) -> f64 {
        (self.structure * 0.30
            + self.documentation * 0.25
            + self.testing * 0.25
            + self.naming * 0.20)
            .min(1.0)
    }

    /// 각 항목을 퍼센트로 표시
    pub fn to_display(&self) -> String {
        format!(
            "구조:{:.0}% 문서:{:.0}% 테스트:{:.0}% 네이밍:{:.0}% → 총:{:.0}%",
            self.structure * 100.0,
            self.documentation * 100.0,
            self.testing * 100.0,
            self.naming * 100.0,
            self.total() * 100.0
        )
    }
}

impl Default for ConfidenceBreakdown {
    fn default() -> Self {
        Self::new()
    }
}

/// 도메인별 요구사항 그룹
#[derive(Debug, Clone)]
pub struct DomainGroup {
    pub domain: Domain,
    pub requirements: Vec<GeneratedRequirement>,
    pub file_count: usize,
}

/// 추출된 심볼 (extract-only 모드용)
#[derive(Debug, Clone)]
pub struct ExtractedSymbol {
    pub name: String,
    pub kind: ElementType,
    pub file: String,
    pub line: usize,
    pub domain: Domain,
    pub visibility: String,
    pub signature: Option<String>,
    pub doc_comment: Option<String>,
}

/// 추출 결과 (JSON 출력용)
#[derive(Debug, Clone)]
pub struct ExtractionResult {
    pub spec_name: String,
    pub symbols: Vec<ExtractedSymbol>,
    pub domains: Vec<Domain>,
    pub file_count: usize,
    pub total_symbols: usize,
    pub extracted_at: String,
}

impl ExtractionResult {
    /// total_symbols 필드 설정
    pub fn with_total(mut self) -> Self {
        self.total_symbols = self.symbols.len();
        self
    }

    /// JSON 직렬화
    pub fn to_json(&self) -> String {
        let symbols_json: Vec<String> = self
            .symbols
            .iter()
            .map(|s| {
                format!(
                    r#"    {{
      "name": "{}",
      "kind": "{}",
      "file": "{}",
      "line": {},
      "domain": "{}",
      "visibility": "{}",
      "signature": {},
      "doc_comment": {}
    }}"#,
                    s.name,
                    s.kind.as_str(),
                    s.file,
                    s.line,
                    s.domain.as_str(),
                    s.visibility,
                    s.signature
                        .as_ref()
                        .map(|sig| format!("\"{}\"", sig.replace('"', "\\\"")))
                        .unwrap_or_else(|| "null".to_string()),
                    s.doc_comment
                        .as_ref()
                        .map(|doc| format!("\"{}\"", doc.replace('"', "\\\"").replace('\n', "\\n")))
                        .unwrap_or_else(|| "null".to_string())
                )
            })
            .collect();

        let domains_json: Vec<String> = self
            .domains
            .iter()
            .map(|d| format!("\"{}\"", d.as_str()))
            .collect();

        format!(
            r#"{{
  "spec_name": "{}",
  "file_count": {},
  "total_symbols": {},
  "extracted_at": "{}",
  "domains": [{}],
  "symbols": [
{}
  ]
}}"#,
            self.spec_name,
            self.file_count,
            self.total_symbols,
            self.extracted_at,
            domains_json.join(", "),
            symbols_json.join(",\n")
        )
    }
}
