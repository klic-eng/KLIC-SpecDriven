---
spec_name: gido-cli
status: draft
confidence: 84.1%
generated_at: 2026-01-24 01:16:20
source: auto-reverse
---

# gido-cli Requirements (Auto-Generated)

> ⚠️ **Draft Status**: 이 스펙은 자동 생성되었습니다. 리뷰 후 승인하세요.

## Analyzed Files

- `src/analyzers/mod.rs`
- `src/analyzers/rust_analyzer.rs`
- `src/analyzers/traits.rs`
- `src/commands/browser.rs`
- `src/commands/compliance.rs`
- `src/commands/deps.rs`
- `src/commands/gap.rs`
- `src/commands/hook.rs`
- `src/commands/init.rs`
- `src/commands/mod.rs`
- `src/commands/reverse.rs`
- `src/commands/spec.rs`
- `src/commands/start.rs`
- `src/commands/status.rs`
- `src/commands/tools.rs`
- `src/commands/update.rs`
- `src/compliance/beginner.rs`
- `src/compliance/bias_filter.rs`
- `src/compliance/deepfake.rs`
- `src/compliance/mod.rs`
- `src/compliance/pii_filter.rs`
- `src/compliance/risk_assessment.rs`
- `src/compliance/self_assessment.rs`
- `src/compliance/watermark.rs`
- `src/installers/deps.rs`
- `src/installers/embedded.rs`
- `src/installers/mod.rs`
- `src/installers/platforms.rs`
- `src/installers/submodule.rs`
- `src/installers/tools.rs`
- `src/installers/workflow.rs`
- `src/main.rs`
- `src/reverse/mod.rs`
- `src/reverse/spec_generator.rs`
- `src/utils.rs`

## Functional Requirements

### High Confidence (≥80%)

**REQ-001** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL AnalyzerRegistry 타입을 정의하여 분석기 레지스트리해야 한다

> Source: `src/analyzers/mod.rs` - struct `AnalyzerRegistry`

**REQ-002** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `new`메서드 를 통해 새 인스턴스를 생성해야 한다 -> Self

> Source: `src/analyzers/mod.rs` - method `new`

**REQ-003** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `register`메서드  (입력: analyzer: Arc<dynLanguageAnalyzer>)를 통해 등록을 수행해야 한다

> Source: `src/analyzers/mod.rs` - method `register`

**REQ-004** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `get_analyzer`메서드  (입력: path: &Path)를 통해 값을 조회해야 한다 -> Option<&Arc<dynLanguageAnalyzer>>

> Source: `src/analyzers/mod.rs` - method `get_analyzer`

**REQ-005** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `supported_extensions`메서드 를 통해 컬렉션을 반환해야 한다 -> Vec<&str>

> Source: `src/analyzers/mod.rs` - method `supported_extensions`

**REQ-006** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL RustAnalyzer 타입을 정의하여 Rust 분석기 (syn 기반)해야 한다

> Source: `src/analyzers/rust_analyzer.rs` - struct `RustAnalyzer`

**REQ-008** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL ParamInfo 타입을 정의하고, 필수 필드 [name, type_annotation, default_value, is_optional]를 포함해야 한다

> Source: `src/analyzers/traits.rs` - struct `ParamInfo`

**REQ-009** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL FunctionInfo 타입을 정의하고, 필수 필드 [name, visibility, params, return_type, is_async, doc_comment, line_start, line_end, inferred_behavior]를 포함해야 한다

> Source: `src/analyzers/traits.rs` - struct `FunctionInfo`

**REQ-010** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL FieldInfo 타입을 정의하고, 필수 필드 [name, type_annotation, visibility, is_optional, default_value, doc_comment]를 포함해야 한다

> Source: `src/analyzers/traits.rs` - struct `FieldInfo`

**REQ-011** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL StructInfo 타입을 정의하고, 필수 필드 [name, visibility, fields, methods, doc_comment, line_start, line_end, extends, implements]를 포함해야 한다

> Source: `src/analyzers/traits.rs` - struct `StructInfo`

**REQ-012** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL TraitInfo 타입을 정의하고, 필수 필드 [name, visibility, methods, doc_comment, line_start, line_end]를 포함해야 한다

> Source: `src/analyzers/traits.rs` - struct `TraitInfo`

**REQ-013** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL EnumInfo 타입을 정의하고, 필수 필드 [name, visibility, variants, doc_comment, line_start, line_end]를 포함해야 한다

> Source: `src/analyzers/traits.rs` - struct `EnumInfo`

**REQ-014** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL ImportInfo 타입을 정의하고, 필수 필드 [path, alias, items]를 포함해야 한다

> Source: `src/analyzers/traits.rs` - struct `ImportInfo`

**REQ-015** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL FileAnalysis 타입을 정의하고, 필수 필드 [path, language, imports, functions, structs, traits, enums, module_doc, total_lines, code_lines, confidence]를 포함해야 한다

> Source: `src/analyzers/traits.rs` - struct `FileAnalysis`

**REQ-016** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `new`메서드  (입력: path: &str, language: &str)를 통해 새 인스턴스를 생성해야 한다 -> Self

> Source: `src/analyzers/traits.rs` - method `new`

**REQ-017** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `public_api`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> PublicApi

> Source: `src/analyzers/traits.rs` - method `public_api`

**REQ-018** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL PublicApi 타입을 정의하고, 필수 필드 [functions, structs, traits, enums]를 포함해야 한다

> Source: `src/analyzers/traits.rs` - struct `PublicApi`

**REQ-019** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL LanguageAnalyzer 트레이트를 정의하고, [extensions, language_name, analyze_file, accuracy, priority] 메서드를 구현해야 한다 (언어 분석기 트레이트)

> Source: `src/analyzers/traits.rs` - trait `LanguageAnalyzer`

**REQ-020** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `extensions`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> &[&str]

> Source: `src/analyzers/traits.rs` - method `extensions`

**REQ-021** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `language_name`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> &str

> Source: `src/analyzers/traits.rs` - method `language_name`

**REQ-022** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `analyze_file`메서드  (입력: path: &Path, content: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<FileAnalysis,AnalyzerError>

> Source: `src/analyzers/traits.rs` - method `analyze_file`

**REQ-023** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `accuracy`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> f64

> Source: `src/analyzers/traits.rs` - method `accuracy`

**REQ-024** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `priority`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> u8

> Source: `src/analyzers/traits.rs` - method `priority`

**REQ-025** [MUST] _(confidence: 90%)_

WHEN handle_browser 이벤트가 발생하면 THE SYSTEM SHALL `handle_browser`를 호출하여 이벤트를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/commands/browser.rs` - function `handle_browser`

**REQ-027** [MUST] _(confidence: 90%)_

WHEN handle_deps 이벤트가 발생하면 THE SYSTEM SHALL `handle_deps`를 호출하여 이벤트를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/commands/deps.rs` - function `handle_deps`

**REQ-028** [MUST] _(confidence: 90%)_

WHEN handle_gap 이벤트가 발생하면 THE SYSTEM SHALL `handle_gap`를 호출하여 이벤트를 처리해야 한다 -> Result<(),String>

> Source: `src/commands/gap.rs` - function `handle_gap`

**REQ-029** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL GapAnalysisResult 타입을 정의하고, 필수 필드 [spec_name, total_requirements, matched_requirements, missing_requirements, extra_implementations, match_rate, design_match, architecture_compliance, convention_compliance]를 포함해야 한다

> Source: `src/commands/gap.rs` - struct `GapAnalysisResult`

**REQ-030** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL RequirementGap 타입을 정의하고, 필수 필드 [id, title, priority, description, status]를 포함해야 한다

> Source: `src/commands/gap.rs` - struct `RequirementGap`

**REQ-031** [MUST] _(confidence: 90%)_

WHEN handle_hook 이벤트가 발생하면 THE SYSTEM SHALL `handle_hook`를 호출하여 이벤트를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/commands/hook.rs` - function `handle_hook`

**REQ-032** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL HookInput 타입을 정의하고, 필수 필드 [tool_name, tool_input, session_id]를 포함해야 한다

> Source: `src/commands/hook.rs` - struct `HookInput`

**REQ-034** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL HookOutput 타입을 정의하고, 필수 필드 [decision, reason, system_message, hook_specific_output]를 포함해야 한다

> Source: `src/commands/hook.rs` - struct `HookOutput`

**REQ-035** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `empty`메서드 를 통해 작업을 수행해야 한다 -> Self

> Source: `src/commands/hook.rs` - method `empty`

**REQ-036** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `allow`메서드  (입력: context: Option<String>)를 통해 작업을 수행해야 한다 -> Self

> Source: `src/commands/hook.rs` - method `allow`

**REQ-037** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `block`메서드  (입력: reason: &str)를 통해 작업을 수행해야 한다 -> Self

> Source: `src/commands/hook.rs` - method `block`

**REQ-038** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `session_start`메서드  (입력: system_message: &str, context: &str)를 통해 시작을 수행해야 한다 -> Self

> Source: `src/commands/hook.rs` - method `session_start`

**REQ-040** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `workflow_name`함수  (입력: workflow: Workflow)를 통해 workflow_name 작업을 수행해야 한다 -> &'staticstr

> Source: `src/commands/init.rs` - function `workflow_name`

**REQ-041** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `init_project`함수  (입력: name: &str, workflow: Workflow, mode: InitMode, scope: InstallScope, platform_strs: &[String], install_deps: Option<bool>, install_tools: Option<Vec<String>>, dev_mode: bool)를 통해 초기화를 수행해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/commands/init.rs` - function `init_project`

**REQ-042** [MUST] _(confidence: 90%)_

WHEN handle_reverse 이벤트가 발생하면 THE SYSTEM SHALL `handle_reverse`를 호출하여 이벤트를 처리해야 한다 -> Result<(),String>

> Source: `src/commands/reverse.rs` - function `handle_reverse`

**REQ-043** [MUST] _(confidence: 90%)_

WHEN handle_spec 이벤트가 발생하면 THE SYSTEM SHALL `handle_spec`를 호출하여 이벤트를 처리해야 한다 -> Result<(),String>

> Source: `src/commands/spec.rs` - function `handle_spec`

**REQ-044** [MUST] _(confidence: 90%)_

WHEN handle_start 이벤트가 발생하면 THE SYSTEM SHALL `handle_start`를 호출하여 이벤트를 처리해야 한다 -> Result<(),String>

> Source: `src/commands/start.rs` - function `handle_start`

**REQ-045** [MUST] _(confidence: 90%)_

WHEN handle_status 이벤트가 발생하면 THE SYSTEM SHALL `handle_status`를 호출하여 이벤트를 처리해야 한다 -> Result<(),String>

> Source: `src/commands/status.rs` - function `handle_status`

**REQ-046** [MUST] _(confidence: 90%)_

WHEN handle_tool 이벤트가 발생하면 THE SYSTEM SHALL `handle_tool`를 호출하여 이벤트를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/commands/tools.rs` - function `handle_tool`

**REQ-047** [MUST] _(confidence: 90%)_

WHEN handle_update 이벤트가 발생하면 THE SYSTEM SHALL `handle_update`를 호출하여 항목을 갱신해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/commands/update.rs` - function `handle_update`

**REQ-048** [MUST] _(confidence: 90%)_

WHEN handle_changelog 이벤트가 발생하면 THE SYSTEM SHALL `handle_changelog`를 호출하여 이벤트를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/commands/update.rs` - function `handle_changelog`

**REQ-049** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `quick_beginner_check`함수  (입력: questions: &BeginnerQuestions)를 통해 결과를 반환하고 오류를 처리해야 한다 -> BeginnerCheckResult

> Source: `src/compliance/beginner.rs` - function `quick_beginner_check`

**REQ-050** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `auto_check_content`함수  (입력: content: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> BeginnerCheckResult

> Source: `src/compliance/beginner.rs` - function `auto_check_content`

**REQ-051** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `office_worker_checklist`함수 를 통해 컬렉션을 반환해야 한다 -> Vec<(&'staticstr,&'staticstr)>

> Source: `src/compliance/beginner.rs` - function `office_worker_checklist`

**REQ-052** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `creator_checklist`함수 를 통해 컬렉션을 반환해야 한다 -> Vec<(&'staticstr,&'staticstr)>

> Source: `src/compliance/beginner.rs` - function `creator_checklist`

**REQ-053** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `print_beginner_result`함수  (입력: result: &BeginnerCheckResult)를 통해 출력을 수행해야 한다

> Source: `src/compliance/beginner.rs` - function `print_beginner_result`

**REQ-054** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `print_office_checklist`함수 를 통해 출력을 수행해야 한다

> Source: `src/compliance/beginner.rs` - function `print_office_checklist`

**REQ-055** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `print_creator_checklist`함수 를 통해 출력을 수행해야 한다

> Source: `src/compliance/beginner.rs` - function `print_creator_checklist`

**REQ-056** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL BeginnerCheckResult 타입을 정의하고, 필수 필드 [is_safe, categories, advice, can_do, cannot_do]를 포함해야 한다

> Source: `src/compliance/beginner.rs` - struct `BeginnerCheckResult`

**REQ-057** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL CategoryResult 타입을 정의하고, 필수 필드 [category, passed, explanation, emoji]를 포함해야 한다

> Source: `src/compliance/beginner.rs` - struct `CategoryResult`

**REQ-058** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL BeginnerQuestions 타입을 정의하고, 필수 필드 [has_personal_info, uses_others_face_voice, has_consent, will_disclose, is_for_work]를 포함해야 한다

> Source: `src/compliance/beginner.rs` - struct `BeginnerQuestions`

**REQ-059** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `check_bias`함수  (입력: content: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> BiasCheckResult

> Source: `src/compliance/bias_filter.rs` - function `check_bias`

**REQ-060** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `remove_bias`함수  (입력: content: &str)를 통해 항목을 제거해야 한다 -> String

> Source: `src/compliance/bias_filter.rs` - function `remove_bias`

**REQ-061** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `get_bias_statistics`함수  (입력: result: &BiasCheckResult)를 통해 값을 조회해야 한다 -> std::collections::HashMap<BiasCategory,usize>

> Source: `src/compliance/bias_filter.rs` - function `get_bias_statistics`

**REQ-062** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `get_action_recommendation`함수  (입력: result: &BiasCheckResult)를 통해 값을 조회해야 한다 -> &'staticstr

> Source: `src/compliance/bias_filter.rs` - function `get_action_recommendation`

**REQ-063** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL BiasCheckResult 타입을 정의하고, 필수 필드 [has_bias, bias_score, detected_biases]를 포함해야 한다

> Source: `src/compliance/bias_filter.rs` - struct `BiasCheckResult`

**REQ-064** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL DetectedBias 타입을 정의하고, 필수 필드 [category, detected_text, severity, suggestion]를 포함해야 한다

> Source: `src/compliance/bias_filter.rs` - struct `DetectedBias`

**REQ-065** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `assess_deepfake_risk`함수  (입력: content_type: DeepfakeContentType, subject: SubjectType, has_consent: bool, has_disclosure: bool, context: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> DeepfakeRiskResult

> Source: `src/compliance/deepfake.rs` - function `assess_deepfake_risk`

**REQ-066** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `beginner_deepfake_check`함수  (입력: is_other_person: bool, has_consent: bool, will_disclose: bool)를 통해 beginner_deepfake_check 작업을 수행해야 한다 -> (bool,String)

> Source: `src/compliance/deepfake.rs` - function `beginner_deepfake_check`

**REQ-067** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `print_deepfake_result`함수  (입력: result: &DeepfakeRiskResult)를 통해 출력을 수행해야 한다

> Source: `src/compliance/deepfake.rs` - function `print_deepfake_result`

**REQ-068** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL DeepfakeRiskResult 타입을 정의하고, 필수 필드 [risk_level, risk_factors, legal_risks, beginner_warning, recommendations, required_disclosure]를 포함해야 한다

> Source: `src/compliance/deepfake.rs` - struct `DeepfakeRiskResult`

**REQ-069** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL DeepfakeRiskFactor 타입을 정의하고, 필수 필드 [factor_type, description, severity]를 포함해야 한다

> Source: `src/compliance/deepfake.rs` - struct `DeepfakeRiskFactor`

**REQ-070** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL LegalRisk 타입을 정의하고, 필수 필드 [law, violation, penalty_level]를 포함해야 한다

> Source: `src/compliance/deepfake.rs` - struct `LegalRisk`

**REQ-071** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL ComplianceResult 타입을 정의하고, 필수 필드 [passed, risk_score, violations, warnings, checklist]를 포함해야 한다

> Source: `src/compliance/mod.rs` - struct `ComplianceResult`

**REQ-072** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL ComplianceViolation 타입을 정의하고, 필수 필드 [rule_id, description, severity, remediation]를 포함해야 한다

> Source: `src/compliance/mod.rs` - struct `ComplianceViolation`

**REQ-073** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL ComplianceWarning 타입을 정의하고, 필수 필드 [rule_id, message, recommendation]를 포함해야 한다

> Source: `src/compliance/mod.rs` - struct `ComplianceWarning`

**REQ-074** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL ComplianceChecker 타입을 정의하고, 필수 필드 [risk_threshold, watermark_enabled, bias_filter_enabled]를 포함해야 한다

> Source: `src/compliance/mod.rs` - struct `ComplianceChecker`

**REQ-075** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `new`메서드 를 통해 새 인스턴스를 생성해야 한다 -> Self

> Source: `src/compliance/mod.rs` - method `new`

**REQ-076** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `with_risk_threshold`메서드  (입력: threshold: f64)를 통해 작업을 수행해야 한다 -> Self

> Source: `src/compliance/mod.rs` - method `with_risk_threshold`

**REQ-077** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `check`메서드  (입력: content: &str, content_type: ContentType)를 통해 결과를 반환하고 오류를 처리해야 한다 -> ComplianceResult

> Source: `src/compliance/mod.rs` - method `check`

**REQ-078** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `apply_watermark`메서드  (입력: content: &str, content_type: ContentType)를 통해 apply_watermark 작업을 수행해야 한다 -> String

> Source: `src/compliance/mod.rs` - method `apply_watermark`

**REQ-079** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `is_high_impact`메서드  (입력: content: &str, content_type: ContentType)를 통해 상태를 확인해야 한다 -> bool

> Source: `src/compliance/mod.rs` - method `is_high_impact`

**REQ-080** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `check_pii`함수  (입력: content: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> PiiCheckResult

> Source: `src/compliance/pii_filter.rs` - function `check_pii`

**REQ-081** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `mask_pii`함수  (입력: content: &str)를 통해 mask_pii 작업을 수행해야 한다 -> String

> Source: `src/compliance/pii_filter.rs` - function `mask_pii`

**REQ-082** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `quick_check_for_beginners`함수  (입력: content: &str)를 통해 quick_check_for_beginners 작업을 수행해야 한다 -> (bool,String)

> Source: `src/compliance/pii_filter.rs` - function `quick_check_for_beginners`

**REQ-083** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `print_pii_check_result`함수  (입력: result: &PiiCheckResult)를 통해 출력을 수행해야 한다

> Source: `src/compliance/pii_filter.rs` - function `print_pii_check_result`

**REQ-084** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL PiiCheckResult 타입을 정의하고, 필수 필드 [has_pii, allow_ai_input, detected_items, beginner_warning, recommendations]를 포함해야 한다

> Source: `src/compliance/pii_filter.rs` - struct `PiiCheckResult`

**REQ-085** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL DetectedPii 타입을 정의하고, 필수 필드 [pii_type, position, masked_preview, severity, legal_basis]를 포함해야 한다

> Source: `src/compliance/pii_filter.rs` - struct `DetectedPii`

**REQ-086** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `assess_risk`함수  (입력: content: &str, content_type: ContentType)를 통해 assess_risk 작업을 수행해야 한다 -> f64

> Source: `src/compliance/risk_assessment.rs` - function `assess_risk`

**REQ-087** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `assess_risk_detailed`함수  (입력: content: &str, content_type: ContentType)를 통해 결과를 반환하고 오류를 처리해야 한다 -> RiskAssessmentResult

> Source: `src/compliance/risk_assessment.rs` - function `assess_risk_detailed`

**REQ-088** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `is_high_impact`함수  (입력: content: &str, content_type: ContentType)를 통해 상태를 확인해야 한다 -> bool

> Source: `src/compliance/risk_assessment.rs` - function `is_high_impact`

**REQ-089** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `suggest_remediation`함수  (입력: result: &RiskAssessmentResult)를 통해 컬렉션을 반환해야 한다 -> Vec<String>

> Source: `src/compliance/risk_assessment.rs` - function `suggest_remediation`

**REQ-090** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL RiskAssessmentResult 타입을 정의하고, 필수 필드 [score, is_high_impact, risk_factors, explanation]를 포함해야 한다

> Source: `src/compliance/risk_assessment.rs` - struct `RiskAssessmentResult`

**REQ-091** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL RiskFactor 타입을 정의하고, 필수 필드 [category, score, description]를 포함해야 한다

> Source: `src/compliance/risk_assessment.rs` - struct `RiskFactor`

**REQ-092** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `check_self_assessment`함수  (입력: content: &str, content_type: ContentType)를 통해 결과를 반환하고 오류를 처리해야 한다 -> SelfAssessmentResult

> Source: `src/compliance/self_assessment.rs` - function `check_self_assessment`

**REQ-093** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `print_assessment_summary`함수  (입력: result: &SelfAssessmentResult)를 통해 출력을 수행해야 한다

> Source: `src/compliance/self_assessment.rs` - function `print_assessment_summary`

**REQ-094** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL SelfAssessmentResult 타입을 정의하고, 필수 필드 [passed, passed_count, total_count, score, items, recommendations]를 포함해야 한다

> Source: `src/compliance/self_assessment.rs` - struct `SelfAssessmentResult`

**REQ-095** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL ChecklistItem 타입을 정의하고, 필수 필드 [id, description, passed, message, category]를 포함해야 한다

> Source: `src/compliance/self_assessment.rs` - struct `ChecklistItem`

**REQ-096** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `apply_watermark`함수  (입력: content: &str, content_type: ContentType)를 통해 apply_watermark 작업을 수행해야 한다 -> String

> Source: `src/compliance/watermark.rs` - function `apply_watermark`

**REQ-097** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `apply_watermark_with_config`함수  (입력: content: &str, content_type: ContentType, config: &WatermarkConfig)를 통해 결과를 반환하고 오류를 처리해야 한다 -> WatermarkResult

> Source: `src/compliance/watermark.rs` - function `apply_watermark_with_config`

**REQ-098** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `decode_from_zero_width`함수  (입력: encoded: &str)를 통해 디코딩을 수행해야 한다 -> Option<String>

> Source: `src/compliance/watermark.rs` - function `decode_from_zero_width`

**REQ-099** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `extract_watermark_metadata`함수  (입력: content: &str)를 통해 선택적 값을 반환해야 한다 -> Option<WatermarkMetadata>

> Source: `src/compliance/watermark.rs` - function `extract_watermark_metadata`

**REQ-100** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `verify_watermark`함수  (입력: content: &str)를 통해 조건을 확인해야 한다 -> bool

> Source: `src/compliance/watermark.rs` - function `verify_watermark`

**REQ-101** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL WatermarkMetadata 타입을 정의하고, 필수 필드 [timestamp, model_id, creator_hash, content_type, version]를 포함해야 한다

> Source: `src/compliance/watermark.rs` - struct `WatermarkMetadata`

**REQ-102** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL WatermarkConfig 타입을 정의하고, 필수 필드 [visible, invisible, include_metadata, custom_text]를 포함해야 한다

> Source: `src/compliance/watermark.rs` - struct `WatermarkConfig`

**REQ-103** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL WatermarkResult 타입을 정의하고, 필수 필드 [content, metadata, has_visible, has_invisible]를 포함해야 한다

> Source: `src/compliance/watermark.rs` - struct `WatermarkResult`

**REQ-104** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `get_deps_info`함수  (입력: name: &str)를 통해 값을 조회해야 한다 -> Option<&'staticSubmoduleDeps>

> Source: `src/installers/deps.rs` - function `get_deps_info`

**REQ-105** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `needs_install`함수  (입력: name: &str)를 통해 조건을 확인해야 한다 -> bool

> Source: `src/installers/deps.rs` - function `needs_install`

**REQ-106** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `check_package_manager`함수  (입력: manager: &str)를 통해 조건을 확인해야 한다 -> bool

> Source: `src/installers/deps.rs` - function `check_package_manager`

**REQ-107** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_submodule_deps`함수  (입력: submodule_path: &Path, name: &str, global: bool)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/deps.rs` - function `install_submodule_deps`

**REQ-108** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_all_deps`함수  (입력: base_path: &Path, global: bool, interactive: bool)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/deps.rs` - function `install_all_deps`

**REQ-109** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `print_deps_summary`함수 를 통해 출력을 수행해야 한다

> Source: `src/installers/deps.rs` - function `print_deps_summary`

**REQ-110** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL SubmoduleDeps 타입을 정의하고, 필수 필드 [name, deps_type, global_install, local_install, post_install]를 포함해야 한다

> Source: `src/installers/deps.rs` - struct `SubmoduleDeps`

**REQ-111** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `extract_main_modules`함수  (입력: target_dir: &Path)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/embedded.rs` - function `extract_main_modules`

**REQ-112** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `has_embedded_modules`함수 를 통해 존재 여부를 확인해야 한다 -> bool

> Source: `src/installers/embedded.rs` - function `has_embedded_modules`

**REQ-113** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `list_embedded_files`함수 를 통해 값을 조회하거나 상태를 반환해야 한다

> Source: `src/installers/embedded.rs` - function `list_embedded_files`

**REQ-114** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `detect_existing_platforms`함수  (입력: target_dir: &Path)를 통해 컬렉션을 반환해야 한다 -> Vec<Platform>

> Source: `src/installers/platforms.rs` - function `detect_existing_platforms`

**REQ-115** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `print_detected_platforms`함수  (입력: platforms: &[Platform])를 통해 출력을 수행해야 한다

> Source: `src/installers/platforms.rs` - function `print_detected_platforms`

**REQ-116** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `create_platform_structure`함수  (입력: target_dir: &Path, platform: Platform)를 통해 새 리소스를 생성해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/platforms.rs` - function `create_platform_structure`

**REQ-117** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `create_platform_structure_with_dev`함수  (입력: target_dir: &Path, platform: Platform, dev_mode: bool)를 통해 새 리소스를 생성해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/platforms.rs` - function `create_platform_structure_with_dev`

**REQ-118** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `create_all_platform_structures`함수  (입력: target_dir: &Path)를 통해 새 리소스를 생성해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/platforms.rs` - function `create_all_platform_structures`

**REQ-119** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `create_detected_platform_structures`함수  (입력: target_dir: &Path, platforms: &[Platform])를 통해 새 리소스를 생성해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/platforms.rs` - function `create_detected_platform_structures`

**REQ-120** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `create_specific_platform_structures`함수  (입력: target_dir: &Path, platforms: &[Platform])를 통해 새 리소스를 생성해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/platforms.rs` - function `create_specific_platform_structures`

**REQ-121** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `create_specific_platform_structures_with_dev`함수  (입력: target_dir: &Path, platforms: &[Platform], dev_mode: bool)를 통해 새 리소스를 생성해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/platforms.rs` - function `create_specific_platform_structures_with_dev`

**REQ-122** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_skill_to_all_platforms`함수  (입력: target_dir: &Path, skill_source: &Path, skill_name: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/platforms.rs` - function `install_skill_to_all_platforms`

**REQ-123** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_agent_to_all_platforms`함수  (입력: target_dir: &Path, agent_source: &Path, namespace: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/platforms.rs` - function `install_agent_to_all_platforms`

**REQ-124** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_command_to_all_platforms`함수  (입력: target_dir: &Path, command_source: &Path, namespace: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/platforms.rs` - function `install_command_to_all_platforms`

**REQ-125** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_rules_to_all_platforms`함수  (입력: target_dir: &Path, rules_source: &Path)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/platforms.rs` - function `install_rules_to_all_platforms`

**REQ-126** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `print_platform_summary`함수  (입력: target_dir: &Path)를 통해 출력을 수행해야 한다

> Source: `src/installers/platforms.rs` - function `print_platform_summary`

**REQ-127** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `create_gido_dev_structure`함수  (입력: target_dir: &Path)를 통해 새 리소스를 생성해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/submodule.rs` - function `create_gido_dev_structure`

**REQ-128** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `create_gido_dev_structure_at`함수  (입력: gido_dev: &Path)를 통해 새 리소스를 생성해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/submodule.rs` - function `create_gido_dev_structure_at`

**REQ-129** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_submodule`함수  (입력: target_dir: &Path, info: &SubmoduleInfo)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/submodule.rs` - function `install_submodule`

**REQ-130** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_workflow_submodules`함수  (입력: target_dir: &Path, workflow: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/submodule.rs` - function `install_workflow_submodules`

**REQ-131** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_workflow_submodules_at`함수  (입력: base_dir: &Path, workflow: &str, use_submodule: bool)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/submodule.rs` - function `install_workflow_submodules_at`

**REQ-132** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_tools_submodules`함수  (입력: target_dir: &Path, tools: &[&str])를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/submodule.rs` - function `install_tools_submodules`

**REQ-133** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_tools_submodules_at`함수  (입력: base_dir: &Path, tools: &[&str], use_submodule: bool)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/submodule.rs` - function `install_tools_submodules_at`

**REQ-134** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `list_available_tools`함수 를 통해 값을 조회하거나 상태를 반환해야 한다

> Source: `src/installers/submodule.rs` - function `list_available_tools`

**REQ-135** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `update_submodule`함수  (입력: target_dir: &Path, category: &str, name: &str)를 통해 항목을 갱신해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/submodule.rs` - function `update_submodule`

**REQ-136** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `init_all_submodules`함수  (입력: target_dir: &Path)를 통해 초기화를 수행해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/submodule.rs` - function `init_all_submodules`

**REQ-137** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL SubmoduleInfo 타입을 정의하고, 필수 필드 [name, category, repo, branch]를 포함해야 한다

> Source: `src/installers/submodule.rs` - struct `SubmoduleInfo`

**REQ-138** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `available_tools`함수 를 통해 컬렉션을 반환해야 한다 -> Vec<ToolInfo>

> Source: `src/installers/tools.rs` - function `available_tools`

**REQ-139** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `is_tool_installed`함수  (입력: name: &str)를 통해 상태를 확인해야 한다 -> bool

> Source: `src/installers/tools.rs` - function `is_tool_installed`

**REQ-140** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `get_tool_path`함수  (입력: name: &str)를 통해 값을 조회해야 한다 -> Option<std::path::PathBuf>

> Source: `src/installers/tools.rs` - function `get_tool_path`

**REQ-141** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `list_installed_tools`함수 를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<Vec<String>,Box<dynstd::error::Error>>

> Source: `src/installers/tools.rs` - function `list_installed_tools`

**REQ-142** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_tool`함수  (입력: name: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/tools.rs` - function `install_tool`

**REQ-143** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `uninstall_tool`함수  (입력: name: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/tools.rs` - function `uninstall_tool`

**REQ-144** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `available_categories`함수 를 통해 컬렉션을 반환해야 한다 -> Vec<(&'staticstr,&'staticstr)>

> Source: `src/installers/tools.rs` - function `available_categories`

**REQ-145** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_tool_from_url`함수  (입력: name: &str, repo_url: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/tools.rs` - function `install_tool_from_url`

**REQ-146** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_tool_from_url_with_category`함수  (입력: name: &str, repo_url: &str, category: &str)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/tools.rs` - function `install_tool_from_url_with_category`

**REQ-147** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `print_tools_status`함수 를 통해 출력을 수행해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/tools.rs` - function `print_tools_status`

**REQ-148** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL ToolInfo 타입을 정의하고, 필수 필드 [name, description, category, repo]를 포함해야 한다

> Source: `src/installers/tools.rs` - struct `ToolInfo`

**REQ-149** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_ecc`함수  (입력: source: &Path, claude_target: &Path)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/workflow.rs` - function `install_ecc`

**REQ-150** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_gido_core`함수  (입력: _source: &Path, gido_target: &Path, claude_target: &Path)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/workflow.rs` - function `install_gido_core`

**REQ-151** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_gsd`함수  (입력: source: &Path, _gido_target: &Path, claude_target: &Path)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/workflow.rs` - function `install_gsd`

**REQ-152** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_superpowers`함수  (입력: source: &Path, _gido_target: &Path, claude_target: &Path)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/workflow.rs` - function `install_superpowers`

**REQ-153** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_moai`함수  (입력: source: &Path, gido_target: &Path, claude_target: &Path)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/installers/workflow.rs` - function `install_moai`

**REQ-154** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL GeneratedRequirement 타입을 정의하고, 필수 필드 [id, text, keyword, confidence, source]를 포함해야 한다

> Source: `src/reverse/spec_generator.rs` - struct `GeneratedRequirement`

**REQ-155** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL RequirementSource 타입을 정의하고, 필수 필드 [file, line_start, line_end, element_type, element_name]를 포함해야 한다

> Source: `src/reverse/spec_generator.rs` - struct `RequirementSource`

**REQ-156** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL GeneratedSpec 타입을 정의하고, 필수 필드 [name, requirements, overall_confidence, analyzed_files, generated_at, status]를 포함해야 한다

> Source: `src/reverse/spec_generator.rs` - struct `GeneratedSpec`

**REQ-157** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL SpecGenerator 타입을 정의하여 EARS 스펙 생성기해야 한다

> Source: `src/reverse/spec_generator.rs` - struct `SpecGenerator`

**REQ-159** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `with_min_confidence`메서드  (입력: confidence: f64)를 통해 작업을 수행해야 한다 -> Self

> Source: `src/reverse/spec_generator.rs` - method `with_min_confidence`

**REQ-160** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `generate`메서드  (입력: spec_name: &str, analyses: &[FileAnalysis])를 통해 generate 작업을 수행해야 한다 -> GeneratedSpec

> Source: `src/reverse/spec_generator.rs` - method `generate`

**REQ-161** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `to_markdown`메서드  (입력: spec: &GeneratedSpec)를 통해 to_markdown 작업을 수행해야 한다 -> String

> Source: `src/reverse/spec_generator.rs` - method `to_markdown`

**REQ-162** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `classify_task_by_lines`함수  (입력: content: &str)를 통해 classify_task_by_lines 작업을 수행해야 한다 -> TaskSize

> Source: `src/utils.rs` - function `classify_task_by_lines`

**REQ-163** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `get_pdca_level`함수  (입력: task_size: &TaskSize)를 통해 값을 조회해야 한다 -> PdcaLevel

> Source: `src/utils.rs` - function `get_pdca_level`

**REQ-164** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `detect_project_tier`함수  (입력: scan_path: &str)를 통해 detect_project_tier 작업을 수행해야 한다 -> LanguageTier

> Source: `src/utils.rs` - function `detect_project_tier`

**REQ-165** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `get_language_tier`함수  (입력: file_path: &str)를 통해 값을 조회해야 한다 -> LanguageTier

> Source: `src/utils.rs` - function `get_language_tier`

**REQ-166** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `is_code_file`함수  (입력: file_path: &str)를 통해 상태를 확인해야 한다 -> bool

> Source: `src/utils.rs` - function `is_code_file`

**REQ-167** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `find_gido_source`함수 를 통해 항목을 검색해야 한다 -> Result<PathBuf,Box<dynstd::error::Error>>

> Source: `src/utils.rs` - function `find_gido_source`

**REQ-168** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `find_gido_core_source`함수 를 통해 항목을 검색해야 한다 -> Result<PathBuf,Box<dynstd::error::Error>>

> Source: `src/utils.rs` - function `find_gido_core_source`

**REQ-169** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `dirs_home`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> PathBuf

> Source: `src/utils.rs` - function `dirs_home`

**REQ-170** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `copy_dir_recursive`함수  (입력: src: &Path, dst: &Path)를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/utils.rs` - function `copy_dir_recursive`

**REQ-171** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `detect_shell`함수 를 통해 값을 조회하거나 상태를 반환해야 한다 -> ShellType

> Source: `src/utils.rs` - function `detect_shell`

**REQ-172** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `get_shell_config_path`함수  (입력: shell: ShellType)를 통해 값을 조회해야 한다 -> Option<PathBuf>

> Source: `src/utils.rs` - function `get_shell_config_path`

**REQ-173** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `get_path_line`함수  (입력: shell: ShellType, bin_path: &str)를 통해 값을 조회해야 한다 -> String

> Source: `src/utils.rs` - function `get_path_line`

**REQ-174** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `is_path_configured`함수  (입력: config_path: &Path, bin_path: &str)를 통해 상태를 확인해야 한다 -> bool

> Source: `src/utils.rs` - function `is_path_configured`

**REQ-175** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `setup_path_auto`함수 를 통해 결과를 반환하고 오류를 처리해야 한다 -> PathSetupResult

> Source: `src/utils.rs` - function `setup_path_auto`

**REQ-176** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `get_reload_instruction`함수  (입력: shell: ShellType, config_path: &Path)를 통해 값을 조회해야 한다 -> String

> Source: `src/utils.rs` - function `get_reload_instruction`

**REQ-177** [MUST] _(confidence: 90%)_

THE SYSTEM SHALL `print_manual_path_instructions`함수 를 통해 출력을 수행해야 한다

> Source: `src/utils.rs` - function `print_manual_path_instructions`

**REQ-178** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `install_gido_binary`함수 를 통해 결과를 반환하고 오류를 처리해야 한다 -> Result<(),Box<dynstd::error::Error>>

> Source: `src/utils.rs` - function `install_gido_binary`

**REQ-179** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL TddGuideline 타입을 정의하고, 필수 필드 [level, test_first, coverage_target, recommended_frameworks, ai_assist_level, notes]를 포함해야 한다

> Source: `src/utils.rs` - struct `TddGuideline`

**REQ-180** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `to_markdown`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> String

> Source: `src/utils.rs` - method `to_markdown`

**REQ-181** [MUST] _(confidence: 80%)_

THE SYSTEM SHALL `to_checklist`메서드 를 통해 값을 조회하거나 상태를 반환해야 한다 -> String

> Source: `src/utils.rs` - method `to_checklist`

**REQ-182** [MUST] _(confidence: 85%)_

THE SYSTEM SHALL PathSetupResult 타입을 정의하고, 필수 필드 [success, shell, config_path, message, needs_reload]를 포함해야 한다

> Source: `src/utils.rs` - struct `PathSetupResult`

### Medium Confidence (60-79%)

**REQ-007** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `new`메서드 를 통해 새 인스턴스를 생성해야 한다 -> Self

> Source: `src/analyzers/rust_analyzer.rs` - method `new`

**REQ-026** [MUST] _(confidence: 70%)_

WHEN handle_compliance 이벤트가 발생하면 THE SYSTEM SHALL `handle_compliance`를 호출하여 이벤트를 처리해야 한다 -> Result<(),String>

> Source: `src/commands/compliance.rs` - function `handle_compliance`

**REQ-033** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL ToolInput 타입을 정의하고, 필수 필드 [file_path, path, content, new_string, command, old_string]를 포함해야 한다

> Source: `src/commands/hook.rs` - struct `ToolInput`

**REQ-039** [MUST] _(confidence: 65%)_

THE SYSTEM SHALL HookSpecificOutput 타입을 정의하고, 필수 필드 [hook_event_name, additional_context]를 포함해야 한다

> Source: `src/commands/hook.rs` - struct `HookSpecificOutput`

**REQ-158** [MUST] _(confidence: 70%)_

THE SYSTEM SHALL `new`메서드 를 통해 새 인스턴스를 생성해야 한다 -> Self

> Source: `src/reverse/spec_generator.rs` - method `new`

## Summary

| Metric | Value |
|--------|-------|
| Total Requirements | 182 |
| High Confidence | 177 |
| Medium Confidence | 5 |
| Low Confidence | 0 |
| Overall Confidence | 84.1% |
