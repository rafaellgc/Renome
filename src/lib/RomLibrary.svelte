<script lang="ts">
  // The DAT library: every DAT the person added (files, or folders of
  // them), read once, and how many files of the list each one knows. The
  // Game rule uses one DAT at a time: it is chosen here. Making a DAT of a
  // folder and comparing two DATs are here too. The reading is Rust's
  // (`rom::library`).
  import { open } from "@tauri-apps/plugin-dialog";
  import Icon from "./Icon.svelte";
  import RomDialog from "./RomDialog.svelte";
  import { api } from "./api";
  import { confirm } from "./dialogs.svelte";
  import { t, LOCALES } from "./i18n";
  import { baseName } from "./page/common";
  import { settings } from "./settings.svelte";
  import { Roms } from "./page/roms.svelte";
  import type { RomDatFile } from "./types";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  let search = $state("");
  let notice = $state("");
  let working = $state(false);
  /** Every version added is kept (MAME and its kin always are). */
  let keepAll = $state(false);
  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);

  const good = $derived(roms.library.filter((d) => !d.error));
  const bad = $derived(roms.library.filter((d) => d.error));
  const shown = $derived.by(() => {
    const q = search.trim().toLowerCase();
    return q ? good.filter((d) => `${d.name} ${d.system} ${d.project} ${baseName(d.path)}`.toLowerCase().includes(q)) : good;
  });
  /** DATs of each system, to say when there is more than one. */
  const bySystem = $derived.by(() => {
    const m = new Map<string, RomDatFile[]>();
    for (const d of good) {
      const k = d.system.toLowerCase();
      m.set(k, [...(m.get(k) ?? []), d]);
    }
    return m;
  });
  /** The newest DAT of a system and project, when there are several. */
  const newest = $derived.by(() => {
    const out = new Set<string>();
    for (const list of bySystem.values()) {
      const byProject = new Map<string, RomDatFile[]>();
      // One project's DATs of one kind (with parent/clone or not): versions of one DAT.
      for (const d of list) byProject.set(`${d.project}|${d.parentClone}`, [...(byProject.get(`${d.project}|${d.parentClone}`) ?? []), d]);
      for (const same of byProject.values()) {
        if (same.length < 2) continue;
        const top = [...same].sort((a, b) => b.date.localeCompare(a.date))[0];
        if (top.date) out.add(top.path);
      }
    }
    return out;
  });
  const knowing = $derived(shown.filter((d) => (roms.knownBy(d.path) ?? 0) > 0).sort((a, b) => (roms.knownBy(b.path) ?? 0) - (roms.knownBy(a.path) ?? 0)));
  const others = $derived(shown.filter((d) => !(roms.knownBy(d.path) ?? 0)).sort((a, b) => a.system.localeCompare(b.system) || b.date.localeCompare(a.date)));
  const candidates = $derived(new Set(roms.recognition?.candidates ?? []));
  /** The DAT that knows most of the list (its button stands out). */
  const best = $derived(roms.recognition?.candidates[0] ?? "");
  const pct = $derived(roms.recognizing ? (roms.recognizing.total ? Math.floor((roms.recognizing.done / roms.recognizing.total) * 100) : 0) : null);

  async function add(folder: boolean) {
    const picked = await open({
      directory: folder,
      multiple: true,
      ...(folder ? {} : { filters: [{ name: "DAT", extensions: ["dat", "xml", "zip"] }] }),
      title: t(folder ? "romAddDatFolder" : "romAddDat"),
    });
    if (!picked) return;
    const paths = Array.isArray(picked) ? picked : [picked];
    notice = "";
    working = true;
    try {
      const r = await roms.addToLibrary(paths, keepAll);
      notice = t("romDatsCopied", { n: r.added }) + (r.replaced ? ` ${t("romDatsReplaced", { n: r.replaced })}` : "") + (r.older ? ` ${t("romDatsOlder", { n: r.older })}` : "") + (r.skipped > r.older ? ` ${t("romDatsSkipped", { n: r.skipped - r.older })}` : "");
    } finally {
      working = false;
    }
  }

  /** Takes a DAT out of the library, after saying which collections name it. */
  async function remove(d: RomDatFile) {
    const used = roms.collectionsUsing(d.path);
    if (used.length) {
      const ok = await confirm({ title: t("romRemoveItem"), text: t("romRemoveUsed", { names: used.map((c) => c.name).join(", ") }), ok: t("romRemoveItem"), cancel: t("cancel"), danger: true });
      if (!ok) return;
    }
    roms.removeFromLibrary(d);
  }

  function use(d: RomDatFile) {
    const was = roms.active;
    roms.useDat(d.path);
    // Another version of the same system and project: show what changed.
    if (was && was.path !== d.path && Roms.choiceKey(was) === Roms.choiceKey(d)) {
      void roms.openUpdate(was.path, d.path);
      return;
    }
    onclose();
  }
</script>

{#snippet row(d: RomDatFile)}
  {@const n = roms.knownBy(d.path)}
  {@const inUse = roms.active?.path === d.path}
  {@const same = bySystem.get(d.system.toLowerCase())?.length ?? 1}
  <li class:inuse={inUse} class:candidate={candidates.has(d.path) && !inUse}>
    <div class="what">
      <span class="name" title={d.path}>{d.name}</span>
      <small class="muted">
        {[d.project, d.date, t("romDatGames", { n: d.games })].filter(Boolean).join(" · ")}
        {#if d.parentClone}<span class="tag">{t("romLibraryParentClone")}</span>{/if}
        {#if d.sharing}<span class="tag">{t("romLibrarySharing")}</span>{/if}
        {#if same > 1}<span class="tag warn">{t("romLibrarySameSystem", { n: same })}</span>{/if}
        {#if newest.has(d.path)}<span class="tag ok">{t("romLibraryNewest")}</span>{/if}
      </small>
    </div>
    {#if n}<span class="count">{t("romLibraryKnows", { n: num(n) })}</span>{/if}
    {#if inUse}
      <span class="inuse-tag">✓ {t("romLibraryInUse")}</span>
    {:else}
      <button class:primary={best === d.path} onclick={() => use(d)}>{t("romLibraryUse")}</button>
    {/if}
    <button class="icon" title={t("romRemoveItem")} aria-label={t("romRemoveItem")} onclick={() => remove(d)}><Icon name="x" size={14} /></button>
  </li>
{/snippet}

<RomDialog title={t("romLibraryTitle")} hint={t("romLibraryHint")} wide {onclose}>
  <div class="row">
    <button disabled={working} onclick={() => add(false)}>{t("romAddDat")}</button>
    <button disabled={working} onclick={() => add(true)}>{t("romAddDatFolder")}</button>
    <button onclick={() => api.romOpenStore("dats").catch((e) => (notice = String(e)))}>{t("romOpenFolder")}</button>
    <span class="grow"></span>
    <button onclick={() => roms.openTool("makeDat")}>{t("romMakeDat")}</button>
    <button onclick={() => roms.openTool("diff")}>{t("romDiffDats")}</button>
  </div>
  <label class="check" title={t("romKeepVersionsHint")}>
    <input type="checkbox" bind:checked={keepAll} />
    <span>{t("romKeepVersions")}<small>{t("romKeepVersionsHint")}</small></span>
  </label>
  {#if notice}<p class="muted small">{notice}</p>{/if}

  <div class="row status">
    {#if pct !== null}
      <span role="status">{t("romDatRecognizing", { p: pct })}</span>
      <button onclick={() => api.stopSearch()}>{t("stop")}</button>
    {:else if roms.recognition}
      <span role="status">{t("romLibraryKnown", { n: num(roms.recognition.known), total: num(roms.recognition.files) })}</span>
      <button class="link" onclick={() => roms.recognizeAgain()}>{t("romLibraryAgain")}</button>
    {:else if !good.length}
      <span>{t("romDatEmpty")}</span>
    {/if}
  </div>

  {#if good.length > 5}<input type="search" bind:value={search} placeholder={t("romDatFilter")} aria-label={t("romDatFilter")} spellcheck="false" />{/if}

  {#if knowing.length}
    <h3>{t("romLibraryKnowing")}</h3>
    <ul class="dats">{#each knowing as d (d.path)}{@render row(d)}{/each}</ul>
  {/if}
  {#if others.length}
    <details open={!knowing.length}>
      <summary>{t("romLibraryOthers", { n: num(others.length) })}</summary>
      <ul class="dats">{#each others as d (d.path)}{@render row(d)}{/each}</ul>
    </details>
  {/if}
  {#if search && !shown.length}<p class="muted">{t("romDatNoMatch")}</p>{/if}
  {#if bad.length}
    <details>
      <summary class="error">{t("romLibraryBad", { n: num(bad.length) })}</summary>
      <ul class="dats">
        {#each bad as d (d.path)}
          <li><div class="what"><span class="name" title={d.path}>{baseName(d.path)}</span><small class="error">{t(d.error as never)}</small></div>
            <button class="icon" title={t("romRemoveItem")} aria-label={t("romRemoveItem")} onclick={() => remove(d)}><Icon name="x" size={14} /></button></li>
        {/each}
      </ul>
    </details>
  {/if}
</RomDialog>

<style>
  h3 { margin: 4px 0 0; font-size: var(--fs-sm); color: var(--muted); font-weight: 600; text-transform: uppercase; letter-spacing: 0.04em; }
  details > summary { cursor: pointer; font-size: var(--fs-sm); color: var(--muted); font-weight: 600; }
  .status { font-size: var(--fs-sm); color: var(--muted); min-height: 30px; }
  .link { height: auto; padding: 0; border: none; background: none; color: var(--accent); }
  .link:hover:not(:disabled) { background: none; text-decoration: underline; }
  .dats { list-style: none; margin: 6px 0 0; padding: 0; display: flex; flex-direction: column; gap: 2px; max-height: 22rem; overflow-y: auto; }
  .dats li { display: flex; align-items: center; gap: 8px; padding: 4px 6px; border-radius: 6px; border: 1px solid transparent; }
  .dats li:hover { background: var(--hover); }
  .dats li.inuse { border-color: var(--success); background: var(--success-soft); }
  .dats li.candidate { border-color: var(--warning, #c98a00); }
  .what { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .what small { font-size: var(--fs-xs); }
  .tag { margin-left: 6px; padding: 0 6px; border-radius: 8px; background: var(--surface-2); color: var(--muted); }
  .tag.warn { color: var(--warn-text); }
  .tag.ok { color: var(--success); }
  .count { font-size: var(--fs-sm); color: var(--text); white-space: nowrap; font-variant-numeric: tabular-nums; }
  .inuse-tag { color: var(--success); font-weight: 600; font-size: var(--fs-sm); white-space: nowrap; }
  label.check { display: flex; flex-direction: row; align-items: flex-start; gap: 6px; color: var(--text); font-size: var(--fs-sm); }
  label.check > input { margin-top: 2px; flex: none; }
  label.check small { display: block; color: var(--muted); font-size: var(--fs-xs); }
</style>
