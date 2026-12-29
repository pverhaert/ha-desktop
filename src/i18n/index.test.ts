import { describe, expect, it } from "vite-plus/test";
import { DEFAULT_LOCALE, resolveLocale, SUPPORTED_LOCALES, translate } from "./index";

function collectLeafKeys(obj: Record<string, unknown>, prefix = ""): string[] {
  const keys: string[] = [];
  for (const [key, value] of Object.entries(obj)) {
    const path = prefix ? `${prefix}.${key}` : key;
    if (typeof value === "object" && value !== null) {
      keys.push(...collectLeafKeys(value as Record<string, unknown>, path));
    } else {
      keys.push(path);
    }
  }
  return keys.sort();
}

describe("i18n locale resolution and completeness", () => {
  it("resolves exact and regional locale codes with English fallback", () => {
    expect(resolveLocale("en")).toBe("en");
    expect(resolveLocale("nl-BE")).toBe("nl");
    expect(resolveLocale("fr_FR")).toBe("fr");
    expect(resolveLocale("DE-de")).toBe("de");
    expect(resolveLocale("es-ES")).toBe("es");
    expect(resolveLocale("pt-BR")).toBe("pt");
    expect(resolveLocale("ja-JP")).toBe(DEFAULT_LOCALE);
    expect(resolveLocale("")).toBe(DEFAULT_LOCALE);
    expect(resolveLocale(undefined)).toBe(DEFAULT_LOCALE);
  });

  it("interpolates placeholders and falls back to English or key name", () => {
    expect(translate("en", "connecting.latencyValue", { ms: 42 })).toBe("42 ms");
    expect(translate("nl", "connections.priorityLabel", { index: 1 })).toBe("Prioriteit 1");
    expect(translate("unknown-locale", "settings.title")).toBe("Settings");
    expect(translate("en", "nonexistent.key")).toBe("nonexistent.key");
  });

  it("has complete translation keys across all supported locales", () => {
    const english = SUPPORTED_LOCALES.find((item) => item.code === "en");
    expect(english).toBeDefined();

    const expectedKeys = collectLeafKeys(
      english!.translations as unknown as Record<string, unknown>,
    );
    expect(expectedKeys.length).toBeGreaterThan(20);

    for (const locale of SUPPORTED_LOCALES) {
      const localeKeys = collectLeafKeys(locale.translations as unknown as Record<string, unknown>);
      expect(localeKeys).toEqual(expectedKeys);
    }
  });
});
