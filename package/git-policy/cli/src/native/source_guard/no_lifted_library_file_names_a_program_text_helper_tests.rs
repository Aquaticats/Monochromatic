//! What:
//!  The guard on the uses a library's files make of the program's text helpers:
//!  no release file the placement data puts in a lifted library names `js_text` or `json_record`,
//!  the two modules that describe `text-time-and-log-line-formats`
//!  and fold into the program with it.
//! Why:
//!  A library is lifted by moving its folder into a package of its own,
//!  and a file of it that names a file of the program cannot go:
//!  the program is not a crate the library may depend on.
//!  The split's method counts exactly this
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "The crate split":
//!  "for every file of a surviving library,
//!  every use of a file that goes into the program is printed with the item names,
//!  and the run reports how many there are.
//!  A surviving library must show none"),
//!  and round 11 lifts this library,
//!  so a use that grows back here keeps it from standing alone.
//!  The owner decided that text identical to JavaScript's output is not a requirement
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  the owner's answer of 2026-11-07,
//!  section "The owner's words and the rules that bind this"),
//!  so each reader takes the standard library's call or `serde_json` and the guard holds the uses at none.
//! Scope:
//!  every release source of this crate (`release_sources_in`),
//!  placed by the one order `layout-placement/README.md` writes:
//!  a row of the planning data
//!  (`doc/planning/cli-git-source-layout-groups.json`,
//!  `after_the_reformat`),
//!  then the split rule (the longest module of the same source folder that the file's name begins,
//!  on an underscore boundary,
//!  when that module has a row),
//!  then the one target of its source folder,
//!  then a row of `layout-placement/decided/`.
//!  A release file none of those places is outside this guard,
//!  because the placement data says nothing about it;
//!  the check prints how many such files it met,
//!  and the number it prints is the one a round reads when it says the data places no file.
//!  A finding is a code line,
//!  never a comment line:
//!  the text is cut at a leading `//`,
//!  as `source_scan_tests::code_lines` cuts it.
//!  The reading is shared:
//!  `count_naming` and `findings_naming_in` take the module names a guard bans,
//!  so the guard beside this one
//!  (`no_lifted_library_file_names_a_program_push_stop_its_locks_or_its_waits_tests`)
//!  asks the same question of the same tree for the modules it bans.
//! Excuses:
//!  none.
//!  A file of a lifted library that names a text helper is a use the lift cannot carry,
//!  so the guard has no list to grow and none to shrink.
//! Anchor:
//!  `the_four_readers_this_round_cleared_are_still_placed_in_the_library` fails when the reading stops placing those
//!  four files in the library,
//!  and the check itself fails when its reading placed no release file in any lifted library,
//!  so a reading that reached nothing cannot pass for a tree with no use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lifted = readLiftedLibraries(); // package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json
//! const placements = readPlacements(); // doc/planning/cli-git-source-layout-groups.json
//! const found = releaseSources().filter((file) => lifted.includes(libraryOf(file)))
//!   .flatMap((file) => codeLines(file).filter((line) => /js_text|json_record/.test(line)));
//! assert(found.length === 0, found.join('\n'));
//! ```

/// The JSON reader the planning data,
/// the decided rows and the lifted list are read with.
use serde_json::{
    Map,
    Value,
};
/// The map each placement table is keyed by,
/// sorted so a failure message reads in one order on every run.
use std::collections::BTreeMap;
/// The borrowed and owned file system paths this reading builds and opens.
/// `Path` is the borrowed sibling of `PathBuf`,
/// which owns the text it names.
use std::path::{
    Path,
    PathBuf,
};

/// The two modules a lifted library may not name,
/// by the module name their path ends with.
///  `js_text` holds the JavaScript-shaped text operations and `json_record` the compact JSON records;
///  both are `text-time-and-log-line-formats`' files,
///  which the project folds into the program,
///  so naming either is naming a file the library cannot carry.
pub(crate) const TEXT_HELPERS: &[&str] = &["js_text", "json_record"];

/// The planning data's own file,
/// relative to the repository's root.
///  It holds `after_the_reformat.placements` and `after_the_reformat.folder_placement`,
///  which the mover reads for the same question.
pub(crate) const THE_PLANNING_DATA: &str = "doc/planning/cli-git-source-layout-groups.json";

/// The rows a round wrote for the files neither the data nor a rule places,
/// under this crate's folder.
///  One file per source folder,
/// a JSON object from a path under `src/` to its row.
pub(crate) const THE_DECIDED_ROWS: &str = "layout-placement/decided";

/// The list of the libraries that become packages of their own,
/// under this crate's folder.
///  A library named there is lifted;
/// the four folded names are not in it,
///  because a folded name becomes a folder of the program and a use of it is no debt.
pub(crate) const THE_LIFTED_LIST: &str = "layout-placement/the-libraries-the-split-lifts.json";

/// The key the lifted list holds the lifted libraries under,
/// which is the plan's own sentence rather than a word this check chose.
pub(crate) const THE_LIFTED_KEY: &str = "lifted, in the order of the lifts";

/// The key the planning data holds the three facts under.
pub(crate) const THE_FORMAT_KEY: &str = "after_the_reformat";

/// What:
///  `pub(crate) struct ThePlan { ... }` is the placement data read once,
///  with the answer this guard asks of it:
///  which library a source file's folder goes to.
///  The siblings a reader might expect are a `Vec` of every row and a `HashMap`:
///  a `BTreeMap` keeps the order a failure message is read in,
///  and the rows are looked up by name rather than walked.
/// Why:
///  Eight hundred rows would be walked once per source file otherwise,
///  and a message that names a file's library reads in one order on every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePlan = { placements: Map<string, string>; oneTarget: Map<string, string>; decided: Map<string, string>; lifted: Set<string>; stemsOfFolder: Map<string, string[]> };
/// ```
pub(crate) struct ThePlan {
    /// Each module name the data has a row for,
    /// mapped to the library (or `cli`) it goes to.
    placements: BTreeMap<String, String>,
    /// Each source folder the data gives exactly one target,
    /// mapped to the library of that target.
    one_target: BTreeMap<String, String>,
    /// Each path under `src/native` a decided row places,
    /// mapped to the library it goes to.
    decided: BTreeMap<String, String>,
    /// The libraries that become packages of their own,
    /// in the order the list gives them.
    lifted: Vec<String>,
    /// Each source folder's module names,
    /// which the split rule reads to find the module a new file was split from.
    stems_of_a_folder: BTreeMap<String, Vec<String>>,
}

/// What:
///  `impl ThePlan { ... }` holds the reading and the one question this guard asks of it.
/// Why:
///  The check and its fixture use the same reading,
///  so a fixture's planted data is read exactly as the real one is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ThePlan { static of(texts, files) {...} place(file: string): string | undefined {...} isLifted(library: string): boolean {...} }
/// ```
impl ThePlan {
    /// What:
    ///  `pub(crate) fn read(source_files: &[String]) -> Result<Self, String>` reads the planning data,
    ///  the decided rows and the lifted list from the tree,
    ///  and keys the module names by the source folder each one stands in.
    ///  `&[String]` borrows the crate's release file list;
    ///  the owned `String`s inside are the paths this answer keeps.
    /// Why:
    ///  The split rule asks which modules stand in one source folder,
    ///  and only the tree itself answers that,
    ///  so the file list is an input rather than a second list of names.
    ///  A file that cannot be read stops the check with its own name,
    ///  which is why every read answers `Result<Self, String>`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ThePlan.read(files) // reads three files and throws the path it could not read
    /// ```
    pub(crate) fn read(source_files: &[String]) -> Result<Self, String> {
        // The crate's own folder, which the three data files stand under.
        let crate_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        // The repository's own folder, three levels above the crate's.
        let repository: PathBuf = crate_folder.join("..").join("..").join("..");
        let planning: String = read_text(repository.join(THE_PLANNING_DATA).as_path())?;
        let lifted: String = read_text(crate_folder.join(THE_LIFTED_LIST).as_path())?;
        return Self::of(
            planning.as_str(),
            lifted.as_str(),
            &crate_folder,
            source_files,
        );
    }

    /// What:
    ///  `pub(crate) fn of(planning, lifted, crate_folder, source_files) -> Result<Self, String>` builds the answer from
    ///  the two texts a caller read and the folder the decided rows stand in.
    ///  `&str` borrows those texts;
    ///  the crate folder is a path because a `read_dir` needs one.
    /// Why:
    ///  The fixture supplies planted texts and no tree,
    ///  so every rule the real check uses is exercised by a document the fixture writes itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ThePlan.of(planningText, liftedText, '/crate', ['lock/a.rs'])
    /// ```
    pub(crate) fn of(
        planning: &str,
        lifted: &str,
        crate_folder: &Path,
        source_files: &[String],
    ) -> Result<Self, String> {
        // The planning data's whole document, or the reason it is not JSON.
        let data: Value = serde_json::from_str(planning)
            .map_err(|error| return format!("{THE_PLANNING_DATA} is not JSON: {error}"))?;
        let after: &Map<String, Value> = object_of(&data, THE_FORMAT_KEY, THE_PLANNING_DATA)?;
        // The rows the rescan wrote, one per module the data knows.
        let placements: BTreeMap<String, String> =
            library_of_each_row(object_of_map(after, "placements", THE_PLANNING_DATA)?)?;
        // The folders the data gives one target, with that target's library.
        let one_target: BTreeMap<String, String> = one_target_of_each_folder(object_of_map(
            after,
            "folder_placement",
            THE_PLANNING_DATA,
        )?)?;
        // The libraries that become packages of their own.
        let lifted_value: Value = serde_json::from_str(lifted)
            .map_err(|error| return format!("{THE_LIFTED_LIST} is not JSON: {error}"))?;
        let mut libraries: Vec<String> = Vec::<String>::new();
        for item in array_of(&lifted_value, THE_LIFTED_KEY, THE_LIFTED_LIST)? {
            libraries.push(text_of_value(item, THE_LIFTED_LIST)?.to_owned());
        }
        // Each source folder's module names, which the split rule reads.
        let mut stems_of_a_folder: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for relative in source_files {
            let folder: String = folder_of(relative);
            stems_of_a_folder
                .entry(folder)
                .or_default()
                .push(stem_of(relative));
        }
        return Ok(Self {
            placements,
            one_target,
            decided: read_decided_rows(crate_folder)?,
            lifted: libraries,
            stems_of_a_folder,
        });
    }

    /// What:
    ///  `pub(crate) fn place(&self, relative: &str) -> Option<String>` is the library the plan puts one source file's
    ///  folder in,
    ///  or nothing when the data and its rules place the file nowhere.
    ///  `Option<String>` is "a library,
    ///  or nothing",
    ///  the owned `String` being the library's own name.
    /// Why:
    ///  This is the whole question the guard asks of the data,
    ///  in the one order the mover uses,
    ///  so a file this answer leaves unplaced is a file the mover would refuse.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plan.place('lock/index_lock_holder_parsers.rs') // 'starting-and-watching-programs'
    /// ```
    pub(crate) fn place(
        &self,
        relative: &str,
    ) -> Option<String> {
        // The row a round decided for this exact file comes first in that order's reading of the file's own name.
        if let Some(library) = self.decided.get(relative) {
            // The decided row's library, which is the one the mover would move the file into.
            return Some(library.clone());
        }
        let stem: String = stem_of(relative);
        // The planning data's own row for this module.
        if let Some(library) = self.placements.get(stem.as_str()) {
            return Some(library.clone());
        }
        let folder: String = folder_of(relative);
        // The longest module of this folder whose name this file's name begins, on an underscore boundary.
        let mut split_from: Option<&String> = None;
        if let Some(stems) = self.stems_of_a_folder.get(folder.as_str()) {
            for candidate in stems {
                if !self.placements.contains_key(candidate.as_str()) {
                    continue;
                }
                if !stem.starts_with(format!("{candidate}_").as_str()) {
                    continue;
                }
                match split_from {
                    Some(longest) if longest.len() >= candidate.len() => {}
                    _ => split_from = Some(candidate),
                }
            }
        }
        if let Some(subject) = split_from {
            return self.placements.get(subject.as_str()).cloned();
        }
        return self.one_target.get(folder.as_str()).cloned();
    }

    /// What:
    ///  `pub(crate) fn is_lifted(&self, library: &str) -> bool` answers whether a library becomes a package of its own.
    ///  `&str` borrows the library's name,
    ///  which the caller already holds.
    /// Why:
    ///  The ban is about lifted libraries only:
    ///  a file the data places in the program itself may name the program's files as much as it likes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plan.isLifted('starting-and-watching-programs') // true
    /// ```
    pub(crate) fn is_lifted(
        &self,
        library: &str,
    ) -> bool {
        return self.lifted.iter().any(|known| return known == library);
    }
}

/// What:
///  `pub(crate) struct TheCount { ... }` is what one run of the check read:
///  how many code lines name one of the modules the guard bans,
///  how many release files the plan placed in a lifted library,
///  and how many release files it placed nowhere.
///  The siblings a reader might expect are three separate numbers;
///  one record keeps the three together,
///  so a message that quotes one quotes the others.
/// Why:
///  A count of findings says nothing when the reading reached nothing,
///  so a count of zero passes as "none" over a reading that never looked.
///  Both guards of this folder read one `TheCount`,
///  because they ask one question of the tree and differ only in the modules they ban.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCount = { lines: string[]; placed: number; unplaced: number };
/// ```
pub(crate) struct TheCount {
    /// Each finding,
    /// as `<file>:<line> names <module>`.
    pub(crate) lines: Vec<String>,
    /// How many release files the plan placed in a lifted library.
    pub(crate) placed: usize,
    /// How many release files the plan placed nowhere.
    pub(crate) unplaced: usize,
}

/// What:
///  `pub(crate) fn count(root, sources, plan) -> TheCount` is the guard's one measurement:
///  every code line of a release file the plan places in a lifted library that names a text helper.
///  `&Path` borrows the source root,
///  and `&[(String, String)]` borrows the pairs of file and text a caller read.
/// Why:
///  The fixture hands planted pairs and the real check hands this crate's release files,
///  so both read one body,
///  and a file the check cannot read is the caller's to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const count = (sources, plan) => ({ lines: sources.flatMap(([file, text]) => ...), placed, unplaced });
/// ```
pub(crate) fn count(
    sources: &[(String, String)],
    plan: &ThePlan,
) -> TheCount {
    return count_naming(sources, plan, TEXT_HELPERS);
}

/// What:
///  `pub(crate) fn count_naming(sources, plan, names) -> TheCount` is the same measurement for any set of program module
///  names: every code line of a release file the plan places in a lifted library that names one of `names`.
///  `&[&str]` borrows the names a guard bans,
///  which every guard over a lifted library's uses writes once.
/// Why:
///  Two guards of this folder ask one question of the tree and differ only in the modules they ban,
///  so one body answers both and a reading that reached nothing is reported the same way by both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countNaming = (sources, plan, names) => ({ lines: sources.flatMap(([file, text]) => ...), placed, unplaced });
/// ```
pub(crate) fn count_naming(
    sources: &[(String, String)],
    plan: &ThePlan,
    names: &[&str],
) -> TheCount {
    let mut lines: Vec<String> = Vec::<String>::new();
    let mut placed: usize = 0;
    let mut unplaced: usize = 0;
    for (relative, text) in sources {
        let Some(library) = plan.place(relative.as_str()) else {
            unplaced += 1;
            continue;
        };
        if !plan.is_lifted(library.as_str()) {
            continue;
        }
        placed += 1;
        lines.extend(findings_naming_in(relative.as_str(), text.as_str(), names));
    }
    return TheCount {
        lines,
        placed,
        unplaced,
    };
}

/// What:
///  `pub(crate) fn findings_in(relative, text) -> Vec<String>` is each code line of one file that names a text helper.
/// Why:
///  A guard over a whole tree needs the line number a reader can open,
///  and a comment line that names a helper is a file's own words about it and never a use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('\n').flatMap((line, i) => line.trimStart().startsWith('//') ? [] : HELPERS.filter((m) => line.includes(m)).map((m) => `${relative}:${i + 1} names ${m}`))
/// ```
pub(crate) fn findings_in(
    relative: &str,
    text: &str,
) -> Vec<String> {
    return findings_naming_in(relative, text, TEXT_HELPERS);
}

/// What:
///  `pub(crate) fn findings_naming_in(relative, text, names) -> Vec<String>` is each code line of one file that names one of
///  the modules `names`.
/// Why:
///  The line number a reader can open is the same finding whichever module a guard bans,
///  and a comment line that names one is a file's own words about it and never a use,
///  so both guards cut them the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('\n').flatMap((line, i) => line.trimStart().startsWith('//') ? [] : names.filter((m) => line.includes(m)).map((m) => `${relative}:${i + 1} names ${m}`))
/// ```
pub(crate) fn findings_naming_in(
    relative: &str,
    text: &str,
    names: &[&str],
) -> Vec<String> {
    let mut found: Vec<String> = Vec::<String>::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        for name in names {
            if !line.contains(name) {
                continue;
            }
            found.push(format!("{relative}:{} names `{name}`", index + 1));
        }
    }
    return found;
}

/// What:
///  `fn read_text(path: &Path) -> Result<String, String>` is one file's whole text,
///  or a sentence naming the file that could not be read.
///  The owned `String` is the text,
///  whose sibling `&str` cannot outlive this read.
/// Why:
///  Every read here is of a file this repository commits,
///  so a failure is a mistake in the tree and must stop the check by name rather than pass as an empty document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readText = (path: string): string => { const text = readFileSync(path, 'utf8'); if (!text) throw new Error(`${path} cannot be read`); return text; }
/// ```
fn read_text(path: &Path) -> Result<String, String> {
    return std::fs::read_to_string(path)
        .map_err(|error| return format!("{} cannot be read: {error}", path.display()));
}

/// What:
///  `fn read_decided_rows(crate_folder: &Path) -> Result<BTreeMap<String, String>, String>` is every row under
///  `layout-placement/decided/`,
///  keyed by the path under `src/` its file names.
/// Why:
///  A round writes a row there for a file no rule places,
///  and the mover reads them last,
///  so this reading keeps that order and that file set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of readdirSync(decided)) rows.push(...Object.entries(JSON.parse(readFileSync(name)).map(...)))
/// ```
fn read_decided_rows(crate_folder: &Path) -> Result<BTreeMap<String, String>, String> {
    let folder: PathBuf = crate_folder.join(THE_DECIDED_ROWS);
    let listing = std::fs::read_dir(folder.as_path())
        .map_err(|error| return format!("{} cannot be read: {error}", folder.display()))?;
    let mut rows: BTreeMap<String, String> = BTreeMap::new();
    for entry in listing {
        // One directory entry, or the reason the folder could not be listed further.
        let readable = entry
            .map_err(|error| return format!("{} cannot be listed: {error}", folder.display()))?;
        // The entry's own path, which a row is read from.
        let path: PathBuf = readable.path();
        if path
            .extension()
            .is_none_or(|extension| return extension != std::ffi::OsStr::new("json"))
        {
            continue;
        }
        // The row file's text, or the reason it could not be read.
        let text: String = read_text(path.as_path())?;
        // The row file's own name, as the sentence a refused row names it by.
        let at: String = path.display().to_string();
        let document: Value = serde_json::from_str(text.as_str())
            .map_err(|error| return format!("{at} is not JSON: {error}"))?;
        let Value::Object(rows_of_one_folder) = document else {
            return Err(format!("{at} is not a JSON object"));
        };
        for (relative, row) in rows_of_one_folder {
            let row_map: &Map<String, Value> = row
                .as_object()
                .ok_or_else(|| return format!("{at}: the row of {relative} is not an object"))?;
            rows.insert(relative, text_of(row_map, "crate", at.as_str())?.to_owned());
        }
    }
    return Ok(rows);
}

/// What:
///  `fn library_of_each_row(rows: &Map<String, Value>) -> Result<BTreeMap<String, String>, String>` is the planning
///  data's `placements` read as module name to library name.
/// Why:
///  The target folder and the new file name are the mover's business;
///  the library is the one fact this guard asks of a row.
///  A row is a list of three texts,
///  `[crate, target folder, file name]`,
///  which is the shape `doc/planning/cli-git-source-layout-groups.json` writes,
///  so the library is its first entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const libraries = new Map(Object.entries(placements).map(([module, row]) => [module, row[0]]));
/// ```
fn library_of_each_row(rows: &Map<String, Value>) -> Result<BTreeMap<String, String>, String> {
    let mut libraries: BTreeMap<String, String> = BTreeMap::new();
    for (module, row) in rows {
        // The row's own list of three texts, or the reason a row is not one.
        let row_list: &Vec<Value> = row.as_array().ok_or_else(|| {
            return format!("the planning data's row of {module} is not a list");
        })?;
        // The library the row's first entry names, which is the crate or `cli` for the program.
        let library: &str = row_list
            .first()
            .ok_or_else(|| return format!("the planning data's row of {module} is empty"))
            .and_then(|entry| return text_of_value(entry, THE_PLANNING_DATA))?;
        libraries.insert(module.clone(), library.to_owned());
    }
    return Ok(libraries);
}

/// What:
///  `fn one_target_of_each_folder(folders: &Map<String, Value>) -> Result<BTreeMap<String, String>, String>` is each
///  source folder the data gives exactly one target,
///  with that target's library.
/// Why:
///  A folder with two targets places no file by itself,
///  so it must be left out rather than guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [folder, targets] of Object.entries(folderPlacement)) if (targets.length === 1) oneTarget.set(folder, targets[0].target.split('/')[0]);
/// ```
fn one_target_of_each_folder(
    folders: &Map<String, Value>
) -> Result<BTreeMap<String, String>, String> {
    let mut one_target: BTreeMap<String, String> = BTreeMap::new();
    for (folder, targets) in folders {
        // The targets of this folder, which is a list of records.
        let Some(list) = targets.as_array() else {
            return Err(format!(
                "the planning data's folder {folder} is not a list of targets"
            ));
        };
        if list.len() != 1 {
            continue;
        }
        // The one target's record.
        let target: &Map<String, Value> = list[0].as_object().ok_or_else(|| {
            return format!("the planning data's target of {folder} is not an object");
        })?;
        // The target's own words, `crate/folder`.
        let named: &str = text_of(target, "target", THE_PLANNING_DATA)?;
        // The library the target's words begin with.
        let library: &str = named
            .split_once('/')
            .map(|(library, _folder)| return library)
            .unwrap_or(named);
        one_target.insert(folder.clone(), String::from(library));
    }
    return Ok(one_target);
}

/// What:
///  `fn object_of(value, key, at) -> Result<&Map<String, Value>, String>` is one field of a JSON object,
///  as an object.
///  `&Map<String, Value>` borrows a field of the document the caller still holds.
/// Why:
///  Every data file here is an object of objects,
///  and a field of the wrong shape must stop the check naming the file rather than read as absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const objectOf = (value: unknown, key: string, at: string) => { const field = value[key]; if (typeof field !== 'object' || field === null || Array.isArray(field)) throw new Error(`${at}: no object under ${key}`); return field; }
/// ```
fn object_of<'a>(
    value: &'a Value,
    key: &str,
    at: &str,
) -> Result<&'a Map<String, Value>, String> {
    return value
        .get(key)
        .and_then(Value::as_object)
        .ok_or_else(|| return format!("{at}: no object under `{key}`"));
}

/// What:
///  `fn object_of_map(object, key, at) -> Result<&Map<String, Value>, String>` is one field of a JSON object read from a
///  record the caller already holds.
///  `&Map<String, Value>` borrows a field of that record.
/// Why:
///  The planning data nests its rows one level down,
///  and a reading that wrapped that level again would copy the whole table to ask one question of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const objectOfMap = (record: Record<string, unknown>, key: string, at: string) => { const field = record[key]; if (typeof field !== 'object' || field === null || Array.isArray(field)) throw new Error(`${at}: no object under ${key}`); return field; }
/// ```
fn object_of_map<'a>(
    object: &'a Map<String, Value>,
    key: &str,
    at: &str,
) -> Result<&'a Map<String, Value>, String> {
    return object
        .get(key)
        .and_then(Value::as_object)
        .ok_or_else(|| return format!("{at}: no object under `{key}`"));
}

/// What:
///  `fn text_of(object, key, at) -> Result<&str, String>` is one field of a JSON object,
///  as text.
///  `&str` borrows a field of the document the caller still holds,
///  whose owned sibling is `String`.
/// Why:
///  A row's library must be text;
///  a number or a missing field is a broken document and stops the check by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textOf = (record, key, at) => { const field = record[key]; if (typeof field !== 'string') throw new Error(`${at}: no text under ${key}`); return field; }
/// ```
fn text_of<'a>(
    object: &'a Map<String, Value>,
    key: &str,
    at: &str,
) -> Result<&'a str, String> {
    return object
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| return format!("{at}: no text under `{key}`"));
}

/// What:
///  `fn array_of<'a>(value: &'a Value, key: &str, at: &str) -> Result<&'a Vec<Value>, String>` is one field of a JSON
///  object,
///  as a list.
/// Why:
///  The lifted list is one array of names;
///  a document that holds something else stops the check by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arrayOf = (value, key, at) => { const field = value[key]; if (!Array.isArray(field)) throw new Error(`${at}: no list under ${key}`); return field; }
/// ```
fn array_of<'a>(
    value: &'a Value,
    key: &str,
    at: &str,
) -> Result<&'a Vec<Value>, String> {
    return value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| return format!("{at}: no list under `{key}`"));
}

/// What:
///  `fn text_of_value(value: &Value, at: &str) -> Result<&str, String>` is one JSON value,
///  as text.
/// Why:
///  Every entry of the lifted list is a library's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textOfValue = (value, at) => { if (typeof value !== 'string') throw new Error(`${at}: no text at an entry`); return value; }
/// ```
fn text_of_value<'a>(
    value: &'a Value,
    at: &str,
) -> Result<&'a str, String> {
    return value
        .as_str()
        .ok_or_else(|| return format!("{at}: an entry is not text"));
}

/// What:
///  `fn folder_of(relative: &str) -> String` is the source folder a file's path names,
///  as the planning data spells a folder (`native/lock`).
/// Why:
///  The split rule and the one-target rule are both asked of a folder,
///  and a path under `src/native` is the one identity every source is named by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderOf = (relative: string): string => `native/${relative.split('/').slice(0, -1).join('/')}`;
/// ```
pub(crate) fn folder_of(relative: &str) -> String {
    return format!(
        "native/{}",
        relative
            .rsplit_once('/')
            .map(|(folder, _file)| return folder)
            .unwrap_or("")
    );
}

/// What:
///  `fn stem_of(relative: &str) -> String` is a file's module name:
///  its last path part without `.rs`,
///  which is the name the planning data's rows are keyed by.
/// Why:
///  Every row,
///  and the split rule,
///  is written in module names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stemOf = (relative: string): string => relative.split('/').at(-1)!.replace(/\.rs$/, '');
/// ```
pub(crate) fn stem_of(relative: &str) -> String {
    // The last path part, which always exists for a source path.
    let name: &str = relative.rsplit('/').next().unwrap_or(relative);
    return String::from(name.strip_suffix(".rs").unwrap_or(name));
}

/// What:
///  `fn sources_with_text(root) -> Result<Vec<(String, String)>, String>` reads every release source one at a time and
///  keeps the pairs of file and text.
/// Why:
///  The check asks one question of the whole release tree,
///  and this crate's sources are 46,090,082 bytes (issue 6598),
///  so the reading is one file's text at a time and this list is what a caller hands the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sources = releaseSources(root).map((p) => [p, readFileSync(p, 'utf8')]);
/// ```
pub(crate) fn sources_with_text(root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut kept: Vec<(String, String)> = Vec::<(String, String)>::new();
    for path in super::release_sources_in(root, super::source_scan_tests::real_roots().as_slice())?
    {
        let text: String = read_text(root.join(path.as_str()).as_path())?;
        kept.push((path, text));
    }
    return Ok(kept);
}

/// No code line of a release file the plan places in a lifted library names a text helper.
#[test]
fn no_release_file_a_lifted_library_is_placed_in_names_a_text_helper() {
    let root: PathBuf = super::source_scan_tests::source_root();
    let sources: Vec<(String, String)> =
        sources_with_text(root.as_path()).expect("this crate's release sources");
    // The release files' paths alone, which the split rule needs to find a folder's modules.
    let files: Vec<String> = sources
        .iter()
        .map(|(relative, _text)| return relative.clone())
        .collect();
    let plan: ThePlan =
        ThePlan::read(files.as_slice()).expect("the placement data and the lifted list");
    let counted: TheCount = count(sources.as_slice(), &plan);
    // The one line this check prints, so a passing run says what it read and not only that it passed.
    println!(
        "lifted libraries: {} release files placed, {} placed nowhere, {} code lines naming a text helper",
        counted.placed,
        counted.unplaced,
        counted.lines.len()
    );
    assert!(
        counted.placed > 0,
        "the placement data placed no release file in any lifted library, so a reading of {} files says nothing about the uses that keep one from standing alone",
        sources.len()
    );
    assert!(
        counted.lines.is_empty(),
        "{} code line(s) of release files the plan places in a lifted library name a text helper, and a lifted library cannot name a file of the program: {}",
        counted.lines.len(),
        counted.lines.join("; ")
    );
}

/// The four readers this round cleared are still placed in the library by the reading,
/// so a reading that misplaced them fails here instead of passing the ban silently.
#[test]
fn the_four_readers_this_round_cleared_are_still_placed_in_the_library() {
    let root: PathBuf = super::source_scan_tests::source_root();
    let sources: Vec<(String, String)> =
        sources_with_text(root.as_path()).expect("this crate's release sources");
    let files: Vec<String> = sources
        .iter()
        .map(|(relative, _text)| return relative.clone())
        .collect();
    let plan: ThePlan =
        ThePlan::read(files.as_slice()).expect("the placement data and the lifted list");
    // The files this round moved the standard library's calls into, by the library they are read for.
    let readers: &[&str] = &[
        "lock/index_lock_holder_parsers.rs",
        "process/process_identity.rs",
        "process/process_start.rs",
        "process/quiet_ledger.rs",
    ];
    for relative in readers {
        let placed: Option<String> = plan.place(relative);
        assert_eq!(
            placed.as_deref(),
            Some("starting-and-watching-programs"),
            "the placement data puts {relative} in {placed:?}, so this guard no longer reads the files it was written for"
        );
    }
}

/// A planted line in a file the plan places in a lifted library is a finding,
/// and the same line reads as nothing when the plan places the file in the program.
#[test]
fn a_planted_name_is_a_finding_only_where_the_plan_places_the_file_in_a_lifted_library() {
    let planning: &str = r#"{"after_the_reformat":{"placements":{"a_placed_module":["starting-and-watching-programs","reading","a_placed_module"],"a_program_module":["cli","the_lock","a_program_module"]},"folder_placement":{}}}"#;
    let lifted: &str =
        r#"{"lifted, in the order of the lifts":["starting-and-watching-programs"]}"#;
    let crate_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let files: Vec<String> = vec![
        String::from("lock/a_placed_module.rs"),
        String::from("lock/a_program_module.rs"),
        String::from("lock/a_module_no_rule_places.rs"),
    ];
    let plan: ThePlan = ThePlan::of(planning, lifted, crate_folder.as_path(), files.as_slice())
        .expect("the planted documents");
    let planted: &str = "let a_name: &str = js_text::trim_javascript(text);\n// a comment naming `json_record` is no use\n";
    let sources: Vec<(String, String)> = files
        .iter()
        .map(|relative| return (relative.clone(), String::from(planted)))
        .collect();
    let counted: TheCount = count(sources.as_slice(), &plan);
    assert_eq!(
        counted.lines,
        vec![String::from("lock/a_placed_module.rs:1 names `js_text`")],
        "the planted name was read as {:?}, and only a file the plan places in a lifted library may be a finding",
        counted.lines
    );
    assert_eq!(
        counted.placed, 1,
        "the planted files placed in a lifted library"
    );
    assert_eq!(
        counted.unplaced, 1,
        "the planted files no rule places, which the guard must count and cannot read"
    );
    assert!(!plan.is_lifted("cli"), "the program is no lifted library");
}
