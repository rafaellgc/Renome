//! The window's commands: ROMs and disc images (SPEC §2.7). They only
//! call `renome_core::rom`, as the command line's `rom` does.

use super::*;
use renome_core::rom;

/// A DAT as the dialog lists it.
#[derive(Serialize)]
pub(crate) struct DatInfo {
    name: String,
    description: String,
    version: String,
    games: usize,
}

#[derive(Serialize)]
pub(crate) struct Dats {
    dats: Vec<DatInfo>,
    /// The files that are not DATs, with the text key of why.
    errors: Vec<(PathBuf, String)>,
}

/// Which games the report keeps (the rest are only counted).
#[derive(serde::Deserialize)]
pub(crate) struct Show {
    complete: bool,
    partial: bool,
    absent: bool,
}

/// What the DATs in these files and folders are.
#[tauri::command]
pub(crate) async fn rom_dats(app: AppHandle, paths: Vec<PathBuf>) -> Result<Dats, String> {
    in_background(app, move |_| {
        let l = rom::load(&paths);
        Dats {
            dats: l
                .dats
                .iter()
                .map(|d| DatInfo {
                    name: d.name.clone(),
                    description: d.description.clone(),
                    version: d.version.clone(),
                    games: d.entries.len(),
                })
                .collect(),
            errors: l.errors,
        }
    })
    .await
}

/// Examines the folders against the DATs. `None` when Stop was pressed.
/// Emits `rom-progress` while reading.
#[tauri::command]
pub(crate) async fn rom_scan(
    app: AppHandle,
    dats: Vec<PathBuf>,
    roots: Vec<PathBuf>,
    options: rom::Options,
    show: Show,
) -> Result<Option<rom::Report>, String> {
    let stop = stop_signal(&app);
    let emitter = app.clone();
    in_background(app, move |state| {
        let loaded = rom::load(&dats);
        if loaded.dats.is_empty() {
            return Err(loaded
                .errors
                .first()
                .map_or("romNoDatLoaded".to_string(), |e| e.1.clone()));
        }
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
        let Some(report) = rom::scan(&loaded.dats, &roots, &options, &store, &mut progress, &stop)?
        else {
            return Ok(None);
        };
        let mut shown = report.clone();
        shown.only(show.complete, show.partial, show.absent);
        *state.rom_report.locked() = Some(report);
        Ok(Some(shown))
    })
    .await?
}

/// Does the renames (or sends) of a plan, in the History.
#[tauri::command]
pub(crate) async fn rom_apply(
    app: AppHandle,
    operations: Vec<renome_core::apply::Operation>,
) -> Result<Applied, String> {
    let stop = stop_signal(&app);
    let emitter = app.clone();
    in_background(app, move |state| {
        let _disk = state.busy_disk.locked();
        // Not while the command line renames.
        let _lock = renome_services::RenameLock::take(|| ()).ok();
        let last = std::cell::Cell::new(Instant::now());
        let progress = |done: u64, total: u64| {
            if last.get().elapsed().as_millis() >= 200 || done == total {
                last.set(Instant::now());
                let _ = emitter.emit(
                    "apply-progress",
                    serde_json::json!({ "done": done, "total": total }),
                );
            }
        };
        let hooks = renome_core::apply::Hooks {
            progress: &progress,
            stop: &stop,
        };
        let report = state.history.apply_with(&operations, &hooks);
        // The next scan finds what was read under the new names.
        let store = renome_services::rom_hashes();
        store.follow(&report.done);
        store.save();
        Applied::new(report, Vec::new())
    })
    .await
}

/// The games of the last scan by verdict, at most `limit` of each DAT
/// (the lists the dialog shows).
#[tauri::command]
pub(crate) fn rom_games(state: State<AppState>, show: Show, limit: usize) -> Vec<rom::DatReport> {
    state
        .rom_report
        .locked()
        .as_ref()
        .map(|r| r.games(show.complete, show.partial, show.absent, limit))
        .unwrap_or_default()
}

/// Writes the games of the last scan that are complete (`present`) or not
/// (`missing`), one per line, to `path`. Returns how many.
#[tauri::command]
pub(crate) fn rom_export(
    state: State<AppState>,
    which: String,
    description: bool,
    path: PathBuf,
) -> Result<usize, String> {
    let guard = state.rom_report.locked();
    let report = guard.as_ref().ok_or("romNothing")?;
    let lines = if which == "present" {
        report.present_list(description)
    } else {
        report.missing_list(description)
    };
    std::fs::write(&path, lines.join("\n") + "\n").map_err(|e| e.to_string())?;
    Ok(lines.len())
}
