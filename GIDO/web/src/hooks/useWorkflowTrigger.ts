import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useNavigate } from "react-router-dom";
import { fetchApi } from "@/api/client";

interface TriggerPayload {
  action: string;
  specId: string;
  stage?: string;
}

interface TriggerResponse {
  success: boolean;
  message: string;
  redirect_url: string | null;
}

export function useWorkflowTrigger() {
  const queryClient = useQueryClient();
  const navigate = useNavigate();

  return useMutation({
    mutationFn: ({ action, specId, stage = "" }: TriggerPayload) =>
      fetchApi<TriggerResponse>("/workflow/trigger", {
        method: "POST",
        body: JSON.stringify({ action, spec_id: specId, stage }),
      }),
    onSuccess: (data) => {
      if (data.redirect_url) navigate(data.redirect_url);
    },
    onSettled: () => {
      queryClient.invalidateQueries({ queryKey: ["specs"] });
      queryClient.invalidateQueries({ queryKey: ["workflow-metrics"] });
      queryClient.invalidateQueries({ queryKey: ["workflow-pipeline"] });
      queryClient.invalidateQueries({ queryKey: ["workflow-items"] });
      queryClient.invalidateQueries({ queryKey: ["workflow-tasks"] });
    },
  });
}
