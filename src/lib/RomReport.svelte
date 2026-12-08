<script lang="ts">
  // The report of the last ROM scan: the DATs a file of the list is a game
  // of, each with its counts, and (opened one at a time) its games a page
  // at a time: each game as a block with what was found, what is missing
  // (with what to look for it by) and what is left over; the files no DAT
  // knows and the repeated ones listed by folder (the path once, then
  // names). It only shows what Rust made (`rom`, and cuts the pages); the
  // renaming itself is done from the list, by the ROM rule.
  import { save } from "@tauri-apps/plugin-dialog";
  import Icon from "./Icon.svelte";
  import { api } from "./api";
  import { t, tError, LOCALES, type Key } from "./i18n";
  import { dialog } from "./modal";
  import { baseName } from "./page/common";
  import { PAGE, PAGE_CAP, type Roms } from "./page/roms.svelte";
  import { settings } from "./settings.svelte";
  import type { RomEntry, RomExpected, RomGroup, RomListKind, RomPlace, RomShow, RomState, RomVerdict } from "./types";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  type Tab = "games" | "unknown" | "repeated" | "sets" | "other";
  let tab = $state<Tab>("games");
  let withDescription = $state(false);
  let message = $state("");
  let failed = $state(false);

  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);
  const r = $derived(roms.overview);
  const sum = $derived(r?.totals);

  /** Tells how an export went. */
  function told(ok: boolean, text: string) {
    message = text;
    failed = !ok;
  }

  async function exportReport(format: "txt" | "csv" | "json") {
    try {
      const path = await roms.exportReport(format);
      if (path) told(true, `${t("romExported")} ${baseName(path)}`);
    } catch (e) {
      told(false, tError(e));
    }
  }

  async function exportList(which: "present" | "missing") {
    const path = await save({ title: t(which === "present" ? "romExportPresent" : "romExportMissing"), defaultPath: roms.exportName(which, "txt") });
    if (!path) return;
    try {
      await api.romExport(which, withDescription, path);
      told(true, t("romExported"));
    } catch (e) {
      told(false, tError(e));
    }
  }

  /** Writes a DAT of what is missing (for each DAT with something missing). */
  async function fixdat() {
    try {
      const said = await roms.fixdat();
      if (said) told(true, said);
    } catch (e) {
      told(false, tError(e));
    }
  }

  /** The mark of a game in the choice of one per family (none for the kept one). */
  const pickText = (p: import("./types").RomPick): { text: string; tip: string } | null =>
    typeof p === "object"
      ? { text: `↑ ${t("romRowBetter")}`, tip: t("romRowBetterTip", { ideal: p.better }) }
      : p === "outside"
        ? { text: `○ ${t("romRowOutside")}`, tip: t("romRowOutsideTip") }
        : null;
  const verdictText = (v: RomVerdict) => t(`romVerdict${v[0].toUpperCase()}${v.slice(1)}` as Key);
  const stateText = (s: RomState) => t(`romState${s[0].toUpperCase()}${s.slice(1)}` as Key);
  const hintText = (h: string | null) => (h === "otherSize" ? t("romHintOtherSize") : h === "otherContent" ? t("romHintOtherContent") : "");
  const mark: Record<RomState, string> = { ok: "✓", wrongName: "~", caseOnly: "~", badDump: "!", missing: "✗", noDump: "·", mia: "·" };

  /** The file of a place, by its name (the whole path as the tip). */
  const fileOf = (p: RomPlace) => (p.inner ? `${baseName(p.path)} → ${p.inner}` : baseName(p.path));
  /** What to look for a missing file by. */
  function lookFor(x: RomExpected | undefined) {
    if (!x) return "";
    const parts = [x.size != null ? `${t("romExpSize")} ${num(x.size)}` : "", x.crc32 && `CRC32 ${x.crc32}`, x.md5 && `MD5 ${x.md5}`, x.sha1 && `SHA-1 ${x.sha1}`];
    return parts.filter(Boolean).join(" · ");
  }
  /** The folders a game's files are in, each once. */
  const dirsOf = (e: RomEntry) => [...new Set(e.items.flatMap((i) => i.found.map((p) => p.path.replace(/[\\/][^\\/]*$/, ""))))];

  // ----------------------------------------------------------- the games

  /** The DAT whose games are listed (one at a time: the page stays small), and what was asked of it. */
  let open = $state<number | null>(null);
  let search = $state("");
  let games = $state<{ entries: RomEntry[]; total: number; loading: boolean }>({ entries: [], total: 0, loading: false });
  /** Each answer says which request it is for: a late one for an old request is dropped. */
  let seq = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  /** Asks for the games of the open DAT from `offset` (0: from the start, else added to the list). */
  async function load(offset: number) {
    if (open === null) return;
    const mine = ++seq;
    games.loading = true;
    try {
      const page = await api.romGames(open, $state.snapshot(roms.show), search.trim(), offset, PAGE);
      if (mine !== seq) return;
      games = { entries: offset ? [...games.entries, ...page.entries] : page.entries, total: page.total, loading: false };
    } catch (e) {
      if (mine !== seq) return;
      games.loading = false;
      told(false, tError(e));
    }
  }

  /** Asks again from the start, once the person stops clicking or typing. */
  function later() {
    clearTimeout(timer);
    games.loading = true;
    timer = setTimeout(() => load(0), 250);
  }

  function toggleDat(index: number) {
    clearTimeout(timer);
    open = open === index ? null : index;
    search = "";
    games = { entries: [], total: 0, loading: open !== null };
    if (open !== null) load(0);
  }

  function setShow(key: keyof RomShow, value: boolean) {
    roms.show[key] = value;
    if (open !== null) later();
  }

  // A scan with a single DAT: its games are there at once.
  $effect(() => {
    if (r && r.dats.length === 1 && open === null && !games.loading && games.entries.length === 0) toggleDat(r.dats[0].index);
  });

  /** What each DAT has, as a line. */
  const counts = (d: { complete: number; partial: number; absent: number }) =>
    t("romDatCounts", { c: num(d.complete), p: num(d.partial), a: num(d.absent) });

  // ------------------------------------------------------- lists of files

  type ListState = { groups: RomGroup[]; sets: RomGroup[][]; total: number; loaded: number; loading: boolean; started: boolean };
  const empty = (): ListState => ({ groups: [], sets: [], total: 0, loaded: 0, loading: false, started: false });
  let lists = $state<Record<RomListKind, ListState>>({ unknown: empty(), repeated: empty(), ambiguous: empty(), unreadable: empty(), ignored: empty(), left: empty(), changed: empty(), sets: empty() });

  /** Adds the next page of a list. */
  async function more(kind: RomListKind) {
    const l = lists[kind];
    if (l.loading) return;
    l.loading = true;
    l.started = true;
    try {
      const page = await api.romList(kind, l.loaded, PAGE);
      l.total = page.total;
      l.groups = mergeGroups(l.groups, page.groups);
      l.sets = [...l.sets, ...page.sets];
      // The repeated are counted in copies (the file kept of each is not one).
      l.loaded += kind === "repeated"
        ? page.sets.flat().reduce((n, g) => n + g.files.filter((f) => f.why !== "kept").length, 0)
        : page.groups.reduce((n, g) => n + g.files.length, 0);
    } catch (e) {
      told(false, tError(e));
    } finally {
      l.loading = false;
    }
  }

  /** A folder cut by a page goes on, under the same path, in the next. */
  function mergeGroups(a: RomGroup[], b: RomGroup[]): RomGroup[] {
    if (a.length && b.length && a[a.length - 1].dir === b[0].dir) {
      return [...a.slice(0, -1), { dir: a[a.length - 1].dir, files: [...a[a.length - 1].files, ...b[0].files] }, ...b.slice(1)];
    }
    return [...a, ...b];
  }

  // A list opens with its first page.
  $effect(() => {
    const kinds: RomListKind[] = tab === "unknown" ? ["unknown"] : tab === "repeated" ? ["repeated"] : tab === "sets" ? ["sets"] : tab === "other" ? ["changed", "ambiguous", "unreadable", "left", "ignored"] : [];
    for (const k of kinds) {
      const n = r ? r[k] : 0;
      if (n && !lists[k].started) more(k);
    }
  });

  /** The words that say why a file is on a list. */
  const WHY: Record<string, Key> = { exists: "romLeftExists", incomplete: "romSetIncomplete", surplus: "romSetSurplus", repeatedSet: "romSetRepeated", unneeded: "romSetUnneeded", kept: "romCopyKept", copy: "romCopyDiscarded" };
  const whyKey = (why: string): Key => WHY[why] ?? "romLeftRepeated";
  const otherCount = $derived(r ? (r.changed ?? 0) + r.ambiguous + r.unreadable + r.ignored + r.left : 0);
  const idleLine = $derived(sum && sum.idleDats ? t("romIdleDats", { dats: num(sum.idleDats), games: num(sum.idleGames) }) : "");
  const sectionTitle: Record<string, Key> = { changed: "romChangedTitle", ambiguous: "romAmbiguous", unreadable: "romUnreadable", left: "romCountLeft", ignored: "romIgnoredTitle" };
</script>

{#snippet folders(groups: RomGroup[])}
  {#each groups as g, gi (gi)}
    <div class="folder">
      <div class="dir" title={g.dir}>{g.dir}</div>
      <ul class="names">
        {#each g.files as f, fi (fi)}
          <li>{f.inner ? `${f.name} → ${f.inner}` : f.name}{#if f.hint && f.hint !== "none"}<small class="muted"> — {hintText(f.hint)}{f.named ? ` (${f.named})` : ""}</small>{:else if f.why}<small class="muted">{f.named ? ` → ${f.named}` : ""} ({t(whyKey(f.why))})</small>{/if}
            {#if f.detail?.length}<ul class="detail">{#each f.detail as d (d)}<li><small class="mono">{d}</small></li>{/each}</ul>{/if}</li>
        {/each}
      </ul>
    </div>
  {/each}
{/snippet}

{#snippet moreButton(kind: RomListKind)}
  {@const l = lists[kind]}
  {#if l.loading}<p class="muted small">{t("romLoading")}</p>
  {:else if l.loaded < l.total}
    {#if l.loaded >= PAGE_CAP}
      <p class="muted small">{t("romPageCap", { n: num(l.loaded), total: num(l.total) })}</p>
    {:else}
      <button onclick={() => more(kind)}>{t("romMore", { n: num(l.total - l.loaded) })}</button>
    {/if}
  {/if}
{/snippet}

{#snippet game(e: RomEntry)}
  {@const dirs = dirsOf(e)}
  <details class="game" open={e.verdict === "partial"}>
    <summary><span class="badge {e.verdict}">{verdictText(e.verdict)}</span>{#if e.pick}{@const p = pickText(e.pick)}{#if p}<span class="badge pick" title={p.tip}>{p.text}</span>{/if}{/if} {e.name}{#if e.description && e.description !== e.name}<small class="muted">{" — " + e.description}</small>{/if}{#if e.verdict === "absent" && e.files}<small class="muted">{" · " + t("romFilesInGame", { n: num(e.files) })}</small>{/if}</summary>
    {#if dirs.length}<div class="where muted" title={dirs.join("\n")}>{t("romPlaceIn", { dir: dirs.join(" · ") })}</div>{/if}
    <ul class="items">
      {#each e.items as it, ii (ii)}
        <li class={it.state}>
          <span class="mark" aria-label={stateText(it.state)}>{mark[it.state]}</span>
          <span class="item">{it.name}</span>
          <small class="muted">{stateText(it.state)}</small>
          {#if it.state === "missing" && it.expect}<small class="expect">{t("romExpect", { what: lookFor(it.expect) })}</small>{/if}
          {#each it.found as p, pi (pi)}<small class="muted file" title={p.path}> ← {fileOf(p)}</small>{/each}
        </li>
      {/each}
      {#each e.extras ?? [] as p, pi (pi)}
        <li class="leftover"><span class="mark" aria-label={t("romLeftover")}>+</span> <span class="item">{fileOf(p)}</span> <small class="muted" title={p.path}>{t("romLeftover")}</small></li>
      {/each}
    </ul>
  </details>
{/snippet}

<div class="overlay">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="modal lg rom" use:dialog onclick={(e) => e.stopPropagation()}>
    <header class="modal-head">
      <h2>{t("romReportTitle")}</h2>
      <button class="icon close" title={t("close")} aria-label={t("close")} onclick={onclose}><Icon name="x" size={18} /></button>
    </header>

    <div class="body">
      {#if r && sum}
        <div class="summary" aria-label={t("romReportSummary")}>
          <span class="chip ok">{t("romCountComplete", { n: num(sum.complete) })}</span>
          <span class="chip warn">{t("romCountPartial", { n: num(sum.partial) })}</span>
          <span class="chip">{t("romCountAbsent", { n: num(sum.absent) })}</span>
        </div>
        <!-- The files, each counted once by what renaming does with them
             (the list's totals and the Game card say the same). -->
        <div class="summary" aria-label={t("romCountFiles", { n: num(sum.lots.files) })}>
          <span class="chip">{t("romCountFiles", { n: num(sum.lots.files) })}</span>
          <span class="chip ok">{t("romCountIdentified", { n: num(sum.lots.kept) })}</span>
          {#each [["romCountRepeated", sum.lots.repeated], ["romCountUnknown", sum.lots.unknown], ["romCountOutsideFiles", sum.lots.outside], ["romCountHeld", sum.lots.held], ["romCountPending", sum.lots.pending]] as const as [k, n] (k)}
            {#if n || k === "romCountRepeated" || k === "romCountUnknown"}<span class="chip">{t(k, { n: num(n) })}</span>{/if}
          {/each}
          {#if r.changed}<span class="chip bad" title={t("romChangedTip")}>⚠ {t("romCountChanged", { n: num(r.changed) })}</span>{/if}
          {#if sum.badDumps}<span class="chip warn">{t("romCountBad", { n: num(sum.badDumps) })}</span>{/if}
          {#if sum.oneGame}
            <span class="chip" title={t("romCountOneGameTip")}>{t("romCountOneGame")}</span>
            {#if sum.upgrades}<span class="chip warn">↑ {t("romCountUpgrades", { n: num(sum.upgrades) })}</span>{/if}
          {:else if sum.narrowed}
            <span class="chip" title={t("romCountNarrowedTip")}>{t("romCountNarrowed")}</span>
          {/if}
          {#if (sum.oneGame || sum.narrowed) && sum.outside}<span class="chip">○ {t("romCountOutside", { n: num(sum.outside) })}</span>{/if}
        </div>
        {#if idleLine}<p class="muted small">{idleLine}</p>{/if}
        <div class="exports">
          <div class="row">
            <span class="muted label">{t("romExportReportLabel")}</span>
            <button disabled={!!roms.exporting} onclick={() => exportReport("txt")}>TXT</button>
            <button disabled={!!roms.exporting} onclick={() => exportReport("csv")}>CSV</button>
            <button disabled={!!roms.exporting} onclick={() => exportReport("json")}>JSON</button>
          </div>
          <div class="row">
            <span class="muted label">{t("romExportLists")}</span>
            <button onclick={() => exportList("present")}>{t("romExportPresent")}</button>
            <button onclick={() => exportList("missing")}>{t("romExportMissing")}</button>
            <label class="check"><input type="checkbox" bind:checked={withDescription} />{t("romExportDesc")}</label>
            <button onclick={fixdat} title={t("romFixdatHint")}>{t("romFixdat")}</button>
          </div>
          {#if roms.exporting}<p class="muted small" role="status">{t("romExporting", { done: num(roms.exporting.done), total: num(roms.exporting.total) })}</p>{/if}
          {#if message}<p class="small" class:error={failed} role="status">{message}</p>{/if}
        </div>

        <nav class="tabs" aria-label={t("romReportTitle")}>
          {#each [["games", "romTabGames", sum.games], ["unknown", "romTabUnknown", r.unknown], ["repeated", "romTabRepeated", r.repeated], ...(r.sets || sum.setsOk ? [["sets", "romListSets", r.sets]] : []), ["other", "romTabOther", otherCount]] as [Tab, Key, number][] as [id, label, n] (id)}
            <button class:on={tab === id} aria-current={tab === id ? "page" : undefined} onclick={() => (tab = id)}>{t(label)}<span class="n">{num(n)}</span></button>
          {/each}
        </nav>

        {#if tab === "games"}
          <div class="row">
            <span class="muted small">{t("romShowLabel")}</span>
            <label class="check"><input type="checkbox" checked={roms.show.complete} onchange={(e) => setShow("complete", e.currentTarget.checked)} />{t("romShowComplete")}</label>
            <label class="check"><input type="checkbox" checked={roms.show.partial} onchange={(e) => setShow("partial", e.currentTarget.checked)} />{t("romShowPartial")}</label>
            <label class="check"><input type="checkbox" checked={roms.show.absent} onchange={(e) => setShow("absent", e.currentTarget.checked)} />{t("romShowAbsent")}</label>
          </div>
          {#if !r.dats.length}<p class="muted">{t("romNoDatWithFiles")}</p>{/if}
          {#each r.dats as d (d.index)}
            <div class="dat">
              <button class="dat-head" aria-expanded={open === d.index} onclick={() => toggleDat(d.index)}>
                <span class="caret">{open === d.index ? "▾" : "▸"}</span>
                <strong>{d.name}</strong>
                <small class="muted">{counts(d)}</small>
              </button>
              {#if open === d.index}
                <div class="dat-body">
                  <input type="search" class="find" placeholder={t("romSearchGames")} aria-label={t("romSearchGames")} bind:value={search} oninput={later} />
                  {#if games.loading && !games.entries.length}
                    <p class="muted small" role="status">{t("romLoading")}</p>
                  {:else if !games.total}
                    <p class="muted">{t("romNoGamesSel", { c: num(d.complete), p: num(d.partial), a: num(d.absent) })}</p>
                  {:else}
                    {#each games.entries as e, ei (ei)}{@render game(e)}{/each}
                    {#if games.loading}
                      <p class="muted small" role="status">{t("romLoading")}</p>
                    {:else if games.entries.length < games.total}
                      {#if games.entries.length >= PAGE_CAP}
                        <p class="muted small">{t("romPageCap", { n: num(games.entries.length), total: num(games.total) })}</p>
                      {:else}
                        <button onclick={() => load(games.entries.length)}>{t("romMore", { n: num(games.total - games.entries.length) })}</button>
                      {/if}
                    {/if}
                  {/if}
                </div>
              {/if}
            </div>
          {/each}
        {:else if tab === "unknown"}
          {@render folders(lists.unknown.groups)}
          {@render moreButton("unknown")}
        {:else if tab === "sets"}
          <p class="small muted">{t("romSetsSummary", { ok: num(sum.setsOk), bad: num(sum.setsBad) })}</p>
          {@render folders(lists.sets.groups)}
          {@render moreButton("sets")}
        {:else if tab === "repeated"}
          {#each lists.repeated.sets as set, i (i)}
            <div class="set">{@render folders(set)}</div>
          {/each}
          {@render moreButton("repeated")}
        {:else}
          {#each ["changed", "ambiguous", "unreadable", "left", "ignored"] as const as kind (kind)}
            {#if r[kind]}
              <h4>{t(sectionTitle[kind], { n: num(r[kind]) })}{kind === "ignored" ? ` (${num(r[kind])})` : ""}</h4>
              {@render folders(lists[kind].groups)}
              {@render moreButton(kind)}
            {/if}
          {/each}
        {/if}
      {/if}
    </div>

    <div class="modal-foot"><button onclick={onclose}>{t("close")}</button></div>
  </div>
</div>

<style>
  .rom { height: min(760px, 90vh); max-height: none; overflow: hidden; }
  .body { flex: 1; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 12px; padding-right: 6px; }
  h2 { margin: 0; font-size: var(--fs-lg); }
  h4 { margin: 8px 0 2px; font-size: var(--fs-md); }
  .muted { color: var(--muted); }
  .small { font-size: var(--fs-sm); margin: 0; }
  .error { color: var(--danger); }
  .row { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
  .spacer { flex: 1; }
  .check { display: inline-flex; align-items: center; gap: 6px; }
  .summary { display: flex; flex-wrap: wrap; gap: 6px; }
  .exports { display: flex; flex-direction: column; gap: 6px; padding: 8px 10px; border: 1px solid var(--row-line); border-radius: 6px; }
  .exports .label { min-width: 9em; font-size: var(--fs-sm); }
  .chip { padding: 1px 9px; border-radius: 10px; font-size: var(--fs-sm); background: var(--surface-2); color: var(--muted); }
  .chip.ok { background: var(--success-soft); color: var(--success); }
  .chip.warn { background: var(--accent-soft); color: var(--accent); }
  .chip.bad { background: var(--danger-soft, var(--surface-2)); color: var(--danger); font-weight: 600; }
  .folder { margin-bottom: 8px; }
  .dir { font-size: var(--fs-sm); color: var(--muted); overflow-wrap: anywhere; border-bottom: 1px solid var(--row-line); padding-bottom: 2px; }
  .detail { margin: 0 0 4px 16px; padding: 0; list-style: none; }
  .names { list-style: none; margin: 2px 0 0 14px; padding: 0; }
  .names li { overflow-wrap: anywhere; padding: 1px 0; }
  .set { margin-bottom: 8px; border-left: 3px solid var(--accent); padding-left: 8px; }
  details > summary { cursor: pointer; font-weight: 600; }
  .game { margin-bottom: 2px; }
  .where { margin: 2px 0 0 18px; font-size: var(--fs-sm); overflow-wrap: anywhere; }
  .items { margin: 4px 0 6px 18px; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 2px; }
  .items li { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 8px; }
  .mark { display: inline-block; width: 1.2em; text-align: center; font-weight: 700; }
  .items li.ok .mark { color: var(--success); }
  .items li.missing .mark, .items li.missing .item { color: var(--danger); }
  .items li.noDump .mark, .items li.noDump .item, .items li.mia .mark, .items li.mia .item { color: var(--muted); }
  .items li.wrongName .mark, .items li.caseOnly .mark, .items li.badDump .mark, .items li.leftover .mark { color: var(--warning, var(--accent)); }
  .expect { font-family: var(--mono, monospace); color: var(--muted); overflow-wrap: anywhere; }
  .file { overflow-wrap: anywhere; }
  .badge { display: inline-block; min-width: 72px; padding: 0 6px; border-radius: 9px; font-size: var(--fs-xs); text-align: center; background: var(--surface-2); color: var(--muted); }
  .badge.complete { background: var(--success-soft); color: var(--success); }
  .badge.partial { background: var(--accent-soft); color: var(--accent); }
  .badge.pick { margin-left: 4px; min-width: 0; }
  .tabs { display: flex; gap: 2px; border-bottom: 1px solid var(--row-line); }
  .tabs button { border: none; background: none; color: var(--muted); border-radius: 6px 6px 0 0; }
  .tabs button.on { background: var(--accent-soft); color: var(--accent); font-weight: 600; }
  .tabs .n { margin-left: 6px; font-size: var(--fs-xs); opacity: 0.8; font-variant-numeric: tabular-nums; }
  .dat { border: 1px solid var(--row-line); border-radius: 6px; }
  .dat-head { display: flex; align-items: baseline; gap: 8px; width: 100%; text-align: left; border: none; background: none; padding: 6px 8px; }
  .dat-head .caret { width: 1em; color: var(--muted); }
  .dat-body { padding: 4px 10px 8px 10px; border-top: 1px solid var(--row-line); display: flex; flex-direction: column; gap: 4px; }
  .find { width: 100%; max-width: 360px; }
</style>
