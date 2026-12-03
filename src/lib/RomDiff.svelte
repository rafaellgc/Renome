<script lang="ts">
  // The window that compares two DATs: an older and a newer one, and what
  // changed from one to the other. All the work is Rust's (`rom::dat`, the
  // command line's `rom diff` too).
  import RomDialog from "./RomDialog.svelte";
  import RomPath from "./RomPath.svelte";
  import { t } from "./i18n";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let old = $state(roms.diffPair?.old ?? "");
  // svelte-ignore state_referenced_locally
  let next = $state(roms.diffPair?.next ?? "");
  const DAT = [{ name: "DAT", extensions: ["dat", "xml"] }];
</script>

<RomDialog title={t("romDiffTitle")} hint={t("romDiffHint")} wide {onclose}>
  {#if roms.diffPair}<p class="muted">{t("romDiffSwapped")}</p>{/if}
  <RomPath label={t("romDiffOld")} bind:value={old} pick="file" filters={DAT} />
  <RomPath label={t("romDiffNew")} bind:value={next} pick="file" filters={DAT} />
  {#if roms.toolError}<p class="error" role="alert">{roms.toolError}</p>{/if}
  {#if roms.diffText}<pre class="out mono">{roms.diffText}</pre>{/if}

  {#snippet actions()}
    <button class="primary" disabled={!old.trim() || !next.trim()} onclick={() => roms.diff(old.trim(), next.trim())}>{t("romDiffRun")}</button>
  {/snippet}
</RomDialog>
