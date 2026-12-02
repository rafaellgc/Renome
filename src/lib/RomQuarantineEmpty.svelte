<script lang="ts">
  // Under the rebuild's quarantine folder: what is already in it, and a
  // button that sends it to the Trash, all of it or only what is older
  // than some days. Counted again as the folder or the days change and
  // after each rebuild (`recount`). A folder not made yet shows nothing.
  // All the work is Rust's (`rom::quarantine`, the command line's
  // `rom empty-quarantine` too).
  import { api } from "./api";
  import { t, tError, LOCALES } from "./i18n";
  import { settings } from "./settings.svelte";
  import type { RomQuarantineCleaned } from "./types";

  let { dir, recount = 0 }: { dir: string; recount?: unknown } = $props();

  let older = $state(false);
  let days = $state(30);
  let counted = $state<RomQuarantineCleaned | null>(null);
  let done = $state<RomQuarantineCleaned | null>(null);
  let error = $state("");
  let working = $state(false);

  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);
  const mb = (b: number) => (b / 1_000_000).toLocaleString(LOCALES[settings.lang], { maximumFractionDigits: 1 });
  const age = () => (older ? Math.max(0, Math.floor(days) || 0) : null);

  let asked = 0;
  $effect(() => {
    void recount;
    const d = dir.trim();
    const a = age();
    const mine = ++asked;
    error = "";
    // The old count stays until the new one comes, so nothing jumps.
    if (!d) {
      counted = null;
      return;
    }
    // A folder not there yet is no error: the rebuild makes it.
    api.romEmptyQuarantine(d, a, true).then(
      (r) => {
        if (mine === asked) counted = r;
      },
      () => {
        if (mine === asked) counted = null;
      },
    );
  });

  async function empty() {
    if (!counted?.files || working) return;
    working = true;
    done = null;
    error = "";
    try {
      done = await api.romEmptyQuarantine(dir.trim(), age(), false);
      counted = await api.romEmptyQuarantine(dir.trim(), age(), true);
    } catch (e) {
      error = tError(e);
    } finally {
      working = false;
    }
  }
</script>

{#if counted && (counted.files || counted.kept)}
  <div class="box">
    <p class="muted" role="status">
      {counted.files ? t("romQuarantineWillGo", { n: num(counted.files), mb: mb(counted.bytes) }) : t("romQuarantineNothing")}
      {#if counted.kept}{" "}{t("romQuarantineKept", { n: num(counted.kept) })}{/if}
    </p>
    <div class="row">
      <label class="check"><input type="checkbox" bind:checked={older} /> <span>{t("romQuarantineOlder")}</span></label>
      {#if older}<input class="days" type="number" min="0" step="1" bind:value={days} aria-label={t("romQuarantineDays")} />{/if}
      <button class="grow-none" disabled={!counted.files || working} onclick={empty}>{t("romQuarantineRun")}</button>
    </div>
  </div>
{/if}
{#if error}<p class="error" role="alert">{error}</p>{/if}
{#if done}
  <p class="done" role="status">{t("romQuarantineSent", { n: num(done.files), mb: mb(done.bytes) })}</p>
  {#if done.errors.length}
    <ul class="list">
      {#each done.errors as [path, why], i (i)}<li class="bad"><span class="name" title={path}>{path}</span> <small class="muted">{tError(why)}</small></li>{/each}
    </ul>
  {/if}
{/if}

<style>
  .box { display: flex; flex-direction: column; gap: 4px; margin-top: 8px; font-size: var(--fs-sm); }
  .box p, .done { margin: 0; font-size: var(--fs-sm); }
  .row { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
  .days { width: 5em; }
  .grow-none { margin-left: auto; }
</style>
