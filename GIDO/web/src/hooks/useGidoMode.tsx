import { createContext, useContext, useState, useCallback, type ReactNode } from "react";

/**
 * useGidoMode — Operator/Developer 이중 모드 훅
 *
 * fulfills: G-UIR-MODE-002 (즉시 전환), G-UIR-MODE-004 (URL 불변),
 *           G-UIR-MODE-005 (localStorage 영속화)
 */

export type GidoMode = "operator" | "developer";

interface GidoModeContextValue {
  mode: GidoMode;
  setMode: (m: GidoMode) => void;
  isOperator: boolean;
  isDeveloper: boolean;
}

const STORAGE_KEY = "gido-mode";

const GidoModeContext = createContext<GidoModeContextValue | null>(null);

// eslint-disable-next-line react-refresh/only-export-components
export function useGidoMode(): GidoModeContextValue {
  const ctx = useContext(GidoModeContext);
  if (!ctx) throw new Error("useGidoMode must be used within GidoModeProvider");
  return ctx;
}

function getInitialMode(): GidoMode {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (stored === "developer" || stored === "operator") return stored;
  } catch {
    // SSR or restricted
  }
  return "operator";
}

export function GidoModeProvider({ children }: { children: ReactNode }) {
  const [mode, setModeState] = useState<GidoMode>(getInitialMode);

  const setMode = useCallback((m: GidoMode) => {
    setModeState(m);
    try {
      localStorage.setItem(STORAGE_KEY, m);
    } catch {
      // restricted
    }
  }, []);

  return (
    <GidoModeContext.Provider
      value={{
        mode,
        setMode,
        isOperator: mode === "operator",
        isDeveloper: mode === "developer",
      }}
    >
      {children}
    </GidoModeContext.Provider>
  );
}
