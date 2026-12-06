//! The window's commands: ROMs and disc images (SPEC §2.7). They only
//! call `renome_core::rom`, as the command line's `rom` does.

use super::*;
use renome_core::rom;

/// The DATs the lines name (files, and the files of folders), each with
/// its name and how many games it has, or why it is not one.
#[tauri::command]
pub(crate) async fn rom_dat_files(
    app: AppHandle,
    paths: Vec<PathBuf>,
) -> Result<Vec<rom::DatFile>, String> {
    in_background(app, move |_| rom::inspect(&paths)).await
}

/// Which DATs of the library know the files of the list, and what that
/// says (one, a choice, mixed systems, none). `None` when Stop was
/// pressed. Emits `rom-recognize-progress` while reading.
#[tauri::command]
pub(crate) async fn rom_recognize(
    app: AppHandle,
    dats: Vec<PathBuf>,
    paths: Vec<PathBuf>,
) -> Result<Option<rom::library::Recognition>, String> {
    let stop = stop_signal(&app);
    // Also stopped when the person asks something of the disk meanwhile.
    let mine = app.state::<AppState>().recognize_run.load(Ordering::SeqCst);
    let preempted = app.clone();
    let stop = move || {
        stop()
            || preempted
                .state::<AppState>()
                .recognize_run
                .load(Ordering::SeqCst)
                != mine
    };
    let emitter = app.clone();
    in_background(app, move |state| {
        let _disk = state.busy_disk.locked();
        let store = renome_services::rom_hashes();
        let last = std::cell::Cell::new(Instant::now());
        let mut progress = |done: u64, total: u64| {
            if last.get().elapsed() > Duration::from_millis(150) || done == total {
                last.set(Instant::now());
                let _ = emitter.emit(
                    "rom-recognize-progress",
                    serde_json::json!({ "done": done, "total": total }),
                );
            }
        };
        let out = rom::library::recognize(&dats, &paths, &store, &mut progress, &stop);
        store.save();
        out
    })
    .await
}

/// The regions and languages a DAT's games have, to choose one game per
/// family by.
#[tauri::command]
pub(crate) async fn rom_choices(
    app: AppHandle,
    dat: PathBuf,
) -> Result<rom::library::Choices, String> {
    in_background(app, move |_| rom::library::choices(&dat)).await?
}

/// What a scan of the list hands the page: what became of each file (the
/// preview names them by it) and the counts.
#[derive(Serialize)]
pub(crate) struct Scanned {
    files: std::collections::BTreeMap<PathBuf, rom::FileResult>,
    totals: rom::Totals,
}

/// Examines the files of the list for the ROM rule: the DATs the rule
/// names are read, the files hashed (kept between runs) and matched.
/// `None` when Stop was pressed. Emits `rom-progress` while reading; the
/// whole report is kept for `rom_report`.
#[tauri::command]
pub(crate) async fn rom_scan(
    app: AppHandle,
    rule: renome_core::rules::Rule,
    paths: Vec<PathBuf>,
) -> Result<Option<Scanned>, String> {
    let rule = renome_services::romlib::with_library_sheets(rule);
    preempt_recognition(&app);
    let stop = stop_signal(&app);
    let emitter = app.clone();
    in_background(app, move |state| {
        let _disk = state.busy_disk.locked();
        let store = renome_services::rom_hashes();
        let last = std::cell::Cell::new(Instant::now());
        let mut progress = |done: u64, total: u64| {
            if last.get().elapsed() > Duration::from_millis(150) || done == total {
                last.set(Instant::now());
                let _ = emitter.emit(
                    "rom-progress",
                    serde_json::json!({ "done": done, "total": total }),
                );
            }
        };
        let Some(report) = rom::scan_files(&rule, &paths, &store, &mut progress, &stop)? else {
            return Ok(None);
        };
        let scanned = Scanned {
            files: report.files.clone(),
            totals: report.totals.clone(),
        };
        *state.rom_report.locked() = Some(report);
        Ok(Some(scanned))
    })
    .await?
}

#[derive(Serialize)]
pub(crate) struct StoreDirs {
    dir: PathBuf,
    dats: PathBuf,
    sheets: PathBuf,
}

/// Where the program keeps its copies of DATs and track sheets.
#[tauri::command]
pub(crate) fn rom_store_dir() -> StoreDirs {
    let dir = renome_services::rom_library_dir();
    StoreDirs {
        dats: dir.join("dats"),
        sheets: dir.join("sheets"),
        dir,
    }
}

/// Opens the program's folder of DATs (`"dats"`) or track sheets
/// (`"sheets"`) in the file manager, made first if it is not there yet.
#[tauri::command]
pub(crate) fn rom_open_store(app: AppHandle, kind: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let dir =
        renome_services::rom_library_dir().join(if kind == "dats" { "dats" } else { "sheets" });
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Copies DATs (files, folders, zips) into the program's library, by
/// project and system.
#[tauri::command]
pub(crate) async fn rom_dat_import(
    app: AppHandle,
    paths: Vec<PathBuf>,
    keep_all: bool,
) -> Result<rom::store::Imported, String> {
    in_background(app, move |_| {
        rom::store::import_dats(&paths, &renome_services::rom_library_dir(), keep_all)
    })
    .await
}

/// Copies track sheets (folders, files, zips) into the program's library.
#[tauri::command]
pub(crate) async fn rom_sheets_import(
    app: AppHandle,
    paths: Vec<PathBuf>,
) -> Result<rom::store::SheetsImported, String> {
    in_background(app, move |_| {
        rom::store::import_sheets(&paths, &renome_services::rom_library_dir())
    })
    .await
}

/// The folders of track sheets in the program's library.
#[tauri::command]
pub(crate) async fn rom_sheet_sets(app: AppHandle) -> Result<Vec<rom::store::SheetSet>, String> {
    in_background(app, |_| {
        rom::store::sheet_sets(&renome_services::rom_library_dir())
    })
    .await
}

/// Deletes a copy the program made (a DAT, or a folder of sheets): nothing
/// outside its library.
#[tauri::command]
pub(crate) async fn rom_store_forget(app: AppHandle, path: PathBuf) -> Result<(), String> {
    in_background(app, move |_| {
        rom::store::forget(&renome_services::rom_library_dir(), &path)
    })
    .await?
}

/// A copy of the options file, made before the library's paths are moved.
#[tauri::command]
pub(crate) fn rom_settings_backup() -> Result<PathBuf, String> {
    renome_services::backup_settings()
}

/// What the sheet library holds and how much of what the DATs in use list
/// it has.
#[tauri::command]
pub(crate) async fn rom_sheets_summary(
    app: AppHandle,
    rule: renome_core::rules::Rule,
) -> Result<rom::sheets::Summary, String> {
    let rule = renome_services::romlib::with_library_sheets(rule);
    in_background(app, move |_| rom::sheets_summary(&rule)).await?
}

/// The last scan's report at a glance: the counts, the DATs with a file of
/// the list and how long each list is. Small whatever the DATs hold.
#[tauri::command]
pub(crate) async fn rom_overview(app: AppHandle) -> Result<Option<rom::Overview>, String> {
    in_background(app, |state| {
        state.rom_report.locked().as_ref().map(|r| r.overview())
    })
    .await
}

/// The games of the last scan of which nothing was found: (DAT, game).
#[tauri::command]
pub(crate) async fn rom_missing(app: AppHandle) -> Result<Vec<(String, String)>, String> {
    in_background(app, |state| {
        state
            .rom_report
            .locked()
            .as_ref()
            .map(|r| r.missing_games())
            .unwrap_or_default()
    })
    .await
}

/// A page of the games of the DAT at `dat` of the overview: those of the
/// verdicts in `show` that have the words of `search`, `limit` of them
/// from `offset` (the report cuts the page, whatever is asked).
#[tauri::command]
pub(crate) async fn rom_games(
    app: AppHandle,
    dat: usize,
    show: rom::Show,
    search: String,
    offset: usize,
    limit: usize,
) -> Result<rom::GamesPage, String> {
    in_background(app, move |state| {
        state
            .rom_report
            .locked()
            .as_ref()
            .map(|r| r.games_page(dat, show, &search, offset, limit))
            .unwrap_or_default()
    })
    .await
}

/// A page of a list of files of the report (unknown, repeated, ambiguous,
/// unreadable, ignored, left out).
#[tauri::command]
pub(crate) async fn rom_list(
    app: AppHandle,
    kind: rom::ListKind,
    offset: usize,
    limit: usize,
) -> Result<rom::ListPage, String> {
    in_background(app, move |state| {
        state
            .rom_report
            .locked()
            .as_ref()
            .map(|r| r.list_page(kind, offset, limit))
            .unwrap_or_default()
    })
    .await
}

/// The words the exports use (their keys): the page says them.
/// The files an adjustment is done to (its file picker offers these).
#[tauri::command]
pub(crate) fn rom_adjust_types(action: rom::adjust::Action) -> &'static [&'static str] {
    action.extensions()
}

/// The files the CHD and patch windows offer to pick.
#[derive(Serialize)]
pub(crate) struct PickerTypes {
    chd: &'static [&'static str],
    patch: &'static [&'static str],
}

#[tauri::command]
pub(crate) fn rom_picker_types() -> PickerTypes {
    PickerTypes {
        chd: &rom::chdtool::INPUTS,
        patch: &rom::patch::EXTENSIONS,
    }
}

#[tauri::command]
pub(crate) fn rom_labels() -> &'static [&'static str] {
    rom::LABELS
}

/// Writes the last scan's report to `path` as `format` (`txt`, `csv` or
/// `json`), with the games of the verdicts in `show` and the words in
/// `labels` (see [`rom_labels`]), a DAT at a time (`rom-export-progress`
/// says how far). Returns how many bytes.
#[tauri::command]
pub(crate) async fn rom_export_report(
    app: AppHandle,
    show: rom::Show,
    format: String,
    labels: std::collections::HashMap<String, String>,
    path: PathBuf,
) -> Result<u64, String> {
    let emitter = app.clone();
    in_background(app, move |state| {
        let guard = state.rom_report.locked();
        let report = guard.as_ref().ok_or("romNothing")?;
        let format = rom::Format::from_name(&format).ok_or("romBadFormat")?;
        let label = |k: &str| labels.get(k).cloned().unwrap_or_else(|| k.to_string());
        let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        let mut out = std::io::BufWriter::new(file);
        let last = std::cell::Cell::new(Instant::now());
        let mut progress = |done: usize, total: usize| {
            if last.get().elapsed() > Duration::from_millis(150) {
                last.set(Instant::now());
                let _ = emitter.emit(
                    "rom-export-progress",
                    serde_json::json!({ "done": done, "total": total }),
                );
            }
        };
        rom::export_to(
            report,
            format,
            show.tuple(),
            &label,
            &mut out,
            &mut progress,
        )
        .map_err(|e| e.to_string())
    })
    .await?
}

/// Writes the games of the last scan that are complete (`present`) or not
/// (`missing`), one per line, to `path`. Returns how many.
#[tauri::command]
pub(crate) async fn rom_export(
    app: AppHandle,
    which: String,
    description: bool,
    path: PathBuf,
) -> Result<usize, String> {
    in_background(app, move |state| {
        let guard = state.rom_report.locked();
        let report = guard.as_ref().ok_or("romNothing")?;
        let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        let mut out = std::io::BufWriter::new(file);
        report
            .write_list(which == "present", description, &mut out)
            .map_err(|e| e.to_string())
    })
    .await?
}

/// Writes the DATs of what the last scan did not find, one per DAT with
/// something missing, into `dir`. Returns what was written (path, games).
#[tauri::command]
pub(crate) async fn rom_fixdat(
    app: AppHandle,
    rule: renome_core::rules::Rule,
    dir: PathBuf,
) -> Result<Vec<(PathBuf, usize)>, String> {
    in_background(app, move |state| {
        let guard = state.rom_report.locked();
        let report = guard.as_ref().ok_or("romNothing")?;
        let fixes = rom::fixdats_for(&rule, report)?;
        rom::write_fixdats(&fixes, &dir)
    })
    .await?
}

/// Writes a DAT from the games picked (one folder: the files under it;
/// else files and folders as if in one folder; `rom-progress` as it
/// reads), the games' details taken from the DAT `inherit` when given;
/// returns (games, files), `None` when stopped.
#[tauri::command]
pub(crate) async fn rom_make_dat(
    app: AppHandle,
    inputs: Vec<PathBuf>,
    output: PathBuf,
    mut options: rom::FolderOptions,
    inherit: Option<PathBuf>,
) -> Result<Option<(usize, usize)>, String> {
    let stop = stop_signal(&app);
    let emitter = app.clone();
    in_background(app, move |state| {
        let _disk = state.busy_disk.locked();
        let store = renome_services::rom_hashes();
        let last = std::cell::Cell::new(Instant::now());
        let mut progress = |done: u64, total: u64| {
            if last.get().elapsed() > Duration::from_millis(150) || done == total {
                last.set(Instant::now());
                let _ = emitter.emit(
                    "rom-progress",
                    serde_json::json!({ "done": done, "total": total }),
                );
            }
        };
        if let Some(p) = &inherit {
            options.inherit = Some(rom::dat::read(p)?);
        }
        let Some(dat) = rom::from_picks(&inputs, &options, &store, &mut progress, &stop)? else {
            return Ok(None);
        };
        rom::datmake::write(&dat, &output)?;
        let files = dat.entries.iter().map(|e| e.items.len()).sum();
        Ok(Some((dat.entries.len(), files)))
    })
    .await?
}

/// Sends what is in the quarantine folder `dir` to the Trash (only what is
/// older than `older_than_days` when given); with `dry`, only counts it.
#[tauri::command]
pub(crate) async fn rom_empty_quarantine(
    app: AppHandle,
    dir: PathBuf,
    older_than_days: Option<u64>,
    dry: bool,
) -> Result<rom::quarantine::Cleaned, String> {
    in_background(app, move |_| {
        rom::quarantine::clean(&dir, older_than_days, dry)
    })
    .await?
}

/// What changed from the DAT `old` to the DAT `new`, as the text a person
/// reads (the words from `labels`).
#[tauri::command]
pub(crate) async fn rom_diff(
    app: AppHandle,
    old: PathBuf,
    new: PathBuf,
    labels: std::collections::HashMap<String, String>,
) -> Result<String, String> {
    in_background(app, move |_| {
        let read = |p: &PathBuf| rom::dat::read(p);
        let d = rom::diff(&read(&old)?, &read(&new)?);
        let label = |k: &str| labels.get(k).cloned().unwrap_or_else(|| k.to_string());
        Ok(d.to_text(&label))
    })
    .await?
}

/// A rebuild plan at a glance: the counts and the first sets (a plan can
/// hold hundreds of thousands).
#[derive(Serialize)]
pub(crate) struct PlanView {
    totals: rom::rebuild::Totals,
    /// How many sets are to be made (the rest are already right).
    todo: usize,
    games: Vec<rom::rebuild::GamePlan>,
    conflicts: Vec<rom::rebuild::Conflict>,
    /// How many files would go to the quarantine.
    movable: usize,
}

const PLAN_SHOWN: usize = 300;

/// Works out what a rebuild would make from the files of the list, with
/// the rule's DATs (`rom-progress` as it reads); the plan is kept for
/// [`rom_rebuild_run`]. `None` when stopped.
#[tauri::command]
pub(crate) async fn rom_rebuild_plan(
    app: AppHandle,
    rule: renome_core::rules::Rule,
    paths: Vec<PathBuf>,
    options: rom::rebuild::Options,
) -> Result<Option<PlanView>, String> {
    preempt_recognition(&app);
    let stop = stop_signal(&app);
    let emitter = app.clone();
    let mut options = options;
    if let renome_core::rules::Rule::Rom { gentle, .. } = &rule {
        options.gentle = *gentle;
    }
    in_background(app, move |state| {
        // The files moved to the quarantine keep the folders they were in
        // below the folders added to the list (as renaming does).
        if options.quarantine.is_some() {
            let roots: std::collections::BTreeSet<PathBuf> = state
                .shown
                .locked()
                .iter()
                .flat_map(|p| &p.items)
                .filter_map(|i| i.root.clone())
                .collect();
            options.quarantine_roots = roots.into_iter().collect();
        }
        let _disk = state.busy_disk.locked();
        let dats = rom::dats_of(&rule)?;
        let store = renome_services::rom_hashes();
        let last = std::cell::Cell::new(Instant::now());
        let mut progress = |done: u64, total: u64| {
            if last.get().elapsed() > Duration::from_millis(150) || done == total {
                last.set(Instant::now());
                let _ = emitter.emit(
                    "rom-progress",
                    serde_json::json!({ "done": done, "total": total }),
                );
            }
        };
        let Some(plan) = rom::rebuild::plan(&dats, &paths, &options, &store, &mut progress, &stop)?
        else {
            return Ok(None);
        };
        rom::trim_memory();
        let todo = plan
            .games
            .iter()
            .filter(|g| g.action != rom::rebuild::Action::Same)
            .count();
        let view = PlanView {
            totals: plan.totals.clone(),
            todo,
            games: plan
                .games
                .iter()
                .filter(|g| g.action != rom::rebuild::Action::Same)
                .take(PLAN_SHOWN)
                .cloned()
                .collect(),
            conflicts: plan.conflicts.iter().take(PLAN_SHOWN).cloned().collect(),
            movable: plan.movable.len(),
        };
        *state.rom_plan.locked() = Some((plan, options));
        Ok(Some(view))
    })
    .await?
}

/// CHD disk images (`create`, `verify`, `info`, `extract`, `recompress`)
/// with the chdman the program carries; `rom-progress` as it works. The
/// images made are one History entry.
#[tauri::command]
pub(crate) async fn rom_chd(
    app: AppHandle,
    action: String,
    inputs: Vec<PathBuf>,
    out_dir: Option<PathBuf>,
    codecs: Option<String>,
    kind: Option<String>,
    put_away: bool,
) -> Result<renome_services::chd::Outcome, String> {
    use renome_services::chd as svc;
    let stop = stop_signal(&app);
    let emitter = app.clone();
    in_background(app, move |state| {
        let action = svc::Action::parse(&action).ok_or("chdNoAction")?;
        let _disk = state.busy_disk.locked();
        let _lock = if action.writes() {
            renome_services::RenameLock::take(|| ()).ok()
        } else {
            None
        };
        let req = svc::Request {
            action,
            inputs,
            out_dir,
            codecs,
            kind: kind.as_deref().and_then(rom::chdtool::Kind::from_name),
            put_away,
        };
        let last = std::cell::Cell::new(Instant::now());
        let mut progress = |done: u64, total: u64| {
            if last.get().elapsed() > Duration::from_millis(150) || done == total {
                last.set(Instant::now());
                let _ = emitter.emit(
                    "rom-progress",
                    serde_json::json!({ "done": done, "total": total }),
                );
            }
        };
        svc::run(&req, &state.history, &mut progress, &stop)
    })
    .await?
}

/// ROM files changed one by one (restored, trimmed, put in another order
/// of bytes, a header taken off or put in: `renome_services::adjust`);
/// `rom-progress` by file; one History entry.
#[tauri::command]
pub(crate) async fn rom_adjust(
    app: AppHandle,
    action: rom::adjust::Action,
    inputs: Vec<PathBuf>,
    out_dir: Option<PathBuf>,
    replace: bool,
) -> Result<renome_services::adjust::Outcome, String> {
    let stop = stop_signal(&app);
    let emitter = app.clone();
    in_background(app, move |state| {
        let _disk = state.busy_disk.locked();
        let _lock = renome_services::RenameLock::take(|| ()).ok();
        let last = std::cell::Cell::new(Instant::now());
        let progress = |done: u64, total: u64| {
            if last.get().elapsed() > Duration::from_millis(150) || done == total {
                last.set(Instant::now());
                let _ = emitter.emit(
                    "rom-progress",
                    serde_json::json!({ "done": done, "total": total }),
                );
            }
        };
        Ok(renome_services::adjust::run(
            &inputs,
            &action,
            out_dir.as_deref(),
            replace,
            &state.history,
            &progress,
            &|| stop(),
        ))
    })
    .await?
}

/// Patched copies of the ROMs picked, one for each patch that is for it
/// (`renome_services::patch`); one History entry.
#[tauri::command]
pub(crate) async fn rom_patch(
    app: AppHandle,
    rom: PathBuf,
    patches: Vec<PathBuf>,
    out_dir: Option<PathBuf>,
    fix_sums: bool,
    inside: Option<String>,
) -> Result<renome_services::patch::Outcome, String> {
    in_background(app, move |state| {
        let _disk = state.busy_disk.locked();
        let _lock = renome_services::RenameLock::take(|| ()).ok();
        Ok(renome_services::patch::run(
            &rom,
            &patches,
            out_dir.as_deref(),
            fix_sums,
            inside.as_deref(),
            &state.history,
        ))
    })
    .await?
}

/// The ROMs inside an archive a patch may go on (the window offers a
/// choice when there are several).
#[tauri::command]
pub(crate) async fn rom_patch_inside(app: AppHandle, rom: PathBuf) -> Result<Vec<String>, String> {
    in_background(app, move |_| renome_services::patch::archive_roms(&rom)).await?
}

/// `.m3u` playlists for the games with several discs in the folders and
/// files picked (`renome_services::playlist`); one History entry.
#[tauri::command]
pub(crate) async fn rom_playlist(
    app: AppHandle,
    inputs: Vec<PathBuf>,
) -> Result<renome_services::playlist::Outcome, String> {
    in_background(app, move |state| {
        let _disk = state.busy_disk.locked();
        let _lock = renome_services::RenameLock::take(|| ()).ok();
        Ok(renome_services::playlist::run(&inputs, &state.history))
    })
    .await?
}

/// Makes the sets of the last plan (`rom-progress` while files are copied).
#[tauri::command]
pub(crate) async fn rom_rebuild_run(app: AppHandle) -> Result<rom::rebuild::Outcome, String> {
    let stop = stop_signal(&app);
    let emitter = app.clone();
    in_background(app, move |state| {
        let (plan, options) = state.rom_plan.locked().take().ok_or("romNothing")?;
        let _disk = state.busy_disk.locked();
        let _lock = renome_services::RenameLock::take(|| ()).ok();
        let progress = |done: u64, total: u64| {
            let _ = emitter.emit(
                "rom-progress",
                serde_json::json!({ "done": done, "total": total }),
            );
        };
        let hooks = renome_core::apply::Hooks {
            progress: &progress,
            stop: &stop,
        };
        Ok(rom::rebuild::run(
            &plan,
            &options,
            &state.history,
            &hooks,
            &stop,
        ))
    })
    .await?
}
