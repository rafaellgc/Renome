<script lang="ts">
  // The track sheets (`.cue`, `.gdi`) the person keeps: the folders where
  // they are, how many each holds, and how much of what the DAT in use
  // lists the library has exactly. A game that lacks only its sheet gets
  // the right one when the list is renamed.
  import { open } from "@tauri-apps/plugin-dialog";
  import RomDialog from "./RomDialog.svelte";
  import { api } from "./api";
  import { t, LOCALES } from "./i18n";
  import { settings } from "./settings.svelte";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  type Summary = { places: { path: string; exists: boolean; cue: number; gdi: number }[]; wanted: number; found: number };
  let summary = $state<Summary | null>(null);
  let reading = $state(false);

  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);
  const rom = $derived(roms.rule?.rule.type === "rom" ? roms.rule.rule : null);
  const lines = $derived((rom?.sheets ?? "").split("\n").map((l) => l.trim()).filter(Boolean));

  let run = 0;
  async function read() {
    if (!rom) return;
    const mine = ++run;
    reading = true;
    try {
      const s = await api.romSheetsSummary($state.snapshot(rom));
      if (mine === run) summary = s;
    } catch {
      if (mine === run) summary = null;
    } finally {
      if (mine === run) reading = false;
    }
  }
  $effect(() => {
    rom?.sheets;
    rom?.dats;
    void read();
  });

  function set(next: string[]) {
    if (rom) rom.sheets = next.join("\n");
  }
  async function add() {
    const r = await open({ directory: true, title: t("romSheetsAdd") });
    if (typeof r === "string" && !lines.includes(r)) set([...lines, r]);
  }
  const places = $derived(summary?.places ?? lines.map((path) => ({ path, exists: true, cue: 0, gdi: 0 })));
  const pct = $derived(summary && summary.wanted ? Math.floor((summary.found / summary.wanted) * 100) : 0);
</script>

<RomDialog title={t("romSheetsTitle")} hint={t("romSheetsHint")} wide {onclose}>
  <h4>{t("romSheetsFolders")}</h4>
  {#if !lines.length}
    <p class="muted">{t("romSheetsEmpty")}</p>
  {:else}
    <ul class="places">
      {#each places as p (p.path)}
        <li>
          <div class="what">
            <span class="mono path" title={p.path}>{p.path}</span>
            <small class:bad={!p.exists} class="muted">
              {#if !p.exists}{t("romSheetsGone")}{:else}{t("romSheetsCount", { cue: num(p.cue), gdi: num(p.gdi) })}{/if}
            </small>
          </div>
          <button onclick={() => set(lines.filter((l) => l !== p.path))}>{t("romSheetsRemove")}</button>
        </li>
      {/each}
    </ul>
  {/if}
  <div class="row"><button class="primary-soft" onclick={add}>{t("romSheetsAdd")}</button></div>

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
  .bad { color: var(--danger); }
  .row { display: flex; gap: 8px; margin-top: 6px; }
  .places { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px; }
  .places li { display: flex; align-items: center; gap: 8px; padding: 8px 10px; border: 1px solid var(--row-line); border-radius: 6px; }
  .what { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .path { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .cover { margin: 2px 0; font-size: var(--fs-lg, 1.1em); }
  .bar { height: 8px; border-radius: 4px; background: var(--row-line); overflow: hidden; }
  .fill { height: 100%; background: var(--warn); }
  .cover.whole + .bar .fill { background: var(--success); }
</style>
