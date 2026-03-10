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
pub struct SpecTrust5Analysis {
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

    pub details: SpecTrust5Details,
}

/// 스펙용 TRUST+ 상세 정보 (SDD + NIA 통합)
#[derive(Debug, Clone, Default)]
pub struct SpecTrust5Details {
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

impl SpecTrust5Analysis {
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
    pub fn trust5_plus_score(&self) -> f64 {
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
pub struct SpecTrust5Analyzer {
    spec_dir: std::path::PathBuf,
}

impl SpecTrust5Analyzer {
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            spec_dir: path.as_ref().to_path_buf(),
        }
    }

    /// 전체 TRUST+ 분석 수행 (SDD + NIA 통합)
    pub fn analyze(&self) -> SpecTrust5Analysis {
        let mut analysis = SpecTrust5Analysis::default();

        // 파일 읽기
        let requirements_content =
            fs::read_to_string(self.spec_dir.join("requirements.md")).unwrap_or_default();
        let design_content = fs::read_to_string(self.spec_dir.join("design.md")).ok();
        let tasks_content = fs::read_to_string(self.spec_dir.join("tasks.md")).ok();
        let acceptance_content = fs::read_to_string(self.spec_dir.join("acceptance.md")).ok();

        // NIA-TRUST+ 통합 분석
        // T: Traceability (추적성) - 요구사항-설계-코드 연결
        self.analyze_traceability(
            &mut analysis,
            &requirements_content,
            &design_content,
            &tasks_content,
        );

        // T: Tested (검증 완료) - 인수 조건
        self.analyze_tested(&mut analysis, &acceptance_content, &tasks_content);

        // R: Rapid (신속성) - 반복 개발
        self.analyze_rapid(&mut analysis, &tasks_content);

        // R: Readable (가독성) - EARS 형식
        self.analyze_readable(&mut analysis, &requirements_content);

        // U: User-centric (사용자 중심) - User Story
        self.analyze_user_centric(&mut analysis, &requirements_content, &acceptance_content);

        // U: Unified (통일성) - 템플릿 준수
        self.analyze_unified(
            &mut analysis,
            &requirements_content,
            &design_content,
            &tasks_content,
        );

        // S: Standard (표준 준수) - 전자정부 프레임워크
        self.analyze_standard(&mut analysis, &requirements_content);

        // S: Secured (보안성) - 보안 요구사항
        self.analyze_secured(&mut analysis, &requirements_content);

        // T: Test-driven (테스트 주도) - TDD
        self.analyze_test_driven(
            &mut analysis,
            &requirements_content,
            &tasks_content,
            &acceptance_content,
        );

        // T: Trackable (추적 가능성) - 요구사항 추적
        self.analyze_trackable(&mut analysis, &requirements_content, &tasks_content);

        analysis
    }

    /// T - Tested 분석 (인수 조건, 테스트 체크리스트)
    fn analyze_tested(
        &self,
        analysis: &mut SpecTrust5Analysis,
        acceptance: &Option<String>,
        tasks: &Option<String>,
    ) {
        // acceptance.md 존재 확인
        analysis.details.has_acceptance = acceptance.is_some();

        if let Some(content) = acceptance {
            // Given/When/Then 또는 AC-* 패턴 카운트
            let ac_pattern = Regex::new(r"(?i)(AC-\d+|###\s*AC-)").unwrap();
            analysis.details.acceptance_criteria_count = ac_pattern.find_iter(content).count();

            // 테스트 체크리스트 확인
            let checklist_pattern = Regex::new(r"- \[ \]|\- \[x\]").unwrap();
            analysis.details.has_test_checklist = checklist_pattern.is_match(content);
            analysis.details.test_checklist_count = checklist_pattern.find_iter(content).count();
        }

        // tasks.md에서 테스트 관련 태스크 확인
        if let Some(content) = tasks {
            let test_task_pattern = Regex::new(r"(?i)(테스트|test|QA|E2E|검증)").unwrap();
            if test_task_pattern.is_match(content) {
                analysis.details.has_test_checklist = true;
            }
        }

        // Tested 점수 계산
        let mut score: f64 = 0.0;

        // acceptance.md 존재 (40점)
        if analysis.details.has_acceptance {
            score += 40.0;
        }

        // 인수 조건 개수 (30점) - 5개 이상이면 만점
        if analysis.details.acceptance_criteria_count >= 5 {
            score += 30.0;
        } else if analysis.details.acceptance_criteria_count >= 3 {
            score += 20.0;
        } else if analysis.details.acceptance_criteria_count >= 1 {
            score += 10.0;
        }

        // 테스트 체크리스트 (30점)
        if analysis.details.has_test_checklist {
            score += 15.0;
            if analysis.details.test_checklist_count >= 5 {
                score += 15.0;
            } else if analysis.details.test_checklist_count >= 3 {
                score += 10.0;
            }
        }

        analysis.tested = score.min(100.0);
    }

    /// R - Readable 분석 (EARS 형식, 문서 구조)
    fn analyze_readable(&self, analysis: &mut SpecTrust5Analysis, requirements: &str) {
        // EARS 형식 패턴들 (확장)
        let ears_patterns = [
            r"\[Event-Driven\]",
            r"\[Ubiquitous\]",
            r"\[Optional Feature\]",
            r"\[State-Driven\]",
            r"\[Unwanted Behavior\]",
            // EARS 기본 패턴 (마크다운 볼드 지원)
            r"WHEN\s+.+\s+THE\s+SYSTEM\s+\*?\*?(SHALL|MUST|SHOULD)\*?\*?",
            r"THE\s+SYSTEM\s+\*?\*?(SHALL|MUST|SHOULD|MAY)\*?\*?",
            r"시스템은\s+\*?\*?(MUST|SHALL|SHOULD|MAY)\*?\*?",
            // 이모지 기반 요구사항 패턴 (G-SFR-URL-001 등 하이픈 포함 형식)
            r"🟢\s*\*\*\[G-[A-Z]+-[A-Z]+-\d{3}\]\*\*", // MVP
            r"🔵\s*\*\*\[G-[A-Z]+-[A-Z]+-\d{3}\]\*\*", // Core
            r"🟡\s*\*\*\[G-[A-Z]+-[A-Z]+-\d{3}\]\*\*", // Product
            r"🔴\s*\*\*\[G-[A-Z]+-[A-Z]+-\d{3}\]\*\*", // RFP
            // RFC 2119 키워드 (YAML requirements 테이블 지원)
            r#"priority:\s*(MUST|SHALL|SHOULD|MAY)"#,
            r#"priority:\s*'(MUST|SHALL|SHOULD|MAY)'"#,
            r##"priority:\s*"(MUST|SHALL|SHOULD|MAY)""##,
            // 한글 + RFC 2119 키워드 패턴 (볼드 마크다운 지원)
            r"\*\*MUST\*\*",
            r"\*\*SHALL\*\*",
            r"\*\*SHOULD\*\*",
            r"\*\*MAY\*\*",
            r"\*\*SHALL NOT\*\*",
            r"\*\*MUST NOT\*\*",
            // 한글 패턴
            r"(반드시|필수로|권장|선택적으로).*(해야|한다|할 수 있다)",
        ];

        let mut ears_count = 0;
        for pattern in &ears_patterns {
            if let Ok(re) = Regex::new(pattern) {
                ears_count += re.find_iter(requirements).count();
            }
        }
        analysis.details.ears_format_count = ears_count;

        // 전체 요구사항 수 (G-SFR-*, G-SER-*, G-XXX-XXX 패턴, 하이픈 포함 형식 지원)
        let req_id_patterns = [
            Regex::new(r"G-[A-Z]{3}-\d{3}").unwrap(),      // G-SFR-001
            Regex::new(r"G-[A-Z\-]+-\d{3}").unwrap(),      // G-SFR-WEB-001 (하이픈 포함)
            Regex::new(r"[A-Z]+-[A-Z\-]+-\d{3}").unwrap(), // 일반 패턴
        ];
        // 중복 제거를 위한 Set 사용
        let mut unique_reqs = std::collections::HashSet::new();
        for re in &req_id_patterns {
            for mat in re.find_iter(requirements) {
                unique_reqs.insert(mat.as_str().to_string());
            }
        }
        analysis.details.total_requirements = unique_reqs.len();

        // EARS 준수율
        analysis.details.ears_compliance_rate = if analysis.details.total_requirements > 0 {
            (ears_count as f64 / analysis.details.total_requirements as f64 * 100.0).min(100.0)
        } else {
            0.0
        };

        // 섹션 구조화 확인 (## 헤더) - 멀티라인 모드로 각 줄 검사
        let section_pattern = Regex::new(r"(?m)^##\s+\d+\.").unwrap();
        analysis.details.has_proper_sections = section_pattern.is_match(requirements);

        // 용어 정의 확인
        analysis.details.has_glossary = requirements.contains("용어 정의")
            || requirements.contains("용어집")
            || requirements.contains("Glossary");

        // Readable 점수 계산
        let mut score: f64 = 0.0;

        // EARS 형식 준수율 (40점)
        score += (analysis.details.ears_compliance_rate / 100.0) * 40.0;

        // 요구사항 ID 체계 (30점)
        if analysis.details.total_requirements >= 10 {
            score += 30.0;
        } else if analysis.details.total_requirements >= 5 {
            score += 20.0;
        } else if analysis.details.total_requirements >= 1 {
            score += 10.0;
        }

        // 섹션 구조화 (15점)
        if analysis.details.has_proper_sections {
            score += 15.0;
        }

        // 용어 정의 (15점)
        if analysis.details.has_glossary {
            score += 15.0;
        }

        analysis.readable = score.min(100.0);
    }

    /// U - Unified 분석 (템플릿 준수)
    fn analyze_unified(
        &self,
        analysis: &mut SpecTrust5Analysis,
        requirements: &str,
        design: &Option<String>,
        tasks: &Option<String>,
    ) {
        // 파일 존재 확인
        analysis.details.has_requirements_md = !requirements.is_empty();
        analysis.details.has_design_md = design.is_some();
        analysis.details.has_tasks_md = tasks.is_some();

        // frontmatter 확인 (--- ... ---)
        analysis.details.has_frontmatter =
            requirements.starts_with("---") || requirements.contains("\n---\n");

        // 템플릿 준수율 계산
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
        if self.spec_dir.join("acceptance.md").exists() {
            compliance_items += 1;
        }

        analysis.details.template_compliance_rate =
            (compliance_items as f64 / total_items as f64) * 100.0;

        // Unified 점수 계산
        let mut score: f64 = 0.0;

        // requirements.md 필수 (30점)
        if analysis.details.has_requirements_md {
            score += 30.0;
        }

        // frontmatter 존재 (20점)
        if analysis.details.has_frontmatter {
            score += 20.0;
        }

        // design.md 존재 (20점)
        if analysis.details.has_design_md {
            score += 20.0;
        }

        // tasks.md 존재 (15점)
        if analysis.details.has_tasks_md {
            score += 15.0;
        }

        // acceptance.md 존재 (15점)
        if self.spec_dir.join("acceptance.md").exists() {
            score += 15.0;
        }

        analysis.unified = score.min(100.0);
    }

    /// S - Secured 분석 (보안 요구사항)
    fn analyze_secured(&self, analysis: &mut SpecTrust5Analysis, requirements: &str) {
        // G-SER-* 보안 요구사항 패턴 (G-SER-INPUT-001 등 하이픈 포함 형식 지원)
        let security_pattern = Regex::new(r"G-SER-[A-Z]+-\d{3}").unwrap();
        analysis.details.security_requirements_count =
            security_pattern.find_iter(requirements).count();

        // 보안 섹션 확인
        analysis.details.has_security_section = requirements.contains("보안 요구사항")
            || requirements.contains("Security")
            || requirements.contains("G-SER-");

        // Secured 점수 계산
        let mut score: f64 = 0.0;

        // 보안 섹션 존재 (40점)
        if analysis.details.has_security_section {
            score += 40.0;
        }

        // 보안 요구사항 개수 (60점) - 3개 이상이면 만점
        if analysis.details.security_requirements_count >= 3 {
            score += 60.0;
        } else if analysis.details.security_requirements_count >= 2 {
            score += 40.0;
        } else if analysis.details.security_requirements_count >= 1 {
            score += 20.0;
        }

        analysis.secured = score.min(100.0);
    }

    /// T - Trackable 분석 (추적성)
    fn analyze_trackable(
        &self,
        analysis: &mut SpecTrust5Analysis,
        requirements: &str,
        tasks: &Option<String>,
    ) {
        // 요구사항 ID 개수 (G-SFR-URL-001 등 하이픈 포함 형식 지원)
        let req_id_pattern = Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}").unwrap();
        analysis.details.requirement_ids_count = req_id_pattern.find_iter(requirements).count();

        // status 추적 확인
        analysis.details.has_status_tracking =
            requirements.contains("status:") || requirements.contains("status =");

        // tasks.md 분석
        if let Some(content) = tasks {
            // 태스크 패턴 (- [ ] 또는 - [x])
            let task_pattern = Regex::new(r"- \[[ x]\]").unwrap();
            analysis.details.total_tasks = task_pattern.find_iter(content).count();

            // 완료된 태스크
            let completed_pattern = Regex::new(r"- \[x\]").unwrap();
            analysis.details.tasks_with_status = completed_pattern.find_iter(content).count();
        }

        // Trackable 점수 계산
        let mut score: f64 = 0.0;

        // 요구사항 ID 체계 (40점)
        if analysis.details.requirement_ids_count >= 10 {
            score += 40.0;
        } else if analysis.details.requirement_ids_count >= 5 {
            score += 25.0;
        } else if analysis.details.requirement_ids_count >= 1 {
            score += 10.0;
        }

        // status 추적 (30점)
        if analysis.details.has_status_tracking {
            score += 30.0;
        }

        // tasks.md 존재 및 추적 (30점)
        if analysis.details.total_tasks > 0 {
            score += 15.0;
            // 진행 상황 추적
            if analysis.details.tasks_with_status > 0 {
                score += 15.0;
            }
        }

        analysis.trackable = score.min(100.0);
    }

    /// T - Traceability 분석 (추적성: 요구사항-설계-코드 연결)
    fn analyze_traceability(
        &self,
        analysis: &mut SpecTrust5Analysis,
        requirements: &str,
        design: &Option<String>,
        tasks: &Option<String>,
    ) {
        // RTM(추적표) 존재 확인
        let has_rtm_req = requirements.contains("RTM")
            || requirements.contains("추적")
            || requirements.contains("트레이서빌리티");

        // design.md에서 RTM 확인
        let has_rtm_design = if let Some(content) = design {
            content.contains("RTM")
                || content.contains("추적 매트릭스")
                || content.contains("Requirements Traceability Matrix")
                || (content.contains("| 요구사항 ID")
                    && content.contains("| 설계 문서")
                    && content.contains("| 코드 위치"))
        } else {
            false
        };

        // tasks.md에서 RTM 확인
        let has_rtm_tasks = if let Some(content) = tasks {
            content.contains("RTM") || content.contains("추적") || content.contains("Traceability")
        } else {
            false
        };

        analysis.details.has_rtm = has_rtm_req || has_rtm_design || has_rtm_tasks;

        // RTM 엔트리 수 계산
        let mut rtm_count = 0;

        // requirements에서 G-SFR → Task ID 연결 패턴
        let rtm_req_pattern =
            Regex::new(r"(?i)(G-SFR|G-SER|G-INR|G-DAR|G-PRR|G-CNR|G-PER|G-UIR|G-QUR|G-TER|G-COR).*(T-[A-Z]|Task-)").unwrap();
        rtm_count += rtm_req_pattern.find_iter(requirements).count();

        // design.md의 RTM 테이블에서 행 수 계산
        if let Some(content) = design {
            // 테이블 형식: | G-SFR-URL-001~004 | ... | src/... | tests/... |
            // G-XXX(-XXX)*-NNN 패턴으로 시작하는 테이블 행
            let rtm_table_pattern = Regex::new(r"\|\s*G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}").unwrap();
            rtm_count += rtm_table_pattern.find_iter(content).count();

            // "| Requirement |" 또는 "| 요구사항 ID" 헤더가 있는 테이블
            if content.contains("| Requirement") || content.contains("| 요구사항 ID") {
                let id_pattern = Regex::new(r"G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}").unwrap();
                let table_ids = id_pattern.find_iter(content).count();
                rtm_count += table_ids / 2;
            }
        }

        // tasks.md에서도 연결 확인
        if let Some(content) = tasks {
            // "Requirement: G-SFR-URL-001" 형식 (tasks.md에서 사용)
            let req_ref_pattern = Regex::new(r"Requirement:\s*G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}").unwrap();
            rtm_count += req_ref_pattern.find_iter(content).count();

            // G-SFR-XXX → TASK-XXX 연결
            let task_link_pattern = Regex::new(r"G-[A-Z]+-\d+.*\[.*TASK-\d+").unwrap();
            rtm_count += task_link_pattern.find_iter(content).count();

            // 또는 관련 요구사항 필드
            let req_link_pattern = Regex::new(r"reqs:\s*\[.*G-[A-Z]+-\d+").unwrap();
            rtm_count += req_link_pattern.find_iter(content).count();
        }

        analysis.details.rtm_entries = rtm_count;

        // 요구사항-설계 연결 확인
        analysis.details.requirement_to_design_link = requirements.contains("## 2.")
            || requirements.contains("#2.")
            || requirements.contains("## 2. ")
            || (design.is_some() && requirements.contains("design.md"))
            || (design.is_some() && requirements.contains("#2."))
            || (design.is_some() && requirements.contains("# 설계"));

        // 요구사항-태스크 연결 확인
        analysis.details.requirement_to_task_link = requirements.contains("## 3.")
            || requirements.contains("#3.")
            || requirements.contains("## 3. ")
            || (tasks.is_some() && tasks.as_ref().unwrap().contains("G-SFR"))
            || requirements.contains("Task:")
            || requirements.contains("TASK-");

        // Traceability 점수 계산
        let mut score: f64 = 0.0;

        // RTM 존재 (30점)
        if analysis.details.has_rtm {
            score += 30.0;
        }

        // RTM 엔트리 수 (30점)
        if analysis.details.rtm_entries >= 5 {
            score += 30.0;
        } else if analysis.details.rtm_entries >= 3 {
            score += 20.0;
        } else if analysis.details.rtm_entries >= 1 {
            score += 10.0;
        }

        // 요구사항-설계 연결 (20점)
        if analysis.details.requirement_to_design_link {
            score += 20.0;
        }

        // 요구사항-태스크 연결 (20점)
        if analysis.details.requirement_to_task_link {
            score += 20.0;
        }

        analysis.traceability = score.min(100.0);
    }

    /// R - Rapid 분석 (신속성: 반복 개발)
    fn analyze_rapid(&self, analysis: &mut SpecTrust5Analysis, tasks: &Option<String>) {
        if let Some(content) = tasks {
            // Sprint/Phase/Tier 계획 확인 (GIDO는 Tier 기반 분류 사용)
            analysis.details.has_sprint_plan = content.contains("Phase")
                || content.contains("Sprint")
                || content.contains("Milestone")
                || content.contains("반복")
                || content.contains("MVP Tier")
                || content.contains("Core Tier")
                || content.contains("Product Tier")
                || content.contains("## MVP")
                || content.contains("## Core")
                || content.contains("## Product");

            // Sprint/Phase/Tier 수
            let phase_pattern = Regex::new(
                r"(?i)###?\s*Phase\s+\d|Phase\s+\d+:|##\s+(MVP|Core|Product|RFP)\s+(Tier)?",
            )
            .unwrap();
            analysis.details.sprint_count = phase_pattern.find_iter(content).count();

            // 리스크 관리 확인
            analysis.details.has_risk_management = content.contains("위험")
                || content.contains("리스크")
                || content.contains("Risk")
                || content.contains("Blocker");
        }

        // Rapid 점수 계산
        let mut score: f64 = 0.0;

        // Sprint/Tier 계획 존재 (40점)
        if analysis.details.has_sprint_plan {
            score += 40.0;
        }

        // Sprint/Phase/Tier 수 (30점) - 3개 이상이면 만점
        if analysis.details.sprint_count >= 4 {
            score += 30.0;
        } else if analysis.details.sprint_count >= 2 {
            score += 20.0;
        } else if analysis.details.sprint_count >= 1 {
            score += 10.0;
        }

        // 리스크 관리 (30점)
        if analysis.details.has_risk_management {
            score += 30.0;
        }

        analysis.rapid = score.min(100.0);
    }

    /// U - User-centric 분석 (사용자 중심)
    /// Gherkin Feature/Scenario, User Story, As a 패턴을 사용자 관점 요구사항으로 인정
    fn analyze_user_centric(
        &self,
        analysis: &mut SpecTrust5Analysis,
        requirements: &str,
        acceptance: &Option<String>,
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

        // User Story / Feature 존재 (40점)
        if analysis.details.has_user_stories {
            score += 40.0;
        }

        // User Story / Feature 수 (30점) - 3개 이상이면 만점
        if analysis.details.user_story_count >= 3 {
            score += 30.0;
        } else if analysis.details.user_story_count >= 1 {
            score += 15.0;
        }

        // 피드백/UAT 섹션 (30점)
        if analysis.details.has_feedback_section {
            score += 30.0;
        }

        analysis.user_centric = score.min(100.0);
    }

    /// S - Standard 분석 (표준 준수: 전자정부 프레임워크)
    fn analyze_standard(&self, analysis: &mut SpecTrust5Analysis, requirements: &str) {
        // 전자정부 프레임워크 확인
        analysis.details.has_egovframe = requirements.contains("eGovFrame")
            || requirements.contains("전자정부")
            || requirements.contains("egovframework");

        // NIA 표준 준수 확인
        analysis.details.follows_nia_standards = requirements.contains("NIA")
            || requirements.contains("표준")
            || requirements.contains("Standard")
            || requirements.contains("가이드라인");

        // 컴플라이언스 체크리스트 확인
        analysis.details.has_compliance_checklist = requirements.contains("체크리스트")
            || requirements.contains("Compliance")
            || requirements.contains("준수 여부");

        // Standard 점수 계산
        let mut score: f64 = 0.0;

        // 전자정부 프레임워크 (40점)
        if analysis.details.has_egovframe {
            score += 40.0;
        }

        // NIA 표준 준수 (35점)
        if analysis.details.follows_nia_standards {
            score += 35.0;
        }

        // 컴플라이언스 체크리스트 (25점)
        if analysis.details.has_compliance_checklist {
            score += 25.0;
        }

        analysis.standard = score.min(100.0);
    }

    /// T - Test-driven 분석 (테스트 주도 개발)
    fn analyze_test_driven(
        &self,
        analysis: &mut SpecTrust5Analysis,
        requirements: &str,
        tasks: &Option<String>,
        acceptance: &Option<String>,
    ) {
        // TDD 섹션 확인
        let has_tdd = requirements.contains("TDD")
            || requirements.contains("테스트 주도")
            || requirements.contains("Test-driven");

        // acceptance.md에서도 확인
        let has_tdd_acceptance = if let Some(content) = acceptance {
            content.contains("TDD")
                || content.contains("테스트 주도")
                || content.contains("Test-driven")
                || content.contains("TDD Workflow")
                || content.contains("TDD 사이클")
        } else {
            false
        };

        analysis.details.has_tdd_section = has_tdd || has_tdd_acceptance;

        // TDD 언급 횟수
        let tdd_pattern =
            Regex::new(r"(?i)(TDD|Test-driven|테스트 주도|단위 테스트|RED-GREEN-REFACTOR)")
                .unwrap();
        analysis.details.tdd_mention_count = tdd_pattern.find_iter(requirements).count()
            + if let Some(content) = tasks {
                tdd_pattern.find_iter(content).count()
            } else {
                0
            }
            + if let Some(content) = acceptance {
                tdd_pattern.find_iter(content).count()
            } else {
                0
            };

        // Test-driven 점수 계산
        let mut score: f64 = 0.0;

        // TDD 섹션 존재 (50점)
        if analysis.details.has_tdd_section {
            score += 50.0;
        }

        // TDD 언급 횟수 (50점) - 3개 이상이면 만점
        if analysis.details.tdd_mention_count >= 3 {
            score += 50.0;
        } else if analysis.details.tdd_mention_count >= 1 {
            score += 25.0;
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
    fn test_spec_trust5_empty_dir() {
        let dir = tempdir().unwrap();
        let analyzer = SpecTrust5Analyzer::new(dir.path());
        let result = analyzer.analyze();

        assert_eq!(result.overall_score(), 0.0);
    }

    #[test]
    fn test_spec_trust5_with_requirements() {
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

        let analyzer = SpecTrust5Analyzer::new(dir.path());
        let result = analyzer.analyze();

        assert!(result.unified >= 50.0); // requirements.md + frontmatter
        assert!(result.readable > 0.0);
    }

    #[test]
    fn test_spec_trust5_with_acceptance() {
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

        let analyzer = SpecTrust5Analyzer::new(dir.path());
        let result = analyzer.analyze();

        assert!(result.tested >= 40.0); // acceptance + AC + checklist
        assert!(result.details.has_acceptance);
        assert!(result.details.acceptance_criteria_count >= 1);
    }
}
