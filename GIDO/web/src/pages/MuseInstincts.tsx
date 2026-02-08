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
      alert(`Imported ${data.imported} instincts`);
      queryClient.invalidateQueries({ queryKey: museKeys.instincts({}) });
    },
  });

  const handleImport = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (file) {
      importMutation.mutate(file);
    }
  };

  const handleEvolve = (domain: string) => {
    alert(`Evolution for ${domain} - coming soon!`);
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
            Learned Instincts
          </h1>
          <p className="text-gray-600 dark:text-gray-400 mt-1">
            Automatic behaviors learned from your patterns
          </p>
        </div>

        <div className="flex items-center gap-2">
          <label className="flex items-center gap-2 px-4 py-2 bg-purple-600 text-white rounded-lg hover:bg-purple-700 transition-colors cursor-pointer">
            <Upload className="w-4 h-4" />
            <span>Import</span>
            <input
              type="file"
              accept=".tar.gz,.json"
              onChange={handleImport}
              className="hidden"
            />
          </label>

          <button
            onClick={() => exportMutation.mutate(undefined)}
            disabled={exportMutation.isPending}
            className="flex items-center gap-2 px-4 py-2 bg-gray-600 text-white rounded-lg hover:bg-gray-700 transition-colors disabled:opacity-50"
          >
            <Download className="w-4 h-4" />
            <span>Export</span>
          </button>
        </div>
      </div>

      {/* Domain Filter */}
      <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={() => setSelectedDomain(undefined)}
            className={`px-3 py-1.5 rounded-lg text-sm transition-colors ${
              !selectedDomain
                ? 'bg-purple-600 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300'
            }`}
          >
            All Domains
          </button>
          {DOMAINS.map((domain) => (
            <button
              key={domain}
              onClick={() => setSelectedDomain(domain)}
              className={`px-3 py-1.5 rounded-lg text-sm transition-colors ${
                selectedDomain === domain
                  ? 'bg-purple-600 text-white'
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
        <div className="bg-gradient-to-r from-purple-50 to-blue-50 dark:from-purple-900/20 dark:to-blue-900/20 rounded-lg p-4 border border-purple-200 dark:border-purple-800">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-3">
              <Sparkles className="w-5 h-5 text-purple-600" />
              <div>
                <p className="font-medium text-gray-900 dark:text-gray-100">
                  Evolve {selectedDomain} domain
                </p>
                <p className="text-sm text-gray-600 dark:text-gray-400">
                  Generate capabilities from {selectedDomain} instincts
                </p>
              </div>
            </div>
            <button
              onClick={() => handleEvolve(selectedDomain)}
              className="px-4 py-2 bg-purple-600 text-white rounded-lg hover:bg-purple-700 transition-colors"
            >
              Evolve
            </button>
          </div>
        </div>
      )}

      {/* Instincts Grid */}
      {isLoading ? (
        <div className="flex justify-center py-8">
          <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-purple-600"></div>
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
            No instincts found
          </p>
        </div>
      )}
    </div>
  );
}
