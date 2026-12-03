<script lang="ts">
  // The track sheets (`.cue`, `.gdi`) the program keeps: each folder or zip
  // added is copied into the program's own library, by project and system,
  // so the original can be deleted. A game that lacks only its sheet gets
  // the right one when the list is renamed (found by what the sheet holds).
  import { open } from "@tauri-apps/plugin-dialog";
  import RomDialog from "./RomDialog.svelte";
  import { api } from "./api";
  import { confirm } from "./dialogs.svelte";
  import { t, LOCALES } from "./i18n";
  import { settings } from "./settings.svelte";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  type Set = { project: string; system: string; path: string; cue: number; gdi: number };
  type Summary = { wanted: number; found: number };
  let sets = $state<Set[]>([]);
  let summary = $state<Summary | null>(null);
  let reading = $state(false);
  let working = $state(false);
  let notice = $state("");

  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);
  const rom = $derived(roms.rule?.rule.type === "rom" ? roms.rule.rule : null);

  let run = 0;
  async function read() {
    const mine = ++run;
    reading = true;
    try {
      const list = await api.romSheetSets();
      if (mine === run) sets = list;
      if (rom) {
        const s = await api.romSheetsSummary($state.snapshot(rom));
        if (mine === run) summary = s;
      }
    } catch {
      if (mine === run) summary = null;
    } finally {
      if (mine === run) reading = false;
    }
  }
  $effect(() => {
    rom?.dats;
    void read();
  });

  async function add(folder: boolean) {
    const picked = await open({
      directory: folder,
      multiple: true,
      ...(folder ? {} : { filters: [{ name: ".cue .gdi .zip", extensions: ["cue", "gdi", "zip"] }] }),
      title: t(folder ? "romSheetsAddFolder" : "romSheetsAddFiles"),
    });
    if (!picked) return;
    working = true;
    notice = "";
    try {
      const r = await api.romSheetsImport(Array.isArray(picked) ? picked : [picked]);
      notice = t("romSheetsCopied", { n: num(r.copied), same: num(r.reused) });
      await read();
    } catch (e) {
      notice = String(e);
    } finally {
      working = false;
    }
  }

  async function remove(s: Set) {
    const ok = await confirm({ title: t("romSheetsTitle"), text: t("romSheetsRemoveAsk", { name: `${s.project} / ${s.system}` }), ok: t("romSheetsRemove"), cancel: t("cancel"), danger: true });
    if (!ok) return;
    await api.romStoreForget(s.path).catch(() => {});
    await read();
  }

  const pct = $derived(summary && summary.wanted ? Math.floor((summary.found / summary.wanted) * 100) : 0);
</script>

<RomDialog title={t("romSheetsTitle")} hint={t("romSheetsHint")} wide {onclose}>
  <h4>{t("romSheetsFolders")}</h4>
  {#if !sets.length}
    <p class="muted">{t("romSheetsEmpty")}</p>
  {:else}
    <ul class="places">
      {#each sets as s (s.path)}
        <li>
          <div class="what">
            <span><b>{s.system}</b> <small class="muted">{s.project}</small></span>
            <small class="muted">{t("romSheetsCount", { cue: num(s.cue), gdi: num(s.gdi) })}</small>
          </div>
          <button onclick={() => remove(s)}>{t("romSheetsRemove")}</button>
        </li>
      {/each}
    </ul>
  {/if}
  <div class="row">
    <button class="primary-soft" disabled={working} onclick={() => add(false)}>{t("romSheetsAddFiles")}</button>
    <button disabled={working} onclick={() => add(true)}>{t("romSheetsAddFolder")}</button>
    <button disabled={working} onclick={() => api.romOpenStore("sheets").catch((e) => (notice = String(e)))}>{t("romOpenFolder")}</button>
    {#if working}<span class="muted">{t("romSheetsCopying")}</span>{/if}
  </div>
  {#if notice}<p class="muted">{notice}</p>{/if}

  <h4>{t("romSheetsCover")}</h4>
  {#if reading && !summary}
    <p class="muted">{t("romSheetsReading")}</p>
  {:else if !summary || !summary.wanted}
    <p class="muted">{t("romSheetsNoneListed")}</p>
  {:else}
    <p class="cover" class:whole={summary.found === summary.wanted}>
      <b>{num(summary.found)}</b> / {num(summary.wanted)} · {pct}%
      {#if reading}<small class="muted">…</small>{/if}
    </p>
    <div class="bar" aria-hidden="true"><div class="fill" style="width:{pct}%"></div></div>
    <p class="muted">{t("romSheetsCoverText", { found: num(summary.found), wanted: num(summary.wanted) })}</p>
  {/if}
</RomDialog>

<style>
  h4 { margin: 8px 0 2px; font-size: var(--fs-md); }
  .muted { color: var(--muted); }
  .row { display: flex; align-items: center; gap: 8px; margin-top: 6px; }
  .places { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px; }
  .places li { display: flex; align-items: center; gap: 8px; padding: 8px 10px; border: 1px solid var(--row-line); border-radius: 6px; }
  .what { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .cover { margin: 2px 0; font-size: var(--fs-lg, 1.1em); }
  .bar { height: 8px; border-radius: 4px; background: var(--row-line); overflow: hidden; }
  .fill { height: 100%; background: var(--warn); }
  .cover.whole + .bar .fill { background: var(--success); }
</style>
