//! `.m3u` playlists of games with several discs, from the window and the
//! command line: the same loop over folders (the logic is
//! `renome_core::rom::playlist`), and the playlists made are one History
//! entry (undo takes them away).

use std::path::PathBuf;

use renome_core::History;
use renome_core::rom::playlist::{self, Wrote};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub path: PathBuf,
    /// `made`, `same`, `differs`, or `error`.
    pub state: &'static str,
    /// The discs it lists; for an error, the text key.
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub items: Vec<Item>,
    pub made: usize,
    pub history_id: Option<String>,
}

/// Makes the playlists the files and folders in `inputs` call for.
pub fn run(inputs: &[PathBuf], history: &History) -> Outcome {
    let plans = playlist::plan(&playlist::collect(inputs));
    let mut out = Outcome::default();
    let mut created = Vec::new();
    for p in plans {
        let (state, text) = match playlist::write(&p) {
            Ok(Wrote::Made) => {
                created.push(p.path.clone());
                ("made", p.lines.join(", "))
            }
            Ok(Wrote::Same) => ("same", p.lines.join(", ")),
            Ok(Wrote::Differs) => ("differs", p.lines.join(", ")),
            Err(e) => ("error", e),
        };
        out.items.push(Item {
            path: p.path,
            state,
            text,
        });
    }
    out.made = created.len();
    if !created.is_empty() {
        out.history_id = history.record_packs(Vec::new()).ok();
        if let Some(id) = &out.history_id {
            let _ = history.add_created(id, &created);
        }
    }
    out
}
