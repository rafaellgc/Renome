<script lang="ts">
  // "Where to find DAT files": what a DAT is and the preservation projects
  // that publish them, each with its address. Renome does not download
  // anything: the files are fetched from these places and put in the
  // library (the DAT window).
  import { openUrl } from "@tauri-apps/plugin-opener";
  import RomDialog from "./RomDialog.svelte";
  import { t, type Key } from "./i18n";

  let { onclose }: { onclose: () => void } = $props();

  /** The projects: the name, its address and the key of what it says of itself. */
  const PROJECTS: { name: string; url: string; text: Key }[] = [
    { name: "No-Intro", url: "https://no-intro.org", text: "romSrcNoIntro" },
    { name: "Redump", url: "http://redump.org/downloads/", text: "romSrcRedump" },
    { name: "TOSEC", url: "https://www.tosecdev.org", text: "romSrcTosec" },
    { name: "MAME", url: "https://www.mamedev.org", text: "romSrcMame" },
    { name: "Progetto-SNAPS", url: "https://www.progettosnaps.net", text: "romSrcSnaps" },
    { name: "FBNeo", url: "https://github.com/finalburnneo/FBNeo", text: "romSrcFbneo" },
    { name: "libretro database", url: "https://github.com/libretro/libretro-database", text: "romSrcLibretro" },
  ];
</script>

<RomDialog title={t("romSourcesTitle")} wide {onclose}>
  <h4>{t("romSourcesWhat")}</h4>
  <p>{t("romSourcesWhatText")}</p>
  <p>{t("romSourcesHow")}</p>

  <h4>{t("romSourcesProjects")}</h4>
  <ul class="projects">
    {#each PROJECTS as p (p.name)}
      <li>
        <b>{p.name}</b>
        <button class="link mono" onclick={() => openUrl(p.url)}>{p.url}</button>
        <span>{t(p.text)}</span>
      </li>
    {/each}
  </ul>
  <p class="muted">{t("romSourcesNote")}</p>
</RomDialog>

<style>
  h4 { margin: 8px 0 2px; font-size: var(--fs-md); }
  p { margin: 4px 0; }
  .muted { color: var(--muted); }
  .projects { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
  .projects li { display: flex; flex-direction: column; gap: 2px; padding: 8px 10px; border: 1px solid var(--row-line); border-radius: 6px; }
  .link { border: none; background: none; height: auto; padding: 0; color: var(--accent); align-self: flex-start; }
  .link:hover:not(:disabled) { background: none; text-decoration: underline; }
</style>
