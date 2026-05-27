import { BrowserRouter } from "react-router-dom";
import { QueryClientProvider } from "@tanstack/react-query";
import { queryClient } from "./api/client";
import { AuthProvider, useAuth } from "./contexts/AuthContext";
import { SpecFocusProvider } from "./contexts/SpecFocusContext";
import { Layout } from "./components/layout/Layout";
import { AppRouter } from "./AppRouter";
import { Login } from "./pages/Login";
import { I18nProvider } from "./i18n/I18nProvider";
import { ThemeProvider } from "./hooks/useTheme";

/**
 * App — gido-ux-refactor Phase 1
 *
 * v1 25개 라우트 제거 → AppRouter 위임.
 * 구조: Provider → BrowserRouter → Auth → Layout+Router | Login
 */

function AppContent() {
  const { user } = useAuth();
  if (!user) return <Login />;
  return (
    <SpecFocusProvider>
      <Layout>
        <AppRouter />
      </Layout>
    </SpecFocusProvider>
  );
}

export default function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        <ThemeProvider>
          <I18nProvider>
            <AuthProvider>
              <AppContent />
            </AuthProvider>
          </I18nProvider>
        </ThemeProvider>
      </BrowserRouter>
    </QueryClientProvider>
  );
}
