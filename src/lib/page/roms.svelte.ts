// The ROM rule's side of the main page: what the last scan made of each
// file of the list (the preview names the files by it), the DATs the rule
// names, and the report of the scan. The work (reading, hashing,
// matching, naming) is Rust's (`rom`, the command line's too); this holds
// the results and asks for them.

import { listen } from "@tauri-apps/api/event";
import { api } from "$lib/api";
import { notify } from "$lib/dialogs.svelte";
import { t, tError } from "$lib/i18n";
import { save } from "@tauri-apps/plugin-dialog";
import type { RomDatFile, RomFile, RomOverview, RomShow, RomTotals } from "$lib/types";
import { moved, ruleOf, without, type PageCtx } from "./common";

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
