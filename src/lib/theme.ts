import { derived, get, writable } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

export type Theme = "light" | "dark";
/** What the user chose: a theme, or "auto" to follow the desktop. */
type ThemeChoice = "auto" | Theme;

// The installer runs once in a live session, so the choice is not stored.
const choice = writable<ThemeChoice>("auto");

// The theme of the desktop, until it is known the dark one.
const system = writable<Theme>("dark");

/** The theme in use: the chosen one, or the desktop's while nothing is chosen. */
export const theme = derived([choice, system], ([chosen, desktop]): Theme => (chosen === "auto" ? desktop : chosen));
theme.subscribe((value) => document.documentElement.classList.toggle("light", value === "light"));

async function readSystemTheme() {
  try {
    const found = await invoke<string | null>("get_system_theme");
    if (found === "light" || found === "dark") system.set(found);
  } catch {
    // No answer: the last known theme stays.
  }
}

// The window follows the desktop from the start. The desktop is asked now, when
// it says that its theme changed and when the window gets the focus again:
// never on a timer. GNOME, Plasma and Sway say it through the XDG portal, which
// Tauri listens to; Xfce through the name of the GTK theme (system_theme.rs).
function followDesktop() {
  if (get(choice) === "auto") void readSystemTheme();
}

void readSystemTheme();
void getCurrentWindow().onThemeChanged(followDesktop).catch(() => {});
void listen("desktop-theme-changed", followDesktop).catch(() => {});
window.addEventListener("focus", followDesktop);

/**
 * The button of the window: it switches to the other theme. Switching to the
 * theme the desktop has goes back to following it, so the button needs no
 * third state.
 */
export function toggleTheme() {
  const next: Theme = get(theme) === "dark" ? "light" : "dark";
  choice.set(next === get(system) ? "auto" : next);
}
