//! 스펙용 TRUST+ 품질 분석기
//!
//! 스펙 디렉토리에 특화된 TRUST+ 분석 (SDD + NIA 통합)
//! T - Traceability + Tested: RTM 연결, 인수 조건, 테스트 체크리스트
//! R - Rapid + Readable: 반복 개첵, EARS 형식, 요구사항 ID 체계
//! U - User-centric + Unified: User Story, 템플릿 준수, frontmatter
//! S - Standard + Secured: 전자정부 프레임워크, 보안 요구사항
//! T - Test-driven + Trackable: TDD, 요구사항 추적, tasks.md

use regex::Regex;
use std::fs;
use std::path::Path;

/// 스펙용 TRUST+ 분석 결과 (SDD + NIA 통합)
#[derive(Debug, Clone, Default)]
pub struct SpecTrust10Analysis {
    // T - Traceability: 요구사항-설계-코드 연결
    pub traceability: f64,

    // T - Tested: 인수 조건 검증
    pub tested: f64,

    // R - Rapid: 반복 개발 속도
    pub rapid: f64,

    // R - Readable: 문서 가독성
    pub readable: f64,

    // U - User-centric: 사용자 중심 설계
    pub user_centric: f64,

    // U - Unified: 템플릿 통일성
    pub unified: f64,

    // S - Standard: 표준 준수
    pub standard: f64,

    // S - Secured: 보안 요구사항
    pub secured: f64,

    // T - Test-driven: 테스트 주도 개발
    pub test_driven: f64,

    // T - Trackable: 변경 추적 가능성
    pub trackable: f64,

    pub details: SpecTrust10Details,
}

/// 스펙용 TRUST+ 상세 정보 (SDD + NIA 통합)
#[derive(Debug, Clone, Default)]
pub struct SpecTrust10Details {
    // Traceability - 추적성 (RTM 연결)
    pub has_rtm: bool,                    // RTM(추적표) 존재
    pub rtm_entries: usize,               // RTM 연결 항목 수
    pub requirement_to_design_link: bool, // 요구사항-설계 연결
    pub requirement_to_task_link: bool,   // 요구사항-태스크 연결

    // Tested - 검증 완료
    pub has_acceptance: bool,
    pub acceptance_criteria_count: usize,
    pub has_test_checklist: bool,
    pub test_checklist_count: usize,

    // Rapid - 신속성 (반복 개발)
    pub has_sprint_plan: bool,     // Sprint/Phase 계획
    pub sprint_count: usize,       // Sprint/Phase 수
    pub has_risk_management: bool, // 리스크 관리

    // Readable - 가독성
    pub ears_format_count: usize,  // EARS 형식 요구사항 수
    pub total_requirements: usize, // 전체 요구사항 수
    pub ears_compliance_rate: f64, // EARS 준수율
    pub has_proper_sections: bool, // 섹션 구조화
    pub has_glossary: bool,        // 용어 정의

    // User-centric - 사용자 중심
    pub has_user_stories: bool,     // User Story 존재
    pub user_story_count: usize,    // User Story 수
    pub has_feedback_section: bool, // 피드백 섹션

    // Unified - 통일성
    pub has_frontmatter: bool,
    pub has_requirements_md: bool,
    pub has_design_md: bool,
    pub has_tasks_md: bool,
    pub template_compliance_rate: f64,

    // Standard - 표준 준수
    pub has_egovframe: bool,            // 전자정부 프레임워크
    pub follows_nia_standards: bool,    // NIA 표준 준수
    pub has_compliance_checklist: bool, // 컴플라이언스 체크리스트

    // Secured - 보안성
    pub security_requirements_count: usize, // G-SER-* 개수
    pub has_security_section: bool,

    // Test-driven - 테스트 주도
    pub has_tdd_section: bool,    // TDD 섹션
    pub tdd_mention_count: usize, // TDD 언급 횟수

    // Trackable - 추적 가능성
    pub requirement_ids_count: usize, // 요구사항 ID 개수
    pub has_status_tracking: bool,    // status 필드 존재
    pub tasks_with_status: usize,     // 상태가 있는 태스크 수
    pub total_tasks: usize,
}

impl SpecTrust10Analysis {
    /// TRUST 5 가중치 점수 계산 (사용자 요청사항)
    /// Total Score = (T_map × 0.2) + (R_syntax × 0.2) + (U_std × 0.2) + (S_sec × 0.2) + (T_cov × 0.2)
    ///
    /// 매핑:
    /// - T_map: (Traceability + Trackable) / 2
    /// - R_syntax: Readable (EARS 형식 준수율)
    /// - U_std: Unified (템플릿 준수)
    /// - S_sec: Secured (보안 요구사항)
    /// - T_cov: (Tested + Test-driven) / 2
    pub fn overall_score(&self) -> f64 {
        let t_map = (self.traceability + self.trackable) / 2.0;
        let r_syntax = self.readable;
        let u_std = self.unified;
        let s_sec = self.secured;
        let t_cov = (self.tested + self.test_driven) / 2.0;

        (t_map * 0.2) + (r_syntax * 0.2) + (u_std * 0.2) + (s_sec * 0.2) + (t_cov * 0.2)
    }

    /// TRUST+ 전체 점수 (적용 가능한 요소만 평균) - 참고용
    /// Standard(전자정부프레임워크)는 eGovFrame 관련 스펙에만 적용
    pub fn trust10_plus_score(&self) -> f64 {
        let mut total = self.traceability
            + self.tested
            + self.rapid
            + self.readable
            + self.user_centric
            + self.unified
            + self.secured
            + self.test_driven
            + self.trackable;
        let mut count = 9.0;

        // Standard는 eGovFrame 관련 스펙에만 포함
        if self.details.has_egovframe {
            total += self.standard;
            count += 1.0;
        }

        total / count
    }
}

/// 스펙용 TRUST 5 분석기
pub struct SpecTrust10Analyzer {
    spec_dir: std::path::PathBuf,
}

impl SpecTrust10Analyzer {
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            spec_dir: path.as_ref().to_path_buf(),
        }
    }

    /// 전체 TRUST+ 분석 수행 (SDD + NIA 통합)
    pub fn analyze(&self) -> SpecTrust10Analysis {
        let mut analysis = SpecTrust10Analysis::default();

        // 파일 읽기
        let requirements_content =
            fs::read_to_string(self.spec_dir.join("requirements.md")).unwrap_or_default();
        let design_content = fs::read_to_string(self.spec_dir.join("design.md")).ok();
        let tasks_content = fs::read_to_string(self.spec_dir.join("tasks.md")).ok();
        let acceptance_content = fs::read_to_string(self.spec_dir.join("acceptance.md")).ok();

        // 전체 요구사항 수 먼저 계산 (모든 함수에서 공유)
        let total_requirements = Self::count_unique_requirements(&requirements_content);
        analysis.details.total_requirements = total_requirements;

        // NIA-TRUST+ 통합 분석
        self.analyze_traceability(
            &mut analysis,
            &requirements_content,
            &design_content,
            &tasks_content,
            total_requirements,
        );

        self.analyze_tested(
            &mut analysis,
            &acceptance_content,
            &tasks_content,
            total_requirements,
        );

        self.analyze_rapid(&mut analysis, &tasks_content, total_requirements);

        self.analyze_readable(&mut analysis, &requirements_content, total_requirements);

        self.analyze_user_centric(
            &mut analysis,
            &requirements_content,
            &acceptance_content,
            total_requirements,
        );

        self.analyze_unified(
            &mut analysis,
            &requirements_content,
            &design_content,
            &tasks_content,
        );

        self.analyze_standard(&mut analysis, &requirements_content);

        self.analyze_secured(&mut analysis, &requirements_content);

        self.analyze_test_driven(
            &mut analysis,
            &requirements_content,
            &tasks_content,
            &acceptance_content,
            total_requirements,
        );

        self.analyze_trackable(
            &mut analysis,
            &requirements_content,
            &tasks_content,
            total_requirements,
        );

        analysis
    }

    /// 고유 요구사항 ID 수 계산 (모든 함수에서 공유)
    fn count_unique_requirements(content: &str) -> usize {
        let req_id_patterns = [
            Regex::new(r"G-[A-Z]{3}-\d{3}").unwrap(),
            Regex::new(r"G-[A-Z\-]+-\d{3}").unwrap(),
        ];
        let mut unique_reqs = std::collections::HashSet::new();
        for re in &req_id_patterns {
            for mat in re.find_iter(content) {
                unique_reqs.insert(mat.as_str().to_string());
            }
        }
        unique_reqs.len()
    }

    /// T - Tested 분석 (인수 조건 품질) — 세부 항목 검증
    ///
    /// 100점 만점:
    /// - acceptance.md 존재 (5점): 파일 자체가 있는지
    /// - AC 커버리지 (15점): AC수 / 요구사항수 비율 (50%↑=15, 30%=10, 10%=5)
    /// - Gherkin 구조 (20점): Given/When/Then을 갖춘 AC 비율
    /// - AC→요구사항 ID 연결 (15점): AC에서 G-XXX ID를 참조하는 비율
    /// - 예상 결과 명시 (15점): "Expected", "기대 결과", "Then" 결과값
    /// - 체크리스트 항목 (10점): - [ ] 실행 가능한 테스트 항목
    /// - 에지 케이스/예외 (10점): 예외, 에러, 실패 케이스
    /// - 부정/경계값 테스트 (10점): "유효하지 않은", "최소/최대", "초과"
    fn analyze_tested(
        &self,
        analysis: &mut SpecTrust10Analysis,
        acceptance: &Option<String>,
        tasks: &Option<String>,
        total_requirements: usize,
    ) {
        analysis.details.has_acceptance = acceptance.is_some();
        let acc_content = acceptance.as_deref().unwrap_or("");

        // AC 항목 수
        let ac_pattern =
            Regex::new(r"(?i)(AC-\d+|###\s*AC-|###\s*인수\s*조건|###\s*Acceptance)").unwrap();
        analysis.details.acceptance_criteria_count = ac_pattern.find_iter(acc_content).count();

        // 체크리스트
        let checklist_pattern = Regex::new(r"- \[ \]|\- \[x\]").unwrap();
        analysis.details.has_test_checklist = checklist_pattern.is_match(acc_content);
        analysis.details.test_checklist_count = checklist_pattern.find_iter(acc_content).count();

        // tasks.md에서 테스트 관련 태스크
        if let Some(content) = tasks {
            let test_task_pattern = Regex::new(r"(?i)(테스트|test|QA|E2E|검증)").unwrap();
            if test_task_pattern.is_match(content) {
                analysis.details.has_test_checklist = true;
            }
        }

        let mut score: f64 = 0.0;

        // 1. acceptance.md 존재 (5점)
        if analysis.details.has_acceptance {
            score += 5.0;
        }

        // 2. AC 커버리지 (15점) — AC수 / 요구사항수
        if total_requirements > 0 && analysis.details.acceptance_criteria_count > 0 {
            let coverage =
                analysis.details.acceptance_criteria_count as f64 / total_requirements as f64;
            if coverage >= 0.5 {
                score += 15.0;
            } else if coverage >= 0.3 {
                score += 10.0;
            } else if coverage >= 0.1 {
                score += 5.0;
            }
        }

        // 3. Gherkin 구조 (20점) — Given/When/Then을 갖춘 AC
        if !acc_content.is_empty() {
            let given_count = Regex::new(r"(?i)\bGiven\b")
                .unwrap()
                .find_iter(acc_content)
                .count();
            let when_count = Regex::new(r"(?i)\bWhen\b")
                .unwrap()
                .find_iter(acc_content)
                .count();
            let then_count = Regex::new(r"(?i)\bThen\b")
                .unwrap()
                .find_iter(acc_content)
                .count();
            // Given/When/Then 모두 있어야 Gherkin으로 인정
            let gherkin_scenarios = given_count.min(when_count).min(then_count);
            if gherkin_scenarios >= 5 {
                score += 20.0;
            } else if gherkin_scenarios >= 3 {
                score += 15.0;
            } else if gherkin_scenarios >= 1 {
                score += 8.0;
            }
        }

        // 4. AC→요구사항 ID 연결 (15점) — AC에서 G-XXX 참조
        if !acc_content.is_empty() {
            let req_in_acc = Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}")
                .unwrap()
                .find_iter(acc_content)
                .count();
            if analysis.details.acceptance_criteria_count > 0 {
                let link_rate =
                    req_in_acc as f64 / analysis.details.acceptance_criteria_count as f64;
                if link_rate >= 0.5 {
                    score += 15.0;
                } else if link_rate >= 0.2 {
                    score += 10.0;
                } else if req_in_acc > 0 {
                    score += 5.0;
                }
            }
        }

        // 5. 예상 결과 명시 (15점) — "Expected", "기대", "결과" 패턴
        if !acc_content.is_empty() {
            let expected_count =
                Regex::new(r"(?i)(기대\s*결과|Expected|예상\s*결과|결과값|Then.*한다|Then.*된다)")
                    .unwrap()
                    .find_iter(acc_content)
                    .count();
            if expected_count >= 5 {
                score += 15.0;
            } else if expected_count >= 3 {
                score += 10.0;
            } else if expected_count >= 1 {
                score += 5.0;
            }
        }

        // 6. 체크리스트 항목 (10점)
        if analysis.details.test_checklist_count >= 10 {
            score += 10.0;
        } else if analysis.details.test_checklist_count >= 5 {
            score += 7.0;
        } else if analysis.details.test_checklist_count >= 1 {
            score += 3.0;
        }

        // 7. 에지 케이스/예외 (10점)
        if !acc_content.is_empty() {
            let edge_count =
                Regex::new(r"(?i)(예외|에러|실패|Error|Exception|Fail|Edge\s*case|오류)")
                    .unwrap()
                    .find_iter(acc_content)
                    .count();
            if edge_count >= 3 {
                score += 10.0;
            } else if edge_count >= 1 {
                score += 5.0;
            }
        }

        // 8. 부정/경계값 테스트 (10점)
        if !acc_content.is_empty() {
            let boundary_count = Regex::new(r"(?i)(유효하지\s*않|잘못된|최소|최대|초과|미만|경계|boundary|invalid|경과|시간\s*초과|null|undefined|빈\s*값)")
                .unwrap().find_iter(acc_content).count();
            if boundary_count >= 3 {
                score += 10.0;
            } else if boundary_count >= 1 {
                score += 5.0;
            }
        }

        analysis.tested = score.min(100.0);
    }

    /// R - Readable 분석 (문서 가독성) — 세부 항목 검증
    ///
    /// 100점 만점:
    /// - EARS 패턴 사용 (20점): WHEN/IF/SHALL/MUST가 포함된 요구사항 라인 비율
    /// - RFC 2119 키워드 (20점): MUST/SHALL/SHOULD/MAY 포함 라인 비율
    /// - 티어 마킹 (15점): 🟢/🔵/🟡/🔴 마킹 포함 라인 비율
    /// - 요구사항 ID 포함 (15점): [G-XXX-NNN] 포함 라인 비율
    /// - 섹션 번호 구조 (10점): ## 1. ## 2. 등 번호 섹션
    /// - 용어 정의 섹션 (10점): 용어 정의/용어집/Glossary
    /// - 표/다이어그램 활용 (10점): 마크다운 테이블, 코드블록 다이어그램
    fn analyze_readable(
        &self,
        analysis: &mut SpecTrust10Analysis,
        requirements: &str,
        total_requirements: usize,
    ) {
        // 전체 라인 수
        let total_lines = requirements
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count();
        if total_lines == 0 {
            analysis.readable = 0.0;
            return;
        }

        // 분모: total_requirements 사용 (frontmatter의 요구사항 수)
        // 긍정적 정의 — YAML/테이블/코드블록 배제 불필요
        let id_re = Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}").unwrap();
        let ears_line_re = Regex::new(r"(?i)\b(WHEN|SHALL|MUST|SHOULD|MAY)\b").unwrap();
        let denominator = total_requirements.max(1);

        // EARS 카운트
        let ears_lines = requirements
            .lines()
            .filter(|l| ears_line_re.is_match(l))
            .count();
        analysis.details.ears_format_count = ears_lines;

        // EARS 준수율 — 요구사항 라인 대비 EARS 키워드 포함 라인 비율
        analysis.details.ears_compliance_rate = if denominator > 0 {
            (ears_lines as f64 / denominator as f64 * 100.0).min(100.0)
        } else {
            0.0
        };

        // 섹션 구조화
        let section_pattern = Regex::new(r"(?m)^##\s+\d+\.").unwrap();
        analysis.details.has_proper_sections = section_pattern.is_match(requirements);

        // 용어 정의
        analysis.details.has_glossary = requirements.contains("용어 정의")
            || requirements.contains("용어집")
            || requirements.contains("Glossary");

        let mut score: f64 = 0.0;

        // 1. EARS 패턴 사용 (20점) — EARS 키워드 포함 라인 / 요구사항 라인
        let ears_rate = ears_lines as f64 / denominator as f64;
        score += (ears_rate * 20.0).min(20.0);

        // 2. RFC 2119 키워드 (20점) — 볼드 포함 MUST/SHALL 등
        let rfc2119_re =
            Regex::new(r"\*?\*?(MUST|SHALL|SHOULD|MAY|MUST NOT|SHALL NOT)\*?\*?").unwrap();
        let rfc2119_lines = requirements
            .lines()
            .filter(|l| rfc2119_re.is_match(l))
            .count();
        let rfc2119_rate = rfc2119_lines as f64 / denominator as f64;
        score += (rfc2119_rate * 20.0).min(20.0);

        // 3. 티어 마킹 (15점) — 🟢/🔵/🟡/🔴 포함 라인 / 요구사항 라인
        let tier_re = Regex::new(r"[🟢🔵🟡🔴]").unwrap();
        let tier_lines = requirements.lines().filter(|l| tier_re.is_match(l)).count();
        let tier_rate = tier_lines as f64 / denominator as f64;
        score += (tier_rate * 15.0).min(15.0);

        // 4. 요구사항 ID 포함 (15점) — G-XXX 포함 라인 / 요구사항 라인
        let id_lines = requirements.lines().filter(|l| id_re.is_match(l)).count();
        let id_rate = id_lines as f64 / denominator as f64;
        score += (id_rate * 15.0).min(15.0);

        // 5. 섹션 번호 구조 (10점)
        let numbered_sections = section_pattern.find_iter(requirements).count();
        if numbered_sections >= 5 {
            score += 10.0;
        } else if numbered_sections >= 3 {
            score += 7.0;
        } else if numbered_sections >= 1 {
            score += 4.0;
        }

        // 6. 용어 정의 섹션 (10점)
        if analysis.details.has_glossary {
            score += 10.0;
        }

        // 7. 표/다이어그램 활용 (10점) — 마크다운 테이블 행(| ... |) 수
        let table_rows = Regex::new(r"^\|.*\|$")
            .unwrap()
            .find_iter(requirements)
            .count();
        if table_rows >= 10 {
            score += 10.0;
        } else if table_rows >= 5 {
            score += 7.0;
        } else if table_rows >= 2 {
            score += 4.0;
        }

        analysis.readable = score.min(100.0);
    }

    /// U - Unified 분석 (템플릿 준수) — 세부 항목 검증
    ///
    /// 100점 만점:
    /// - requirements.md 존재+내용 (15점): 파일 존재(5) + 내용 500자 이상(10)
    /// - frontmatter 필수 필드 (15점): spec_id(5) + tier/status(5) + version(5)
    /// - design.md 존재+내용 (20점): 파일 존재(10) + 내용 300자 이상(10)
    /// - tasks.md 존재+내용 (15점): 파일 존재(10) + 태스크 3개 이상(5)
    /// - acceptance.md 존재+내용 (15점): 파일 존재(10) + AC 3개 이상(5)
    /// - 파일 간 ID 일관성 (20점): 각 파일에서 같은 ID 체계 사용
    fn analyze_unified(
        &self,
        analysis: &mut SpecTrust10Analysis,
        requirements: &str,
        design: &Option<String>,
        tasks: &Option<String>,
    ) {
        analysis.details.has_requirements_md = !requirements.is_empty();
        analysis.details.has_design_md = design.is_some();
        analysis.details.has_tasks_md = tasks.is_some();
        analysis.details.has_frontmatter = requirements.starts_with("---");

        let acceptance_content = fs::read_to_string(self.spec_dir.join("acceptance.md")).ok();
        let has_acceptance = acceptance_content.is_some();

        let mut compliance_items = 0;
        let total_items = 5;
        if analysis.details.has_requirements_md {
            compliance_items += 1;
        }
        if analysis.details.has_design_md {
            compliance_items += 1;
        }
        if analysis.details.has_tasks_md {
            compliance_items += 1;
        }
        if analysis.details.has_frontmatter {
            compliance_items += 1;
        }
        if has_acceptance {
            compliance_items += 1;
        }
        analysis.details.template_compliance_rate =
            (compliance_items as f64 / total_items as f64) * 100.0;

        let mut score: f64 = 0.0;

        // 1. requirements.md (15점)
        if analysis.details.has_requirements_md {
            score += 5.0;
            if requirements.len() >= 500 {
                score += 10.0;
            } else if requirements.len() >= 200 {
                score += 5.0;
            }
        }

        // 2. frontmatter 필수 필드 (15점)
        if analysis.details.has_frontmatter {
            // frontmatter 추출
            let fm_end = requirements.find("\n---").unwrap_or(requirements.len());
            let fm = &requirements[..fm_end];
            let has_spec_id = fm.contains("spec_id:");
            let has_tier = fm.contains("tier:");
            let has_status = fm.contains("status:");
            let has_version = fm.contains("version:");
            if has_spec_id {
                score += 5.0;
            }
            if has_tier || has_status {
                score += 5.0;
            }
            if has_version {
                score += 5.0;
            }
        }

        // 3. design.md (20점)
        if let Some(content) = design {
            score += 10.0;
            if content.len() >= 300 {
                score += 10.0;
            } else if content.len() >= 100 {
                score += 5.0;
            }
        }

        // 4. tasks.md (15점)
        if let Some(content) = tasks {
            score += 10.0;
            let task_count = Regex::new(r"- \[[ x]\]")
                .unwrap()
                .find_iter(content)
                .count();
            if task_count >= 3 {
                score += 5.0;
            }
        }

        // 5. acceptance.md (15점)
        if let Some(ref content) = acceptance_content {
            score += 10.0;
            let ac_count = Regex::new(r"(?i)(AC-\d+|###\s*AC-|###\s*인수)")
                .unwrap()
                .find_iter(content)
                .count();
            if ac_count >= 3 {
                score += 5.0;
            }
        }

        // 6. 파일 간 ID 일관성 (20점) — 같은 G-XXX ID가 여러 파일에 등장
        let req_ids: std::collections::HashSet<String> =
            Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}")
                .unwrap()
                .find_iter(requirements)
                .map(|m| m.as_str().to_string())
                .collect();
        if !req_ids.is_empty() {
            let design_ids: std::collections::HashSet<String> =
                design
                    .as_deref()
                    .map_or_else(std::collections::HashSet::new, |c| {
                        Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}")
                            .unwrap()
                            .find_iter(c)
                            .map(|m| m.as_str().to_string())
                            .collect()
                    });
            let tasks_ids: std::collections::HashSet<String> =
                tasks
                    .as_deref()
                    .map_or_else(std::collections::HashSet::new, |c| {
                        Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}")
                            .unwrap()
                            .find_iter(c)
                            .map(|m| m.as_str().to_string())
                            .collect()
                    });
            // req↔design 교집합
            let design_overlap = req_ids.intersection(&design_ids).count();
            let tasks_overlap = req_ids.intersection(&tasks_ids).count();
            if design_overlap > 0 && tasks_overlap > 0 {
                score += 20.0;
            } else if design_overlap > 0 || tasks_overlap > 0 {
                score += 12.0;
            }
        }

        analysis.unified = score.min(100.0);
    }

    /// S - Secured 분석 (보안 요구사항)
    fn analyze_secured(&self, analysis: &mut SpecTrust10Analysis, requirements: &str) {
        // G-SER-* 보안 요구사항 패턴
        let security_pattern = Regex::new(r"G-SER-[A-Z]+-\d{3}").unwrap();
        analysis.details.security_requirements_count =
            security_pattern.find_iter(requirements).count();

        // 보안 섹션 확인
        analysis.details.has_security_section = requirements.contains("보안 요구사항")
            || requirements.contains("Security")
            || requirements.contains("G-SER-");

        // Secured 점수 계산
        let mut score: f64 = 0.0;

        // 1. 보안 요구사항 항목 수 (40점) — G-SER-XXX ID가 있는 요구사항 개수
        if analysis.details.security_requirements_count >= 3 {
            score += 40.0;
        } else if analysis.details.security_requirements_count >= 2 {
            score += 25.0;
        } else if analysis.details.security_requirements_count >= 1 {
            score += 15.0;
        }

        // 2. 보안 카테고리 다양성 (30점) — 인증/인가/암호화/입력검증/로깅 중 커버 영역
        let sec_lower = requirements.to_lowercase();
        let categories = [
            (sec_lower.contains("authentication")
                || sec_lower.contains("인증")
                || sec_lower.contains("로그인")), // 인증
            (sec_lower.contains("authorization")
                || sec_lower.contains("인가")
                || sec_lower.contains("권한")), // 인가
            (sec_lower.contains("encrypt")
                || sec_lower.contains("암호화")
                || sec_lower.contains("tls")
                || sec_lower.contains("ssl")), // 암호화
            (sec_lower.contains("validation")
                || sec_lower.contains("sanitize")
                || sec_lower.contains("입력 검증")
                || sec_lower.contains("xss")
                || sec_lower.contains("sql injection")), // 입력검증
            (sec_lower.contains("logging")
                || sec_lower.contains("audit")
                || sec_lower.contains("로깅")
                || sec_lower.contains("감사")
                || sec_lower.contains("접근 로그")), // 로깅
        ];
        let covered = categories.iter().filter(|&&c| c).count();
        match covered {
            5 => score += 30.0,
            4 => score += 25.0,
            3 => score += 20.0,
            2 => score += 15.0,
            1 => score += 5.0,
            _ => {}
        }

        // 3. 데이터 민감도 분류 (20점) — PII, 개인정보, 민감데이터 관련 요구사항
        let has_sensitivity = requirements.contains("개인정보")
            || requirements.contains("PII")
            || requirements.contains("민감")
            || requirements.contains("고유식별")
            || requirements.contains("주민등록")
            || requirements.contains("GDPR")
            || requirements.contains("데이터 보호")
            || requirements.contains("K-LAW")
            || requirements.contains("정보보호");
        if has_sensitivity {
            score += 20.0;
        }

        // 4. 보안 테스트/검증 요구사항 (10점)
        let has_security_test = requirements.contains("보안 테스트")
            || requirements.contains("침투 테스트")
            || requirements.contains("취약점 스캔")
            || requirements.contains("OWASP")
            || requirements.contains("보안 검증")
            || requirements.contains("security test")
            || requirements.contains("penetration");
        if has_security_test {
            score += 10.0;
        }

        analysis.secured = score.min(100.0);
    }

    /// T - Trackable 분석 (추적 가능성) — 세부 항목 검증
    ///
    /// 100점 만점:
    /// - ID 체계 일관성 (20점): G-XXX-NNN 패턴 사용 비율
    /// - ID 커버리지 (20점): ID가 부여된 요구사항 / 전체 요구사항
    /// - 상태 추적 (20점): 상태(draft/review/done)가 표시된 요구사항 / 전체
    /// - 태스크-요구사항 연결 (20점): G-XXX를 참조하는 태스크 / 전체 태스크
    /// - 태스크 진행률 (10점): 완료 태스크 / 전체 태스크
    /// - 상태값 다양성 (10점): 3종 이상 상태값 사용
    fn analyze_trackable(
        &self,
        analysis: &mut SpecTrust10Analysis,
        requirements: &str,
        tasks: &Option<String>,
        total_requirements: usize,
    ) {
        // 요구사항 ID 수
        let req_id_pattern = Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}").unwrap();
        analysis.details.requirement_ids_count = req_id_pattern.find_iter(requirements).count();

        // status 추적
        analysis.details.has_status_tracking =
            requirements.contains("status:") || requirements.contains("status =");

        // tasks.md
        if let Some(content) = tasks {
            let task_pattern = Regex::new(r"- \[[ x]\]").unwrap();
            analysis.details.total_tasks = task_pattern.find_iter(content).count();
            let completed_pattern = Regex::new(r"- \[x\]").unwrap();
            analysis.details.tasks_with_status = completed_pattern.find_iter(content).count();
        }

        let mut score: f64 = 0.0;

        // 1. ID 체계 일관성 (20점) — G-XXX 패턴이 요구사항에 부여된 비율
        if total_requirements > 0 {
            let id_rate = analysis.details.requirement_ids_count as f64 / total_requirements as f64;
            if id_rate >= 1.0 {
                score += 20.0;
            } else if id_rate >= 0.7 {
                score += 15.0;
            } else if id_rate >= 0.4 {
                score += 10.0;
            } else if id_rate > 0.0 {
                score += 5.0;
            }
        }

        // 2. ID 커버리지 (20점) — 고유 ID 수 / 요구사항 수
        if total_requirements > 0 {
            let unique_ids = Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}")
                .unwrap()
                .find_iter(requirements)
                .map(|m| m.as_str().to_string())
                .collect::<std::collections::HashSet<_>>()
                .len();
            let coverage = unique_ids as f64 / total_requirements as f64;
            if coverage >= 0.9 {
                score += 20.0;
            } else if coverage >= 0.6 {
                score += 14.0;
            } else if coverage >= 0.3 {
                score += 8.0;
            } else if unique_ids > 0 {
                score += 4.0;
            }
        }

        // 3. 상태 추적 (20점) — status 필드가 있는 항목 / 전체 요구사항
        if total_requirements > 0 {
            let status_count = Regex::new(r"(?i)status\s*[:：]\s*\S+")
                .unwrap()
                .find_iter(requirements)
                .count();
            let status_rate = status_count as f64 / total_requirements as f64;
            if status_rate >= 0.8 {
                score += 20.0;
            } else if status_rate >= 0.5 {
                score += 14.0;
            } else if status_rate >= 0.2 {
                score += 8.0;
            } else if status_count > 0 {
                score += 4.0;
            }
        }

        // 4. 태스크-요구사항 연결 (20점)
        if analysis.details.total_tasks > 0 {
            let tasks_with_req = tasks.as_deref().map_or(0, |c| {
                Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}")
                    .unwrap()
                    .find_iter(c)
                    .count()
            });
            let link_rate = tasks_with_req as f64 / analysis.details.total_tasks as f64;
            if link_rate >= 0.8 {
                score += 20.0;
            } else if link_rate >= 0.5 {
                score += 14.0;
            } else if link_rate >= 0.2 {
                score += 8.0;
            } else if tasks_with_req > 0 {
                score += 4.0;
            }
        }

        // 5. 태스크 진행률 (10점)
        if analysis.details.total_tasks > 0 {
            let progress =
                analysis.details.tasks_with_status as f64 / analysis.details.total_tasks as f64;
            if progress >= 0.8 {
                score += 10.0;
            } else if progress >= 0.5 {
                score += 7.0;
            } else if progress >= 0.1 {
                score += 4.0;
            }
        }

        // 6. 상태값 다양성 (10점)
        let status_values: std::collections::HashSet<String> =
            Regex::new(r"(?i)status\s*[:：]\s*(\S+)")
                .unwrap()
                .captures_iter(requirements)
                .filter_map(|c| c.get(1).map(|m| m.as_str().to_lowercase()))
                .collect();
        if status_values.len() >= 4 {
            score += 10.0;
        } else if status_values.len() >= 3 {
            score += 7.0;
        } else if status_values.len() >= 2 {
            score += 4.0;
        }

        analysis.trackable = score.min(100.0);
    }

    /// T - Traceability 분석 (추적성) — 세부 항목 검증
    ///
    /// 100점 만점:
    /// - RTM 섹션/테이블 존재 (10점)
    /// - RTM 엔트리 충실도 (25점): RTM 행 수 / 요구사항 수 비율
    /// - 요구사항→설계 매핑 (20점): design.md에서 G-XXX ID 참조 수 / total_reqs
    /// - 요구사항→태스크 매핑 (20점): tasks.md에서 G-XXX ID 참조 수 / total_reqs
    /// - 설계→요구사항 역참조 (15점): design.md에 요구사항 ID 테이블/섹션
    /// - 태스크→요구사항 역참조 (10점): tasks.md에 reqs/Requirement 필드
    fn analyze_traceability(
        &self,
        analysis: &mut SpecTrust10Analysis,
        requirements: &str,
        design: &Option<String>,
        tasks: &Option<String>,
        total_requirements: usize,
    ) {
        // RTM 존재 — 키워드가 아닌 구조적 확인 (테이블 행 또는 RTM 헤더 섹션)
        let has_rtm_table = Regex::new(r"\|\s*G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}")
            .unwrap()
            .is_match(design.as_deref().unwrap_or(""))
            || Regex::new(r"\|\s*G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}")
                .unwrap()
                .is_match(requirements);

        let has_rtm_section = Regex::new(r"(?i)(##\s+.*RTM|##\s+.*추적\s*표|##\s+.*Traceability)")
            .unwrap()
            .is_match(design.as_deref().unwrap_or(""))
            || Regex::new(r"(?i)(##\s+.*RTM|##\s+.*추적\s*표)")
                .unwrap()
                .is_match(requirements);

        analysis.details.has_rtm = has_rtm_table || has_rtm_section;

        // RTM 엔트리 수 — 테이블 행 + 역참조 기반
        let mut rtm_count = 0;
        let rtm_table_re = Regex::new(r"\|\s*G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}").unwrap();
        for content in &[design.as_deref().unwrap_or(""), requirements] {
            rtm_count += rtm_table_re.find_iter(content).count();
        }
        if let Some(content) = tasks {
            let req_ref = Regex::new(r"Requirement:\s*G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}").unwrap();
            rtm_count += req_ref.find_iter(content).count();
            let req_link = Regex::new(r"reqs:\s*\[.*G-[A-Z]+-\d+").unwrap();
            rtm_count += req_link.find_iter(content).count();
        }
        analysis.details.rtm_entries = rtm_count;

        // 설계 매핑
        let design_req_ids = design.as_deref().map_or(0, |c| {
            Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}")
                .unwrap()
                .find_iter(c)
                .count()
        });
        analysis.details.requirement_to_design_link = design_req_ids > 0;

        // 태스크 매핑
        let tasks_req_ids = tasks.as_deref().map_or(0, |c| {
            Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}")
                .unwrap()
                .find_iter(c)
                .count()
        });
        analysis.details.requirement_to_task_link = tasks_req_ids > 0;

        let mut score: f64 = 0.0;

        // 1. RTM 존재 (10점)
        if analysis.details.has_rtm {
            score += 10.0;
        }

        // 2. RTM 엔트리 충실도 (25점)
        if total_requirements > 0 {
            let r = rtm_count as f64 / total_requirements as f64;
            if r >= 1.0 {
                score += 25.0;
            } else if r >= 0.5 {
                score += 18.0;
            } else if r >= 0.2 {
                score += 10.0;
            } else if rtm_count > 0 {
                score += 5.0;
            }
        }

        // 3. 요구사항→설계 매핑 (20점)
        if total_requirements > 0 {
            let r = design_req_ids as f64 / total_requirements as f64;
            if r >= 0.8 {
                score += 20.0;
            } else if r >= 0.5 {
                score += 15.0;
            } else if r >= 0.2 {
                score += 10.0;
            } else if design_req_ids > 0 {
                score += 5.0;
            }
        }

        // 4. 요구사항→태스크 매핑 (20점)
        if total_requirements > 0 {
            let r = tasks_req_ids as f64 / total_requirements as f64;
            if r >= 0.8 {
                score += 20.0;
            } else if r >= 0.5 {
                score += 15.0;
            } else if r >= 0.2 {
                score += 10.0;
            } else if tasks_req_ids > 0 {
                score += 5.0;
            }
        }

        // 5. 설계→요구사항 역참조 (15점)
        if let Some(content) = design {
            let has_req_table = content.contains("| 요구사항") || content.contains("| Requirement");
            let has_req_section = Regex::new(r"(?i)##\s+.*요구사항")
                .unwrap()
                .is_match(content);
            if has_req_table && design_req_ids > 0 {
                score += 15.0;
            } else if has_req_section && design_req_ids > 0 {
                score += 10.0;
            } else if design_req_ids > 0 {
                score += 5.0;
            }
        }

        // 6. 태스크→요구사항 역참조 (10점)
        if let Some(content) = tasks {
            let has_req_field = content.contains("Requirement:")
                || content.contains("reqs:")
                || content.contains("관련 요구사항");
            if has_req_field && tasks_req_ids > 0 {
                score += 10.0;
            } else if tasks_req_ids > 0 {
                score += 5.0;
            }
        }

        analysis.traceability = score.min(100.0);
    }

    /// R - Rapid 분석 (신속성: 반복 개발)
    fn analyze_rapid(
        &self,
        analysis: &mut SpecTrust10Analysis,
        tasks: &Option<String>,
        _total_requirements: usize,
    ) {
        let tasks_content = tasks.as_deref().unwrap_or("");

        // 티어/단계 구분 확인
        analysis.details.has_sprint_plan = tasks_content.contains("Phase")
            || tasks_content.contains("Sprint")
            || tasks_content.contains("Milestone")
            || tasks_content.contains("## MVP")
            || tasks_content.contains("## Core")
            || tasks_content.contains("## Product")
            || tasks_content.contains("## RFP");

        // 티어/Phase 수
        let phase_pattern =
            Regex::new(r"(?i)###?\s*Phase\s+\d|Phase\s+\d+:|##\s+(MVP|Core|Product|RFP)\s+(Tier)?")
                .unwrap();
        analysis.details.sprint_count = phase_pattern.find_iter(tasks_content).count();

        // 리스크 관리 확인 — 단순 키워드가 아닌 항목 형식 (테이블 또는 리스트)
        let risk_item_pattern =
            Regex::new(r"(?i)(위험|리스크|Risk)\s*[:：|]|[-*]\s*(위험|리스크|Risk)").unwrap();
        analysis.details.has_risk_management = risk_item_pattern.is_match(tasks_content)
            || tasks_content.contains("위험 관리")
            || tasks_content.contains("Risk Management");

        // Rapid 점수 계산
        let mut score: f64 = 0.0;

        // 1. 티어/단계 구분 존재 (30점)
        if analysis.details.has_sprint_plan {
            score += 30.0;
        }

        // 2. 단계별 요구사항 할당 (30점) — 각 티어에 G-XXX ID가 몇 개나 할당됐는지
        let tier_id_pattern = Regex::new(r"##\s+(MVP|Core|Product|RFP)").unwrap();
        let tier_count = tier_id_pattern.find_iter(tasks_content).count();
        let req_in_tiers = Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}")
            .unwrap()
            .find_iter(tasks_content)
            .count();
        if tier_count >= 2 && req_in_tiers >= 3 {
            score += 30.0; // 2단계 이상에 요구사항 분산
        } else if tier_count >= 2 {
            score += 20.0;
        } else if req_in_tiers >= 3 {
            score += 15.0;
        }

        // 3. 마일스톤/일정 (20점) — 날짜, 버전, 릴리즈 계획
        let has_schedule = tasks_content.contains("Milestone")
            || tasks_content.contains("마일스톤")
            || tasks_content.contains("버전")
            || tasks_content.contains("릴리즈")
            || tasks_content.contains("Release")
            || tasks_content.contains("배포")
            || Regex::new(r"\d{4}-\d{2}-\d{2}")
                .unwrap()
                .is_match(tasks_content); // 날짜 패턴
        if has_schedule {
            score += 20.0;
        }

        // 4. 리스크 관리 (20점) — 구체적인 항목 형식으로 존재
        if analysis.details.has_risk_management {
            score += 20.0;
        }

        analysis.rapid = score.min(100.0);
    }

    /// U - User-centric 분석 (사용자 중심)
    /// Gherkin Feature/Scenario, User Story, As a 패턴을 사용자 관점 요구사항으로 인정
    fn analyze_user_centric(
        &self,
        analysis: &mut SpecTrust10Analysis,
        requirements: &str,
        acceptance: &Option<String>,
        _total_requirements: usize,
    ) {
        // User Story / Gherkin Feature 확인
        // acceptance.md의 Gherkin Feature/As a 패턴도 사용자 관점 요구사항으로 인정
        let has_in_req = requirements.contains("User Story")
            || requirements.contains("사용자 스토리")
            || requirements.contains("Feature:");

        let has_in_acc = if let Some(content) = acceptance {
            content.contains("Feature:")
                || content.contains("As a")
                || content.contains("Scenario:")
                || content.contains("User Story")
        } else {
            false
        };

        // Stakeholders/Persona 확인 (사용자 관점 문서화)
        let has_stakeholders = requirements.contains("Stakeholder")
            || requirements.contains("이해관계자")
            || requirements.contains("Persona")
            || requirements.contains("Role");

        analysis.details.has_user_stories = has_in_req || has_in_acc || has_stakeholders;

        // User Story / Gherkin Feature 수
        let story_pattern =
            Regex::new(r"(?i)(User\s+Story|Feature:\s+\S|As\s+a\s+|Scenario:\s+\S)").unwrap();
        analysis.details.user_story_count = story_pattern.find_iter(requirements).count()
            + if let Some(content) = acceptance {
                story_pattern.find_iter(content).count()
            } else {
                0
            };

        // 피드백/UAT 섹션 확인
        analysis.details.has_feedback_section = requirements.contains("피드백")
            || requirements.contains("Feedback")
            || requirements.contains("사용자 의견")
            || requirements.contains("UAT")
            || requirements.contains("User Acceptance")
            || if let Some(content) = acceptance {
                content.contains("UAT")
                    || content.contains("User Acceptance")
                    || content.contains("사용자 인수")
            } else {
                false
            };

        // User-centric 점수 계산
        let mut score: f64 = 0.0;

        // 1. User Story / Gherkin 시나리오 개수 (40점)
        if analysis.details.user_story_count >= 5 {
            score += 40.0;
        } else if analysis.details.user_story_count >= 3 {
            score += 30.0;
        } else if analysis.details.user_story_count >= 1 {
            score += 15.0;
        }

        // 2. Stakeholder/사용자 역할 정의 (25점) — 구체적인 역할명 (단순 "사용자" 제외)
        let role_pattern = Regex::new(
            r"(?i)(관리자|운영자|일반\s*사용자|관리\s*자|운영\s*자|Admin|Operator|End[- ]?User|관제\s*사|현장\s*담당자|승인\s*자|결재\s*자|PD|PM|QA|개발자|디자이너)",
        )
        .unwrap();
        let distinct_roles = role_pattern.find_iter(requirements).count();
        if distinct_roles >= 3 {
            score += 25.0;
        } else if distinct_roles >= 2 {
            score += 15.0;
        } else if distinct_roles >= 1 {
            score += 8.0;
        }

        // 3. 사용자 시나리오/수용조건 (20점) — acceptance criteria 또는 Gherkin Given/When/Then
        let acc_content = acceptance.as_deref().unwrap_or("");
        let has_scenario = acc_content.contains("Given")
            || acc_content.contains("When")
            || acc_content.contains("Then")
            || acc_content.contains("시나리오")
            || acc_content.contains("Scenario")
            || acc_content.contains("수용 조건")
            || acc_content.contains("Acceptance Criteria");
        if has_scenario {
            score += 20.0;
        }

        // 4. 피드백/검증 계획 (15점)
        if analysis.details.has_feedback_section {
            score += 15.0;
        }

        analysis.user_centric = score.min(100.0);
    }

    /// S - Standard 분석 (표준 준수: 전자정부 프레임워크)
    fn analyze_standard(&self, analysis: &mut SpecTrust10Analysis, requirements: &str) {
        analysis.details.has_egovframe = requirements.contains("eGovFrame")
            || requirements.contains("전자정부")
            || requirements.contains("egovframework");

        // Standard 점수 계산
        let mut score: f64 = 0.0;

        // 1. 기술 스택/프레임워크 명시 (30점) — 구체적인 기술명 + 맥락이 있어야 인정
        // 기술명이 "사용", "도입", "기반", "으로", "구현" 등과 함께 쓰였는지 확인
        let tech_context_pattern = Regex::new(
            r"(?i)(React|Vue|Angular|Next\.js|Svelte|Spring|Django|Flask|Express|NestJS|FastAPI|Laravel|\.NET|Rust|Go|Python|TypeScript|eGovFrame|전자정부)\s*(사용|도입|기반|으로|구현|적용|버전|v\d|프레임워크|Framework)",
        )
        .unwrap();
        let has_specific_tech = tech_context_pattern.is_match(requirements);
        let has_any_framework = requirements.contains("프레임워크")
            || requirements.contains("Framework")
            || requirements.contains("기술 스택")
            || requirements.contains("Tech Stack");
        if has_specific_tech {
            score += 30.0; // 구체적 기술 + 용도/버전
        } else if has_any_framework {
            score += 15.0; // 프레임워크 언급만
        }

        // 2. 코딩 규칙/컨벤션 명시 (30점) — 구체적인 규칙 항목이 있어야 인정
        let has_specific_lint = requirements.contains("ESLint")
            || requirements.contains("Prettier")
            || requirements.contains("Clippy")
            || requirements.contains("Rustfmt")
            || requirements.contains("Black")
            || requirements.contains("Pylint")
            || requirements.contains("Lint 설정")
            || requirements.contains(" 린트 ");
        let has_specific_convention = requirements.contains("네이밍 컨벤션")
            || requirements.contains("Naming Convention")
            || requirements.contains("코드 스타일 가이드")
            || requirements.contains("Code Style Guide")
            || requirements.contains("포맷 규칙")
            || requirements.contains("Format Rule");
        analysis.details.follows_nia_standards = has_specific_lint
            || has_specific_convention
            || requirements.contains("NIA")
            || requirements.contains("표준");
        if has_specific_lint && has_specific_convention {
            score += 30.0; // 린트 도구 + 컨벤션 규칙 둘 다
        } else if has_specific_lint || has_specific_convention {
            score += 20.0; // 둘 중 하나
        } else if requirements.contains("컨벤션") || requirements.contains("Convention") {
            score += 10.0; // 키워드만
        }

        // 3. 준수 표준/가이드 명시 (20점) — 구체적 표준명
        let has_specific_standard = requirements.contains("OWASP")
            || requirements.contains("WCAG")
            || requirements.contains("ISO")
            || requirements.contains("NIA")
            || requirements.contains("eGovFrame")
            || requirements.contains("전자정부 프레임워크")
            || requirements.contains("RFC 2119")
            || requirements.contains("EARS");
        analysis.details.has_compliance_checklist = has_specific_standard
            || requirements.contains("체크리스트")
            || requirements.contains("Compliance");
        if has_specific_standard {
            score += 20.0;
        }

        // 4. 품질 게이트/검증 기준 (20점)
        let has_quality_gate = requirements.contains("Quality Gate")
            || requirements.contains("품질 게이트")
            || requirements.contains("CI/CD")
            || requirements.contains("빌드 파이프라인")
            || requirements.contains("검증 기준")
            || requirements.contains("Verification Criteria")
            || requirements.contains("pre-commit")
            || requirements.contains("자동화 테스트");
        if has_quality_gate {
            score += 20.0;
        }

        analysis.standard = score.min(100.0);
    }

    /// T - Test-driven 분석 (테스트 주도 개발) — 구조적 검증
    ///
    /// 100점 만점:
    /// - TDD 워크플로우 정의 (30점): Red-Green-Refactor 사이클 또는 테스트 먼저 작성 프로세스 문서화
    /// - 테스트 전략/계층 (25점): 단위/통합/E2E 테스트 계층 구분 정의
    /// - 커버리지 목표 (25점): 구체적인 수치 목표 (예: "80% 이상")
    /// - 테스트-요구사항 매핑 (20점): 테스트가 요구사항 ID를 참조하는 패턴
    fn analyze_test_driven(
        &self,
        analysis: &mut SpecTrust10Analysis,
        requirements: &str,
        tasks: &Option<String>,
        acceptance: &Option<String>,
        _total_requirements: usize,
    ) {
        let all_content = format!(
            "{}\n{}\n{}",
            requirements,
            tasks.as_deref().unwrap_or(""),
            acceptance.as_deref().unwrap_or("")
        );

        // TDD 섹션/언급 추적 (기존 필드 유지)
        let tdd_section_patterns = [
            Regex::new(r"(?i)##\s*.*TDD").unwrap(),
            Regex::new(r"(?i)##\s*.*테스트\s*주도").unwrap(),
            Regex::new(r"(?i)##\s*.*test.?driven").unwrap(),
            Regex::new(r"(?i)##\s*.*테스트\s*전략").unwrap(),
            Regex::new(r"(?i)##\s*.*test\s*strategy").unwrap(),
        ];
        analysis.details.has_tdd_section = tdd_section_patterns
            .iter()
            .any(|re| re.is_match(&all_content));

        let tdd_mention_re =
            Regex::new(r"(?i)(TDD|Test-driven|테스트 주도|단위 테스트|RED-GREEN-REFACTOR)")
                .unwrap();
        analysis.details.tdd_mention_count = tdd_mention_re.find_iter(&all_content).count();

        let mut score: f64 = 0.0;

        // 1. TDD 워크플로우 정의 (30점)
        //    - Red-Green-Refactor 사이클 명시 (15점)
        //    - "테스트 먼저 작성" 프로세스 명시 (10점)
        //    - 구체적인 TDD 도구/프레임워크 명시 (5점)
        let has_rg_refactor =
            Regex::new(r"(?i)(red.?green.?refactor|RED.*GREEN.*REFACTOR|레드.?그린.?리팩터)")
                .unwrap()
                .is_match(&all_content);
        let has_test_first = Regex::new(r"(테스트\s*먼저|테스트\s*우선|테스트를\s*먼저\s*작성|write\s*test\s*first|test\s*first|실패하는\s*테스트\s*먼저)")
            .unwrap()
            .is_match(&all_content);
        let has_tdd_tool = Regex::new(
            r"(?i)(jest|vitest|pytest|junit|rspec|cypress|playwright|test.*runner|테스트\s*러너)",
        )
        .unwrap()
        .is_match(&all_content);

        if has_rg_refactor {
            score += 15.0;
        }
        if has_test_first {
            score += 10.0;
        }
        if has_tdd_tool {
            score += 5.0;
        }

        // 2. 테스트 전략/계층 (25점)
        //    - 테스트 계층(단위/통합/E2E)이 구체적으로 구분되어 정의됨
        //    - 각 계층 언급 시 8점씩, 3개 계층 모두 = 24점, + 구조적 정의 보너스 1점
        let unit_re = Regex::new(r"(?i)(단위\s*테스트|unit\s*test|unit testing)").unwrap();
        let integration_re = Regex::new(r"(?i)(통합\s*테스트|integration\s*test)").unwrap();
        let e2e_re =
            Regex::new(r"(?i)(e2e\s*테스트|end.?to.?end|인수\s*테스트|acceptance\s*test)").unwrap();

        let mut layers_found = 0;
        if unit_re.is_match(&all_content) {
            layers_found += 1;
        }
        if integration_re.is_match(&all_content) {
            layers_found += 1;
        }
        if e2e_re.is_match(&all_content) {
            layers_found += 1;
        }

        score += (layers_found as f64 * 8.0).min(24.0);
        // 구조적 정의 보너스: 테스트 피라미드나 테스트 계층 구조가 표/다이어그램으로 정의
        if layers_found >= 2 {
            let has_test_pyramid = Regex::new(r"(?i)(테스트\s*피라미드|test\s*pyramid|테스트\s*계층|test\s*layer|테스트\s*전략\s*표|test\s*strategy\s*table)")
                .unwrap()
                .is_match(&all_content);
            if has_test_pyramid {
                score += 1.0;
            }
        }

        // 3. 커버리지 목표 (25점)
        //    - 구체적인 숫자/퍼센트 목표 (예: "80%", "100% 커버리지")
        //    - 키워드만 언급 = 최대 5점
        let coverage_number_re = Regex::new(
            r"(\d+)\s*%.*커버리지|커버리지.*(\d+)\s*%|coverage.*(\d+)\s*%|(\d+)\s*%.*coverage",
        )
        .unwrap();
        let coverage_mention_re = Regex::new(r"(?i)(코드\s*커버리지|code\s*coverage|테스트\s*커버리지|test\s*coverage|목표\s*커버리지)")
            .unwrap();

        if coverage_number_re.is_match(&all_content) {
            score += 25.0;
        } else if coverage_mention_re.is_match(&all_content) {
            score += 5.0;
        }

        // 4. 테스트-요구사항 매핑 (20점)
        //    - 테스트 항목에서 요구사항 ID(G-XXX)를 참조하는 패턴
        //    - acceptance.md의 Gherkin 시나리오가 요구사항 ID를 포함
        //    - tasks.md의 태스크가 요구사항 ID를 역참조
        let test_ref_req_re = Regex::new(r"(?i)(테스트|test|TC-|시나리오).*G-[A-Z]{3}-\d{3}|G-[A-Z]{3}-\d{3}.*(?:테스트|test|TC-)")
            .unwrap();
        let gherkin_with_id_re = Regex::new(r"(Given|When|Then).*(?:G-[A-Z]+-[A-Z]+-\d{3}|G-[A-Z]{3}-\d{3})|(?:G-[A-Z]+-[A-Z]+-\d{3}|G-[A-Z]{3}-\d{3}).*(?:Given|When|Then)")
            .unwrap();

        let acceptance_content = acceptance.as_deref().unwrap_or("");
        let tasks_content = tasks.as_deref().unwrap_or("");

        let has_test_req_map = test_ref_req_re.is_match(&all_content);
        let has_gherkin_id = gherkin_with_id_re.is_match(acceptance_content);
        // tasks.md에서 요구사항 ID 역참조
        let task_ref_req_re = Regex::new(r"(?:G-[A-Z]+-[A-Z]+-\d{3}|G-[A-Z]{3}-\d{3})").unwrap();
        let has_task_req_ref = task_ref_req_re.is_match(tasks_content);

        if has_test_req_map {
            score += 8.0;
        }
        if has_gherkin_id {
            score += 7.0;
        }
        if has_task_req_ref {
            score += 5.0;
        }

        analysis.test_driven = score.min(100.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_spec_trust10_empty_dir() {
        let dir = tempdir().unwrap();
        let analyzer = SpecTrust10Analyzer::new(dir.path());
        let result = analyzer.analyze();

        assert_eq!(result.overall_score(), 0.0);
    }

    #[test]
    fn test_spec_trust10_with_requirements() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("requirements.md"),
            r#"---
spec_id: test
---
## 1. 요구사항
[G-SFR-001] WHEN 사용자가 로그인하면 THE SYSTEM SHALL 대시보드를 표시한다 (MUST)
"#,
        )
        .unwrap();

        let analyzer = SpecTrust10Analyzer::new(dir.path());
        let result = analyzer.analyze();

        assert!(result.unified >= 10.0); // requirements.md + frontmatter
        assert!(result.readable > 0.0);
    }

    #[test]
    fn test_spec_trust10_with_acceptance() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("requirements.md"), "# Test").unwrap();
        fs::write(
            dir.path().join("acceptance.md"),
            r#"
### AC-001: 정상 로그인
- **Given**: 유효한 사용자
- **When**: 로그인 시도
- **Then**: 성공

- [ ] 테스트 1
- [ ] 테스트 2
"#,
        )
        .unwrap();

        let analyzer = SpecTrust10Analyzer::new(dir.path());
        let result = analyzer.analyze();

        assert!(result.tested >= 16.0); // acceptance + AC + checklist
        assert!(result.details.has_acceptance);
        assert!(result.details.acceptance_criteria_count >= 1);
    }
}
