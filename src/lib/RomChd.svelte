<script lang="ts">
  // The CHD dialog: make, check, take apart or recompress disk images with
  // the chdman the program carries. All the work is Rust's
  // (`renome_services::chd`, the command line's `rom chd` too).
  import { open } from "@tauri-apps/plugin-dialog";
  import Icon from "./Icon.svelte";
  import { t } from "./i18n";
  import { tError } from "./i18n";
  import { api } from "./api";
  import { dialog } from "./modal";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  let action = $state("create");
  let inputs = $state<string[]>([]);
  let outDir = $state("");
  let codecs = $state("");
  let kind = $state("");

  const needsOut = $derived(action === "extract" || action === "recompress");
  const writes = $derived(action !== "verify" && action !== "info");
  const pct = $derived(roms.progress && roms.progress.total ? Math.floor((roms.progress.done / roms.progress.total) * 100) : 0);
  const ready = $derived(inputs.length > 0 && (!needsOut || !!outDir));

  const filters = $derived(
    action === "create"
      ? [{ name: t("romChdInputs"), extensions: ["cue", "gdi", "toc", "ccd", "iso", "img", "hdd", "raw"] }]
      : [{ name: "CHD", extensions: ["chd"] }],
  );

  async function pickFiles() {
    const p = await open({ multiple: true, filters: filters });
    if (p) inputs = Array.isArray(p) ? p : [p];
  }
  async function pickFolder() {
    const p = await open({ directory: true });
    if (p && !Array.isArray(p)) inputs = [p];
  }
  async function pickOut() {
    const p = await open({ directory: true, title: t("romChdOut") });
    if (p && !Array.isArray(p)) outDir = p;
  }

  const base = (p: string) => p.split(/[\\/]/).pop() ?? p;
  const text = (x: { ok: boolean; text: string; damaged: boolean }) =>
    x.damaged ? t("romChdDamaged") : x.ok ? (action === "extract" ? t("romChdExtracted", { n: x.text }) : x.text) : tError(x.text);
</script>

<div class="overlay">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="modal lg" use:dialog onclick={(e) => e.stopPropagation()}>
    <header class="modal-head">
      <h2>{t("romChd")}</h2>
      <button class="icon close" title={t("close")} aria-label={t("close")} onclick={onclose}><Icon name="x" size={18} /></button>
    </header>
    <div class="body">
      <p class="hint">{t("romChdHint")}</p>
      <label>{t("romChdAction")}
        <select bind:value={action} onchange={() => (inputs = [])}>
          <option value="create">{t("romChdCreate")}</option>
          <option value="verify">{t("romChdVerify")}</option>
          <option value="info">{t("romChdInfo")}</option>
          <option value="extract">{t("romChdExtract")}</option>
          <option value="recompress">{t("romChdRecompress")}</option>
        </select>
      </label>
      <div class="row">
        <button onclick={pickFiles}>{t("romChdFiles")}</button>
        {#if action !== "create"}<button onclick={pickFolder}>{t("romChdFolder")}</button>{/if}
        <span class="muted">{inputs.length ? t("romChdPicked", { n: inputs.length }) : ""}</span>
      </div>
      {#if inputs.length}
        <ul class="games">
          {#each inputs.slice(0, 50) as p (p)}<li title={p}>{base(p)}</li>{/each}
          {#if inputs.length > 50}<li class="muted">…</li>{/if}
        </ul>
      {/if}
      {#if writes}
        <div class="row">
          <label class="grow">{needsOut ? t("romChdOut") : t("romChdOutOptional")} <input bind:value={outDir} spellcheck="false" /></label>
          <button onclick={pickOut}>{t("romRebuildChoose")}</button>
        </div>
      {/if}
      {#if action === "create" || action === "recompress"}
        <label>{t("romChdCodecs")} <input bind:value={codecs} spellcheck="false" placeholder="lzma,zlib,huff,flac" /></label>
      {/if}
      {#if action === "create"}
        <label>{t("romChdKind")}
          <select bind:value={kind}>
            <option value="">{t("romChdKindAuto")}</option>
            <option value="cd">CD</option>
            <option value="hd">{t("romChdKindHd")}</option>
            <option value="dvd">DVD</option>
          </select>
        </label>
      {/if}
      <div class="row">
        <button class="primary" disabled={!ready || !!roms.progress} onclick={() => roms.runChd(action, inputs, outDir || null, codecs, kind || null)}>{t("romChdRun")}</button>
        {#if roms.progress}
          <span class="muted" role="status">{t("romScanning", { p: pct })}</span>
          <button onclick={() => api.stopSearch()}>{t("stop")}</button>
        {/if}
      </div>
      {#if roms.chdError}<p class="error" role="alert">{roms.chdError}</p>{/if}
      {#if roms.chdOutcome}
        <ul class="games">
          {#each roms.chdOutcome.items as x (x.path)}
            <li class:bad={!x.ok}><span class="name" title={x.path}>{base(x.path)}</span> <small class="muted">{text(x)}</small></li>
          {/each}
        </ul>
        {#if roms.chdOutcome.stopped}<p class="muted">{t("romStopped")}</p>{/if}
        {#if roms.chdOutcome.made}<p role="status">{t("romChdMade", { n: roms.chdOutcome.made })}</p>{/if}
      {/if}
    </div>
  </div>
</div>

<style>
  .body { display: flex; flex-direction: column; gap: 10px; max-height: 70vh; overflow-y: auto; padding-right: 6px; }
  h2 { margin: 0; font-size: var(--fs-lg); }
  .row { display: flex; align-items: flex-end; flex-wrap: wrap; gap: 8px; }
  .grow { flex: 1; min-width: 12rem; }
  .muted { color: var(--muted); }
  .error { color: var(--danger); }
  .games { list-style: none; margin: 0; padding: 0; max-height: 14rem; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; }
  .games li { display: flex; gap: 8px; align-items: baseline; word-break: break-all; }
  li.bad .name { color: var(--danger); }
</style>
