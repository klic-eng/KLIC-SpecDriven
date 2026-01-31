// Phase 진행 관련 타입

export interface PhaseProgressResponse {
  current_phase: number;
  phases: PhaseInfo[];
}

export interface PhaseInfo {
  number: number;
  name: string;
  name_ko: string;
  progress: number;
  status: 'completed' | 'in_progress' | 'pending';
  tasks_completed: number;
  tasks_total: number;
}
