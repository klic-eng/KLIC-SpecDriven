// 스펙 티어
export type Tier = 'mvp' | 'core' | 'product' | 'rfp';

// 스펙 상태
export type SpecStatus = 'draft' | 'review' | 'approved' | 'implemented';

// 우선순위
export type Priority = 'critical' | 'high' | 'medium' | 'low';

// RFC 2119 키워드
export type Keyword = 'MUST' | 'SHALL' | 'SHOULD' | 'MAY' | 'MUST NOT' | 'SHALL NOT' | 'SHOULD NOT';

// 스펙 메타데이터
export interface SpecMetadata {
  version: string;
  tier: Tier;
  status: SpecStatus;
  priority: Priority;
  tags: string[];
  created_at: string;
  updated_at: string;
}

// 요구사항
export interface Requirement {
  id: string;
  tier: Tier;
  keyword: Keyword;
  description: string;
  implemented: boolean;
}

// 스펙 요약 (목록용)
export interface SpecSummary {
  id: string;
  title: string;
  title_en?: string;
  tier: Tier;
  status: SpecStatus;
  priority: Priority;
  created_at: string;
  updated_at: string;
  tags: string[];
  requirements: {
    total: number;
    mvp: number;
    core: number;
    product: number;
    rfp: number;
  };
  // TRUST 5 품질 점수
  quality_score: number;
}

// TRUST 5 상세 점수
export interface Trust10ScoreDetails {
  test_files_count: number;
  source_files_count: number;
  has_test_dir: boolean;
  has_coverage_config: boolean;
  avg_file_lines: number;
  has_readme: boolean;
  comment_ratio: number;
  has_lint_config: boolean;
  has_formatter_config: boolean;
  has_editorconfig: boolean;
  security_issues_count: number;
  has_gitignore: boolean;
  has_git: boolean;
  has_ci_config: boolean;
}

// TRUST 5 점수
export interface Trust10Scores {
  tested: number;
  readable: number;
  unified: number;
  secured: number;
  trackable: number;
  details: Trust10ScoreDetails;
}

// 스펙 품질
export interface SpecQuality {
  overall_score: number;
  trust10: Trust10Scores;
}

// 스펙 상세
export interface SpecDetail {
  id: string;
  title: string;
  title_en?: string;
  metadata: SpecMetadata;
  content: {
    requirements: string;
    design: string | null;
    tasks: string | null;
    acceptance: string | null;
  };
  requirements: Requirement[];
  sync_status: {
    implemented: number;
    missing: number;
    rate: number;
  };
  // TRUST 5 품질 분석
  quality: SpecQuality;
}

// 스펙 목록 응답
export interface SpecListResponse {
  specs: SpecSummary[];
  total: number;
  filters: {
    tier: Tier | null;
    status: SpecStatus | null;
    search: string | null;
  };
}

// 스펙 필터
export interface SpecFilters {
  tier?: Tier;
  status?: SpecStatus;
  search?: string;
}

// 스펙 생성 요청
export interface CreateSpecRequest {
  id: string;
  title: string;
  tier: Tier;
  priority: Priority;
  tags: string[];
  requirements_content: string;
}

// 스펙 수정 요청
export interface UpdateSpecRequest {
  title?: string;
  tier?: Tier;
  priority?: Priority;
  status?: SpecStatus;
  tags?: string[];
  requirements_content?: string;
  design_content?: string;
  tasks_content?: string;
}

// 스펙 CRUD 응답
export interface SpecMutationResponse {
  success: boolean;
  spec_id: string;
  message: string;
}
