<script lang="ts">
  // The files and folders a ROM tool works on: picked in one go or several
  // (each pick adds to the list), shown by name with the whole path as the
  // tip, and cleared with one click.
  import { open } from "@tauri-apps/plugin-dialog";
  import { t } from "./i18n";
  import { anyCase, baseName } from "./page/common";

  let {
    label,
    items = $bindable([]),
    files = true,
    folders = true,
    filters,
  }: {
    label: string;
    items?: string[];
    /** Whether files can be picked, and folders. */
    files?: boolean;
    folders?: boolean;
    filters?: { name: string; extensions: string[] }[];
  } = $props();

  const SHOWN = 50;

  async function add(directory: boolean) {
    const p = await open({ title: label, multiple: true, directory, ...(directory ? {} : { filters: anyCase(filters) }) });
    if (!p) return;
    items = [...new Set([...items, ...(Array.isArray(p) ? p : [p])])];
  }
</script>

<div class="picks" role="group" aria-label={label}>
  <div class="head">
    <span class="label">{label}</span>
    <span class="muted">{items.length ? t("romChdPicked", { n: items.length }) : t("romNoneChosen")}</span>
    {#if items.length}<button class="link" onclick={() => (items = [])}>{t("romClearPicks")}</button>{/if}
  </div>
  <div class="buttons">
    {#if files}<button onclick={() => add(false)}>{t("romPickFiles")}</button>{/if}
    {#if folders}<button onclick={() => add(true)}>{t("romPickFolders")}</button>{/if}
  </div>
  {#if items.length}
    <ul class="list">
      {#each items.slice(0, SHOWN) as p (p)}<li title={p}><span class="name">{baseName(p) || p}</span></li>{/each}
      {#if items.length > SHOWN}<li class="muted">{t("romRebuildMore")}</li>{/if}
    </ul>
  {/if}
</div>

<style>
  .picks { display: flex; flex-direction: column; gap: 6px; }
  .head { display: flex; align-items: baseline; gap: 8px; font-size: var(--fs-sm); }
  .label { color: var(--muted); }
  .buttons { display: flex; gap: 8px; flex-wrap: wrap; }
  .link { margin-left: auto; height: auto; padding: 0; border: none; background: none; color: var(--accent); }
  .link:hover:not(:disabled) { background: none; text-decoration: underline; }
  .list { max-height: 9rem; }
</style>
