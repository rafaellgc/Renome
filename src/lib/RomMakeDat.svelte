<script lang="ts">
  // The window that writes a DAT of a folder, or of some games picked one
  // by one: how the files become games, the DAT's own details, which sums
  // go in, and where the DAT goes. All the work is Rust's
  // (`rom::datmake`, the command line's `rom mkdat` too).
  import RomDialog from "./RomDialog.svelte";
  import RomPath from "./RomPath.svelte";
  import RomPicks from "./RomPicks.svelte";
  import { t, LOCALES } from "./i18n";
  import { baseName } from "./page/common";
  import { settings } from "./settings.svelte";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  let inputs = $state<string[]>([]);
  let output = $state("");
  let mode = $state("auto");
  let lowercase = $state(false);
  let clones = $state(false);
  let name = $state("");
  let description = $state("");
  let version = $state("");
  let author = $state("");
  let url = $state("");
  let md5 = $state(true);
  let sha1 = $state(true);
  let ignore = $state("");
  let inherit = $state("");

  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);
  const pct = $derived(roms.progress ? (roms.progress.total ? Math.floor((roms.progress.done / roms.progress.total) * 100) : 0) : null);
  const ready = $derived(inputs.length > 0 && !!output.trim());
  const DAT = [{ name: "DAT", extensions: ["dat", "xml"] }];
  /** The file name offered: the DAT's name, else the folder read. */
  const suggested = $derived(name.trim() ? `${name.trim()}.dat` : inputs.length === 1 ? `${baseName(inputs[0])}.dat` : undefined);

  function run() {
    const lines = ignore.split("\n").map((l) => l.trim()).filter(Boolean);
    void roms.makeDat(
      inputs,
      output.trim(),
      { name: name.trim(), description: description.trim(), version: version.trim(), author: author.trim(), url: url.trim(), mode, md5, sha1, lowercase, clonesFromFolders: clones, ignore: lines },
      inherit.trim() || null,
    );
  }
</script>

<RomDialog title={t("romMakeDatTitle")} hint={t("romMakeDatHint")} busy={pct} {onclose}>
  <RomPicks label={t("romMakeDatFolder")} bind:items={inputs} />
  <p class="hint">{t("romMakeDatInputsHint")}</p>
  <label>{t("romMakeMode")}
    <select bind:value={mode}>
      <option value="auto">{t("romModeAuto")}</option>
      <option value="folders">{t("romModeFolders")}</option>
      <option value="whole">{t("romModeWhole")}</option>
    </select>
  </label>
  <label class="check"><input type="checkbox" bind:checked={lowercase} /> <span>{t("romMakeLower")}</span></label>
  <label class="check"><input type="checkbox" bind:checked={clones} /> <span>{t("romMakeClones")}</span></label>
  <label>{t("romMakeIgnore")} <textarea rows="2" class="mono" bind:value={ignore} placeholder={"*.txt\n*.nfo"} spellcheck="false"></textarea></label>

  <details class="more" open={!!(name || description || version || author || url || inherit || !md5 || !sha1)}>
    <summary>{t("romMakeDetails")}</summary>
    <div class="body">
    <p class="hint">{t("romMakeDetailsHint")}</p>
    <label>{t("romMakeName")} <input bind:value={name} spellcheck="false" /></label>
    <label>{t("romMakeDescription")} <input bind:value={description} spellcheck="false" /></label>
    <div class="row">
      <label class="grow">{t("romMakeVersion")} <input bind:value={version} spellcheck="false" /></label>
      <label class="grow">{t("romMakeAuthor")} <input bind:value={author} spellcheck="false" /></label>
    </div>
    <label>{t("romMakeUrl")} <input bind:value={url} spellcheck="false" placeholder="https://" /></label>
    <label class="check"><input type="checkbox" bind:checked={md5} /> <span>{t("romMakeMd5")}</span></label>
    <label class="check"><input type="checkbox" bind:checked={sha1} /> <span>{t("romMakeSha1")}<small>{t("romMakeHashesHint")}</small></span></label>
    <RomPath label={t("romMakeInherit")} bind:value={inherit} pick="file" filters={DAT} />
    <p class="hint">{t("romMakeInheritHint")}</p>
    </div>
  </details>

  <RomPath label={t("romMakeDatOutput")} bind:value={output} pick="save" filters={DAT} defaultPath={suggested} />

  {#if roms.toolError}<p class="error" role="alert">{roms.toolError}</p>{/if}
  {#if roms.toolMessage}<p class="muted" role="status">{roms.toolMessage}</p>{/if}
  {#if roms.madeDat}<p class="done" role="status">{t("romMakeDatDone", { games: num(roms.madeDat.games), files: num(roms.madeDat.files) })}</p>{/if}

  {#snippet actions()}
    <button class="primary" disabled={!ready || !!roms.progress} onclick={run}>{t("romMakeDatRun")}</button>
  {/snippet}
</RomDialog>

<style>
  .more { border: 1px solid var(--border); border-radius: 6px; padding: 6px 10px; }
  .more summary { cursor: pointer; font-size: var(--fs-sm); color: var(--text); }
  .body { display: flex; flex-direction: column; gap: 12px; padding: 8px 0 6px; }
</style>
