// The ROM rule's side of the main page: what the last scan made of each
// file of the list (the preview names the files by it), the DATs the rule
// names, and the report of the scan. The work (reading, hashing,
// matching, naming) is Rust's (`rom`, the command line's too); this holds
// the results and asks for them.

import { listen } from "@tauri-apps/api/event";
import { api } from "$lib/api";
import { notify } from "$lib/dialogs.svelte";
import { t, tError } from "$lib/i18n";
import { open, save } from "@tauri-apps/plugin-dialog";
import type { RomChdOutcome, RomPatchOutcome, RomPlaylistOutcome, RomDatFile, RomFile, RomOverview, RomPlanView, RomRebuildOptions, RomRebuilt, RomShow, RomTotals } from "$lib/types";
import { baseName, moved, ruleOf, without, type PageCtx } from "./common";

/** Games (or files) one page of the report holds, and the most one list shows at once. */
export const PAGE = 100;
export const PAGE_CAP = 500;

export class Roms {
  #ctx: PageCtx;
  /** What the last scan made of each file, by path (the preview reads it). */
  files = $state<Record<string, RomFile>>({});
  /** How far the scan is; null when none is under way. */
  progress = $state<{ done: number; total: number } | null>(null);
  /** The counts of the last scan. */
  totals = $state<RomTotals | null>(null);
  /** The DATs the rule names, one entry each (a folder's files too), with
   *  their name and games, or why one is not a DAT. */
  datFiles = $state<RomDatFile[]>([]);
  /** The report window, while open: the report at a glance (the games and
   *  files are asked for a page at a time). */
  overview = $state<RomOverview | null>(null);
  reportOpen = $state(false);
  /** The games the report lists: the person's own, complete or not. */
  show = $state<RomShow>({ complete: true, partial: true, absent: false });
  /** How far an export is (the report writes a DAT at a time). */
  exporting = $state<{ done: number; total: number } | null>(null);

  /** The rebuild dialog: open, the last plan, what it did. */
  rebuildOpen = $state(false);
  convertOpen = $state(false);
  chdOpen = $state(false);
  chdOutcome = $state<RomChdOutcome | null>(null);
  chdError = $state("");
  patchOpen = $state(false);
  patchOutcome = $state<RomPatchOutcome | null>(null);
  patchError = $state("");
  playlistOpen = $state(false);
  playlistOutcome = $state<RomPlaylistOutcome | null>(null);
  playlistError = $state("");
  /** The conversion dialog is for the names inside the archives, not for the format. */
  insideMode = $state(false);
  plan = $state<RomPlanView | null>(null);
  rebuilt = $state<RomRebuilt | null>(null);
  rebuildError = $state("");

  /** What the DAT tools said last, and whether it went wrong. */
  toolMessage = $state("");
  toolFailed = $state(false);
  /** The last comparison of two DATs, as text. */
  diffText = $state("");

  constructor(ctx: PageCtx) {
    this.#ctx = ctx;
    // The DATs the rule names are read (for their names and sizes) when
    // the list of them changes.
    $effect(() => {
      const dats = this.rule?.rule.type === "rom" ? this.rule.rule.dats : "";
      this.#readDats(dats);
    });
  }

  rule = $derived.by(() => ruleOf(this.#ctx.steps, "rom"));

  /** How many rows were identified, and how many not (the rest have not been looked at). */
  counts = $derived.by(() => {
    let identified = 0, unknown = 0, pending = 0;
    for (const i of this.#ctx.items) {
      if (i.isDir) continue;
      const fate = this.files[i.path]?.fate;
      if (fate === "identified" || fate === "repeated") identified++;
      else if (!fate || fate === "pending") pending++;
      else unknown++;
    }
    return { identified, unknown, pending };
  });

  async #readDats(dats: string) {
    const paths = dats.split("\n").map((l) => l.trim()).filter(Boolean);
    if (!paths.length) {
      this.datFiles = [];
      return;
    }
    try {
      this.datFiles = await api.romDatFiles(paths);
    } catch {
      this.datFiles = [];
    }
  }

  onProgress(p: { done: number; total: number }) {
    if (this.progress) this.progress = p;
  }

  /** Examines the files of the list (the rows) against the rule's DATs. */
  async scan() {
    const step = this.rule;
    if (!step || step.rule.type !== "rom" || this.progress) return;
    if (!step.rule.dats.trim()) {
      await notify({ title: t("rule.rom"), text: t("romNeedDats") });
      return;
    }
    const paths = this.#ctx.items.filter((i) => !i.isDir).map((i) => i.path);
    if (!paths.length) {
      this.#ctx.say(t("tmdbNoFiles"));
      return;
    }
    this.progress = { done: 0, total: 0 };
    const off = await listen<{ done: number; total: number }>("rom-progress", (e) => this.onProgress(e.payload));
    try {
      const r = await api.romScan($state.snapshot(step.rule), paths);
      if (!r) return;
      // Files out of the scan (taken from the list meanwhile) are not kept.
      this.files = r.files;
      this.totals = r.totals;
      this.overview = null;
    } catch (e) {
      await notify({ title: t("rule.rom"), text: tError(e) });
    } finally {
      off();
      this.progress = null;
    }
  }

  /** Opens the report of the last scan. */
  async openReport() {
    this.overview = await api.romOverview();
    if (this.overview) this.reportOpen = true;
    else this.#ctx.say(t("romNothing"));
  }

  /** Writes the last report to a file the person picks, as txt, csv or json
   *  (Rust writes it, a DAT at a time: the games of the verdicts shown, the
   *  words said here). */
  async exportReport(format: "txt" | "csv" | "json") {
    const path = await save({ title: t("romExportReport"), defaultPath: `${t("romExpFile")}.${format}`, filters: [{ name: format.toUpperCase(), extensions: [format] }] });
    if (!path) return null;
    const labels: Record<string, string> = {};
    for (const k of await api.romLabels()) labels[k] = t(k as never);
    this.exporting = { done: 0, total: 0 };
    const off = await listen<{ done: number; total: number }>("rom-export-progress", (e) => (this.exporting = e.payload));
    try {
      await api.romExportReport($state.snapshot(this.show), format, labels, path);
    } finally {
      off();
      this.exporting = null;
    }
    return path;
  }

  #told(ok: boolean, text: string) {
    this.toolMessage = text;
    this.toolFailed = !ok;
  }

  /** Writes the DATs of what the last scan did not find, into a folder the person picks. */
  async fixdat() {
    const step = this.rule;
    if (!step || step.rule.type !== "rom") return;
    const dir = await open({ directory: true, title: t("romFixdat") });
    if (!dir || Array.isArray(dir)) return;
    try {
      const done = await api.romFixdat($state.snapshot(step.rule), dir);
      this.#told(true, done.length ? t("romFixdatDone", { n: done.length, dir }) : t("romFixdatNone"));
    } catch (e) {
      this.#told(false, tError(e));
    }
  }

  /** Writes a DAT from a folder the person picks, to a file they name. */
  async makeDat(options: { mode: string; lowercase: boolean; clonesFromFolders: boolean }) {
    if (this.progress) return;
    const folder = await open({ directory: true, title: t("romMakeDat") });
    if (!folder || Array.isArray(folder)) return;
    const output = await save({ title: t("romMakeDat"), defaultPath: `${baseName(folder)}.dat`, filters: [{ name: "DAT", extensions: ["dat"] }] });
    if (!output) return;
    this.progress = { done: 0, total: 0 };
    const off = await listen<{ done: number; total: number }>("rom-progress", (e) => this.onProgress(e.payload));
    try {
      const r = await api.romMakeDat(folder, output, options);
      if (r) this.#told(true, t("romMakeDatDone", { games: r[0], files: r[1] }));
    } catch (e) {
      this.#told(false, tError(e));
    } finally {
      off();
      this.progress = null;
    }
  }

  /** Reads the files of the list again and compares them with what was kept the last time. */
  async verify() {
    if (this.progress) return;
    const paths = this.#ctx.items.filter((i) => !i.isDir).map((i) => i.path);
    if (!paths.length) return;
    this.progress = { done: 0, total: 0 };
    this.diffText = "";
    const off = await listen<{ done: number; total: number }>("rom-progress", (e) => this.onProgress(e.payload));
    try {
      const c = await api.romVerify(paths);
      if (!c) {
        this.#told(true, t("romStopped"));
      } else {
        const lines = c.changed.map((x) => `${x.path}${x.inner ? ` (${x.inner})` : ""}: ${t("romVerifyChanged")}`);
        this.diffText = lines.join("\n");
        this.#told(
          c.changed.length === 0,
          t("romVerifySummary", { compared: c.compared, recorded: c.recorded, changed: c.changed.length, unreadable: c.unreadable.length }),
        );
      }
    } catch (e) {
      this.#told(false, tError(e));
    } finally {
      off();
      this.progress = null;
    }
  }

  /** Compares two DATs the person picks and shows what changed. */
  async diff() {
    const pick = async (title: string) => {
      const p = await open({ title, filters: [{ name: "DAT", extensions: ["dat", "xml"] }] });
      return p && !Array.isArray(p) ? p : null;
    };
    const old = await pick(t("romDiffOld"));
    if (!old) return;
    const next = await pick(t("romDiffNew"));
    if (!next) return;
    const labels: Record<string, string> = {};
    for (const k of ["romDiffVersions", "romDiffAdded", "romDiffRemoved", "romDiffRenamed", "romDiffChanged", "romDiffSame"] as const) labels[k] = t(k);
    try {
      this.diffText = await api.romDiff(old, next, labels);
      this.toolMessage = "";
    } catch (e) {
      this.diffText = "";
      this.#told(false, tError(e));
    }
  }

  /** Works out what a rebuild would make from the files of the list. */
  async planRebuild(options: RomRebuildOptions) {
    const step = this.rule;
    if (!step || step.rule.type !== "rom" || this.progress) return;
    const paths = this.#ctx.items.filter((i) => !i.isDir).map((i) => i.path);
    this.plan = null;
    this.rebuilt = null;
    this.rebuildError = "";
    this.progress = { done: 0, total: 0 };
    const off = await listen<{ done: number; total: number }>("rom-progress", (e) => this.onProgress(e.payload));
    try {
      this.plan = await api.romRebuildPlan($state.snapshot(step.rule), paths, { ...options });
    } catch (e) {
      this.rebuildError = tError(e);
    } finally {
      off();
      this.progress = null;
    }
  }

  /** Makes patched copies of the ROMs picked with the patches picked. */
  async runPatch(roms: string[], patches: string[], outDir: string | null, fixSums: boolean) {
    if (this.progress || !roms.length || !patches.length) return;
    this.patchOutcome = null;
    this.patchError = "";
    try {
      this.patchOutcome = await api.romPatch(roms, patches, outDir, fixSums);
    } catch (e) {
      this.patchError = tError(e);
    }
  }

  /** Makes the `.m3u` playlists of the games with several discs in the folders picked. */
  async runPlaylist(inputs: string[]) {
    if (this.progress || !inputs.length) return;
    this.playlistOutcome = null;
    this.playlistError = "";
    try {
      this.playlistOutcome = await api.romPlaylist(inputs);
    } catch (e) {
      this.playlistError = tError(e);
    }
  }

  /** Runs a CHD action (make, check, take apart, recompress) on the files the person picked. */
  async runChd(action: string, inputs: string[], outDir: string | null, codecs: string | null, kind: string | null) {
    if (this.progress || !inputs.length) return;
    this.chdOutcome = null;
    this.chdError = "";
    this.progress = { done: 0, total: 0 };
    const off = await listen<{ done: number; total: number }>("rom-progress", (e) => this.onProgress(e.payload));
    try {
      this.chdOutcome = await api.romChd(action, inputs, outDir, codecs || null, kind);
    } catch (e) {
      this.chdError = tError(e);
    } finally {
      off();
      this.progress = null;
    }
  }

  /** How many archives of the last scan have files with other names than the DAT's. */
  get insideCount() {
    return Object.values(this.files).filter((f) => f.inside?.length).length;
  }

  /** Works out the rewriting of the archives whose inner names are not the DAT's. */
  async planInside() {
    if (this.progress) return;
    const fixes = Object.entries(this.files)
      .filter(([, f]) => f.inside?.length)
      .map(([p, f]) => [p, f.inside!] as [string, [string, string][]]);
    this.plan = null;
    this.rebuilt = null;
    this.rebuildError = "";
    this.progress = { done: 0, total: 0 };
    try {
      this.plan = await api.romInsidePlan(fixes, null);
    } catch (e) {
      this.rebuildError = tError(e);
    } finally {
      this.progress = null;
    }
  }

  /** Works out what converting the archives of a folder would do. */
  async planConvert(dir: string, output: string, originals: string | null) {
    if (this.progress) return;
    this.plan = null;
    this.rebuilt = null;
    this.rebuildError = "";
    this.progress = { done: 0, total: 0 };
    const off = await listen<{ done: number; total: number }>("rom-progress", (e) => this.onProgress(e.payload));
    try {
      this.plan = await api.romConvertPlan(dir, output, originals);
    } catch (e) {
      this.rebuildError = tError(e);
    } finally {
      off();
      this.progress = null;
    }
  }

  /** Makes the sets of the plan. */
  async runRebuild() {
    if (!this.plan || this.progress) return;
    this.rebuildError = "";
    this.progress = { done: 0, total: 0 };
    const off = await listen<{ done: number; total: number }>("rom-progress", (e) => this.onProgress(e.payload));
    try {
      this.rebuilt = await api.romRebuildRun();
      this.plan = null;
      for (const [, why] of this.rebuilt.errors) this.rebuildError = tError(why);
    } catch (e) {
      this.rebuildError = tError(e);
    } finally {
      off();
      this.progress = null;
    }
  }

  /** Forgets the files taken out of the list (all, with null). */
  forget(paths: Set<string> | null) {
    this.files = paths ? without(this.files, paths) : {};
    if (!paths) this.totals = null;
  }

  /** The files renamed: what was found follows them. */
  follow(to: (p: string) => string) {
    this.files = moved(this.files, to);
  }

  /** What was found, to put back with Ctrl+Z. */
  snapshot() {
    return { files: this.files, totals: this.totals };
  }
  restore(s: ReturnType<Roms["snapshot"]>) {
    this.files = s.files;
    this.totals = s.totals;
  }
}
