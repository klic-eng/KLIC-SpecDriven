import { useSpecFocus } from "../contexts/SpecFocusContext";
import { useSpec } from "./useSpecs";

interface FocusedSpecData {
  focusedSpecId: string | null;
  isFocused: boolean;
  specDetail: ReturnType<typeof useSpec>["data"] | null;
  isLoading: boolean;
  focusSpec: (id: string) => void;
  clearFocus: () => void;
}

export function useFocusedSpecData(): FocusedSpecData {
  const { focusedSpecId, isFocused, focusSpec, clearFocus } = useSpecFocus();
  const specQuery = useSpec(focusedSpecId ?? "");

  return {
    focusedSpecId,
    isFocused,
    specDetail: isFocused ? specQuery.data : null,
    isLoading: isFocused && specQuery.isLoading,
    focusSpec,
    clearFocus,
  };
}
