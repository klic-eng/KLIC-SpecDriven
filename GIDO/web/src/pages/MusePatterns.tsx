import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { getPatterns, museKeys } from '../api/muse';
import { PatternCard } from '../components/muse/PatternCard';
import { Filter, Search } from 'lucide-react';

const DOMAINS = [
  'code-style', 'testing', 'git', 'debugging',
  'file-org', 'tooling', 'gido-rules'
];

export function MusePatterns() {
  const [selectedDomain, setSelectedDomain] = useState<string | undefined>();
  const [minConfidence, setMinConfidence] = useState(0);

  const { data: patterns, isLoading } = useQuery({
    queryKey: museKeys.patterns({ domain: selectedDomain, min_confidence: minConfidence }),
    queryFn: () => getPatterns({ domain: selectedDomain, min_confidence: minConfidence }),
  });

  return (
    <div className="space-y-6">
      {/* Header */}
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
          Detected Patterns
        </h1>
        <p className="text-gray-600 dark:text-gray-400 mt-1">
          Patterns automatically discovered from your coding behavior
        </p>
      </div>

      {/* Filters */}
      <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
        <div className="flex flex-wrap items-center gap-4">
          <div className="flex items-center gap-2">
            <Filter className="w-4 h-4 text-gray-500" />
            <span className="text-sm font-medium text-gray-900 dark:text-gray-100">
              Filters:
            </span>
          </div>

          <select
            value={selectedDomain || ''}
            onChange={(e) => setSelectedDomain(e.target.value || undefined)}
            className="px-3 py-1.5 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100 text-sm"
          >
            <option value="">All Domains</option>
            {DOMAINS.map((domain) => (
              <option key={domain} value={domain}>{domain}</option>
            ))}
          </select>

          <div className="flex items-center gap-2">
            <label className="text-sm text-gray-600 dark:text-gray-400">
              Min Confidence: {(minConfidence * 100).toFixed(0)}%
            </label>
            <input
              type="range"
              min="0"
              max="1"
              step="0.1"
              value={minConfidence}
              onChange={(e) => setMinConfidence(parseFloat(e.target.value))}
              className="w-24"
            />
          </div>
        </div>
      </div>

      {/* Patterns Grid */}
      {isLoading ? (
        <div className="flex justify-center py-8">
          <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {(patterns || []).map((pattern) => (
            <PatternCard key={pattern.id} pattern={pattern} />
          ))}
        </div>
      )}

      {!isLoading && (patterns || []).length === 0 && (
        <div className="text-center py-12">
          <Search className="w-12 h-12 text-gray-400 mx-auto mb-4" />
          <p className="text-gray-600 dark:text-gray-400">
            No patterns found matching your filters
          </p>
        </div>
      )}
    </div>
  );
}
