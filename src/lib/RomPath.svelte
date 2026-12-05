<script lang="ts">
  // One path of a ROM tool: the field (it can be typed or pasted) and the
  // button that picks it: a folder, a file to read, or a file to write.
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { t } from "./i18n";
  import { anyCase } from "./page/common";

  let {
    label,
    value = $bindable(""),
    pick = "folder",
    filters,
    defaultPath,
  }: {
    label: string;
    value?: string;
    pick?: "folder" | "file" | "save";
    filters?: { name: string; extensions: string[] }[];
    defaultPath?: string;
  } = $props();

  async function choose() {
    const p =
      pick === "save"
        ? await save({ title: label, defaultPath: value || defaultPath, filters })
        : await open({ title: label, directory: pick === "folder", filters: anyCase(filters), defaultPath: value || undefined });
    if (p && !Array.isArray(p)) value = p;
  }
</script>

<div class="path">
  <label>{label} <input bind:value spellcheck="false" /></label>
  <button onclick={choose}>{t("romRebuildChoose")}</button>
</div>

<style>
  .path { display: flex; align-items: flex-end; gap: 8px; }
  .path label { flex: 1; min-width: 0; }
</style>
