import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import {
  DEFAULT_LANGUAGE,
  LANGUAGE_STORAGE_KEY,
  type Language,
  isLanguage,
  translateText,
} from "./dictionary";

interface I18nContextValue {
  language: Language;
  setLanguage: (language: Language) => void;
  t: (value: string) => string;
}

const I18nContext = createContext<I18nContextValue>({
  language: DEFAULT_LANGUAGE,
  setLanguage: () => {},
  t: (value) => translateText(value, DEFAULT_LANGUAGE),
});

export function I18nProvider({ children }: { children: ReactNode }) {
  const [language, setLanguageState] = useState<Language>(() => readInitialLanguage());

  const setLanguage = useCallback((nextLanguage: Language) => {
    setLanguageState(nextLanguage);
    try {
      localStorage.setItem(LANGUAGE_STORAGE_KEY, nextLanguage);
    } catch {
      // localStorage can be unavailable in restricted browsers.
    }
  }, []);

  const t = useCallback((value: string) => translateText(value, language), [language]);

  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);

  useEffect(() => {
    if (import.meta.env.MODE === "test") return;
    translateElementTree(document.body, language);

    const observer = new MutationObserver((records) => {
      for (const record of records) {
        if (record.type === "characterData") {
          translateTextNode(record.target, language);
          continue;
        }

        record.addedNodes.forEach((node) => {
          if (node.nodeType === Node.TEXT_NODE) {
            translateTextNode(node, language);
          } else if (node.nodeType === Node.ELEMENT_NODE) {
            translateElementTree(node as Element, language);
          }
        });
        if (record.type === "attributes" && record.target.nodeType === Node.ELEMENT_NODE) {
          translateElementAttributes(record.target as Element, language);
        }
      }
    });

    observer.observe(document.body, {
      attributeFilter: ["aria-label", "title", "placeholder"],
      attributes: true,
      childList: true,
      subtree: true,
      characterData: true,
    });

    return () => observer.disconnect();
  }, [language]);

  const value = useMemo(
    () => ({ language, setLanguage, t }),
    [language, setLanguage, t],
  );

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

// eslint-disable-next-line react-refresh/only-export-components
export function useI18n() {
  return useContext(I18nContext);
}

// eslint-disable-next-line react-refresh/only-export-components
export function translateElementTree(root: Element, language: Language) {
  if (shouldSkipElement(root)) return;

  translateElementAttributes(root, language);

  const walker = document.createTreeWalker(
    root,
    NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT,
    {
      acceptNode(node) {
        if (node.nodeType === Node.ELEMENT_NODE && shouldSkipElement(node as Element)) {
          return NodeFilter.FILTER_REJECT;
        }
        return NodeFilter.FILTER_ACCEPT;
      },
    },
  );

  let current = walker.nextNode();
  while (current) {
    if (current.nodeType === Node.TEXT_NODE) {
      translateTextNode(current, language);
    } else if (current.nodeType === Node.ELEMENT_NODE) {
      translateElementAttributes(current as Element, language);
    }
    current = walker.nextNode();
  }
}

function translateTextNode(node: Node, language: Language) {
  const parent = node.parentElement;
  if (!parent || shouldSkipElement(parent)) return;

  const nextValue = translateText(node.nodeValue ?? "", language);
  if (nextValue !== node.nodeValue) node.nodeValue = nextValue;
}

function translateElementAttributes(element: Element, language: Language) {
  ["aria-label", "title", "placeholder"].forEach((attribute) => {
    const value = element.getAttribute(attribute);
    if (!value) return;
    const nextValue = translateText(value, language);
    if (nextValue !== value) element.setAttribute(attribute, nextValue);
  });
}

function shouldSkipElement(element: Element): boolean {
  const tagName = element.tagName.toLowerCase();
  if (["code", "pre", "script", "style", "textarea"].includes(tagName)) return true;
  if (element.closest("[data-i18n-skip]")) return true;
  if (element.closest(".markdown-body, .prose, [data-testid='mermaid']")) return true;
  return false;
}

function readInitialLanguage(): Language {
  try {
    const stored = localStorage.getItem(LANGUAGE_STORAGE_KEY);
    if (isLanguage(stored)) return stored;
  } catch {
    // Ignore storage failures and fall back to Korean.
  }
  return DEFAULT_LANGUAGE;
}
