<script lang="ts">
  // The window that changes ROM files one by one, with no DAT: a trimmed
  // ROM restored or a ROM trimmed, a Nintendo 64 image put in another order
  // of bytes, a header taken off or put in. All the work is Rust's
  // (`renome_services::adjust`, the command line's `rom adjust` too); the
  // originals are never changed.
  import RomDialog from "./RomDialog.svelte";
  import RomPath from "./RomPath.svelte";
  import RomPicks from "./RomPicks.svelte";
  import { api } from "./api";
  import { t, tError, type Key } from "./i18n";
  import { baseName } from "./page/common";
  import type { Roms } from "./page/roms.svelte";
  import type { RomAdjustAction } from "./types";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  type Kind = "untrim" | "trim" | "n64" | "strip" | "insert";
  /** Each change: its name, what it does, the files it takes. */
  const KINDS: [Kind, Key, Key][] = [
    ["untrim", "romAdjustUntrim", "romAdjustUntrimHint"],
    ["trim", "romAdjustTrim", "romAdjustTrimHint"],
    ["n64", "romAdjustN64", "romAdjustN64Hint"],
    ["strip", "romAdjustStrip", "romAdjustStripHint"],
    ["insert", "romAdjustInsert", "romAdjustInsertHint"],
  ];
  /** Where the NES 2.0 database was last chosen (a convenience of this computer). */
  const DB_KEY = "renome.nesDb";
  function storedDb(): string {
    try {
      return localStorage.getItem(DB_KEY) ?? "";
    } catch {
      return "";
    }
  }
  function rememberDb(path: string) {
    try {
      localStorage.setItem(DB_KEY, path);
    } catch {
      /* not kept: chosen again next time */
    }
  }

  let kind = $state<Kind>("untrim");
  let inputs = $state<string[]>([]);
  let outDir = $state("");
  let replace = $state(false);
  let fill = $state<"" | "0" | "255">("");
  let order = $state<"z64" | "v64" | "n64">("z64");
  let header = $state<"nesDb" | "fds" | "snes" | "lynx" | "from">("nesDb");
  let headerFile = $state("");
  let nesDb = $state(storedDb());
  $effect(() => {
    if (nesDb.trim()) rememberDb(nesDb.trim());
  });

  const spec = $derived(KINDS.find((k) => k[0] === kind)!);
  const ready = $derived(
    inputs.length > 0 && (kind !== "insert" || (header === "from" ? !!headerFile.trim() : header === "nesDb" ? !!nesDb.trim() : true)),
  );
  const pct = $derived(roms.progress ? (roms.progress.total ? Math.floor((roms.progress.done / roms.progress.total) * 100) : 0) : null);

  function action(): RomAdjustAction {
    switch (kind) {
      case "untrim":
        return { kind, fill: fill === "" ? null : Number(fill) };
      case "n64":
        return { kind, to: order };
      case "insert":
        return {
          kind,
          header: header === "from" ? { kind: "from", file: headerFile.trim() } : header === "nesDb" ? { kind: "nesDb", file: nesDb.trim() } : { kind: header },
        };
      default:
        return { kind };
    }
  }

  /** The files this adjustment is done to (Rust's list, as the command
   *  line's). */
  let types = $state<string[]>([]);
  $effect(() => {
    api.romAdjustTypes(action()).then((x) => (types = x), () => {});
  });

  /** Another change takes other files: the ones picked and the last result go. */
  function setKind(k: Kind) {
    kind = k;
    inputs = [];
    roms.adjustOutcome = null;
    roms.toolError = "";
  }
</script>

<RomDialog title={t("romAdjustTitle")} hint={t("romAdjustHint")} busy={pct} {onclose}>
  <label>{t("romAdjustAction")}
    <select value={kind} onchange={(e) => setKind((e.currentTarget as HTMLSelectElement).value as Kind)}>
      {#each KINDS as [id, name] (id)}<option value={id}>{t(name)}</option>{/each}
    </select>
  </label>
  <p class="hint">{t(spec[2])}</p>

  {#if kind === "untrim"}
    <label>{t("romAdjustFill")}
      <select bind:value={fill}>
        <option value="">{t("romAdjustFillAuto")}</option>
        <option value="0">00</option>
        <option value="255">FF</option>
      </select>
    </label>
  {:else if kind === "n64"}
    <label>{t("romAdjustOrder")}
      <select bind:value={order}>
        <option value="z64">{t("romAdjustOrderZ64")}</option>
        <option value="v64">{t("romAdjustOrderV64")}</option>
        <option value="n64">{t("romAdjustOrderN64")}</option>
      </select>
    </label>
  {:else if kind === "insert"}
    <label>{t("romAdjustHeader")}
      <select bind:value={header}>
        <option value="nesDb">{t("romAdjustHeaderNesDb")}</option>
        <option value="fds">{t("romAdjustHeaderFds")}</option>
        <option value="snes">{t("romAdjustHeaderSnes")}</option>
        <option value="lynx">{t("romAdjustHeaderLynx")}</option>
        <option value="from">{t("romAdjustHeaderFrom")}</option>
      </select>
    </label>
    {#if header === "nesDb"}
      <div class="sub"><RomPath label={t("romAdjustNesDbFile")} bind:value={nesDb} pick="file" /></div>
      <p class="hint sub">{t("romAdjustNesDbHint")}</p>
    {:else if header === "from"}
      <div class="sub"><RomPath label={t("romAdjustHeaderFile")} bind:value={headerFile} pick="file" /></div>
      <p class="hint sub">{t("romAdjustHeaderFromHint")}</p>
    {/if}
  {/if}

  {#key kind}
    <RomPicks label={t("romAdjustInputs")} bind:items={inputs} filters={[{ name: t(spec[1]), extensions: types }]} />
  {/key}
  <label class="check"><input type="checkbox" bind:checked={replace} /> <span>{t("romAdjustReplace")}<small>{t("romAdjustReplaceHint")}</small></span></label>
  {#if !replace}
    <RomPath label={t("romChdOutOptional")} bind:value={outDir} />
  {/if}

  {#if roms.toolError}<p class="error" role="alert">{roms.toolError}</p>{/if}
  {#if roms.adjustOutcome}
    <ul class="list">
      {#each roms.adjustOutcome.items as x, i (i)}
        <li class:bad={!x.ok}><span class="name" title={x.ok ? x.path : x.from}>{baseName(x.ok ? x.path : x.from)}</span> <small class="muted">{x.ok ? t("romAdjustMadeOne") : tError(x.text)}</small></li>
      {/each}
    </ul>
    {#if roms.adjustOutcome.stopped}<p class="muted">{t("romStopped")}</p>{/if}
    {#if roms.adjustOutcome.made}<p class="done" role="status">{t("romAdjustDone", { n: roms.adjustOutcome.made })}{roms.adjustOutcome.replaced ? ` ${t("romAdjustReplacedN", { n: roms.adjustOutcome.replaced })}` : ""}</p>{/if}
  {/if}

  {#snippet actions()}
    <button class="primary" disabled={!ready || !!roms.progress} onclick={() => roms.runAdjust(action(), inputs, replace ? null : outDir.trim() || null, replace)}>{t("romAdjustRun")}</button>
  {/snippet}
</RomDialog>
