// 품질 분석 관련 타입

export interface QualityResponse {
  overall_score: number;
  trust10: Trust10Scores;
  security: SecurityStatus;
}

export interface Trust10Scores {
  traceability: number; // 추적성 (RTM)
  tested: number;      // T - 테스트됨
  rapid: number;       // Rapid - 반복 개발
  readable: number;    // R - 가독성
  user_centric: number; // User Centric - 사용자 중심
  unified: number;     // U - 통일성
  standard: number;    // Standard - 표준 준수
  secured: number;     // S - 보안
  test_driven: number; // Test Driven - TDD
  trackable: number;   // T - 추적성
  details: Trust10ScoreDetails;
}

export interface Trust10ScoreDetails {
  // Traceability - 추적성 (RTM)
  has_rtm: boolean;
  rtm_entries: number;
  // Tested - 인수 조건
  has_acceptance: boolean;
  acceptance_criteria_count: number;
  has_test_checklist: boolean;
  test_checklist_count: number;
  // Rapid - 반복 개발
  has_sprint_plan: boolean;
  sprint_count: number;
  // Readable - 가독성
  ears_format_count: number;
  total_requirements: number;
  ears_compliance_rate: number;
  has_proper_sections: boolean;
  has_glossary: boolean;
  user_story_count: number;
  // User Centric - 사용자 중심
  // (추가 예정)
  // Unified - 통일성
  has_frontmatter: boolean;
  has_requirements_md: boolean;
  has_design_md: boolean;
  has_tasks_md: boolean;
  template_compliance_rate: number;
  // Standard - 표준 준수
  has_egovframe: boolean;
  // Secured - 보안
  security_requirements_count: number;
  has_security_section: boolean;
  // Test Driven - TDD
  tdd_mention_count: number;
  // Trackable - 추적성
  requirement_ids_count: number;
  has_status_tracking: boolean;
  tasks_with_status: number;
  total_tasks: number;
}

export interface SecurityStatus {
  passed: boolean;
  issues: SecurityIssue[];
}

export interface SecurityIssue {
  severity: string;
  category: string;
  message: string;
  file?: string;
  line?: number;
}
