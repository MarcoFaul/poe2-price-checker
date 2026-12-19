import { describe, expect, it } from "vitest";
import en from "./en";
import de from "./de";
import fr from "./fr";
import { resolveLocale, translate } from "./index";

describe("translations", () => {
  it("every locale defines exactly the English keys", () => {
    const keys = Object.keys(en).sort();
    expect(Object.keys(de).sort()).toEqual(keys);
    expect(Object.keys(fr).sort()).toEqual(keys);
  });

  it("every locale keeps the placeholders of the English text", () => {
    const placeholders = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();
    for (const [key, text] of Object.entries(en)) {
      for (const locale of [de, fr]) {
        expect(placeholders(locale[key as keyof typeof en]), key).toEqual(placeholders(text));
      }
    }
  });

  it("fills placeholders", () => {
    expect(translate("de", "economy.updated", { time: "12:30" })).toBe("Preise von 12:30");
  });
});

describe("resolveLocale", () => {
  it("follows the system language when set to auto", () => {
    expect(resolveLocale("auto", "de-DE")).toBe("de");
    expect(resolveLocale("auto", "fr-CA")).toBe("fr");
    expect(resolveLocale("auto", "ru-RU")).toBe("en");
  });

  it("prefers an explicit choice", () => {
    expect(resolveLocale("fr", "de-DE")).toBe("fr");
  });
});
