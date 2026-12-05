const system = window.matchMedia("(prefers-color-scheme: dark)");
let theme = "system";

function updateTheme() {
  document.documentElement.dataset.theme = theme === "system"
    ? (system.matches ? "dark" : "light")
    : theme;
}

system.addEventListener("change", updateTheme);

export function setTheme(choice) {
  theme = choice;
  updateTheme();
}
