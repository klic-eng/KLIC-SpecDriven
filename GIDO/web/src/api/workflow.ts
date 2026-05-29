import { fetchApi } from './client';

export interface WorkflowMetricsResponse {
  total_workflows: number;
  active_tasks: number;
  completion_rate: number;
  avg_duration_hours: number;
}

export interface PipelineStage {
  id: string;
  name: string;
  spec_count: number;
  avg_duration_hours: number;
}

export interface WorkflowPipelineResponse {
  stages: PipelineStage[];
}

export interface WorkflowItem {
  id: string;
  name: string;
  stage: string;
  assignee: string;
  status: string;
  duration_hours: number;
}

export interface WorkflowItemsResponse {
  items: WorkflowItem[];
}

export interface WorkflowTask {
  id: string;
  spec_id?: string;
  stage?: string;
  name: string;
  description?: string;
  assignee: string;
  deadline: string;
  priority: string;
  done: boolean;
  action_url?: string;
}

export interface WorkflowTasksResponse {
  tasks: WorkflowTask[];
}

export function fetchWorkflowMetrics(): Promise<WorkflowMetricsResponse> {
  return fetchApi<WorkflowMetricsResponse>('/workflow/metrics');
}

export function fetchWorkflowPipeline(): Promise<WorkflowPipelineResponse> {
  return fetchApi<WorkflowPipelineResponse>('/workflow/pipeline');
}

export function fetchWorkflowItems(): Promise<WorkflowItemsResponse> {
  return fetchApi<WorkflowItemsResponse>('/workflow/items');
}

export function fetchWorkflowTasks(): Promise<WorkflowTasksResponse> {
  return fetchApi<WorkflowTasksResponse>('/workflow/tasks');
}
