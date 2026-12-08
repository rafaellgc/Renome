//! The Game rule's library, choices and collections, as the window asks
//! for them: each command takes the options as the window holds them (and
//! its steps) and gives them back changed, decided by the shared code
//! (`renome_services::romlib`), as the command line decides.

use super::*;
use renome_core::rom;
use renome_services::romlib::{self, Choice, Exam};

/// Options (and steps) as changed by a command, with what it says.
#[derive(Serialize)]
pub(crate) struct Changed<T: Serialize> {
    settings: Value,
    steps: Vec<Value>,
    value: T,
}

/// The choice kept for this DAT (or the default one, or none).
#[tauri::command]
pub(crate) fn rom_choice_recall(settings: Value, dat: rom::DatFile) -> Choice {
    romlib::recall_choice(&settings, &dat)
}

/// Keeps the choice under this DAT: the options changed, or `None` when it
/// was kept already.
#[tauri::command]
pub(crate) fn rom_choice_remember(
    mut settings: Value,
    dat: rom::DatFile,
    choice: Choice,
) -> Option<Value> {
    romlib::remember_choice(&mut settings, &dat, &choice).then_some(settings)
}

/// Keeps the choice as the one new DATs start with.
#[tauri::command]
pub(crate) fn rom_choice_save_default(mut settings: Value, choice: Choice) -> Value {
    romlib::save_default_choice(&mut settings, &choice);
    settings
}

/// The default choice, without the regions this DAT does not have.
#[tauri::command]
pub(crate) fn rom_choice_default(settings: Value, regions: Vec<String>) -> Option<Choice> {
    romlib::default_choice(&settings, &regions)
}

/// Adds DATs to the library (copies kept in the program's folder), and the
/// rules that named them name the copies.
#[tauri::command]
pub(crate) async fn rom_library_add(
    app: AppHandle,
    mut settings: Value,
    mut steps: Vec<Value>,
    paths: Vec<PathBuf>,
    keep_all: bool,
) -> Result<Changed<romlib::Added>, String> {
    in_background(app, move |_| {
        let value = romlib::add_to_library(&mut settings, &mut steps, &paths, keep_all);
        Changed {
            settings,
            steps,
            value,
        }
    })
    .await
}

/// Moves a library from before the program kept its own copies (once):
/// `None` when there was nothing to move.
#[tauri::command]
pub(crate) async fn rom_library_migrate(
    app: AppHandle,
    mut settings: Value,
    mut steps: Vec<Value>,
) -> Result<Option<Changed<()>>, String> {
    in_background(app, move |_| {
        romlib::migrate_library(&mut settings, &mut steps).then_some(Changed {
            settings,
            steps,
            value: (),
        })
    })
    .await
}

/// Takes a DAT out of the library (the program's copy goes too).
#[tauri::command]
pub(crate) fn rom_library_remove(
    mut settings: Value,
    dat: rom::DatFile,
    library: Vec<rom::DatFile>,
) -> Value {
    romlib::remove_from_library(&mut settings, &dat, &library);
    settings
}

/// The DATs a rule names that the library lacks.
#[tauri::command]
pub(crate) fn rom_library_missing(
    settings: Value,
    paths: Vec<String>,
    library: Vec<rom::DatFile>,
) -> Vec<String> {
    romlib::not_in_library(&settings, &paths, &library)
}

/// The folder that holds every file (`""` when they share none).
#[tauri::command]
pub(crate) fn rom_common_folder(paths: Vec<PathBuf>) -> String {
    romlib::common_folder(&paths)
}

/// Saves the Game rule's step, with the folder, as a collection: the
/// options changed, and the collection's id.
// A Tauri command's arguments are the window's call: one each.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub(crate) fn rom_collection_save(
    app: AppHandle,
    mut settings: Value,
    name: String,
    step: Value,
    dat: rom::DatFile,
    folder: String,
    paths: Vec<PathBuf>,
    examined: bool,
) -> (Value, String) {
    // The last exam counts only when the window says it was made with this
    // DAT: the report kept here may be of another DAT of the same folder.
    let exam = examined
        .then(|| exam_of(&app, &folder, &paths, &dat))
        .flatten();
    let id = romlib::save_collection(&mut settings, &name, step, &dat, &folder, exam);
    (settings, id)
}

/// After an exam: the collection keeps the step and how it came out (when
/// the exam was of its folder and DAT). The options changed, or `None`.
#[tauri::command]
pub(crate) fn rom_collection_note(
    app: AppHandle,
    mut settings: Value,
    id: String,
    step: Value,
    dat: rom::DatFile,
    paths: Vec<PathBuf>,
) -> Option<Value> {
    let state = app.state::<AppState>();
    let guard = state.rom_report.locked();
    let totals = &guard.as_ref()?.totals;
    romlib::note_exam(&mut settings, &id, step, &dat, &paths, totals).then_some(settings)
}

/// How the last exam (made with `dat`) came out, when it is of `folder`.
fn exam_of(app: &AppHandle, folder: &str, paths: &[PathBuf], dat: &rom::DatFile) -> Option<Exam> {
    let state = app.state::<AppState>();
    let guard = state.rom_report.locked();
    romlib::exam_now(folder, paths, &guard.as_ref()?.totals, dat)
}
