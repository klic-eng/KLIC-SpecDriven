//! # GIDO Reverse Engineering Module
//!
//! 레거시 코드 → 스펙 자동 추출
//!
//! ## 모듈 구조
//!
//! - `types` - 공통 타입 정의 (RequirementCategory, RequirementTier, GeneratedSpec 등)
//! - `framework` - 프레임워크 감지 및 보일러플레이트 필터링
//! - `generator` - 코드 분석 → EARS 스펙 생성
//! - `markdown` - 스펙을 마크다운 형식으로 출력

pub mod framework;
pub mod generator;
pub mod markdown;
pub mod types;

// Re-exports for backward compatibility
#[allow(unused_imports)]
pub use framework::{
    get_framework_patterns, is_boilerplate, is_utility_class, FrameworkFilter, FrameworkType,
};
pub use generator::SpecGenerator;
#[allow(unused_imports)]
pub use types::{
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
