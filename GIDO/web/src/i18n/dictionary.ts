import { en } from "./locales/en";
import { ko } from "./locales/ko";

export type Language = "en" | "ko";

export const SUPPORTED_LANGUAGES: readonly Language[] = ["en", "ko"];
export const DEFAULT_LANGUAGE: Language = "ko";
export const LANGUAGE_STORAGE_KEY = "gido-language";

export interface TranslationEntry {
  en: string;
  ko: string;
}

type TranslationKey = keyof typeof en;

const RESOURCES: Record<Language, Record<TranslationKey, string>> = { en, ko };

export const TRANSLATIONS: readonly TranslationEntry[] = Object.keys(en).map((key) => {
  const translationKey = key as TranslationKey;
  return {
    en: RESOURCES.en[translationKey],
    ko: RESOURCES.ko[translationKey],
  };
});

const normalize = (value: string) => value.replace(/\s+/g, " ").trim();

const exactMaps = SUPPORTED_LANGUAGES.reduce(
  (maps, language) => {
    maps[language] = new Map<string, string>();
    return maps;
  },
  {} as Record<Language, Map<string, string>>,
);

for (const entry of TRANSLATIONS) {
  for (const source of SUPPORTED_LANGUAGES) {
    for (const target of SUPPORTED_LANGUAGES) {
      const key = normalize(entry[source]);
      if (!exactMaps[target].has(key)) {
        exactMaps[target].set(key, entry[target]);
      }
    }
  }
}

const orderedEntries = [...TRANSLATIONS].sort(
  (a, b) => Math.max(b.en.length, b.ko.length) - Math.max(a.en.length, a.ko.length),
);

export function isLanguage(value: string | null | undefined): value is Language {
  return value === "en" || value === "ko";
}

export function translateText(value: string, language: Language): string {
  const normalized = normalize(value);
  if (!normalized) return value;

  const exact = exactMaps[language].get(normalized);
  if (exact) return preserveOuterWhitespace(value, exact);

  let translated = value;
  for (const entry of orderedEntries) {
    translated = replacePhrase(translated, entry.en, entry[language]);
    translated = replacePhrase(translated, entry.ko, entry[language]);
  }
  return translated;
}

function preserveOuterWhitespace(original: string, translated: string): string {
  const leading = original.match(/^\s*/)?.[0] ?? "";
  const trailing = original.match(/\s*$/)?.[0] ?? "";
  return `${leading}${translated}${trailing}`;
}

function replacePhrase(value: string, phrase: string, replacement: string): string {
  if (!phrase || phrase === replacement || !value.includes(phrase)) return value;
  if (/[가-힣]/.test(phrase) && !/[\s:()[\]{}.,!?/|_-]/.test(phrase)) return value;
  return value.replace(makePhraseRegex(phrase), replacement);
}

function makePhraseRegex(phrase: string): RegExp {
  const escaped = phrase.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const startsWithWord = /^[A-Za-z0-9]/.test(phrase);
  const endsWithWord = /[A-Za-z0-9]$/.test(phrase);
  const prefix = startsWithWord ? "(?<![A-Za-z0-9])" : "";
  const suffix = endsWithWord ? "(?![A-Za-z0-9])" : "";
  return new RegExp(`${prefix}${escaped}${suffix}`, "g");
}
