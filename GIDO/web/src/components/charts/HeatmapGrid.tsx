import { formatPercent } from "@/lib/number-format";

interface HeatmapCell {
  row: string;
  col: string;
  value: number;
}

interface HeatmapGridProps {
  data: HeatmapCell[];
  title?: string;
}

function cellColor(value: number): string {
  if (value >= 0.8) return 'var(--status-success)';
  if (value >= 0.6) return 'var(--status-warning)';
  return 'var(--status-danger)';
}

function cellOpacity(value: number): number {
  return 0.3 + value * 0.7;
}

export function HeatmapGrid({ data, title }: HeatmapGridProps) {
  const rows = [...new Set(data.map((d) => d.row))];
  const cols = [...new Set(data.map((d) => d.col))];
  const lookup = new Map<string, HeatmapCell>(data.map((d) => [`${d.row}:${d.col}`, d]));

  return (
    <div
      data-testid="heatmap-grid"
      className="rounded-lg border p-4"
      style={{
        backgroundColor: 'var(--bg-surface)',
        borderColor: 'var(--border-default)',
      }}
    >
      {title && (
        <h3
          className="text-sm font-semibold mb-3"
          style={{ color: 'var(--text-primary)' }}
        >
          {title}
        </h3>
      )}
      <div
        className="overflow-x-auto"
        style={{
          display: 'grid',
          gridTemplateColumns: `minmax(80px, auto) repeat(${cols.length}, minmax(60px, 1fr))`,
          gap: '2px',
        }}
      >
        {/* Header row */}
        <div />
        {cols.map((col) => (
          <div
            key={col}
            className="text-xs font-medium text-center py-1"
            style={{ color: 'var(--text-muted)' }}
          >
            {col}
          </div>
        ))}

        {/* Data rows */}
        {rows.map((row) => (
          <HeatmapRow key={row} row={row} cols={cols} lookup={lookup} />
        ))}
      </div>
    </div>
  );
}

function HeatmapRow({
  row,
  cols,
  lookup,
}: {
  row: string;
  cols: string[];
  lookup: Map<string, HeatmapCell>;
}) {
  return (
    <>
      <div
        className="text-xs font-medium flex items-center pr-2"
        style={{ color: 'var(--text-secondary)' }}
      >
        {row}
      </div>
      {cols.map((col) => {
        const cell = lookup.get(`${row}:${col}`);
        const value = cell?.value ?? 0;
        return (
          <div
            key={`${row}-${col}`}
            data-heatmap-cell={`${row}-${col}`}
            className="text-xs font-mono text-center py-2 rounded-sm"
            style={{
              backgroundColor: cellColor(value),
              opacity: cellOpacity(value),
              color: 'var(--bg-base)',
            }}
          >
            {cell ? formatPercent(value * 100) : '—'}
          </div>
        );
      })}
    </>
  );
}
