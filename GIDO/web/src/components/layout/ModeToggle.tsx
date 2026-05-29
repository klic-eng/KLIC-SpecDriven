import { useGidoMode, type GidoMode } from "@/hooks/useGidoMode";
import { useI18n } from "@/i18n/I18nProvider";
import { Monitor, Code } from "lucide-react";

/**
 * ModeToggle — Operator/Developer 헤더 토글
 *
 * fulfills: G-UIR-MODE-001 (헤더 모드 토글), G-UIR-MODE-005 (localStorage)
 * --header-* 토큰 (4-component.css) 사용.
 */

const OPTIONS: { value: GidoMode; label: string; icon: typeof Monitor }[] = [
  { value: "operator", label: "Operator", icon: Monitor },
  { value: "developer", label: "Developer", icon: Code },
];

export function ModeToggle() {
  const { mode, setMode } = useGidoMode();
  const { t } = useI18n();

  return (
    <div
      className="inline-flex items-center gap-1 rounded-lg p-1"
      style={{ backgroundColor: "var(--bg-elevated)" }}
      role="radiogroup"
      aria-label={t("View mode")}
    >
      {OPTIONS.map(({ value, label, icon: Icon }) => {
        const isActive = mode === value;
        return (
          <button
            key={value}
            data-testid={`mode-${value}`}
            data-active={isActive}
            role="radio"
            aria-checked={isActive}
            onClick={() => setMode(value)}
            className="flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium transition-colors"
            style={{
              backgroundColor: isActive ? "var(--sidebar-bg-active)" : "transparent",
              color: isActive
                ? "var(--sidebar-fg-active)"
                : "var(--text-secondary)",
            }}
          >
            <Icon className="w-3.5 h-3.5" />
            {t(label)}
          </button>
        );
      })}
    </div>
  );
}
