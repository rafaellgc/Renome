<script lang="ts">
  // The playlist dialog: `.m3u` playlists for the games with several discs
  // in the folders picked. All the work is Rust's
  // (`renome_services::playlist`, the command line's `rom playlist` too).
  import { open } from "@tauri-apps/plugin-dialog";
  import Icon from "./Icon.svelte";
  import { t } from "./i18n";
  import { dialog } from "./modal";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  let inputs = $state<string[]>([]);

  async function pickFolder() {
    const p = await open({ directory: true, multiple: true });
    if (p) inputs = Array.isArray(p) ? p : [p];
  }

  const base = (p: string) => p.split(/[\\/]/).pop() ?? p;
  const stateText = (s: string) => (s === "made" ? t("romPlaylistMade") : s === "same" ? t("romPlaylistSame") : s === "differs" ? t("romPlaylistDiffers") : "");
</script>

<div class="overlay">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="modal lg" use:dialog onclick={(e) => e.stopPropagation()}>
    <header class="modal-head">
      <h2>{t("romPlaylist")}</h2>
      <button class="icon close" title={t("close")} aria-label={t("close")} onclick={onclose}><Icon name="x" size={18} /></button>
    </header>
    <div class="body">
      <p class="hint">{t("romPlaylistHint")}</p>
      <div class="row">
        <button onclick={pickFolder}>{t("romChdFolder")}</button>
        <span class="muted">{inputs.length ? t("romChdPicked", { n: inputs.length }) : ""}</span>
        <button class="primary" disabled={!inputs.length} onclick={() => roms.runPlaylist(inputs)}>{t("romChdRun")}</button>
      </div>
      {#if inputs.length}
        <ul class="games">
          {#each inputs as p (p)}<li title={p}>{p}</li>{/each}
        </ul>
      {/if}
      {#if roms.playlistError}<p class="error" role="alert">{roms.playlistError}</p>{/if}
      {#if roms.playlistOutcome}
        {#if !roms.playlistOutcome.items.length}<p class="muted">{t("romPlaylistNone")}</p>{/if}
        <ul class="games">
          {#each roms.playlistOutcome.items as x (x.path)}
            <li class:bad={x.state === "error"}><span class="name" title={x.path}>{base(x.path)}</span> <small class="muted">{x.state === "error" ? x.text : stateText(x.state)}</small></li>
          {/each}
        </ul>
        {#if roms.playlistOutcome.made}<p role="status">{t("romPlaylistDone", { n: roms.playlistOutcome.made })}</p>{/if}
      {/if}
    </div>
  </div>
</div>

<style>
  .body { display: flex; flex-direction: column; gap: 10px; max-height: 70vh; overflow-y: auto; padding-right: 6px; }
  h2 { margin: 0; font-size: var(--fs-lg); }
  .row { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
  .muted { color: var(--muted); }
  .error { color: var(--danger); }
  .games { list-style: none; margin: 0; padding: 0; max-height: 14rem; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; }
  .games li { display: flex; gap: 8px; align-items: baseline; word-break: break-all; }
  li.bad .name { color: var(--danger); }
</style>
