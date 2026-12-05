import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { preferredLanguage, translate } from "../frontend/i18n.js";

const languages = ["en", "it", "fr", "de"];
const catalogs = Object.fromEntries(languages.map(language => [
  language,
  JSON.parse(readFileSync(new URL(`../frontend/locales/${language}.json`, import.meta.url), "utf8")),
]));

function placeholders(text) {
  return (text.match(/\{[a-z]+\}/g) ?? []).sort();
}

test("every locale has the English catalog keys and placeholders", () => {
  const keys = Object.keys(catalogs.en).sort();
  for (const language of languages) {
    assert.deepEqual(Object.keys(catalogs[language]).sort(), keys);
    for (const key of keys) {
      assert.ok(catalogs[language][key].trim(), `${language}/${key}`);
      assert.deepEqual(placeholders(catalogs[language][key]), placeholders(catalogs.en[key]));
    }
  }
});

test("locale detection and English fallback preserve placeholders and text", () => {
  assert.equal(preferredLanguage(["es-MX", "it-IT"]), "it");
  assert.equal(preferredLanguage(["de_AT"]), "de");
  assert.equal(preferredLanguage(["ja-JP"]), "en");
  assert.equal(translate(catalogs, "ja", "open"), "Open invoice");
  assert.equal(translate({ en: catalogs.en, it: {} }, "it", "open"), "Open invoice");
  assert.equal(translate(catalogs, "fr", "body_option", { current: 2, total: 3 }), "Facture 2 sur 3");
});
