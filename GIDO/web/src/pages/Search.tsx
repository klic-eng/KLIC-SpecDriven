import { useState } from 'react';
import { Link } from 'react-router-dom';
import { Search as SearchIcon, FileText, Tag, Hash } from 'lucide-react';
import { Header } from '../components/layout/Header';
import { useSearch } from '../hooks/useSearch';

export function Search() {
  const [query, setQuery] = useState('');
  const { data, isLoading, error } = useSearch(query);

  return (
    <div className="h-full">
      <Header title="검색" />

      <div className="p-6 space-y-6">
        <div className="relative">
          <SearchIcon className="absolute left-4 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-400" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="요구사항 ID(G-SFR-AUTH-001), 키워드, 티어(MVP)..."
            className="w-full pl-12 pr-4 py-3 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-xl focus:outline-none focus:ring-2 focus:ring-blue-500 text-gray-900 dark:text-gray-100"
          />
        </div>

        {query.length === 0 ? (
          <div className="text-center py-16 text-gray-500 dark:text-gray-400">
            <SearchIcon className="w-12 h-12 mx-auto mb-4 opacity-50" />
            <p>검색어를 입력하세요</p>
            <p className="text-xs mt-2 text-gray-400">요구사항 ID, EARS 키워드(WHEN, MUST, SHALL), 티어, 스펙명 등</p>
          </div>
        ) : isLoading ? (
          <div className="flex items-center justify-center py-16">
            <div className="animate-spin rounded-full h-8 w-8 border-t-2 border-b-2 border-blue-500" />
          </div>
        ) : error ? (
          <div className="text-center py-16 text-red-500">검색 중 오류가 발생했습니다</div>
        ) : !data || data.results.length === 0 ? (
          <div className="text-center py-16 text-gray-500 dark:text-gray-400">
            <p>"{query}"에 대한 검색 결과가 없습니다</p>
          </div>
        ) : (
          <div className="space-y-4">
            <p className="text-sm text-gray-500 dark:text-gray-400">
              {data.total}개의 결과
            </p>

            <div className="space-y-3">
              {data.results.map((result, index) => (
                <Link
                  key={index}
                  to={`/specs/${result.spec_id}#${result.requirement_id || `L${result.line}`}`}
                  className="block p-4 bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-xl hover:border-blue-400 dark:hover:border-blue-500 transition-colors"
                >
                  <div className="flex items-center gap-2 mb-2">
                    <span className={`inline-flex items-center gap-1 px-2 py-0.5 rounded text-xs font-medium ${
                      result.requirement_id
                        ? 'bg-blue-100 text-blue-700 dark:bg-blue-900/30 dark:text-blue-300'
                        : 'bg-gray-100 text-gray-600 dark:bg-gray-700 dark:text-gray-300'
                    }`}>
                      {result.requirement_id ? <Tag className="w-3 h-3" /> : <FileText className="w-3 h-3" />}
                      {result.requirement_id || '스펙'}
                    </span>
                    <span className="text-sm font-medium text-gray-900 dark:text-gray-100">
                      {result.spec_title}
                    </span>
                  </div>
                  {result.highlight && (
                    <p className="text-sm text-gray-600 dark:text-gray-300 line-clamp-2">
                      <span className="text-gray-400 mr-1">
                        <Hash className="w-3 h-3 inline" />L{result.line}:
                      </span>
                      {result.highlight}
                    </p>
                  )}
                </Link>
              ))}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
