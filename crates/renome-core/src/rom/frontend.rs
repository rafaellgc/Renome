//! Folders for the systems of the front ends and devices that want each
//! system's games in a folder of its own (`{folder}` in a name pattern).
//!
//! A DAT's name (`Nintendo - Game Boy Advance (Parent-Clone) (2026…)`) is
//! told apart as a system by its beginning; the front end then says the
//! folder. The three models here come from each project's own documents
//! (Batocera's systems page, the ES-DE user guide, the MinUI skeleton
//! folders); a person can make a model of their own, a JSON file:
//!
//! ```json
//! { "extends": "batocera",
//!   "systems": { "gba": "GBA", "Sega - Mega Drive": "Genesis" } }
//! ```
//!
//! A key of `systems` is a system of this list (`gba`, `snes`…) or the
//! beginning of a DAT's name; `extends` names a model to start from.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// The systems, told by the beginning of a DAT's name (lowercase, `&amp;`
/// read as `&`); the longest beginning that fits wins.
const SYSTEMS: &[(&str, &[&str])] = &[
    ("nes", &["nintendo - nintendo entertainment system"]),
    ("fds", &["nintendo - family computer disk system"]),
    (
        "snes",
        &[
            "nintendo - super nintendo entertainment system",
            "nintendo - super famicom",
        ],
    ),
    ("sufami", &["nintendo - sufami turbo"]),
    ("satellaview", &["nintendo - satellaview"]),
    ("n64", &["nintendo - nintendo 64"]),
    ("n64dd", &["nintendo - nintendo 64dd"]),
    ("gb", &["nintendo - game boy"]),
    ("gbc", &["nintendo - game boy color"]),
    ("gba", &["nintendo - game boy advance"]),
    (
        "nds",
        &["nintendo - nintendo ds", "nintendo - nintendo dsi"],
    ),
    (
        "3ds",
        &["nintendo - nintendo 3ds", "nintendo - new nintendo 3ds"],
    ),
    (
        "gamecube",
        &["nintendo - gamecube", "nintendo - nintendo gamecube"],
    ),
    ("wii", &["nintendo - wii"]),
    ("wiiu", &["nintendo - wii u"]),
    ("virtualboy", &["nintendo - virtual boy"]),
    ("pokemini", &["nintendo - pokemon mini"]),
    ("gameandwatch", &["nintendo - game & watch"]),
    ("mastersystem", &["sega - master system"]),
    ("megadrive", &["sega - mega drive"]),
    ("gamegear", &["sega - game gear"]),
    ("sg1000", &["sega - sg-1000"]),
    ("sega32x", &["sega - 32x"]),
    ("segacd", &["sega - mega-cd", "sega - sega cd"]),
    ("saturn", &["sega - saturn"]),
    ("dreamcast", &["sega - dreamcast"]),
    ("pico", &["sega - pico"]),
    ("psx", &["sony - playstation"]),
    ("psmobile", &["sony - playstation mobile"]),
    ("ps2", &["sony - playstation 2"]),
    ("ps3", &["sony - playstation 3"]),
    ("psp", &["sony - playstation portable"]),
    ("psvita", &["sony - playstation vita"]),
    (
        "pcengine",
        &["nec - pc engine - turbografx", "nec - pc engine"],
    ),
    ("pcenginecd", &["nec - pc engine cd"]),
    ("supergrafx", &["nec - pc engine supergrafx"]),
    ("pcfx", &["nec - pc-fx"]),
    ("pc88", &["nec - pc-88"]),
    ("pc98", &["nec - pc-98"]),
    (
        "neogeo",
        &["snk - neo geo mvs", "snk - neo geo aes", "snk - neogeo"],
    ),
    ("neogeocd", &["snk - neo geo cd"]),
    ("ngp", &["snk - neogeo pocket", "snk - neo geo pocket"]),
    (
        "ngpc",
        &["snk - neogeo pocket color", "snk - neo geo pocket color"],
    ),
    ("wonderswan", &["bandai - wonderswan"]),
    ("wonderswancolor", &["bandai - wonderswan color"]),
    ("lynx", &["atari - atari lynx", "atari - lynx"]),
    ("jaguar", &["atari - atari jaguar", "atari - jaguar"]),
    (
        "jaguarcd",
        &["atari - atari jaguar cd", "atari - jaguar cd"],
    ),
    ("atari2600", &["atari - atari 2600", "atari - 2600"]),
    ("atari5200", &["atari - atari 5200", "atari - 5200"]),
    ("atari7800", &["atari - atari 7800", "atari - 7800"]),
    ("atarist", &["atari - atari st", "atari - st"]),
    ("atari800", &["atari - 8-bit"]),
    ("colecovision", &["coleco - colecovision"]),
    ("intellivision", &["mattel - intellivision"]),
    ("vectrex", &["gce - vectrex"]),
    ("odyssey2", &["magnavox - odyssey 2"]),
    ("channelf", &["fairchild - channel f"]),
    ("astrocade", &["bally - astrocade"]),
    ("arcadia", &["emerson - arcadia 2001"]),
    ("supervision", &["watara - supervision"]),
    ("megaduck", &["welback - mega duck"]),
    ("gamate", &["bit corporation - gamate"]),
    ("vc4000", &["interton - vc 4000"]),
    ("scv", &["epoch - super cassette vision"]),
    ("crvision", &["vtech - creativision"]),
    ("vsmile", &["vtech - v.smile"]),
    ("3do", &["panasonic - 3do", "the 3do company - 3do"]),
    ("cdi", &["philips - cd-i"]),
    ("amigacd32", &["commodore - amiga cd32"]),
    ("amigacdtv", &["commodore - amiga cdtv"]),
    ("msx", &["microsoft - msx"]),
    ("msx2", &["microsoft - msx2"]),
    ("xbox", &["microsoft - xbox"]),
    ("xbox360", &["microsoft - xbox 360"]),
    ("c64", &["commodore - commodore 64", "commodore - 64"]),
    ("vic20", &["commodore - vic-20"]),
    ("plus4", &["commodore - plus-4", "commodore - plus/4"]),
    ("amiga", &["commodore - amiga"]),
    ("zxspectrum", &["sinclair - zx spectrum"]),
    ("zx81", &["sinclair - zx 81", "sinclair - zx81"]),
    ("amstradcpc", &["amstrad - cpc"]),
    ("apple2", &["apple - ii"]),
    ("apple2gs", &["apple - iigs"]),
    ("dos", &["ibm - pc and compatibles"]),
    ("x68000", &["sharp - x68000"]),
    ("x1", &["sharp - x1"]),
    ("fmtowns", &["fujitsu - fm towns"]),
    ("fm7", &["fujitsu - fm-7"]),
    ("gp32", &["gamepark - gp32"]),
    ("arduboy", &["arduboy inc - arduboy"]),
    ("mame", &["mame"]),
    ("fbneo", &["fbneo", "finalburn neo"]),
];

/// A model: the folder of each system.
pub struct Preset {
    pub id: &'static str,
    /// Other names the same model goes by (a front end made from another).
    pub aliases: &'static [&'static str],
    pub name: &'static str,
    pub folders: &'static [(&'static str, &'static str)],
}

/// Batocera: the `systems` page of its wiki (the short name of the system
/// is the folder of `/userdata/roms`).
const BATOCERA: &[(&str, &str)] = &[
    ("nes", "nes"),
    ("fds", "fds"),
    ("snes", "snes"),
    ("sufami", "sufami"),
    ("satellaview", "satellaview"),
    ("n64", "n64"),
    ("n64dd", "n64dd"),
    ("gb", "gb"),
    ("gbc", "gbc"),
    ("gba", "gba"),
    ("nds", "nds"),
    ("3ds", "3ds"),
    ("gamecube", "gamecube"),
    ("wii", "wii"),
    ("wiiu", "wiiu"),
    ("virtualboy", "virtualboy"),
    ("pokemini", "pokemini"),
    ("gameandwatch", "gameandwatch"),
    ("mastersystem", "mastersystem"),
    ("megadrive", "megadrive"),
    ("gamegear", "gamegear"),
    ("sg1000", "sg1000"),
    ("sega32x", "sega32x"),
    ("segacd", "megacd"),
    ("saturn", "saturn"),
    ("dreamcast", "dreamcast"),
    ("pico", "pico"),
    ("psx", "psx"),
    ("ps2", "ps2"),
    ("ps3", "ps3"),
    ("psp", "psp"),
    ("psvita", "psvita"),
    ("pcengine", "pcengine"),
    ("pcenginecd", "pcenginecd"),
    ("supergrafx", "supergrafx"),
    ("pcfx", "pcfx"),
    ("pc88", "pc88"),
    ("pc98", "pc98"),
    ("neogeo", "neogeo"),
    ("neogeocd", "neogeocd"),
    ("ngp", "ngp"),
    ("ngpc", "ngpc"),
    ("wonderswan", "wswan"),
    ("wonderswancolor", "wswanc"),
    ("lynx", "lynx"),
    ("jaguar", "jaguar"),
    ("jaguarcd", "jaguarcd"),
    ("atari2600", "atari2600"),
    ("atari5200", "atari5200"),
    ("atari7800", "atari7800"),
    ("atarist", "atarist"),
    ("atari800", "atari800"),
    ("colecovision", "colecovision"),
    ("intellivision", "intellivision"),
    ("vectrex", "vectrex"),
    ("odyssey2", "odyssey2"),
    ("channelf", "channelf"),
    ("astrocade", "astrocade"),
    ("arcadia", "arcadia"),
    ("supervision", "supervision"),
    ("megaduck", "megaduck"),
    ("gamate", "gamate"),
    ("vc4000", "vc4000"),
    ("scv", "scv"),
    ("crvision", "crvision"),
    ("vsmile", "vsmile"),
    ("3do", "3do"),
    ("cdi", "cdi"),
    ("amigacd32", "amigacd32"),
    ("amigacdtv", "amigacdtv"),
    ("msx", "msx1"),
    ("msx2", "msx2"),
    ("xbox", "xbox"),
    ("xbox360", "xbox360"),
    ("c64", "c64"),
    ("vic20", "c20"),
    ("plus4", "cplus4"),
    ("amiga", "amiga500"),
    ("zxspectrum", "zxspectrum"),
    ("zx81", "zx81"),
    ("amstradcpc", "amstradcpc"),
    ("apple2", "apple2"),
    ("apple2gs", "apple2gs"),
    ("dos", "dos"),
    ("x68000", "x68000"),
    ("x1", "x1"),
    ("fmtowns", "fmtowns"),
    ("fm7", "fm7"),
    ("gp32", "gp32"),
    ("arduboy", "arduboy"),
    ("mame", "mame"),
    ("fbneo", "fbneo"),
];

/// ES-DE: the systems table of its user guide.
const ESDE: &[(&str, &str)] = &[
    ("nes", "nes"),
    ("fds", "fds"),
    ("snes", "snes"),
    ("n64", "n64"),
    ("gb", "gb"),
    ("gbc", "gbc"),
    ("gba", "gba"),
    ("nds", "nds"),
    ("3ds", "n3ds"),
    ("gamecube", "gc"),
    ("wii", "wii"),
    ("wiiu", "wiiu"),
    ("virtualboy", "virtualboy"),
    ("mastersystem", "mastersystem"),
    ("megadrive", "megadrive"),
    ("gamegear", "gamegear"),
    ("sg1000", "sg-1000"),
    ("sega32x", "sega32x"),
    ("segacd", "segacd"),
    ("saturn", "saturn"),
    ("dreamcast", "dreamcast"),
    ("psx", "psx"),
    ("ps2", "ps2"),
    ("psp", "psp"),
    ("psvita", "psvita"),
    ("pcengine", "pcengine"),
    ("pcenginecd", "pcenginecd"),
    ("supergrafx", "supergrafx"),
    ("neogeo", "neogeo"),
    ("neogeocd", "neogeocd"),
    ("ngp", "ngp"),
    ("ngpc", "ngpc"),
    ("wonderswan", "wonderswan"),
    ("wonderswancolor", "wonderswancolor"),
    ("atari2600", "atari2600"),
    ("atari5200", "atari5200"),
    ("atari7800", "atari7800"),
    ("lynx", "atarilynx"),
    ("jaguar", "atarijaguar"),
    ("atarist", "atarist"),
    ("colecovision", "colecovision"),
    ("intellivision", "intellivision"),
    ("vectrex", "vectrex"),
    ("odyssey2", "odyssey2"),
    ("channelf", "channelf"),
    ("3do", "3do"),
    ("msx", "msx"),
    ("msx2", "msx2"),
    ("c64", "c64"),
    ("vic20", "vic20"),
    ("plus4", "plus4"),
    ("amiga", "amiga"),
    ("zxspectrum", "zxspectrum"),
    ("zx81", "zx81"),
    ("amstradcpc", "amstradcpc"),
    ("apple2", "apple2"),
    ("dos", "dos"),
    ("x68000", "x68000"),
    ("pokemini", "pokemini"),
    ("xbox", "xbox"),
    ("mame", "mame"),
    ("fbneo", "fbneo"),
];

/// MinUI: the folders of the `Roms` of its base and extras skeletons (the
/// name between the parentheses is what picks the emulator, so the whole
/// folder name is used).
const MINUI: &[(&str, &str)] = &[
    ("gb", "Game Boy (GB)"),
    ("gbc", "Game Boy Color (GBC)"),
    ("gba", "Game Boy Advance (GBA)"),
    ("nes", "Nintendo Entertainment System (FC)"),
    ("megadrive", "Sega Genesis (MD)"),
    ("psx", "Sony PlayStation (PS)"),
    ("snes", "Super Nintendo Entertainment System (SFC)"),
    ("ngpc", "Neo Geo Pocket Color (NGPC)"),
    ("pokemini", "Pokémon mini (PKM)"),
    ("gamegear", "Sega Game Gear (GG)"),
    ("mastersystem", "Sega Master System (SMS)"),
    ("pcengine", "TurboGrafx-16 (PCE)"),
    ("virtualboy", "Virtual Boy (VB)"),
];

/// Arch R: the "System folders" table of its documentation, and the names
/// under it (the table is a part of the 125 systems; the whole list is
/// `/usr/share/archr/systems.cfg` on the device).
const ARCHR: &[(&str, &str)] = &[
    ("nes", "nes"),
    ("snes", "snes"),
    ("n64", "n64"),
    ("gb", "gb"),
    ("gbc", "gbc"),
    ("gba", "gba"),
    ("nds", "nds"),
    ("megadrive", "megadrive"),
    ("mastersystem", "mastersystem"),
    ("gamegear", "gamegear"),
    ("segacd", "segacd"),
    ("sega32x", "sega32x"),
    ("saturn", "saturn"),
    ("dreamcast", "dreamcast"),
    ("psx", "psx"),
    ("psp", "psp"),
    ("pcengine", "pcengine"),
    ("pcenginecd", "pcenginecd"),
    ("supergrafx", "sgfx"),
    ("neogeo", "neogeo"),
    ("fbneo", "fbneo"),
    ("mame", "mame"),
    ("atari2600", "atari2600"),
    ("lynx", "atarilynx"),
    ("jaguar", "atarijaguar"),
    ("wonderswan", "wonderswan"),
    ("wonderswancolor", "wonderswancolor"),
    ("ngp", "ngp"),
    ("ngpc", "ngpc"),
    ("dos", "pc"),
    ("colecovision", "coleco"),
    ("odyssey2", "odyssey"),
    ("pc88", "pc88"),
    ("pc98", "pc98"),
];

pub const PRESETS: &[Preset] = &[
    Preset {
        id: "batocera",
        // RetroBat's page lists the same folders; Knulli is made from Batocera.
        aliases: &["retrobat", "knulli"],
        name: "Batocera",
        folders: BATOCERA,
    },
    Preset {
        id: "esde",
        // RetroDECK follows ES-DE's structure.
        aliases: &["retrodeck"],
        name: "ES-DE",
        folders: ESDE,
    },
    Preset {
        id: "minui",
        aliases: &[],
        name: "MinUI",
        folders: MINUI,
    },
    Preset {
        id: "archr",
        aliases: &["arch-r"],
        name: "Arch R",
        folders: ARCHR,
    },
];

fn preset(id: &str) -> Option<&'static Preset> {
    let id = id.trim();
    PRESETS.iter().find(|p| {
        p.id.eq_ignore_ascii_case(id) || p.aliases.iter().any(|a| a.eq_ignore_ascii_case(id))
    })
}

/// The system of a DAT's name (a key of the list), by its beginning.
pub fn system_of(dat_name: &str) -> Option<&'static str> {
    let n = dat_name.replace("&amp;", "&").to_lowercase();
    let n = n.trim();
    SYSTEMS
        .iter()
        .flat_map(|(k, ps)| ps.iter().map(move |p| (*k, *p)))
        .filter(|(_, p)| {
            n.starts_with(p)
                && n[p.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| !c.is_alphanumeric())
        })
        .max_by_key(|(_, p)| p.len())
        .map(|(k, _)| k)
}

/// The folders a model gives: for the systems of the list, and for the
/// beginnings of DAT names a person wrote.
#[derive(Default)]
pub struct Mapping {
    by_system: HashMap<String, String>,
    by_name: Vec<(String, String)>,
}

impl Mapping {
    pub fn folder(&self, dat_name: &str) -> Option<String> {
        let n = dat_name.replace("&amp;", "&").to_lowercase();
        if let Some((_, f)) = self
            .by_name
            .iter()
            .filter(|(p, _)| n.starts_with(p))
            .max_by_key(|(p, _)| p.len())
        {
            return Some(f.clone());
        }
        self.by_system.get(system_of(dat_name)?).cloned()
    }

    pub fn is_empty(&self) -> bool {
        self.by_system.is_empty() && self.by_name.is_empty()
    }

    fn add_preset(&mut self, p: &Preset) {
        for (k, f) in p.folders {
            self.by_system.insert((*k).into(), (*f).into());
        }
    }
}

/// A model from its spec: empty (none), the id of one of [`PRESETS`], or the
/// path of a JSON file of the person's. `romFrontendFile` /
/// `romFrontendBad` / `romFrontendUnknown` as text keys.
pub fn load(spec: &str) -> Result<Mapping, String> {
    let spec = spec.trim();
    let mut m = Mapping::default();
    if spec.is_empty() {
        return Ok(m);
    }
    if let Some(p) = preset(spec) {
        m.add_preset(p);
        return Ok(m);
    }
    let text = std::fs::read_to_string(spec).map_err(|_| "romFrontendFile".to_string())?;
    let v: serde_json::Value = serde_json::from_str(&text).map_err(|_| "romFrontendBad")?;
    if let Some(base) = v.get("extends").and_then(|b| b.as_str()) {
        let p = preset(base).ok_or("romFrontendUnknown")?;
        m.add_preset(p);
    }
    let systems = v.get("systems").and_then(|s| s.as_object());
    if v.get("extends").is_none() && systems.is_none() {
        return Err("romFrontendBad".into());
    }
    for (k, f) in systems.into_iter().flatten() {
        let Some(f) = f.as_str() else {
            return Err("romFrontendBad".into());
        };
        if SYSTEMS.iter().any(|(s, _)| s.eq_ignore_ascii_case(k)) {
            m.by_system.insert(k.to_lowercase(), f.to_string());
        } else {
            m.by_name.push((k.to_lowercase(), f.to_string()));
        }
    }
    Ok(m)
}

/// The folder of a DAT's system by a model's spec, kept after its first
/// reading (a name pattern asks for it once for every file).
pub fn folder_of(spec: &str, dat_name: &str) -> Option<String> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<Mapping>>>> = OnceLock::new();
    if spec.trim().is_empty() {
        return None;
    }
    let cache = CACHE.get_or_init(Default::default);
    let m = {
        let mut c = cache.lock().ok()?;
        match c.get(spec) {
            Some(m) => m.clone(),
            None => {
                let m = Arc::new(load(spec).unwrap_or_default());
                c.insert(spec.to_string(), m.clone());
                m
            }
        }
    };
    m.folder(dat_name)
}

/// What a spec's problem is, if it has one (for telling the person before
/// they run).
pub fn check(spec: &str) -> Result<(), String> {
    load(spec).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dat_names_are_told_as_systems_by_their_beginning() {
        let s = |n| system_of(n);
        assert_eq!(
            s("Nintendo - Game Boy Advance (Parent-Clone) (20261129-051312)"),
            Some("gba")
        );
        assert_eq!(s("Nintendo - Game Boy Color"), Some("gbc"));
        assert_eq!(s("Nintendo - Game Boy"), Some("gb"));
        assert_eq!(s("Nintendo - Game &amp; Watch"), Some("gameandwatch"));
        assert_eq!(s("Nintendo - Wii U (Digital) (CDN)"), Some("wiiu"));
        assert_eq!(s("Nintendo - Wii (Digital) (CDN)"), Some("wii"));
        assert_eq!(
            s("Sony - PlayStation Portable (PSN) (Decrypted)"),
            Some("psp")
        );
        assert_eq!(s("Sony - PlayStation 3 (PSN) (DLC)"), Some("ps3"));
        assert_eq!(s("Sony - PlayStation"), Some("psx"));
        assert_eq!(s("Sega - Mega Drive - Genesis"), Some("megadrive"));
        assert_eq!(
            s("NEC - PC Engine CD &amp; TurboGrafx CD"),
            Some("pcenginecd")
        );
        assert_eq!(s("NEC - PC Engine - TurboGrafx-16"), Some("pcengine"));
        assert_eq!(s("Apple - IIGS (WOZ)"), Some("apple2gs"));
        assert_eq!(s("Apple - II (WOZ)"), Some("apple2"));
        assert_eq!(s("Microsoft - MSX2"), Some("msx2"));
        assert_eq!(s("Nintendo - Nintendo 64DD"), Some("n64dd"));
        assert_eq!(s("Nintendo - Nintendo 64 (BigEndian)"), Some("n64"));
        assert_eq!(s("Totally - Unknown System"), None);
        // The next word must not run on: "Game Boy" is not "Game Boyz".
        assert_eq!(s("Nintendo - Game Boyz"), None);
    }

    #[test]
    fn the_models_give_the_folders_their_sources_say() {
        let f = |p: &str, n: &str| folder_of(p, n);
        let gba = "Nintendo - Game Boy Advance (Parent-Clone)";
        assert_eq!(f("batocera", gba).as_deref(), Some("gba"));
        assert_eq!(
            f("batocera", "Sega - Mega Drive - Genesis").as_deref(),
            Some("megadrive")
        );
        assert_eq!(
            f("batocera", "Bandai - WonderSwan Color").as_deref(),
            Some("wswanc")
        );
        assert_eq!(
            f("esde", "Nintendo - Nintendo GameCube").as_deref(),
            Some("gc")
        );
        assert_eq!(f("minui", gba).as_deref(), Some("Game Boy Advance (GBA)"));
        assert_eq!(
            f("minui", "Sega - Dreamcast"),
            None,
            "the model has no such system"
        );
        // Front ends made from another, and a model that is a part of a list.
        assert_eq!(
            f("retrodeck", "Nintendo - Nintendo GameCube").as_deref(),
            Some("gc")
        );
        assert_eq!(
            f("Knulli", "Sega - Mega-CD - Sega CD").as_deref(),
            Some("megacd")
        );
        assert_eq!(
            f("archr", "Atari - Atari Lynx (LNX)").as_deref(),
            Some("atarilynx")
        );
        assert_eq!(f("archr", "Sony - PlayStation 2"), None);
        assert_eq!(f("", gba), None);
    }

    #[test]
    fn a_person_makes_a_model_that_extends_another() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("mine.json");
        std::fs::write(
            &p,
            r#"{"extends":"batocera","systems":{"gba":"GBA","Sega - Mega Drive":"Genesis","Sega - Dreamcast (Dev":"DC dev"}}"#,
        )
        .unwrap();
        let spec = p.to_str().unwrap();
        let m = load(spec).unwrap();
        assert_eq!(
            m.folder("Nintendo - Game Boy Advance").as_deref(),
            Some("GBA")
        );
        assert_eq!(
            m.folder("Sega - Mega Drive - Genesis").as_deref(),
            Some("Genesis")
        );
        assert_eq!(
            m.folder("Sega - Dreamcast (Development Kit Hard Drives)")
                .as_deref(),
            Some("DC dev")
        );
        assert_eq!(
            m.folder("Nintendo - Game Boy").as_deref(),
            Some("gb"),
            "from the model it extends"
        );
        std::fs::write(&p, "not json").unwrap();
        assert_eq!(load(spec).err().as_deref(), Some("romFrontendBad"));
        assert_eq!(
            load("/no/such/file.json").err().as_deref(),
            Some("romFrontendFile")
        );
        std::fs::write(&p, r#"{"extends":"nobody"}"#).unwrap();
        assert_eq!(load(spec).err().as_deref(), Some("romFrontendUnknown"));
    }
}
