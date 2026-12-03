<script lang="ts">
  // The game selection of the DAT in use. Left, for any DAT: the kinds of
  // version kept (unticked ones are left out) and the languages wanted.
  // Right, one game per family (1G1R): the regions in the order liked and
  // the order of the criteria; only for a DAT that says which games are
  // versions of one another (shown, but off, for any other). It only
  // edits the rule; the selection is Rust's (`rom::select`), made at the
  // scan from each game's name in the DAT.
  import { untrack } from "svelte";
  import RomDialog from "./RomDialog.svelte";
  import { api } from "./api";
  import { t, LOCALES, type Key } from "./i18n";
  import { settings } from "./settings.svelte";
  import type { Roms } from "./page/roms.svelte";

  let { roms, onclose }: { roms: Roms; onclose: () => void } = $props();

  type Choices = Awaited<ReturnType<typeof api.romChoices>>;
  let choices = $state<Choices | null>(null);
  let failed = $state("");
  const rule = $derived(roms.rule?.rule.type === "rom" ? roms.rule.rule : null);
  const dat = $derived(roms.active?.path ?? "");

  $effect(() => {
    if (!dat) return;
    api.romChoices(dat).then(
      (c) => {
        choices = c;
        // The first time: every region of the DAT, for the person to take
        // some out and order the rest.
        if (rule && !rule.regions.trim() && c.regions.length) rule.regions = c.regions.join("\n");
      },
      (e) => (failed = String(e)),
    );
  });

  const lines = (s: string) => s.split("\n").map((l) => l.trim()).filter(Boolean);
  const regions = $derived(rule ? lines(rule.regions) : []);
  const languages = $derived(rule ? lines(rule.languages) : []);
  const regionsLeft = $derived((choices?.regions ?? []).filter((r) => !regions.includes(r)));
  const languagesLeft = $derived((choices?.languages ?? []).filter((l) => !languages.includes(l)));

  const langName = (code: string) => {
    try {
      const n = new Intl.DisplayNames([LOCALES[settings.lang]], { type: "language" }).of(code);
      return n && n !== code ? `${n} (${code})` : code;
    } catch {
      return code;
    }
  };
  /** A region as the DAT writes it, with capitals. */
  const regionName = (r: string) => r.replace(/\b\w/g, (c) => c.toUpperCase()).replace(/\bUsa\b/, "USA").replace(/\bUk\b/, "UK");

  function move(field: "regions" | "languages", list: string[], i: number, d: -1 | 1) {
    if (!rule) return;
    const l = [...list];
    const j = i + d;
    if (j < 0 || j >= l.length) return;
    [l[i], l[j]] = [l[j], l[i]];
    rule[field] = l.join("\n");
  }
  function drop(field: "regions" | "languages", list: string[], i: number) {
    if (!rule) return;
    rule[field] = list.filter((_, k) => k !== i).join("\n");
  }
  function add(field: "regions" | "languages", list: string[], v: string) {
    if (!rule || !v) return;
    rule[field] = [...list, v].join("\n");
  }

  /** The kinds left out (`kind=never` lines; any other line keeps it). */
  const leftOut = $derived(
    new Set(
      lines(rule?.kinds ?? "")
        .map((l) => l.split("=").map((x) => x.trim()))
        .filter(([k, v]) => k && v === "never")
        .map(([k]) => k),
    ),
  );
  /** The regions wanted (the rule's list; empty: all of the DAT's). */
  const onlyRegions = $derived(rule ? lines(rule.onlyRegions) : []);
  const regionOn = (r: string) => !onlyRegions.length || onlyRegions.includes(r);
  function setRegion(r: string, on: boolean) {
    if (!rule || !choices) return;
    const all = choices.regions;
    const now = onlyRegions.length ? onlyRegions : all;
    const next = on ? all.filter((x) => now.includes(x) || x === r) : now.filter((x) => x !== r);
    // Every region wanted is the same as no list; the last one stays.
    if (!next.length) return;
    rule.onlyRegions = next.length === all.length ? "" : next.join("\n");
  }
  function setKept(kind: string, kept: boolean) {
    if (!rule) return;
    const out = new Set(leftOut);
    if (kept) out.delete(kind);
    else out.add(kind);
    rule.kinds = [...out].map((k) => `${k}=never`).join("\n");
  }

  const criteria = $derived.by(() => {
    const all = choices?.criteria ?? [];
    const said = (rule?.criteria ?? "").split(",").map((w) => w.trim()).filter((w) => all.includes(w));
    return [...said, ...all.filter((c) => !said.includes(c))];
  });
  function moveCriterion(i: number, d: -1 | 1) {
    if (!rule) return;
    const l = [...criteria];
    const j = i + d;
    if (j < 0 || j >= l.length) return;
    [l[i], l[j]] = [l[j], l[i]];
    rule.criteria = l.join(",");
  }
  // The choice is kept for the DAT in use as it is changed.
  $effect(() => {
    if (!rule) return;
    void [rule.oneGame, rule.regions, rule.outsideRegions, rule.onlyRegions, rule.languages, rule.kinds, rule.criteria];
    const id = setTimeout(() => untrack(() => roms.rememberChoice()), 400);
    return () => clearTimeout(id);
  });

  /** The item being dragged (its value), to show it lifted. */
  let dragged = $state("");
  /** Drags an item of an ordered list to another place: the others make
   *  room as it passes; near the list's edges, the list scrolls. */
  function grab(e: PointerEvent, i: number, list: () => string[], put: (l: string[]) => void) {
    if (e.button !== 0 || (e.target as HTMLElement).closest("button")) return;
    if ((e.currentTarget as HTMLElement).closest("fieldset:disabled")) return;
    const ol = (e.currentTarget as HTMLElement).parentElement;
    if (!ol) return;
    e.preventDefault();
    let at = i;
    let y = e.clientY;
    dragged = list()[i];
    const over = () => {
      const rows = [...ol.querySelectorAll(":scope > li")] as HTMLElement[];
      let to = 0;
      rows.forEach((r, k) => {
        if (k === at) return;
        const b = r.getBoundingClientRect();
        if (b.top + b.height / 2 < y) to++;
      });
      if (to === at) return;
      const l = [...list()];
      const [v] = l.splice(at, 1);
      l.splice(to, 0, v);
      put(l);
      at = to;
    };
    const scroll = setInterval(() => {
      const b = ol.getBoundingClientRect();
      const d = y < b.top + 28 ? -10 : y > b.bottom - 28 ? 10 : 0;
      if (!d) return;
      ol.scrollTop += d;
      over();
    }, 30);
    const move = (m: PointerEvent) => {
      y = m.clientY;
      over();
    };
    const up = () => {
      clearInterval(scroll);
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", up);
      dragged = "";
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", up);
  }
  const putLines = (field: "regions" | "languages") => (l: string[]) => rule && (rule[field] = l.join("\n"));
  const putCriteria = (l: string[]) => rule && (rule.criteria = l.join(","));

  const kindLabel = (k: string) => t(`romKind_${k}` as Key);
  const criterionLabel = (c: string) => t(`romCriterion_${c}` as Key);
  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);
</script>

{#snippet ordered(field: "regions" | "languages", list: string[], left: string[], name: (s: string) => string, addLabel: string)}
  {#if list.length}
    <ol class="order">
      {#each list as v, i (v)}
        <li class:lifted={dragged === v} title={t("romDragHint")} onpointerdown={(e) => grab(e, i, () => (field === "regions" ? regions : languages), putLines(field))}>
          <span class="grip" aria-hidden="true">⠿</span>
          <span class="pos">{i + 1}</span>
          <span class="v">{name(v)}</span>
          <button class="icon" disabled={i === 0} title={t("up")} aria-label={t("up")} onclick={() => move(field, list, i, -1)}>↑</button>
          <button class="icon" disabled={i === list.length - 1} title={t("down")} aria-label={t("down")} onclick={() => move(field, list, i, 1)}>↓</button>
          <button class="icon" title={t("romRemoveItem")} aria-label={t("romRemoveItem")} onclick={() => drop(field, list, i)}>✕</button>
        </li>
      {/each}
    </ol>
  {/if}
  {#if left.length}
    <select value="" onchange={(e) => { const v = (e.currentTarget as HTMLSelectElement).value; (e.currentTarget as HTMLSelectElement).value = ""; add(field, list, v); }}>
      <option value="" disabled>{addLabel}</option>
      {#each left as v (v)}<option value={v}>{name(v)}</option>{/each}
    </select>
  {/if}
{/snippet}

<RomDialog title={t("romSelectTitle")} hint={t("romSelectHint")} wide {onclose}>
  {#if failed}<p class="error">{failed}</p>{/if}
  {#if rule && choices}
    <div class="grid">
      <!-- For any DAT. -->
      <div class="col">
        <section class="panel">
          <h3>{t("romKinds")}</h3>
          <p class="hint">{t("romKindsHint")}</p>
          {#if !choices.kinds.length}
            <p class="muted small">{t("romKindsNone")}</p>
          {:else}
            <div class="kinds">
              {#each choices.kinds as [k, , n, example] (k)}
                <label class="kind" title={t("romKindExample", { example })}>
                  <input type="checkbox" checked={!leftOut.has(k)} onchange={(e) => setKept(k, (e.currentTarget as HTMLInputElement).checked)} />
                  <span class="name">{kindLabel(k)}</span>
                  <span class="count">{num(n)}</span>
                </label>
              {/each}
            </div>
          {/if}
        </section>
        <section class="panel">
          <h3>{t("romOnlyRegions")}</h3>
          <p class="hint">{t("romOnlyRegionsHint")}</p>
          {#if !choices.regions.length}
            <p class="muted small">{t("romOnlyRegionsNone")}</p>
          {:else}
            <div class="kinds">
              {#each choices.regions as r (r)}
                <label class="kind">
                  <input type="checkbox" checked={regionOn(r)} disabled={regionOn(r) && onlyRegions.length === 1} onchange={(e) => setRegion(r, (e.currentTarget as HTMLInputElement).checked)} />
                  <span class="name">{regionName(r)}</span>
                  <span class="count">{num(choices.regionCounts?.[r] ?? 0)}</span>
                </label>
              {/each}
            </div>
            {#if onlyRegions.length}<button class="link" onclick={() => rule && (rule.onlyRegions = "")}>{t("romOnlyRegionsAll")}</button>{/if}
          {/if}
        </section>
        <section class="panel">
          <h3>{t("romLanguages")}</h3>
          <p class="hint">{t("romLanguagesHint")}</p>
          {#if !choices.languages.length && !languages.length}
            <p class="muted small">{t("romLanguagesNone")}</p>
          {:else}
            {#if !languages.length}<p class="all small">{t("romLanguagesAll")}</p>{/if}
            {@render ordered("languages", languages, languagesLeft, langName, t("romLanguageAdd"))}
          {/if}
        </section>
      </div>

      <!-- One game per family: only for a DAT with families. -->
      <section class="panel onegame" class:unavailable={!choices.families}>
        <label class="check head">
          <!-- Without families it shows off, whatever the rule keeps for a parent/clone DAT. -->
          <input type="checkbox" checked={rule.oneGame && choices.families} disabled={!choices.families} onchange={(e) => rule && (rule.oneGame = (e.currentTarget as HTMLInputElement).checked)} />
          <span>{t("romOneGame")}</span>
        </label>
        <p class="hint">{t("romOneGameHint")}</p>
        {#if !choices.families}
          <p class="note">{t("romSelectNoFamilies")}</p>
        {/if}
        <fieldset disabled={!choices.families || !rule.oneGame}>
          <div class="part">
            <h4>{t("romRegions")}</h4>
            <p class="hint">{t("romRegionsHint")}</p>
            {@render ordered("regions", regions, regionsLeft, regionName, t("romRegionAdd"))}
            <label class="check"><input type="checkbox" bind:checked={rule.outsideRegions} /> <span>{t("romOutsideRegions")}</span></label>
          </div>
          <div class="part">
            <h4>{t("romCriteria")}</h4>
            <p class="hint">{t("romCriteriaHint")}</p>
            <ol class="order">
              {#each criteria as c, i (c)}
                <li class:lifted={dragged === c} title={t("romDragHint")} onpointerdown={(e) => grab(e, i, () => criteria, putCriteria)}>
                  <span class="grip" aria-hidden="true">⠿</span>
                  <span class="pos">{i + 1}</span>
                  <span class="v">{criterionLabel(c)}</span>
                  <button class="icon" disabled={i === 0} title={t("up")} aria-label={t("up")} onclick={() => moveCriterion(i, -1)}>↑</button>
                  <button class="icon" disabled={i === criteria.length - 1} title={t("down")} aria-label={t("down")} onclick={() => moveCriterion(i, 1)}>↓</button>
                </li>
              {/each}
            </ol>
            <button class="link" onclick={() => rule && (rule.criteria = "")}>{t("romCriteriaDefault")}</button>
          </div>
        </fieldset>
      </section>
    </div>
    <div class="row defaults">
      <p class="muted small grow">{t("romSelectAfter")}</p>
      <button onclick={() => roms.saveDefaultChoice()}>{t("romChoiceSaveDefault")}</button>
      <button disabled={!roms.hasDefaultChoice} onclick={() => roms.loadDefaultChoice(choices?.regions ?? [])}>{t("romChoiceLoadDefault")}</button>
    </div>
  {:else if !failed}
    <p class="muted">{t("romLoading")}</p>
  {/if}
</RomDialog>

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 14px; align-items: start; }
  .col { display: flex; flex-direction: column; gap: 14px; min-width: 0; }
  .panel { display: flex; flex-direction: column; gap: 8px; min-width: 0; padding: 12px 14px; border: 1px solid var(--border); border-radius: 10px; background: var(--surface-2); }
  .panel .hint { margin: 0; }
  h3, h4 { margin: 0; font-weight: 600; }
  h3 { font-size: var(--fs-md, 1rem); }
  h4 { font-size: var(--fs-sm); text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); }
  .onegame .head { font-size: var(--fs-md, 1rem); font-weight: 600; color: var(--text); }
  .onegame.unavailable .head { color: var(--muted); }
  .note { margin: 0; padding: 8px 10px; border-left: 3px solid var(--accent); border-radius: 6px; background: var(--surface); font-size: var(--fs-sm); }
  fieldset { display: flex; flex-direction: column; gap: 14px; margin: 0; padding: 0; border: none; min-width: 0; }
  fieldset:disabled { opacity: 0.5; }
  fieldset:disabled .order li { cursor: default; }
  .part { display: flex; flex-direction: column; gap: 6px; padding-top: 10px; border-top: 1px solid var(--border); min-width: 0; }
  .all { margin: 0; color: var(--muted); font-style: italic; }
  .order { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; max-height: 15rem; overflow-y: auto; }
  .order li { display: flex; align-items: center; gap: 4px; padding: 2px 4px; border-radius: 6px; background: var(--surface); cursor: grab; touch-action: none; user-select: none; }
  .order li.lifted { cursor: grabbing; outline: 2px solid var(--accent); background: var(--hover); }
  .order .grip { color: var(--muted); font-size: var(--fs-xs); }
  .order .pos { width: 1.6em; text-align: right; color: var(--muted); font-size: var(--fs-xs); font-variant-numeric: tabular-nums; }
  .order .v { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: var(--fs-sm); }
  .order button.icon { width: 24px; height: 24px; border-color: transparent; background: transparent; }
  .kinds { display: flex; flex-direction: column; gap: 1px; max-height: 20rem; overflow-y: auto; }
  label.kind { display: flex; flex-direction: row; align-items: center; gap: 8px; padding: 3px 6px; border-radius: 6px; color: var(--text); font-size: var(--fs-sm); cursor: pointer; }
  label.kind:hover { background: var(--hover); }
  label.kind .name { flex: 1; min-width: 0; }
  label.kind .count { color: var(--muted); font-size: var(--fs-xs); font-variant-numeric: tabular-nums; }
  label.kind:has(input:not(:checked)) .name { color: var(--muted); text-decoration: line-through; }
  .defaults { align-items: center; gap: 8px; }
  .defaults p { margin: 0; }
  .link { align-self: flex-start; height: auto; padding: 0; border: none; background: none; color: var(--accent); font-size: var(--fs-sm); }
  .link:hover:not(:disabled) { background: none; text-decoration: underline; }
</style>
