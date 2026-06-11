// Auto-Fix API 타입 정의

// Fix 이슈 타입 (union type 대신 const 객체 사용)
export const FixIssueType = {
  EarsViolation: 'ears_violation',
  RfcKeywordError: 'rfc_keyword_error',
  MissingSection: 'missing_section',
  AmbiguousTerm: 'ambiguous_term',
  DuplicateContent: 'duplicate_content',
  IdFormatError: 'id_format_error',
  MissingValidationCriteria: 'missing_validation_criteria',
  Other: 'other',
} as const;

export type FixIssueType = (typeof FixIssueType)[keyof typeof FixIssueType];

// 심각도 (union type)
export type FixSeverity = 'error' | 'warning' | 'suggestion' | 'info';

// 세션 상태
export const FixSessionStatus = {
  Analyzing: 'analyzing',
  Ready: 'ready',
  Applying: 'applying',
  Completed: 'completed',
  Cancelled: 'cancelled',
  Error: 'error',
} as const;

export type FixSessionStatus = (typeof FixSessionStatus)[keyof typeof FixSessionStatus];

// 수정 방법
export const FixMethod = {
  Auto: 'auto',
  Manual: 'manual',
  LlmGenerated: 'llm_generated',
  UserInput: 'user_input',
} as const;

export type FixMethod = (typeof FixMethod)[keyof typeof FixMethod];

// 수정 스타일
export const FixStyle = {
  Minimal: 'minimal',
  Verbose: 'verbose',
  WithExamples: 'examples',
  TemplateCompliant: 'template_compliant',
} as const;

export type FixStyle = (typeof FixStyle)[keyof typeof FixStyle];

// 인터페이스 정의
export interface FixAlternative {
  id: string;
  content: string;
  description: string;
}

export interface FixSuggestion {
  content: string;
  reason: string;
  expected_effect?: string;
  alternatives: FixAlternative[];
}

export interface FixIssue {
  id: string;
  spec_id: string;
  issue_type: FixIssueType;
  severity: FixSeverity;
  line?: number;
  requirement_id?: string;
  title: string;
  description: string;
  original_content?: string;
  suggestion: FixSuggestion;
  auto_fixable: boolean;
}

export interface AppliedFix {
  issue_id: string;
  applied_at: string;
  original: string;
  modified: string;
  method: FixMethod;
}

export interface FixSession {
  id: string;
  spec_id: string;
  created_at: string;
  issues: FixIssue[];
  applied_fixes: AppliedFix[];
  status: FixSessionStatus;
}

export interface FixAnalysis {
  spec_id: string;
  total_issues: number;
  auto_fixable_count: number;
  by_severity: Record<string, number>;
  by_type: Record<string, number>;
  estimated_time_minutes: number;
}

export interface IssuesResponse {
  issues: FixIssue[];
  total: number;
}

export interface AnalyzeRequest {
  spec_id: string;
}

export interface GenerateRequest {
  spec_id: string;
  issue_ids: string[];
  use_llm?: boolean;
  style?: string;
}

export interface GenerateResponse {
  session_id: string;
  issues: FixIssue[];
  estimated_time_minutes: number;
}

export interface ApplyRequest {
  session_id: string;
  issue_ids: string[];
  backup?: boolean;
}

export interface ApplyResponse {
  session_id: string;
  succeeded: string[];
  failed: FixError[];
  backup_path?: string;
}

export interface FixError {
  issue_id: string;
  error: string;
}

// UI 관련 타입
export interface IssuesQuery {
  spec_id?: string;
  severity?: string;
  auto_fixable_only?: boolean;
}

export interface FixFilterState {
  spec_id?: string;
  severity?: FixSeverity;
  auto_fixable_only: boolean;
  issue_type?: FixIssueType;
}

export interface FixSelection {
  [issueId: string]: boolean;
}
