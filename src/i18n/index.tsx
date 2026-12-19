import { createContext, useContext, useMemo, type ReactNode } from "react";
import type { Language } from "../lib/api";
import en, { type MessageKey, type Messages } from "./en";
import de from "./de";
import fr from "./fr";

export type Locale = "en" | "de" | "fr";

const MESSAGES: Record<Locale, Messages> = { en, de, fr };

export const LOCALES: { id: Locale; label: string }[] = [
  { id: "en", label: "English" },
  { id: "de", label: "Deutsch" },
  { id: "fr", label: "Français" },
];

/** Resolves the "auto" setting against the system language. */
export function resolveLocale(language: Language, systemLanguage: string): Locale {
  if (language !== "auto") return language;
  const short = systemLanguage.slice(0, 2).toLowerCase();
  return short === "de" || short === "fr" ? short : "en";
}

export function translate(
  locale: Locale,
  key: MessageKey,
  params?: Record<string, string | number>,
): string {
  let text = MESSAGES[locale][key] ?? MESSAGES.en[key] ?? key;
  if (params) {
    for (const [name, value] of Object.entries(params)) {
      text = text.replace(`{${name}}`, String(value));
    }
  }
  return text;
}

interface I18n {
  locale: Locale;
  t: (key: MessageKey, params?: Record<string, string | number>) => string;
}

const I18nContext = createContext<I18n>({
  locale: "en",
  t: (key, params) => translate("en", key, params),
});

export function I18nProvider({ language, children }: { language: Language; children: ReactNode }) {
  const value = useMemo<I18n>(() => {
    const locale = resolveLocale(language, navigator.language);
    return { locale, t: (key, params) => translate(locale, key, params) };
  }, [language]);
  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18n {
  return useContext(I18nContext);
}
