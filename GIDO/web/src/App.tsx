import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom';
import { QueryClientProvider } from '@tanstack/react-query';
import { queryClient } from './api/client';
import { AuthProvider, useAuth } from './contexts/AuthContext';
import { Layout } from './components/layout/Layout';
import { Login } from './pages/Login';
import { Dashboard } from './pages/Dashboard';
import { SpecList } from './pages/SpecList';
import { SpecDetail } from './pages/SpecDetail';
import { Constitution } from './pages/Constitution';
import { SyncStatus } from './pages/SyncStatus';
// Validation 페이지 제거됨 - Quality 페이지로 통합
import { Quality } from './pages/Quality';
import { Phases } from './pages/Phases';
import { Search } from './pages/Search';
import { Diff } from './pages/Diff';
import { Impact } from './pages/Impact';
import { ImpactList } from './pages/ImpactList';
import { Compliance } from './pages/Compliance';
import { Amen } from './pages/Amen';
import { DiagramCompare } from './pages/DiagramCompare';
import { AutoFix } from './pages/AutoFix';
import { GidoAssistant } from './pages/GidoAssistant';
import { MappingPage } from './pages/MappingPage';
import { HadaReview } from './pages/HadaReview';
// MUSE pages
import { MuseDashboard } from './pages/MuseDashboard';
import { MusePatterns } from './pages/MusePatterns';
import { MuseInstincts } from './pages/MuseInstincts';
import { MuseSearch } from './pages/MuseSearch';
import { MuseMemory } from './pages/MuseMemory';

// 인증된 라우트를 위한 래퍼 컴포넌트
function ProtectedLayout() {
  const { isAuthenticated } = useAuth();

  if (!isAuthenticated) {
    return <Navigate to="/login" replace />;
  }

  return <Layout />;
}

function AppRoutes() {
  return (
    <Routes>
      {/* 로그인 페이지 */}
      <Route path="/login" element={<Login />} />

      {/* 인증이 필요한 모든 페이지 */}
      <Route element={<ProtectedLayout />}>
        <Route path="/" element={<Dashboard />} />
        <Route path="/specs" element={<SpecList />} />
        <Route path="/specs/:id" element={<SpecDetail />} />
        <Route path="/specs/:id/:phase" element={<SpecDetail />} />
        <Route path="/constitution" element={<Constitution />} />
        <Route path="/sync" element={<SyncStatus />} />
        <Route path="/quality" element={<Quality />} />
        <Route path="/phases" element={<Phases />} />
        <Route path="/search" element={<Search />} />
        <Route path="/diff/:id" element={<Diff />} />
        <Route path="/impact" element={<ImpactList />} />
        <Route path="/impact/:id/:phase" element={<Impact />} />
        <Route path="/impact/:id" element={<Impact />} />
        <Route path="/compliance" element={<Compliance />} />
        <Route path="/amen" element={<Amen />} />
        <Route path="/diagram-compare" element={<DiagramCompare />} />
        <Route path="/autofix" element={<AutoFix />} />
        <Route path="/assistant" element={<GidoAssistant />} />
        <Route path="/mapping" element={<MappingPage />} />
        <Route path="/hada" element={<HadaReview />} />
        {/* MUSE Routes */}
        <Route path="/muse" element={<MuseDashboard />} />
        <Route path="/muse/patterns" element={<MusePatterns />} />
        <Route path="/muse/instincts" element={<MuseInstincts />} />
        <Route path="/muse/search" element={<MuseSearch />} />
        <Route path="/muse/memory" element={<MuseMemory />} />
      </Route>
    </Routes>
  );
}

function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        <AuthProvider>
          <AppRoutes />
        </AuthProvider>
      </BrowserRouter>
    </QueryClientProvider>
  );
}

export default App;
