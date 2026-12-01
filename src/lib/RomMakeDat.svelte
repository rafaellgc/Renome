<script lang="ts">
  // The window that writes a DAT of a folder: how the files become games,
  // and where the DAT goes. All the work is Rust's (`rom::datmake`, the
  // command line's `rom mkdat` too).
  import RomDialog from "./RomDialog.svelte";
  import RomPath from "./RomPath.svelte";
  import { t, LOCALES } from "./i18n";
  import { baseName } from "./page/common";
  import { settings } from "./settings.svelte";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  let folder = $state("");
  let output = $state("");
  let mode = $state("auto");
  let lowercase = $state(false);
  let clones = $state(false);

  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);
  const pct = $derived(roms.progress ? (roms.progress.total ? Math.floor((roms.progress.done / roms.progress.total) * 100) : 0) : null);
  const ready = $derived(!!folder.trim() && !!output.trim());
  const DAT = [{ name: "DAT", extensions: ["dat"] }];
</script>

<RomDialog title={t("romMakeDatTitle")} hint={t("romMakeDatHint")} busy={pct} {onclose}>
  <RomPath label={t("romMakeDatFolder")} bind:value={folder} />
  <label>{t("romMakeMode")}
    <select bind:value={mode}>
      <option value="auto">{t("romModeAuto")}</option>
      <option value="folders">{t("romModeFolders")}</option>
      <option value="whole">{t("romModeWhole")}</option>
    </select>
  </label>
  <label class="check"><input type="checkbox" bind:checked={lowercase} /> <span>{t("romMakeLower")}</span></label>
  <label class="check"><input type="checkbox" bind:checked={clones} /> <span>{t("romMakeClones")}</span></label>
  <RomPath label={t("romMakeDatOutput")} bind:value={output} pick="save" filters={DAT} defaultPath={folder ? `${baseName(folder)}.dat` : undefined} />

  {#if roms.toolError}<p class="error" role="alert">{roms.toolError}</p>{/if}
  {#if roms.toolMessage}<p class="muted" role="status">{roms.toolMessage}</p>{/if}
  {#if roms.madeDat}<p class="done" role="status">{t("romMakeDatDone", { games: num(roms.madeDat.games), files: num(roms.madeDat.files) })}</p>{/if}

  {#snippet actions()}
    <button class="primary" disabled={!ready || !!roms.progress} onclick={() => roms.makeDat(folder.trim(), output.trim(), { mode, lowercase, clonesFromFolders: clones })}>{t("romMakeDatRun")}</button>
  {/snippet}
</RomDialog>
