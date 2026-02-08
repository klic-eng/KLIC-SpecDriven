import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { searchContext, museKeys } from '../api/muse';
import { ContextItemCard } from '../components/muse/ContextItemCard';
import { Search as SearchIcon, Filter, Clock } from 'lucide-react';

const LAYERS = [
  'file_structure', 'code_patterns', 'project_rules',
  'test_patterns', 'error_learnings', 'runtime_context'
];

export function MuseSearch() {
  const [query, setQuery] = useState('');
  const [selectedLayers, setSelectedLayers] = useState<string[]>([]);
  const [searched, setSearched] = useState(false);

  const { data: results, isLoading, refetch } = useQuery({
    queryKey: museKeys.context(query, { layers: selectedLayers, limit: 20 }),
    queryFn: () => searchContext(query, { layers: selectedLayers, limit: 20 }),
    enabled: searched && query.length > 0,
  });

  const handleSearch = () => {
    setSearched(true);
    refetch();
  };

  const toggleLayer = (layer: string) => {
    setSelectedLayers(prev =>
      prev.includes(layer)
        ? prev.filter(l => l !== layer)
        : [...prev, layer]
    );
  };

  return (
    <div className="space-y-6">
      {/* Header */}
      <div>
        <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
          Context Search
        </h1>
        <p className="text-gray-600 dark:text-gray-400 mt-1">
          Search through MUSE's 6-layer context model
        </p>
      </div>

      {/* Search Input */}
      <div className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow-sm border border-gray-200 dark:border-gray-700">
        <div className="flex gap-3">
          <div className="flex-1 relative">
            <SearchIcon className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-400" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && handleSearch()}
              placeholder="Search for patterns, rules, errors, memories..."
              className="w-full pl-10 pr-4 py-2 border border-gray-300 dark:border-gray-600 rounded-lg bg-white dark:bg-gray-700 text-gray-900 dark:text-gray-100"
            />
          </div>
          <button
            onClick={handleSearch}
            disabled={query.length === 0}
            className="px-6 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
          >
            Search
          </button>
        </div>

        {/* Layer Filters */}
        <div className="mt-4">
          <div className="flex items-center gap-2 mb-2">
            <Filter className="w-4 h-4 text-gray-500" />
            <span className="text-sm font-medium text-gray-900 dark:text-gray-100">
              Filter by Layers:
            </span>
          </div>
          <div className="flex flex-wrap gap-2">
            {LAYERS.map((layer) => (
              <button
                key={layer}
                onClick={() => toggleLayer(layer)}
                className={`px-3 py-1.5 rounded-lg text-sm transition-colors ${
                  selectedLayers.includes(layer)
                    ? 'bg-blue-600 text-white'
                    : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300'
                }`}
              >
                {layer.replace('_', ' ')}
              </button>
            ))}
          </div>
        </div>
      </div>

      {/* Results */}
      {searched && (
        <>
          {results && (
            <div className="flex items-center justify-between text-sm text-gray-600 dark:text-gray-400">
              <p>
                Found <span className="font-medium text-gray-900 dark:text-gray-100">{results.total_found}</span> results
                in <span className="font-medium text-gray-900 dark:text-gray-100">{results.search_time_ms}ms</span>
              </p>
              <div className="flex items-center gap-1">
                <Clock className="w-4 h-4" />
                <span>
                  Layers: {results.layers_queried.join(', ')}
                </span>
              </div>
            </div>
          )}

          {isLoading ? (
            <div className="flex justify-center py-8">
              <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
            </div>
          ) : (
            <div className="grid grid-cols-1 gap-4">
              {(results?.items || []).map((item) => (
                <ContextItemCard key={item.id} item={item} />
              ))}
            </div>
          )}

          {!isLoading && results?.items.length === 0 && (
            <div className="text-center py-12">
              <SearchIcon className="w-12 h-12 text-gray-400 mx-auto mb-4" />
              <p className="text-gray-600 dark:text-gray-400">
                No results found for "{query}"
              </p>
            </div>
          )}
        </>
      )}
    </div>
  );
}
