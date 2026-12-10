//! What the command line says, in Portuguese, English or Spanish: its own
//! messages ([`CLI`]) and the page's texts (`src/lib/i18n.ts`, read at
//! build time), with counts in brackets made singular or plural as the
//! page does (`{n} arquivo(s)`, `[tem|têm]`).

use std::sync::atomic::{AtomicU8, Ordering};

mod page {
    include!(concat!(env!("OUT_DIR"), "/texts.rs"));
}

/// 0 Portuguese, 1 English, 2 Spanish.
static LANG: AtomicU8 = AtomicU8::new(1);

/// The language for the rest of the run: `pt`, `en` or `es`.
pub fn set_lang(lang: &str) {
    LANG.store(
        match lang {
            "pt" => 0,
            "es" => 2,
            _ => 1,
        },
        Ordering::Relaxed,
    );
}

/// Tests that change the language take turns.
#[cfg(test)]
pub static TEST_LANG: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn lang() -> &'static str {
    ["pt", "en", "es"][LANG.load(Ordering::Relaxed) as usize]
}

/// The language asked for, else the options', else the system's.
pub fn pick_lang(asked: Option<&str>, settings: Option<&serde_json::Value>) -> &'static str {
    use renome_services::options::ui_lang;
    asked
        .and_then(ui_lang)
        .or_else(|| {
            settings
                .and_then(|s| s.get("lang")?.as_str())
                .and_then(ui_lang)
        })
        // As the window's first run picks it.
        .or_else(|| ui_lang(&renome_services::system_language()))
        .unwrap_or("en")
}

/// The command line's own messages: key, then Portuguese, English,
/// Spanish.
const CLI: &[(&str, [&str; 3])] = &[
    (
        "argRomCollection",
        [
            "Usa uma coleção salva na janela (\"Minhas coleções\"): o DAT, as escolhas e a pasta dela",
            "Uses a collection saved in the window (\"My collections\"): its DAT, choices and folder",
            "Usa una colección guardada en la ventana (\"Mis colecciones\"): su DAT, sus elecciones y su carpeta",
        ],
    ),
    (
        "argRomNoSavedChoice",
        [
            "Não usa a escolha de jogos guardada para o DAT (todas as versões, salvo o que for pedido aqui)",
            "Does not use the choice of games kept for the DAT (every version, unless asked here)",
            "No usa la elección de juegos guardada para el DAT (todas las versiones, salvo lo pedido aquí)",
        ],
    ),
    (
        "romNoCollection",
        [
            "Não há coleção salva chamada \"{name}\"",
            "There is no saved collection called \"{name}\"",
            "No hay una colección guardada llamada \"{name}\"",
        ],
    ),
    (
        "romLibraryPicked",
        [
            "DAT da biblioteca: {path}",
            "Library DAT: {path}",
            "DAT de la biblioteca: {path}",
        ],
    ),
    (
        "romLibraryChoose",
        [
            "Mais de um DAT da biblioteca reconhece estes arquivos; escolha um com --dat:{list}",
            "More than one library DAT knows these files; pick one with --dat:{list}",
            "Más de un DAT de la biblioteca reconoce estos archivos; elija uno con --dat:{list}",
        ],
    ),
    (
        "romLibraryMixed",
        [
            "Os arquivos são de sistemas diferentes; examine cada sistema com seu --dat:{list}",
            "The files are of different systems; examine each system with its --dat:{list}",
            "Los archivos son de sistemas distintos; examine cada sistema con su --dat:{list}",
        ],
    ),
    (
        "romLibraryNone",
        [
            "Nenhum DAT da biblioteca reconhece estes arquivos; informe um com --dat",
            "No library DAT knows these files; give one with --dat",
            "Ningún DAT de la biblioteca reconoce estos archivos; indique uno con --dat",
        ],
    ),
    (
        "cmdRomLibrary",
        [
            "A biblioteca de DATs do programa (a mesma da janela)",
            "The program's DAT library (the window's own)",
            "La biblioteca de DAT del programa (la misma de la ventana)",
        ],
    ),
    (
        "cmdRomLibraryList",
        [
            "Lista os DATs da biblioteca",
            "Lists the library's DATs",
            "Lista los DAT de la biblioteca",
        ],
    ),
    (
        "cmdRomLibraryAdd",
        [
            "Adiciona DATs (arquivos, pastas, zips): uma cópia fica na pasta do programa",
            "Adds DATs (files, folders, zips): a copy is kept in the program's folder",
            "Añade DAT (archivos, carpetas, zips): una copia queda en la carpeta del programa",
        ],
    ),
    (
        "cmdRomLibraryRemove",
        [
            "Tira DATs da biblioteca (a cópia do programa vai junto)",
            "Takes DATs out of the library (the program's copy goes too)",
            "Quita DAT de la biblioteca (la copia del programa también)",
        ],
    ),
    (
        "argRomKeepAll",
        [
            "Guarda também as versões mais antigas do mesmo DAT",
            "Also keeps older versions of the same DAT",
            "Guarda también las versiones más antiguas del mismo DAT",
        ],
    ),
    (
        "cmdRomCollections",
        [
            "Lista as coleções salvas e como foi o último exame",
            "Lists the saved collections and how their last exam came out",
            "Lista las colecciones guardadas y cómo salió su último examen",
        ],
    ),
    (
        "romLibraryAdded",
        [
            "{added} DAT(s) adicionados, {replaced} no lugar de versões antigas, {skipped} ignorados ({older} mais antigos que os da biblioteca)",
            "{added} DAT(s) added, {replaced} in place of older versions, {skipped} skipped ({older} older than the library's)",
            "{added} DAT añadidos, {replaced} en lugar de versiones antiguas, {skipped} ignorados ({older} más antiguos que los de la biblioteca)",
        ],
    ),
    (
        "romLibraryRemoved",
        [
            "Tirado da biblioteca: {path}",
            "Taken out of the library: {path}",
            "Quitado de la biblioteca: {path}",
        ],
    ),
    (
        "romLibraryNotIn",
        [
            "Este DAT não está na biblioteca: {path}",
            "This DAT is not in the library: {path}",
            "Este DAT no está en la biblioteca: {path}",
        ],
    ),
    (
        "romLibraryEmpty",
        [
            "A biblioteca de DATs está vazia",
            "The DAT library is empty",
            "La biblioteca de DAT está vacía",
        ],
    ),
    (
        "romCollectionsNone",
        [
            "Nenhuma coleção salva",
            "No saved collections",
            "Ninguna colección guardada",
        ],
    ),
    (
        "romCollectionLine",
        [
            "{name}: {dat}, {folder}",
            "{name}: {dat}, {folder}",
            "{name}: {dat}, {folder}",
        ],
    ),
    (
        "romCollectionExam",
        [
            "  último exame {date}: {complete} de {games} completos, {partial} parciais, {unknown} desconhecidos",
            "  last exam {date}: {complete} of {games} complete, {partial} partial, {unknown} unknown",
            "  último examen {date}: {complete} de {games} completos, {partial} parciales, {unknown} desconocidos",
        ],
    ),
    (
        "argRomNoUntrim",
        [
            "Não completa as ROMs cortadas (o cartão: \"Completar ROMs cortadas\" desligado)",
            "Does not restore trimmed ROMs (the card's \"Restore trimmed ROMs\" off)",
            "No completa las ROM recortadas (la tarjeta: \"Completar ROMs recortadas\" apagado)",
        ],
    ),
    (
        "argRomUnswap",
        [
            "Põe os bytes das ROMs de N64 na ordem do DAT",
            "Puts the bytes of N64 ROMs in the DAT's order",
            "Pone los bytes de las ROM de N64 en el orden del DAT",
        ],
    ),
    (
        "argRomNoUnheader",
        [
            "Não tira o cabeçalho quando o DAT é sem cabeçalho",
            "Does not remove the header when the DAT is headerless",
            "No quita la cabecera cuando el DAT es sin cabecera",
        ],
    ),
    (
        "argRomOneGame",
        [
            "Um jogo por título: só a melhor versão de cada família (1G1R)",
            "One game per title: only the best version of each family (1G1R)",
            "Un juego por título: solo la mejor versión de cada familia (1G1R)",
        ],
    ),
    (
        "argRomRegion",
        [
            "Região preferida, na ordem dada (repita para mais de uma)",
            "A preferred region, in the order given (repeat for more)",
            "Región preferida, en el orden dado (repita para más de una)",
        ],
    ),
    (
        "argRomOutsideRegions",
        [
            "Com --one-game: fica também a melhor versão das famílias só de outras regiões",
            "With --one-game: also keeps the best version of families only from other regions",
            "Con --one-game: también queda la mejor versión de las familias solo de otras regiones",
        ],
    ),
    (
        "argRomOnlyRegion",
        [
            "Só as versões desta região (repita para mais de uma)",
            "Only the versions of this region (repeat for more)",
            "Solo las versiones de esta región (repita para más de una)",
        ],
    ),
    (
        "argRomLanguage",
        [
            "Idioma preferido (código como en, pt), na ordem dada",
            "A preferred language (a code like en, pt), in the order given",
            "Idioma preferido (un código como en, es), en el orden dado",
        ],
    ),
    (
        "argRomLeaveOut",
        [
            "Deixa de fora um tipo de versão (beta, demo, hack…; repita)",
            "Leaves out a kind of version (beta, demo, hack…; repeat)",
            "Deja fuera un tipo de versión (beta, demo, hack…; repita)",
        ],
    ),
    (
        "argRomCriteria",
        [
            "Ordem dos critérios da escolha, separados por vírgula (goodDump, official, region, language, revision, primary, original, verified, parent)",
            "The order of the choice's criteria, separated by commas (goodDump, official, region, language, revision, primary, original, verified, parent)",
            "Orden de los criterios de la elección, separados por comas (goodDump, official, region, language, revision, primary, original, verified, parent)",
        ],
    ),
    (
        "argRomPack",
        [
            "Junta em um compactado os jogos com todos os arquivos (zip, zip-zstd, 7z ou folders; sem valor: zip)",
            "Packs the games with all their files into one archive (zip, zip-zstd, 7z or folders; no value: zip)",
            "Junta en un comprimido los juegos con todos sus archivos (zip, zip-zstd, 7z o folders; sin valor: zip)",
        ],
    ),
    (
        "about",
        [
            "Renomeia arquivos em lote com as regras do Renome, pelo terminal.",
            "Batch-renames files with Renome's rules, from the terminal.",
            "Renombra archivos en lote con las reglas de Renome, desde el terminal.",
        ],
    ),
    (
        "cmdPreview",
        [
            "Mostra os nomes novos, sem mudar nada",
            "Shows the new names, changing nothing",
            "Muestra los nombres nuevos, sin cambiar nada",
        ],
    ),
    (
        "cmdApply",
        [
            "Renomeia (ou move, ou copia) os arquivos",
            "Renames (or moves, or copies) the files",
            "Renombra (o mueve, o copia) los archivos",
        ],
    ),
    (
        "cmdUndo",
        [
            "Desfaz uma renomeação do Histórico (a última, sem ID)",
            "Undoes a rename from the History (the last one, without an ID)",
            "Deshace un renombrado del Historial (el último, sin ID)",
        ],
    ),
    (
        "cmdHistory",
        [
            "Lista, mostra ou apaga entradas do Histórico",
            "Lists, shows or deletes History entries",
            "Lista, muestra o borra entradas del Historial",
        ],
    ),
    (
        "cmdSets",
        [
            "Conjuntos de regras salvos",
            "Saved rule sets",
            "Conjuntos de reglas guardados",
        ],
    ),
    (
        "cmdRules",
        [
            "Lista as regras, ou as opções de uma regra",
            "Lists the rules, or a rule's options",
            "Lista las reglas, o las opciones de una regla",
        ],
    ),
    (
        "cmdOptions",
        [
            "Lê e muda as Opções",
            "Reads and changes the Options",
            "Lee y cambia las Opciones",
        ],
    ),
    (
        "cmdKeys",
        [
            "Chaves e contas dos serviços (no chaveiro do sistema)",
            "Service keys and accounts (in the system's password store)",
            "Claves y cuentas de los servicios (en el almacén de contraseñas del sistema)",
        ],
    ),
    (
        "cmdCache",
        [
            "Respostas dos catálogos guardadas",
            "Kept catalogue answers",
            "Respuestas de los catálogos guardadas",
        ],
    ),
    (
        "cmdCompletions",
        [
            "Escreve o complemento com Tab para um shell",
            "Writes Tab completion for a shell",
            "Escribe el completado con Tab para un shell",
        ],
    ),
    (
        "argPaths",
        [
            "Arquivos e pastas (as pastas entram com as subpastas)",
            "Files and folders (folders come with their subfolders)",
            "Archivos y carpetas (las carpetas entran con sus subcarpetas)",
        ],
    ),
    (
        "argEmptyPath",
        ["caminho vazio", "empty path", "ruta vacía"],
    ),
    (
        "argRule",
        [
            "Uma regra: TIPO:opção=valor,… (repetível, na ordem dada; veja renome-cli rules)",
            "A rule: TYPE:option=value,… (repeatable, in the order given; see renome-cli rules)",
            "Una regla: TIPO:opción=valor,… (repetible, en el orden dado; vea renome-cli rules)",
        ],
    ),
    (
        "argSet",
        [
            "Um conjunto de regras salvo, pelo nome",
            "A saved rule set, by name",
            "Un conjunto de reglas guardado, por nombre",
        ],
    ),
    (
        "argRules",
        [
            "Regras de um arquivo JSON, como a janela exporta (- lê da entrada)",
            "Rules from a JSON file, as the window exports them (- reads stdin)",
            "Reglas de un archivo JSON, como las exporta la ventana (- lee la entrada)",
        ],
    ),
    (
        "argSaved",
        [
            "As regras que a janela lembrou",
            "The rules the window remembered",
            "Las reglas que recordó la ventana",
        ],
    ),
    (
        "argFilter",
        [
            "Filtro da lista (nomes, >40MB, =2024, <7d, folder:…): só o que ele mostra é renomeado",
            "List filter (names, >40MB, =2024, <7d, folder:…): only what it shows is renamed",
            "Filtro de la lista (nombres, >40MB, =2024, <7d, folder:…): solo se renombra lo que muestra",
        ],
    ),
    (
        "argSort",
        [
            "Ordem dos arquivos (a numeração a segue)",
            "Order of the files (numbering follows it)",
            "Orden de los archivos (la numeración lo sigue)",
        ],
    ),
    (
        "argDesc",
        ["Ordem decrescente", "Descending order", "Orden descendente"],
    ),
    (
        "argHidden",
        [
            "Inclui arquivos ocultos",
            "Includes hidden files",
            "Incluye archivos ocultos",
        ],
    ),
    (
        "argNoRecursive",
        [
            "Sem as subpastas",
            "Without subfolders",
            "Sin las subcarpetas",
        ],
    ),
    (
        "argFolders",
        [
            "As pastas dadas entram elas mesmas, para renomeá-las",
            "The given folders themselves, to rename them",
            "Las carpetas dadas entran ellas mismas, para renombrarlas",
        ],
    ),
    (
        "argName",
        [
            "Dá um nome à mão: CAMINHO=NOME (repetível)",
            "Gives a name by hand: PATH=NAME (repeatable)",
            "Da un nombre a mano: RUTA=NOMBRE (repetible)",
        ],
    ),
    (
        "argTo",
        [
            "Move para esta pasta",
            "Moves into this folder",
            "Mueve a esta carpeta",
        ],
    ),
    (
        "argCopy",
        [
            "Com --to: copia em vez de mover",
            "With --to: copies instead of moving",
            "Con --to: copia en vez de mover",
        ],
    ),
    (
        "argMoveUnidentified",
        [
            "Com --to e a regra de filmes ou de séries: envia também os vídeos que o TMDB não identificou (senão ficam onde estão)",
            "With --to and the movie or series rule: also sends the videos TMDB did not identify (otherwise they stay where they are)",
            "Con --to y la regla de películas o de series: envía también los vídeos que TMDB no identificó (si no, se quedan donde están)",
        ],
    ),
    (
        "argYes",
        [
            "Não pergunta antes de renomear",
            "Does not ask before renaming",
            "No pregunta antes de renombrar",
        ],
    ),
    (
        "argStrict",
        [
            "Não renomeia nada se sobrar algum conflito",
            "Renames nothing when any conflict is left",
            "No renombra nada si queda algún conflicto",
        ],
    ),
    (
        "argAll",
        [
            "Lista também os arquivos que não mudam",
            "Also lists the files that do not change",
            "Lista también los archivos que no cambian",
        ],
    ),
    (
        "argCsv",
        [
            "Salva a lista num CSV (Exportar lista)",
            "Saves the list as CSV (Export list)",
            "Guarda la lista en un CSV (Exportar lista)",
        ],
    ),
    (
        "argJson",
        [
            "Saída em JSON, para scripts",
            "JSON output, for scripts",
            "Salida en JSON, para scripts",
        ],
    ),
    (
        "argLang",
        [
            "Idioma: pt, en ou es",
            "Language: pt, en or es",
            "Idioma: pt, en o es",
        ],
    ),
    (
        "argColor",
        [
            "Cores: auto, always ou never",
            "Colours: auto, always or never",
            "Colores: auto, always o never",
        ],
    ),
    (
        "argQuiet",
        ["Só os erros", "Errors only", "Solo los errores"],
    ),
    (
        "argId",
        [
            "ID da entrada (veja renome-cli history)",
            "Entry ID (see renome-cli history)",
            "ID de la entrada (vea renome-cli history)",
        ],
    ),
    (
        "argRuleType",
        ["Tipo de regra", "Rule type", "Tipo de regla"],
    ),
    (
        "argShell",
        [
            "bash, zsh, fish, powershell ou elvish",
            "bash, zsh, fish, powershell or elvish",
            "bash, zsh, fish, powershell o elvish",
        ],
    ),
    (
        "histList",
        [
            "Lista as entradas",
            "Lists the entries",
            "Lista las entradas",
        ],
    ),
    (
        "histShow",
        [
            "Mostra o que uma entrada renomeou",
            "Shows what an entry renamed",
            "Muestra lo que renombró una entrada",
        ],
    ),
    (
        "histDelete",
        [
            "Apaga uma entrada (os arquivos ficam como estão)",
            "Deletes an entry (files stay as they are)",
            "Borra una entrada (los archivos quedan como están)",
        ],
    ),
    (
        "histClear",
        [
            "Apaga todo o Histórico",
            "Deletes the whole History",
            "Borra todo el Historial",
        ],
    ),
    (
        "setsList",
        [
            "Lista os conjuntos",
            "Lists the sets",
            "Lista los conjuntos",
        ],
    ),
    (
        "setsShow",
        [
            "Mostra as regras de um conjunto",
            "Shows a set's rules",
            "Muestra las reglas de un conjunto",
        ],
    ),
    (
        "setsSave",
        [
            "Salva as regras dadas (-r, --set, --rules, --saved) como um conjunto",
            "Saves the given rules (-r, --set, --rules, --saved) as a set",
            "Guarda las reglas dadas (-r, --set, --rules, --saved) como un conjunto",
        ],
    ),
    (
        "setsExport",
        [
            "Escreve um conjunto num arquivo JSON (- na saída)",
            "Writes a set to a JSON file (- to stdout)",
            "Escribe un conjunto en un archivo JSON (- en la salida)",
        ],
    ),
    (
        "setsImport",
        [
            "Lê um conjunto de um arquivo JSON",
            "Reads a set from a JSON file",
            "Lee un conjunto de un archivo JSON",
        ],
    ),
    (
        "setsDelete",
        ["Apaga um conjunto", "Deletes a set", "Borra un conjunto"],
    ),
    (
        "setsRename",
        [
            "Renomeia um conjunto",
            "Renames a set",
            "Renombra un conjunto",
        ],
    ),
    (
        "argSetName",
        ["Nome do conjunto", "Set name", "Nombre del conjunto"],
    ),
    ("argNewName", ["Nome novo", "New name", "Nombre nuevo"]),
    ("argFile", ["Arquivo", "File", "Archivo"]),
    (
        "argReplace",
        [
            "Substitui um conjunto com o mesmo nome",
            "Replaces a set with the same name",
            "Reemplaza un conjunto con el mismo nombre",
        ],
    ),
    (
        "optList",
        [
            "Lista as opções e seus valores",
            "Lists the options and their values",
            "Lista las opciones y sus valores",
        ],
    ),
    (
        "optGet",
        [
            "Mostra o valor de uma opção",
            "Shows an option's value",
            "Muestra el valor de una opción",
        ],
    ),
    (
        "optSet",
        ["Muda uma opção", "Changes an option", "Cambia una opción"],
    ),
    (
        "optReset",
        [
            "Volta uma opção ao padrão",
            "Puts an option back to its default",
            "Devuelve una opción a su valor por defecto",
        ],
    ),
    (
        "argOption",
        ["Nome da opção", "Option name", "Nombre de la opción"],
    ),
    ("argValue", ["Valor", "Value", "Valor"]),
    (
        "keysList",
        [
            "Lista as chaves e onde estão (nunca os valores)",
            "Lists the keys and where they are (never their values)",
            "Lista las claves y dónde están (nunca sus valores)",
        ],
    ),
    (
        "keysSet",
        [
            "Guarda uma chave (digitada sem aparecer, ou da entrada com --stdin)",
            "Stores a key (typed without showing, or from stdin with --stdin)",
            "Guarda una clave (escrita sin mostrarse, o de la entrada con --stdin)",
        ],
    ),
    (
        "keysDelete",
        ["Apaga uma chave", "Deletes a key", "Borra una clave"],
    ),
    (
        "argKey",
        [
            "Nome da chave (veja renome-cli keys list)",
            "Key name (see renome-cli keys list)",
            "Nombre de la clave (vea renome-cli keys list)",
        ],
    ),
    (
        "argStdin",
        [
            "Lê o valor da entrada",
            "Reads the value from stdin",
            "Lee el valor de la entrada",
        ],
    ),
    (
        "cacheSize",
        ["Quanto ocupa", "How much space it takes", "Cuánto ocupa"],
    ),
    (
        "cacheClear",
        [
            "Apaga as respostas guardadas",
            "Deletes the kept answers",
            "Borra las respuestas guardadas",
        ],
    ),
    // Messages.
    (
        "noFiles",
        ["Nenhum arquivo.", "No files.", "Ningún archivo."],
    ),
    (
        "noRules",
        [
            "Nenhuma regra: use -r, --set, --rules ou --saved.",
            "No rules: use -r, --set, --rules or --saved.",
            "Ninguna regla: use -r, --set, --rules o --saved.",
        ],
    ),
    (
        "unknownRule",
        [
            "Regra desconhecida: {name} (veja renome-cli rules)",
            "Unknown rule: {name} (see renome-cli rules)",
            "Regla desconocida: {name} (vea renome-cli rules)",
        ],
    ),
    (
        "unknownOption",
        [
            "A regra {rule} não tem a opção {name} (veja renome-cli rules {rule})",
            "The {rule} rule has no option {name} (see renome-cli rules {rule})",
            "La regla {rule} no tiene la opción {name} (vea renome-cli rules {rule})",
        ],
    ),
    (
        "badValue",
        [
            "Valor inválido para {name}: {value} (esperado: {kind})",
            "Invalid value for {name}: {value} (expected: {kind})",
            "Valor inválido para {name}: {value} (se esperaba: {kind})",
        ],
    ),
    (
        "badSpec",
        [
            "Regra mal escrita: {spec} (use TIPO:opção=valor,…)",
            "Badly written rule: {spec} (use TYPE:option=value,…)",
            "Regla mal escrita: {spec} (use TIPO:opción=valor,…)",
        ],
    ),
    (
        "twoWhole",
        [
            "Só uma regra que faz o nome inteiro por vez: {a} e {b}.",
            "Only one rule that makes the whole name at a time: {a} and {b}.",
            "Solo una regla que hace el nombre entero a la vez: {a} y {b}.",
        ],
    ),
    (
        "noSet",
        [
            "Não há conjunto chamado {name}.",
            "There is no set called {name}.",
            "No hay ningún conjunto llamado {name}.",
        ],
    ),
    (
        "setExists",
        [
            "Já existe um conjunto chamado {name} (use --replace).",
            "A set called {name} already exists (use --replace).",
            "Ya existe un conjunto llamado {name} (use --replace).",
        ],
    ),
    (
        "setSaved",
        [
            "Conjunto {name} salvo, com {n} regra(s).",
            "Set {name} saved, with {n} rule(s).",
            "Conjunto {name} guardado, con {n} regla(s).",
        ],
    ),
    (
        "setDeleted",
        [
            "Conjunto {name} apagado.",
            "Set {name} deleted.",
            "Conjunto {name} borrado.",
        ],
    ),
    (
        "setRenamed",
        [
            "Conjunto {from} agora se chama {to}.",
            "Set {from} is now called {to}.",
            "El conjunto {from} ahora se llama {to}.",
        ],
    ),
    (
        "noSaved",
        [
            "A janela não lembrou nenhuma regra.",
            "The window remembered no rules.",
            "La ventana no recordó ninguna regla.",
        ],
    ),
    (
        "badFile",
        [
            "Não foi possível ler {file}: {error}",
            "Could not read {file}: {error}",
            "No se pudo leer {file}: {error}",
        ],
    ),
    (
        "badName",
        [
            "Nome à mão mal escrito: {spec} (use CAMINHO=NOME)",
            "Badly written name: {spec} (use PATH=NAME)",
            "Nombre a mano mal escrito: {spec} (use RUTA=NOMBRE)",
        ],
    ),
    (
        "askRename",
        ["Renomear? [s/N] ", "Rename? [y/N] ", "¿Renombrar? [s/N] "],
    ),
    (
        "needYes",
        [
            "Sem terminal para perguntar: use --yes para renomear.",
            "No terminal to ask: use --yes to rename.",
            "Sin terminal para preguntar: use --yes para renombrar.",
        ],
    ),
    (
        "cancelled",
        [
            "Nada foi renomeado.",
            "Nothing was renamed.",
            "No se renombró nada.",
        ],
    ),
    (
        "strictConflicts",
        [
            "{n} conflito(s): nada foi renomeado (--strict).",
            "{n} conflict(s): nothing was renamed (--strict).",
            "{n} conflicto(s): no se renombró nada (--strict).",
        ],
    ),
    (
        "waitingWindow",
        [
            "Esperando a janela do Renome terminar de renomear…",
            "Waiting for the Renome window to finish renaming…",
            "Esperando a que la ventana de Renome termine de renombrar…",
        ],
    ),
    (
        "historyEmpty",
        [
            "O Histórico está vazio.",
            "The History is empty.",
            "El Historial está vacío.",
        ],
    ),
    (
        "historyCleared",
        [
            "{n} entrada(s) apagada(s).",
            "{n} entr[y|ies] deleted.",
            "{n} entrada(s) borrada(s).",
        ],
    ),
    (
        "entryDeleted",
        [
            "Entrada {id} apagada.",
            "Entry {id} deleted.",
            "Entrada {id} borrada.",
        ],
    ),
    (
        "shownCreated",
        [
            "Criados (desfazer os apaga):",
            "Created (undo deletes them):",
            "Creados (deshacer los borra):",
        ],
    ),
    (
        "shownChanged",
        [
            "Alterados (desfazer devolve o que tinham):",
            "Changed (undo puts back what they held):",
            "Modificados (deshacer devuelve lo que tenían):",
        ],
    ),
    (
        "noEntry",
        [
            "Não há entrada {id} no Histórico.",
            "There is no entry {id} in the History.",
            "No hay ninguna entrada {id} en el Historial.",
        ],
    ),
    (
        "unknownSetting",
        [
            "Opção desconhecida: {name} (veja renome-cli options list)",
            "Unknown option: {name} (see renome-cli options list)",
            "Opción desconocida: {name} (vea renome-cli options list)",
        ],
    ),
    (
        "windowOnly",
        ["só da janela", "window only", "solo de la ventana"],
    ),
    (
        "settingSaved",
        [
            "{name} = {value}. Com a janela aberta, ela pode gravar por cima ao fechar.",
            "{name} = {value}. With the window open, it may write over this when it closes.",
            "{name} = {value}. Con la ventana abierta, puede escribir encima al cerrarse.",
        ],
    ),
    (
        "unknownKey",
        [
            "Chave desconhecida: {name} (veja renome-cli keys list)",
            "Unknown key: {name} (see renome-cli keys list)",
            "Clave desconocida: {name} (vea renome-cli keys list)",
        ],
    ),
    (
        "keyPrompt",
        [
            "Valor de {name} (não aparece): ",
            "Value of {name} (not shown): ",
            "Valor de {name} (no se muestra): ",
        ],
    ),
    (
        "keyStored",
        [
            "{name} guardada no chaveiro do sistema.",
            "{name} stored in the system's password store.",
            "{name} guardada en el almacén de contraseñas del sistema.",
        ],
    ),
    (
        "keyInFile",
        [
            "{name} guardada no arquivo de opções (o sistema não tem chaveiro).",
            "{name} stored in the options file (the system has no password store).",
            "{name} guardada en el archivo de opciones (el sistema no tiene almacén de contraseñas).",
        ],
    ),
    (
        "keyStoreWouldNot",
        [
            "{name} guardada no arquivo de opções: o chaveiro do sistema não aceitou gravar (trancado, ou acessado por SSH?).",
            "{name} stored in the options file: the system's password store would not save it (locked, or reached over SSH?).",
            "{name} guardada en el archivo de opciones: el almacén de contraseñas del sistema no aceptó guardarla (¿bloqueado, o por SSH?).",
        ],
    ),
    (
        "keyDeleted",
        ["{name} apagada.", "{name} deleted.", "{name} borrada."],
    ),
    ("keySetHere", ["definida", "set", "definida"]),
    ("keyUnset", ["não definida", "not set", "no definida"]),
    (
        "keyWhereStore",
        [
            "no chaveiro do sistema",
            "in the system's password store",
            "en el almacén de contraseñas del sistema",
        ],
    ),
    (
        "keyWhereFile",
        [
            "no arquivo de opções",
            "in the options file",
            "en el archivo de opciones",
        ],
    ),
    (
        "keyStoreRefused",
        [
            "O chaveiro do sistema não respondeu (está trancado?).",
            "The system's password store did not answer (is it locked?).",
            "El almacén de contraseñas del sistema no respondió (¿está bloqueado?).",
        ],
    ),
    (
        "cacheSizeIs",
        [
            "As respostas guardadas ocupam {size}.",
            "The kept answers take {size}.",
            "Las respuestas guardadas ocupan {size}.",
        ],
    ),
    (
        "cacheCleared",
        [
            "Respostas guardadas apagadas.",
            "Kept answers deleted.",
            "Respuestas guardadas borradas.",
        ],
    ),
    (
        "rulesTitle",
        [
            "Regras (renome-cli rules TIPO mostra as opções):",
            "Rules (renome-cli rules TYPE shows the options):",
            "Reglas (renome-cli rules TIPO muestra las opciones):",
        ],
    ),
    ("ruleOptions", ["Opções", "Options", "Opciones"]),
    ("ruleExample", ["Exemplo", "Example", "Ejemplo"]),
    (
        "everyRule",
        [
            "Toda regra aceita também only=FILTRO (só nos arquivos) e off (desligada).",
            "Every rule also takes only=FILTER (only in files) and off (turned off).",
            "Toda regla acepta también only=FILTRO (solo en archivos) y off (desactivada).",
        ],
    ),
    ("wasNamed", ["antes", "formerly", "antes"]),
    (
        "labelWhenOn",
        [
            "com {option} ligado: {label}",
            "with {option} on: {label}",
            "con {option} activado: {label}",
        ],
    ),
    ("kindText", ["texto", "text", "texto"]),
    (
        "kindTemplate",
        [
            "modelo com {chaves}",
            "template with {keys}",
            "plantilla con {claves}",
        ],
    ),
    (
        "kindLines",
        [
            "texto, um por linha (\\n)",
            "text, one per line (\\n)",
            "texto, uno por línea (\\n)",
        ],
    ),
    ("kindBool", ["sim/não", "yes/no", "sí/no"]),
    (
        "kindInt",
        ["número inteiro", "whole number", "número entero"],
    ),
    ("kindFloat", ["número", "number", "número"]),
    ("kindChoice", ["um de", "one of", "uno de"]),
    ("defaultIs", ["padrão", "default", "por defecto"]),
    (
        "unchangedN",
        ["{n} sem mudança", "{n} unchanged", "{n} sin cambio"],
    ),
    ("error", ["Erro", "Error", "Error"]),
    (
        "chooseKeys",
        [
            "Número (Enter = 1), s pula, /texto busca, q para, ? ajuda:",
            "Number (Enter = 1), s skips, /text searches, q stops, ? help:",
            "Número (Enter = 1), s omite, /texto busca, q para, ? ayuda:",
        ],
    ),
    (
        "chooseHelp",
        [
            "  1-9 escolhe · Enter escolhe o primeiro · s deixa este arquivo como está · /título 1999 busca de novo (ou cole um link ou ID) · q para tudo, sem renomear nada",
            "  1-9 picks · Enter picks the first · s leaves this file as it is · /title 1999 searches again (or paste a link or ID) · q stops everything, renaming nothing",
            "  1-9 elige · Enter elige el primero · s deja este archivo como está · /título 1999 busca de nuevo (o pegue un enlace o ID) · q lo para todo, sin renombrar nada",
        ],
    ),
    (
        "argChoose",
        [
            "Casos duvidosos das buscas: ask (pergunta no terminal), auto (só o que a janela escolheria sozinha), skip",
            "Doubtful lookups: ask (in the terminal), auto (only what the window would pick by itself), skip",
            "Casos dudosos de las búsquedas: ask (pregunta en el terminal), auto (solo lo que la ventana elegiría sola), skip",
        ],
    ),
    (
        "argPick",
        [
            "Força uma escolha: CAMINHO=ID (tmdb:603, um link ou um título)",
            "Forces a match: PATH=ID (tmdb:603, a link or a title)",
            "Fuerza una elección: RUTA=ID (tmdb:603, un enlace o un título)",
        ],
    ),
    (
        "argMissing",
        [
            "Lista também o que falta: episódios, edições, faixas, filmes da coleção, volumes",
            "Also lists what is missing: episodes, issues, tracks, collection movies, volumes",
            "Lista también lo que falta: episodios, números, pistas, películas de la colección, volúmenes",
        ],
    ),
    ("missingTitle", ["Faltando", "Missing", "Faltan"]),
    (
        "argMissingCsv",
        [
            "Salva o que falta num CSV (Exportar o que falta); com --missing implícito",
            "Saves what is missing as CSV (Export what is missing); implies --missing",
            "Guarda lo que falta en un CSV (Exportar lo que falta); implica --missing",
        ],
    ),
    (
        "cmdServers",
        [
            "Servidores de mídia (Jellyfin, Emby, Plex) avisados das pastas que mudam",
            "Media servers (Jellyfin, Emby, Plex) told about the folders that change",
            "Servidores multimedia (Jellyfin, Emby, Plex) avisados de las carpetas que cambian",
        ],
    ),
    (
        "srvList",
        [
            "Lista os servidores e suas pastas",
            "Lists the servers and their folders",
            "Lista los servidores y sus carpetas",
        ],
    ),
    (
        "srvAdd",
        [
            "Adiciona um servidor (pede a chave) e lê as bibliotecas",
            "Adds a server (asks for its key) and reads its libraries",
            "Añade un servidor (pide la clave) y lee las bibliotecas",
        ],
    ),
    (
        "srvRemove",
        [
            "Remove um servidor",
            "Removes a server",
            "Quita un servidor",
        ],
    ),
    (
        "srvLibraries",
        [
            "Lê de novo as bibliotecas (os pares ficam)",
            "Reads the libraries again (pairs stay)",
            "Lee de nuevo las bibliotecas (los pares se quedan)",
        ],
    ),
    (
        "srvPair",
        [
            "Pareia uma pasta do servidor com a mesma pasta neste computador",
            "Pairs a server folder with the same folder on this computer",
            "Empareja una carpeta del servidor con la misma carpeta en este equipo",
        ],
    ),
    (
        "srvOn",
        [
            "Avisa sobre esta pasta",
            "Tells about this folder",
            "Avisa sobre esta carpeta",
        ],
    ),
    (
        "srvOff",
        [
            "Não avisa sobre esta pasta",
            "Does not tell about this folder",
            "No avisa sobre esta carpeta",
        ],
    ),
    (
        "srvTest",
        [
            "Testa o endereço e a chave",
            "Tests the address and key",
            "Prueba la dirección y la clave",
        ],
    ),
    (
        "argServerId",
        [
            "ID do servidor (veja renome-cli servers list)",
            "Server ID (see renome-cli servers list)",
            "ID del servidor (vea renome-cli servers list)",
        ],
    ),
    (
        "argServerPath",
        [
            "A pasta como o servidor a vê",
            "The folder as the server sees it",
            "La carpeta como la ve el servidor",
        ],
    ),
    (
        "argServerKind",
        [
            "jellyfin (também Emby) ou plex",
            "jellyfin (Emby too) or plex",
            "jellyfin (también Emby) o plex",
        ],
    ),
    (
        "argServerUrl",
        [
            "Endereço, como http://192.168.0.10:8096",
            "Address, like http://192.168.0.10:8096",
            "Dirección, como http://192.168.0.10:8096",
        ],
    ),
    (
        "argLocalPath",
        [
            "A mesma pasta neste computador",
            "The same folder on this computer",
            "La misma carpeta en este equipo",
        ],
    ),
    (
        "argNoServer",
        [
            "Não avisa os servidores de mídia",
            "Does not tell the media servers",
            "No avisa a los servidores multimedia",
        ],
    ),
    (
        "srvUnpaired",
        [
            "sem pasta neste computador (renome-cli servers pair)",
            "no folder on this computer (renome-cli servers pair)",
            "sin carpeta en este equipo (renome-cli servers pair)",
        ],
    ),
    (
        "noServer",
        [
            "Não há servidor {id}.",
            "There is no server {id}.",
            "No hay ningún servidor {id}.",
        ],
    ),
    (
        "noServerFolder",
        [
            "O servidor não tem a pasta {path}.",
            "The server has no folder {path}.",
            "El servidor no tiene la carpeta {path}.",
        ],
    ),
    (
        "serverRemoved",
        [
            "Servidor {id} removido.",
            "Server {id} removed.",
            "Servidor {id} quitado.",
        ],
    ),
    (
        "serverOk",
        [
            "O servidor respondeu.",
            "The server answered.",
            "El servidor respondió.",
        ],
    ),
    (
        "cmdDuplicates",
        [
            "Cópias idênticas, a mesma música ou obra repetida, fotos parecidas",
            "Identical copies, the same song or work twice, pictures that look alike",
            "Copias idénticas, la misma canción u obra repetida, fotos parecidas",
        ],
    ),
    (
        "argIdentical",
        [
            "Cópias idênticas (byte a byte)",
            "Identical copies (byte for byte)",
            "Copias idénticas (byte a byte)",
        ],
    ),
    (
        "argRepeated",
        [
            "A mesma música, filme, episódio, quadrinho ou livro em vários arquivos (a melhor marcada com ★)",
            "The same song, movie, episode, comic or book in several files (the best marked ★)",
            "La misma canción, película, episodio, cómic o libro en varios archivos (la mejor marcada con ★)",
        ],
    ),
    (
        "argSimilar",
        [
            "Fotos parecidas (mais lento)",
            "Pictures that look alike (slower)",
            "Fotos parecidas (más lento)",
        ],
    ),
    (
        "argTrash",
        [
            "Manda estes arquivos para a Lixeira (sem desfazer pelo Histórico)",
            "Sends these files to the Trash (not undone from the History)",
            "Envía estos archivos a la Papelera (sin deshacer desde el Historial)",
        ],
    ),
    (
        "cmdUpdate",
        [
            "Procura (e instala) a versão nova do Renome",
            "Looks for (and installs) a new version of Renome",
            "Busca (e instala) la versión nueva de Renome",
        ],
    ),
    ("updCheck", ["Só procura", "Only looks", "Solo busca"]),
    (
        "updInstall",
        [
            "Baixa, confere a assinatura e instala (AppImage, Windows, macOS)",
            "Downloads, checks the signature and installs (AppImage, Windows, macOS)",
            "Descarga, comprueba la firma e instala (AppImage, Windows, macOS)",
        ],
    ),
    (
        "upToDate",
        [
            "O Renome {v} é a versão mais nova.",
            "Renome {v} is the newest version.",
            "Renome {v} es la versión más nueva.",
        ],
    ),
    (
        "updateByFlatpak",
        [
            "No Flatpak, o próprio Flatpak atualiza o Renome.",
            "In the Flatpak, Flatpak updates Renome.",
            "En el Flatpak, el propio Flatpak actualiza Renome.",
        ],
    ),
    (
        "updateByStore",
        [
            "Na cópia da Microsoft Store, a própria loja atualiza o Renome.",
            "In the Microsoft Store copy, the Store updates Renome.",
            "En la copia de la Microsoft Store, la propia tienda actualiza Renome.",
        ],
    ),
    (
        "updateHowCli",
        [
            "Para instalar: renome-cli update install",
            "To install it: renome-cli update install",
            "Para instalarla: renome-cli update install",
        ],
    ),
    (
        "updateInstalled",
        [
            "Renome {v} instalado. A janela, se estiver aberta, usa a versão nova quando for aberta de novo.",
            "Renome {v} installed. The window, if open, uses the new version when opened again.",
            "Renome {v} instalado. La ventana, si está abierta, usa la versión nueva al abrirse de nuevo.",
        ],
    ),
    (
        "cmdManual",
        [
            "Mostra o manual (o mesmo da janela)",
            "Shows the manual (the window's)",
            "Muestra el manual (el de la ventana)",
        ],
    ),
    (
        "argTopic",
        [
            "Capítulo: o código (movie, series…) ou o começo do título; sem ele, o índice",
            "Chapter: its code (movie, series…) or the start of its title; without it, the index",
            "Capítulo: su código (movie, series…) o el comienzo del título; sin él, el índice",
        ],
    ),
    (
        "argManualAll",
        ["O manual inteiro", "The whole manual", "El manual entero"],
    ),
    (
        "manualHow",
        [
            "Para ler um capítulo: renome-cli manual CÓDIGO",
            "To read a chapter: renome-cli manual CODE",
            "Para leer un capítulo: renome-cli manual CÓDIGO",
        ],
    ),
    (
        "noManualTopic",
        [
            "O manual não tem o capítulo \"{topic}\".",
            "The manual has no chapter \"{topic}\".",
            "El manual no tiene el capítulo \"{topic}\".",
        ],
    ),
    (
        "argEdit",
        [
            "Corrige à mão os detalhes de um arquivo, repetível. Campos: música {music}; livro {book}; quadrinho {comic}; foto {photo}",
            "Corrects a file's details by hand, repeatable. Fields: music {music}; book {book}; comic {comic}; photo {photo}",
            "Corrige a mano los detalles de un archivo, repetible. Campos: música {music}; libro {book}; cómic {comic}; foto {photo}",
        ],
    ),
    (
        "badEdit",
        [
            "--edit {spec}: escreva CAMINHO:CAMPO=VALOR (campos: {keys}).",
            "--edit {spec}: write PATH:FIELD=VALUE (fields: {keys}).",
            "--edit {spec}: escriba RUTA:CAMPO=VALOR (campos: {keys}).",
        ],
    ),
    (
        "badEditNumber",
        [
            "--edit: {key} leva até {n} algarismos, não \"{value}\".",
            "--edit: {key} takes up to {n} digits, not \"{value}\".",
            "--edit: {key} lleva hasta {n} dígitos, no \"{value}\".",
        ],
    ),
    (
        "noEditor",
        [
            "--edit precisa de uma regra de música, livro, quadrinho ou foto.",
            "--edit needs a music, book, comic or photo rule.",
            "--edit necesita una regla de música, libro, cómic o foto.",
        ],
    ),
    (
        "keysTest",
        [
            "Testa uma chave ou conta, como o botão Testar das Opções",
            "Tests a key or account, as the Options' Test button",
            "Prueba una clave o cuenta, como el botón Probar de las Opciones",
        ],
    ),
    // The window's texts end by offering the Options; here, the command.
    (
        "mtNeedsKey",
        [
            "A busca no Metron precisa do token de uma conta gratuita (renome-cli keys set metronToken).",
            "Searching Metron needs the token of a free account (renome-cli keys set metronToken).",
            "La búsqueda en Metron necesita el token de una cuenta gratuita (renome-cli keys set metronToken).",
        ],
    ),
    (
        "gcdNoAccount",
        [
            "Sem conta, o Grand Comics Database aceita só umas 30 consultas por hora. Com uma conta gratuita são cerca de 25 por minuto (renome-cli keys set gcdEmail e gcdPassword).",
            "Without an account, the Grand Comics Database takes only about 30 requests an hour. With a free account it takes about 25 a minute (renome-cli keys set gcdEmail and gcdPassword).",
            "Sin cuenta, Grand Comics Database acepta solo unas 30 consultas por hora. Con una cuenta gratuita son unas 25 por minuto (renome-cli keys set gcdEmail y gcdPassword).",
        ],
    ),
    (
        "cvNeedsKey",
        [
            "A busca no Comic Vine precisa de uma chave da API gratuita (renome-cli keys set comicVineKey).",
            "Searching Comic Vine needs a free API key (renome-cli keys set comicVineKey).",
            "La búsqueda en Comic Vine necesita una clave de API gratuita (renome-cli keys set comicVineKey).",
        ],
    ),
    (
        "tmdbNeedsKey",
        [
            "Para buscar filmes e séries, informe a chave da API do TMDB (renome-cli keys set tmdbKey).",
            "To look up movies and TV shows, set the TMDB API key (renome-cli keys set tmdbKey).",
            "Para buscar películas y series, indica la clave de API de TMDB (renome-cli keys set tmdbKey).",
        ],
    ),
    (
        "keyUnsetTest",
        [
            "{name} não está definida (renome-cli keys set {name}).",
            "{name} is not set (renome-cli keys set {name}).",
            "{name} no está definida (renome-cli keys set {name}).",
        ],
    ),
    (
        "stopping",
        [
            "Parando… (Ctrl+C de novo encerra)",
            "Stopping… (Ctrl+C again quits)",
            "Deteniendo… (Ctrl+C de nuevo termina)",
        ],
    ),
    (
        "goOnAfterStop",
        [
            "Busca interrompida. Continuar com o que foi achado?",
            "Search stopped. Go on with what was found?",
            "Búsqueda detenida. ¿Seguir con lo encontrado?",
        ],
    ),
    (
        "stoppedRenaming",
        [
            "Renomeação interrompida: o que já foi renomeado está no Histórico (renome-cli undo desfaz); tags, legendas e o resto não foram feitos.",
            "Renaming stopped: what was renamed is in the History (renome-cli undo undoes it); tags, subtitles and the rest were not done.",
            "Renombrado detenido: lo ya renombrado está en el Historial (renome-cli undo lo deshace); etiquetas, subtítulos y lo demás no se hicieron.",
        ],
    ),
    ("helpUsage", ["Uso", "Usage", "Uso"]),
    ("helpCommands", ["Comandos", "Commands", "Comandos"]),
    ("helpCommand", ["comando", "command", "comando"]),
    ("helpArgs", ["Argumentos", "Arguments", "Argumentos"]),
    ("helpOptions", ["Opções", "Options", "Opciones"]),
    (
        "helpHelp",
        ["Mostra esta ajuda", "Shows this help", "Muestra esta ayuda"],
    ),
    (
        "helpVersion",
        ["Mostra a versão", "Shows the version", "Muestra la versión"],
    ),
    (
        "helpHelpCmd",
        [
            "Mostra a ajuda de um comando",
            "Shows a command's help",
            "Muestra la ayuda de un comando",
        ],
    ),
    (
        "epTypeHint",
        [
            "digite S01E05 (ou 1x05, S01E05-06) para escolher outro",
            "type S01E05 (or 1x05, S01E05-06) to pick another",
            "escriba S01E05 (o 1x05, S01E05-06) para elegir otro",
        ],
    ),
    (
        "epTypeBad",
        [
            "{text} não é um episódio desta série (use S01E05)",
            "{text} is not an episode of this show (use S01E05)",
            "{text} no es un episodio de esta serie (use S01E05)",
        ],
    ),
    (
        "badPick",
        [
            "Escolha mal escrita: {spec} (use CAMINHO=ID)",
            "Badly written pick: {spec} (use PATH=ID)",
            "Elección mal escrita: {spec} (use RUTA=ID)",
        ],
    ),
    (
        "cbrNoRar",
        [
            "{n} CBR [fica|ficam] com os dados antigos: sem um programa RAR (opção rarProgram), os dados só são gravados num CBR convertido para CBZ (convert=true)",
            "{n} CBR file(s) keep their old details: without a RAR program (option rarProgram), details are written only into a CBR converted to CBZ (convert=true)",
            "{n} CBR [queda|quedan] con los datos antiguos: sin un programa RAR (opción rarProgram), los datos solo se graban en un CBR convertido a CBZ (convert=true)",
        ],
    ),
    (
        "rarBlocked",
        [
            "o macOS não deixa {path} abrir, porque veio da internet: libere-o em Ajustes do Sistema › Privacidade e Segurança (“Abrir mesmo assim”) ou rode: xattr -d com.apple.quarantine {path}",
            "macOS does not let {path} open, because it came from the internet: allow it in System Settings › Privacy & Security (“Open Anyway”) or run: xattr -d com.apple.quarantine {path}",
            "macOS no deja abrir {path}, porque vino de internet: permítalo en Ajustes del Sistema › Privacidad y Seguridad (“Abrir igualmente”) o ejecute: xattr -d com.apple.quarantine {path}",
        ],
    ),
    (
        "leftDoubtful",
        [
            "{n} arquivo(s) com dúvida [ficou|ficaram] como [estava|estavam] (use --choose ask ou --pick).",
            "{n} doubtful file(s) left as they were (use --choose ask or --pick).",
            "{n} archivo(s) con duda [quedó|quedaron] como [estaba|estaban] (use --choose ask o --pick).",
        ],
    ),
    (
        "cmdRom",
        [
            "ROMs e imagens de disco: identifica por tamanho e hash com os seus DATs, renomeia e relata",
            "ROMs and disc images: identifies by size and hash with your DATs, renames and reports",
            "ROMs e imágenes de disco: identifica por tamaño y hash con tus DAT, renombra e informa",
        ],
    ),
    (
        "cmdRomScan",
        [
            "Examina as pastas e conta o que está completo, parcial, ausente ou desconhecido (nada é alterado)",
            "Scans the folders and tells what is complete, partial, absent or unknown (nothing is changed)",
            "Examina las carpetas e informa lo completo, parcial, ausente o desconocido (no se cambia nada)",
        ],
    ),
    (
        "cmdRomRename",
        [
            "Dá aos arquivos identificados os nomes do DAT (mostra o plano e pergunta antes)",
            "Gives the identified files the DAT's names (shows the plan and asks first)",
            "Da a los archivos identificados los nombres del DAT (muestra el plan y pregunta antes)",
        ],
    ),
    (
        "argRomDat",
        [
            "Arquivo DAT (XML) ou pasta de DATs; pode repetir",
            "DAT file (XML) or folder of DATs; may be repeated",
            "Archivo DAT (XML) o carpeta de DAT; se puede repetir",
        ],
    ),
    (
        "argRomIgnore",
        [
            "Ignora arquivos com este nome (* e ? valem); pode repetir",
            "Ignores files with this name (* and ? work); may be repeated",
            "Ignora archivos con este nombre (* y ? valen); se puede repetir",
        ],
    ),
    (
        "argRomExt",
        [
            "Só arquivos com esta extensão; pode repetir",
            "Only files with this extension; may be repeated",
            "Solo archivos con esta extensión; se puede repetir",
        ],
    ),
    (
        "argRomFormat",
        [
            "Como o relatório é escrito: txt (blocos por jogo, arquivos por pasta), csv (uma linha por arquivo) ou json",
            "How the report is written: txt (a block per game, files by folder), csv (a row per file) or json",
            "Cómo se escribe el informe: txt (bloques por juego, archivos por carpeta), csv (una fila por archivo) o json",
        ],
    ),
    (
        "argRomOutput",
        [
            "Grava o relatório neste arquivo em vez de mostrá-lo",
            "Writes the report to this file instead of showing it",
            "Graba el informe en este archivo en lugar de mostrarlo",
        ],
    ),
    (
        "argRomFresh",
        [
            "Lê tudo de novo, sem usar o que ficou guardado, e acusa os arquivos que mudaram sem mudar de tamanho nem de data (dano silencioso)",
            "Reads everything again, not using what was kept, and tells the files whose content changed with no change of size or date (silent damage)",
            "Lee todo de nuevo, sin usar lo guardado, y avisa de los archivos que cambiaron sin cambiar de tamaño ni de fecha (daño silencioso)",
        ],
    ),
    (
        "argRomThreads",
        [
            "Quantos arquivos ler ao mesmo tempo (0: pelos núcleos, até 4)",
            "How many files to read at once (0: by the cores, up to 4)",
            "Cuántos archivos leer a la vez (0: por los núcleos, hasta 4)",
        ],
    ),
    (
        "argRomNoNodump",
        [
            "Não lista os itens sem dump",
            "Does not list the items without a dump",
            "No lista los elementos sin dump",
        ],
    ),
    (
        "argRomArrangement",
        [
            "Examina por set, como estes ficam guardados: split, merged, non-merged ou standalone",
            "Examines by set, as these are kept: split, merged, non-merged or standalone",
            "Examina por set, como se guardan: split, merged, non-merged o standalone",
        ],
    ),
    (
        "argRomSheets",
        [
            "Pasta com folhas de trilhas (.cue e .gdi), repetível: um jogo de disco a que só falta a folha, ou que tem uma versão antiga, recebe ao renomear a que o DAT pede (achada pelo conteúdo)",
            "Folder of track sheets (.cue and .gdi), repeatable: a disc game that only lacks its sheet, or has an old version, gets on renaming the one the DAT asks for (found by content)",
            "Carpeta de hojas de pistas (.cue y .gdi), repetible: un juego de disco al que solo le falta la hoja, o que tiene una versión antigua, recibe al renombrar la que pide el DAT (hallada por contenido)",
        ],
    ),
    (
        "argRomList",
        [
            "Só a lista dos jogos: present (completos) ou missing (não completos), um por linha",
            "Only the list of games: present (complete) or missing (not complete), one per line",
            "Solo la lista de juegos: present (completos) o missing (no completos), uno por línea",
        ],
    ),
    (
        "argRomDescription",
        [
            "Com a descrição de cada jogo, nas listas",
            "With each game's description, in the lists",
            "Con la descripción de cada juego, en las listas",
        ],
    ),
    (
        "argRomShow",
        [
            "Quais jogos detalhar: complete, partial, absent (separados por vírgula; padrão: partial)",
            "Which games to detail: complete, partial, absent (comma separated; default: partial)",
            "Qué juegos detallar: complete, partial, absent (separados por coma; por defecto: partial)",
        ],
    ),
    (
        "argRomName",
        [
            "Nome de um arquivo solto, com campos entre chaves (padrão: {file})",
            "Name of a loose file, with fields in braces (default: {file})",
            "Nombre de un archivo suelto, con campos entre llaves (por defecto: {file})",
        ],
    ),
    (
        "argRomArchiveName",
        [
            "Nome de um compactado com um jogo inteiro (padrão: {game})",
            "Name of an archive with a whole game (default: {game})",
            "Nombre de un comprimido con un juego entero (por defecto: {game})",
        ],
    ),
    (
        "argRomTo",
        [
            "Manda os arquivos identificados para esta pasta, com o nome do DAT",
            "Sends the identified files to this folder, with the DAT's name",
            "Envía los archivos identificados a esta carpeta, con el nombre del DAT",
        ],
    ),
    (
        "argRomCopy",
        [
            "Com --to: copia em vez de mover",
            "With --to: copies instead of moving",
            "Con --to: copia en vez de mover",
        ],
    ),
    (
        "argRomByDat",
        [
            "Com --to: numa pasta com o nome do DAT",
            "With --to: in a folder named for the DAT",
            "Con --to: en una carpeta con el nombre del DAT",
        ],
    ),
    (
        "argRomRenameQuarantine",
        [
            "Pasta de quarentena: o que a regra tira do lugar (cópias, desconhecidos, versões fora da seleção, originais regravados, folhas antigas) vai para ela em vez da Lixeira",
            "Quarantine folder: what the rule takes away (copies, unknown files, versions outside the selection, originals written again, old sheets) goes there instead of the Trash",
            "Carpeta de cuarentena: lo que la regla quita (copias, desconocidos, versiones fuera de la selección, originales reescritos, hojas antiguas) va allí en vez de la Papelera",
        ],
    ),
    (
        "romNeedDat",
        [
            "Informe pelo menos um DAT com --dat",
            "Give at least one DAT with --dat",
            "Indica al menos un DAT con --dat",
        ],
    ),
    (
        "romCapped",
        [
            "Mostrando os primeiros {shown} jogos; faltam {omitted}. Use -o ARQUIVO para gravar todos",
            "Showing the first {shown} games; {omitted} more. Use -o FILE to write them all",
            "Mostrando los primeros {shown} juegos; faltan {omitted}. Usa -o ARCHIVO para guardarlos todos",
        ],
    ),
    (
        "romBadFormat",
        [
            "Formato inválido: {name} (use txt, csv ou json)",
            "Invalid format: {name} (use txt, csv or json)",
            "Formato no válido: {name} (usa txt, csv o json)",
        ],
    ),
    (
        "romNoDatLoaded",
        [
            "Nenhum DAT pôde ser lido",
            "No DAT could be read",
            "No se pudo leer ningún DAT",
        ],
    ),
    (
        "romSection",
        [
            "── {name} ({n}) ──",
            "── {name} ({n}) ──",
            "── {name} ({n}) ──",
        ],
    ),
    (
        "romBadShow",
        [
            "Valor inválido em --show: {name} (use complete, partial, absent ou all)",
            "Invalid value in --show: {name} (use complete, partial, absent or all)",
            "Valor no válido en --show: {name} (usa complete, partial, absent o all)",
        ],
    ),
    (
        "cmdRomFixdat",
        [
            "Escreve um DAT só com o que não foi encontrado (um por DAT), para procurar em outras fontes",
            "Writes a DAT with only what was not found (one per DAT), to look for elsewhere",
            "Escribe un DAT solo con lo que no se encontró (uno por DAT), para buscarlo en otras fuentes",
        ],
    ),
    (
        "cmdRomMkdat",
        [
            "Escreve um DAT a partir de uma pasta (nomes, tamanhos e hashes)",
            "Writes a DAT from a folder (names, sizes and hashes)",
            "Escribe un DAT a partir de una carpeta (nombres, tamaños y hashes)",
        ],
    ),
    (
        "cmdRomDiff",
        [
            "Mostra o que mudou entre duas versões de um DAT",
            "Shows what changed between two versions of a DAT",
            "Muestra qué cambió entre dos versiones de un DAT",
        ],
    ),
    (
        "argRomFilter",
        [
            "Só olha os jogos que casam (texto, /regex/, region:Europa; começando com - tira); repita para vários",
            "Only looks at the games that match (text, /regex/, region:Europe; a leading - leaves out); repeat for several",
            "Solo mira los juegos que coinciden (texto, /regex/, region:Europa; con - al principio se excluye); repite para varios",
        ],
    ),
    (
        "cmdRomBatch",
        [
            "Roda, em sequência, os perfis de um arquivo JSON (cada um é o que um comando rom faria)",
            "Runs, one after the other, the profiles of a JSON file (each is what one rom command would do)",
            "Ejecuta, en secuencia, los perfiles de un archivo JSON (cada uno es lo que haría un comando rom)",
        ],
    ),
    (
        "argRomBatchFile",
        [
            "Arquivo JSON: uma lista de perfis, cada um com \"action\", \"name\" e as opções (nomes longos, sem os traços); \"paths\" são os caminhos",
            "JSON file: a list of profiles, each with \"action\", \"name\" and the options (long names, without the dashes); \"paths\" are the paths",
            "Archivo JSON: una lista de perfiles, cada uno con \"action\", \"name\" y las opciones (nombres largos, sin los guiones); \"paths\" son las rutas",
        ],
    ),
    (
        "argRomBatchOnly",
        [
            "Só os perfis com este nome; repita para vários",
            "Only the profiles with this name; repeat for several",
            "Solo los perfiles con este nombre; repite para varios",
        ],
    ),
    (
        "argRomBatchStop",
        [
            "Para no primeiro perfil que falhar (o padrão é seguir para o próximo)",
            "Stops at the first profile that fails (the default is to go on to the next)",
            "Se detiene en el primer perfil que falle (por defecto sigue con el siguiente)",
        ],
    ),
    (
        "romBatchBadFile",
        [
            "O arquivo não é uma lista JSON de perfis",
            "The file is not a JSON list of profiles",
            "El archivo no es una lista JSON de perfiles",
        ],
    ),
    (
        "romBatchNoAction",
        [
            "Um perfil precisa de \"action\": scan, rename, rebuild, fixdat, verify ou empty-quarantine",
            "A profile needs an \"action\": scan, rename, rebuild, fixdat, verify or empty-quarantine",
            "Un perfil necesita \"action\": scan, rename, rebuild, fixdat, verify o empty-quarantine",
        ],
    ),
    (
        "romBatchBadKey",
        [
            "O valor de \"{key}\" deve ser texto, número, verdadeiro/falso ou uma lista",
            "The value of \"{key}\" must be text, a number, true/false or a list",
            "El valor de \"{key}\" debe ser texto, número, verdadero/falso o una lista",
        ],
    ),
    (
        "romBatchRunning",
        [
            "Perfil {n}: {name}",
            "Profile {n}: {name}",
            "Perfil {n}: {name}",
        ],
    ),
    (
        "romBatchNone",
        [
            "Nenhum perfil rodou (confira os nomes de --only)",
            "No profile ran (check the --only names)",
            "Ningún perfil se ejecutó (revisa los nombres de --only)",
        ],
    ),
    (
        "romBatchDone",
        [
            "{n} perfil(is) executado(s)",
            "{n} profile(s) run",
            "{n} perfil(es) ejecutado(s)",
        ],
    ),
    (
        "cmdRomConvert",
        [
            "Converte os arquivos zip, 7z e RAR de uma pasta para outro formato, no lugar (os antigos vão para uma pasta, nunca para a Lixeira; entra no Histórico)",
            "Converts the zip, 7z and RAR files of a folder to another format, in place (the old ones go to a folder, never the Trash; it goes into the History)",
            "Convierte los zip, 7z y RAR de una carpeta a otro formato, en su sitio (los antiguos van a una carpeta, nunca a la Papelera; entra en el Historial)",
        ],
    ),
    (
        "argRomConvertDir",
        [
            "A pasta da coleção (inclui as subpastas)",
            "The collection folder (subfolders included)",
            "La carpeta de la colección (con subcarpetas)",
        ],
    ),
    (
        "argRomConvertFormat",
        [
            "O formato novo: zip, zip-zstd (zip com Zstandard), 7z ou folders (uma pasta por arquivo)",
            "The new format: zip, zip-zstd (zip with Zstandard), 7z or folders (a folder per archive)",
            "El formato nuevo: zip, zip-zstd (zip con Zstandard), 7z o folders (una carpeta por archivo)",
        ],
    ),
    (
        "argRomConvertOriginals",
        [
            "Para onde vão os arquivos antigos (padrão: _replaced dentro da pasta)",
            "Where the old files go (default: _replaced inside the folder)",
            "Adónde van los archivos antiguos (por defecto: _replaced dentro de la carpeta)",
        ],
    ),
    (
        "romConvertPlan",
        [
            "{n} arquivo(s) a converter, {same} já no formato, {conflicts} deixado(s) como está(ão)",
            "{n} file(s) to convert, {same} already in the format, {conflicts} left as they are",
            "{n} archivo(s) a convertir, {same} ya en el formato, {conflicts} dejado(s) como están",
        ],
    ),
    (
        "romConvertAsk",
        [
            "Converter {n} arquivo(s)?",
            "Convert {n} file(s)?",
            "¿Convertir {n} archivo(s)?",
        ],
    ),
    (
        "romConvertDone",
        [
            "{made} convertido(s); {moved} antigo(s) guardado(s) à parte",
            "{made} converted; {moved} old one(s) kept aside",
            "{made} convertido(s); {moved} antiguo(s) guardado(s) aparte",
        ],
    ),
    (
        "romConvertNone",
        ["Não é uma pasta", "Not a folder", "No es una carpeta"],
    ),
    (
        "romConvert_name",
        [
            "já existe um arquivo com o nome novo",
            "a file with the new name exists already",
            "ya existe un archivo con el nombre nuevo",
        ],
    ),
    (
        "romConvert_unreadable",
        [
            "não deu para ler por inteiro",
            "could not be read whole",
            "no se pudo leer entero",
        ],
    ),
    (
        "romConvert_path",
        [
            "tem um nome de arquivo dentro que não é um caminho simples",
            "has a file name inside that is not a plain path",
            "tiene un nombre de archivo dentro que no es una ruta simple",
        ],
    ),
    (
        "cmdRomInside",
        [
            "Dá aos arquivos de dentro dos zips e 7z (e RAR, com um programa RAR) identificados os nomes do DAT, regravando cada arquivo no lugar (o antigo vai para uma pasta; entra no Histórico)",
            "Gives the files inside the identified zips and 7z (and RAR, with a RAR program) the names of the DAT, writing each archive again in place (the old one goes to a folder; it goes into the History)",
            "Da a los archivos de dentro de los zip y 7z (y RAR, con un programa RAR) identificados los nombres del DAT, regrabando cada archivo en su sitio (el antiguo va a una carpeta; entra en el Historial)",
        ],
    ),
    (
        "romInsidePlan",
        [
            "{n} arquivo(s) a regravar, {conflicts} deixado(s) como está(ão)",
            "{n} archive(s) to write again, {conflicts} left as they are",
            "{n} archivo(s) a regrabar, {conflicts} dejado(s) como están",
        ],
    ),
    (
        "romInsideAsk",
        [
            "Regravar {n} arquivo(s) com os nomes do DAT?",
            "Write {n} archive(s) again with the DAT's names?",
            "¿Regrabar {n} archivo(s) con los nombres del DAT?",
        ],
    ),
    (
        "romInsideDone",
        [
            "{made} regravado(s)",
            "{made} written again",
            "{made} regrabado(s)",
        ],
    ),
    (
        "romConvert_rar",
        [
            "um RAR só é regravado com um programa RAR (opção rarProgram): converta antes ou aponte o programa",
            "a RAR is written again only with a RAR program (option rarProgram): convert it first or point to the program",
            "un RAR solo se regraba con un programa RAR (opción rarProgram): conviértalo antes o indique el programa",
        ],
    ),
    (
        "cmdRomPlaylist",
        [
            "Cria playlists .m3u para jogos de vários discos (Nome (Disc 1).cue, Nome (Disc 2).cue… viram Nome.m3u); nunca sobrescreve uma que diz outra coisa",
            "Makes .m3u playlists for games on several discs (Name (Disc 1).cue, Name (Disc 2).cue… become Name.m3u); never overwrites one that says something else",
            "Crea listas .m3u para juegos de varios discos (Nombre (Disc 1).cue, Nombre (Disc 2).cue… pasan a Nombre.m3u); nunca sobrescribe una que dice otra cosa",
        ],
    ),
    (
        "playlistMade",
        ["playlist criada", "playlist made", "lista creada"],
    ),
    (
        "playlistSame",
        [
            "já existe, igual",
            "already there, the same",
            "ya existe, igual",
        ],
    ),
    (
        "playlistDiffers",
        [
            "já existe e diz outra coisa: mantida",
            "already there and says something else: kept",
            "ya existe y dice otra cosa: se mantiene",
        ],
    ),
    (
        "playlistNone",
        [
            "Nenhum jogo de vários discos encontrado",
            "No game on several discs found",
            "Ningún juego de varios discos encontrado",
        ],
    ),
    (
        "playlistWrite",
        [
            "Não consegui gravar a playlist",
            "Could not write the playlist",
            "No pude grabar la lista",
        ],
    ),
    (
        "cmdRomAdjust",
        [
            "Muda arquivos de ROM um a um, sem DAT: completar ou cortar (GBA, DS, 3DS), ordem de bytes do N64, tirar ou pôr cabeçalho. O arquivo novo vai ao lado do original (ou em --out-dir, ou no lugar dele com --replace); tudo entra no Histórico",
            "Changes ROM files one by one, with no DAT: restore or trim (GBA, DS, 3DS), N64 byte order, remove or add a header. The new file goes beside the original (or in --out-dir, or in its place with --replace); it all goes into the History",
            "Cambia archivos de ROM uno a uno, sin DAT: completar o recortar (GBA, DS, 3DS), orden de bytes del N64, quitar o poner cabecera. El archivo nuevo va al lado del original (o en --out-dir, o en su lugar con --replace); todo va al Historial",
        ],
    ),
    (
        "cmdRomAdjustUntrim",
        [
            "Devolve o fim de ROMs cortadas de GBA, DS e 3DS (DS e 3DS pelo cabeçalho, GBA até a próxima potência de 2)",
            "Gives trimmed GBA, DS and 3DS ROMs their end back (DS and 3DS by their header, GBA up to the next power of 2)",
            "Devuelve el final de ROMs recortadas de GBA, DS y 3DS (DS y 3DS por la cabecera, GBA hasta la siguiente potencia de 2)",
        ],
    ),
    (
        "cmdRomAdjustTrim",
        [
            "Corta o fim vazio de ROMs de GBA, DS e 3DS (nunca abaixo do que o cabeçalho diz que é usado)",
            "Cuts off the empty end of GBA, DS and 3DS ROMs (never below what the header says is used)",
            "Recorta el final vacío de ROMs de GBA, DS y 3DS (nunca por debajo de lo que la cabecera dice que se usa)",
        ],
    ),
    (
        "cmdRomAdjustN64",
        [
            "Grava imagens de Nintendo 64 em outra ordem de bytes",
            "Writes Nintendo 64 images in another byte order",
            "Escribe imágenes de Nintendo 64 en otro orden de bytes",
        ],
    ),
    (
        "cmdRomAdjustStrip",
        [
            "Tira o cabeçalho (iNES, FDS, Atari 7800, Lynx, bloco de 512 bytes das copiadoras)",
            "Removes the header (iNES, FDS, Atari 7800, Lynx, the copiers' 512-byte block)",
            "Quita la cabecera (iNES, FDS, Atari 7800, Lynx, bloque de 512 bytes de las copiadoras)",
        ],
    ),
    (
        "cmdRomAdjustInsert",
        [
            "Põe um cabeçalho: o do Super Nintendo ou do Lynx feito do tamanho, ou o de outro arquivo (--from)",
            "Adds a header: the Super Nintendo or Lynx one made from the size, or another file's (--from)",
            "Pone una cabecera: la de Super Nintendo o Lynx hecha del tamaño, o la de otro archivo (--from)",
        ],
    ),
    (
        "argRomAdjustFill",
        [
            "O byte que completa a ROM (sem ele: 00 para GBA, FF para DS e 3DS)",
            "The byte that fills the ROM (without it: 00 for GBA, FF for DS and 3DS)",
            "El byte que completa la ROM (sin él: 00 para GBA, FF para DS y 3DS)",
        ],
    ),
    (
        "argRomAdjustTo",
        [
            "A ordem: z64 (big-endian, a dos DATs), v64 (pares trocados) ou n64 (little-endian)",
            "The order: z64 (big-endian, the DATs'), v64 (pairs swapped) or n64 (little-endian)",
            "El orden: z64 (big-endian, el de los DATs), v64 (pares cambiados) o n64 (little-endian)",
        ],
    ),
    (
        "argRomAdjustKind",
        [
            "O cabeçalho feito do tamanho: snes (512 bytes), lynx (64 bytes) ou fds (16 bytes, Famicom Disk)",
            "The header made from the size: snes (512 bytes), lynx (64 bytes) or fds (16 bytes, Famicom Disk)",
            "La cabecera hecha del tamaño: snes (512 bytes), lynx (64 bytes) o fds (16 bytes, Famicom Disk)",
        ],
    ),
    (
        "argRomAdjustNesDb",
        [
            "Põe o cabeçalho de NES que a base NES 2.0 (nes20db.xml) ou um DAT de NES com cabeçalho dá à ROM",
            "Puts in the NES header the NES 2.0 database (nes20db.xml) or a headered NES DAT gives the ROM",
            "Pone la cabecera de NES que la base NES 2.0 (nes20db.xml) o un DAT de NES con cabecera da a la ROM",
        ],
    ),
    (
        "argRomAdjustFrom",
        [
            "Copia o cabeçalho deste arquivo (uma ROM com cabeçalho, ou um arquivo só com ele)",
            "Copies the header of this file (a ROM with a header, or a file with only it)",
            "Copia la cabecera de este archivo (una ROM con cabecera, o un archivo solo con ella)",
        ],
    ),
    (
        "argRomAdjustReplace",
        [
            "O arquivo novo fica no lugar do original, que vai para _replaced na pasta dele",
            "The new file takes the original's place; the original goes to _replaced in its folder",
            "El archivo nuevo queda en lugar del original, que va a _replaced en su carpeta",
        ],
    ),
    (
        "cmdRomPatch",
        [
            "Aplica a uma ROM um ou mais patches (IPS, IPS32, UPS, BPS, PPF, xdelta), um depois do outro, na ordem dada, gerando uma cópia nova ao lado (ou em --out-dir); o original nunca é tocado e nada é sobrescrito",
            "Applies one or more patches (IPS, IPS32, UPS, BPS, PPF, xdelta) to one ROM, one after the other, in the order given, making a new copy beside it (or in --out-dir); the original is never touched and nothing is overwritten",
            "Aplica a una ROM uno o más parches (IPS, IPS32, UPS, BPS, PPF, xdelta), uno tras otro, en el orden dado, creando una copia nueva al lado (o en --out-dir); el original nunca se toca y nada se sobrescribe",
        ],
    ),
    (
        "argRomPatch",
        [
            "Arquivo de patch; pode repetir, na ordem em que são aplicados. Um UPS ou BPS que diz ser para outro arquivo para tudo ali (pela soma de verificação)",
            "Patch file; may repeat, in the order they are applied. A UPS or BPS patch that says it is for another file stops it there (by checksum)",
            "Archivo de parche; puede repetirse, en el orden en que se aplican. Un UPS o BPS que dice ser para otro archivo lo detiene ahí (por suma de verificación)",
        ],
    ),
    (
        "patchMade",
        [
            "cópia com o patch criada",
            "patched copy made",
            "copia con el parche creada",
        ],
    ),
    (
        "patchArchiveLocked",
        [
            "um arquivo dentro do compactado pede senha",
            "a file in the archive needs a password",
            "un archivo dentro del comprimido pide contraseña",
        ],
    ),
    (
        "patchArchiveRead",
        [
            "não consegui ler o arquivo compactado",
            "could not read the archive",
            "no pude leer el archivo comprimido",
        ],
    ),
    (
        "patchArchiveEmpty",
        [
            "não há ROM no arquivo compactado",
            "there is no ROM in the archive",
            "no hay ninguna ROM en el archivo comprimido",
        ],
    ),
    (
        "patchArchiveMany",
        [
            "há várias ROMs no arquivo compactado: escolha uma",
            "there are several ROMs in the archive: pick one",
            "hay varias ROM en el archivo comprimido: elija una",
        ],
    ),
    (
        "patchArchiveNoSuch",
        [
            "esse arquivo não está dentro do compactado",
            "no such file in the archive",
            "ese archivo no está en el comprimido",
        ],
    ),
    (
        "patchArchiveWrite",
        [
            "não consegui gravar o arquivo compactado",
            "could not write the archive",
            "no pude escribir el archivo comprimido",
        ],
    ),
    (
        "patchArchiveVerify",
        [
            "o arquivo compactado gravado não conferiu ao ser relido e foi apagado",
            "the archive written did not match when read back and was removed",
            "el archivo comprimido escrito no coincidió al releerlo y se borró",
        ],
    ),
    (
        "patchRarAsZip",
        [
            "sem um programa RAR, a cópia é um zip (veja a opção rarProgram)",
            "without a RAR program the copy is a zip (see the rarProgram option)",
            "sin un programa RAR, la copia es un zip (vea la opción rarProgram)",
        ],
    ),
    (
        "argRomPatchInside",
        [
            "Nome da ROM dentro do arquivo compactado (zip, 7z, rar), quando ele tem várias",
            "Name of the ROM inside the archive (zip, 7z, rar), when it holds several",
            "Nombre de la ROM dentro del archivo comprimido (zip, 7z, rar), cuando tiene varias",
        ],
    ),
    (
        "patchUnknown",
        [
            "formato de patch desconhecido (leio IPS, IPS32, UPS, BPS, PPF e xdelta)",
            "unknown patch format (I read IPS, IPS32, UPS, BPS, PPF and xdelta)",
            "formato de parche desconocido (leo IPS, IPS32, UPS, BPS, PPF y xdelta)",
        ],
    ),
    (
        "patchBroken",
        [
            "patch cortado ou inconsistente",
            "patch is cut or inconsistent",
            "parche cortado o inconsistente",
        ],
    ),
    (
        "patchSource",
        [
            "o patch é para outro arquivo",
            "the patch is for another file",
            "el parche es para otro archivo",
        ],
    ),
    (
        "patchChecksum",
        [
            "o patch está danificado (soma de verificação)",
            "the patch is damaged (checksum)",
            "el parche está dañado (suma de verificación)",
        ],
    ),
    (
        "patchResult",
        [
            "o resultado não é o que o patch diz (em geral, o patch é para outra versão da ROM): nada foi gravado",
            "the result is not what the patch says (usually, the patch is for another version of the ROM): nothing was written",
            "el resultado no es lo que dice el parche (en general, el parche es para otra versión de la ROM): no se grabó nada",
        ],
    ),
    (
        "patchNotFor",
        [
            "este patch é para outro arquivo (a soma não bate com a que ele espera; com vários patches, um anterior pode ter mudado o arquivo): nada foi gravado",
            "this patch is for another file (the checksum is not the one it expects; with several patches, one before it may have changed the file): nothing was written",
            "este parche es para otro archivo (la suma no es la que espera; con varios parches, uno anterior puede haber cambiado el archivo): no se grabó nada",
        ],
    ),
    (
        "patchOneRom",
        [
            "escolha um arquivo de ROM só: os patches são aplicados a ele, um depois do outro",
            "pick one ROM file: the patches are applied to it, one after the other",
            "elija un solo archivo de ROM: los parches se le aplican, uno tras otro",
        ],
    ),
    (
        "patchExists",
        [
            "já existe um arquivo com esse nome: mantido",
            "a file with that name is already there: kept",
            "ya existe un archivo con ese nombre: se mantiene",
        ],
    ),
    (
        "patchTooBig",
        [
            "arquivo grande demais para aplicar na memória",
            "file too big to apply in memory",
            "archivo demasiado grande para aplicar en memoria",
        ],
    ),
    (
        "patchRead",
        [
            "não consegui ler o arquivo",
            "could not read the file",
            "no pude leer el archivo",
        ],
    ),
    (
        "patchWrite",
        [
            "não consegui gravar o arquivo",
            "could not write the file",
            "no pude grabar el archivo",
        ],
    ),
    (
        "argRomPatchNoFix",
        [
            "Não corrige as somas de verificação do cabeçalho da ROM depois do patch (por padrão, as que estavam certas antes são refeitas: SNES, Mega Drive, Game Boy, GBA, DS, N64)",
            "Do not put the ROM header checksums right after the patch (by default, those that were right before are redone: SNES, Mega Drive, Game Boy, GBA, DS, N64)",
            "No corrige las sumas de verificación de la cabecera de la ROM tras el parche (por defecto se rehacen las que estaban bien antes: SNES, Mega Drive, Game Boy, GBA, DS, N64)",
        ],
    ),
    ("patchFixed", ["corrigido", "put right", "corregido"]),
    (
        "patchForHeadered",
        [
            "era para a ROM com cabeçalho de copiadora (512 bytes): aplicado assim, e a cópia fica sem o cabeçalho, como a ROM",
            "was made for the ROM with a copier header (512 bytes): applied that way, and the copy stays without the header, like the ROM",
            "era para la ROM con cabecera de copiadora (512 bytes): aplicado así, y la copia queda sin la cabecera, como la ROM",
        ],
    ),
    (
        "patchForHeaderless",
        [
            "era para a ROM sem cabeçalho de copiadora: aplicado depois do cabeçalho, que a cópia mantém",
            "was made for the ROM without a copier header: applied after the header, which the copy keeps",
            "era para la ROM sin cabecera de copiadora: aplicado después de la cabecera, que la copia conserva",
        ],
    ),
    (
        "patchUnsupported",
        [
            "parte do patch que eu não leio (outra compressão ou tabela de códigos)",
            "part of the patch I do not read (another compression or code table)",
            "parte del parche que no leo (otra compresión o tabla de códigos)",
        ],
    ),
    (
        "cmdRomChd",
        [
            "Imagens de disco CHD: criar, conferir, desmontar e recomprimir (com o chdman que o programa traz)",
            "CHD disk images: make, check, take apart and recompress (with the chdman the program carries)",
            "Imágenes de disco CHD: crear, comprobar, deshacer y recomprimir (con el chdman que trae el programa)",
        ],
    ),
    (
        "cmdRomChdCreate",
        [
            "Cria CHDs a partir de .cue, .gdi, .toc, .iso ou imagens de disco rígido; cada um é lido de volta e conferido antes de ficar no lugar",
            "Makes CHDs from .cue, .gdi, .toc, .iso or hard disk images; each is read back and checked before it is put in place",
            "Crea CHD a partir de .cue, .gdi, .toc, .iso o imágenes de disco duro; cada uno se lee de vuelta y se comprueba antes de quedar en su sitio",
        ],
    ),
    (
        "cmdRomChdVerify",
        [
            "Lê CHDs por inteiro e diz se estão íntegros (de pastas, todos os .chd)",
            "Reads CHDs whole and says whether they are sound (for folders, every .chd)",
            "Lee los CHD enteros y dice si están íntegros (de carpetas, todos los .chd)",
        ],
    ),
    (
        "cmdRomChdInfo",
        [
            "Mostra o que é um CHD: versão, tipo, tamanho, compressão e o SHA-1 que os DATs listam",
            "Shows what a CHD is: version, kind, size, compression and the SHA-1 the DATs list",
            "Muestra qué es un CHD: versión, tipo, tamaño, compresión y el SHA-1 que listan los DAT",
        ],
    ),
    (
        "cmdRomChdExtract",
        [
            "Desmonta CHDs: .cue e .bin de um CD, .img de um disco rígido, .iso de um DVD",
            "Takes CHDs apart: .cue and .bin of a CD, .img of a hard disk, .iso of a DVD",
            "Deshace CHD: .cue y .bin de un CD, .img de un disco duro, .iso de un DVD",
        ],
    ),
    (
        "cmdRomChdRecompress",
        [
            "Regrava CHDs com outra compressão (ou na versão atual do formato), em outra pasta",
            "Writes CHDs again with other compression (or the current version of the format), in another folder",
            "Regraba CHD con otra compresión (o en la versión actual del formato), en otra carpeta",
        ],
    ),
    (
        "argRomChdOut",
        [
            "Pasta onde ficam os arquivos novos (ao criar e ao desfazer um CHD, o padrão é ao lado da entrada)",
            "Folder for the new files (when making or taking apart a CHD, the default is beside the input)",
            "Carpeta de los archivos nuevos (al crear o deshacer un CHD, por defecto junto a la entrada)",
        ],
    ),
    (
        "argRomChdPutAway",
        [
            "Depois de conferido, leva os arquivos de origem para a pasta _replaced ao lado (o desfazer devolve)",
            "Once checked, moves the source files to the _replaced folder beside them (undo brings them back)",
            "Una vez comprobado, lleva los archivos de origen a la carpeta _replaced al lado (deshacer los devuelve)",
        ],
    ),
    (
        "argRomChdCodecs",
        [
            "Compressão do chdman, como lzma,zlib,huff,flac ou cdlz,cdzl,cdfl (vazio: a que ele escolhe)",
            "chdman compression, like lzma,zlib,huff,flac or cdlz,cdzl,cdfl (empty: its own choice)",
            "Compresión de chdman, como lzma,zlib,huff,flac o cdlz,cdzl,cdfl (vacío: la que él elige)",
        ],
    ),
    (
        "argRomChdKind",
        [
            "O tipo de disco quando o nome não diz: cd, hd ou dvd",
            "The kind of disk when the name does not say: cd, hd or dvd",
            "El tipo de disco cuando el nombre no lo dice: cd, hd o dvd",
        ],
    ),
    (
        "chdNeedOutDir",
        [
            "Diga a pasta de saída com --out-dir",
            "Name the output folder with --out-dir",
            "Indica la carpeta de salida con --out-dir",
        ],
    ),
    ("chdDamaged", ["DANIFICADO", "DAMAGED", "DAÑADO"]),
    (
        "chdUnavailable",
        [
            "Esta versão do programa não traz o chdman",
            "This build of the program does not carry chdman",
            "Esta versión del programa no trae chdman",
        ],
    ),
    (
        "chdExtract",
        [
            "Não deu para preparar o chdman na pasta de dados do programa",
            "Could not prepare chdman in the data folder of the program",
            "No se pudo preparar chdman en la carpeta de datos del programa",
        ],
    ),
    (
        "chdExists",
        [
            "Já existe um arquivo com esse nome; nada foi sobrescrito",
            "A file with that name exists already; nothing was overwritten",
            "Ya existe un archivo con ese nombre; no se sobrescribió nada",
        ],
    ),
    (
        "chdVerify",
        [
            "O CHD criado não passou na conferência e foi descartado",
            "The CHD made did not pass the check and was discarded",
            "El CHD creado no pasó la comprobación y se descartó",
        ],
    ),
    ("chdStopped", ["Interrompido", "Stopped", "Detenido"]),
    (
        "chdStalled",
        [
            "O chdman parou de responder (uma imagem danificada pode travá-lo) e foi encerrado",
            "chdman stopped answering (a damaged image can make it loop) and was ended",
            "chdman dejó de responder (una imagen dañada puede atascarlo) y se cerró",
        ],
    ),
    (
        "chdUnknownKind",
        [
            "Não sei de que tipo de disco é: diga com --kind",
            "I cannot tell what kind of disk it is: say it with --kind",
            "No sé de qué tipo de disco es: indícalo con --kind",
        ],
    ),
    (
        "chdFailed",
        [
            "O chdman não conseguiu",
            "chdman could not do it",
            "chdman no pudo",
        ],
    ),
    (
        "argRomLink",
        [
            "Com --format folders ou loose: liga os arquivos e as imagens de disco aos originais em vez de copiar (hard: mesma unidade; soft: link simbólico); onde o sistema não deixa, copia. Não vale com --quarantine, nem para arquivos que precisam ser corrigidos (dentro de compactados, cortados, com cabeçalho ou bytes trocados)",
            "With --format folders or loose: links files and disk images to the originals instead of copying (hard: same volume; soft: symbolic link); where the system does not allow it, copies. Not with --quarantine, nor for files that must be put right (inside archives, trimmed, with a header or swapped bytes)",
            "Con --format folders o loose: enlaza los archivos y las imágenes de disco a los originales en vez de copiar (hard: mismo volumen; soft: enlace simbólico); donde el sistema no lo permite, copia. No vale con --quarantine, ni para archivos que hay que corregir (dentro de comprimidos, recortados, con cabecera o bytes cambiados)",
        ],
    ),
    (
        "romLinkQuarantine",
        [
            "Um link aponta para o original: não pode ser usado com a quarentena (que move os originais)",
            "A link points at the original: it cannot be used with the quarantine (which moves the originals)",
            "Un enlace apunta al original: no puede usarse con la cuarentena (que mueve los originales)",
        ],
    ),
    (
        "romLinkFolders",
        [
            "Links só valem para conjuntos em pastas",
            "Links only work for sets as folders",
            "Los enlaces solo valen para conjuntos en carpetas",
        ],
    ),
    (
        "argRomFolders",
        [
            "Em vez de --by-dat: as pastas que este modelo diz, níveis separados por /, como {letter} ou {region}/{letter} (campos: {system} {game} {title} {letter} {region} {languages})",
            "Instead of --by-dat: the folders this pattern says, levels apart by /, like {letter} or {region}/{letter} (fields: {system} {game} {title} {letter} {region} {languages})",
            "En vez de --by-dat: las carpetas que dice este modelo, niveles separados por /, como {letter} o {region}/{letter} (campos: {system} {game} {title} {letter} {region} {languages})",
        ],
    ),
    (
        "argRomGentle",
        [
            "Poupa o computador: um arquivo por vez, com prioridade baixa (mais lento)",
            "Spares the computer: one file at a time, at a low priority (slower)",
            "Cuida el equipo: un archivo a la vez, con prioridad baja (más lento)",
        ],
    ),
    (
        "argRomFixOut",
        [
            "Pasta onde gravar os DATs (padrão: a pasta atual)",
            "Folder to write the DATs to (default: the current folder)",
            "Carpeta donde guardar los DAT (por defecto: la actual)",
        ],
    ),
    (
        "argRomMkFolder",
        ["Pasta a listar", "Folder to list", "Carpeta a listar"],
    ),
    (
        "argRomMkOut",
        [
            "Arquivo DAT a gravar",
            "DAT file to write",
            "Archivo DAT a escribir",
        ],
    ),
    (
        "argRomMkMode",
        [
            "Como os arquivos viram jogos: auto (compactado = jogo), folders (pasta = jogo) ou whole (cada arquivo inteiro = um jogo)",
            "How files become games: auto (an archive = a game), folders (a folder = a game) or whole (each whole file = a game)",
            "Cómo los archivos se vuelven juegos: auto (un comprimido = un juego), folders (una carpeta = un juego) o whole (cada archivo entero = un juego)",
        ],
    ),
    (
        "argRomMkField",
        [
            "Campo do cabeçalho do DAT",
            "DAT header field",
            "Campo del encabezado del DAT",
        ],
    ),
    (
        "argRomMkNoMd5",
        ["Não grava o MD5", "Leave the MD5 out", "No guarda el MD5"],
    ),
    (
        "argRomMkNoSha1",
        [
            "Não grava o SHA1",
            "Leave the SHA1 out",
            "No guarda el SHA1",
        ],
    ),
    (
        "argRomMkLower",
        [
            "Nomes em minúsculas",
            "Lowercase names",
            "Nombres en minúsculas",
        ],
    ),
    (
        "argRomMkClones",
        [
            "Jogos numa subpasta com o nome de outro jogo são seus clones",
            "Games in a subfolder named for another game are its clones",
            "Los juegos en una subcarpeta con el nombre de otro son sus clones",
        ],
    ),
    (
        "argRomMkInherit",
        [
            "DAT de onde herdar descrição, ano e fabricante dos jogos de mesmo nome",
            "DAT to take description, year and maker from, for games of the same name",
            "DAT del que heredar descripción, año y fabricante de los juegos del mismo nombre",
        ],
    ),
    (
        "argRomDiffOld",
        ["DAT antigo", "The old DAT", "DAT antiguo"],
    ),
    ("argRomDiffNew", ["DAT novo", "The new DAT", "DAT nuevo"]),
    (
        "romFolderEmpty",
        [
            "Não há arquivos para listar nessa pasta",
            "There are no files to list in that folder",
            "No hay archivos que listar en esa carpeta",
        ],
    ),
    (
        "romBadFilter",
        [
            "Filtro inválido: uma linha com /expressão/ não é uma expressão regular",
            "Invalid filter: a /expression/ line is not a regular expression",
            "Filtro no válido: una línea /expresión/ no es una expresión regular",
        ],
    ),
    (
        "romFixdatNone",
        [
            "Nada a pedir: não falta nenhum arquivo",
            "Nothing to ask for: no file is missing",
            "Nada que pedir: no falta ningún archivo",
        ],
    ),
    (
        "romFixdatWritten",
        [
            "DAT de faltantes gravado: {path} ({games} jogo(s))",
            "Missing-files DAT written: {path} ({games} game(s))",
            "DAT de faltantes guardado: {path} ({games} juego(s))",
        ],
    ),
    (
        "romDatWritten",
        [
            "DAT gravado: {path} ({games} jogo(s), {files} arquivo(s))",
            "DAT written: {path} ({games} game(s), {files} file(s))",
            "DAT guardado: {path} ({games} juego(s), {files} archivo(s))",
        ],
    ),
    (
        "romBadMode",
        [
            "Valor inválido em --mode: {name} (use auto, folders ou whole)",
            "Invalid value in --mode: {name} (use auto, folders or whole)",
            "Valor no válido en --mode: {name} (usa auto, folders o whole)",
        ],
    ),
    ("romDiffVersions", ["Versões", "Versions", "Versiones"]),
    ("romDiffAdded", ["Novos", "Added", "Nuevos"]),
    ("romDiffRemoved", ["Removidos", "Removed", "Eliminados"]),
    ("romDiffRenamed", ["Renomeados", "Renamed", "Renombrados"]),
    ("romDiffChanged", ["Alterados", "Changed", "Modificados"]),
    ("romDiffSame", ["Iguais", "Unchanged", "Iguales"]),
    (
        "cmdRomRebuild",
        [
            "Monta os conjuntos (um zip ou pasta por jogo) a partir dos arquivos achados, no arranjo pedido; mostra o plano e pergunta antes",
            "Builds the sets (a zip or folder per game) from the files found, in the arrangement asked for; shows the plan and asks first",
            "Monta los conjuntos (un zip o carpeta por juego) con los archivos encontrados, en la disposición pedida; muestra el plan y pregunta antes",
        ],
    ),
    (
        "argRomRebuildTo",
        [
            "Pasta onde os conjuntos são feitos (não pode estar dentro das pastas de origem)",
            "Folder the sets are made in (not inside the source folders)",
            "Carpeta donde se hacen los conjuntos (no puede estar dentro de las carpetas de origen)",
        ],
    ),
    (
        "argRomRebuildMode",
        [
            "Arranjo: split (o clone só tem o que o pai não tem), merged (o pai tem os dos clones), non-merged (cada jogo tem tudo) ou standalone (como non-merged, com a BIOS)",
            "Arrangement: split (a clone holds only what the parent lacks), merged (the parent holds its clones' files), non-merged (every game holds everything) or standalone (like non-merged, with the BIOS)",
            "Disposición: split (el clon solo tiene lo que el padre no), merged (el padre tiene lo de los clones), non-merged (cada juego tiene todo) o standalone (como non-merged, con la BIOS)",
        ],
    ),
    (
        "argRomRebuildFormat",
        [
            "Um zip (zip), um zip com Zstandard (zip-zstd), um 7z (7z) ou uma pasta (folders) por jogo; ou soltos (loose): o jogo de um arquivo só é o próprio arquivo, o de vários é uma pasta",
            "A zip (zip), a Zstandard zip (zip-zstd), a 7z (7z) or a folder (folders) per game; or loose (loose): a game of one file is the file itself, one of several is a folder",
            "Un zip (zip), un zip con Zstandard (zip-zstd), un 7z (7z) o una carpeta (folders) por juego; o sueltos (loose): el juego de un solo archivo es el propio archivo, el de varios es una carpeta",
        ],
    ),
    (
        "argRomPartial",
        [
            "Também monta os conjuntos que não têm todos os arquivos",
            "Also builds the sets that lack some files",
            "También monta los conjuntos a los que les faltan archivos",
        ],
    ),
    (
        "argRomQuarantine",
        [
            "Manda para esta pasta os arquivos usados (compactados só se tudo neles foi usado), em vez de deixá-los",
            "Sends the files used to this folder (archives only when all in them was used) instead of leaving them",
            "Manda a esta carpeta los archivos usados (comprimidos solo si se usó todo) en vez de dejarlos",
        ],
    ),
    (
        "argRomReplaced",
        [
            "Pasta dos conjuntos substituídos (padrão: _replaced dentro do destino)",
            "Folder for replaced sets (default: _replaced in the destination)",
            "Carpeta de los conjuntos reemplazados (por defecto: _replaced dentro del destino)",
        ],
    ),
    (
        "romRebuildVerify",
        [
            "O 7z gravado não confere com o que o DAT pede; foi descartado",
            "The 7z written does not match what the DAT asks for; it was discarded",
            "El 7z escrito no coincide con lo que pide el DAT; se descartó",
        ],
    ),
    (
        "romRebuildNoDest",
        [
            "Diga a pasta de destino",
            "Name the destination folder",
            "Indica la carpeta de destino",
        ],
    ),
    (
        "romRebuildDestInSource",
        [
            "O destino não pode estar dentro das pastas de origem",
            "The destination cannot be inside the source folders",
            "El destino no puede estar dentro de las carpetas de origen",
        ],
    ),
    (
        "romRebuildSource",
        [
            "Não foi possível tirar um arquivo de um compactado de origem",
            "A file could not be taken out of a source archive",
            "No se pudo sacar un archivo de un comprimido de origen",
        ],
    ),
    (
        "romRebuildQuarantineSkipped",
        [
            "Os arquivos usados não foram enviados à quarentena: algum conjunto não foi feito",
            "The files used were not sent to the quarantine: some set was not made",
            "Los archivos usados no se enviaron a la cuarentena: algún conjunto no se hizo",
        ],
    ),
    (
        "romRebuildBadMode",
        [
            "Valor inválido: {name}",
            "Invalid value: {name}",
            "Valor no válido: {name}",
        ],
    ),
    (
        "romRebuildPlan",
        [
            "{n} conjunto(s) a fazer ({replaced} substituindo o que está lá), {same} já certo(s), {partial} incompleto(s) pulado(s), {absent} sem nenhum arquivo, {disks} imagem(ns) de disco sem arquivo, {conflicts} conflito(s)",
            "{n} set(s) to make ({replaced} replacing what is there), {same} already right, {partial} incomplete skipped, {absent} with no file at all, {disks} disk image(s) with no file, {conflicts} conflict(s)",
            "{n} conjunto(s) a hacer ({replaced} reemplazando lo que hay), {same} ya correcto(s), {partial} incompleto(s) omitido(s), {absent} sin ningún archivo, {disks} imagen(es) de disco sin archivo, {conflicts} conflicto(s)",
        ],
    ),
    (
        "romRebuildAsk",
        [
            "Montar {n} conjunto(s)?",
            "Build {n} set(s)?",
            "¿Montar {n} conjunto(s)?",
        ],
    ),
    (
        "romRebuildDone",
        [
            "{made} conjunto(s) feito(s) ({replaced} substituído(s)), {moved} arquivo(s) para a quarentena",
            "{made} set(s) made ({replaced} replaced), {moved} file(s) to the quarantine",
            "{made} conjunto(s) hecho(s) ({replaced} reemplazado(s)), {moved} archivo(s) a la cuarentena",
        ],
    ),
    (
        "romRebuildNothing",
        ["Nada a montar", "Nothing to build", "Nada que montar"],
    ),
    (
        "cmdRomQuarantine",
        [
            "Manda para a Lixeira o que está na pasta de quarentena de uma reconstrução (o desfazer dela não poderá devolver esses arquivos)",
            "Sends what is in a rebuild's quarantine folder to the Trash (that rebuild's undo will not be able to give those files back)",
            "Manda a la Papelera lo que hay en la carpeta de cuarentena de una reconstrucción (su deshacer no podrá devolver esos archivos)",
        ],
    ),
    (
        "argRomQuarantineDir",
        [
            "A pasta de quarentena",
            "The quarantine folder",
            "La carpeta de cuarentena",
        ],
    ),
    (
        "argRomOlderThan",
        [
            "Só o que está lá há mais de N dias",
            "Only what has been there more than N days",
            "Solo lo que lleva allí más de N días",
        ],
    ),
    (
        "argRomQuarantineDry",
        [
            "Só conta o que iria para a Lixeira, sem mandar nada",
            "Only counts what would go to the Trash, sending nothing",
            "Solo cuenta lo que iría a la Papelera, sin enviar nada",
        ],
    ),
    (
        "romQuarantineNone",
        [
            "A quarentena não é uma pasta",
            "The quarantine is not a folder",
            "La cuarentena no es una carpeta",
        ],
    ),
    (
        "romQuarantineWould",
        [
            "{n} item(ns) iriam para a Lixeira ({size}); {kept} ficariam (mais novos)",
            "{n} item(s) would go to the Trash ({size}); {kept} would stay (younger)",
            "{n} elemento(s) irían a la Papelera ({size}); {kept} se quedarían (más nuevos)",
        ],
    ),
    (
        "romQuarantineDone",
        [
            "{n} item(ns) enviados para a Lixeira ({size}); {kept} mantidos (mais novos)",
            "{n} item(s) sent to the Trash ({size}); {kept} kept (younger)",
            "{n} elemento(s) enviados a la Papelera ({size}); {kept} mantenidos (más nuevos)",
        ],
    ),
];

/// A text by its key: the command line's own, else the page's, in the
/// language in use (Portuguese, then English when missing); the key when
/// neither has it.
pub fn raw(key: &str) -> String {
    let i = match lang() {
        "pt" => 0,
        "es" => 2,
        _ => 1,
    };
    if let Some((_, by)) = CLI.iter().find(|(k, _)| *k == key) {
        return by[i].to_string();
    }
    let dict = match i {
        0 => page::PT,
        2 => page::ES,
        _ => page::EN,
    };
    for d in [dict, page::EN, page::PT] {
        if let Ok(at) = d.binary_search_by(|(k, _)| (*k).cmp(key)) {
            return d[at].1.to_string();
        }
    }
    key.to_string()
}

/// Whether the page or the command line has this text.
#[cfg(test)]
pub fn has(key: &str) -> bool {
    raw(key) != key
}

/// A text with its `{vars}` filled in and its counts made singular or
/// plural.
pub fn t(key: &str, vars: &[(&str, &dyn std::fmt::Display)]) -> String {
    fill(&raw(key), vars)
}

/// [`t`] on a text given directly.
pub fn fill(text: &str, vars: &[(&str, &dyn std::fmt::Display)]) -> String {
    let vars: Vec<(&str, String)> = vars.iter().map(|(k, v)| (*k, v.to_string())).collect();
    let text = plurals(text, &vars);
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close)
                if after[..close]
                    .chars()
                    .all(|c| c.is_alphanumeric() || c == '_') =>
            {
                let name = &after[..close];
                match vars.iter().find(|(k, _)| *k == name) {
                    Some((_, v)) => out.push_str(v),
                    None => out.push_str(&rest[open..open + close + 2]),
                }
                rest = &after[close + 1..];
            }
            _ => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Words whose plural is not the singular plus the letters in brackets
/// (the page's table, `src/lib/plurals.json`).
static IRREGULAR: std::sync::LazyLock<Vec<(String, String)>> = std::sync::LazyLock::new(|| {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("../../../src/lib/plurals.json")).unwrap_or_default();
    v["irregular"]
        .as_object()
        .map(|o| {
            o.iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
                .collect()
        })
        .unwrap_or_default()
});

const ENDINGS: &[&str] = &["s", "es", "ns", "is", "ões", "eis", "ies", "m", "n"];

/// A count var's number, also as shown with a thousands separator
/// (`1.931`, `1,931`, `1 931`), as the page's `plurals` reads it.
fn count_of(v: &str) -> Option<i64> {
    let groups: Vec<&str> = v.split(['.', ',', ' ', '\u{a0}', '\u{202f}']).collect();
    let ok = !groups[0].is_empty()
        && groups[0].len() <= 3
        && groups
            .iter()
            .all(|g| !g.is_empty() && g.bytes().all(|b| b.is_ascii_digit()))
        && groups[1..].iter().all(|g| g.len() == 3);
    if groups.len() == 1 {
        return v.parse().ok();
    }
    if !ok {
        return None;
    }
    groups.concat().parse().ok()
}

/// As the page's `plurals`: each `word(s)` and `[one|many]` follows the
/// number before it (the first in the text when none comes before);
/// without numbers, left as is.
fn plurals(text: &str, vars: &[(&str, String)]) -> String {
    // Where each count var stands, and its number.
    let mut numbers: Vec<(usize, i64)> = Vec::new();
    let mut at = 0;
    while let Some(open) = text[at..].find('{') {
        let start = at + open;
        let Some(close) = text[start..].find('}') else {
            break;
        };
        let name = &text[start + 1..start + close];
        if let Some((_, v)) = vars.iter().find(|(k, _)| *k == name)
            && let Some(n) = count_of(v)
        {
            numbers.push((start, n));
        }
        at = start + close + 1;
    }
    if numbers.is_empty() {
        return text.to_string();
    }
    let count_at = |pos: usize| {
        numbers
            .iter()
            .rev()
            .find(|(a, _)| *a < pos)
            .unwrap_or(&numbers[0])
            .1
    };
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        let c = text[i..].chars().next().expect("`i` is inside the text");
        if c == '['
            && let Some(close) = text[i..].find(']')
            && let Some((one, many)) = text[i + 1..i + close].split_once('|')
            && !one.contains('[')
            && !many.contains('|')
        {
            out.push_str(if count_at(i) == 1 { one } else { many });
            i += close + 1;
            continue;
        }
        if c == '(' {
            let rest = &text[i + 1..];
            if let Some(close) = rest.find(')') {
                let end = &rest[..close];
                if ENDINGS.contains(&end) {
                    // The word before, already written.
                    let word_start = out
                        .char_indices()
                        .rev()
                        .take_while(|(_, ch)| ch.is_alphabetic())
                        .last()
                        .map_or(out.len(), |(p, _)| p);
                    let word = out[word_start..].to_string();
                    if count_at(i) != 1 {
                        let whole = format!("{word}({end})").to_lowercase();
                        if let Some((_, plural)) = IRREGULAR.iter().find(|(w, _)| *w == whole) {
                            out.truncate(word_start);
                            out.push_str(plural);
                        } else {
                            out.push_str(end);
                        }
                    }
                    i += close + 2;
                    continue;
                }
            }
        }
        out.push(c);
        i += c.len_utf8();
    }
    out
}

/// An error from the shared code, `code` or `code: detail`, in words (as
/// the page's `tError`).
pub fn error_text(raw: &str) -> String {
    let (code, detail) = raw.split_once(": ").unwrap_or((raw, ""));
    if raw_has(code) {
        let text = raw_text(code);
        if detail.is_empty() {
            text
        } else {
            format!("{text}: {detail}")
        }
    } else {
        raw.to_string()
    }
}

fn raw_has(key: &str) -> bool {
    !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '.') && raw(key) != key
}

fn raw_text(key: &str) -> String {
    raw(key)
}

#[cfg(test)]
mod tests {

    #[test]
    fn plurals_as_the_page() {
        // The cases the window's plurals run too (scripts/plurals-check.ts).
        let v: serde_json::Value =
            serde_json::from_str(include_str!("../../../src/lib/plurals.json")).unwrap();
        for c in v["cases"].as_array().unwrap() {
            let vars: Vec<(&str, String)> = c["vars"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(k, v)| {
                    (
                        k.as_str(),
                        v.as_str().map_or_else(|| v.to_string(), str::to_string),
                    )
                })
                .collect();
            let text = c["text"].as_str().unwrap();
            assert_eq!(
                super::plurals(text, &vars),
                c["out"].as_str().unwrap(),
                "{text}"
            );
        }
    }

    use super::*;

    #[test]
    fn counts_agree() {
        let one: &[(&str, &dyn std::fmt::Display)] = &[("n", &1)];
        let three: &[(&str, &dyn std::fmt::Display)] = &[("n", &3)];
        assert_eq!(
            fill("{n} arquivo(s) que já [tem|têm]", one),
            "1 arquivo que já tem"
        );
        assert_eq!(
            fill("{n} arquivo(s) que já [tem|têm]", three),
            "3 arquivos que já têm"
        );
        assert_eq!(fill("{n} álbum(ns)", three), "3 álbuns");
        assert_eq!(fill("{n} edição(ões)", one), "1 edição");
        assert_eq!(
            fill("Se [descargará|descargarán] {n} subtítulo(s).", one),
            "Se descargará 1 subtítulo."
        );
        assert_eq!(fill("{x} literal {y}", &[("x", &"a")]), "a literal {y}");
    }

    #[test]
    fn page_texts_are_read() {
        let _turn = TEST_LANG.lock().unwrap_or_else(|e| e.into_inner());
        set_lang("pt");
        assert_eq!(raw("rule.replace"), "Substituir texto");
        assert!(has("renamedN"));
        assert_eq!(t("renamedN", &[("n", &2)]), "2 arquivos renomeados");
    }
}
