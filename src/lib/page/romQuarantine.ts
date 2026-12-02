// The quarantine folder last used by a rebuild, kept on this computer so
// the window that empties it opens on it (a convenience: when it cannot
// be kept, the folder is picked again).

const KEY = "renome.romQuarantine";

export function storedQuarantine(): string {
  try {
    return localStorage.getItem(KEY) ?? "";
  } catch {
    return "";
  }
}

export function rememberQuarantine(path: string) {
  try {
    localStorage.setItem(KEY, path);
  } catch {
    /* not kept: picked again next time */
  }
}
