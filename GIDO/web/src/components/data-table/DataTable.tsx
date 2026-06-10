import { useEffect, useState, useMemo, type ReactNode } from 'react';
import { Settings } from 'lucide-react';
import {
  Table,
  TableHeader,
  TableBody,
  TableRow,
  TableHead,
  TableCell,
} from '@/components/ui/table';
import { cn } from '@/lib/utils';

export interface Column<T> {
  key: keyof T & string;
  label: string;
  sortable?: boolean;
  render?: (value: T[keyof T], row: T) => ReactNode;
}

type SortDir = 'asc' | 'desc' | null;

interface DataTableProps<T> {
  columns: Column<T>[];
  data: T[];
  searchable?: boolean;
  pageSize?: number;
  onRowClick?: (row: T) => void;
  emptyMessage?: string;
  columnVisibilityStorageKey?: string;
}

const COLUMN_VISIBILITY_STORAGE_PREFIX = 'gido:data-table:column-visibility';
const COLUMN_KEY_SEPARATOR = '\u001f';

interface StoredColumnVisibility {
  columns: string[];
  visible: string[];
}

function buildColumnVisibilityStorageKey(explicitKey: string | undefined, columnKeySignature: string) {
  if (explicitKey) return `${COLUMN_VISIBILITY_STORAGE_PREFIX}:${explicitKey}`;
  if (typeof window === 'undefined') {
    return `${COLUMN_VISIBILITY_STORAGE_PREFIX}:default:${columnKeySignature}`;
  }

  const [menu = 'root'] = window.location.pathname.split('/').filter(Boolean);
  const params = new URLSearchParams(window.location.search);
  const tab = params.get('tab');
  const scope = tab ? `${menu}:${tab}` : menu;
  return `${COLUMN_VISIBILITY_STORAGE_PREFIX}:${scope}:${columnKeySignature}`;
}

function defaultVisibleColumnKeys(columnKeys: string[]) {
  return new Set(columnKeys);
}

function parseStoredColumnVisibility(value: unknown): StoredColumnVisibility | null {
  if (!value || typeof value !== 'object') return null;
  const candidate = value as Partial<StoredColumnVisibility>;
  if (!Array.isArray(candidate.columns) || !Array.isArray(candidate.visible)) return null;
  if (!candidate.columns.every((key) => typeof key === 'string')) return null;
  if (!candidate.visible.every((key) => typeof key === 'string')) return null;
  return { columns: candidate.columns, visible: candidate.visible };
}

function readVisibleColumnKeys(storageKey: string, columnKeys: string[]) {
  if (typeof window === 'undefined') return defaultVisibleColumnKeys(columnKeys);

  try {
    const raw = window.localStorage.getItem(storageKey);
    if (!raw) return defaultVisibleColumnKeys(columnKeys);

    const parsed = parseStoredColumnVisibility(JSON.parse(raw));
    if (!parsed) return defaultVisibleColumnKeys(columnKeys);

    const allowedKeys = new Set(columnKeys);
    const storedColumns = new Set(parsed.columns);
    const storedVisible = new Set(parsed.visible);
    const next = new Set<string>();

    columnKeys.forEach((key) => {
      if (storedVisible.has(key) || !storedColumns.has(key)) {
        next.add(key);
      }
    });
    if (next.size === 0 && columnKeys[0]) next.add(columnKeys[0]);
    return new Set([...next].filter((key) => allowedKeys.has(key)));
  } catch {
    return defaultVisibleColumnKeys(columnKeys);
  }
}

function writeVisibleColumnKeys(storageKey: string, columnKeys: string[], visibleColumnKeys: Set<string>) {
  if (typeof window === 'undefined') return;

  try {
    const payload: StoredColumnVisibility = {
      columns: columnKeys,
      visible: columnKeys.filter((key) => visibleColumnKeys.has(key)),
    };
    window.localStorage.setItem(storageKey, JSON.stringify(payload));
  } catch {
    // Storage can be unavailable or full; the table should still work without persistence.
  }
}

export function DataTable<T extends Record<string, unknown>>({
  columns,
  data,
  searchable = false,
  pageSize = 10,
  onRowClick,
  emptyMessage = 'No data available',
  columnVisibilityStorageKey,
}: DataTableProps<T>) {
  const columnKeys = useMemo(() => columns.map((col) => col.key), [columns]);
  const columnKeySignature = columnKeys.join(COLUMN_KEY_SEPARATOR);
  const storageKey = buildColumnVisibilityStorageKey(columnVisibilityStorageKey, columnKeySignature);
  const currentVisibilityScope = `${storageKey}:${columnKeySignature}`;
  const [search, setSearch] = useState('');
  const [sortKey, setSortKey] = useState<string | null>(null);
  const [sortDir, setSortDir] = useState<SortDir>(null);
  const [page, setPage] = useState(0);
  const [columnMenuOpen, setColumnMenuOpen] = useState(false);
  const [visibleColumnKeys, setVisibleColumnKeys] = useState<Set<string>>(
    () => readVisibleColumnKeys(storageKey, columnKeys),
  );
  const [visibilityScope, setVisibilityScope] = useState(currentVisibilityScope);

  useEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect
    setVisibleColumnKeys(readVisibleColumnKeys(storageKey, columnKeys));
    setVisibilityScope(currentVisibilityScope);
    setColumnMenuOpen(false);
  }, [columnKeySignature, columnKeys, currentVisibilityScope, storageKey]);

  useEffect(() => {
    if (visibilityScope !== currentVisibilityScope) return;
    writeVisibleColumnKeys(storageKey, columnKeys, visibleColumnKeys);
  }, [columnKeySignature, columnKeys, currentVisibilityScope, storageKey, visibilityScope, visibleColumnKeys]);

  useEffect(() => {
    if (sortKey && !visibleColumnKeys.has(sortKey)) {
      // eslint-disable-next-line react-hooks/set-state-in-effect
      setSortKey(null);
      setSortDir(null);
    }
  }, [sortKey, visibleColumnKeys]);

  const visibleColumns = useMemo(
    () => columns.filter((col) => visibleColumnKeys.has(col.key)),
    [columns, visibleColumnKeys],
  );

  function toggleColumn(key: string) {
    setVisibleColumnKeys((current) => {
      const next = new Set(current);
      if (next.has(key)) {
        if (next.size === 1) return next;
        next.delete(key);
      } else {
        next.add(key);
      }
      return next;
    });
  }

  const filtered = useMemo(() => {
    if (!search) return data;
    const lower = search.toLowerCase();
    return data.filter((row) =>
      columns.some((col) => {
        const val = row[col.key];
        return val != null && String(val).toLowerCase().includes(lower);
      })
    );
  }, [data, search, columns]);

  const sorted = useMemo(() => {
    if (!sortKey || !sortDir) return filtered;
    return [...filtered].sort((a, b) => {
      const av = a[sortKey];
      const bv = b[sortKey];
      if (av == null && bv == null) return 0;
      if (av == null) return 1;
      if (bv == null) return -1;
      const cmp = av < bv ? -1 : av > bv ? 1 : 0;
      return sortDir === 'asc' ? cmp : -cmp;
    });
  }, [filtered, sortKey, sortDir]);

  const totalPages = Math.max(1, Math.ceil(sorted.length / pageSize));
  const paged = sorted.slice(page * pageSize, (page + 1) * pageSize);

  function handleSort(key: string) {
    if (sortKey === key) {
      setSortDir((prev) => (prev === 'asc' ? 'desc' : prev === 'desc' ? null : 'asc'));
      if (sortDir === 'desc') setSortKey(null);
    } else {
      setSortKey(key);
      setSortDir('asc');
    }
    setPage(0);
  }

  return (
    <div data-testid="data-table" className="space-y-3">
      <div className="flex items-center justify-between gap-3">
        {searchable ? (
          <input
            type="text"
            placeholder="Search..."
            value={search}
            onChange={(e) => {
              setSearch(e.target.value);
              setPage(0);
            }}
            className="w-full max-w-sm px-3 py-2 text-sm rounded-md border"
            style={{
              backgroundColor: 'var(--bg-surface)',
              borderColor: 'var(--border-default)',
              color: 'var(--text-primary)',
            }}
          />
        ) : (
          <div />
        )}

        <div className="relative">
          <button
            type="button"
            aria-label="컬럼 설정"
            title="컬럼 설정"
            data-testid="column-settings-button"
            onClick={() => setColumnMenuOpen((open) => !open)}
            className="inline-flex h-9 w-9 items-center justify-center rounded-md border"
            style={{ borderColor: 'var(--border-default)', color: 'var(--text-primary)' }}
          >
            <Settings className="h-4 w-4" />
          </button>

          {columnMenuOpen && (
            <div
              data-testid="column-visibility-menu"
              className="absolute right-0 z-20 mt-2 w-56 rounded-lg border p-3 shadow-lg"
              style={{
                backgroundColor: 'var(--bg-elevated)',
                borderColor: 'var(--border-default)',
                color: 'var(--text-primary)',
              }}
            >
              <div className="mb-2 text-xs font-semibold" style={{ color: 'var(--text-muted)' }}>
                표시할 컬럼
              </div>
              <div className="space-y-2">
                {columns.map((col) => {
                  const checked = visibleColumnKeys.has(col.key);
                  return (
                    <label key={col.key} className="flex items-center gap-2 text-xs">
                      <input
                        type="checkbox"
                        checked={checked}
                        disabled={checked && visibleColumnKeys.size === 1}
                        onChange={() => toggleColumn(col.key)}
                      />
                      <span className="truncate">{col.label}</span>
                    </label>
                  );
                })}
              </div>
            </div>
          )}
        </div>
      </div>

      {paged.length === 0 ? (
        <div
          className="text-center py-8 text-sm"
          style={{ color: 'var(--text-muted)' }}
        >
          {emptyMessage}
        </div>
      ) : (
        <Table>
          <TableHeader>
            <TableRow>
              {visibleColumns.map((col) => (
                <TableHead
                  key={col.key}
                  className={cn(col.sortable && 'cursor-pointer select-none')}
                  onClick={col.sortable ? () => handleSort(col.key) : undefined}
                >
                  {col.label}
                  {sortKey === col.key && sortDir && (
                    <span className="ml-1">{sortDir === 'asc' ? '↑' : '↓'}</span>
                  )}
                </TableHead>
              ))}
            </TableRow>
          </TableHeader>
          <TableBody>
            {paged.map((row, i) => (
              <TableRow
                key={i}
                className={cn(onRowClick && 'cursor-pointer')}
                onClick={onRowClick ? () => onRowClick(row) : undefined}
                onKeyDown={
                  onRowClick
                    ? (event) => {
                        if (event.key === 'Enter' || event.key === ' ') {
                          event.preventDefault();
                          onRowClick(row);
                        }
                      }
                    : undefined
                }
                role={onRowClick ? 'button' : undefined}
                tabIndex={onRowClick ? 0 : undefined}
              >
                {visibleColumns.map((col) => (
                  <TableCell key={col.key}>
                    {col.render
                      ? col.render(row[col.key], row)
                      : String(row[col.key] ?? '')}
                  </TableCell>
                ))}
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}

      {totalPages > 1 && (
        <div className="flex items-center justify-between text-xs" style={{ color: 'var(--text-muted)' }}>
          <span>
            {page * pageSize + 1}–{Math.min((page + 1) * pageSize, sorted.length)} of{' '}
            {sorted.length}
          </span>
          <div className="flex gap-1">
            <button
              disabled={page === 0}
              onClick={() => setPage((p) => p - 1)}
              className="px-2 py-1 rounded border disabled:opacity-30"
              style={{ borderColor: 'var(--border-default)' }}
            >
              Prev
            </button>
            <button
              className="px-2 py-1 rounded"
              style={{ color: 'var(--text-primary)' }}
            >
              {page + 1}
            </button>
            <button
              disabled={page >= totalPages - 1}
              onClick={() => setPage((p) => p + 1)}
              className="px-2 py-1 rounded border disabled:opacity-30"
              style={{ borderColor: 'var(--border-default)' }}
            >
              Next
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
