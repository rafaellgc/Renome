<script lang="ts">
  // The playlist window: `.m3u` playlists for the games with several discs
  // in the folders picked. All the work is Rust's
  // (`renome_services::playlist`, the command line's `rom playlist` too).
  import RomDialog from "./RomDialog.svelte";
  import RomPicks from "./RomPicks.svelte";
  import { t } from "./i18n";
  import { baseName } from "./page/common";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  let inputs = $state<string[]>([]);

  const stateText = (s: string) => (s === "made" ? t("romPlaylistMade") : s === "same" ? t("romPlaylistSame") : s === "differs" ? t("romPlaylistDiffers") : "");
</script>

<RomDialog title={t("romPlaylistTitle")} hint={t("romPlaylistHint")} {onclose}>
  <RomPicks label={t("romPlaylistFolders")} bind:items={inputs} files={false} />

  {#if roms.toolError}<p class="error" role="alert">{roms.toolError}</p>{/if}
  {#if roms.playlistOutcome}
    {#if roms.playlistOutcome.items.length}
      <ul class="list">
        {#each roms.playlistOutcome.items as x (x.path)}
          <li class:bad={x.state === "error"}><span class="name" title={x.path}>{baseName(x.path)}</span> <small class="muted">{x.state === "error" ? x.text : stateText(x.state)}</small></li>
        {/each}
      </ul>
    {:else}
      <p class="muted">{t("romPlaylistNone")}</p>
    {/if}
    {#if roms.playlistOutcome.made}<p class="done" role="status">{t("romPlaylistDone", { n: roms.playlistOutcome.made })}</p>{/if}
  {/if}

  {#snippet actions()}
    <button class="primary" disabled={!inputs.length} onclick={() => roms.runPlaylist(inputs)}>{t("romPlaylistRun")}</button>
  {/snippet}
</RomDialog>
