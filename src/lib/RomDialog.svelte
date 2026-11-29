<script lang="ts">
  // ROMs and disc images: the DATs and folders, the checks, a scan with
  // its report, and the plan of renames. Everything is Rust's (`rom`);
  // this lists, asks and shows. The state is kept in `rom.svelte.ts`, so
  // closing the window does not lose a scan under way or its report.
  import { open, save } from "@tauri-apps/plugin-dialog";
  import Icon from "./Icon.svelte";
  import { api } from "./api";
  import { confirm } from "./dialogs.svelte";
  import { t, tError, LOCALES, type Key } from "./i18n";
  import { dialog } from "./modal";
  import { baseName } from "./page/common";
  import { apply, GAMES_LIMIT, persist, refreshDats, rom, scan, showGames } from "./rom.svelte";
  import { settings } from "./settings.svelte";
  import type { RomMode, RomPlace, RomState, RomVerdict } from "./types";

  let { onclose }: { onclose: () => void } = $props();

  type Tab = "games" | "unknown" | "repeated" | "plan" | "other";
  let tab = $state<Tab>("games");
  const CHECKS = ["missing", "name", "case", "size", "hash", "unneeded"] as const;
  const FIXABLE = new Set(["name", "case"]);
  const MODES: RomMode[] = ["off", "verify", "fix"];

  // What is chosen is kept as it changes.
  $effect(() => {
    $state.snapshot(rom.checks);
    persist();
  });
  $effect(() => {
    void [rom.dats.length, rom.folders.length, rom.system, rom.ignore, rom.extensions, rom.fresh, rom.showNodump, rom.looseName, rom.archiveName, rom.send, rom.destDir, rom.byDat];
    persist();
  });
  $effect(() => {
    if (rom.dats.length && !rom.info.length) refreshDats();
  });

  const num = (n: number) => n.toLocaleString(LOCALES[settings.lang]);

  async function addDats(folder: boolean) {
    const r = await open({ directory: folder, multiple: true, ...(folder ? {} : { filters: [{ name: "DAT", extensions: ["dat", "xml"] }] }), title: t(folder ? "romAddDatFolder" : "romAddDat") });
    if (!r) return;
    const picked = Array.isArray(r) ? r : [r];
    rom.dats = [...new Set([...rom.dats, ...picked])];
    await refreshDats();
  }

  async function addFolders() {
    const r = await open({ directory: true, multiple: true, title: t("romAddFolder") });
    if (!r) return;
    const picked = Array.isArray(r) ? r : [r];
    rom.folders = [...new Set([...rom.folders, ...picked])];
  }

  async function pickDest() {
    const r = await open({ directory: true, multiple: false, title: t("romSendPick") });
    if (typeof r === "string") rom.destDir = r;
  }

  function dropDat(i: number) {
    rom.dats = rom.dats.filter((_, j) => j !== i);
    refreshDats();
  }

  async function doApply() {
    const n = rom.report?.operations.length ?? 0;
    if (!n) return;
    if (rom.send === "move" && rom.destDir) {
      const ok = await confirm({ title: t("romApplyMove"), text: t("romCountRenames", { n }), ok: t("romApplyMove"), cancel: t("cancel") });
      if (!ok) return;
    }
    await apply();
    tab = "plan";
  }

  async function exportList(which: "present" | "missing") {
    const path = await save({ title: t(which === "present" ? "romExportPresent" : "romExportMissing"), defaultPath: `${which}.txt` });
    if (!path) return;
    try {
      await api.romExport(which, withDescription, path);
      rom.message = t("romExported");
      rom.messageKind = "info";
    } catch (e) {
      rom.message = tError(e);
      rom.messageKind = "error";
    }
  }
  let withDescription = $state(false);

  const where = (p: RomPlace) => (p.inner ? `${baseName(p.path)} → ${p.inner}` : p.path);
  const verdictText = (v: RomVerdict) => t(`romVerdict${v[0].toUpperCase()}${v.slice(1)}` as Key);
  const stateText = (s: RomState) => t(`romState${s[0].toUpperCase()}${s.slice(1)}` as Key);
  const hintText = (h: string) => (h === "otherSize" ? t("romHintOtherSize") : h === "otherContent" ? t("romHintOtherContent") : "");
  const percent = $derived(rom.progress?.total ? Math.floor((rom.progress.done / rom.progress.total) * 100) : 0);
  const r = $derived(rom.report);
  const sendWord = $derived(rom.send === "none" ? "romApply" : rom.send === "copy" ? "romApplyCopy" : "romApplyMove");
</script>

<div class="overlay">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="modal lg rom" use:dialog onclick={(e) => e.stopPropagation()}>
    <header class="modal-head">
      <h2>{t("romTitle")}</h2>
      <button class="icon close" title={t("close")} aria-label={t("close")} onclick={onclose}><Icon name="x" size={18} /></button>
    </header>

    <div class="body">
      <p class="muted">{t("romIntro")}</p>

      <section>
        <h3>{t("romDats")}</h3>
        {#if rom.dats.length}
          <ul class="paths">
            {#each rom.dats as p, i (p)}
              <li>
                <span class="path" title={p}>{baseName(p)}</span>
                <button class="icon" title={t("romRemoveItem")} aria-label={t("romRemoveItem")} onclick={() => dropDat(i)}><Icon name="x" size={14} /></button>
              </li>
            {/each}
          </ul>
          {#each rom.info as d, i (i)}
            <p class="muted small">{t("romDatInfo", { name: d.name, version: d.version || "—", n: d.games })}</p>
          {/each}
          {#each rom.datErrors as [path, why] (path)}
            <p class="error small">{t("romDatBad", { path: baseName(path), why: tError(why) })}</p>
          {/each}
        {:else}
          <p class="muted">{t("romNoDats")}</p>
        {/if}
        <div class="row">
          <button class="with-icon" onclick={() => addDats(false)} disabled={rom.busy}><Icon name="plus" size={15} />{t("romAddDat")}</button>
          <button class="with-icon" onclick={() => addDats(true)} disabled={rom.busy}><Icon name="folder-plus" size={15} />{t("romAddDatFolder")}</button>
        </div>
      </section>

      <section>
        <h3>{t("romFolders")}</h3>
        {#if rom.folders.length}
          <ul class="paths">
            {#each rom.folders as p, i (p)}
              <li>
                <span class="path" title={p}>{p}</span>
                <button class="icon" title={t("romRemoveItem")} aria-label={t("romRemoveItem")} onclick={() => (rom.folders = rom.folders.filter((_, j) => j !== i))}><Icon name="x" size={14} /></button>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="muted">{t("romNoFolders")}</p>
        {/if}
        <div class="row">
          <button class="with-icon" onclick={addFolders} disabled={rom.busy}><Icon name="folder-plus" size={15} />{t("romAddFolder")}</button>
        </div>
      </section>

      <details>
        <summary>{t("romChecks")} · {t("romFilters")} · {t("romNames")} · {t("romSend")}</summary>
        <p class="muted small">{t("romChecksHint")}</p>
        <div class="grid">
          {#each CHECKS as c (c)}
            <label for="rom-{c}">{t(`romCheck${c[0].toUpperCase()}${c.slice(1)}` as Key)}</label>
            <select id="rom-{c}" bind:value={rom.checks[c]} disabled={rom.busy}>
              {#each MODES as m (m)}
                <option value={m} disabled={m === "fix" && !FIXABLE.has(c)}>{t(`romMode${m[0].toUpperCase()}${m.slice(1)}` as Key)}</option>
              {/each}
            </select>
          {/each}
          <label for="rom-system">{t("romSystem")}</label>
          <input id="rom-system" type="text" bind:value={rom.system} disabled={rom.busy} />
          <label for="rom-exts">{t("romExts")}</label>
          <input id="rom-exts" type="text" bind:value={rom.extensions} disabled={rom.busy} />
          <label for="rom-ignore">{t("romIgnore")}</label>
          <textarea id="rom-ignore" rows="3" bind:value={rom.ignore} disabled={rom.busy}></textarea>
          <label for="rom-loose">{t("romLooseName")}</label>
          <input id="rom-loose" type="text" bind:value={rom.looseName} disabled={rom.busy} />
          <label for="rom-archive">{t("romArchiveName")}</label>
          <input id="rom-archive" type="text" bind:value={rom.archiveName} disabled={rom.busy} />
          <span></span><small class="muted">{t("romNamesHint")}</small>
          <label for="rom-send">{t("romSend")}</label>
          <select id="rom-send" bind:value={rom.send} disabled={rom.busy}>
            <option value="none">{t("romSendNone")}</option>
            <option value="move">{t("romSendMove")}</option>
            <option value="copy">{t("romSendCopy")}</option>
          </select>
        </div>
        {#if rom.send !== "none"}
          <div class="row">
            <button class="with-icon" onclick={pickDest} disabled={rom.busy}><Icon name="folder" size={15} />{rom.destDir ? rom.destDir : t("romSendPick")}</button>
            <label class="check"><input type="checkbox" bind:checked={rom.byDat} />{t("romByDat")}</label>
          </div>
        {/if}
        <label class="check"><input type="checkbox" bind:checked={rom.showNodump} disabled={rom.busy} />{t("romShowNodump")}</label>
        <label class="check"><input type="checkbox" bind:checked={rom.fresh} disabled={rom.busy} />{t("romFresh")}</label>
      </details>

      <div class="row actions">
        <button class="primary" onclick={() => scan()} disabled={rom.busy}>{t("romScan")}</button>
        {#if rom.busy}
          <button onclick={() => api.stopSearch()}>{t("stop")}</button>
          <progress max="100" value={percent}></progress>
          <span class="muted small">{rom.progress?.total ? t("romScanning", { p: percent }) : ""}</span>
        {/if}
      </div>
      {#if rom.message}<p class:error={rom.messageKind === "error"} role="status">{rom.message}</p>{/if}
      {#each rom.applied as line, i (i)}<p class:muted={i > 0} role="status">{line}</p>{/each}

      {#if r}
        <p class="totals">
          {t("romCountFiles", { n: num(r.totals.files) })} · {t("romCountIdentified", { n: num(r.totals.identified) })} · {t("romCountUnknown", { n: num(r.totals.unknown) })} ·
          {t("romCountComplete", { n: num(r.totals.complete) })} · {t("romCountPartial", { n: num(r.totals.partial) })} · {t("romCountAbsent", { n: num(r.totals.absent) })} ·
          {t("romCountMissing", { n: num(r.totals.missing) })}{#if r.totals.nodump} · {t("romCountNodump", { n: num(r.totals.nodump) })}{/if}{#if r.totals.badDumps} · {t("romCountBad", { n: num(r.totals.badDumps) })}{/if}
        </p>

        <nav class="tabs" aria-label={t("romTitle")}>
          {#each [["games", "romTabGames", r.totals.games], ["unknown", "romTabUnknown", r.unknown.length], ["repeated", "romTabRepeated", r.repeated.length], ["plan", "romTabPlan", r.operations.length], ["other", "romTabOther", r.ambiguous.length + r.unreadable.length + r.ignored.length]] as const as [id, label, n] (id)}
            <button class:on={tab === id} aria-current={tab === id ? "page" : undefined} onclick={() => (tab = id)}>{t(label)}<span class="n">{num(n)}</span></button>
          {/each}
        </nav>

        {#if tab === "games"}
          <div class="row">
            <label class="check"><input type="checkbox" bind:checked={rom.show.complete} onchange={showGames} />{t("romShowComplete")}</label>
            <label class="check"><input type="checkbox" bind:checked={rom.show.partial} onchange={showGames} />{t("romShowPartial")}</label>
            <label class="check"><input type="checkbox" bind:checked={rom.show.absent} onchange={showGames} />{t("romShowAbsent")}</label>
            <span class="spacer"></span>
            <label class="check"><input type="checkbox" bind:checked={withDescription} />{t("romExportDesc")}</label>
            <button onclick={() => exportList("present")}>{t("romExportPresent")}</button>
            <button onclick={() => exportList("missing")}>{t("romExportMissing")}</button>
          </div>
          {#each rom.games as d, di (di)}
            {#if d.entries.length}
              <h4>{d.name}</h4>
              {#each d.entries as e, ei (ei)}
                <details class="game">
                  <summary><span class="badge {e.verdict}">{verdictText(e.verdict)}</span> {e.name}{#if e.description && e.description !== e.name}<small class="muted">{" — " + e.description}</small>{/if}</summary>
                  <ul>
                    {#each e.items as it, ii (ii)}
                      <li class={it.state}>
                        <span>{it.name}</span> <small>{stateText(it.state)}</small>
                        {#each it.found as p, pi (pi)}<small class="muted"> · {where(p)}</small>{/each}
                      </li>
                    {/each}
                  </ul>
                </details>
              {/each}
              {#if d.entries.length >= GAMES_LIMIT}<p class="muted small">{GAMES_LIMIT}…</p>{/if}
            {/if}
          {/each}
        {:else if tab === "unknown"}
          <ul class="list">
            {#each r.unknown.slice(0, 1000) as u, i (i)}
              <li>{where(u.place)}{#if u.hint !== "none"}<small class="muted"> — {hintText(u.hint)}</small>{/if}</li>
            {/each}
          </ul>
        {:else if tab === "repeated"}
          {#each r.repeated.slice(0, 500) as g, i (i)}
            <ul class="list group">{#each g as p, pi (pi)}<li>{where(p)}</li>{/each}</ul>
          {/each}
        {:else if tab === "plan"}
          {#if r.operations.length}
            <div class="row">
              <button class="primary" onclick={doApply} disabled={rom.busy}>{t(sendWord)} <span class="count">{num(r.operations.length)}</span></button>
            </div>
            <ul class="list">
              {#each r.operations.slice(0, 1000) as o, i (i)}
                <li><span>{o.from}</span> <Icon name="chevron-right" size={13} /> <span>{o.to}</span></li>
              {/each}
            </ul>
          {:else}
            <p class="muted">{t("romPlanNone")}</p>
          {/if}
          {#if r.left.length}
            <h4>{t("romCountLeft", { n: num(r.left.length) })}</h4>
            <ul class="list">
              {#each r.left.slice(0, 500) as l, i (i)}
                <li><span>{l.from}</span> <Icon name="chevron-right" size={13} /> <span>{l.to}</span> <small class="muted">({t(l.why === "exists" ? "romLeftExists" : "romLeftRepeated")})</small></li>
              {/each}
            </ul>
          {/if}
        {:else}
          {#if r.ambiguous.length}<h4>{t("romAmbiguous")}</h4><ul class="list">{#each r.ambiguous.slice(0, 500) as p, i (i)}<li>{where(p)}</li>{/each}</ul>{/if}
          {#if r.unreadable.length}<h4>{t("romUnreadable")}</h4><ul class="list">{#each r.unreadable.slice(0, 500) as p, i (i)}<li>{p}</li>{/each}</ul>{/if}
          {#if r.ignored.length}<h4>{t("romIgnoredTitle")} ({num(r.ignored.length)})</h4><ul class="list">{#each r.ignored.slice(0, 200) as p, i (i)}<li>{p}</li>{/each}</ul>{/if}
        {/if}
      {/if}
    </div>

    <div class="modal-foot"><button onclick={onclose}>{t("close")}</button></div>
  </div>
</div>

<style>
  .rom { height: min(760px, 90vh); max-height: none; overflow: hidden; }
  .body { flex: 1; min-height: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 14px; padding-right: 6px; }
  h2 { margin: 0; font-size: var(--fs-lg); }
  h3 { margin: 0 0 6px; font-size: var(--fs-sm); text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); }
  h4 { margin: 8px 0 2px; font-size: var(--fs-md); }
  section { display: flex; flex-direction: column; gap: 8px; }
  .muted { color: var(--muted); }
  .small { font-size: var(--fs-sm); margin: 0; }
  .error { color: var(--danger); }
  .row { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
  .spacer { flex: 1; }
  .paths, .list { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; }
  .paths li { display: flex; align-items: center; gap: 6px; }
  .path { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .list li { overflow-wrap: anywhere; padding: 2px 0; border-bottom: 1px solid var(--row-line); }
  .list.group { margin-bottom: 8px; border-left: 3px solid var(--accent); padding-left: 8px; }
  .grid { display: grid; grid-template-columns: 220px 1fr; align-items: center; gap: 8px 10px; margin: 8px 0; }
  .check { display: inline-flex; align-items: center; gap: 6px; }
  details > summary { cursor: pointer; font-weight: 600; }
  .game ul { margin: 4px 0 6px 18px; padding: 0; list-style: none; }
  .game li.missing > span { color: var(--danger); }
  .game li.noDump > span { color: var(--muted); }
  .game li.wrongName > span, .game li.caseOnly > span, .game li.badDump > span { color: var(--warning, var(--accent)); }
  .badge { display: inline-block; min-width: 64px; padding: 0 6px; border-radius: 9px; font-size: var(--fs-xs); text-align: center; background: var(--surface-2); color: var(--muted); }
  .badge.complete { background: var(--success-soft); color: var(--success); }
  .badge.partial { background: var(--accent-soft); color: var(--accent); }
  .totals { margin: 0; font-weight: 600; }
  .tabs { display: flex; gap: 2px; border-bottom: 1px solid var(--row-line); }
  .tabs button { border: none; background: none; color: var(--muted); border-radius: 6px 6px 0 0; }
  .tabs button.on { background: var(--accent-soft); color: var(--accent); font-weight: 600; }
  .tabs .n { margin-left: 6px; font-size: var(--fs-xs); opacity: 0.8; font-variant-numeric: tabular-nums; }
  progress { flex: 1; min-width: 120px; max-width: 260px; }
</style>
