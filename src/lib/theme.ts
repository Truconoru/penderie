// Thème clair ou sombre.
//
// Le choix est enregistré dans la base (réglage « theme ») :
// - "light"  : toujours clair ;
// - "dark"   : toujours sombre ;
// - "system" : comme le système (Windows, macOS ou Linux), le choix par défaut.
//
// Le thème est appliqué en posant data-theme="light" ou "dark" sur la balise
// <html> : les couleurs sombres sont définies dans src/styles/theme.css.

export type ThemeChoice = "light" | "dark" | "system";
export type Theme = "light" | "dark";

const systemDark = window.matchMedia("(prefers-color-scheme: dark)");

export function parseThemeChoice(value: string | undefined): ThemeChoice {
  return value === "light" || value === "dark" ? value : "system";
}

/** Le thème réellement affiché pour un choix donné. */
export function resolveTheme(choice: ThemeChoice): Theme {
  if (choice === "system") return systemDark.matches ? "dark" : "light";
  return choice;
}

export function applyTheme(choice: ThemeChoice): Theme {
  const theme = resolveTheme(choice);
  document.documentElement.dataset.theme = theme;
  return theme;
}

/** Prévient quand le système passe du clair au sombre (ou l'inverse). */
export function onSystemThemeChange(callback: () => void): () => void {
  systemDark.addEventListener("change", callback);
  return () => systemDark.removeEventListener("change", callback);
}
