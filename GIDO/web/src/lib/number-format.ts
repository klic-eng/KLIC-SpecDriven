export function formatDecimal(value: number | string | null | undefined, digits = 1): string {
  const parsed = typeof value === "number" ? value : Number(value);
  return Number.isFinite(parsed) ? parsed.toFixed(digits) : (0).toFixed(digits);
}

export function formatPercent(value: number | string | null | undefined, digits = 1): string {
  return `${formatDecimal(value, digits)}%`;
}

export function formatScore(value: number | string | null | undefined, suffix = "점", digits = 1): string {
  return `${formatDecimal(value, digits)}${suffix}`;
}

export function formatUnit(value: number | string | null | undefined, unit: string, digits = 1): string {
  return `${formatDecimal(value, digits)}${unit}`;
}

export function formatSignedDecimal(value: number | string | null | undefined, digits = 1): string {
  const parsed = typeof value === "number" ? value : Number(value);
  if (!Number.isFinite(parsed)) return formatDecimal(0, digits);
  return `${parsed > 0 ? "+" : ""}${parsed.toFixed(digits)}`;
}
