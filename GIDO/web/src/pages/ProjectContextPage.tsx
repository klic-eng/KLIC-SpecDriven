import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import {
  FileText,
  GitBranch,
  Box,
  List,
  RefreshCw,
  ChevronDown,
  ChevronRight,
} from 'lucide-react';
import clsx from 'clsx';
import { fetchProjectContext, type ProjectContext } from '../api/analyze';

type TabId = 'fileTree' | 'classDiagram' | 'dependencies' | 'symbols';

const tabs: { id: TabId; label: string; icon: typeof FileText }[] = [
  { id: 'fileTree', label: 'File Tree', icon: FileText },
  { id: 'classDiagram', label: 'Class Diagram', icon: Box },
  { id: 'dependencies', label: 'Dependencies', icon: GitBranch },
  { id: 'symbols', label: 'Symbol Index', icon: List },
];

export function ProjectContextPage() {
  const [activeTab, setActiveTab] = useState<TabId>('fileTree');
  const [expandedModules, setExpandedModules] = useState<Set<string>>(new Set());

  const { data, isLoading, error, refetch } = useQuery<ProjectContext>({
    queryKey: ['project-context'],
    queryFn: fetchProjectContext,
    staleTime: 60000,
  });

  const toggleModule = (path: string) => {
    setExpandedModules(prev => {
      const next = new Set(prev);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });
  };

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="text-center">
          <div className="w-8 h-8 border-2 border-blue-500 border-t-transparent rounded-full animate-spin mx-auto mb-3" />
          <p className="text-sm text-gray-500">Scanning project files...</p>
        </div>
      </div>
    );
  }

  if (error || !data) {
    return (
      <div className="p-8 text-center">
        <p className="text-red-500 mb-2">
          {error instanceof Error ? error.message : 'Failed to load project context'}
        </p>
        <button
          onClick={() => refetch()}
          className="px-4 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600 text-sm"
        >
          Retry
        </button>
      </div>
    );
  }

  const { stats } = data;

  return (
    <div className="p-6 max-w-6xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900 dark:text-white">
            Project Context
          </h1>
          <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
            {data.project_name} · {stats.total_files} files ·{' '}
            {stats.total_classes} classes · {stats.total_functions} functions ·
            ~{stats.total_lines.toLocaleString()} lines
          </p>
        </div>
        <button
          onClick={() => refetch()}
          className="p-2 rounded-lg hover:bg-gray-100 dark:hover:bg-gray-700 text-gray-500"
          title="Refresh"
        >
          <RefreshCw className="w-4 h-4" />
        </button>
      </div>

      {/* Language badges */}
      {Object.keys(stats.languages).length > 0 && (
        <div className="flex flex-wrap gap-2">
          {Object.entries(stats.languages).map(([lang, count]) => (
            <span
              key={lang}
              className="px-2.5 py-1 text-xs font-medium bg-blue-50 dark:bg-blue-900/30 text-blue-700 dark:text-blue-300 rounded-full"
            >
              {lang} ×{count}
            </span>
          ))}
        </div>
      )}

      {/* Tab navigation */}
      <div className="flex gap-1 border-b border-gray-200 dark:border-gray-700">
        {tabs.map(({ id, label, icon: Icon }) => (
          <button
            key={id}
            onClick={() => setActiveTab(id)}
            className={clsx(
              'flex items-center gap-1.5 px-4 py-2.5 text-sm font-medium border-b-2 transition-colors',
              activeTab === id
                ? 'border-blue-500 text-blue-600 dark:text-blue-400'
                : 'border-transparent text-gray-500 hover:text-gray-700 dark:hover:text-gray-300'
            )}
          >
            <Icon className="w-4 h-4" />
            {label}
          </button>
        ))}
      </div>

      {/* Tab content */}
      <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 overflow-hidden">
        {activeTab === 'fileTree' && (
          <pre className="p-4 text-sm font-mono text-gray-700 dark:text-gray-300 overflow-x-auto whitespace-pre">
            {data.file_tree}
          </pre>
        )}

        {activeTab === 'classDiagram' && (
          <pre className="p-4 text-sm font-mono text-gray-700 dark:text-gray-300 overflow-x-auto whitespace-pre">
            {data.class_diagram}
          </pre>
        )}

        {activeTab === 'dependencies' && (
          <pre className="p-4 text-sm font-mono text-gray-700 dark:text-gray-300 overflow-x-auto whitespace-pre">
            {data.dependency_graph}
          </pre>
        )}

        {activeTab === 'symbols' && (
          <div className="divide-y divide-gray-100 dark:divide-gray-700">
            {data.modules
              .filter(m => m.classes.length > 0 || m.functions.length > 0 || m.traits.length > 0 || m.enums.length > 0)
              .map(mod => (
                <div key={mod.path}>
                  <button
                    onClick={() => toggleModule(mod.path)}
                    className="w-full flex items-center gap-2 px-4 py-3 hover:bg-gray-50 dark:hover:bg-gray-700/50 text-left"
                  >
                    {expandedModules.has(mod.path) ? (
                      <ChevronDown className="w-4 h-4 text-gray-400 flex-shrink-0" />
                    ) : (
                      <ChevronRight className="w-4 h-4 text-gray-400 flex-shrink-0" />
                    )}
                    <span className="font-mono text-sm text-blue-600 dark:text-blue-400">
                      {mod.path}
                    </span>
                    <span className="text-xs text-gray-400">
                      {mod.language}
                    </span>
                    <span className="ml-auto text-xs text-gray-400">
                      {[
                        mod.classes.length > 0 && `${mod.classes.length}c`,
                        mod.functions.length > 0 && `${mod.functions.length}f`,
                        mod.traits.length > 0 && `${mod.traits.length}t`,
                        mod.enums.length > 0 && `${mod.enums.length}e`,
                      ].filter(Boolean).join(' · ')}
                    </span>
                  </button>
                  {expandedModules.has(mod.path) && (
                    <div className="px-8 pb-3 space-y-1 text-sm">
                      {mod.traits.map(t => (
                        <div key={t} className="text-gray-700 dark:text-gray-300">
                          <span className="font-medium text-green-600 dark:text-green-400">trait</span>{' '}
                          <span className="font-medium">{t}</span>
                        </div>
                      ))}
                      {mod.enums.map(e => (
                        <div key={e} className="text-gray-700 dark:text-gray-300">
                          <span className="font-medium text-orange-600 dark:text-orange-400">enum</span>{' '}
                          <span className="font-medium">{e}</span>
                        </div>
                      ))}
                      {mod.classes.map(cls => (
                        <div key={cls.name} className="text-gray-700 dark:text-gray-300">
                          <span className="font-medium">
                            {cls.is_abstract ? '«abstract» ' : ''}
                            class {cls.name}
                          </span>
                          {cls.extends && (
                            <span className="text-gray-400">
                              {' '}extends {cls.extends}
                            </span>
                          )}
                          {cls.implements.length > 0 && (
                            <span className="text-gray-400">
                              {' '}implements {cls.implements.join(', ')}
                            </span>
                          )}
                          {cls.methods.length > 0 && (
                            <div className="ml-4 text-xs text-gray-500 dark:text-gray-400">
                              methods: {cls.methods.slice(0, 8).join(', ')}
                              {cls.methods.length > 8 &&
                                ` +${cls.methods.length - 8} more`}
                            </div>
                          )}
                        </div>
                      ))}
                      {mod.functions.map(fn => (
                        <div key={fn.name} className="text-gray-700 dark:text-gray-300">
                          <span className="text-gray-400">
                            {fn.visibility === 'public' ? '+' : '-'}
                          </span>{' '}
                          {fn.is_async && (
                            <span className="text-purple-500">async </span>
                          )}
                          <span className="font-medium">{fn.name}</span>
                          <span className="text-gray-400">
                            ({fn.params.join(', ')})
                          </span>
                          {fn.return_type && (
                            <span className="text-gray-400">
                              {' '}→ {fn.return_type}
                            </span>
                          )}
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              ))}
          </div>
        )}
      </div>
    </div>
  );
}
