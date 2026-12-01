<script lang="ts">
  // The frame every ROM tool window shares, so they all read the same way:
  // the title, one paragraph on what the tool does, the fields, and at the
  // foot the progress with Stop (while something runs), Close and the
  // tool's own action at the right. The styles of the fields inside
  // (`.row`, `.check`, `.list`…) are here too.
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import { api } from "./api";
  import { t } from "./i18n";
  import { dialog } from "./modal";

  let {
    title,
    hint = "",
    wide = false,
    busy = null,
    onclose,
    children,
    actions,
  }: {
    title: string;
    /** What the tool does, in one paragraph. */
    hint?: string;
    /** The large window (lists of games). */
    wide?: boolean;
    /** How far the work under way is, in percent (null: nothing runs). */
    busy?: number | null;
    onclose: () => void;
    children: Snippet;
    /** The tool's buttons, at the right of Close. */
    actions?: Snippet;
  } = $props();
</script>

<div class="overlay">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="modal tool" class:lg={wide} class:md={!wide} use:dialog onclick={(e) => e.stopPropagation()}>
    <header class="modal-head">
      <h2>{title}</h2>
      <button class="icon close" title={t("close")} aria-label={t("close")} onclick={onclose}><Icon name="x" size={18} /></button>
    </header>
    {#if hint}<p class="lead">{hint}</p>{/if}
    <div class="body">{@render children()}</div>
    <div class="modal-foot">
      {#if busy !== null}
        <span class="status" role="status">{t("romWorking", { p: busy })}</span>
        <button onclick={() => api.stopSearch()}>{t("stop")}</button>
      {/if}
      <span class="spacer"></span>
      <button onclick={onclose}>{t("close")}</button>
      {@render actions?.()}
    </div>
  </div>
</div>

<style>
  .tool { gap: 12px; }
  .lead { margin: -4px 0 0; font-size: var(--fs-sm); color: var(--muted); }
  .body { display: flex; flex-direction: column; gap: 12px; min-height: 0; overflow-y: auto; padding-right: 6px; }
  .modal-foot { align-items: center; }
  .status { color: var(--muted); font-size: var(--fs-sm); font-variant-numeric: tabular-nums; }
  .spacer { flex: 1; }

  /* The fields of the tools. */
  .tool :global(label) { display: flex; flex-direction: column; gap: 3px; font-size: var(--fs-sm); color: var(--muted); }
  .tool :global(label.check) { flex-direction: row; align-items: flex-start; gap: 6px; color: var(--text); }
  .tool :global(label.check > input) { margin-top: 2px; }
  .tool :global(label.check small) { display: block; color: var(--muted); font-size: var(--fs-xs); }
  .tool :global(.sub) { margin-left: 22px; }
  .tool :global(.row) { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
  .tool :global(.grow) { flex: 1; min-width: 12rem; }
  .tool :global(.muted) { color: var(--muted); }
  .tool :global(.small) { font-size: var(--fs-sm); }
  .tool :global(.hint) { margin: -6px 0 0; font-size: var(--fs-xs); color: var(--muted); }
  .tool :global(.error) { margin: 0; color: var(--danger); font-size: var(--fs-sm); }
  .tool :global(.done) { margin: 0; color: var(--success); font-weight: 600; }
  /* A result: a line of counts, then the list. */
  .tool :global(.chips) { display: flex; flex-wrap: wrap; gap: 6px; }
  .tool :global(.chip) { padding: 1px 9px; border-radius: 10px; font-size: var(--fs-sm); background: var(--surface-2); color: var(--muted); font-variant-numeric: tabular-nums; }
  .tool :global(.chip.ok) { background: var(--success-soft); color: var(--success); }
  .tool :global(.chip.warn) { background: var(--accent-soft); color: var(--accent); }
  .tool :global(.chip.bad) { background: var(--surface-2); color: var(--danger); }
  .tool :global(.list) { list-style: none; margin: 0; padding: 4px 6px; max-height: 15rem; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; border: 1px solid var(--row-line); border-radius: 6px; }
  .tool :global(.list li) { display: flex; gap: 8px; align-items: baseline; overflow-wrap: anywhere; font-size: var(--fs-sm); }
  .tool :global(.list li.bad .name) { color: var(--danger); }
  .tool :global(.list .mark) { flex: none; width: 1.2em; text-align: center; font-weight: 700; color: var(--success); }
  .tool :global(.list li.replace .mark) { color: var(--accent); }
  .tool :global(pre.out) { margin: 0; max-height: 20rem; overflow: auto; font-size: var(--fs-sm); white-space: pre-wrap; padding: 6px 8px; border: 1px solid var(--row-line); border-radius: 6px; background: var(--surface-2); user-select: text; }
</style>
