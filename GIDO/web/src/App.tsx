import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom';
import { QueryClientProvider } from '@tanstack/react-query';
import { queryClient } from './api/client';
import { AuthProvider, useAuth } from './contexts/AuthContext';
import { Layout } from './components/layout/Layout';
import { Suspense, lazy } from 'react';

// 즉시 로드 — 로그인은 첫 화면이므로 lazy 불필요
import { Login } from './pages/Login';

// Lazy 로드 — 각 페이지를 필요할 때만 로드
const Dashboard = lazy(() => import('./pages/Dashboard').then(m => ({ default: m.Dashboard })));
const SpecList = lazy(() => import('./pages/SpecList').then(m => ({ default: m.SpecList })));
const SpecDetail = lazy(() => import('./pages/SpecDetail').then(m => ({ default: m.SpecDetail })));
const Constitution = lazy(() => import('./pages/Constitution').then(m => ({ default: m.Constitution })));
const SyncStatus = lazy(() => import('./pages/SyncStatus').then(m => ({ default: m.SyncStatus })));
const Quality = lazy(() => import('./pages/Quality').then(m => ({ default: m.Quality })));
const Search = lazy(() => import('./pages/Search').then(m => ({ default: m.Search })));
const Diff = lazy(() => import('./pages/Diff').then(m => ({ default: m.Diff })));
const Impact = lazy(() => import('./pages/Impact').then(m => ({ default: m.Impact })));
const ImpactList = lazy(() => import('./pages/ImpactList').then(m => ({ default: m.ImpactList })));
const SteeringPage = lazy(() => import('./pages/SteeringPage').then(m => ({ default: m.SteeringPage })));
const FdePage = lazy(() => import('./pages/FdePage').then(m => ({ default: m.FdePage })));
// MUSE pages
const MuseDashboard = lazy(() => import('./pages/MuseDashboard').then(m => ({ default: m.MuseDashboard })));
const MusePatterns = lazy(() => import('./pages/MusePatterns').then(m => ({ default: m.MusePatterns })));
const MuseInstincts = lazy(() => import('./pages/MuseInstincts').then(m => ({ default: m.MuseInstincts })));
const MuseSearch = lazy(() => import('./pages/MuseSearch').then(m => ({ default: m.MuseSearch })));
const MuseMemory = lazy(() => import('./pages/MuseMemory').then(m => ({ default: m.MuseMemory })));
// Copula page
const CopulaPage = lazy(() => import('./pages/CopulaPage').then(m => ({ default: m.CopulaPage })));
// Guide page
const Guide = lazy(() => import('./pages/Guide').then(m => ({ default: m.Guide })))
const ProjectContextPage = lazy(() => import('./pages/ProjectContextPage').then(m => ({ default: m.ProjectContextPage })));

// 로딩 fallback
function PageLoading() {
  return (
    <div className="flex justify-center items-center h-[50vh]">
      <div className="text-sm text-gray-500 dark:text-gray-400">Loading...</div>
    </div>
  );
}

function ProtectedLayout() {
  return <Layout />;
}

function AppRoutes() {
  return (
    <Suspense fallback={<PageLoading />}>
      <Routes>
        {/* 로그인 페이지 */}
        <Route path="/login" element={<Login />} />

        {/* 인증이 필요한 모든 페이지 */}
        <Route element={<ProtectedLayout />}>
          <Route path="/" element={<Dashboard />} />
          <Route path="/specs" element={<SpecList />} />
          <Route path="/specs/:id" element={<SpecDetail />} />
          <Route path="/specs/:id/:phase" element={<SpecDetail />} />
          <Route path="/specs/:id/steering" element={<SteeringPage />} />
          <Route path="/constitution" element={<Constitution />} />
          <Route path="/sync" element={<SyncStatus />} />
          <Route path="/quality" element={<Quality />} />
          <Route path="/search" element={<Search />} />
          <Route path="/diff/:id" element={<Diff />} />
          <Route path="/impact" element={<ImpactList />} />
          <Route path="/impact/:id/:phase" element={<Impact />} />
          <Route path="/impact/:id" element={<Impact />} />
          <Route path="/amen" element={<Navigate to="/muse" replace />} />
          <Route path="/fde" element={<FdePage />} />
          {/* MUSE Routes */}
          <Route path="/muse" element={<MuseDashboard />} />
          <Route path="/muse/patterns" element={<MusePatterns />} />
          <Route path="/muse/instincts" element={<MuseInstincts />} />
          <Route path="/muse/search" element={<MuseSearch />} />
          <Route path="/muse/memory" element={<MuseMemory />} />
          {/* Copula Knowledge Graph */}
          <Route path="/copula" element={<CopulaPage />} />
          {/* Project Context */}
          <Route path="/context" element={<ProjectContextPage />} />
          {/* Guide */}
          <Route path="/guide" element={<Guide />} />
        </Route>
      </Routes>
    </Suspense>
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
