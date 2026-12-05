const supported = ["it", "en", "fr", "de"];
const fallback = "en";

export function preferredLanguage(languages) {
  for (const locale of languages) {
    const language = locale.toLowerCase().split(/[-_]/, 1)[0];
    if (supported.includes(language)) return language;
  }
  return fallback;
}

export async function loadCatalogs() {
  const catalogs = {};
  await Promise.all(supported.map(async (language) => {
    try {
      const response = await fetch(new URL(`locales/${language}.json`, import.meta.url));
      if (!response.ok) throw new Error("Catalog unavailable");
      catalogs[language] = await response.json();
    } catch (error) {
      if (language === fallback) throw error;
    }
  }));
  return catalogs;
}

export function translate(catalogs, language, key, values = {}) {
  const template = catalogs[language]?.[key] ?? catalogs[fallback]?.[key] ?? key;
  return template.replace(/\{([a-z]+)\}/g, (token, name) => values[name] ?? token);
}

export function localizePage(language, t) {
  document.documentElement.lang = language;
  document.querySelectorAll("[data-i18n]").forEach(node => {
    node.textContent = t(node.dataset.i18n);
  });
  document.querySelectorAll("[data-aria]").forEach(node => {
    node.setAttribute("aria-label", t(node.dataset.aria));
  });
}
