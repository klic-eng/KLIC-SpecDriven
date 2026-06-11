import { formatPercent } from "@/lib/number-format";

interface CircularProgressProps {
  value: number;
  max?: number;
  label: string;
  size?: number;
  strokeWidth?: number;
  color?: string;
  showValue?: boolean;
  subtitle?: string;
  valueLabel?: string;
}

function getColor(clampedValue: number): string {
  if (clampedValue > 66) return 'var(--status-success)';
  if (clampedValue > 33) return 'var(--status-warning)';
  return 'var(--status-danger)';
}

export function CircularProgress({
  value,
  max = 100,
  label,
  size = 120,
  strokeWidth = 8,
  color,
  showValue = true,
  subtitle,
  valueLabel,
}: CircularProgressProps) {
  const clamped = Math.min(Math.max(value, 0), max);
  const percent = (clamped / max) * 100;
  const percentLabel = valueLabel ?? formatPercent(percent);
  const radius = (size - strokeWidth) / 2;
  const circumference = 2 * Math.PI * radius;
  const offset = circumference - (percent / 100) * circumference;
  const strokeColor = color ?? getColor(percent);
  const center = size / 2;

  return (
    <div
      className="flex flex-col items-center gap-1"
      data-testid="circular-progress"
    >
      <svg
        width={size}
        height={size}
        viewBox={`0 0 ${size} ${size}`}
        role="img"
        aria-label={`${label} ${percentLabel}`}
      >
        <circle
          cx={center}
          cy={center}
          r={radius}
          fill="none"
          stroke="var(--border-subtle)"
          strokeWidth={strokeWidth}
          data-arc="track"
        />
        <circle
          cx={center}
          cy={center}
          r={radius}
          fill="none"
          stroke={strokeColor}
          strokeWidth={strokeWidth}
          strokeDasharray={circumference}
          strokeDashoffset={offset}
          strokeLinecap="round"
          transform={`rotate(-90 ${center} ${center})`}
          data-arc="progress"
          className="transition-all duration-500"
        />
        {showValue && (
          <text
            x={center}
            y={center}
            textAnchor="middle"
            dominantBaseline="central"
            className="text-sm font-bold"
            fill="var(--text-primary)"
          >
            {percentLabel}
          </text>
        )}
      </svg>
      <span
        className="text-xs font-medium"
        style={{ color: 'var(--text-secondary)' }}
      >
        {label}
      </span>
      {subtitle && (
        <span
          className="text-xs"
          style={{ color: 'var(--text-muted)' }}
        >
          {subtitle}
        </span>
      )}
    </div>
  );
}
