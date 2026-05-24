import { Globe2 } from "lucide-react";
import { useI18n } from "@/i18n/I18nProvider";

export function LanguageToggle() {
  const { language, setLanguage, t } = useI18n();
  const nextLanguage = language === "ko" ? "en" : "ko";
  const nextLabel = nextLanguage === "ko" ? "한국어" : "English";

  return (
    <button
      type="button"
      className="inline-flex h-8 min-w-14 items-center justify-center gap-1.5 rounded-md border px-2 text-xs font-semibold transition-colors hover:bg-white/5"
      aria-label={`${t("Language")}: ${nextLabel}`}
      title={`${t("Language")}: ${nextLabel}`}
      data-testid="language-toggle"
      onClick={() => setLanguage(nextLanguage)}
      style={{
        borderColor: "var(--border-default)",
        color: "var(--text-primary)",
      }}
    >
      <Globe2 className="h-3.5 w-3.5" style={{ color: "var(--text-muted)" }} />
      <span>{language === "ko" ? "KO" : "EN"}</span>
    </button>
  );
}
