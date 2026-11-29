// ROMs and disc images: what the dialog keeps between openings (the DATs,
// the folders, the choices, the last report) and what it asks Rust to do.
// The work (reading, matching, naming, planning) is Rust's; this only
// holds the state and calls it.
import { listen } from "@tauri-apps/api/event";
import { api } from "./api";
import { tError, said, t } from "./i18n";
import type { RomChecks, RomDat, RomOptions, RomReport, RomShow } from "./types";

const KEY = "renome.rom.v1";
/** Games shown at once in a list (the rest are only counted). */
export const GAMES_LIMIT = 400;

export type Send = "none" | "move" | "copy";

interface Saved {
  dats: string[];
  folders: string[];
  checks: RomChecks;
  system: string;
  ignore: string;
  extensions: string;
  fresh: boolean;
  showNodump: boolean;
  looseName: string;
  archiveName: string;
  send: Send;
  destDir: string;
  byDat: boolean;
}

const defaults = (): Saved => ({
  dats: [],
  folders: [],
  checks: { missing: "verify", name: "fix", case: "fix", size: "verify", hash: "verify", unneeded: "verify" },
  system: "",
  ignore: "*.txt\n*.nfo\nThumbs.db",
  extensions: "",
  fresh: false,
  showNodump: true,
  looseName: "{file}",
  archiveName: "{game}",
  send: "none",
  destDir: "",
  byDat: false,
});

function read(): Saved {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "null");
    return saved ? { ...defaults(), ...saved, checks: { ...defaults().checks, ...saved.checks } } : defaults();
  } catch {
    return defaults();
  }
}

export const rom = $state({
  ...read(),
  /** The DATs as read (name, version, games), for the list. */
  info: [] as { name: string; description: string; version: string; games: number }[],
  /** Files that are not DATs: path and the text key of why. */
  datErrors: [] as [string, string][],
  report: null as RomReport | null,
  games: [] as RomDat[],
  show: { complete: false, partial: true, absent: false } as RomShow,
  busy: false,
  progress: null as { done: number; total: number } | null,
  /** Something said after the last action (a failure or a result). */
  message: "",
  messageKind: "info" as "info" | "error",
  /** What the last renaming did, as lines. */
  applied: [] as string[],
});

export function persist() {
  const s: Saved = {
    dats: rom.dats,
    folders: rom.folders,
    checks: rom.checks,
    system: rom.system,
    ignore: rom.ignore,
    extensions: rom.extensions,
    fresh: rom.fresh,
    showNodump: rom.showNodump,
    looseName: rom.looseName,
    archiveName: rom.archiveName,
    send: rom.send,
    destDir: rom.destDir,
    byDat: rom.byDat,
  };
  try {
    localStorage.setItem(KEY, JSON.stringify(s));
  } catch {
    // Without storage the choices only last while the program is open.
  }
}

const lines = (s: string) => s.split("\n").map((l) => l.trim()).filter(Boolean);

/** The options Rust takes. */
export function options(): RomOptions {
  return {
    checks: { ...rom.checks },
    system: rom.system,
    ignore: lines(rom.ignore),
    extensions: rom.extensions.split(",").map((e) => e.trim()).filter(Boolean),
    threads: 0,
    fresh: rom.fresh,
    showNodump: rom.showNodump,
    looseName: rom.looseName,
    archiveName: rom.archiveName,
    dest: rom.send !== "none" && rom.destDir ? { dir: rom.destDir, copy: rom.send === "copy", byDat: rom.byDat } : null,
  };
}

function tell(text: string, kind: "info" | "error" = "info") {
  rom.message = text;
  rom.messageKind = kind;
}

/** Reads the DATs listed (their names and sizes) and what is not one. */
export async function refreshDats() {
  if (!rom.dats.length) {
    rom.info = [];
    rom.datErrors = [];
    return;
  }
  try {
    const r = await api.romDats(rom.dats);
    rom.info = r.dats;
    rom.datErrors = r.errors;
  } catch (e) {
    tell(tError(e), "error");
  }
}

export async function scan(keepApplied = false) {
  if (rom.busy) return;
  if (!rom.dats.length || !rom.folders.length) {
    tell(t("romNothing"), "error");
    return;
  }
  rom.busy = true;
  rom.progress = { done: 0, total: 0 };
  rom.message = "";
  if (!keepApplied) rom.applied = [];
  persist();
  const off = await listen<{ done: number; total: number }>("rom-progress", (e) => (rom.progress = e.payload));
  try {
    const report = await api.romScan($state.snapshot(rom.dats), $state.snapshot(rom.folders), options(), $state.snapshot(rom.show));
    if (!report) {
      tell(t("romStopped"));
      return;
    }
    rom.report = report;
    rom.games = report.dats;
  } catch (e) {
    tell(tError(e), "error");
  } finally {
    off();
    rom.busy = false;
    rom.progress = null;
  }
}

/** The games list again for the verdicts chosen. */
export async function showGames() {
  if (!rom.report) return;
  try {
    rom.games = await api.romGames($state.snapshot(rom.show), GAMES_LIMIT);
  } catch (e) {
    tell(tError(e), "error");
  }
}

/** Does the plan; the folders are examined again after. */
export async function apply() {
  if (rom.busy || !rom.report?.operations.length) return;
  rom.busy = true;
  rom.progress = null;
  let done: string[] = [];
  const off = await listen<{ done: number; total: number }>("apply-progress", (e) => (rom.progress = e.payload));
  try {
    const r = await api.romApply($state.snapshot(rom.report.operations));
    done = [t("romApplied", { n: r.done.length }), ...said(r.failed ?? [])];
    if (r.errors.length) tell(t("romApplyFailed", { n: r.errors.length }), "error");
  } catch (e) {
    tell(tError(e), "error");
  } finally {
    off();
    rom.busy = false;
    rom.progress = null;
  }
  await scan(true);
  rom.applied = done;
}
