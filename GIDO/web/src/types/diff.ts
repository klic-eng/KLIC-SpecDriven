// Diff 관련 타입

export interface DiffResponse {
  spec_id: string;
  commits: CommitInfo[];
}

export interface CommitInfo {
  hash: string;
  message: string;
  author: string;
  date: string;
  additions: number;
  deletions: number;
}
