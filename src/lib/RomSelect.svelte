<script lang="ts">
  // One game per family (1G1R): the regions of the DAT in use, in the
  // order liked; the languages, if the person wants them; what is done
  // with each kind of version; the order of the criteria. It only edits
  // the rule; the choice is Rust's (`rom::select`), made at the scan.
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

  // What is done with each kind of version: the rule's lines over the defaults.
  const accept = $derived.by(() => {
    const m = new Map<string, string>((choices?.kinds ?? []).map(([k, v]) => [k, v]));
    for (const l of lines(rule?.kinds ?? "")) {
      const [k, v] = l.split("=").map((x) => x.trim());
      if (k && v) m.set(k, v);
    }
    return m;
  });
  function setKind(kind: string, v: string) {
    if (!rule) return;
    const m = new Map(accept);
    m.set(kind, v);
    const defaults = new Map((choices?.kinds ?? []).map(([k, v]) => [k, v]));
    rule.kinds = [...m].filter(([k, x]) => defaults.get(k) !== x).map(([k, x]) => `${k}=${x}`).join("\n");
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
    void [rule.oneGame, rule.regions, rule.outsideRegions, rule.languages, rule.kinds, rule.criteria];
    const id = setTimeout(() => untrack(() => roms.rememberChoice()), 400);
    return () => clearTimeout(id);
  });

  /** The item being dragged (its value), to show it lifted. */
  let dragged = $state("");
  /** Drags an item of an ordered list to another place: the others make
   *  room as it passes; near the list's edges, the list scrolls. */
  function grab(e: PointerEvent, i: number, list: () => string[], put: (l: string[]) => void) {
    if (e.button !== 0 || (e.target as HTMLElement).closest("button")) return;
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
</script>

{#snippet ordered(field: "regions" | "languages", list: string[], left: string[], name: (s: string) => string, addLabel: string)}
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
    {#if !choices.families}
      <p class="muted">{t("romSelectNoFamilies")}</p>
    {:else}
      <label class="check"><input type="checkbox" bind:checked={rule.oneGame} /> <span>{t("romOneGame")}<small>{t("romOneGameHint")}</small></span></label>
      <div class="cols" class:off={!rule.oneGame}>
        <section>
          <h3>{t("romRegions")}</h3>
          <p class="hint">{t("romRegionsHint")}</p>
          {@render ordered("regions", regions, regionsLeft, regionName, t("romRegionAdd"))}
          <label class="check"><input type="checkbox" bind:checked={rule.outsideRegions} /> <span>{t("romOutsideRegions")}</span></label>
        </section>
        <section>
          <h3>{t("romLanguages")}</h3>
          <p class="hint">{t("romLanguagesHint")}</p>
          {#if !choices.languages.length}<p class="muted small">{t("romLanguagesNone")}</p>{/if}
          {@render ordered("languages", languages, languagesLeft, langName, t("romLanguageAdd"))}
        </section>
        <section>
          <h3>{t("romKinds")}</h3>
          <p class="hint">{t("romKindsHint")}</p>
          <div class="kinds">
            {#if !choices.kinds.length}<p class="muted small">{t("romKindsNone")}</p>{/if}
            {#each choices.kinds as [k, , n, example] (k)}
              <label class="kind" title={t("romKindExample", { example })}><span>{kindLabel(k)} <small class="muted">{t("romKindCount", { n: n.toLocaleString(LOCALES[settings.lang]) })}</small></span>
                <select value={accept.get(k)} onchange={(e) => setKind(k, (e.currentTarget as HTMLSelectElement).value)}>
                  <option value="yes">{t("romAcceptYes")}</option>
                  <option value="fallback">{t("romAcceptFallback")}</option>
                  <option value="never">{t("romAcceptNever")}</option>
                </select>
              </label>
            {/each}
          </div>
        </section>
        <section>
          <h3>{t("romCriteria")}</h3>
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
        </section>
      </div>
      <div class="row defaults">
        <p class="muted small grow">{t("romSelectAfter")}</p>
        <button onclick={() => roms.saveDefaultChoice()}>{t("romChoiceSaveDefault")}</button>
        <button disabled={!roms.hasDefaultChoice} onclick={() => roms.loadDefaultChoice(choices?.regions ?? [])}>{t("romChoiceLoadDefault")}</button>
      </div>
    {/if}
  {:else if !failed}
    <p class="muted">{t("romLoading")}</p>
  {/if}
</RomDialog>

<style>
  .cols { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 16px; }
  .cols.off { opacity: 0.5; pointer-events: none; }
  section { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
  h3 { margin: 0; font-size: var(--fs-sm); font-weight: 600; text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); }
  .order { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; max-height: 16rem; overflow-y: auto; }
  .order li { display: flex; align-items: center; gap: 4px; padding: 2px 4px; border-radius: 6px; background: var(--surface-2); cursor: grab; touch-action: none; user-select: none; }
  .order li.lifted { cursor: grabbing; outline: 2px solid var(--accent); background: var(--hover); }
  .order .grip { color: var(--muted); font-size: var(--fs-xs); }
  .defaults { align-items: center; gap: 8px; }
  .defaults p { margin: 0; }
  .order .pos { width: 1.6em; text-align: right; color: var(--muted); font-size: var(--fs-xs); font-variant-numeric: tabular-nums; }
  .order .v { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: var(--fs-sm); }
  .order button.icon { width: 24px; height: 24px; border-color: transparent; background: transparent; }
  .kinds { display: flex; flex-direction: column; gap: 4px; }
  label.kind { flex-direction: row; align-items: center; justify-content: space-between; gap: 8px; color: var(--text); }
  label.kind select { width: 14rem; flex: none; }
  .link { align-self: flex-start; height: auto; padding: 0; border: none; background: none; color: var(--accent); font-size: var(--fs-sm); }
  .link:hover:not(:disabled) { background: none; text-decoration: underline; }
</style>
