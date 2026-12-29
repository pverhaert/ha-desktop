import { createContext, createElement, useContext, useMemo, type ReactNode } from "react";
import da from "./locales/da.json";
import de from "./locales/de.json";
import en from "./locales/en.json";
import es from "./locales/es.json";
import fr from "./locales/fr.json";
import it from "./locales/it.json";
import nl from "./locales/nl.json";
import pl from "./locales/pl.json";
import pt from "./locales/pt.json";
import sv from "./locales/sv.json";

export type TranslationTree = typeof en;

export interface LocaleDefinition {
  code: string;
  nativeName: string;
  translations: TranslationTree;
}

export const DEFAULT_LOCALE = "en";

export const SUPPORTED_LOCALES: readonly LocaleDefinition[] = [
  { code: "en", nativeName: "English", translations: en },
  { code: "nl", nativeName: "Nederlands", translations: nl },
  { code: "fr", nativeName: "Francais", translations: fr },
  { code: "de", nativeName: "Deutsch", translations: de },
  { code: "es", nativeName: "Espanol", translations: es },
  { code: "it", nativeName: "Italiano", translations: it },
  { code: "pt", nativeName: "Portugues", translations: pt },
  { code: "pl", nativeName: "Polski", translations: pl },
  { code: "sv", nativeName: "Svenska", translations: sv },
  { code: "da", nativeName: "Dansk", translations: da },
];

const LOCALE_MAP = new Map<string, LocaleDefinition>(
  SUPPORTED_LOCALES.map((locale) => [locale.code, locale]),
);

export function resolveLocale(requested?: string | null): string {
  if (!requested) {
    return DEFAULT_LOCALE;
  }

  const normalized = requested.trim().toLowerCase();
  if (LOCALE_MAP.has(normalized)) {
    return normalized;
  }

  const baseCode = normalized.split(/[-_]/)[0];
  if (baseCode && LOCALE_MAP.has(baseCode)) {
    return baseCode;
  }

  return DEFAULT_LOCALE;
}

export function detectSystemLocale(): string {
  if (typeof navigator === "undefined") {
    return DEFAULT_LOCALE;
  }

  const candidates =
    Array.isArray(navigator.languages) && navigator.languages.length > 0
      ? navigator.languages
      : [navigator.language];

  for (const candidate of candidates) {
    const resolved = resolveLocale(candidate);
    if (candidate && candidate.toLowerCase().startsWith(resolved)) {
      return resolved;
    }
  }

  return DEFAULT_LOCALE;
}

function getNestedValue(source: unknown, key: string): string | undefined {
  const segments = key.split(".");
  let current: unknown = source;

  for (const segment of segments) {
    if (typeof current !== "object" || current === null || !(segment in current)) {
      return undefined;
    }
    current = (current as Record<string, unknown>)[segment];
  }

  return typeof current === "string" ? current : undefined;
}

export function translate(
  localeCode: string,
  key: string,
  params?: Record<string, string | number>,
): string {
  const resolved = resolveLocale(localeCode);
  const localeDef = LOCALE_MAP.get(resolved) ?? LOCALE_MAP.get(DEFAULT_LOCALE)!;
  const fallbackDef = LOCALE_MAP.get(DEFAULT_LOCALE)!;

  const template =
    getNestedValue(localeDef.translations, key) ??
    getNestedValue(fallbackDef.translations, key) ??
    key;

  if (!params) {
    return template;
  }

  return template.replace(/\{(\w+)\}/g, (_match, token: string) => {
    const value = params[token];
    return value === undefined ? `{${token}}` : String(value);
  });
}

export interface I18nContextValue {
  locale: string;
  setLocale: (locale: string) => void;
  t: (key: string, params?: Record<string, string | number>) => string;
}

const I18nContext = createContext<I18nContextValue>({
  locale: DEFAULT_LOCALE,
  setLocale: () => {},
  t: (key, params) => translate(DEFAULT_LOCALE, key, params),
});

export interface I18nProviderProps {
  locale: string;
  onChangeLocale?: (locale: string) => void;
  children: ReactNode;
}

export function I18nProvider({ locale, onChangeLocale, children }: I18nProviderProps) {
  const resolvedLocale = resolveLocale(locale);

  const value = useMemo<I18nContextValue>(
    () => ({
      locale: resolvedLocale,
      setLocale: (nextLocale: string) => {
        onChangeLocale?.(resolveLocale(nextLocale));
      },
      t: (key: string, params?: Record<string, string | number>) =>
        translate(resolvedLocale, key, params),
    }),
    [resolvedLocale, onChangeLocale],
  );

  return createElement(I18nContext.Provider, { value }, children);
}

export function useI18n(): I18nContextValue {
  return useContext(I18nContext);
}
