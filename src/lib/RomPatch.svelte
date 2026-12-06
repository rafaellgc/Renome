<script lang="ts">
  // The patch window: one ROM or disc image, and the patches (IPS, IPS32,
  // UPS, BPS, PPF, xdelta) applied to it one after the other, in the order
  // of the list, into one new copy. All the work is Rust's
  // (`renome_services::patch`, the command line's `rom patch` too); the
  // original is never touched.
  import { open } from "@tauri-apps/plugin-dialog";
  import { untrack } from "svelte";
  import RomDialog from "./RomDialog.svelte";
  import RomPath from "./RomPath.svelte";
  import { api } from "./api";
  import { t, tError } from "./i18n";
  import { anyCase, baseName } from "./page/common";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  let rom = $state("");
  let patches = $state<string[]>([]);
  let outDir = $state("");
  let fixSums = $state(true);
  /** The ROMs inside the archive picked, when it holds several, and the one chosen. */
  let inArchive = $state<string[]>([]);
  let inside = $state("");
  const isArchive = (p: string) => /\.(zip|7z|rar)$/i.test(p.trim());
  $effect(() => {
    const p = rom.trim();
    inArchive = [];
    inside = "";
    if (!isArchive(p)) return;
    api.romPatchInside(p).then(
      (l) => {
        if (rom.trim() !== p) return;
        inArchive = l.length > 1 ? l : [];
        inside = inArchive[0] ?? "";
      },
      () => {},
    );
  });

  /** Another ROM, other patches or options: the last result was for
   *  what was picked before, so it goes. */
  let picked = "";
  $effect(() => {
    const now = JSON.stringify([rom.trim(), patches, outDir.trim(), fixSums, inside]);
    if (picked && now !== picked) {
      untrack(() => {
        roms.patchOutcome = null;
        roms.toolError = "";
      });
    }
    picked = now;
  });

  /** The patch files Rust reads (its list, as the command line's). */
  let patchTypes = $state<string[]>([]);
  api.romPickerTypes().then((x) => (patchTypes = x.patch), () => {});
  const text = (s: string) => {
    const [key, detail] = s.split(": ", 2);
    return detail ? `${tError(key)}: ${detail}` : tError(key);
  };

  /** A note on a patch (`key: patch name`), as "name: text". */
  const note = (s: string) => {
    const [key, name] = s.split(": ", 2);
    return name ? ` · ${name}: ${tError(key)}` : ` · ${tError(key)}`;
  };

  async function addPatches() {
    const p = await open({ title: t("romPatchPatches"), multiple: true, filters: anyCase([{ name: t("romPatchFiles"), extensions: patchTypes }]) });
    if (!p) return;
    patches = [...patches, ...(Array.isArray(p) ? p : [p]).filter((x) => !patches.includes(x))];
  }
  function move(i: number, d: -1 | 1) {
    const l = [...patches];
    [l[i], l[i + d]] = [l[i + d], l[i]];
    patches = l;
  }
</script>

<RomDialog title={t("romPatchTitle")} hint={t("romPatchHint")} {onclose}>
  <RomPath label={t("romPatchRom")} bind:value={rom} pick="file" />
  {#if inArchive.length}
    <label class="field">
      <span class="label">{t("romPatchInside")}</span>
      <select bind:value={inside}>
        {#each inArchive as n (n)}<option value={n}>{n}</option>{/each}
      </select>
    </label>
  {/if}
  <div class="patches" role="group" aria-label={t("romPatchPatches")}>
    <div class="head">
      <span class="label">{t("romPatchPatches")}</span>
      <button onclick={addPatches}>{t("romPatchAdd")}</button>
    </div>
    {#if patches.length}
      <ol class="order">
        {#each patches as p, i (p)}
          <li>
            <span class="pos">{i + 1}</span>
            <span class="v" title={p}>{baseName(p)}</span>
            <button class="icon" disabled={i === 0} title={t("up")} aria-label={t("up")} onclick={() => move(i, -1)}>↑</button>
            <button class="icon" disabled={i === patches.length - 1} title={t("down")} aria-label={t("down")} onclick={() => move(i, 1)}>↓</button>
            <button class="icon" title={t("romRemoveItem")} aria-label={t("romRemoveItem")} onclick={() => (patches = patches.filter((_, k) => k !== i))}>✕</button>
          </li>
        {/each}
      </ol>
      {#if patches.length > 1}<p class="hint">{t("romPatchOrderHint")}</p>{/if}
    {:else}
      <p class="muted small">{t("romNoneChosen")}</p>
    {/if}
  </div>
  <RomPath label={t("romChdOutOptional")} bind:value={outDir} />
  <label class="check"><input type="checkbox" bind:checked={fixSums} /> <span>{t("romPatchFix")}<small>{t("romPatchFixHint")}</small></span></label>

  {#if roms.toolError}<p class="error" role="alert">{roms.toolError}</p>{/if}
  {#if roms.patchOutcome}
    <ul class="list">
      {#each roms.patchOutcome.items as x (x.path + x.text)}
        <li class:bad={!x.ok}><span class="name" title={x.path}>{baseName(x.path)}</span> <small class="muted">{x.ok ? t("romPatchMade") + (x.fixed.length ? " · " + t("romPatchFixed", { n: x.fixed.join("; ") }) : "") + x.notes.map(note).join("") : text(x.text)}</small></li>
      {/each}
    </ul>
    {#if roms.patchOutcome.made}<p class="done" role="status">{t("romPatchDone", { n: roms.patchOutcome.made })}</p>{/if}
  {/if}

  {#snippet actions()}
    <button class="primary" disabled={!rom.trim() || !patches.length} onclick={() => roms.runPatch(rom.trim(), patches, outDir.trim() || null, fixSums, inArchive.length ? inside : null)}>{t("romPatchRun")}</button>
  {/snippet}
</RomDialog>

<style>
  .patches { display: flex; flex-direction: column; gap: 6px; }
  .head { display: flex; align-items: center; gap: 8px; justify-content: space-between; }
  .label { font-size: var(--fs-sm); color: var(--muted); }
  .field { display: flex; flex-direction: column; gap: 4px; }
  .order { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; }
  .order li { display: flex; align-items: center; gap: 4px; padding: 2px 4px; border-radius: 6px; background: var(--surface-2); }
  .order .pos { width: 1.6em; text-align: right; color: var(--muted); font-size: var(--fs-xs); }
  .order .v { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: var(--fs-sm); }
  .order button.icon { width: 24px; height: 24px; border-color: transparent; background: transparent; }
</style>
