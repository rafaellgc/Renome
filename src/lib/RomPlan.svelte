<script lang="ts">
  // What a rebuild's plan says before anything is touched, as counts and a
  // list, with what was left out and why; and, once run, what was done.
  import { t, LOCALES } from "./i18n";
  import { settings } from "./settings.svelte";
  import type { Roms } from "./page/roms.svelte";

  let { roms, quarantine = false }: { roms: Roms; /** Whether the files used go to a quarantine folder. */ quarantine?: boolean } = $props();

  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);
  const plan = $derived(roms.plan);
  const sum = $derived(plan?.totals);
</script>

{#if roms.rebuildError}<p class="error" role="alert">{roms.rebuildError}</p>{/if}

{#if plan && sum}
  <div class="chips" aria-label={t("romPlanTitle")}>
    <span class="chip ok">{t("romPlanTodo", { n: num(plan.todo) })}</span>
    {#if sum.replaced}<span class="chip warn">{t("romPlanReplaced", { n: num(sum.replaced) })}</span>{/if}
      <span class="chip">{t("romPlanSame", { n: num(sum.same) })}</span>
      {#if sum.partial}<span class="chip">{t("romPlanPartial", { n: num(sum.partial) })}</span>{/if}
      {#if sum.absent}<span class="chip">{t("romPlanAbsent", { n: num(sum.absent) })}</span>{/if}
      {#if sum.disks}<span class="chip">{t("romPlanDisks", { n: num(sum.disks) })}</span>{/if}
      {#if quarantine && plan.movable}<span class="chip">{t("romPlanMovable", { n: num(plan.movable) })}</span>{/if}
    {#if sum.conflicts}<span class="chip bad">{t("romPlanConflicts", { n: num(sum.conflicts) })}</span>{/if}
  </div>
  {#if plan.todo}
    <ul class="list">
      {#each plan.games as g (g.target)}
        <li class={g.action}>
          <span class="mark">{g.action === "replace" ? "~" : "+"}</span>
          <span class="name">{g.name}</span>
          <small class="muted">{g.dat}{g.missing.length ? ` · ${t("romPlanMissing", { n: g.missing.length })}` : ""}</small>
        </li>
      {/each}
      {#if plan.todo > plan.games.length}<li class="muted">{t("romRebuildMore")}</li>{/if}
    </ul>
  {:else}
    <p class="muted">{t("romRebuildNothing")}</p>
  {/if}
  {#if plan.conflicts.length}
    <details class="left">
      <summary>{t("romPlanLeftOut", { n: num(plan.conflicts.length) })}</summary>
      <ul class="list">
        {#each plan.conflicts as c, i (i)}
          <li class="bad"><span class="name">{t("romRebuildConflict", { game: c.game, item: c.item, why: c.why })}</span></li>
        {/each}
      </ul>
    </details>
  {/if}
{/if}

{#if roms.rebuilt}
  <p class="done" role="status">
    {t("romRebuildDone", { made: num(roms.rebuilt.made), replaced: num(roms.rebuilt.replaced), moved: num(roms.rebuilt.moved) })}
  </p>
{/if}

<style>
  .left summary { cursor: pointer; color: var(--danger); font-size: var(--fs-sm); }
  .left .list { margin-top: 4px; }
</style>
