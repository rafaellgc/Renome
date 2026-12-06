//! What the window and the command line share beyond the core: the online
//! catalogues and services, the keys in the system's password store, the
//! answers kept on disk, and where the program keeps its files.
//!
//! The work that reports progress or can be stopped takes a [`Host`]:
//! the window turns its reports into events for the page, the command
//! line prints them.

pub mod acoustid;
pub mod adjust;
pub mod after;
pub mod anilist;
pub mod chd;
pub mod checks;
pub mod comics;
pub mod comicvine;
pub mod covers;
pub mod discogs;
pub mod flow;
pub mod gcd;
pub mod googlebooks;
pub mod mangadex;
pub mod mangaupdates;
pub mod mediaserver;
pub mod metron;
pub mod musicbrainz;
pub mod openlibrary;
pub mod options;
pub mod patch;
pub mod playlist;
pub mod romlib;
pub mod secrets;
pub mod subtitles;
pub mod tmdb;

use renome_core::sync::MutexExt;
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

/// How the program names itself to the catalogues (they ask for a name,
/// a version and where to reach its makers).
pub const AGENT: &str = concat!(
    "Renome/",
    env!("CARGO_PKG_VERSION"),
    " ( https://github.com/rafaellgc/Renome )"
);

/// An address the tests may point at a local server: the variable's value
/// when it is set, else `default`.
pub(crate) fn env_or(var: &str, default: &str) -> String {
    std::env::var(var).unwrap_or_else(|_| default.into())
}

/// An HTTP client as the services are asked with: named `agent`, given
/// `connect` seconds to reach the server and `total` for the whole answer.
pub fn http(agent: &str, connect: u64, total: u64) -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(agent)
        .connect_timeout(std::time::Duration::from_secs(connect))
        .timeout(std::time::Duration::from_secs(total))
        .build()
        .unwrap_or_default()
}

/// A network failure as a text key of the service `prefix`:
/// `<prefix>Offline`, `<prefix>Timeout`, else `<prefix>Network: detail`.
pub(crate) fn net_error(prefix: &str, e: reqwest::Error) -> String {
    if e.is_connect() {
        format!("{prefix}Offline")
    } else if e.is_timeout() {
        format!("{prefix}Timeout")
    } else {
        format!("{prefix}Network: {}", e.without_url())
    }
}

/// A report sender that can go to another thread.
pub type Sender = Arc<dyn Fn(&str, Value) + Send + Sync>;

/// Whoever runs the work: hears its progress and says when to stop.
pub trait Host: Send + Sync {
    /// A report, named as the page's events are (`tmdb-progress`, …).
    fn report(&self, event: &str, payload: Value);
    /// A check that turns true once the person asks to stop the work
    /// begun when it was made.
    fn stop_signal(&self) -> Arc<dyn Fn() -> bool + Send + Sync>;
    /// [`Host::report`] that can be taken along into work on another
    /// thread.
    fn sender(&self) -> Sender;
    /// Prints a book's page (`html`) to `pdf`, on pages of this size.
    /// Only the window can (its web view prints); elsewhere, `pdfPrint`.
    fn print_pdf(
        &self,
        html: PathBuf,
        pdf: PathBuf,
        page: renome_core::bookconv::print::Page,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + '_>> {
        let _ = (html, pdf, page);
        Box::pin(async { Err("pdfPrint".to_string()) })
    }
    /// A question a lookup flow cannot settle alone (which show the files
    /// are, say): the window opens its picker, the command line asks in
    /// the terminal. The answer as the question's candidates are written;
    /// `None` leaves it undecided (the default: nobody to ask).
    fn ask(
        &self,
        question: flow::Question,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<Value>> + Send + '_>> {
        let _ = question;
        Box::pin(async { None })
    }
}

/// Sends a report made of any serializable value.
pub fn report<T: Serialize>(host: &dyn Host, event: &str, payload: T) {
    host.report(event, serde_json::to_value(payload).unwrap_or(Value::Null));
}

/// A host that hears nothing and never stops (tests, quiet runs).
pub struct Quiet;

impl Host for Quiet {
    fn report(&self, _: &str, _: Value) {}
    fn sender(&self) -> Sender {
        Arc::new(|_, _| {})
    }
    fn stop_signal(&self) -> Arc<dyn Fn() -> bool + Send + Sync> {
        Arc::new(|| false)
    }
}

/// The options file (`settings.json`), shared by the window and the
/// command line.
pub fn settings_path() -> PathBuf {
    if let Some(dir) = own_dir() {
        return dir.join("config").join("settings.json");
    }
    dirs::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("renome")
        .join("settings.json")
}

/// The program's own copies of the DATs and track sheets the person adds
/// (see [`renome_core::rom::store`]): beside the options, not in the cache,
/// so that clearing the cache does not take them away.
pub fn rom_library_dir() -> PathBuf {
    settings_path()
        .parent()
        .map_or_else(|| PathBuf::from("library"), |d| d.join("library"))
}

/// A copy of the options file beside it (`settings.json.bak-<seconds>`),
/// before something rewrites the paths in it. The copy's path.
pub fn backup_settings() -> Result<PathBuf, String> {
    let from = settings_path();
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let to = from.with_file_name(format!("settings.json.bak-{secs}"));
    std::fs::copy(&from, &to).map_err(|e| e.to_string())?;
    Ok(to)
}

/// `RENOME_DIR`: options, History and cache all inside this folder
/// instead of the system's places (tests; a profile kept apart).
fn own_dir() -> Option<PathBuf> {
    std::env::var_os("RENOME_DIR")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
}

/// The options as saved, if they can be read, with the remembered rules
/// and the rule sets brought up to date (see [`renome_core::catalog`]).
pub fn read_settings_file() -> Option<Value> {
    let text = std::fs::read_to_string(settings_path()).ok()?;
    let mut settings: Value = serde_json::from_str(&text).ok()?;
    migrate_settings(&mut settings);
    Some(settings)
}

/// Rules saved with old option names take the new ones.
pub fn migrate_settings(settings: &mut Value) {
    for key in ["rules", "ruleSets"] {
        if let Some(v) = settings.get_mut(key) {
            renome_core::catalog::migrate_steps(v);
        }
    }
}

/// Saves the options whole.
pub fn write_settings_file(settings: &Value) -> Result<(), String> {
    let path = settings_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    // Whole or not at all: a crash while writing leaves the old file (and
    // the keys kept there when the system has no password store).
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

/// Where the History is kept.
pub fn history_dir() -> PathBuf {
    if let Some(dir) = own_dir() {
        return dir.join("data").join("history");
    }
    dirs::data_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("renome")
        .join("history")
}

/// The catalogues' answers kept on disk (see [`renome_core::answers`]);
/// how long comes from the settings (`cacheDays`, 7 by default).
pub static ANSWERS: std::sync::LazyLock<renome_core::answers::Store> =
    std::sync::LazyLock::new(|| {
        let dir = cache_root().join("answers");
        renome_core::answers::Store::new(dir, cache_days(read_settings_file().as_ref()))
    });

/// The hashes of ROM files kept between runs (in the cache folder).
/// Tells the sheets' library where to keep what it read of the sheets, so
/// the next scan looks them up instead of reading them again; and where
/// the RAR program's option is read from. Called once when the program
/// starts.
pub fn init_sheet_index() {
    renome_core::rom::sheets::set_index_file(cache_root().join("roms").join("sheets.json"));
    renome_core::rartool::set_option_source(rar_option);
}

/// The RAR program option as saved (empty: looked for).
pub fn rar_option() -> String {
    read_settings_file()
        .and_then(|s| s.get("rarProgram")?.as_str().map(str::to_string))
        .unwrap_or_default()
}

pub fn rom_hashes() -> renome_core::rom::HashStore {
    renome_core::rom::HashStore::open(&cache_root().join("roms").join("hashes.json"))
}

/// The chdman the program carries, written to the cache folder when it
/// is not already there. Error keys: `chdUnavailable` (this build has
/// none), `chdExtract`.
pub fn chdman_exe() -> Result<std::path::PathBuf, String> {
    renome_core::chdman::extract(&cache_root().join("chdman"))
}

/// After a renaming (or sending) of a list with the ROM rule: what was
/// kept of the files' hashes follows them to their new names, so the next
/// scan does not read them again.
pub fn rom_follow(preview: &renome_core::Preview, done: &[renome_core::Operation]) {
    if preview.items.iter().any(|i| i.rom.is_some()) {
        let store = rom_hashes();
        store.follow(done);
        store.save();
    }
}

/// Where the program keeps what it can always fetch or work out again.
/// On Windows not `%LOCALAPPDATA%\renome`: the installer puts the program
/// itself in `%LOCALAPPDATA%\Renome`, the same folder there, so clearing
/// the cache would take the program with it. The app's own data folder is
/// used instead, which the uninstaller offers to delete.
pub fn cache_root() -> PathBuf {
    if let Some(dir) = own_dir() {
        return dir.join("cache");
    }
    let base = dirs::cache_dir().unwrap_or_else(std::env::temp_dir);
    if cfg!(windows) {
        base.join("io.github.rafaellgc.Renome").join("cache")
    } else {
        base.join("renome")
    }
}

/// Windows: the cache once kept beside the installed program goes. Only
/// the names the program wrote there, never the folder.
pub fn drop_old_cache() {
    if cfg!(windows)
        && let Some(old) = dirs::cache_dir().map(|d| d.join("renome"))
    {
        let _ = std::fs::remove_dir_all(old.join("answers"));
        let _ = std::fs::remove_file(old.join("pictures"));
    }
}

/// How many days answers are kept, from the options.
pub fn cache_days(settings: Option<&Value>) -> u32 {
    settings
        .and_then(|s| s.get("cacheDays")?.as_u64())
        .map_or(7, |d| d.min(365) as u32)
}

/// A kept answer, read as `T`.
pub fn kept<T: for<'de> serde::Deserialize<'de>>(service: &str, question: &str) -> Option<T> {
    serde_json::from_slice(&ANSWERS.get(service, question)?).ok()
}

/// Keeps an answer and reads it as `T`.
pub fn keep<T: for<'de> serde::Deserialize<'de>>(
    service: &str,
    question: &str,
    body: &[u8],
) -> Result<T, String> {
    let v = serde_json::from_slice(body).map_err(|e| e.to_string())?;
    ANSWERS.put(service, question, body);
    Ok(v)
}

/// The settings file is read and written whole by the settings and the
/// secrets apart: one at a time.
pub static SETTINGS_FILE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The secrets (keys, tokens, accounts): from the system's password store,
/// with those still in the settings file moved there. `{status:
/// "stored", secrets}`, or `{status: "refused" | "missing"}` when the
/// store did not answer or there is none (then they are in the file).
pub fn load_secrets() -> Value {
    let mut stored = match secrets::read() {
        secrets::Read::Found(m) => m,
        secrets::Read::Refused => return serde_json::json!({ "status": "refused" }),
        secrets::Read::Missing => return serde_json::json!({ "status": "missing" }),
    };
    let _file = SETTINGS_FILE.locked();
    let mut file = read_settings_file();
    let old = file
        .as_ref()
        .and_then(Value::as_object)
        .map(secrets::of)
        .unwrap_or_default();
    if !old.is_empty() {
        for (k, v) in old {
            if v.as_str().is_some_and(|s| !s.is_empty()) {
                stored.insert(k, v);
            }
        }
        if secrets::write(&stored)
            && let Some(obj) = file.as_mut().and_then(Value::as_object_mut)
        {
            for k in secrets::FIELDS {
                obj.remove(k);
            }
            if let Some(f) = &file {
                write_settings_file(f).ok();
            }
        }
    }
    serde_json::json!({ "status": "stored", "secrets": stored })
}

/// Saves the secrets in the system's password store; in the settings
/// file when the store does not take them (or was not read: then what it
/// holds stays as it is). Whether the store took them.
pub fn save_secrets(secrets: serde_json::Map<String, Value>) -> Result<bool, String> {
    let secrets = secrets::of(&secrets);
    let stored = secrets::write(&secrets);
    let _file = SETTINGS_FILE.locked();
    let mut file = read_settings_file().unwrap_or_else(|| Value::Object(Default::default()));
    if let Some(obj) = file.as_object_mut() {
        // A store that refused keeps what it had; only what differs from
        // it goes to the file (the secrets given already carry the file's,
        // see load_secrets).
        let keep = if stored {
            Default::default()
        } else {
            secrets::unsaved(&secrets)
        };
        for k in secrets::FIELDS {
            obj.remove(k);
        }
        obj.extend(
            keep.into_iter()
                .filter(|(_, v)| v.as_str().is_some_and(|s| !s.is_empty())),
        );
    }
    write_settings_file(&file)?;
    Ok(stored)
}

/// The user's own folders (home, Downloads, Desktop…): never renamed or
/// moved, even when added to the list.
pub fn protected_dirs() -> Vec<PathBuf> {
    [
        dirs::home_dir(),
        dirs::download_dir(),
        dirs::desktop_dir(),
        dirs::document_dir(),
        dirs::video_dir(),
        dirs::audio_dir(),
        dirs::picture_dir(),
        dirs::public_dir(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Held while files are renamed or put back, by the window or the command
/// line, so the two never do it at the same time (`renome.lock` beside
/// the History). Released when dropped.
pub struct RenameLock(#[allow(dead_code)] std::fs::File);

impl RenameLock {
    /// Waits for the other to finish, telling `waiting` once if it has to.
    pub fn take(waiting: impl FnOnce()) -> Result<Self, String> {
        let path = history_dir().with_file_name("renome.lock");
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|e| e.to_string())?;
        match file.try_lock() {
            Ok(()) => Ok(Self(file)),
            Err(std::fs::TryLockError::WouldBlock) => {
                waiting();
                file.lock().map_err(|e| e.to_string())?;
                Ok(Self(file))
            }
            Err(std::fs::TryLockError::Error(e)) => Err(e.to_string()),
        }
    }
}

/// System language (`pt_BR.UTF-8` → `pt`), from the locale variables.
pub fn system_language() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .find(|v| !v.is_empty() && v != "C" && v != "POSIX")
        .map(|v| {
            v.chars()
                .take_while(|c| c.is_ascii_alphabetic())
                .collect::<String>()
                .to_lowercase()
        })
        .unwrap_or_default()
}
