import { loadCatalogs, localizePage, preferredLanguage, translate } from "./i18n.js";
import { setTheme } from "./theme.js";

const $ = id => document.getElementById(id);
const desktop = globalThis.__TAURI__;
const appWindow = desktop?.window.getCurrentWindow();
const closeButton = $("window-close");
const saveButton = $("settings-save");
const systemLanguage = preferredLanguage(navigator.languages);

function localizeWindow(catalogs, preferences, titleKey) {
  const language = preferences.language ?? systemLanguage;
  const t = (key, values) => translate(catalogs, language, key, values);
  localizePage(language, t);
  setTheme(preferences.theme);
  document.title = t(titleKey);
  appWindow.setTitle(document.title).catch(() => {});
  return t;
}

async function setupSettings(catalogs) {
  const preferences = await desktop.core.invoke("load_preferences");
  localizeWindow(catalogs, preferences, "settings");
  const form = $("settings-form");
  const language = $("language");
  const theme = $("theme");
  const error = $("settings-error");
  const initialLanguage = preferences.language ?? systemLanguage;
  language.value = initialLanguage;
  theme.value = preferences.theme;

  form.addEventListener("submit", async event => {
    event.preventDefault();
    if (saveButton.disabled) return;

    const next = {
      language: language.value === initialLanguage ? preferences.language : language.value,
      theme: theme.value,
    };
    const controls = [language, theme, closeButton, saveButton];
    controls.forEach(control => { control.disabled = true; });
    error.hidden = true;
    try {
      await desktop.core.invoke("save_preferences", { preferences: next });
      await appWindow.close();
    } catch {
      error.hidden = false;
      controls.forEach(control => { control.disabled = false; });
      saveButton.focus();
    }
  });

  form.hidden = false;
  language.focus();
}

async function setupAbout(catalogs) {
  const info = await desktop.core.invoke("about_info");
  let preferences;
  function render(next) {
    preferences = next;
    const t = localizeWindow(catalogs, next, "menu_about");
    $("about-title").textContent = info.name;
    $("about-version").textContent = t("about_version", { version: info.version });
    $("about-author").textContent = t("about_author", { author: "Alessandro Spadini" });
  }
  await desktop.event.listen("preferences-changed", ({ payload }) => render(payload));
  const initial = await desktop.core.invoke("load_preferences");
  if (!preferences) render(initial);

  const error = $("about-link-error");
  document.querySelectorAll("[data-author-link]").forEach(link => {
    link.addEventListener("click", async event => {
      event.preventDefault();
      error.hidden = true;
      try {
        await desktop.core.invoke("open_author_link", { link: link.dataset.authorLink });
      } catch {
        error.hidden = false;
      }
    });
  });
  $("about-content").hidden = false;
  closeButton.focus();
}

async function start() {
  const catalogs = await loadCatalogs();
  const close = () => appWindow.close().catch(() => { $("window-error").hidden = false; });
  closeButton.addEventListener("click", close);
  window.addEventListener("keydown", event => {
    const closeShortcut = event.key === "Escape"
      || (event.key === "w" && (event.ctrlKey || event.metaKey));
    if (closeShortcut && !event.defaultPrevented && !saveButton?.disabled) {
      event.preventDefault();
      close();
    }
  });
  if (appWindow.label === "settings") await setupSettings(catalogs);
  else await setupAbout(catalogs);
}

start().catch(() => { $("window-error").hidden = false; });
