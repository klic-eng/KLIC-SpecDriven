// Impact 분석 관련 타입

export interface ImpactResponse {
  spec_id: string;
  affected_files: AffectedFile[];
  dependencies: Dependency[];
  mermaid_diagram: string;
}

export interface AffectedFile {
  path: string;
  change_type: 'added' | 'modified' | 'deleted';
  lines_changed: number;
}

export interface Dependency {
  from: string;
  to: string;
  type: 'imports' | 'implements' | 'extends' | 'uses';
}
