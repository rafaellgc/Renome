// The ROM rule's side of the main page: what the last scan made of each
// file of the list (the preview names the files by it), the DATs the rule
// names, and the report of the scan. The work (reading, hashing,
// matching, naming) is Rust's (`rom`, the command line's too); this holds
// the results and asks for them.

import { untrack } from "svelte";
import { listen } from "@tauri-apps/api/event";
import { api } from "$lib/api";
import { notify } from "$lib/dialogs.svelte";
import { saveSettings, settings } from "$lib/settings.svelte";
import { t, tError } from "$lib/i18n";
import { open, save } from "@tauri-apps/plugin-dialog";
import type { RomRecognition, RomAdjustAction, RomAdjustOutcome, RomMakeDatOptions, RomQuarantineCleaned, RomChdOutcome, RomPatchOutcome, RomPlaylistOutcome, RomDatFile, RomFile, RomOverview, RomPlanView, RomRebuildOptions, RomRebuilt, RomShow, RomTotals, Step } from "$lib/types";
import { baseName, moved, ruleOf, without, type PageCtx } from "./common";

/** The last exam of a saved collection. */
export interface RomExam {
  /** When (ISO). */
  date: string;
  /** Games complete, of how many the DAT (or the choice) has. */
  complete: number;
  games: number;
  partial: number;
  unknown: number;
}

/** A saved collection: one system, the DAT in use, the folder where it
 *  lives and the choices made for it (the rule), and how the last exam
 *  came out. */
export interface RomCollection {
  id: string;
  name: string;
  /** The Game rule as it was (the DAT, the choices, the names, the folders). */
  step: Step;
  /** The DAT's name, and its system and kind (to know a newer version of it). */
  datName: string;
  datKey: string;
  folder: string;
  exam: RomExam | null;
}

/** One ROM per game, as the rule says it (see `rules.rs`). */
export interface RomChoice {
  oneGame: boolean;
  regions: string;
  outsideRegions: boolean;
  onlyRegions: string;
  languages: string;
  kinds: string;
  criteria: string;
}
/** The key of the default choice among the kept ones. */
const DEFAULT_CHOICE = "*";

/** Games (or files) one page of the report holds, and the most one list shows at once. */
export const PAGE = 100;
export const PAGE_CAP = 500;

/** What the card says of the DAT in use: one in use (`weak` when it knows
 *  few of the list's files), the library reading the list, or why there
 *  is none (several candidates, mixed systems, none known, an empty
 *  library, an empty list). */
export interface RomDatState {
  state: "inUse" | "weak" | "working" | "choose" | "mixed" | "none" | "empty" | "noFiles" | "unknown";
  name: string;
  path: string;
  /** Files of the list it knows (null: not recognized yet). */
  count: number | null;
  files: number;
  /** Reading, in percent. */
  progress: number | null;
  /** How many DATs to choose from, or systems in the list. */
  candidates: number;
}

/** The ROM windows. */
export type RomTool = "library" | "select" | "report" | "rebuild" | "chd" | "playlist" | "patch" | "adjust" | "makeDat" | "diff" | "collections" | "sources" | "sheets";

export class Roms {
  #ctx: PageCtx;
  /** What the last scan made of each file, by path (the preview reads it). */
  files = $state<Record<string, RomFile>>({});
  /** How far the scan is; null when none is under way. */
  progress = $state<{ done: number; total: number } | null>(null);
  /** The counts of the last scan. */
  totals = $state<RomTotals | null>(null);
  /** The games of the last scan of which nothing was found: (DAT, game),
   *  shown as faded rows in the list. */
  missing = $state<[string, string][]>([]);
  /** The DATs the rule names, one entry each (a folder's files too), with
   *  their name and games, or why one is not a DAT. */
  datFiles = $state<RomDatFile[]>([]);
  /** The report at a glance, while its window is open (the games and
   *  files are asked for a page at a time). */
  overview = $state<RomOverview | null>(null);
  /** The saved collection the list is of (its exam is kept up to date). */
  collectionId = $state<string | null>(null);
  /** Opens a collection: set by the page (it changes the list and the rules). */
  collectionOpener: ((c: RomCollection) => Promise<void>) | null = null;
  /** The ROM window open, if any: one at a time. */
  tool = $state<RomTool | null>(null);
  /** The games the report lists: the person's own, complete or not. */
  show = $state<RomShow>({ complete: true, partial: true, absent: false });
  /** How far an export is (the report writes a DAT at a time). */
  exporting = $state<{ done: number; total: number } | null>(null);

  /** The last plan of a rebuild, a conversion or a rewriting of the names
   *  inside, what it did and what went wrong. */
  plan = $state<RomPlanView | null>(null);
  rebuilt = $state<RomRebuilt | null>(null);
  rebuildError = $state("");
  /** What the other tools did last, or why they could not. */
  chdOutcome = $state<RomChdOutcome | null>(null);
  patchOutcome = $state<RomPatchOutcome | null>(null);
  adjustOutcome = $state<RomAdjustOutcome | null>(null);
  playlistOutcome = $state<RomPlaylistOutcome | null>(null);
  /** A DAT made from a folder: its games and files. */
  madeDat = $state<{ games: number; files: number } | null>(null);
  diffText = $state("");
  /** The two DATs the comparison window opens with (a DAT swapped for a
   *  newer one of the same system). */
  diffPair = $state<{ old: string; next: string } | null>(null);
  /** Said by a tool that ran: the line under its result. */
  toolMessage = $state("");
  toolError = $state("");

  /** The DAT library as read: each DAT with its system, project, date,
   *  games (a folder's files one by one). */
  library = $state<RomDatFile[]>([]);
  #migrated = false;
  /** What the library makes of the files of the list, and how far the
   *  reading is (null: not reading). */
  recognition = $state<RomRecognition | null>(null);
  recognizing = $state<{ done: number; total: number } | null>(null);
  /** The list and library the last recognition was for. */
  #recognizedFor = "";
  #recognizeTimer: ReturnType<typeof setTimeout> | undefined;

  constructor(ctx: PageCtx) {
    this.#ctx = ctx;
    // The DATs the rule names are read (for their names and sizes) when
    // the list of them changes.
    $effect(() => {
      const dats = this.rule?.rule.type === "rom" ? this.rule.rule.dats : "";
      this.#readDats(dats);
    });
    // The library is read when its lines change.
    $effect(() => {
      const lines = [...(settings.romLibrary ?? [])];
      untrack(() => this.#readLibrary(lines));
    });
    // A library from before the program kept its own copies is moved once.
    $effect(() => {
      if (!(settings.romLibrary ?? []).length || this.#migrated) return;
      this.#migrated = true;
      untrack(() => void this.#migrate().catch(() => {}));
    });
    // The files of the list are recognized again when the list or the
    // library changes (a moment after the last change).
    $effect(() => {
      const r = this.rule?.rule;
      if (r?.type !== "rom") return;
      const files = this.#ctx.items.filter((i) => !i.isDir).map((i) => i.path);
      // With a DAT in use (a collection's, or the one chosen) only it is
      // read against the list: the whole library is read to find a DAT when
      // none is chosen, or when the person asks (`recognizeAgain`).
      const chosen = r.dats.split("\n").map((l) => l.trim()).filter(Boolean);
      const dats = chosen.length ? chosen : this.library.filter((d) => !d.error).map((d) => d.path);
      untrack(() => this.#schedule(files, dats));
    });
  }

  /** What the card says of the DAT in use (see {@link RomDatState}). */
  datState = $derived.by((): RomDatState => {
    const active = this.active;
    const r = this.recognition;
    const files = this.#ctx.items.filter((i) => !i.isDir).length;
    const pct = this.recognizing ? (this.recognizing.total ? Math.floor((this.recognizing.done / this.recognizing.total) * 100) : 0) : null;
    const base = { name: active?.name ?? "", path: active?.path ?? "", count: active ? this.knownBy(active.path) : null, files, progress: pct, candidates: r?.candidates.length ?? 0 };
    if (active) {
      const weak = r !== null && base.count !== null && r.known > 0 && base.count * 2 < r.known;
      return { ...base, state: weak ? "weak" : "inUse" };
    }
    if (pct !== null) return { ...base, state: "working" };
    if (!this.library.some((d) => !d.error)) return { ...base, state: "empty" };
    if (!files) return { ...base, state: "noFiles" };
    if (!r) return { ...base, state: "unknown" };
    if (r.verdict === "choose") return { ...base, state: "choose" };
    if (r.verdict === "mixed") return { ...base, state: "mixed" };
    if (r.verdict === "none") return { ...base, state: "none" };
    return { ...base, state: "unknown" };
  });

  /** The DAT the rule uses, as read (none when the rule names none). */
  get active(): RomDatFile | null {
    return this.datFiles.length === 1 && !this.datFiles[0].error ? this.datFiles[0] : null;
  }

  /** How many files of the list a DAT of the library knows (null: not
   *  recognized yet). */
  knownBy(path: string): number | null {
    if (!this.recognition) return null;
    return this.recognition.hits.find((h) => h.path === path)?.files ?? 0;
  }

  async #readLibrary(lines: string[]) {
    try {
      const all = lines.length ? await api.romDatFiles(lines) : [];
      // A DAT named on its own line and found again through a folder line
      // is one DAT: the first stays (the list's windows key on the path).
      const seen = new Set<string>();
      this.library = all.filter((d) => !seen.has(d.path) && !!seen.add(d.path));
    } catch {
      this.library = [];
    }
  }

  #schedule(files: string[], dats: string[]) {
    const key = `${files.join("\n")}\0${dats.join("\n")}`;
    if (key === this.#recognizedFor) return;
    clearTimeout(this.#recognizeTimer);
    if (!files.length || !dats.length) {
      this.#recognizedFor = key;
      this.recognition = null;
      return;
    }
    this.#recognizeTimer = setTimeout(() => void this.#recognize(key, files, dats), 600);
  }

  async #recognize(key: string, files: string[], dats: string[]) {
    if (this.recognizing || this.progress) {
      // Busy: tried again in a moment.
      this.#recognizeTimer = setTimeout(() => void this.#recognize(key, files, dats), 1000);
      return;
    }
    this.recognizing = { done: 0, total: 0 };
    const off = await listen<{ done: number; total: number }>("rom-recognize-progress", (e) => {
      if (this.recognizing) this.recognizing = e.payload;
    });
    try {
      const r = await api.romRecognize(dats, files);
      if (!r) return;
      this.recognition = r;
      this.#recognizedFor = key;
      this.#pickAlone();
    } catch {
      this.recognition = null;
    } finally {
      off();
      this.recognizing = null;
    }
  }

  /** Reads the list again for the library (after Stop, or on asking). */
  recognizeAgain() {
    this.#recognizedFor = "";
    const files = this.#ctx.items.filter((i) => !i.isDir).map((i) => i.path);
    const dats = this.library.filter((d) => !d.error).map((d) => d.path);
    this.#schedule(files, dats);
  }

  /** A rule from before the choice of one game per family wrote it as
   *  filter lines (`single`, `prefer:region:…`, `prefer:lang:…`): they
   *  become the choice (the other `prefer:` lines are its criteria now). */
  #oldChoice() {
    const step = this.rule;
    if (!step || step.rule.type !== "rom") return;
    const r = step.rule;
    const lines = r.filter.split("\n");
    const old = (l: string) => /^\s*(single|1g1r|prefer:)/i.test(l);
    if (!lines.some(old)) return;
    const list = (l: string, key: string) =>
      l.trim().slice(`prefer:${key}:`.length).split(",").map((w) => w.trim().toLowerCase()).filter(Boolean);
    for (const l of lines) {
      const low = l.trim().toLowerCase();
      if (low === "single" || low === "1g1r") r.oneGame = true;
      else if (low.startsWith("prefer:region:") && !r.regions.trim()) r.regions = list(l, "region").join("\n");
      else if (low.startsWith("prefer:lang:") && !r.languages.trim()) r.languages = list(l, "lang").join("\n");
    }
    r.filter = lines.filter((l) => !old(l)).join("\n");
  }

  /** The rule takes the DAT the library found alone, when it has none yet:
   *  never a change of the person's choice. */
  #pickAlone() {
    const step = this.rule;
    const v = this.recognition?.verdict;
    if (!step || step.rule.type !== "rom" || step.rule.dats.trim() || !v || typeof v !== "object") return;
    step.rule.dats = v.one;
    const d = this.library.find((x) => x.path === v.one);
    if (d) this.#recallChoice(d);
  }

  /** The rule uses this DAT of the library; the choice of one ROM per game
   *  made for it before (or the default one) comes back with it. */
  useDat(path: string) {
    const step = this.rule;
    if (!step || step.rule.type !== "rom") return;
    step.rule.dats = path;
    const d = this.library.find((x) => x.path === path);
    if (d) this.#recallChoice(d);
    this.forget(null);
  }

  /** The DAT in use was swapped for another version of the same system and
   *  project: the choices stay (see [`choiceKey`]) and the window shows what
   *  changed between the two, so the collection can be examined again. */
  async openUpdate(old: string, next: string) {
    await this.openTool("diff");
    this.diffPair = { old, next };
    await this.diff(old, next);
  }

  /** The saved collections. */
  get collections(): RomCollection[] {
    return settings.romCollections ?? [];
  }

  /** The folder that holds every file of the list ("" when they share none). */
  commonFolder(): string {
    const dirs = this.#ctx.items.filter((i) => !i.isDir).map((i) => i.path.split(/[\\/]/).slice(0, -1));
    if (!dirs.length) return "";
    const sep = this.#ctx.items[0].path.includes("\\") && !this.#ctx.items[0].path.includes("/") ? "\\" : "/";
    let common = dirs[0];
    for (const d of dirs.slice(1)) {
      let n = 0;
      while (n < common.length && n < d.length && common[n] === d[n]) n++;
      common = common.slice(0, n);
    }
    return common.join(sep);
  }

  /** Saves the rule as it is, with the folder, as a collection (one with
   *  the same name is replaced). */
  async saveCollection(name: string, folder: string) {
    const step = this.rule;
    const d = this.active;
    if (!step || step.rule.type !== "rom" || !d || !name.trim()) return;
    const kept = this.collections.find((c) => c.name.toLowerCase() === name.trim().toLowerCase());
    const c: RomCollection = {
      id: kept?.id ?? crypto.randomUUID(),
      name: name.trim(),
      step: $state.snapshot(step) as Step,
      datName: d.name,
      datKey: Roms.choiceKey(d),
      folder,
      exam: kept?.exam ?? this.#examNow(folder),
    };
    settings.romCollections = kept ? this.collections.map((x) => (x.id === c.id ? c : x)) : [...this.collections, c];
    this.collectionId = c.id;
    await saveSettings();
  }

  async removeCollection(id: string) {
    settings.romCollections = this.collections.filter((c) => c.id !== id);
    if (this.collectionId === id) this.collectionId = null;
    await saveSettings();
  }

  /** Changes the folder of a collection. */
  async setCollectionFolder(id: string, folder: string) {
    settings.romCollections = this.collections.map((c) => (c.id === id ? { ...c, folder } : c));
    await saveSettings();
  }

  /** Opens a collection: its rule and its folder replace the list. */
  async openCollection(c: RomCollection) {
    this.close();
    this.collectionId = c.id;
    await this.collectionOpener?.(c);
  }

  /** How the exam came out, when it is of what lies in `folder` (the
   *  collection's own): an exam of files elsewhere says nothing of it. */
  #examNow(folder: string): RomExam | null {
    const t = this.totals;
    if (!t || !folder) return null;
    const root = folder.replace(/[\\/]+$/, "");
    const inside = (p: string) => p.startsWith(`${root}/`) || p.startsWith(`${root}\\`);
    const paths = this.#ctx.items.filter((i) => !i.isDir).map((i) => i.path);
    if (!paths.length || !paths.every(inside)) return null;
    return { date: new Date().toISOString(), complete: t.complete, games: t.games, partial: t.partial, unknown: t.unknown };
  }

  /** After an exam of the collection's own system: keeps the rule as it is
   *  now (the DAT may be a newer version) and how the exam came out. */
  #noteExam() {
    const id = this.collectionId;
    const step = this.rule;
    const d = this.active;
    const c = this.collections.find((x) => x.id === id);
    const exam = c ? this.#examNow(c.folder) : null;
    if (!c || !step || !d || !exam || Roms.choiceKey(d) !== c.datKey) return;
    settings.romCollections = this.collections.map((x) => (x.id === c.id ? { ...x, step: $state.snapshot(step) as Step, datName: d.name, exam } : x));
    void saveSettings();
  }

  /** The DATs of one system and project, of one kind, share a choice: a
   *  newer version of the DAT keeps it. */
  static choiceKey(d: RomDatFile): string {
    // MAME and its kin: each version is its own set (no "newer version of
    // the same DAT": the choices and collections are per version).
    return `${d.system}|${d.project}|${d.parentClone ? "pc" : ""}${d.versioned ? `|${d.date}` : ""}`.toLowerCase();
  }

  /** The rule's choice of one ROM per game as it is now. */
  #choiceNow(): RomChoice | null {
    const r = this.rule?.rule;
    if (r?.type !== "rom") return null;
    return { oneGame: r.oneGame, regions: r.regions, outsideRegions: r.outsideRegions, onlyRegions: r.onlyRegions, languages: r.languages, kinds: r.kinds, criteria: r.criteria };
  }

  #putChoice(c: RomChoice) {
    const r = this.rule?.rule;
    if (r?.type !== "rom") return;
    Object.assign(r, c);
  }

  /** Keeps the choice under the DAT in use (called as it is changed). */
  rememberChoice() {
    const c = this.#choiceNow();
    const d = this.active;
    if (!c || !d) return;
    const key = Roms.choiceKey(d);
    const all = settings.romChoices ?? {};
    if (JSON.stringify(all[key]) === JSON.stringify(c)) return;
    settings.romChoices = { ...all, [key]: c };
    void saveSettings();
  }

  /** The choice is kept as the one new DATs start with. */
  saveDefaultChoice() {
    const c = this.#choiceNow();
    if (!c) return;
    settings.romChoices = { ...(settings.romChoices ?? {}), [DEFAULT_CHOICE]: c };
    void saveSettings();
  }

  get hasDefaultChoice(): boolean {
    return !!settings.romChoices?.[DEFAULT_CHOICE];
  }

  /** The default choice is put in the rule. Regions this DAT does not
   *  have are dropped (the list is filled again with the DAT's own). */
  loadDefaultChoice(regions: string[]) {
    const c = settings.romChoices?.[DEFAULT_CHOICE];
    if (!c) return;
    const lines = c.regions.split("\n").filter((l) => regions.includes(l.trim()));
    this.#putChoice({ ...c, regions: lines.join("\n") });
  }

  #recallChoice(d: RomDatFile) {
    const all = settings.romChoices ?? {};
    const c = all[Roms.choiceKey(d)] ?? all[DEFAULT_CHOICE];
    // Nothing kept: the regions are filled from the DAT when the choice is
    // opened (see `RomSelect`).
    this.#putChoice(c ?? { oneGame: false, regions: "", outsideRegions: false, onlyRegions: "", languages: "", kinds: "", criteria: "" });
  }

  /** Adds DATs (files, folders of them, zips) to the library: each is
   *  copied into the program's own folder, by project and system, and the
   *  library reads the copy, so the original can be deleted. Says how many
   *  were added and how many files were not DATs. */
  async addToLibrary(paths: string[], keepAll = false): Promise<{ added: number; skipped: number; replaced: number; older: number }> {
    const r = await api.romDatImport(paths, keepAll);
    const now = settings.romLibrary ?? [];
    // A newer DAT took the place of an older one (deleted): whatever named
    // the old one names the new one (the choices stay, see `choiceKey`).
    const gone = new Map(r.replaced);
    settings.romLibrary = [...new Set([...now.filter((l) => !gone.has(l)), ...r.stored.map((s) => s.path)])];
    // The rule that named one of them by the original takes the copy.
    const to = new Map([...r.stored.map((s) => [s.from, s.path] as [string, string]), ...r.replaced]);
    const remap = (s: Step) => {
      if (s.rule.type === "rom") s.rule.dats = s.rule.dats.split("\n").map((l) => to.get(l.trim()) ?? l).join("\n");
    };
    remap(this.rule ?? ({ rule: { type: "" } } as unknown as Step));
    settings.rules?.forEach(remap);
    settings.ruleSets?.forEach((rs) => rs.steps.forEach(remap));
    settings.romCollections?.forEach((c) => remap(c.step));
    await saveSettings();
    return { added: r.stored.length, skipped: r.skipped.length, replaced: r.replaced.length, older: r.skipped.filter(([, k]) => k === "romStoreOlder").length };
  }

  /** The saved collections that name this DAT. */
  collectionsUsing(path: string): RomCollection[] {
    return this.collections.filter((c) => c.step.rule.type === "rom" && c.step.rule.dats.split("\n").some((l) => l.trim() === path));
  }

  /** The library is moved into the program's own folder: every line that is
   *  still outside it is copied there, and the rules and collections that
   *  named the old file name the copy. A copy of the options file is made
   *  first. What no longer exists stays a line that says so. */
  async #migrate() {
    const lines = settings.romLibrary ?? [];
    if (!lines.length) return;
    const dirs = await api.romStoreDir();
    const norm = (p: string) => p.replace(/\\/g, "/");
    const root = `${norm(dirs.dats).replace(/\/$/, "")}/`;
    const outside = lines.filter((l) => !norm(l).startsWith(root));
    if (!outside.length) return;
    const r = await api.romDatImport(outside);
    if (!r.stored.length) return;
    await api.romSettingsBackup().catch(() => "");
    const to = new Map(r.stored.map((s) => [s.from, s.path]));
    const gone = new Set(r.skipped.filter(([, why]) => why === "datNotFound").map(([p]) => p));
    settings.romLibrary = [...new Set([...lines.filter((l) => norm(l).startsWith(root)), ...r.stored.map((s) => s.path), ...outside.filter((l) => gone.has(l))])];
    const remap = (s: Step) => {
      if (s.rule.type === "rom") s.rule.dats = s.rule.dats.split("\n").map((l) => to.get(l.trim()) ?? l).join("\n");
    };
    this.#ctx.steps.forEach(remap);
    settings.rules?.forEach(remap);
    settings.ruleSets?.forEach((rs) => rs.steps.forEach(remap));
    settings.romCollections?.forEach((c) => remap(c.step));
    await saveSettings();
  }

  /** Takes a DAT out of the library: its own line goes; one found through a
   *  folder line turns that line into the folder's other files. The rule
   *  stops using it if it did. */
  removeFromLibrary(f: RomDatFile) {
    const lines = [...(settings.romLibrary ?? [])];
    if (f.inFolder && lines[f.line] !== f.path) {
      const others = this.library.filter((x) => x.line === f.line && x.path !== f.path && !x.error).map((x) => x.path);
      lines.splice(f.line, 1, ...others);
    } else {
      const at = lines.indexOf(f.path);
      if (at >= 0) lines.splice(at, 1);
    }
    settings.romLibrary = lines;
    void saveSettings();
    // The program's own copy goes; a file of the person's never does (the
    // program refuses what is not in its folder).
    void api.romStoreForget(f.path).catch(() => {});
    const step = this.rule;
    if (step?.rule.type === "rom" && step.rule.dats.trim() === f.path) step.rule.dats = "";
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
      return;
    }
    this.#oldChoice();
    // A rule from before the library: its DATs go to the library, and it
    // keeps one only when it named one (the library's choice otherwise).
    const named = this.datFiles.filter((d) => !d.error);
    // Not one the library has already, by itself or in a folder of it.
    const lines = settings.romLibrary ?? [];
    const inFolder = (p: string) => lines.some((l) => p.startsWith(l.endsWith("/") || l.endsWith("\\") ? l : `${l}/`) || p.startsWith(`${l}\\`));
    const missing = paths.filter((p) => !lines.includes(p) && !inFolder(p) && !this.library.some((d) => d.path === p));
    if (missing.length) await this.addToLibrary(missing);
    if (named.length > 1 || paths.length > 1) {
      const step = this.rule;
      if (step?.rule.type === "rom") step.rule.dats = "";
    }
  }

  onProgress(p: { done: number; total: number }) {
    if (this.progress) this.progress = p;
  }

  /** Drops the result of the last exam (its files, totals, report and
   *  missing list). */
  #forgetExam() {
    this.files = {};
    this.totals = null;
    this.overview = null;
    this.missing = [];
  }

  /** Examines the files of the list (the rows) against the rule's DATs. */
  async scan() {
    const step = this.rule;
    if (!step || step.rule.type !== "rom" || this.progress) return;
    if (!step.rule.dats.trim()) {
      await notify({ title: t("rule.rom"), text: t("romNeedDats") });
      return;
    }
    // Every exam starts clean: what an earlier one said is not kept.
    this.#forgetExam();
    const paths = this.#ctx.items.filter((i) => !i.isDir).map((i) => i.path);
    if (!paths.length) {
      // A collection with nothing in its folder has no exam to show.
      const id = this.collectionId;
      if (id && this.collections.some((c) => c.id === id && c.exam)) {
        settings.romCollections = this.collections.map((c) => (c.id === id ? { ...c, exam: null } : c));
        void saveSettings();
      }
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
      this.missing = await api.romMissing().catch(() => []);
      this.#noteExam();
    } catch (e) {
      await notify({ title: t("rule.rom"), text: tError(e) });
    } finally {
      off();
      this.progress = null;
    }
  }

  /** Opens a ROM window, clean: what another one did is not shown in it.
   *  The rewriting of the names inside the archives works out its plan at
   *  once (it has nothing to ask). */
  async openTool(tool: RomTool) {
    if (tool === "report") {
      this.overview = await api.romOverview();
      if (!this.overview) {
        this.#ctx.say(t("romNothing"));
        return;
      }
    }
    this.plan = null;
    this.rebuilt = null;
    this.rebuildError = "";
    this.chdOutcome = null;
    this.patchOutcome = null;
    this.adjustOutcome = null;
    this.playlistOutcome = null;
    this.madeDat = null;
    this.diffText = "";
    this.diffPair = null;
    this.toolMessage = "";
    this.toolError = "";
    this.tool = tool;
  }

  /** Closes the ROM window open (the work under way goes on, with its
   *  progress in the bar below the list). */
  close() {
    this.tool = null;
  }

  /** Forgets the plan shown (its options changed: it no longer says what
   *  the button would do). */
  dropPlan() {
    if (this.progress) return;
    this.plan = null;
    this.rebuilt = null;
    this.rebuildError = "";
  }

  /** The paths of the files of the list (not the folders). */
  #paths() {
    return this.#ctx.items.filter((i) => !i.isDir).map((i) => i.path);
  }

  /** Runs a long piece of work with its progress (`rom-progress`). */
  async #run<T>(work: () => Promise<T>): Promise<T> {
    this.progress = { done: 0, total: 0 };
    const off = await listen<{ done: number; total: number }>("rom-progress", (e) => this.onProgress(e.payload));
    try {
      return await work();
    } finally {
      off();
      this.progress = null;
    }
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

  /** Writes the DATs of what the last scan did not find, into a folder the
   *  person picks; says what was done (null: nothing was picked). */
  async fixdat(): Promise<string | null> {
    const step = this.rule;
    if (!step || step.rule.type !== "rom") return null;
    const dir = await open({ directory: true, title: t("romFixdat") });
    if (!dir || Array.isArray(dir)) return null;
    const done = await api.romFixdat($state.snapshot(step.rule), dir);
    return done.length ? t("romFixdatDone", { n: done.length, dir }) : t("romFixdatNone");
  }

  /** Writes a DAT of a folder, or of the games picked, to the file named;
   *  the games' details from the DAT `inherit` when given. */
  async makeDat(inputs: string[], output: string, options: RomMakeDatOptions, inherit: string | null) {
    if (this.progress) return;
    this.madeDat = null;
    this.toolMessage = this.toolError = "";
    try {
      const r = await this.#run(() => api.romMakeDat(inputs, output, { ...options }, inherit));
      if (r) this.madeDat = { games: r[0], files: r[1] };
      else this.toolMessage = t("romStopped");
    } catch (e) {
      this.toolError = tError(e);
    }
  }

  /** Compares two DATs and keeps what changed, as text. */
  async diff(old: string, next: string) {
    const labels: Record<string, string> = {};
    for (const k of ["romDiffVersions", "romDiffAdded", "romDiffRemoved", "romDiffRenamed", "romDiffChanged", "romDiffSame"] as const) labels[k] = t(k);
    this.diffText = this.toolError = "";
    try {
      this.diffText = await api.romDiff(old, next, labels);
    } catch (e) {
      this.toolError = tError(e);
    }
  }

  /** Works out what a rebuild would make from the files of the list. */
  async planRebuild(options: RomRebuildOptions) {
    const step = this.rule;
    if (!step || step.rule.type !== "rom" || this.progress) return;
    const paths = this.#paths();
    this.dropPlan();
    try {
      this.plan = await this.#run(() => api.romRebuildPlan($state.snapshot(step.rule), paths, { ...options }));
    } catch (e) {
      this.rebuildError = tError(e);
    }
  }

  /** Makes patched copies of the ROMs picked with the patches picked. */
  async runPatch(rom: string, patches: string[], outDir: string | null, fixSums: boolean) {
    if (this.progress || !rom || !patches.length) return;
    this.patchOutcome = null;
    this.toolError = "";
    try {
      this.patchOutcome = await api.romPatch(rom, patches, outDir, fixSums);
    } catch (e) {
      this.toolError = tError(e);
    }
  }

  /** Changes the ROM files picked one by one (restored, trimmed, another order of bytes, a header off or on). */
  async runAdjust(action: RomAdjustAction, inputs: string[], outDir: string | null, replace: boolean) {
    if (this.progress || !inputs.length) return;
    this.adjustOutcome = null;
    this.toolError = "";
    try {
      this.adjustOutcome = await this.#run(() => api.romAdjust(action, inputs, outDir, replace));
    } catch (e) {
      this.toolError = tError(e);
    }
  }

  /** Makes the `.m3u` playlists of the games with several discs in the folders picked. */
  async runPlaylist(inputs: string[]) {
    if (this.progress || !inputs.length) return;
    this.playlistOutcome = null;
    this.toolError = "";
    try {
      this.playlistOutcome = await api.romPlaylist(inputs);
    } catch (e) {
      this.toolError = tError(e);
    }
  }

  /** Runs a CHD action (make, check, take apart, recompress) on the files the person picked. */
  async runChd(action: string, inputs: string[], outDir: string | null, codecs: string | null, kind: string | null, putAway: boolean) {
    if (this.progress || !inputs.length) return;
    this.chdOutcome = null;
    this.toolError = "";
    try {
      this.chdOutcome = await this.#run(() => api.romChd(action, inputs, outDir, codecs || null, kind, putAway));
    } catch (e) {
      this.toolError = tError(e);
    }
  }

  /** Does what the plan shown says (a rebuild, a conversion, a rewriting). */
  async runPlan() {
    if (!this.plan || this.progress) return;
    this.rebuildError = "";
    try {
      this.rebuilt = await this.#run(() => api.romRebuildRun());
      this.plan = null;
      for (const [, why] of this.rebuilt.errors) this.rebuildError = tError(why);
    } catch (e) {
      this.rebuildError = tError(e);
    }
  }

  /** Forgets the files taken out of the list (all, with null). */
  forget(paths: Set<string> | null) {
    this.files = paths ? without(this.files, paths) : {};
    if (!paths) {
      this.totals = null;
      this.missing = [];
    }
  }

  /** The files renamed: what was found follows them. */
  follow(to: (p: string) => string) {
    this.files = moved(this.files, to);
  }

  /** What was found, to put back with Ctrl+Z. */
  snapshot() {
    return { files: this.files, totals: this.totals, missing: this.missing };
  }
  restore(s: ReturnType<Roms["snapshot"]>) {
    this.files = s.files;
    this.totals = s.totals;
    this.missing = s.missing;
  }
}
