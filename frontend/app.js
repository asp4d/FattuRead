import { loadCatalogs, localizePage, preferredLanguage, translate } from "./i18n.js";
import { renderInvoice } from "./render.js";
import { setTheme } from "./theme.js";

const $ = id => document.getElementById(id);
const sampleButton = $("sample");
const bodySelect = $("body-select");
const pdfGuide = $("pdf-guide");
const status = $("status");
const container = $("document");
const desktop = globalThis.__TAURI__;
const appWindow = desktop?.window.getCurrentWindow();
const systemLanguage = preferredLanguage(navigator.languages);

let baseTitle = document.title;
let catalogs;
let currentDocument;
let papers = [];
let language;
let currentBody = 0;
let pending = false;
let openingUtility = false;
let statusKey;

const t = (key, values) => translate(catalogs, language, key, values);

function setStatus(key) {
  statusKey = key;
  status.hidden = key == null;
  status.textContent = key == null ? "" : t(key);
  status.classList.toggle("error", key?.startsWith("error_") ?? false);
}

function menuBlocked() {
  return pending || pdfGuide.open;
}

function updateControls() {
  sampleButton.disabled = pending;
  desktop?.core.invoke("sync_desktop_menu", {
    language,
    documentOpen: Boolean(currentDocument),
    blocked: menuBlocked(),
  }).catch(() => {});
}

function chooseBody(index) {
  currentBody = index;
  bodySelect.value = String(index);
  papers.forEach((paper, position) => { paper.hidden = position !== index; });
}

function renderDocument() {
  container.hidden = !currentDocument;
  $("empty").hidden = Boolean(currentDocument);
  bodySelect.hidden = !currentDocument || currentDocument.document.bodies.length < 2;

  if (!currentDocument) {
    papers = [];
    container.replaceChildren();
    bodySelect.replaceChildren();
    return;
  }

  papers = renderInvoice(container, currentDocument.document, t);
  const options = papers.map((_, index) => new Option(
    t("body_option", { current: index + 1, total: papers.length }),
    String(index),
  ));
  bodySelect.replaceChildren(...options);
  chooseBody(currentBody);
}

function updateTitle() {
  const title = currentDocument
    ? `${currentDocument.filename ?? t("sample_title")} — ${baseTitle}`
    : baseTitle;
  document.title = title;
  appWindow?.setTitle(title).catch(() => {});
}

function applyPreferences(preferences) {
  setTheme(preferences.theme);
  const choice = preferences.language ?? systemLanguage;
  if (language === choice) return;
  language = choice;
  localizePage(language, t);
  setStatus(statusKey);
  renderDocument();
  updateTitle();
  updateControls();
}

async function openUtilityWindow(kind) {
  if (openingUtility) return;
  openingUtility = true;
  try {
    await desktop.core.invoke("open_utility_window", { kind });
  } catch {
    setStatus("error_unavailable");
  } finally {
    openingUtility = false;
  }
}

async function openInvoice(command) {
  if (pending) return;
  if (!desktop) {
    setStatus("error_unavailable");
    return;
  }

  pending = true;
  updateControls();
  setStatus(command === "startup_invoice" ? undefined : "opening");
  try {
    const opened = await desktop.core.invoke(command);
    if (opened) {
      currentDocument = opened;
      currentBody = 0;
      renderDocument();
      updateTitle();
      window.scrollTo(0, 0);
    }
    setStatus();
  } catch (error) {
    const key = typeof error === "string" ? `error_${error}` : "error_unavailable";
    setStatus(Object.hasOwn(catalogs.en, key) ? key : "error_unavailable");
  } finally {
    pending = false;
    updateControls();
  }
}

function closeInvoice() {
  currentDocument = undefined;
  renderDocument();
  updateControls();
  updateTitle();
  setStatus();
  sampleButton.focus();
}

function showPdfGuide() {
  pdfGuide.returnValue = "cancel";
  pdfGuide.showModal();
  updateControls();
}

function printInvoice() {
  if (!currentDocument || pending) return;
  requestAnimationFrame(() => requestAnimationFrame(() => {
    if (currentDocument && !pending) window.print();
  }));
}

async function start() {
  catalogs = await loadCatalogs();
  const defaults = { language: null, theme: "system" };
  let preferences = defaults;
  if (appWindow) {
    [baseTitle, preferences] = await Promise.all([
      appWindow.title().catch(() => baseTitle),
      desktop.core.invoke("load_preferences").catch(() => defaults),
    ]);
  }

  sampleButton.addEventListener("click", () => openInvoice("sample_invoice"));
  pdfGuide.addEventListener("close", () => {
    updateControls();
    if (pdfGuide.returnValue === "print") printInvoice();
  });
  bodySelect.addEventListener("change", () => {
    chooseBody(Number(bodySelect.value));
    window.scrollTo(0, 0);
  });
  if (desktop) {
    await desktop.event.listen("preferences-changed", ({ payload }) => applyPreferences(payload));
    await desktop.event.listen("desktop-menu-action", ({ payload }) => {
      if (menuBlocked()) return;
      switch (payload) {
        case "open": openInvoice("pick_invoice"); break;
        case "print": printInvoice(); break;
        case "pdf": if (currentDocument) showPdfGuide(); break;
        case "close": if (currentDocument) closeInvoice(); break;
        case "settings":
        case "about": openUtilityWindow(payload); break;
      }
    });
  }
  applyPreferences(preferences);
  if (desktop) await openInvoice("startup_invoice");
}

start().catch(() => {
  status.hidden = false;
  status.classList.add("error");
  status.textContent = "Could not initialize the invoice viewer.";
});
