export interface SteeringResponse {
  spec_id: string;
  content: string;
  exists: boolean;
}

export interface SteeringMutationResponse {
  success: boolean;
  spec_id: string;
  message: string;
  file_path?: string;
}
