<script lang="ts">
  // The patch dialog: patched copies of ROMs and disc images (IPS, IPS32,
  // UPS, BPS). All the work is Rust's (`renome_services::patch`, the
  // command line's `rom patch` too); the originals are never touched.
  import { open } from "@tauri-apps/plugin-dialog";
  import Icon from "./Icon.svelte";
  import { t, tError } from "./i18n";
  import { dialog } from "./modal";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  let files = $state<string[]>([]);
  let patches = $state<string[]>([]);
  let outDir = $state("");
  let fixSums = $state(true);

  async function pickRoms() {
    const p = await open({ multiple: true });
    if (p) files = Array.isArray(p) ? p : [p];
  }
  async function pickRomFolder() {
    const p = await open({ directory: true });
    if (p && !Array.isArray(p)) files = [p];
  }
  async function pickPatches() {
    const p = await open({ multiple: true, filters: [{ name: t("romPatchFiles"), extensions: ["ips", "ups", "bps", "ips32", "ppf", "xdelta", "vcdiff"] }] });
    if (p) patches = Array.isArray(p) ? p : [p];
  }
  async function pickPatchFolder() {
    const p = await open({ directory: true });
    if (p && !Array.isArray(p)) patches = [p];
  }
  async function pickOut() {
    const p = await open({ directory: true });
    if (p && !Array.isArray(p)) outDir = p;
  }

  const base = (p: string) => p.split(/[\\/]/).pop() ?? p;
  const text = (s: string) => {
    const [key, detail] = s.split(": ", 2);
    return detail ? `${tError(key)}: ${detail}` : tError(key);
  };
</script>

<div class="overlay">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="modal lg" use:dialog onclick={(e) => e.stopPropagation()}>
    <header class="modal-head">
      <h2>{t("romPatch")}</h2>
      <button class="icon close" title={t("close")} aria-label={t("close")} onclick={onclose}><Icon name="x" size={18} /></button>
    </header>
    <div class="body">
      <p class="hint">{t("romPatchHint")}</p>
      <div class="row">
        <button onclick={pickRoms}>{t("romPatchRoms")}</button>
        <button onclick={pickRomFolder}>{t("romChdFolder")}</button>
        <span class="muted">{files.length ? t("romChdPicked", { n: files.length }) : ""}</span>
      </div>
      <div class="row">
        <button onclick={pickPatches}>{t("romPatchPatches")}</button>
        <button onclick={pickPatchFolder}>{t("romChdFolder")}</button>
        <span class="muted">{patches.length ? t("romChdPicked", { n: patches.length }) : ""}</span>
      </div>
      <div class="row">
        <label class="grow">{t("romChdOutOptional")} <input bind:value={outDir} spellcheck="false" /></label>
        <button onclick={pickOut}>{t("romRebuildChoose")}</button>
      </div>
      <label class="check"><input type="checkbox" bind:checked={fixSums} /> <span>{t("romPatchFix")}</span></label>
      <div class="row">
        <button class="primary" disabled={!files.length || !patches.length} onclick={() => roms.runPatch(files, patches, outDir || null, fixSums)}>{t("romChdRun")}</button>
      </div>
      {#if roms.patchError}<p class="error" role="alert">{roms.patchError}</p>{/if}
      {#if roms.patchOutcome}
        <ul class="games">
          {#each roms.patchOutcome.items as x (x.path + x.text)}
            <li class:bad={!x.ok}><span class="name" title={x.path}>{base(x.path)}</span> <small class="muted">{x.ok ? t("romPatchMade") + (x.fixed.length ? " · " + t("romPatchFixed", { n: x.fixed.join("; ") }) : "") : text(x.text)}</small></li>
          {/each}
        </ul>
        {#if roms.patchOutcome.made}<p role="status">{t("romPatchDone", { n: roms.patchOutcome.made })}</p>{/if}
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
