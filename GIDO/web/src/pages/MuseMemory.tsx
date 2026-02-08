import { useState, useEffect } from 'react';
import { useQuery, useMutation } from '@tanstack/react-query';
import { getMemoryContent, updateMemoryContent, getMemorySummary, museKeys } from '../api/muse';
import { MarkdownRenderer } from '../components/common/MarkdownRenderer';
import { Brain, Save, FileText, Activity } from 'lucide-react';

type MemoryType = 'soul' | 'memory' | 'heartbeat';

export function MuseMemory() {
  const [activeTab, setActiveTab] = useState<MemoryType>('memory');
  const [editing, setEditing] = useState(false);
  const [content, setContent] = useState('');

  const { data: summary } = useQuery({
    queryKey: museKeys.memory,
    queryFn: getMemorySummary,
  });

  const { data: markdown, refetch } = useQuery({
    queryKey: museKeys.markdown(activeTab),
    queryFn: () => getMemoryContent(activeTab as 'soul' | 'memory'),
  });

  useEffect(() => {
    if (markdown) {
      setContent(markdown);
    }
  }, [markdown]);

  const updateMutation = useMutation({
    mutationFn: (newContent: string) => updateMemoryContent(activeTab as 'soul' | 'memory', newContent),
    onSuccess: () => {
      setEditing(false);
      refetch();
    },
  });

  const handleSave = () => {
    updateMutation.mutate(content);
  };

  const tabs = [
    { id: 'memory' as const, label: 'Memory', icon: Brain },
    { id: 'soul' as const, label: 'Soul', icon: FileText },
    { id: 'heartbeat' as const, label: 'Heartbeat', icon: Activity },
  ];

  return (
    <div className="space-y-6">
      {/* Header */}
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
          MUSE Memory
        </h1>
        <p className="text-gray-600 dark:text-gray-400 mt-1">
          Persistent memory across sessions
        </p>
      </div>

      {/* Stats */}
      {summary && (
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500 dark:text-gray-400">Total Sessions</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {summary.total_sessions}
            </p>
          </div>
          <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500 dark:text-gray-400">Memory Size</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {(summary.memory_size / 1024).toFixed(1)} KB
            </p>
          </div>
          <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
            <p className="text-sm text-gray-500 dark:text-gray-400">Recent Sessions</p>
            <p className="text-2xl font-bold text-gray-900 dark:text-gray-100">
              {summary.recent_sessions.length}
            </p>
          </div>
        </div>
      )}

      {/* Tabs */}
      <div className="bg-white dark:bg-gray-800 rounded-lg shadow-sm border border-gray-200 dark:border-gray-700">
        <div className="flex border-b border-gray-200 dark:border-gray-700">
          {tabs.map((tab) => {
            const Icon = tab.icon;
            return (
              <button
                key={tab.id}
                onClick={() => {
                  setActiveTab(tab.id);
                  setEditing(false);
                }}
                className={`flex items-center gap-2 px-4 py-3 font-medium transition-colors ${
                  activeTab === tab.id
                    ? 'text-blue-600 border-b-2 border-blue-600'
                    : 'text-gray-600 dark:text-gray-400 hover:text-gray-900 dark:hover:text-gray-100'
                }`}
              >
                <Icon className="w-4 h-4" />
                {tab.label}
              </button>
            );
          })}
        </div>

        <div className="p-4">
          {activeTab === 'memory' ? (
            <div>
              {editing ? (
                <div className="space-y-3">
                  <textarea
                    value={content}
                    onChange={(e) => setContent(e.target.value)}
                    className="w-full h-64 p-3 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 font-mono text-sm"
                  />
                  <div className="flex items-center gap-2">
                    <button
                      onClick={handleSave}
                      disabled={updateMutation.isPending}
                      className="flex items-center gap-2 px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors disabled:opacity-50"
                    >
                      <Save className="w-4 h-4" />
                      Save
                    </button>
                    <button
                      onClick={() => {
                        setEditing(false);
                        setContent(markdown || '');
                      }}
                      className="px-4 py-2 bg-gray-200 dark:bg-gray-700 text-gray-700 dark:text-gray-300 rounded-lg hover:bg-gray-300 dark:hover:bg-gray-600 transition-colors"
                    >
                      Cancel
                    </button>
                  </div>
                </div>
              ) : (
                <div>
                  <div className="flex justify-end mb-3">
                    <button
                      onClick={() => setEditing(true)}
                      className="px-3 py-1.5 text-sm bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 rounded-lg hover:bg-gray-200 dark:hover:bg-gray-600 transition-colors"
                    >
                      Edit
                    </button>
                  </div>
                  <div className="prose dark:prose-invert max-w-none">
                    <MarkdownRenderer content={markdown || ''} />
                  </div>
                </div>
              )}
            </div>
          ) : (
            <div className="prose dark:prose-invert max-w-none">
              <MarkdownRenderer content={markdown || ''} />
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
