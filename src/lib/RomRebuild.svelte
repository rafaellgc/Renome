<script lang="ts">
  // The rebuild dialog: where the sets go and how they are arranged, the
  // plan (what would be made, replaced, left, in conflict) and the button
  // that makes them. All the work is Rust's (`rom::rebuild`, the command
  // line's `rom rebuild` too); this asks for the plan and the run.
  import { open } from "@tauri-apps/plugin-dialog";
  import Icon from "./Icon.svelte";
  import { t, LOCALES } from "./i18n";
  import { dialog } from "./modal";
  import { settings } from "./settings.svelte";
  import type { Roms } from "./page/roms.svelte";
  import type { RomRebuildOptions } from "./types";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  let dest = $state("");
  let mode = $state<RomRebuildOptions["mode"]>("split");
  let output = $state<RomRebuildOptions["output"]>("zip");
  let byDat = $state(false);
  let partial = $state(false);
  let useQuarantine = $state(false);
  let quarantine = $state("");
  let link = $state<"copy" | "hard" | "soft">("copy");

  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);
  const pct = $derived(roms.progress && roms.progress.total ? Math.floor((roms.progress.done / roms.progress.total) * 100) : 0);

  async function choose(set: (p: string) => void, title: string) {
    const p = await open({ directory: true, title });
    if (p && !Array.isArray(p)) set(p);
  }

  const options = (): RomRebuildOptions => ({ dest, mode, output, byDat, partial, quarantine: useQuarantine && quarantine ? quarantine : null, link: output === "folders" && !useQuarantine ? link : "copy" });
  const ready = $derived(!!dest && (!useQuarantine || !!quarantine));
  const sum = $derived(roms.plan?.totals);
</script>

<div class="overlay">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="modal lg" use:dialog onclick={(e) => e.stopPropagation()}>
    <header class="modal-head">
      <h2>{t("romRebuildTitle")}</h2>
      <button class="icon close" title={t("close")} aria-label={t("close")} onclick={onclose}><Icon name="x" size={18} /></button>
    </header>
    <div class="body">
      <p class="hint">{t("romRebuildHint")}</p>
      <div class="row">
        <label class="grow">{t("romRebuildDest")} <input bind:value={dest} spellcheck="false" /></label>
        <button onclick={() => choose((p) => (dest = p), t("romRebuildDest"))}>{t("romRebuildChoose")}</button>
      </div>
      <label>{t("romRebuildMode")}
        <select bind:value={mode}>
          <option value="split">{t("romRebuildSplit")}</option>
          <option value="merged">{t("romRebuildMerged")}</option>
          <option value="nonMerged">{t("romRebuildNonMerged")}</option>
          <option value="standalone">{t("romRebuildStandalone")}</option>
        </select>
      </label>
      <label>{t("romRebuildFormat")}
        <select bind:value={output}>
          <option value="zip">{t("romRebuildZip")}</option>
          <option value="zipZstd">{t("romRebuildZipZstd")}</option>
          <option value="sevenZ">{t("romRebuildSevenZ")}</option>
          <option value="folders">{t("romRebuildFolders")}</option>
        </select>
      </label>
      {#if output === "folders" && !useQuarantine}
        <label>{t("romRebuildLink")}
          <select bind:value={link}>
            <option value="copy">{t("romRebuildLinkCopy")}</option>
            <option value="hard">{t("romRebuildLinkHard")}</option>
            <option value="soft">{t("romRebuildLinkSoft")}</option>
          </select>
        </label>
      {/if}
      <label class="check"><input type="checkbox" bind:checked={byDat} /> <span>{t("romRebuildByDat")}</span></label>
      <label class="check"><input type="checkbox" bind:checked={partial} /> <span>{t("romRebuildPartial")}</span></label>
      <label class="check"><input type="checkbox" bind:checked={useQuarantine} /> <span>{t("romRebuildQuarantine")}</span></label>
      {#if useQuarantine}
        <div class="row">
          <input class="grow" bind:value={quarantine} spellcheck="false" aria-label={t("romRebuildQuarantine")} />
          <button onclick={() => choose((p) => (quarantine = p), t("romRebuildQuarantine"))}>{t("romRebuildChoose")}</button>
        </div>
      {/if}
      <div class="row">
        <button class="primary-soft" disabled={!ready || !!roms.progress} onclick={() => roms.planRebuild(options())}>{t("romRebuildPlanButton")}</button>
        {#if roms.progress}<span class="muted" role="status">{t("romScanning", { p: pct })}</span>{/if}
      </div>
      {#if roms.rebuildError}<p class="error" role="alert">{roms.rebuildError}</p>{/if}

      {#if roms.plan && sum}
        <p>{t("romRebuildSummary", { n: num(roms.plan.todo), replaced: num(sum.replaced), same: num(sum.same), partial: num(sum.partial), absent: num(sum.absent), disks: num(sum.disks), conflicts: num(sum.conflicts), movable: num(roms.plan.movable) })}</p>
        {#if roms.plan.todo}
          <ul class="games">
            {#each roms.plan.games as g (g.target)}
              <li class={g.action}>
                <span class="mark">{g.action === "replace" ? "~" : "+"}</span>
                <span class="name">{g.name}</span>
                <small class="muted">{g.dat}{g.missing.length ? ` · ${g.missing.length} ?` : ""}</small>
              </li>
            {/each}
            {#if roms.plan.todo > roms.plan.games.length}<li class="muted">{t("romRebuildMore")}</li>{/if}
          </ul>
          <div class="row">
            <button class="primary" disabled={!!roms.progress} onclick={() => roms.runRebuild()}>{t("romRebuildRun", { n: num(roms.plan.todo) })}</button>
          </div>
        {:else}
          <p class="muted">{t("romRebuildNothing")}</p>
        {/if}
        {#each roms.plan.conflicts as c, i (i)}
          <p class="error small">{t("romRebuildConflict", { game: c.game, item: c.item, why: c.why })}</p>
        {/each}
      {/if}
      {#if roms.rebuilt}
        <p role="status">{t("romRebuildDone", { made: num(roms.rebuilt.made), replaced: num(roms.rebuilt.replaced), moved: num(roms.rebuilt.moved) })}</p>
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
  .games li { display: flex; gap: 8px; align-items: baseline; }
  .mark { width: 1.2em; text-align: center; font-weight: 700; color: var(--success); }
  li.replace .mark { color: var(--warning, var(--accent)); }
</style>
