<script lang="ts">
  // The rebuild window: where the sets go and how they are made, the plan
  // (what would be made, replaced, left, in conflict) and the button that
  // makes them. All the work is Rust's (`rom::rebuild`, the command line's
  // `rom rebuild` too); this asks for the plan and the run.
  import { untrack } from "svelte";
  import RomDialog from "./RomDialog.svelte";
  import RomPath from "./RomPath.svelte";
  import RomPlan from "./RomPlan.svelte";
  import RomQuarantineEmpty from "./RomQuarantineEmpty.svelte";
  import { t } from "./i18n";
  import { storedQuarantine, rememberQuarantine } from "./page/romQuarantine";
  import type { Roms } from "./page/roms.svelte";
  import type { RomRebuildOptions } from "./types";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  let dest = $state("");
  let mode = $state<RomRebuildOptions["mode"]>("split");
  /** Games of several files (arcade, discs): sets and their arrangement;
   *  one file a game (a console): loose files by default, no arrangement. */
  const multi = untrack(() => !!roms.active?.multi);
  let output = $state<RomRebuildOptions["output"]>(multi ? "zip" : "loose");
  let byDat = $state(false);
  let partial = $state(false);
  // The Game card's quarantine folder first (the one for everything the
  // rule takes away), then the one the last rebuild used.
  const card = untrack(() => {
    const r = roms.rule?.rule;
    return r?.type === "rom" && r.quarantine && r.quarantineDir.trim() ? r.quarantineDir.trim() : "";
  });
  let useQuarantine = $state(!!card);
  let quarantine = $state(card || storedQuarantine());
  $effect(() => {
    if (useQuarantine && quarantine.trim()) rememberQuarantine(quarantine.trim());
  });
  let link = $state<"copy" | "hard" | "soft">("copy");

  /** Links only for sets in folders or loose files, and never with the quarantine (it moves the originals). */
  const filed = $derived(output === "folders" || output === "loose");
  const canLink = $derived(filed && !useQuarantine);
  const options = (): RomRebuildOptions => ({ dest, mode, output, byDat, partial, quarantine: useQuarantine && quarantine ? quarantine : null, link: canLink ? link : "copy" });
  const ready = $derived(!!dest.trim() && (!useQuarantine || !!quarantine.trim()));

  // A plan made with other options does not say what the button would do.
  $effect(() => {
    void [dest, mode, output, byDat, partial, useQuarantine, quarantine, link];
    untrack(() => roms.dropPlan());
  });

  const pct = $derived(roms.progress ? (roms.progress.total ? Math.floor((roms.progress.done / roms.progress.total) * 100) : 0) : null);
</script>

<RomDialog title={t("romRebuildTitle")} hint={t("romRebuildHint")} wide busy={pct} {onclose}>
  <RomPath label={t("romRebuildDest")} bind:value={dest} />

  <div class="row">
    <label class="grow">{t("romRebuildFormat")}
      <select bind:value={output}>
        <option value="zip">{t("romRebuildZip")}</option>
        <option value="zipZstd">{t("romRebuildZipZstd")}</option>
        <option value="sevenZ">{t("romRebuildSevenZ")}</option>
        <option value="folders">{t("romRebuildFolders")}</option>
        <option value="loose">{t("romRebuildLoose")}</option>
      </select>
    </label>
    {#if multi}
    <label class="grow">{t("romRebuildMode")}
      <select bind:value={mode}>
        <option value="split">{t("romRebuildSplit")}</option>
        <option value="merged">{t("romRebuildMerged")}</option>
        <option value="nonMerged">{t("romRebuildNonMerged")}</option>
        <option value="standalone">{t("romRebuildStandalone")}</option>
      </select>
    </label>
    {/if}
  </div>
  {#if multi}<p class="hint">{t("romRebuildModeHint")}</p>{/if}
  {#if filed}
    <label>{t("romRebuildLink")}
      <select bind:value={link} disabled={!canLink}>
        <option value="copy">{t("romRebuildLinkCopy")}</option>
        <option value="hard">{t("romRebuildLinkHard")}</option>
        <option value="soft">{t("romRebuildLinkSoft")}</option>
      </select>
    </label>
    {#if !canLink}<p class="hint">{t("romLinkQuarantine")}</p>{/if}
  {/if}
  <label class="check"><input type="checkbox" bind:checked={byDat} /> <span>{t("romRebuildByDat")}</span></label>
  <label class="check"><input type="checkbox" bind:checked={partial} /> <span>{t("romRebuildPartial")}</span></label>
  <label class="check"><input type="checkbox" bind:checked={useQuarantine} /> <span>{t("romRebuildQuarantine")}<small>{t("romRebuildQuarantineHint")}</small></span></label>
  {#if useQuarantine}
    <div class="sub">
      <RomPath label={t("romQuarantineDir")} bind:value={quarantine} />
      <RomQuarantineEmpty dir={quarantine} recount={roms.rebuilt} />
    </div>
  {/if}

  <RomPlan {roms} quarantine={useQuarantine} />

  {#snippet actions()}
    {#if roms.plan?.todo}
      <button class="primary" disabled={!!roms.progress} onclick={() => roms.runPlan()}>{t("romRebuildRun", { n: roms.plan.todo })}</button>
    {:else}
      <button class="primary" disabled={!ready || !!roms.progress} onclick={() => roms.planRebuild(options())}>{t("romRebuildPlanButton")}</button>
    {/if}
  {/snippet}
</RomDialog>
