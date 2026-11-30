<script lang="ts">
  // The conversion dialog: a folder of zip, 7z and RAR files and the format
  // they should have; the plan, then the button that converts them in place
  // (the old ones go to a folder, all in one History entry). All the work is
  // Rust's (`rom::convert`, the command line's `rom convert` too).
  import { open } from "@tauri-apps/plugin-dialog";
  import Icon from "./Icon.svelte";
  import { t, LOCALES } from "./i18n";
  import { dialog } from "./modal";
  import { settings } from "./settings.svelte";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  let dir = $state("");
  let output = $state("zipZstd");
  let useOriginals = $state(false);
  let originals = $state("");

  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);
  const pct = $derived(roms.progress && roms.progress.total ? Math.floor((roms.progress.done / roms.progress.total) * 100) : 0);

  async function choose(set: (p: string) => void, title: string) {
    const p = await open({ directory: true, title });
    if (p && !Array.isArray(p)) set(p);
  }

  const ready = $derived(!!dir && (!useOriginals || !!originals));
  const sum = $derived(roms.plan?.totals);
</script>

<div class="overlay">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="modal lg" use:dialog onclick={(e) => e.stopPropagation()}>
    <header class="modal-head">
      <h2>{roms.insideMode ? t("romInsideTitle") : t("romConvert")}</h2>
      <button class="icon close" title={t("close")} aria-label={t("close")} onclick={onclose}><Icon name="x" size={18} /></button>
    </header>
    <div class="body">
      <p class="hint">{roms.insideMode ? t("romInsideHint") : t("romConvertHint")}</p>
      {#if !roms.insideMode}
      <div class="row">
        <label class="grow">{t("romConvertDir")} <input bind:value={dir} spellcheck="false" /></label>
        <button onclick={() => choose((p) => (dir = p), t("romConvertDir"))}>{t("romRebuildChoose")}</button>
      </div>
      <label>{t("romRebuildFormat")}
        <select bind:value={output}>
          <option value="zip">{t("romRebuildZip")}</option>
          <option value="zipZstd">{t("romRebuildZipZstd")}</option>
          <option value="sevenZ">{t("romRebuildSevenZ")}</option>
          <option value="folders">{t("romRebuildFolders")}</option>
        </select>
      </label>
      <label class="check"><input type="checkbox" bind:checked={useOriginals} /> <span>{t("romConvertOriginals")}</span></label>
      {#if useOriginals}
        <div class="row">
          <input class="grow" bind:value={originals} spellcheck="false" aria-label={t("romConvertOriginals")} />
          <button onclick={() => choose((p) => (originals = p), t("romConvertOriginals"))}>{t("romRebuildChoose")}</button>
        </div>
      {/if}
      <div class="row">
        <button class="primary-soft" disabled={!ready || !!roms.progress} onclick={() => roms.planConvert(dir, output, useOriginals ? originals : null)}>{t("romRebuildPlanButton")}</button>
        {#if roms.progress}<span class="muted" role="status">{t("romScanning", { p: pct })}</span>{/if}
      </div>
      {/if}
      {#if roms.rebuildError}<p class="error" role="alert">{roms.rebuildError}</p>{/if}

      {#if roms.plan && sum}
        <p>{t(roms.insideMode ? "romInsideSummary" : "romConvertSummary", { n: num(roms.plan.todo), same: num(sum.same), conflicts: num(sum.conflicts) })}</p>
        {#if roms.plan.todo}
          <ul class="games">
            {#each roms.plan.games as g (g.target)}
              <li><span class="mark">→</span><span class="name">{g.target}</span></li>
            {/each}
            {#if roms.plan.todo > roms.plan.games.length}<li class="muted">{t("romRebuildMore")}</li>{/if}
          </ul>
          <div class="row">
            <button class="primary" disabled={!!roms.progress} onclick={() => roms.runRebuild()}>{t(roms.insideMode ? "romInsideRun" : "romConvertRun", { n: num(roms.plan.todo) })}</button>
          </div>
        {:else}
          <p class="muted">{t("romConvertNothing")}</p>
        {/if}
        {#each roms.plan.conflicts as c, i (i)}
          <p class="error small">{t("romConvertConflict", { game: c.game, why: c.why })}</p>
        {/each}
      {/if}
      {#if roms.rebuilt}
        <p role="status">{t(roms.insideMode ? "romInsideDone" : "romConvertDone", { made: num(roms.rebuilt.made), moved: num(roms.rebuilt.moved) })}</p>
      {/if}
    </div>
  </div>
</div>

<style>
  .body { display: flex; flex-direction: column; gap: 10px; max-height: 70vh; overflow-y: auto; padding-right: 6px; }
  h2 { margin: 0; font-size: var(--fs-lg); }
  .row { display: flex; align-items: flex-end; flex-wrap: wrap; gap: 8px; }
  .grow { flex: 1; min-width: 12rem; }
  .check { display: inline-flex; align-items: center; gap: 6px; }
  .muted { color: var(--muted); }
  .error { color: var(--danger); }
  .small { font-size: var(--fs-sm); margin: 0; }
  .games { list-style: none; margin: 0; padding: 0; max-height: 16rem; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; }
  .games li { display: flex; gap: 8px; align-items: baseline; word-break: break-all; }
  .mark { width: 1.2em; text-align: center; font-weight: 700; color: var(--success); }
</style>
