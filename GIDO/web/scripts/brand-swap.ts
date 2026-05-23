/**
 * Brand Swap — Reference 레이어 브랜드 교체 PoC
 *
 * fulfills: G-DAR-TOKEN-005
 * 단일 BrandProfile 교체로 전체 색상 토큰이 전환됨을 보장.
 * 실제 운영에서는 2-reference.css 파일만 교체하면 됨.
 */

export interface BrandProfile {
  name: string;
  primary: string;
  primaryStrong: string;
  accent: string;
  accentStrong: string;
  danger: string;
  dangerStrong: string;
  warning: string;
  warningStrong: string;
  neutral50: string;
  neutral200: string;
  neutral400: string;
  neutral500: string;
  neutral600: string;
  neutral700: string;
  neutral800: string;
  neutral900: string;
  neutral950: string;
}

export const BRAND_PROFILES: Record<string, BrandProfile> = {
  default: {
    name: "default",
    primary: "#3b82f6",
    primaryStrong: "#2563eb",
    accent: "#10b981",
    accentStrong: "#059669",
    danger: "#ef4444",
    dangerStrong: "#dc2626",
    warning: "#f59e0b",
    warningStrong: "#d97706",
    neutral50: "#f8fafc",
    neutral200: "#e2e8f0",
    neutral400: "#94a3b8",
    neutral500: "#64748b",
    neutral600: "#475569",
    neutral700: "#334155",
    neutral800: "#1e293b",
    neutral900: "#0f172a",
    neutral950: "#020617",
  },
};

export function resolveBrandTokens(profile: BrandProfile): Record<string, string> {
  return {
    "--brand-primary": profile.primary,
    "--brand-primary-strong": profile.primaryStrong,
    "--brand-accent": profile.accent,
    "--brand-accent-strong": profile.accentStrong,
    "--brand-danger": profile.danger,
    "--brand-danger-strong": profile.dangerStrong,
    "--brand-warning": profile.warning,
    "--brand-warning-strong": profile.warningStrong,
    "--brand-neutral-50": profile.neutral50,
    "--brand-neutral-200": profile.neutral200,
    "--brand-neutral-400": profile.neutral400,
    "--brand-neutral-500": profile.neutral500,
    "--brand-neutral-600": profile.neutral600,
    "--brand-neutral-700": profile.neutral700,
    "--brand-neutral-800": profile.neutral800,
    "--brand-neutral-900": profile.neutral900,
    "--brand-neutral-950": profile.neutral950,
  };
}

export function generateReferenceCSS(profile: BrandProfile): string {
  const tokens = resolveBrandTokens(profile);
  const vars = Object.entries(tokens)
    .map(([k, v]) => `  ${k}: ${v};`)
    .join("\n");
  return `/**\n * Layer 2 — Reference Tokens (${profile.name} brand)\n * G-DAR-TOKEN-005\n */\n:root {\n${vars}\n}\n`;
}
