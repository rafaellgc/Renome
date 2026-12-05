<script lang="ts">
  // The CHD window: make, check, look at, take apart or recompress disk
  // images with the chdman the program carries. All the work is Rust's
  // (`renome_services::chd`, the command line's `rom chd` too).
  import RomDialog from "./RomDialog.svelte";
  import { api } from "./api";
  import RomPath from "./RomPath.svelte";
  import RomPicks from "./RomPicks.svelte";
  import { t, tError, type Key } from "./i18n";
  import { baseName } from "./page/common";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  type Action = "create" | "verify" | "info" | "extract" | "recompress";
  /** Each action: its name, what it does, its button. */
  const ACTIONS: [Action, Key, Key, Key][] = [
    ["create", "romChdCreate", "romChdCreateHint", "romChdRunCreate"],
    ["verify", "romChdVerify", "romChdVerifyHint", "romChdRunVerify"],
    ["info", "romChdInfo", "romChdInfoHint", "romChdRunInfo"],
    ["extract", "romChdExtract", "romChdExtractHint", "romChdRunExtract"],
    ["recompress", "romChdRecompress", "romChdRecompressHint", "romChdRunRecompress"],
  ];

  let action = $state<Action>("create");
  let inputs = $state<string[]>([]);
  let outDir = $state("");
  let codecs = $state("");
  let kind = $state("");
  let putAway = $state(false);

  const spec = $derived(ACTIONS.find((a) => a[0] === action)!);
  const needsOut = $derived(action === "recompress");
  /** Making or taking apart: what it came from can go out of the way. */
  const converts = $derived(action === "create" || action === "extract");
  const writes = $derived(action !== "verify" && action !== "info");
  const ready = $derived(inputs.length > 0 && (!needsOut || !!outDir.trim()));
  const pct = $derived(roms.progress ? (roms.progress.total ? Math.floor((roms.progress.done / roms.progress.total) * 100) : 0) : null);
  /** What a CHD is made from (Rust's list, as `chdman` takes it). */
  let inputTypes = $state<string[]>([]);
  api.romPickerTypes().then((x) => (inputTypes = x.chd), () => {});
  const filters = $derived(
    action === "create"
      ? [{ name: t("romChdInputs"), extensions: inputTypes }]
      : [{ name: "CHD", extensions: ["chd"] }],
  );

  /** Another action takes other files: the ones picked and the last result go. */
  function setAction(a: Action) {
    action = a;
    inputs = [];
    roms.chdOutcome = null;
    roms.toolError = "";
  }

  const text = (x: { ok: boolean; text: string; damaged: boolean }) =>
    x.damaged ? t("romChdDamaged") : x.ok ? (action === "extract" ? t("romChdExtracted", { n: x.text }) : x.text) : tError(x.text);
</script>

<RomDialog title={t("romChdTitle")} hint={t("romChdHint")} busy={pct} {onclose}>
  <label>{t("romChdAction")}
    <select value={action} onchange={(e) => setAction((e.currentTarget as HTMLSelectElement).value as Action)}>
      {#each ACTIONS as [id, name] (id)}<option value={id}>{t(name)}</option>{/each}
    </select>
  </label>
  <p class="hint">{t(spec[2])}</p>

  {#key action}
    <RomPicks label={t(action === "create" ? "romChdInputsCreate" : "romChdInputsChd")} bind:items={inputs} {filters} />
  {/key}
  {#if writes}
    <RomPath label={needsOut ? t("romChdOut") : t("romChdOutOptional")} bind:value={outDir} />
  {/if}
  {#if converts}
    <label class="check"><input type="checkbox" bind:checked={putAway} /> <span>{t("romChdPutAway")}<small>{t("romChdPutAwayHint")}</small></span></label>
  {/if}
  {#if action === "create" || action === "recompress"}
    <div class="row">
      {#if action === "create"}
        <label class="grow">{t("romChdKind")}
          <select bind:value={kind}>
            <option value="">{t("romChdKindAuto")}</option>
            <option value="cd">CD</option>
            <option value="dvd">DVD</option>
            <option value="hd">{t("romChdKindHd")}</option>
          </select>
        </label>
      {/if}
      <label class="grow">{t("romChdCodecs")} <input class="mono" bind:value={codecs} spellcheck="false" placeholder="lzma,zlib,huff,flac" /></label>
    </div>
  {/if}

  {#if roms.toolError}<p class="error" role="alert">{roms.toolError}</p>{/if}
  {#if roms.chdOutcome}
    <ul class="list">
      {#each roms.chdOutcome.items as x (x.path)}
        <li class:bad={!x.ok}><span class="name" title={x.path}>{baseName(x.path)}</span> <small class="muted out">{text(x)}</small></li>
      {/each}
    </ul>
    {#if roms.chdOutcome.stopped}<p class="muted">{t("romStopped")}</p>{/if}
    {#if roms.chdOutcome.made}<p class="done" role="status">{t("romChdMade", { n: roms.chdOutcome.made })}{roms.chdOutcome.putAway ? ` ${t("romChdPutAwayDone", { n: roms.chdOutcome.putAway })}` : ""}</p>{/if}
  {/if}

  {#snippet actions()}
    <button class="primary" disabled={!ready || !!roms.progress} onclick={() => roms.runChd(action, inputs, outDir.trim() || null, codecs, kind || null, converts && putAway)}>{t(spec[3])}</button>
  {/snippet}
</RomDialog>

<style>
  .out { white-space: pre-wrap; }
</style>
