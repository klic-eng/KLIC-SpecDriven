// web/src/api/analyze.ts
import { fetchApi } from './client';

export interface ContextStats {
  total_files: number;
  total_lines: number;
  total_classes: number;
  total_functions: number;
  total_traits: number;
  total_enums: number;
  languages: Record<string, number>;
}

export interface ModuleSummary {
  path: string;
  language: string;
  classes: ClassSummary[];
  functions: FunctionSummary[];
  traits: string[];
  enums: string[];
  imports: string[];
}

export interface ClassSummary {
  name: string;
  line: number;
  extends: string | null;
  implements: string[];
  methods: string[];
  fields: string[];
  is_abstract: boolean;
}

export interface FunctionSummary {
  name: string;
  line: number;
  params: string[];
  return_type: string | null;
  is_async: boolean;
  visibility: string;
}

export interface ProjectContext {
  project_name: string;
  root_path: string;
  stats: ContextStats;
  file_tree: string;
  class_diagram: string;
  dependency_graph: string;
  symbol_index: string;
  modules: ModuleSummary[];
}

export async function fetchProjectContext(): Promise<ProjectContext> {
  return fetchApi<ProjectContext>('/analyze/context');
}
