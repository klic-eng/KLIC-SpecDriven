import { useState } from 'react';
import { Link } from 'react-router-dom';
import { Search as SearchIcon, FileText, Tag, Clock } from 'lucide-react';
import { Header } from '../components/layout/Header';
import { useSearch } from '../hooks/useSearch';
import clsx from 'clsx';

export function Search() {
  const [query, setQuery] = useState('');
  const { data, isLoading, error } = useSearch(query);

  return (
    <div className="h-full">
      <Header title="검색" />

      <div className="p-6 space-y-6">
        {/* 검색 입력 */}
        <div className="relative">
          <SearchIcon className="absolute left-4 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-400" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="스펙, 요구사항 검색..."
            className="w-full pl-12 pr-4 py-3 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-xl focus:outline-none focus:ring-2 focus:ring-blue-500 text-gray-900 dark:text-gray-100"
          />
        </div>

        {/* 검색 결과 */}
        {query.length === 0 ? (
          <div className="text-center py-16 text-gray-500 dark:text-gray-400">
            <SearchIcon className="w-12 h-12 mx-auto mb-4 opacity-50" />
            <p>검색어를 입력하세요</p>
          </div>
        ) : isLoading ? (
          <div className="flex items-center justify-center py-16">
            <div className="animate-spin rounded-full h-8 w-8 border-t-2 border-b-2 border-blue-500" />
          </div>
        ) : error ? (
          <div className="text-center py-16 text-red-500">
            검색 중 오류가 발생했습니다
          </div>
        ) : !data || data.results.length === 0 ? (
          <div className="text-center py-16 text-gray-500 dark:text-gray-400">
            <p>"{query}"에 대한 검색 결과가 없습니다</p>
          </div>
        ) : (
          <div className="space-y-4">
            <div className="flex items-center justify-between">
              <p className="text-sm text-gray-500 dark:text-gray-400">
                {data.total}개의 결과를 찾았습니다
              </p>
              <p className="text-sm text-gray-400">
                <Clock className="w-4 h-4 inline mr-1" />
                검색어: "{data.query}"
              </p>
            </div>

            <div className="bg-white dark:bg-gray-800 rounded-xl border border-gray-200 dark:border-gray-700 divide-y divide-gray-200 dark:divide-gray-700">
              {data.results.map((result, index) => (
                <div key={index} className="p-4 hover:bg-gray-50 dark:hover:bg-gray-700/50 transition-colors">
                  <div className="flex items-start gap-3">
                    <span className={clsx(
                      'flex items-center gap-1 px-2 py-1 rounded text-xs font-medium',
                      result.requirement_id
                        ? 'bg-purple-100 dark:bg-purple-900/30 text-purple-700 dark:text-purple-300'
                        : 'bg-blue-100 dark:bg-blue-900/30 text-blue-700 dark:text-blue-300'
                    )}>
                      {result.requirement_id ? <Tag className="w-4 h-4" /> : <FileText className="w-4 h-4" />}
                      {result.requirement_id ? '요구사항' : '스펙'}
                    </span>
                    <div className="flex-1 min-w-0">
                      <Link
                        to={`/specs/${result.spec_id}`}
                        className="font-medium text-blue-600 dark:text-blue-400 hover:underline"
                      >
                        {result.spec_title}
                      </Link>
                      <p className="text-sm text-gray-500 dark:text-gray-400 mt-1">
                        {result.spec_id}
                        {result.requirement_id && (
                          <span className="ml-2 text-purple-500">#{result.requirement_id}</span>
                        )}
                      </p>
                      {result.highlight && (
                        <p className="text-sm text-gray-600 dark:text-gray-300 mt-2 line-clamp-2 font-mono bg-gray-50 dark:bg-gray-700/50 p-2 rounded">
                          <span className="text-gray-400">L{result.line}:</span> {result.highlight}
                        </p>
                      )}
                      {result.content && !result.highlight && (
                        <p className="text-sm text-gray-600 dark:text-gray-300 mt-2 line-clamp-2">
                          {result.content}
                        </p>
                      )}
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
