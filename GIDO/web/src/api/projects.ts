import { fetchApi } from './client';

export interface ProjectEntry {
  id: string;
  name: string;
  domain: string;
  progress: number;
  team: string[];
  status: string;
}

export interface ProjectsResponse {
  projects: ProjectEntry[];
}

export interface ProjectMetricsResponse {
  total_projects: number;
  active_members: number;
  tasks_due_today: number;
  sprint_capacity: number;
}

export interface TimelineMonth {
  month: string;
  project_count: number;
  task_count: number;
}

export interface ProjectTimelineResponse {
  months: TimelineMonth[];
}

export function fetchProjects(): Promise<ProjectsResponse> {
  return fetchApi<ProjectsResponse>('/projects/list');
}

export function fetchProjectMetrics(): Promise<ProjectMetricsResponse> {
  return fetchApi<ProjectMetricsResponse>('/projects/metrics');
}

export function fetchProjectTimeline(): Promise<ProjectTimelineResponse> {
  return fetchApi<ProjectTimelineResponse>('/projects/timeline');
}
