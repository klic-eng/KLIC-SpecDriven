// Copula Knowledge Graph Page

import { useEffect, useState } from 'react';
import { useCopulaStore } from '../stores/copulaStore';
import { GraphifyGraph } from '../components/copula/GraphifyGraph';
import { formatPercent } from '../lib/number-format';

const LANGUAGES = [
  { value: 'rust', label: 'Rust' },
  { value: 'typescript', label: 'TypeScript' },
  { value: 'javascript', label: 'JavaScript' },
  { value: 'markdown', label: 'Markdown' },
  { value: 'python', label: 'Python' },
  { value: 'generic', label: 'Generic' },
];

function ConfigPanel() {
  const {
    config,
    showConfig,
    showBrowser,
    browsePath,
    isIndexing,
    fetchConfig,
    toggleAutoIndex,
    addSource,
    removeSource,
    browseDirectory,
    setShowConfig,
    setShowBrowser,
    triggerIndex,
  } = useCopulaStore();

  const [newName, setNewName] = useState('');
  const [newPath, setNewPath] = useState('');
  const [newLang, setNewLang] = useState('rust');

  useEffect(() => {
    fetchConfig();
  }, [fetchConfig]);

  useEffect(() => {
    if (showBrowser) browseDirectory(browsePath);
  }, [showBrowser, browsePath, browseDirectory]);

  if (!showConfig) return null;

  return (
    <div className="absolute top-12 right-4 z-50 flex max-h-[calc(100vh-6rem)] w-96 flex-col rounded-lg border border-gray-200 bg-white shadow-xl dark:border-gray-700 dark:bg-gray-900">
      <div className="flex items-center justify-between border-b border-gray-200 px-4 py-2 dark:border-gray-700">
        <span className="text-sm font-medium text-gray-900 dark:text-gray-200">그래프 관리</span>
        <button onClick={() => setShowConfig(false)} className="text-gray-500 hover:text-gray-700 dark:hover:text-gray-300">
          &times;
        </button>
      </div>

      <div className="flex-1 space-y-4 overflow-y-auto p-4">
        <div className="flex items-center justify-between">
          <span className="text-xs text-gray-600 dark:text-gray-400">시작 시 자동 인덱싱</span>
          <button
            onClick={toggleAutoIndex}
            className={`h-5 w-9 rounded-full transition-colors ${config?.auto_index_on_start ? 'bg-blue-600' : 'bg-gray-300 dark:bg-gray-700'}`}
          >
            <div className={`mt-0.5 h-4 w-4 rounded-full bg-white transition-transform ${config?.auto_index_on_start ? 'translate-x-4' : 'translate-x-0.5'}`} />
          </button>
        </div>

        <div>
          <div className="mb-2 text-xs text-gray-500">등록된 소스 ({config?.sources.length ?? 0})</div>
          {config?.sources.length === 0 && (
            <div className="text-xs italic text-gray-500 dark:text-gray-600">기본 소스만 인덱싱됨</div>
          )}
          <div className="space-y-1.5">
            {config?.sources.map(s => (
              <div key={s.name} className="flex items-center justify-between rounded border border-gray-200 bg-gray-50 px-3 py-1.5 dark:border-gray-700 dark:bg-gray-800">
                <div>
                  <div className="text-xs font-medium text-gray-900 dark:text-gray-200">{s.name}</div>
                  <div className="text-xs text-gray-500">{s.path} &middot; {s.language}</div>
                </div>
                <button
                  onClick={() => removeSource(s.name)}
                  className="text-xs text-gray-500 hover:text-red-500"
                  title="제거"
                >
                  &#x2715;
                </button>
              </div>
            ))}
          </div>
        </div>

        <div className="border-t border-gray-200 pt-3 dark:border-gray-700">
          <div className="mb-2 text-xs text-gray-500">소스 추가</div>
          <div className="space-y-2">
            <input
              type="text"
              placeholder="이름 (예: web-frontend)"
              value={newName}
              onChange={e => setNewName(e.target.value)}
              className="w-full rounded border border-gray-300 bg-white px-3 py-1.5 text-xs text-gray-900 focus:border-blue-500 focus:outline-none dark:border-gray-700 dark:bg-gray-800 dark:text-gray-200"
            />
            <div className="flex gap-2">
              <input
                type="text"
                placeholder="경로 (예: web/src)"
                value={newPath}
                onChange={e => setNewPath(e.target.value)}
                className="flex-1 rounded border border-gray-300 bg-white px-3 py-1.5 text-xs text-gray-900 focus:border-blue-500 focus:outline-none dark:border-gray-700 dark:bg-gray-800 dark:text-gray-200"
              />
              <select
                value={newLang}
                onChange={e => setNewLang(e.target.value)}
                className="rounded border border-gray-300 bg-white px-2 py-1.5 text-xs text-gray-900 focus:outline-none dark:border-gray-700 dark:bg-gray-800 dark:text-gray-200"
              >
                {LANGUAGES.map(l => (
                  <option key={l.value} value={l.value}>{l.label}</option>
                ))}
              </select>
            </div>
            <div className="flex gap-2">
              <button
                onClick={() => { setShowBrowser(true); browseDirectory(newPath || '.'); }}
                className="text-xs text-blue-600 hover:text-blue-500 dark:text-blue-400 dark:hover:text-blue-300"
              >
                폴더 찾기
              </button>
              <button
                onClick={async () => {
                  if (!newName || !newPath) return;
                  await addSource({ name: newName, path: newPath, language: newLang });
                  setNewName('');
                  setNewPath('');
                }}
                disabled={!newName || !newPath}
                className="rounded bg-blue-600 px-3 py-1 text-xs text-white hover:bg-blue-500 disabled:opacity-40"
              >
                추가
              </button>
            </div>
          </div>
        </div>

        <div className="border-t border-gray-200 pt-3 dark:border-gray-700">
          <div className="mb-2 text-xs text-gray-500">
            소스 변경 후에만 그래프를 새로 고치면 됩니다.
          </div>
          <button
            onClick={triggerIndex}
            disabled={isIndexing}
            className="w-full rounded bg-blue-600 px-3 py-2 text-xs font-medium text-white transition-colors hover:bg-blue-500 disabled:opacity-50"
          >
            {isIndexing ? '그래프 갱신 중...' : '그래프 새로 고침'}
          </button>
        </div>
      </div>

      {showBrowser && (
        <FolderBrowser onSelectPath={(path) => setNewPath(path)} />
      )}
    </div>
  );
}

function FolderBrowser({ onSelectPath }: { onSelectPath: (path: string) => void }) {
  const { browseEntries, browsePath, browseDirectory, setShowBrowser } = useCopulaStore();

  return (
    <div className="absolute inset-0 z-60 flex flex-col rounded-lg bg-white/95 dark:bg-gray-950/90">
      <div className="flex items-center justify-between border-b border-gray-200 px-4 py-2 dark:border-gray-700">
        <span className="text-xs text-gray-600 dark:text-gray-400">{browsePath}</span>
        <button onClick={() => setShowBrowser(false)} className="text-sm text-gray-500 hover:text-gray-700 dark:hover:text-gray-300">
          &times;
        </button>
      </div>
      <div className="flex-1 overflow-y-auto p-2">
        {browseEntries.map(entry => (
          <div
            key={entry.path}
            className="flex cursor-pointer items-center gap-2 rounded px-2 py-1 text-xs hover:bg-gray-100 dark:hover:bg-gray-800"
            onClick={() => {
              if (entry.is_dir) browseDirectory(entry.path);
              else onSelectPath(entry.path);
            }}
          >
            <span className="text-gray-500">{entry.is_dir ? '\uD83D\uDCC1' : '\uD83D\uDCC4'}</span>
            <span className="flex-1 text-gray-800 dark:text-gray-300">{entry.name}</span>
            {!entry.is_dir && (
              <button
                onClick={e => { e.stopPropagation(); onSelectPath(entry.path); setShowBrowser(false); }}
                className="text-blue-600 hover:text-blue-500 dark:text-blue-400 dark:hover:text-blue-300"
              >
                선택
              </button>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

export function CopulaPage() {
  const {
    healthScore,
    nodes,
    edges,
    communities,
    isIndexing,
    isExporting,
    isSavingSnapshot,
    actionMessage,
    fetchGraph,
    error,
    showConfig,
    setShowConfig,
    exportGraph,
    saveSnapshot,
  } = useCopulaStore();

  useEffect(() => {
    fetchGraph();
  }, [fetchGraph]);

  return (
    <div className="relative flex h-[calc(100vh-4rem)] flex-col bg-gray-50 dark:bg-gray-950">
      <div className="flex flex-shrink-0 items-center justify-between border-b border-gray-200 bg-white px-4 py-2 dark:border-gray-800 dark:bg-gray-900">
        <div className="flex items-center gap-3">
          <h1 className="text-lg font-bold text-gray-900 dark:text-gray-200">지식 그래프</h1>
          <span className="text-xs text-gray-500">
            {nodes.length} nodes &middot; {edges.length} edges &middot; {communities.length} communities
          </span>
        </div>
        <div className="flex items-center gap-3">
          <div className="flex items-center gap-1.5">
            <span className="text-xs text-gray-500">건강도</span>
            <div className="h-2 w-20 overflow-hidden rounded-full bg-gray-200 dark:bg-gray-800">
              <div
                className="h-full rounded-full transition-all"
                style={{
                  width: `${healthScore * 100}%`,
                  backgroundColor: healthScore > 0.7 ? '#22c55e' : healthScore > 0.4 ? '#eab308' : '#ef4444',
                }}
              />
            </div>
            <span className="text-xs font-medium text-gray-600 dark:text-gray-400">
              {formatPercent(healthScore * 100)}
            </span>
          </div>
          <button
            onClick={() => exportGraph('json')}
            disabled={isExporting}
            className="rounded bg-gray-100 px-3 py-1.5 text-xs font-medium text-gray-700 transition-colors hover:bg-gray-200 disabled:opacity-50 dark:bg-gray-800 dark:text-gray-300 dark:hover:bg-gray-700"
          >
            {isExporting ? '내보내는 중...' : 'JSON 내보내기'}
          </button>
          <button
            onClick={() => exportGraph('html')}
            disabled={isExporting}
            className="rounded bg-gray-100 px-3 py-1.5 text-xs font-medium text-gray-700 transition-colors hover:bg-gray-200 disabled:opacity-50 dark:bg-gray-800 dark:text-gray-300 dark:hover:bg-gray-700"
          >
            HTML 내보내기
          </button>
          <button
            onClick={() => exportGraph('obsidian')}
            disabled={isExporting}
            className="rounded bg-gray-100 px-3 py-1.5 text-xs font-medium text-gray-700 transition-colors hover:bg-gray-200 disabled:opacity-50 dark:bg-gray-800 dark:text-gray-300 dark:hover:bg-gray-700"
          >
            Obsidian 내보내기
          </button>
          <button
            onClick={saveSnapshot}
            disabled={isSavingSnapshot}
            className="rounded bg-gray-100 px-3 py-1.5 text-xs font-medium text-gray-700 transition-colors hover:bg-gray-200 disabled:opacity-50 dark:bg-gray-800 dark:text-gray-300 dark:hover:bg-gray-700"
          >
            {isSavingSnapshot ? '저장 중...' : '스냅샷 저장'}
          </button>
          <button
            onClick={() => setShowConfig(!showConfig)}
            className={`rounded px-3 py-1.5 text-xs font-medium transition-colors ${showConfig ? 'bg-gray-200 text-gray-900 dark:bg-gray-700 dark:text-gray-200' : 'bg-gray-100 text-gray-600 hover:bg-gray-200 dark:bg-gray-800 dark:text-gray-400 dark:hover:bg-gray-700'}`}
          >
            그래프 관리
          </button>
        </div>
      </div>

      {error && (
        <div className="flex-shrink-0 bg-red-100 px-4 py-1 text-xs text-red-700 dark:bg-red-900/40 dark:text-red-300">
          {error}
        </div>
      )}
      {actionMessage && !error && (
        <div className="flex-shrink-0 bg-emerald-100 px-4 py-1 text-xs text-emerald-700 dark:bg-emerald-900/30 dark:text-emerald-300">
          {actionMessage}
        </div>
      )}
      {isIndexing && !error && !actionMessage && (
        <div className="flex-shrink-0 bg-blue-50 px-4 py-1 text-xs text-blue-700 dark:bg-blue-900/20 dark:text-blue-300">
          그래프 데이터를 새로 고치는 중입니다.
        </div>
      )}

      <div className="min-h-0 flex-1">
        <GraphifyGraph nodes={nodes} edges={edges} communities={communities} />
      </div>

      <ConfigPanel />
    </div>
  );
}
