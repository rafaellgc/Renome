//! The ROM rule's side of the core: the options of its card turned into
//! the scan's, and the scan of the files of a list. The window and the
//! command line both use this; the preview then names each file by what
//! the scan made of it ([`super::FileResult`]).

use std::path::PathBuf;

use super::dat::load;
use super::hash::HashStore;
use super::scan::{Options, Report, scan};
use crate::rules::Rule;

/// The name of the folder a DAT's files go into.
pub fn folder_name(dat: &str) -> String {
    super::scan::clean(dat)
}

/// The arrangement a rule's text says (none: the exam is by file).
pub fn arrangement_of(name: &str) -> Option<super::rebuild::Mode> {
    use super::rebuild::Mode;
    match name {
        "split" => Some(Mode::Split),
        "merged" => Some(Mode::Merged),
        "nonMerged" => Some(Mode::NonMerged),
        "standalone" => Some(Mode::Standalone),
        _ => None,
    }
}

/// The sheet library of a ROM rule against the DATs it names.
pub fn sheets_summary(rule: &Rule) -> Result<super::sheets::Summary, String> {
    let (_, opts) = options_of(rule).ok_or("romNoRule")?;
    let dats = dats_of(rule).unwrap_or_default();
    Ok(super::sheets::summary(&opts.sheets, &dats))
}

/// The DAT files a ROM rule names, and the scan's options as the rule has
/// them. `None` for any other rule.
pub fn options_of(rule: &Rule) -> Option<(Vec<PathBuf>, Options)> {
    let Rule::Rom {
        dats,
        loose_name,
        archive_name,
        ignore,
        extensions,
        fresh,
        gentle,
        untrim,
        unswap,
        unheader,
        show_nodump,
        arrangement,
        sheets,
        ..
    } = rule
    else {
        return None;
    };
    let lines = |s: &str| -> Vec<String> {
        s.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect()
    };
    let paths = lines(dats).into_iter().map(PathBuf::from).collect();
    let opts = Options {
        ignore: lines(ignore),
        extensions: extensions
            .split([',', ';', ' ', '\n'])
            .map(str::trim)
            .filter(|e| !e.is_empty())
            .map(String::from)
            .collect(),
        loose_name: loose_name.clone(),
        archive_name: archive_name.clone(),
        fresh: *fresh,
        gentle: *gentle,
        untrim: *untrim,
        unswap: *unswap,
        unheader: *unheader,
        show_nodump: *show_nodump,
        arrangement: arrangement_of(arrangement),
        sheets: lines(sheets).into_iter().map(PathBuf::from).collect(),
        ..Options::default()
    };
    Some((paths, opts))
}

/// Examines `files` (files, or folders with files in them) for a ROM
/// rule: the DATs it names are read, the files hashed and matched.
/// `Ok(None)` when `cancelled` said to stop; errors are text keys
/// (`romNoDatLoaded`, `romTemplateField`…).
pub fn scan_files(
    rule: &Rule,
    files: &[PathBuf],
    store: &HashStore,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Report>, String> {
    scan_files_with(rule, files, &|_| {}, store, progress, cancelled)
}

/// [`scan_files`], with what the rule has no option for set by `more`
/// (the command line's threads, the folder it shows the files going to).
pub fn scan_files_with(
    rule: &Rule,
    files: &[PathBuf],
    more: &dyn Fn(&mut Options),
    store: &HashStore,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &(dyn Fn() -> bool + Sync),
) -> Result<Option<Report>, String> {
    let (paths, mut opts) = options_of(rule).ok_or("romNoRule")?;
    more(&mut opts);
    let filter = match rule {
        Rule::Rom { filter, .. } => super::filter::Filter::parse(filter)?,
        _ => unreachable!("options_of said it is a ROM rule"),
    };
    let mut loaded = load(&paths);
    for d in &mut loaded.dats {
        filter.apply(d);
    }
    if loaded.dats.is_empty() {
        return Err(loaded
            .errors
            .first()
            .map_or("romNoDatLoaded".to_string(), |e| e.1.clone()));
    }
    let mut report = scan(&loaded.dats, files, &opts, store, progress, cancelled);
    if let (
        Rule::Rom {
            one_game,
            regions,
            outside_regions,
            only_regions,
            languages,
            kinds,
            criteria,
            ..
        },
        Ok(Some(r)),
    ) = (rule, &mut report)
    {
        let sel = super::select::Selection::from_rule(
            regions,
            *outside_regions,
            languages,
            kinds,
            criteria,
        )
        .with_only_regions(only_regions);
        super::select::mark(r, &loaded.dats, &sel, *one_game);
    }
    // The DATs were the biggest part of what the scan held: give the
    // memory back, what stays is the report.
    drop(loaded);
    trim_memory();
    report
}

/// The DATs a ROM rule names, read, narrowed by its filter:
/// the ones its scans use.
pub fn dats_of(rule: &Rule) -> Result<Vec<super::Dat>, String> {
    let (paths, _) = options_of(rule).ok_or("romNoRule")?;
    let Rule::Rom { filter, .. } = rule else {
        return Err("romNoRule".into());
    };
    let filter = super::filter::Filter::parse(filter)?;
    let mut loaded = load(&paths);
    for d in &mut loaded.dats {
        filter.apply(d);
    }
    if loaded.dats.is_empty() {
        return Err(loaded
            .errors
            .first()
            .map_or("romNoDatLoaded".to_string(), |e| e.1.clone()));
    }
    Ok(loaded.dats)
}

/// The DATs of what the last scan of this rule did not find (see
/// [`super::fixdats`]): the rule's DATs are read again, with its filter.
pub fn fixdats_for(rule: &Rule, report: &Report) -> Result<Vec<super::Dat>, String> {
    Ok(super::fixdats(&dats_of(rule)?, report))
}

/// Gives the system the memory the program freed but still holds (the
/// allocator keeps it otherwise, and a scan of many DATs freed hundreds
/// of megabytes).
pub fn trim_memory() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: `malloc_trim` only asks the allocator to hand back free pages.
    unsafe {
        libc::malloc_trim(0);
    }
}
