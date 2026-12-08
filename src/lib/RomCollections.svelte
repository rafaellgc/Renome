<script lang="ts">
  // "My collections": each system's collection saved with its DAT, the
  // choices made for it and the folder where it lives, and how the last
  // exam came out ("I have N of M"). Opening one puts its rule and its
  // folder in the list and examines it again.
  import { open } from "@tauri-apps/plugin-dialog";
  import RomDialog from "./RomDialog.svelte";
  import { confirm } from "./dialogs.svelte";
  import { t, LOCALES } from "./i18n";
  import { settings } from "./settings.svelte";
  import type { Roms, RomCollection } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let name = $state(roms.active?.system || roms.active?.name || "");
  let folder = $state("");
  // The folder that holds every file of the list, unless one was typed.
  // svelte-ignore state_referenced_locally
  roms.commonFolder().then((f) => (folder ||= f), () => {});

  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);
  const day = (iso: string) => new Date(iso).toLocaleDateString(LOCALES[settings.lang]);
  const canSave = $derived(!!roms.active && !!name.trim() && !!folder.trim());
  /** The collections by name. */
  const sorted = $derived([...roms.collections].sort((a, b) => a.name.localeCompare(b.name, LOCALES[settings.lang], { numeric: true, sensitivity: "base" })));
  /** The collection's DAT is not the one its last exam was made with (a
   *  newer version took its place). */
  const newDat = (c: RomCollection) => !!c.exam?.dat && c.step.rule.type === "rom" && c.step.rule.dats.trim() !== c.exam.dat;

  async function pick(then: (dir: string) => void) {
    const r = await open({ directory: true, title: t("romCollectionFolder") });
    if (typeof r === "string") then(r);
  }

  async function remove(c: RomCollection) {
    const ok = await confirm({ title: t("romCollections"), text: t("romCollectionDeleteAsk", { name: c.name }), ok: t("romCollectionDelete"), cancel: t("cancel"), danger: true });
    if (ok) await roms.removeCollection(c.id);
  }

  async function save() {
    const same = roms.collections.find((c) => c.name.toLowerCase() === name.trim().toLowerCase());
    if (same) {
      const ok = await confirm({ title: t("romCollections"), text: t("romCollectionReplace", { name: same.name }), ok: t("romCollectionReplaceOk"), cancel: t("cancel") });
      if (!ok) return;
    }
    await roms.saveCollection(name, folder.trim());
  }
</script>

<RomDialog title={t("romCollections")} hint={t("romCollectionsHint")} wide {onclose}>
  <h4>{t("romCollectionSaveTitle")}</h4>
  {#if !roms.active}
    <p class="muted">{t("romCollectionNeedDat")}</p>
  {:else}
    <label>{t("romCollectionName")} <input bind:value={name} spellcheck="false" /></label>
    <div class="row">
      <span class="grow mono" title={folder}>{folder || t("romCollectionNoFolder")}</span>
      <button onclick={() => pick((d) => (folder = d))}>{t("romCollectionPick")}</button>
      <button class="primary" disabled={!canSave} onclick={save}>{t("romCollectionSave")}</button>
    </div>
  {/if}

  <h4>{t("romCollectionsList")}</h4>
  {#if !roms.collections.length}
    <p class="muted">{t("romCollectionEmpty")}</p>
  {:else}
    <ul class="cols">
      {#each sorted as c (c.id)}
        <li class:here={roms.collectionId === c.id}>
          <div class="what">
            <span class="head">
              {#if newDat(c)}
              <span class="dot fresh" title={t("romCollectionNewDat")} role="img" aria-label={t("romCollectionNewDat")}></span>
            {:else if c.exam && c.exam.games}
              {@const whole = c.exam.complete >= c.exam.games}
              <span class="dot" class:whole class:short={!whole} title={t(whole ? "romCollectionWhole" : "romCollectionShort")} role="img" aria-label={t(whole ? "romCollectionWhole" : "romCollectionShort")}></span>
            {/if}
              <b>{c.name}</b>{#if roms.collectionId === c.id} <small class="tag">{t("romCollectionCurrent")}</small>{/if}
            </span>
            <small class="muted">{c.datName}</small>
            <small class="muted mono" title={c.folder}>{c.folder}</small>
            <small>
              {#if c.exam}
                {t("romCollectionExam", { complete: num(c.exam.complete), games: num(c.exam.games), date: day(c.exam.date) })}
                {#if c.exam.games}· {Math.floor((c.exam.complete / c.exam.games) * 100)}%{/if}
              {:else}
                <span class="muted">{t("romCollectionNoExam")}</span>
              {/if}
            </small>
          </div>
          <button class="primary-soft" onclick={() => roms.openCollection(c)}>{t("romCollectionOpen")}</button>
          <button onclick={() => pick((d) => roms.setCollectionFolder(c.id, d))}>{t("romCollectionPick")}</button>
          <button onclick={() => remove(c)}>{t("romCollectionDelete")}</button>
        </li>
      {/each}
    </ul>
  {/if}
</RomDialog>

<style>
  h4 { margin: 8px 0 2px; font-size: var(--fs-md); }
  .muted { color: var(--muted); }
  .row { display: flex; align-items: center; gap: 8px; }
  .grow { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .cols { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 6px; }
  .cols li { display: flex; align-items: center; gap: 8px; padding: 8px 10px; border: 1px solid var(--row-line); border-radius: 6px; }
  .cols li.here { border-color: var(--accent); }
  .what { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .what small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .head { display: flex; align-items: center; gap: 6px; }
  .tag { color: var(--accent); }
  .dot { display: inline-block; width: 10px; height: 10px; border-radius: 50%; flex: none; }
  .dot.whole { background: var(--success); }
  .dot.short { background: var(--warn); }
  /* A newer DAT waits for an exam: a ring, not a fill, in the accent. */
  .dot.fresh { box-sizing: border-box; background: transparent; border: 2.5px solid var(--accent); }
</style>
