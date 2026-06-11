import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getInstincts, exportInstincts, importInstincts, museKeys } from '../api/muse';
import { InstinctCard } from '../components/muse/InstinctCard';
import { Download, Upload, Brain, Sparkles } from 'lucide-react';

const DOMAINS = [
  'code-style', 'testing', 'git', 'debugging',
  'file-org', 'tooling', 'gido-rules'
];

export function MuseInstincts() {
  const [selectedDomain, setSelectedDomain] = useState<string | undefined>();
  const [actionMessage, setActionMessage] = useState<{ tone: 'success' | 'error'; text: string } | null>(null);
  const queryClient = useQueryClient();

  const { data: instincts, isLoading } = useQuery({
    queryKey: museKeys.instincts({ domain: selectedDomain }),
    queryFn: () => getInstincts({ domain: selectedDomain }),
  });

  const exportMutation = useMutation({
    mutationFn: exportInstincts,
    onSuccess: (blob) => {
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `instincts-${new Date().toISOString().split('T')[0]}.tar.gz`;
      a.click();
      URL.revokeObjectURL(url);
    },
  });

  const importMutation = useMutation({
    mutationFn: importInstincts,
    onSuccess: (data) => {
      setActionMessage({ tone: 'success', text: `${data.imported}개 본능을 가져왔습니다.` });
      queryClient.invalidateQueries({ queryKey: museKeys.instincts({}) });
    },
    onError: (error) => {
      setActionMessage({ tone: 'error', text: `본능 가져오기에 실패했습니다: ${error instanceof Error ? error.message : '알 수 없는 오류'}` });
    },
  });

  const handleImport = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      setActionMessage(null);
      const text = await file.text();
      const data = JSON.parse(text);
      importMutation.mutate(Array.isArray(data) ? data : [data]);
    } catch {
      setActionMessage({ tone: 'error', text: '본능 파일을 읽지 못했습니다. JSON 배열 형식이 필요합니다.' });
    }
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
            학습된 본능
          </h1>
          <p className="text-gray-600 dark:text-gray-400 mt-1">
            패턴에서 학습된 자동 동작
          </p>
        </div>

        <div className="flex items-center gap-2">
          <label className="flex items-center gap-2 px-4 py-2 bg-blue-600 text-white hover:bg-blue-700 transition-colors cursor-pointer">
            <Upload className="w-4 h-4" />
            <span>가져오기</span>
            <input
              type="file"
              aria-label="본능 가져오기"
              accept=".tar.gz,.json"
              onChange={handleImport}
              className="hidden"
            />
          </label>

          <button
            onClick={() => exportMutation.mutate(undefined)}
            disabled={exportMutation.isPending}
            className="flex items-center gap-2 px-4 py-2 bg-gray-600 text-white hover:bg-gray-700 transition-colors disabled:opacity-50"
          >
            <Download className="w-4 h-4" />
            <span>내보내기</span>
          </button>
        </div>
      </div>

      {actionMessage && (
        <div
          role={actionMessage.tone === 'error' ? 'alert' : 'status'}
          data-testid="muse-instincts-message"
          className={`border px-4 py-3 text-sm ${
            actionMessage.tone === 'error'
              ? 'border-red-200 bg-red-50 text-red-700 dark:border-red-800 dark:bg-red-950 dark:text-red-200'
              : 'border-emerald-200 bg-emerald-50 text-emerald-700 dark:border-emerald-800 dark:bg-emerald-950 dark:text-emerald-200'
          }`}
        >
          {actionMessage.text}
        </div>
      )}

      {/* Domain Filter */}
      <div className="bg-white dark:bg-gray-800 p-4 border border-gray-200 dark:border-gray-700">
        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={() => setSelectedDomain(undefined)}
            className={`px-3 py-1.5  text-sm transition-colors ${
              !selectedDomain
                ? 'bg-blue-600 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300'
            }`}
          >
            전체 도메인
          </button>
          {DOMAINS.map((domain) => (
            <button
              key={domain}
              onClick={() => setSelectedDomain(domain)}
              className={`px-3 py-1.5  text-sm transition-colors ${
                selectedDomain === domain
                  ? 'bg-blue-600 text-white'
                  : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300'
              }`}
            >
              {domain}
            </button>
          ))}
        </div>
      </div>

      {/* Evolution Section */}
      {selectedDomain && (
        <div className="bg-gradient-to-r from-purple-50 to-blue-50 dark:from-purple-900/20 dark:to-blue-900/20 p-4 border border-purple-200 dark:border-purple-700">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-3">
              <Sparkles className="w-5 h-5" />
              <div>
                <p className="font-medium text-gray-900 dark:text-gray-100">
                  {selectedDomain} 도메인 진화
                </p>
                <p className="text-sm text-gray-600 dark:text-gray-400">
                  {selectedDomain} 본능에서 기능 생성
                </p>
              </div>
            </div>
            <button
              disabled
              className="px-4 py-2 bg-blue-600 text-white transition-colors disabled:cursor-not-allowed disabled:opacity-50"
            >
              진화
            </button>
          </div>
        </div>
      )}

      {/* Instincts Grid */}
      {isLoading ? (
        <div className="flex justify-center py-8">
          <div className="animate-spin h-8 w-8 border-b-2 border-blue-500"></div>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {(instincts || []).map((instinct) => (
            <InstinctCard key={instinct.id} instinct={instinct} />
          ))}
        </div>
      )}

      {!isLoading && (instincts || []).length === 0 && (
        <div className="text-center py-12">
          <Brain className="w-12 h-12 text-gray-400 mx-auto mb-4" />
          <p className="text-gray-600 dark:text-gray-400">
            본능을 찾지 못했습니다
          </p>
        </div>
      )}
    </div>
  );
}
