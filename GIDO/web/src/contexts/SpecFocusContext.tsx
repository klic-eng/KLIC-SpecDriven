import { createContext, useContext, useState, useEffect, useCallback } from "react";
import type { ReactNode } from "react";
import { useLocation, useNavigate } from "react-router-dom";

interface SpecFocusContextType {
  focusedSpecId: string | null;
  isFocused: boolean;
  focusSpec: (id: string) => void;
  clearFocus: () => void;
}

const SpecFocusContext = createContext<SpecFocusContextType | undefined>(undefined);

const STORAGE_KEY = "gido_focus_spec";

function readSpecFromUrl(pathname: string, search: string): string | null {
  const querySpec = new URLSearchParams(search).get("spec");
  if (querySpec) return querySpec;

  const parts = pathname.split("/").filter(Boolean);
  if (parts[0] === "specs" && parts[1]) {
    try { return decodeURIComponent(parts[1]); }
    catch { return parts[1]; }
  }

  return null;
}

export function SpecFocusProvider({ children }: { children: ReactNode }) {
  const location = useLocation();
  const navigate = useNavigate();

  const [focusedSpecId, setFocusedSpecId] = useState<string | null>(() => {
    const fromUrl = readSpecFromUrl(location.pathname, location.search);
    if (fromUrl) return fromUrl;
    try {
      return sessionStorage.getItem(STORAGE_KEY);
    } catch {
      return null;
    }
  });

  // External URL changes (e.g. back/forward, manual edit)
  useEffect(() => {
    const fromUrl = readSpecFromUrl(location.pathname, location.search);
    if (fromUrl) {
      // eslint-disable-next-line react-hooks/set-state-in-effect
      setFocusedSpecId((current) => {
        if (fromUrl === current) return current;
        try { sessionStorage.setItem(STORAGE_KEY, fromUrl); } catch { /* ignore */ }
        return fromUrl;
      });
    }
  }, [location.pathname, location.search]);

  const focusSpec = useCallback((id: string) => {
    setFocusedSpecId(id);
    try { sessionStorage.setItem(STORAGE_KEY, id); } catch { /* ignore */ }
    const params = new URLSearchParams(location.search);
    params.set("spec", id);
    navigate({ search: params.toString() }, { replace: true });
  }, [location.search, navigate]);

  const clearFocus = useCallback(() => {
    setFocusedSpecId(null);
    try { sessionStorage.removeItem(STORAGE_KEY); } catch { /* ignore */ }
    const params = new URLSearchParams(location.search);
    params.delete("spec");
    navigate({ search: params.toString() }, { replace: true });
  }, [location.search, navigate]);

  return (
    <SpecFocusContext.Provider
      value={{ focusedSpecId, isFocused: focusedSpecId !== null, focusSpec, clearFocus }}
    >
      {children}
    </SpecFocusContext.Provider>
  );
}

// eslint-disable-next-line react-refresh/only-export-components
export function useSpecFocus() {
  const context = useContext(SpecFocusContext);
  if (context === undefined) {
    throw new Error("useSpecFocus must be used within a SpecFocusProvider");
  }
  return context;
}
