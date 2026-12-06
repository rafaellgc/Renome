//! Every command, option and argument the CLI accepts, one function per
//! command so each stays readable on its own.

use clap::{Arg, ArgAction, Command};

use crate::edit;
use crate::text::t;

/// Every path is kept absolute from the start: what goes into the History
/// must point at the same files wherever the undo is run from (another
/// folder, the window). Lexical only: links are not followed.
fn absolute(s: &str) -> Result<std::path::PathBuf, String> {
    if s.is_empty() {
        return Err(t("argEmptyPath", &[]));
    }
    std::path::absolute(s).map_err(|e| e.to_string())
}

fn paths() -> Arg {
    Arg::new("paths")
        .help(t("argPaths", &[]))
        .num_args(1..)
        .required(true)
        .value_parser(absolute)
        .value_hint(clap::ValueHint::AnyPath)
}
fn chd_args(c: Command) -> Command {
    c.arg(paths())
}
/// What every `rom adjust` change takes: the files or folders, where the
/// new files go, and whether they replace the originals.
fn adjust_args(c: Command) -> Command {
    c.arg(paths()).arg(chd_out(false)).arg(
        Arg::new("replace")
            .long("replace")
            .help(t("argRomAdjustReplace", &[]))
            .action(ArgAction::SetTrue)
            .conflicts_with("out-dir"),
    )
}
fn chd_out(required: bool) -> Arg {
    Arg::new("out-dir")
        .long("out-dir")
        .help(t("argRomChdOut", &[]))
        .value_name("DIR")
        .required(required)
        .value_parser(absolute)
        .value_hint(clap::ValueHint::DirPath)
}
fn chd_put_away() -> Arg {
    Arg::new("put-away")
        .long("put-away")
        .help(t("argRomChdPutAway", &[]))
        .action(ArgAction::SetTrue)
}
fn chd_codecs() -> Arg {
    Arg::new("codecs")
        .long("codecs")
        .help(t("argRomChdCodecs", &[]))
        .value_name("LIST")
}
fn rule_sources(c: Command) -> Command {
    c.arg(
        Arg::new("rule")
            .short('r')
            .long("rule")
            .help(t("argRule", &[]))
            .action(ArgAction::Append)
            .value_name("TYPE:OPTION=VALUE"),
    )
    .arg(
        Arg::new("set")
            .long("set")
            .help(t("argSet", &[]))
            .action(ArgAction::Append)
            .value_name("NAME"),
    )
    .arg(
        Arg::new("rules")
            .long("rules")
            .help(t("argRules", &[]))
            .action(ArgAction::Append)
            .value_name("FILE")
            .value_hint(clap::ValueHint::FilePath),
    )
    .arg(
        Arg::new("saved")
            .long("saved")
            .help(t("argSaved", &[]))
            .action(ArgAction::SetTrue),
    )
}
fn list_options(c: Command) -> Command {
    list_choose(list_edit(list_filter(c)))
}

/// What of the list is shown, and in what order.
fn list_filter(c: Command) -> Command {
    c.arg(
        Arg::new("filter")
            .long("filter")
            .help(t("argFilter", &[]))
            .value_name("EXPR"),
    )
    .arg(
        Arg::new("sort")
            .long("sort")
            .help(t("argSort", &[]))
            .value_parser(["name", "new", "ext", "dir", "size", "modified"]),
    )
    .arg(
        Arg::new("desc")
            .long("desc")
            .help(t("argDesc", &[]))
            .action(ArgAction::SetTrue),
    )
    .arg(
        Arg::new("hidden")
            .long("hidden")
            .help(t("argHidden", &[]))
            .action(ArgAction::SetTrue),
    )
    .arg(
        Arg::new("no-recursive")
            .long("no-recursive")
            .help(t("argNoRecursive", &[]))
            .action(ArgAction::SetTrue),
    )
    .arg(
        Arg::new("folders")
            .long("folders")
            .help(t("argFolders", &[]))
            .action(ArgAction::SetTrue),
    )
}

/// The names and details typed in, and where files go.
fn list_edit(c: Command) -> Command {
    c.arg(
        Arg::new("name")
            .long("name")
            .help(t("argName", &[]))
            .action(ArgAction::Append)
            .value_name("PATH=NAME"),
    )
    .arg(
        Arg::new("edit")
            .long("edit")
            .help(t(
                "argEdit",
                &[
                    ("music", &edit::names("music")),
                    ("book", &edit::names("book")),
                    ("comic", &edit::names("comic")),
                    ("photo", &edit::names("photo")),
                ],
            ))
            .action(ArgAction::Append)
            .value_name("PATH:KEY=VALUE,…"),
    )
    .arg(
        Arg::new("to")
            .long("to")
            .help(t("argTo", &[]))
            .value_name("DIR")
            .value_parser(absolute)
            .value_hint(clap::ValueHint::DirPath),
    )
    .arg(
        Arg::new("copy")
            .long("copy")
            .help(t("argCopy", &[]))
            .requires("to")
            .action(ArgAction::SetTrue),
    )
    .arg(
        Arg::new("move-unidentified")
            .long("move-unidentified")
            .help(t("argMoveUnidentified", &[]))
            .requires("to")
            .action(ArgAction::SetTrue),
    )
}

/// What is looked up, how doubts are settled, and the lists written.
fn list_choose(c: Command) -> Command {
    c.arg(
        Arg::new("all")
            .long("all")
            .help(t("argAll", &[]))
            .action(ArgAction::SetTrue),
    )
    .arg(
        Arg::new("missing")
            .long("missing")
            .help(t("argMissing", &[]))
            .action(ArgAction::SetTrue),
    )
    .arg(
        Arg::new("choose")
            .long("choose")
            .help(t("argChoose", &[]))
            .value_parser(["ask", "auto", "skip"]),
    )
    .arg(
        Arg::new("pick")
            .long("pick")
            .help(t("argPick", &[]))
            .action(ArgAction::Append)
            .value_name("PATH=ID"),
    )
    .arg(
        Arg::new("csv")
            .long("csv")
            .help(t("argCsv", &[]))
            .value_name("FILE")
            .value_parser(absolute)
            .value_hint(clap::ValueHint::FilePath),
    )
    .arg(
        Arg::new("missing-csv")
            .long("missing-csv")
            .help(t("argMissingCsv", &[]))
            .value_name("FILE")
            .value_parser(absolute)
            .value_hint(clap::ValueHint::FilePath),
    )
}
fn id() -> Arg {
    Arg::new("id").help(t("argId", &[]))
}
fn set_name() -> Arg {
    Arg::new("name").help(t("argSetName", &[])).required(true)
}
fn option_name() -> Arg {
    Arg::new("option").help(t("argOption", &[])).required(true)
}
fn key_name() -> Arg {
    Arg::new("key").help(t("argKey", &[])).required(true)
}

fn preview() -> Command {
    list_options(rule_sources(
        Command::new("preview")
            .about(t("cmdPreview", &[]))
            .arg(paths()),
    ))
}

fn apply() -> Command {
    list_options(rule_sources(
        Command::new("apply").about(t("cmdApply", &[])).arg(paths()),
    ))
    .arg(
        Arg::new("yes")
            .short('y')
            .long("yes")
            .help(t("argYes", &[]))
            .action(ArgAction::SetTrue),
    )
    .arg(
        Arg::new("strict")
            .long("strict")
            .help(t("argStrict", &[]))
            .action(ArgAction::SetTrue),
    )
}

fn undo() -> Command {
    Command::new("undo").about(t("cmdUndo", &[])).arg(id())
}

fn history() -> Command {
    Command::new("history")
        .about(t("cmdHistory", &[]))
        .subcommand(Command::new("list").about(t("histList", &[])))
        .subcommand(
            Command::new("show")
                .about(t("histShow", &[]))
                .arg(id().required(true)),
        )
        .subcommand(
            Command::new("delete")
                .about(t("histDelete", &[]))
                .arg(id().required(true)),
        )
        .subcommand(Command::new("clear").about(t("histClear", &[])))
}

fn sets() -> Command {
    Command::new("sets")
        .about(t("cmdSets", &[]))
        .subcommand(Command::new("list").about(t("setsList", &[])))
        .subcommand(
            Command::new("show")
                .about(t("setsShow", &[]))
                .arg(set_name()),
        )
        .subcommand(
            rule_sources(
                Command::new("save")
                    .about(t("setsSave", &[]))
                    .arg(set_name()),
            )
            .arg(
                Arg::new("replace")
                    .long("replace")
                    .help(t("argReplace", &[]))
                    .action(ArgAction::SetTrue),
            ),
        )
        .subcommand(
            Command::new("export")
                .about(t("setsExport", &[]))
                .arg(set_name())
                .arg(Arg::new("file").help(t("argFile", &[])).default_value("-")),
        )
        .subcommand(
            Command::new("import")
                .about(t("setsImport", &[]))
                .arg(
                    Arg::new("file")
                        .help(t("argFile", &[]))
                        .required(true)
                        .value_hint(clap::ValueHint::FilePath),
                )
                .arg(Arg::new("name").long("name").help(t("argSetName", &[])))
                .arg(
                    Arg::new("replace")
                        .long("replace")
                        .help(t("argReplace", &[]))
                        .action(ArgAction::SetTrue),
                ),
        )
        .subcommand(
            Command::new("delete")
                .about(t("setsDelete", &[]))
                .arg(set_name()),
        )
        .subcommand(
            Command::new("rename")
                .about(t("setsRename", &[]))
                .arg(set_name())
                .arg(Arg::new("new").help(t("argNewName", &[])).required(true)),
        )
}

fn rules() -> Command {
    Command::new("rules")
        .about(t("cmdRules", &[]))
        .arg(Arg::new("type").help(t("argRuleType", &[])))
}

fn options() -> Command {
    Command::new("options")
        .about(t("cmdOptions", &[]))
        .subcommand(Command::new("list").about(t("optList", &[])))
        .subcommand(
            Command::new("get")
                .about(t("optGet", &[]))
                .arg(option_name()),
        )
        .subcommand(
            Command::new("set")
                .about(t("optSet", &[]))
                .arg(option_name())
                .arg(Arg::new("value").help(t("argValue", &[])).required(true)),
        )
        .subcommand(
            Command::new("reset")
                .about(t("optReset", &[]))
                .arg(option_name()),
        )
}

fn keys() -> Command {
    Command::new("keys")
        .about(t("cmdKeys", &[]))
        .subcommand(Command::new("list").about(t("keysList", &[])))
        .subcommand(
            Command::new("set")
                .about(t("keysSet", &[]))
                .arg(key_name())
                .arg(
                    Arg::new("stdin")
                        .long("stdin")
                        .help(t("argStdin", &[]))
                        .action(ArgAction::SetTrue),
                ),
        )
        .subcommand(
            Command::new("delete")
                .about(t("keysDelete", &[]))
                .arg(key_name()),
        )
        .subcommand(
            Command::new("test")
                .about(t("keysTest", &[]))
                .arg(key_name()),
        )
}

fn servers() -> Command {
    let id = || Arg::new("id").help(t("argServerId", &[])).required(true);
    let server_path = || {
        Arg::new("server")
            .help(t("argServerPath", &[]))
            .required(true)
    };
    Command::new("servers")
        .about(t("cmdServers", &[]))
        .subcommand(Command::new("list").about(t("srvList", &[])))
        .subcommand(
            Command::new("add")
                .about(t("srvAdd", &[]))
                .arg(
                    Arg::new("kind")
                        .help(t("argServerKind", &[]))
                        .required(true)
                        .value_parser(
                            renome_services::mediaserver::KINDS
                                .iter()
                                .map(|k| k.0)
                                .collect::<Vec<_>>(),
                        ),
                )
                .arg(Arg::new("url").help(t("argServerUrl", &[])).required(true))
                .arg(
                    Arg::new("stdin")
                        .long("stdin")
                        .help(t("argStdin", &[]))
                        .action(ArgAction::SetTrue),
                ),
        )
        .subcommand(Command::new("remove").about(t("srvRemove", &[])).arg(id()))
        .subcommand(
            Command::new("libraries")
                .about(t("srvLibraries", &[]))
                .arg(id()),
        )
        .subcommand(
            Command::new("pair")
                .about(t("srvPair", &[]))
                .arg(id())
                .arg(server_path())
                .arg(
                    Arg::new("local")
                        .help(t("argLocalPath", &[]))
                        .required(true)
                        .value_hint(clap::ValueHint::DirPath),
                ),
        )
        .subcommand(
            Command::new("on")
                .about(t("srvOn", &[]))
                .arg(id())
                .arg(server_path()),
        )
        .subcommand(
            Command::new("off")
                .about(t("srvOff", &[]))
                .arg(id())
                .arg(server_path()),
        )
        .subcommand(Command::new("test").about(t("srvTest", &[])).arg(id()))
}

/// What every `rom` command that reads files takes: the folders, the DATs
/// and what to leave out.
fn rom_input(c: Command) -> Command {
    c.arg(paths())
        .arg(
            Arg::new("dat")
                .long("dat")
                .help(t("argRomDat", &[]))
                .action(ArgAction::Append)
                .value_name("DAT")
                .value_parser(absolute)
                .value_hint(clap::ValueHint::AnyPath),
        )
        .arg(
            Arg::new("ignore")
                .long("ignore")
                .help(t("argRomIgnore", &[]))
                .action(ArgAction::Append)
                .value_name("GLOB"),
        )
        .arg(
            Arg::new("ext")
                .long("ext")
                .help(t("argRomExt", &[]))
                .action(ArgAction::Append)
                .value_name("EXT"),
        )
        .arg(
            Arg::new("fresh")
                .long("fresh")
                .help(t("argRomFresh", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("threads")
                .long("threads")
                .help(t("argRomThreads", &[]))
                .value_name("N")
                .value_parser(clap::value_parser!(usize)),
        )
        .arg(
            Arg::new("filter")
                .long("filter")
                .help(t("argRomFilter", &[]))
                .action(ArgAction::Append)
                .allow_hyphen_values(true)
                .value_name("TERM"),
        )
        .arg(
            Arg::new("gentle")
                .long("gentle")
                .help(t("argRomGentle", &[]))
                .action(ArgAction::SetTrue),
        )
}

/// The options `rom scan` and `rom rename` share.
fn rom_options(c: Command) -> Command {
    rom_input(c)
        .mut_arg("paths", |a| {
            a.required(false).required_unless_present("collection")
        })
        .arg(
            Arg::new("collection")
                .long("collection")
                .help(t("argRomCollection", &[]))
                .value_name("NAME")
                .conflicts_with("dat"),
        )
        .arg(
            Arg::new("no-saved-choice")
                .long("no-saved-choice")
                .help(t("argRomNoSavedChoice", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-nodump")
                .long("no-nodump")
                .help(t("argRomNoNodump", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("arrangement")
                .long("arrangement")
                .help(t("argRomArrangement", &[]))
                .value_name("KIND")
                .value_parser(["split", "merged", "non-merged", "standalone"]),
        )
        .arg(
            Arg::new("sheets")
                .long("sheets")
                .help(t("argRomSheets", &[]))
                .value_name("PATH")
                .value_parser(clap::value_parser!(String))
                .action(ArgAction::Append),
        )
        .arg(
            Arg::new("name")
                .long("name")
                .help(t("argRomName", &[]))
                .value_name("TEMPLATE"),
        )
        .arg(
            Arg::new("archive-name")
                .long("archive-name")
                .help(t("argRomArchiveName", &[]))
                .value_name("TEMPLATE"),
        )
        .arg(
            Arg::new("no-untrim")
                .long("no-untrim")
                .help(t("argRomNoUntrim", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("unswap")
                .long("unswap")
                .help(t("argRomUnswap", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-unheader")
                .long("no-unheader")
                .help(t("argRomNoUnheader", &[]))
                .action(ArgAction::SetTrue),
        )
        // The choice of the games, as the window's selection makes it.
        .arg(
            Arg::new("one-game")
                .long("one-game")
                .help(t("argRomOneGame", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("region")
                .long("region")
                .help(t("argRomRegion", &[]))
                .action(ArgAction::Append)
                .value_name("REGION"),
        )
        .arg(
            Arg::new("outside-regions")
                .long("outside-regions")
                .help(t("argRomOutsideRegions", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("only-region")
                .long("only-region")
                .help(t("argRomOnlyRegion", &[]))
                .action(ArgAction::Append)
                .value_name("REGION"),
        )
        .arg(
            Arg::new("language")
                .long("language")
                .help(t("argRomLanguage", &[]))
                .action(ArgAction::Append)
                .value_name("CODE"),
        )
        .arg(
            Arg::new("leave-out")
                .long("leave-out")
                .help(t("argRomLeaveOut", &[]))
                .action(ArgAction::Append)
                .value_name("KIND")
                .value_parser(renome_core::rom::select::Sort::ALL.map(|s| s.word())),
        )
        .arg(
            Arg::new("criteria")
                .long("criteria")
                .help(t("argRomCriteria", &[]))
                .value_name("LIST"),
        )
}

fn rom() -> Command {
    Command::new("rom")
        .about(t("cmdRom", &[]))
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            rom_options(Command::new("scan").about(t("cmdRomScan", &[])))
                .arg(
                    Arg::new("list")
                        .long("list")
                        .help(t("argRomList", &[]))
                        .value_parser(["present", "missing"]),
                )
                .arg(
                    Arg::new("description")
                        .long("description")
                        .help(t("argRomDescription", &[]))
                        .action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("show")
                        .long("show")
                        .help(t("argRomShow", &[]))
                        .value_name("LIST")
                        .default_value("partial"),
                )
                .arg(
                    Arg::new("format")
                        .long("format")
                        .help(t("argRomFormat", &[]))
                        .value_parser(["txt", "csv", "json"]),
                )
                .arg(
                    Arg::new("output")
                        .short('o')
                        .long("output")
                        .help(t("argRomOutput", &[]))
                        .value_name("FILE")
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::FilePath),
                ),
        )
        .subcommand(
            rom_input(Command::new("rebuild").about(t("cmdRomRebuild", &[])))
                .arg(
                    Arg::new("to")
                        .long("to")
                        .help(t("argRomRebuildTo", &[]))
                        .required(true)
                        .value_name("DIR")
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::DirPath),
                )
                .arg(
                    Arg::new("mode")
                        .long("mode")
                        .help(t("argRomRebuildMode", &[]))
                        .value_parser(["split", "merged", "non-merged", "standalone"])
                        .default_value("split"),
                )
                .arg(
                    Arg::new("format")
                        .long("format")
                        .help(t("argRomRebuildFormat", &[]))
                        .value_parser(["zip", "zip-zstd", "7z", "folders", "loose"])
                        .default_value("zip"),
                )
                .arg(
                    Arg::new("by-dat")
                        .long("by-dat")
                        .help(t("argRomByDat", &[]))
                        .action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("partial")
                        .long("partial")
                        .help(t("argRomPartial", &[]))
                        .action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("link")
                        .long("link")
                        .help(t("argRomLink", &[]))
                        .value_parser(["hard", "soft"]),
                )
                .arg(
                    Arg::new("quarantine")
                        .long("quarantine")
                        .help(t("argRomQuarantine", &[]))
                        .value_name("DIR")
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::DirPath),
                )
                .arg(
                    Arg::new("replaced")
                        .long("replaced")
                        .help(t("argRomReplaced", &[]))
                        .value_name("DIR")
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::DirPath),
                )
                .arg(
                    Arg::new("yes")
                        .short('y')
                        .long("yes")
                        .help(t("argYes", &[]))
                        .action(ArgAction::SetTrue),
                ),
        )
        .subcommand(
            rom_options(Command::new("rename-inside").about(t("cmdRomInside", &[])))
                .arg(
                    Arg::new("originals")
                        .long("originals")
                        .help(t("argRomConvertOriginals", &[]))
                        .value_name("DIR")
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::DirPath),
                )
                .arg(
                    Arg::new("yes")
                        .long("yes")
                        .short('y')
                        .help(t("argYes", &[]))
                        .action(ArgAction::SetTrue),
                ),
        )
        .subcommand(
            Command::new("patch")
                .about(t("cmdRomPatch", &[]))
                .arg(paths())
                .arg(
                    Arg::new("patch")
                        .long("patch")
                        .help(t("argRomPatch", &[]))
                        .value_name("FILE")
                        .required(true)
                        .action(ArgAction::Append)
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::AnyPath),
                )
                .arg(
                    Arg::new("inside")
                        .long("inside")
                        .value_name("NAME")
                        .help(t("argRomPatchInside", &[])),
                )
                .arg(
                    Arg::new("no-fix")
                        .long("no-fix")
                        .help(t("argRomPatchNoFix", &[]))
                        .action(ArgAction::SetTrue),
                )
                .arg(chd_out(false)),
        )
        .subcommand(
            Command::new("adjust")
                .about(t("cmdRomAdjust", &[]))
                .subcommand_required(true)
                .subcommand(
                    adjust_args(Command::new("untrim").about(t("cmdRomAdjustUntrim", &[]))).arg(
                        Arg::new("fill")
                            .long("fill")
                            .help(t("argRomAdjustFill", &[]))
                            .value_parser(["00", "ff"]),
                    ),
                )
                .subcommand(adjust_args(
                    Command::new("trim").about(t("cmdRomAdjustTrim", &[])),
                ))
                .subcommand(
                    adjust_args(Command::new("n64").about(t("cmdRomAdjustN64", &[]))).arg(
                        Arg::new("to")
                            .long("to")
                            .help(t("argRomAdjustTo", &[]))
                            .required(true)
                            .value_parser(["z64", "v64", "n64"]),
                    ),
                )
                .subcommand(adjust_args(
                    Command::new("strip-header").about(t("cmdRomAdjustStrip", &[])),
                ))
                .subcommand(
                    adjust_args(Command::new("add-header").about(t("cmdRomAdjustInsert", &[])))
                        .arg(
                            Arg::new("kind")
                                .long("kind")
                                .help(t("argRomAdjustKind", &[]))
                                .value_parser(["snes", "lynx", "fds"]),
                        )
                        .arg(
                            Arg::new("from")
                                .long("from")
                                .help(t("argRomAdjustFrom", &[]))
                                .value_name("FILE")
                                .value_parser(absolute)
                                .value_hint(clap::ValueHint::FilePath),
                        )
                        .arg(
                            Arg::new("nes-db")
                                .long("nes-db")
                                .help(t("argRomAdjustNesDb", &[]))
                                .value_name("XML")
                                .value_parser(absolute)
                                .value_hint(clap::ValueHint::FilePath),
                        )
                        .group(
                            clap::ArgGroup::new("header")
                                .args(["kind", "from", "nes-db"])
                                .required(true),
                        ),
                ),
        )
        .subcommand(
            Command::new("playlist")
                .about(t("cmdRomPlaylist", &[]))
                .arg(paths()),
        )
        .subcommand(
            Command::new("chd")
                .about(t("cmdRomChd", &[]))
                .subcommand_required(true)
                .subcommand(
                    chd_args(Command::new("create").about(t("cmdRomChdCreate", &[])))
                        .arg(chd_out(false))
                        .arg(chd_put_away())
                        .arg(chd_codecs())
                        .arg(
                            Arg::new("kind")
                                .long("kind")
                                .help(t("argRomChdKind", &[]))
                                .value_parser(["cd", "hd", "dvd"]),
                        ),
                )
                .subcommand(chd_args(
                    Command::new("verify").about(t("cmdRomChdVerify", &[])),
                ))
                .subcommand(chd_args(
                    Command::new("info").about(t("cmdRomChdInfo", &[])),
                ))
                .subcommand(
                    chd_args(Command::new("extract").about(t("cmdRomChdExtract", &[])))
                        .arg(chd_out(false))
                        .arg(chd_put_away()),
                )
                .subcommand(
                    chd_args(Command::new("recompress").about(t("cmdRomChdRecompress", &[])))
                        .arg(chd_out(true))
                        .arg(chd_codecs()),
                ),
        )
        .subcommand(
            Command::new("convert")
                .about(t("cmdRomConvert", &[]))
                .arg(
                    Arg::new("dir")
                        .help(t("argRomConvertDir", &[]))
                        .required(true)
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::DirPath),
                )
                .arg(
                    Arg::new("format")
                        .long("format")
                        .help(t("argRomConvertFormat", &[]))
                        .value_parser(["zip", "zip-zstd", "7z", "folders"])
                        .required(true),
                )
                .arg(
                    Arg::new("originals")
                        .long("originals")
                        .help(t("argRomConvertOriginals", &[]))
                        .value_name("DIR")
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::DirPath),
                )
                .arg(
                    Arg::new("yes")
                        .long("yes")
                        .short('y')
                        .help(t("argYes", &[]))
                        .action(ArgAction::SetTrue),
                ),
        )
        .subcommand(
            Command::new("batch")
                .about(t("cmdRomBatch", &[]))
                .arg(
                    Arg::new("file")
                        .help(t("argRomBatchFile", &[]))
                        .required(true)
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::FilePath),
                )
                .arg(
                    Arg::new("only")
                        .long("only")
                        .help(t("argRomBatchOnly", &[]))
                        .action(ArgAction::Append)
                        .value_name("NAME"),
                )
                .arg(
                    Arg::new("stop-on-error")
                        .long("stop-on-error")
                        .help(t("argRomBatchStop", &[]))
                        .action(ArgAction::SetTrue),
                ),
        )
        .subcommand(
            Command::new("empty-quarantine")
                .about(t("cmdRomQuarantine", &[]))
                .arg(
                    Arg::new("dir")
                        .help(t("argRomQuarantineDir", &[]))
                        .required(true)
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::DirPath),
                )
                .arg(
                    Arg::new("older-than")
                        .long("older-than")
                        .help(t("argRomOlderThan", &[]))
                        .value_name("DAYS")
                        .value_parser(clap::value_parser!(u64)),
                )
                .arg(
                    Arg::new("dry-run")
                        .long("dry-run")
                        .help(t("argRomQuarantineDry", &[]))
                        .action(ArgAction::SetTrue),
                ),
        )
        .subcommand(
            rom_options(Command::new("fixdat").about(t("cmdRomFixdat", &[]))).arg(
                Arg::new("output")
                    .short('o')
                    .long("output")
                    .help(t("argRomFixOut", &[]))
                    .value_name("DIR")
                    .value_parser(absolute)
                    .value_hint(clap::ValueHint::DirPath),
            ),
        )
        .subcommand(
            Command::new("library")
                .about(t("cmdRomLibrary", &[]))
                .subcommand_required(true)
                .subcommand(Command::new("list").about(t("cmdRomLibraryList", &[])))
                .subcommand(
                    Command::new("add")
                        .about(t("cmdRomLibraryAdd", &[]))
                        .arg(paths())
                        .arg(
                            Arg::new("keep-all")
                                .long("keep-all")
                                .help(t("argRomKeepAll", &[]))
                                .action(ArgAction::SetTrue),
                        ),
                )
                .subcommand(
                    Command::new("remove")
                        .about(t("cmdRomLibraryRemove", &[]))
                        .arg(paths()),
                ),
        )
        .subcommand(Command::new("collections").about(t("cmdRomCollections", &[])))
        .subcommand(
            Command::new("mkdat")
                .about(t("cmdRomMkdat", &[]))
                .arg(
                    Arg::new("folder")
                        .help(t("argRomMkFolder", &[]))
                        .required(true)
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::DirPath),
                )
                .arg(
                    Arg::new("output")
                        .short('o')
                        .long("output")
                        .help(t("argRomMkOut", &[]))
                        .required(true)
                        .value_name("FILE")
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::FilePath),
                )
                .arg(
                    Arg::new("mode")
                        .long("mode")
                        .help(t("argRomMkMode", &[]))
                        .value_parser(["auto", "folders", "whole"])
                        .default_value("auto"),
                )
                .arg(
                    Arg::new("name")
                        .long("name")
                        .help(t("argRomMkField", &[]))
                        .value_name("TEXT"),
                )
                .arg(
                    Arg::new("description")
                        .long("description")
                        .help(t("argRomMkField", &[]))
                        .value_name("TEXT"),
                )
                .arg(
                    Arg::new("version")
                        .long("version")
                        .help(t("argRomMkField", &[]))
                        .value_name("TEXT"),
                )
                .arg(
                    Arg::new("author")
                        .long("author")
                        .help(t("argRomMkField", &[]))
                        .value_name("TEXT"),
                )
                .arg(
                    Arg::new("url")
                        .long("url")
                        .help(t("argRomMkField", &[]))
                        .value_name("TEXT"),
                )
                .arg(
                    Arg::new("no-md5")
                        .long("no-md5")
                        .help(t("argRomMkNoMd5", &[]))
                        .action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("no-sha1")
                        .long("no-sha1")
                        .help(t("argRomMkNoSha1", &[]))
                        .action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("lowercase")
                        .long("lowercase")
                        .help(t("argRomMkLower", &[]))
                        .action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("clones")
                        .long("clones")
                        .help(t("argRomMkClones", &[]))
                        .action(ArgAction::SetTrue),
                )
                .arg(
                    Arg::new("inherit")
                        .long("inherit")
                        .help(t("argRomMkInherit", &[]))
                        .value_name("DAT")
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::FilePath),
                )
                .arg(
                    Arg::new("ignore")
                        .long("ignore")
                        .help(t("argRomIgnore", &[]))
                        .action(ArgAction::Append)
                        .value_name("GLOB"),
                )
                .arg(
                    Arg::new("threads")
                        .long("threads")
                        .help(t("argRomThreads", &[]))
                        .value_name("N")
                        .value_parser(clap::value_parser!(usize)),
                ),
        )
        .subcommand(
            Command::new("diff")
                .about(t("cmdRomDiff", &[]))
                .arg(
                    Arg::new("old")
                        .help(t("argRomDiffOld", &[]))
                        .required(true)
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::FilePath),
                )
                .arg(
                    Arg::new("new")
                        .help(t("argRomDiffNew", &[]))
                        .required(true)
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::FilePath),
                ),
        )
        .subcommand(
            rom_options(Command::new("rename").about(t("cmdRomRename", &[])))
                .arg(
                    Arg::new("pack")
                        .long("pack")
                        .help(t("argRomPack", &[]))
                        .value_name("FORMAT")
                        .num_args(0..=1)
                        .default_missing_value("zip")
                        .value_parser(["zip", "zip-zstd", "7z", "folders"]),
                )
                .arg(
                    Arg::new("to")
                        .long("to")
                        .help(t("argRomTo", &[]))
                        .value_name("DIR")
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::DirPath),
                )
                .arg(
                    Arg::new("folders")
                        .long("folders")
                        .help(t("argRomFolders", &[]))
                        .value_name("PATTERN")
                        .requires("to"),
                )
                .arg(
                    Arg::new("copy")
                        .long("copy")
                        .help(t("argRomCopy", &[]))
                        .action(ArgAction::SetTrue)
                        .requires("to"),
                )
                .arg(
                    Arg::new("by-dat")
                        .long("by-dat")
                        .help(t("argRomByDat", &[]))
                        .action(ArgAction::SetTrue)
                        .requires("to"),
                )
                .arg(
                    Arg::new("quarantine")
                        .long("quarantine")
                        .help(t("argRomRenameQuarantine", &[]))
                        .value_name("DIR")
                        .value_parser(absolute)
                        .value_hint(clap::ValueHint::DirPath),
                )
                .arg(
                    Arg::new("yes")
                        .short('y')
                        .long("yes")
                        .help(t("argYes", &[]))
                        .action(ArgAction::SetTrue),
                ),
        )
}

fn duplicates() -> Command {
    Command::new("duplicates")
        .about(t("cmdDuplicates", &[]))
        .arg(paths().required(false).required_unless_present("trash"))
        .arg(
            Arg::new("identical")
                .long("identical")
                .help(t("argIdentical", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("repeated")
                .long("repeated")
                .help(t("argRepeated", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("similar")
                .long("similar")
                .help(t("argSimilar", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("trash")
                .long("trash")
                .help(t("argTrash", &[]))
                .num_args(1..)
                .value_name("PATH")
                .value_parser(absolute)
                .value_hint(clap::ValueHint::FilePath),
        )
        .arg(
            Arg::new("yes")
                .short('y')
                .long("yes")
                .help(t("argYes", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("hidden")
                .long("hidden")
                .help(t("argHidden", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("no-recursive")
                .long("no-recursive")
                .help(t("argNoRecursive", &[]))
                .action(ArgAction::SetTrue),
        )
}

fn update() -> Command {
    Command::new("update")
        .about(t("cmdUpdate", &[]))
        .subcommand(Command::new("check").about(t("updCheck", &[])))
        .subcommand(Command::new("install").about(t("updInstall", &[])))
}

fn manual() -> Command {
    Command::new("manual")
        .about(t("cmdManual", &[]))
        .arg(Arg::new("topic").help(t("argTopic", &[])))
        .arg(
            Arg::new("all")
                .long("all")
                .help(t("argManualAll", &[]))
                .action(ArgAction::SetTrue),
        )
}

fn cache() -> Command {
    Command::new("cache")
        .about(t("cmdCache", &[]))
        .subcommand(Command::new("size").about(t("cacheSize", &[])))
        .subcommand(Command::new("clear").about(t("cacheClear", &[])))
}

fn manpages() -> Command {
    Command::new("manpages")
        .hide(true)
        .arg(Arg::new("dir").required(true).value_parser(absolute))
}

fn completions() -> Command {
    Command::new("completions")
        .about(t("cmdCompletions", &[]))
        .arg(
            Arg::new("shell")
                .help(t("argShell", &[]))
                .required(true)
                .value_parser(clap::value_parser!(clap_complete::Shell)),
        )
}

pub fn commands() -> Command {
    Command::new("renome-cli")
        .version(env!("CARGO_PKG_VERSION"))
        .about(t("about", &[]))
        .subcommand_required(true)
        .arg_required_else_help(true)
        .arg(
            Arg::new("lang")
                .long("lang")
                .global(true)
                .help(t("argLang", &[]))
                .value_parser(["pt", "en", "es"]),
        )
        .arg(
            Arg::new("json")
                .long("json")
                .global(true)
                .help(t("argJson", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("color")
                .long("color")
                .global(true)
                .help(t("argColor", &[]))
                .value_parser(["auto", "always", "never"])
                .default_value("auto"),
        )
        .arg(
            Arg::new("no-server")
                .long("no-server")
                .global(true)
                .help(t("argNoServer", &[]))
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("quiet")
                .short('q')
                .long("quiet")
                .global(true)
                .help(t("argQuiet", &[]))
                .action(ArgAction::SetTrue),
        )
        .subcommand(preview())
        .subcommand(apply())
        .subcommand(undo())
        .subcommand(history())
        .subcommand(sets())
        .subcommand(rules())
        .subcommand(options())
        .subcommand(keys())
        .subcommand(servers())
        .subcommand(duplicates())
        .subcommand(rom())
        .subcommand(update())
        .subcommand(manual())
        .subcommand(cache())
        .subcommand(manpages())
        .subcommand(completions())
}
