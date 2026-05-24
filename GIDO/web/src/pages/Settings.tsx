import { Globe2, Moon, Settings as SettingsIcon, Sun } from "lucide-react";
import type { ReactNode } from "react";
import { LanguageToggle } from "@/components/layout/LanguageToggle";
import { useI18n } from "@/i18n/I18nProvider";
import { useTheme } from "@/hooks/useTheme";

export default function SettingsPage() {
  const { language, setLanguage, t } = useI18n();
  const { theme, setTheme } = useTheme();

  return (
    <div data-testid="view-root" data-view="settings" className="h-full overflow-y-auto">
      <main className="mx-auto flex max-w-5xl flex-col gap-6 p-6">
        <header className="flex items-start justify-between gap-4">
          <div>
            <div className="flex items-center gap-2">
              <SettingsIcon className="h-5 w-5" style={{ color: "var(--brand-primary)" }} />
              <h1 className="text-2xl font-semibold" style={{ color: "var(--text-primary)" }}>
                {t("Settings")}
              </h1>
            </div>
            <p className="mt-1 text-sm" style={{ color: "var(--text-muted)" }}>
              {t("Configure language, theme, and workspace preferences.")}
            </p>
          </div>
        </header>

        <section className="grid grid-cols-1 gap-4 lg:grid-cols-2">
          <SettingPanel
            icon={<Globe2 className="h-5 w-5" />}
            title={t("Language")}
            description={t("Switch the interface between Korean and English.")}
          >
            <div className="flex items-center justify-between gap-4">
              <div>
                <p className="text-sm font-medium" style={{ color: "var(--text-primary)" }}>
                  {language === "ko" ? "한국어" : "English"}
                </p>
                <p className="text-xs" style={{ color: "var(--text-muted)" }}>
                  {t("Single toggle button")}
                </p>
              </div>
              <LanguageToggle />
            </div>
            <div className="mt-4 grid grid-cols-2 gap-2">
              {[
                { value: "ko", label: "한국어" },
                { value: "en", label: "English" },
              ].map((option) => {
                const active = language === option.value;
                return (
                  <button
                    key={option.value}
                    type="button"
                    className="rounded-md border px-3 py-2 text-sm transition-colors"
                    aria-pressed={active}
                    onClick={() => setLanguage(option.value as "ko" | "en")}
                    style={{
                      backgroundColor: active ? "var(--bg-elevated)" : "transparent",
                      borderColor: active ? "var(--brand-primary)" : "var(--border-default)",
                      color: active ? "var(--text-primary)" : "var(--text-secondary)",
                    }}
                  >
                    {option.label}
                  </button>
                );
              })}
            </div>
          </SettingPanel>

          <SettingPanel
            icon={theme === "dark" ? <Moon className="h-5 w-5" /> : <Sun className="h-5 w-5" />}
            title={t("Theme")}
            description={t("Choose dark mode or light mode for the dashboard.")}
          >
            <div className="grid grid-cols-2 gap-2">
              {[
                { value: "dark", label: t("Dark mode"), icon: Moon },
                { value: "light", label: t("Light mode"), icon: Sun },
              ].map((option) => {
                const Icon = option.icon;
                const active = theme === option.value;
                return (
                  <button
                    key={option.value}
                    type="button"
                    className="flex items-center justify-center gap-2 rounded-md border px-3 py-3 text-sm font-medium transition-colors"
                    aria-pressed={active}
                    onClick={() => setTheme(option.value as "dark" | "light")}
                    style={{
                      backgroundColor: active ? "var(--bg-elevated)" : "transparent",
                      borderColor: active ? "var(--brand-primary)" : "var(--border-default)",
                      color: active ? "var(--text-primary)" : "var(--text-secondary)",
                    }}
                  >
                    <Icon className="h-4 w-4" />
                    {option.label}
                  </button>
                );
              })}
            </div>
            <p className="mt-3 text-xs" style={{ color: "var(--text-muted)" }}>
              {t("The selected theme is saved on this device.")}
            </p>
          </SettingPanel>
        </section>

        <section
          className="rounded-lg border p-4"
          style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
        >
          <h2 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
            {t("Workspace")}
          </h2>
          <dl className="mt-4 grid grid-cols-1 gap-3 text-sm md:grid-cols-3">
            <SettingStat label={t("Environment")} value="GIDO dev" />
            <SettingStat label={t("Language")} value={language === "ko" ? "KO" : "EN"} />
            <SettingStat label={t("Theme")} value={theme === "dark" ? t("Dark mode") : t("Light mode")} />
          </dl>
        </section>
      </main>
    </div>
  );
}

function SettingPanel({
  icon,
  title,
  description,
  children,
}: {
  icon: ReactNode;
  title: string;
  description: string;
  children: ReactNode;
}) {
  return (
    <section
      className="rounded-lg border p-4"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <div className="mb-4 flex items-start gap-3">
        <div
          className="flex h-9 w-9 items-center justify-center rounded-md"
          style={{ backgroundColor: "var(--bg-elevated)", color: "var(--brand-primary)" }}
        >
          {icon}
        </div>
        <div>
          <h2 className="text-sm font-semibold" style={{ color: "var(--text-primary)" }}>
            {title}
          </h2>
          <p className="mt-1 text-xs" style={{ color: "var(--text-muted)" }}>
            {description}
          </p>
        </div>
      </div>
      {children}
    </section>
  );
}

function SettingStat({ label, value }: { label: string; value: string }) {
  return (
    <div
      className="rounded-md border p-3"
      style={{ backgroundColor: "var(--bg-inset)", borderColor: "var(--border-default)" }}
    >
      <dt className="text-xs" style={{ color: "var(--text-muted)" }}>
        {label}
      </dt>
      <dd className="mt-1 font-medium" style={{ color: "var(--text-primary)" }}>
        {value}
      </dd>
    </div>
  );
}
