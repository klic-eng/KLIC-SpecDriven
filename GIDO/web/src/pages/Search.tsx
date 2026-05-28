import { type CSSProperties } from 'react';
import { Link, useSearchParams } from 'react-router-dom';
import { Search as SearchIcon, FileText, Tag, Hash } from 'lucide-react';
import { useSearch } from '../hooks/useSearch';

export function Search() {
  const [searchParams, setSearchParams] = useSearchParams();
  const query = searchParams.get('q') ?? '';
  const trimmedQuery = query.trim();
  const { data, isLoading, error } = useSearch(trimmedQuery);

  const handleQueryChange = (value: string) => {
    const next = new URLSearchParams(searchParams);
    if (value.trim()) {
      next.set('q', value);
    } else {
      next.delete('q');
    }
    setSearchParams(next, { replace: true });
  };

  return (
    <div data-testid="view-root" data-view="search" className="h-full overflow-y-auto p-6 space-y-6">
      <div>
        <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
          검색
        </h1>
        <p className="mt-1 text-sm" style={{ color: "var(--text-muted)" }}>
          스펙, 요구사항, 키워드, 파일을 한 번에 검색합니다.
        </p>
      </div>

      <div className="space-y-6">
        <div className="relative">
          <SearchIcon
            className="absolute left-4 top-1/2 h-5 w-5 -translate-y-1/2"
            style={{ color: "var(--text-muted)" }}
          />
          <input
            type="search"
            value={query}
            onChange={(e) => handleQueryChange(e.target.value)}
            aria-label="검색어"
            placeholder="요구사항 ID(G-SFR-AUTH-001), 키워드, 티어(MVP)..."
            className="w-full rounded-md border py-3 pl-12 pr-4 text-sm outline-none focus:ring-2"
            style={{
              backgroundColor: "var(--input-bg)",
              borderColor: "var(--input-border)",
              color: "var(--input-fg)",
              '--tw-ring-color': "var(--ring-focus)",
            } as CSSProperties}
          />
        </div>

        {trimmedQuery.length === 0 ? (
          <div className="text-center py-16" style={{ color: "var(--text-muted)" }}>
            <SearchIcon className="w-12 h-12 mx-auto mb-4 opacity-50" />
            <p>검색어를 입력하세요</p>
            <p className="text-xs mt-2">요구사항 ID, EARS 키워드(WHEN, MUST, SHALL), 티어, 스펙명 등</p>
          </div>
        ) : isLoading ? (
          <div className="flex items-center justify-center py-16">
            <div className="animate-spin rounded-full h-8 w-8 border-t-2 border-b-2 border-blue-500" />
          </div>
        ) : error ? (
          <div className="text-center py-16 text-red-500">검색 중 오류가 발생했습니다</div>
        ) : !data || data.results.length === 0 ? (
          <div className="text-center py-16" style={{ color: "var(--text-muted)" }}>
            <p>"{trimmedQuery}"에 대한 검색 결과가 없습니다</p>
          </div>
        ) : (
          <div className="space-y-4">
            <p className="text-sm" style={{ color: "var(--text-muted)" }}>
              {data.total}개의 결과
            </p>

            <div className="space-y-3">
              {data.results.map((result, index) => (
                <Link
                  key={index}
                  to={`/specs/${result.spec_id}#${result.requirement_id || `L${result.line}`}`}
                  className="block rounded-md border p-4 transition-colors"
                  style={{ backgroundColor: "var(--card-bg)", borderColor: "var(--card-border)" }}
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
                    <span className="text-sm font-medium" style={{ color: "var(--text-primary)" }}>
                      {result.spec_title}
                    </span>
                  </div>
                  {result.highlight && (
                    <p className="text-sm line-clamp-2" style={{ color: "var(--text-secondary)" }}>
                      <span className="mr-1" style={{ color: "var(--text-muted)" }}>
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
