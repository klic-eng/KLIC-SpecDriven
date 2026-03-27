import { Outlet } from 'react-router-dom';
import { Sidebar } from './Sidebar';

export function Layout() {
  return (
    <>
      <a href="#main" className="skip-link sr-only focus:not-sr-only">skip to main content</a>
      <div className="flex h-screen bg-white dark:bg-gray-900">
        <Sidebar />
        <main className="flex-1 overflow-auto">
          <Outlet />
        </main>
      </div>
    </>
  );
}
