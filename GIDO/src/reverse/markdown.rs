//! # Markdown Output for EARS Spec
//!
//! 스펙을 마크다운 형식으로 출력

use std::collections::{HashMap, HashSet};

use super::generator::SpecGenerator;
use super::types::{GeneratedRequirement, GeneratedSpec, RequirementCategory, RequirementTier};

impl SpecGenerator {
    /// 마크다운 형식으로 스펙 출력 - GIDO 템플릿 형식 (blog-automation 스타일)
    pub fn to_markdown(&self, spec: &GeneratedSpec) -> String {
        let mut output = String::new();

        // 티어별 통계 (프론트매터용)
        let mvp_count = spec
            .requirements
            .iter()
            .filter(|r| r.tier == RequirementTier::Mvp)
            .count();
        let core_count = spec
            .requirements
            .iter()
            .filter(|r| r.tier == RequirementTier::Core)
            .count();
        let product_count = spec
            .requirements
            .iter()
            .filter(|r| r.tier == RequirementTier::Product)
            .count();

        // 티어 결정 (가장 많은 티어 기준)
        let tier = if mvp_count >= core_count && mvp_count >= product_count {
            "mvp"
        } else if core_count >= product_count {
            "core"
        } else {
            "product"
        };

        // YAML 프론트매터 (GIDO 템플릿 형식)
        output.push_str("---\n");
        output.push_str(&format!("spec_id: \"{}\"\n", spec.name));
        output.push_str("version: \"1.0.0\"\n");
        output.push_str(&format!("status: {}\n", spec.status.as_str()));
        output.push_str(&format!("tier: {}\n", tier));
        output.push_str(&format!("created: \"{}\"\n", &spec.generated_at[..10])); // YYYY-MM-DD
        output.push_str(&format!("updated: \"{}\"\n", &spec.generated_at[..10]));
        output.push_str("author: \"GIDO Reverse Engineering\"\n");
        output.push_str(&format!(
            "description: \"{}개 소스 파일에서 역공학으로 추출한 스펙\"\n",
            spec.analyzed_files.len()
        ));
        output.push_str("standards:\n");
        output.push_str("  - \"EARS (Easy Approach to Requirements Syntax)\"\n");
        output.push_str("  - \"RFC 2119 키워드\"\n");
        output.push_str("related_files:\n");
        for file in spec.analyzed_files.iter().take(10) {
            output.push_str(&format!("  - \"{}\"\n", file));
        }
        output.push_str("---\n\n");

        // 제목
        let title = self.humanize_spec_name(&spec.name);
        output.push_str(&format!("# {}\n\n", title));

        // 1. 개요
        output.push_str("## 1. 개요\n\n");
        output.push_str(&format!(
            "{}개 소스 파일에서 역공학으로 자동 추출된 스펙입니다. 신뢰도 {:.1}%.\n\n",
            spec.analyzed_files.len(),
            spec.overall_confidence * 100.0
        ));

        // 1.1 표준 준수
        output.push_str("### 1.1 표준 준수 (Standard Compliance)\n\n");
        output.push_str("| 표준 | 버전 | 적용 범위 |\n");
        output.push_str("|------|------|----------|\n");
        output.push_str("| EARS (Easy Approach to Requirements Syntax) | - | 요구사항 형식 |\n");
        output.push_str("| RFC 2119 | - | MUST/SHOULD/MAY 키워드 |\n\n");

        // 2. 사용자 스토리
        output.push_str("## 2. 사용자 스토리 (User Stories)\n\n");
        output.push_str("### 2.1 페르소나\n\n");
        output.push_str("| 페르소나 | 설명 | 목표 |\n");
        output.push_str("|----------|------|------|\n");
        output.push_str("| 시스템 사용자 | 역공학으로 추출된 기능 사용자 | 기능 활용 |\n");
        output.push_str("| 개발자 | 코드 유지보수 담당 | 스펙 기반 개발 |\n\n");

        output.push_str("### 2.2 User Story 목록\n\n");

        // 요구사항에서 User Story 자동 생성 (상위 5개 MVP 기능)
        let mvp_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| {
                r.tier == RequirementTier::Mvp && r.category == RequirementCategory::Functional
            })
            .take(5)
            .collect();

        for (idx, req) in mvp_reqs.iter().enumerate() {
            output.push_str(&format!(
                "🟢 **[US-{:03}]** MVP - {}\n",
                idx + 1,
                self.extract_short_title(&req.source.element_name)
            ));
            output.push_str(&format!(
                "> **As a** 시스템 사용자,\n> **I want to** {},\n> **So that** 기능을 활용할 수 있다.\n\n",
                self.extract_action(&req.text)
            ));
        }

        // 3. 기능 요구사항
        output.push_str("## 3. 기능 요구사항 (Functional Requirements)\n\n");

        let func_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| r.category == RequirementCategory::Functional)
            .collect();

        if !func_reqs.is_empty() {
            // 도메인별로 그룹화 (파일 경로 기준)
            let mut domains: HashMap<String, Vec<&GeneratedRequirement>> = HashMap::new();
            for req in &func_reqs {
                let domain = self.extract_domain(&req.source.file);
                domains.entry(domain).or_default().push(req);
            }

            let mut domain_idx = 1;
            for (domain, reqs) in domains.iter() {
                output.push_str(&format!("### 3.{} {}\n\n", domain_idx, domain));

                for req in reqs {
                    output.push_str(&self.format_requirement_gido(req));
                }

                domain_idx += 1;
            }
        }

        // 4. 비기능 요구사항
        output.push_str("## 4. 비기능 요구사항 (Non-Functional Requirements)\n\n");

        // 4.1 성능
        let perf_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| r.category == RequirementCategory::Performance)
            .collect();

        if !perf_reqs.is_empty() {
            output.push_str("### 4.1 성능 (Performance)\n\n");
            for req in &perf_reqs {
                output.push_str(&self.format_requirement_gido(req));
            }
        }

        // 4.2 보안
        let sec_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| r.category == RequirementCategory::Security)
            .collect();

        if !sec_reqs.is_empty() {
            output.push_str("### 4.2 보안 (Security)\n\n");
            for req in &sec_reqs {
                output.push_str(&self.format_requirement_gido(req));
            }
        }

        // 5. 인터페이스 요구사항
        let if_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| r.category == RequirementCategory::Interface)
            .collect();

        if !if_reqs.is_empty() {
            output.push_str("## 5. 인터페이스 요구사항 (Interface Requirements)\n\n");
            for req in &if_reqs {
                output.push_str(&self.format_requirement_gido(req));
            }
        }

        // 6. 데이터 요구사항
        let data_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| r.category == RequirementCategory::Data)
            .collect();

        if !data_reqs.is_empty() {
            output.push_str("## 6. 데이터 요구사항 (Data Requirements)\n\n");
            for req in &data_reqs {
                output.push_str(&self.format_requirement_gido(req));
            }
        }

        // 7. 제약사항
        let con_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| r.category == RequirementCategory::Constraint)
            .collect();

        if !con_reqs.is_empty() {
            output.push_str("## 7. 제약사항 (Constraints)\n\n");
            for req in &con_reqs {
                output.push_str(&self.format_requirement_gido(req));
            }
        }

        // 요약 테이블
        output.push_str("---\n\n");
        output.push_str("## 요약\n\n");
        output.push_str("| 항목 | 값 |\n");
        output.push_str("|------|----|\n");
        output.push_str(&format!(
            "| 전체 요구사항 | {} |\n",
            spec.requirements.len()
        ));
        output.push_str(&format!("| 🟢 MVP | {} |\n", mvp_count));
        output.push_str(&format!("| 🔵 Core | {} |\n", core_count));
        output.push_str(&format!("| 🟡 Product | {} |\n", product_count));
        output.push_str(&format!(
            "| 분석 파일 수 | {} |\n",
            spec.analyzed_files.len()
        ));
        output.push_str(&format!(
            "| 전체 신뢰도 | {:.1}% |\n",
            spec.overall_confidence * 100.0
        ));

        // RFC 2119 참조
        output.push_str("\n---\n\n");
        output.push_str("## RFC 2119 키워드 참조\n\n");
        output.push_str("| 키워드 | 의미 |\n");
        output.push_str("|--------|------|\n");
        output.push_str("| MUST | 절대적 요구사항 |\n");
        output.push_str("| SHALL | 필수 행동 |\n");
        output.push_str("| SHOULD | 권장 사항 |\n");
        output.push_str("| MAY | 선택 사항 |\n");
        output.push_str("| MUST NOT | 금지 사항 |\n");

        // 변경 이력
        output.push_str("\n---\n\n");
        output.push_str("## 변경 이력\n\n");
        output.push_str("| 버전 | 날짜 | 작성자 | 변경 내용 |\n");
        output.push_str("|------|------|--------|----------|\n");
        output.push_str(&format!(
            "| 1.0.0 | {} | GIDO Reverse | 역공학 자동 생성 |\n",
            &spec.generated_at[..10]
        ));

        output
    }

    /// design.md 생성 (GIDO 템플릿 형식)
    pub fn to_design_markdown(&self, spec: &GeneratedSpec) -> String {
        let mut output = String::new();

        // YAML 프론트매터
        output.push_str("---\n");
        output.push_str(&format!("spec_id: \"{}\"\n", spec.name));
        output.push_str("version: \"1.0.0\"\n");
        output.push_str("---\n\n");

        let title = self.humanize_spec_name(&spec.name);
        output.push_str(&format!("# {} - 설계 문서\n\n", title));

        // 1. 아키텍처
        output.push_str("## 1. 아키텍처\n\n");
        output.push_str("```mermaid\ngraph TD\n");

        // 분석된 파일에서 모듈 구조 추출
        let mut modules: HashSet<String> = HashSet::new();
        for file in &spec.analyzed_files {
            if let Some(module) = self.extract_module_name(file) {
                modules.insert(module);
            }
        }

        output.push_str("    subgraph System[\"시스템 구조\"]\n");
        for (idx, module) in modules.iter().take(10).enumerate() {
            output.push_str(&format!("        M{}[\"{}\"]\n", idx, module));
        }
        output.push_str("    end\n");
        output.push_str("```\n\n");

        // 2. 분석된 파일 구조
        output.push_str("## 2. 파일 구조\n\n");
        output.push_str("```\n");
        for file in spec.analyzed_files.iter().take(30) {
            output.push_str(&format!("{}\n", file));
        }
        if spec.analyzed_files.len() > 30 {
            output.push_str(&format!(
                "... and {} more files\n",
                spec.analyzed_files.len() - 30
            ));
        }
        output.push_str("```\n\n");

        // 3. 데이터 모델 (구조체 기반)
        output.push_str("## 3. 데이터 모델\n\n");
        output.push_str(
            "> 역공학으로 추출된 데이터 구조입니다. 상세 정의는 소스 코드를 참조하세요.\n\n",
        );

        // 데이터 요구사항에서 추출
        let data_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| r.category == RequirementCategory::Data)
            .take(10)
            .collect();

        if !data_reqs.is_empty() {
            for req in data_reqs {
                output.push_str(&format!(
                    "### {}\n\n",
                    self.extract_short_title(&req.source.element_name)
                ));
                output.push_str(&format!("> Source: `{}`\n\n", req.source.file));
            }
        }

        output
    }

    /// tasks.md 생성 (GIDO 템플릿 형식)
    pub fn to_tasks_markdown(&self, spec: &GeneratedSpec) -> String {
        let mut output = String::new();

        // YAML 프론트매터
        output.push_str("---\n");
        output.push_str(&format!("spec_id: \"{}\"\n", spec.name));
        output.push_str("version: \"1.0.0\"\n");
        output.push_str("status: pending\n");
        output.push_str("---\n\n");

        let title = self.humanize_spec_name(&spec.name);
        output.push_str(&format!("# {} - 태스크 목록\n\n", title));

        // Phase 0: 스펙 검토
        output.push_str("## Phase 0: 스펙 검토\n\n");
        output.push_str("- [ ] 역공학 스펙 검토 및 승인\n");
        output.push_str("- [ ] 요구사항 우선순위 조정\n");
        output.push_str("- [ ] 누락된 요구사항 추가\n");
        output.push_str("- [ ] 불필요한 요구사항 제거\n\n");

        // 티어별 그룹화
        let mvp_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| r.tier == RequirementTier::Mvp)
            .collect();
        let core_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| r.tier == RequirementTier::Core)
            .collect();
        let product_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| r.tier == RequirementTier::Product)
            .collect();

        // Phase 1: MVP
        if !mvp_reqs.is_empty() {
            output.push_str("## Phase 1: MVP (🟢)\n\n");
            for (idx, req) in mvp_reqs.iter().enumerate() {
                output.push_str(&format!(
                    "- [ ] **TASK-MVP-{:03}**: {} ({})\n",
                    idx + 1,
                    self.extract_short_title(&req.source.element_name),
                    req.id
                ));
            }
            output.push('\n');
        }

        // Phase 2: Core
        if !core_reqs.is_empty() {
            output.push_str("## Phase 2: Core (🔵)\n\n");
            for (idx, req) in core_reqs.iter().enumerate() {
                output.push_str(&format!(
                    "- [ ] **TASK-CORE-{:03}**: {} ({})\n",
                    idx + 1,
                    self.extract_short_title(&req.source.element_name),
                    req.id
                ));
            }
            output.push('\n');
        }

        // Phase 3: Product
        if !product_reqs.is_empty() {
            output.push_str("## Phase 3: Product (🟡)\n\n");
            for (idx, req) in product_reqs.iter().enumerate() {
                output.push_str(&format!(
                    "- [ ] **TASK-PROD-{:03}**: {} ({})\n",
                    idx + 1,
                    self.extract_short_title(&req.source.element_name),
                    req.id
                ));
            }
            output.push('\n');
        }

        // 요약
        output.push_str("---\n\n");
        output.push_str("## 요약\n\n");
        output.push_str("| Phase | 태스크 수 | 상태 |\n");
        output.push_str("|-------|----------|------|\n");
        output.push_str("| Phase 0: 스펙 검토 | 4 | ☐ 대기 |\n");
        output.push_str(&format!("| Phase 1: MVP | {} | ☐ 대기 |\n", mvp_reqs.len()));
        output.push_str(&format!(
            "| Phase 2: Core | {} | ☐ 대기 |\n",
            core_reqs.len()
        ));
        output.push_str(&format!(
            "| Phase 3: Product | {} | ☐ 대기 |\n",
            product_reqs.len()
        ));

        output
    }

    /// acceptance.md 생성 (GIDO 템플릿 형식)
    pub fn to_acceptance_markdown(&self, spec: &GeneratedSpec) -> String {
        let mut output = String::new();

        // YAML 프론트매터
        output.push_str("---\n");
        output.push_str(&format!("id: {}-acceptance\n", spec.name));
        output.push_str(&format!(
            "title: \"{} 인수 조건\"\n",
            self.humanize_spec_name(&spec.name)
        ));
        output.push_str("version: \"1.0.0\"\n");
        output.push_str("type: acceptance\n");
        output.push_str("status: draft\n");
        output.push_str(&format!("created: \"{}\"\n", &spec.generated_at[..10]));
        output.push_str(&format!("updated: \"{}\"\n", &spec.generated_at[..10]));
        output.push_str(&format!("spec_id: {}\n", spec.name));
        output.push_str(&format!("depends: [{}]\n", spec.name));
        output.push_str("---\n\n");

        let title = self.humanize_spec_name(&spec.name);
        output.push_str(&format!("# {} 인수 조건 (Acceptance Criteria)\n\n", title));
        output.push_str("> 각 요구사항의 인수 조건을 Given-When-Then 형식으로 정의합니다.\n\n");
        output.push_str("---\n\n");

        // MVP 기능 요구사항에 대한 인수 조건 생성 (MVP가 없으면 신뢰도 상위 요구사항 사용)
        let mut func_reqs: Vec<_> = spec
            .requirements
            .iter()
            .filter(|r| {
                r.category == RequirementCategory::Functional && r.tier == RequirementTier::Mvp
            })
            .take(10)
            .collect();

        // MVP가 없으면 신뢰도 상위 Functional 요구사항 사용 (fallback)
        if func_reqs.is_empty() {
            let mut sorted: Vec<_> = spec
                .requirements
                .iter()
                .filter(|r| r.category == RequirementCategory::Functional)
                .collect();
            sorted.sort_by(|a, b| {
                b.confidence
                    .partial_cmp(&a.confidence)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            func_reqs = sorted.into_iter().take(10).collect();
        }

        // 그래도 없으면 모든 요구사항에서 상위 10개 사용
        if func_reqs.is_empty() {
            let mut sorted: Vec<_> = spec.requirements.iter().collect();
            sorted.sort_by(|a, b| {
                b.confidence
                    .partial_cmp(&a.confidence)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            func_reqs = sorted.into_iter().take(10).collect();
        }

        for (idx, req) in func_reqs.iter().enumerate() {
            output.push_str(&format!(
                "## AC-{:03} - {}\n\n",
                idx + 1,
                self.extract_short_title(&req.source.element_name)
            ));
            output.push_str(&format!("**요구사항 ID**: {}\n\n", req.id));

            output.push_str("### 시나리오 1: 정상 케이스\n\n");
            output.push_str("```gherkin\n");
            output.push_str("Given 시스템이 정상 상태이고\n");
            output.push_str(&format!(
                "When {} 기능을 실행하면\n",
                self.extract_short_title(&req.source.element_name)
            ));
            output.push_str("Then 예상된 결과가 반환되어야 한다\n");
            output.push_str("```\n\n");

            output.push_str("### 시나리오 2: 오류 케이스\n\n");
            output.push_str("```gherkin\n");
            output.push_str("Given 잘못된 입력이 주어졌을 때\n");
            output.push_str(&format!(
                "When {} 기능을 실행하면\n",
                self.extract_short_title(&req.source.element_name)
            ));
            output.push_str("Then 적절한 오류 메시지가 표시되어야 한다\n");
            output.push_str("```\n\n");

            output.push_str("---\n\n");
        }

        output
    }

    /// 스펙 이름을 사람이 읽기 좋은 형태로 변환
    pub(crate) fn humanize_spec_name(&self, name: &str) -> String {
        name.replace(['-', '_'], " ")
            .split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// 요구사항 텍스트에서 액션 추출
    fn extract_action(&self, text: &str) -> String {
        // "THE SYSTEM SHALL" 또는 "시스템은" 뒤의 텍스트 추출
        if let Some(idx) = text.find("SHALL") {
            let after = &text[idx + 5..];
            return after.trim().chars().take(50).collect::<String>() + "...";
        }
        if let Some(idx) = text.find("시스템은") {
            let after = &text[idx + 12..]; // "시스템은" is 4 chars * 3 bytes
            return after.trim().chars().take(50).collect::<String>() + "...";
        }
        text.chars().take(50).collect::<String>() + "..."
    }

    /// 파일 경로에서 도메인 추출
    fn extract_domain(&self, file_path: &str) -> String {
        let parts: Vec<&str> = file_path.split(&['/', '\\'][..]).collect();
        if parts.len() >= 2 {
            // src/commands/blog/ -> "Blog"
            // src/services/auth.rs -> "Auth"
            if let Some(idx) = parts.iter().position(|&p| {
                p == "commands" || p == "services" || p == "modules" || p == "components"
            }) {
                if let Some(domain) = parts.get(idx + 1) {
                    return self.humanize_spec_name(
                        domain
                            .trim_end_matches(".rs")
                            .trim_end_matches(".ts")
                            .trim_end_matches(".py"),
                    );
                }
            }
        }
        "General".to_string()
    }

    /// 파일 경로에서 모듈 이름 추출
    fn extract_module_name(&self, file_path: &str) -> Option<String> {
        let parts: Vec<&str> = file_path.split(&['/', '\\'][..]).collect();
        if parts.len() >= 2 {
            let filename = parts.last()?;
            let module_name = filename
                .trim_end_matches(".rs")
                .trim_end_matches(".ts")
                .trim_end_matches(".tsx")
                .trim_end_matches(".py")
                .trim_end_matches(".go")
                .trim_end_matches(".java");
            if module_name != "mod" && module_name != "index" && module_name != "__init__" {
                return Some(self.humanize_spec_name(module_name));
            }
        }
        None
    }

    /// 요소 이름에서 짧은 제목 추출
    pub(crate) fn extract_short_title(&self, element_name: &str) -> String {
        // snake_case -> Title Case
        element_name
            .replace(['_', '-'], " ")
            .split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// 개별 요구사항 포맷 (GIDO 템플릿 형식)
    fn format_requirement_gido(&self, req: &GeneratedRequirement) -> String {
        format!(
            "{} **[{}]** {} - {}\n{}\n- **Source**: `{}` - `{}`\n\n",
            req.tier.icon(),
            req.id,
            req.tier.label(),
            self.extract_short_title(&req.source.element_name),
            req.text,
            req.source.file,
            req.source.element_name
        )
    }

    /// 개별 요구사항 포맷 (기존 호환용)
    #[allow(dead_code)]
    fn format_requirement(&self, req: &GeneratedRequirement) -> String {
        format!(
            "{} **[{}]** {} _(confidence: {:.0}%)_\n\n{}\n\n> Source: `{}` - {} `{}`\n\n",
            req.tier.icon(),
            req.id,
            req.tier.label(),
            req.confidence * 100.0,
            req.text,
            req.source.file,
            req.source.element_type.as_str(),
            req.source.element_name
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyzers::{FileAnalysis, FunctionInfo, Visibility};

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

        assert!(markdown.contains("My Feature"));
        assert!(markdown.contains("G-SFR-")); // 새로운 G-* ID 형식
    }

    #[test]
    fn test_humanize_spec_name() {
        let generator = SpecGenerator::new();

        assert_eq!(generator.humanize_spec_name("my-feature"), "My Feature");
        assert_eq!(
            generator.humanize_spec_name("blog_automation"),
            "Blog Automation"
        );
        // "UserAuth" has no separator, so it's treated as a single word
        assert_eq!(generator.humanize_spec_name("UserAuth"), "UserAuth");
    }
}
