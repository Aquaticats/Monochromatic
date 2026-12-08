//! The ban on changing the directory of the process:
//! no source of this crate moves it,
//! so a control that needs the code under test to start somewhere passes that
//! directory as an input instead.
//! The current directory belongs to the whole process,
//! and `cargo test` runs a crate's tests as threads of one process,
//! so a control that moved it made every other control read its fixture,
//! or a fixture it had already deleted
//! (issue 6454).
//!
//! The same fact decides the second ban this file carries:
//! the directory a command was started in is read once,
//! where the command begins,
//! and a release file the split places in a lifted library neither reads it
//! nor names a ceiling the program owns.
//! The ban that begins after the controls of the first one says what it reads,
//! which files it covers,
//! and what keeps it from passing every tree.

use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::path::{
    Path,
    PathBuf,
};

use crate::source_guard::source_scan_banned_lines_tests::{
    HoldingLine,
    lines_holding_one_of,
};
use crate::source_guard::source_scan_tests::{
    CrateRoot,
    SourceFile,
    classified_sources,
    real_roots,
    source_root,
    write_tree,
};

/// The call whose presence is a finding.
/// A control that wants the code under test to start in a fixture passes the fixture's path
/// (`crate::foundation::start_directory::StartDirectory::at`),
/// which changes nobody's directory.
const CHANGING_THE_PROCESS_DIRECTORY: &str = "set_current_dir(";

/// The files that name the call without making it,
/// with why.
/// This check's own text holds the call twice:
/// the text it searches for and the one its control plants in a fixture.
/// An entry here that matches nothing is reported,
/// so a file that moves or stops naming the call shrinks this list.
const NAMES_THE_CALL_WITHOUT_MAKING_IT: &[(&str, &str)] = &[(
    "source_guard/no_test_changes_the_process_directory_tests.rs",
    "this check names the call and plants it in a fixture, and never makes it",
)];

/// The lines of one file that make the call,
/// as line numbers.
/// A call split over two lines is found where it starts,
/// and a comment that names it is not a call.
fn lines_making_the_call(text: &str) -> Vec<usize> {
    let mut found: Vec<usize> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let mut searched: usize = 0;
        while let Some(place) = line[searched..].find(CHANGING_THE_PROCESS_DIRECTORY) {
            let column: usize = searched + place;
            let before: &str = &line[..column];
            let commented: bool = before.trim_start().starts_with("//");
            if !commented {
                found.push(index + 1);
            }
            searched = column + CHANGING_THE_PROCESS_DIRECTORY.len();
        }
    }
    return found;
}

/// The sources the scan reads:
/// every file the module tree reaches,
/// release files and test sidecars alike.
fn sources_in(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<Vec<SourceFile>, String> {
    return classified_sources(root, roots);
}

/// Every `file:line` of the crate's sources that changes the directory of the process.
fn findings_in(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<Vec<String>, String> {
    let mut found: Vec<String> = Vec::new();
    for file in sources_in(root, roots)? {
        if NAMES_THE_CALL_WITHOUT_MAKING_IT
            .iter()
            .any(|(named, _)| return *named == file.path)
        {
            continue;
        }
        let text: String = std::fs::read_to_string(root.join(file.path.as_str()))
            .map_err(|error| return format!("cannot read {}: {error}", file.path))?;
        for number in lines_making_the_call(text.as_str()) {
            found.push(format!("{}:{number}", file.path));
        }
    }
    return Ok(found);
}

/// The findings in this crate's own sources.
fn findings() -> Vec<String> {
    return findings_in(&source_root(), &real_roots()).expect("the crate's sources");
}

/// No source of this crate changes the directory of the process.
/// A control that wants the code under test to start in a fixture passes the fixture's path as an input.
#[test]
fn no_source_changes_the_process_directory() {
    let found: Vec<String> = findings();
    assert!(
        found.is_empty(),
        "the directory belongs to the whole process, and a crate's tests run as threads of it, so a control passes its \
         fixture as an input (`crate::foundation::start_directory::StartDirectory::at`) and never moves the process:\n{}",
        found.join("\n")
    );
}

/// Every file the scan exempts is still a source of this crate,
/// so the list shrinks when a file moves rather than excusing nothing.
#[test]
fn every_exempt_file_is_a_source_of_this_crate() {
    let sources: Vec<SourceFile> =
        sources_in(&source_root(), &real_roots()).expect("the crate's sources");
    let stale: Vec<String> = NAMES_THE_CALL_WITHOUT_MAKING_IT
        .iter()
        .filter(|(named, _)| {
            return !sources.iter().any(|file| return file.path == *named);
        })
        .map(|(named, why)| return format!("{named}: {why}"))
        .collect();
    assert!(
        stale.is_empty(),
        "these entries name no source of this crate, so remove them:\n{}",
        stale.join("\n")
    );
}

/// The scan fires on the call it exists for,
/// so a check that stopped reading would fail here rather than passing every tree.
#[test]
fn the_scan_finds_a_planted_call() {
    let root: std::path::PathBuf =
        crate::testing::test_support::fixture("source-guard-process-directory");
    write_tree(
        root.as_path(),
        &[
            ("lib.rs", "mod helper_tests;\n"),
            (
                "helper_tests.rs",
                "fn a_control() {\n    std::env::set_current_dir(root.as_path()).expect(\"the fixture\");\n}\n\
                 fn a_split_call() {\n    std::env\n        .set_current_dir(root.as_path())\n        .expect(\"the fixture\");\n}\n\
                 // A comment that names std::env::set_current_dir is not a call.\n",
            ),
        ],
    );
    let found: Vec<String> = findings_in(
        root.as_path(),
        &[crate::source_guard::source_scan_tests::release_root(
            "lib.rs",
        )],
    )
    .expect("the fixture sources");
    assert_eq!(
        found,
        vec![
            String::from("helper_tests.rs:2"),
            String::from("helper_tests.rs:6")
        ],
        "the planted calls were not found"
    );
    crate::testing::test_support::remove(root.as_path());
}

/// What:
///  The crate the split lifts to repair the installed packages of a copied folder,
///  which is the one library this round hands the directory and the ceilings to as values.
/// Why:
///   The plan's stand-alone check refuses a library file that uses a program file,
///  so a release file of this library that names one is a state its lift meets,
///  and this round is where those two needs stop being read inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LIBRARY_THIS_ROUND_LIFTS = 'fix-packages-after-copying-a-folder';
/// ```
const THE_LIBRARY_THIS_ROUND_LIFTS: &str = "fix-packages-after-copying-a-folder";

/// What:
///  The two paths of the program a release file of that library may not name on a code line,
///  each written as a source line spells it.
/// Why:
///   The directory a command was started in is read once,
///  where the command begins,
///  and each ceiling has one owner in the program,
///  so the library takes both as values its caller hands it and names neither path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAMS_OWN: readonly string[] = ['crate::foundation::start_directory', 'crate::service::wait_ceilings'];
/// ```
const THE_PROGRAMS_OWN: &[&str] = &[
    "crate::foundation::start_directory",
    "crate::service::wait_ceilings",
];

/// What:
///  The plan's placement data:
///  which crate each module the plan knows goes to,
///  and the targets each source folder has.
/// Why:
///  A file's crate is read from the data,
///  never from a list kept beside this ban,
///  so a row the session changes places a file this ban reads without an edit here.
const THE_PLACEMENT_DATA: &str = "doc/planning/cli-git-source-layout-groups.json";

/// What:
///  The folder of the rows the coordinating session decided,
///  which place a file no row of the data and no rule of it places.
/// Why:
///  A row under this folder is the last source a file's placement comes from,
///  so a ban that skipped it would report a file the plan places in the program as one it places nowhere.
const THE_DECIDED_ROWS: &str = "package/git-policy/cli/layout-placement/decided";

/// What:
///  The file naming the libraries the split lifts,
///  in the order it lifts them.
/// Why:
///  A crate name is a lifted library only while this file lists it under that heading,
///  and the ban has to know which crates those are to say which file's crate it judges.
const THE_LIFTED_LIBRARIES: &str =
    "package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json";

/// What:
///  The heading of the planning data's object a placement is read under.
/// Why:
///  The data is a goal written under `after_the_reformat`,
///  and the maps this ban reads are those the plan writes there.
const AFTER_THE_REFORMAT: &str = "after_the_reformat";

/// What:
///  The heading of the lifted libraries' file that names the crates the split lifts.
/// Why:
///  The same file lists the crates that fold into the program under another heading,
///  so the heading is what tells a lift from a fold.
const LIFTED_IN_THE_ORDER_OF_THE_LIFTS: &str = "lifted, in the order of the lifts";

/// What:
///  `struct ThePlan` is the plan's placement answer,
///  read once:
///  each module's crate,
///  each source folder's crate names,
///  each decided row's crate,
///  and the crates the split lifts.
/// Why:
///   Every file's crate is asked of the same four answers,
///  so they are read once and carried together,
///  and a control can hand a fixture's own answers in place of the plan's.
///  `BTreeMap` and `BTreeSet` keep the reading's order the key order,
///  so a finding list reads the same on every run,
///  where `HashMap` and `HashSet` would order it by a hash this reading never shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePlan = { placements: Map<string, string>; folderCrates: Map<string, Set<string>>; decided: Map<string, string>; lifted: Set<string> };
/// ```
struct ThePlan {
    /// The crate the data's row for one module names,
    /// keyed by the module's own name.
    placements: BTreeMap<String, String>,
    /// The crate of the row whose file stands at a place,
    /// keyed by the folder's own name and the file name a row sends a file to,
    /// as in `the_list_of_checks_every_commit_runs/the_list_of_shipped_checks`.
    placements_at_their_destination: BTreeMap<String, String>,
    /// The crates the targets of one source folder name,
    /// keyed by the folder's path under `src`,
    /// as in `native/repair`.
    folder_crates: BTreeMap<String, BTreeSet<String>>,
    /// The crate a decided row names for one file,
    /// keyed by its path under `src`,
    /// as in `native/repair/x.rs`.
    decided: BTreeMap<String, String>,
    /// The crate of the decided row whose file stands at a place,
    /// keyed the same way as `placements_at_their_destination`.
    decided_at_their_destination: BTreeMap<String, String>,
    /// The crates the split lifts.
    lifted: BTreeSet<String>,
}

/// What:
///  `fn place_of(destination) -> String` is the key a row's destination is found by:
///  the target folder's own name and the file name,
///  as in `repairing_installed_packages/package_repair_request`.
/// Why:
///   A row names a target folder with its crate in front of it,
///  and a file of the tree stands at that folder under that file name,
///  so the folder's own name is what both sides share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placeKey = (folder, file) => `${folder.split('/').at(-1)}/${file}`;
/// ```
fn place_key(
    folder: &str,
    file: &str,
) -> String {
    let folder_name: &str = folder.rsplit('/').next().unwrap_or(folder);
    return format!("{folder_name}/{file}");
}

/// What:
///  `fn repository_root() -> PathBuf` is the repository the plan's data and the crate's two placement files stand in.
/// Why:
///   The data is written beside the packages rather than inside one crate,
///  and a crate's own folder that does not move does not change it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryRoot = () => resolve(crateRoot, '..', '..', '..');
/// ```
fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..");
}

/// What:
///  `fn json_at(path) -> Result<serde_json::Value, String>` reads one JSON file of the plan.
/// Why:
///   Three of this ban's answers are JSON,
///  and one reader that says which file it could not read is what a reader of a failure needs;
///  the crate is given only its own sources in the container gate's snapshot,
///  so the sentence also says that a folder missing the plan's data is no tree this ban can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const jsonAt = (path) => JSON.parse(readFileSync(path, 'utf8'));
/// ```
fn json_at(path: &Path) -> Result<serde_json::Value, String> {
    let text: String = match std::fs::read_to_string(path) {
        Ok(read) => read,
        Err(error) => {
            return Err(format!(
                "{} could not be read ({error}): this ban reads the plan's placement data, which stands beside the packages in a checkout and is no part of the crate's own sources",
                path.display()
            ));
        }
    };
    // What: `serde_json::from_str` turns the text into a JSON value, or says where the text is not JSON.
    // Why:  the plan's data is data, so no type of this crate describes it.
    return match serde_json::from_str(text.as_str()) {
        Ok(parsed) => Ok(parsed),
        Err(error) => Err(format!("{} is no JSON ({error})", path.display())),
    };
}

/// What:
///  `fn object_at<'a>(value, name) -> Result<&'a serde_json::Map<String, serde_json::Value>, String>`
///  is the JSON object a value holds,
///  named for a refusal.
/// Why:
///   Every map this ban reads is an object of the data,
///  and a refusal that names the map is what tells a reader which row moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const objectAt = (value, name) => { if (typeof value !== 'object' || value === null) throw new Error(`${name} is no object`); return value; };
/// ```
fn object_at<'a>(
    value: &'a serde_json::Value,
    name: &str,
) -> Result<&'a serde_json::Map<String, serde_json::Value>, String> {
    return match value.as_object() {
        Some(object) => Ok(object),
        None => Err(format!("{name} is no object")),
    };
}

/// What:
///  `fn member_at<'a>(holder, name) -> Result<&'a serde_json::Value, String>` is one member of that object.
/// Why:
///   The three maps and the lifted list stand under names the plan writes,
///  so a member the data no longer holds is a refusal that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const memberAt = (holder, name) => { const member = holder[name]; if (member === undefined) throw new Error(`no ${name} member`); return member; };
/// ```
fn member_at<'a>(
    holder: &'a serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Result<&'a serde_json::Value, String> {
    return match holder.get(name) {
        Some(member) => Ok(member),
        None => Err(format!("the plan's data holds no {name} member")),
    };
}

/// What:
///  `fn text_at(value) -> Option<&str>` is the text a JSON value holds,
///  or nothing when it holds another kind.
/// Why:
///   A row the reading cannot read is left out rather than guessed,
///  which `rows_whose_file_is_gone` and the plan's own shape make a state of the data,
///  and the ban then places such a file nowhere and says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textAt = (value) => typeof value === 'string' ? value : undefined;
/// ```
fn text_at(value: &serde_json::Value) -> Option<&str> {
    return value.as_str();
}

/// What:
///  `fn crate_and_destination_of_a_row(value) -> Option<(String, String)>` is the crate a placement row names
///  and the place its file goes to,
///  as `folder's own name/file name`.
/// Why:
///   A row of the data is `[crate, folder, file]`,
///  and a file that already stands where its row sends it is placed by that row as surely as one whose own name is the
///  row's key (`layout-placement/README.md`,
///  "Where a file's placement comes from"),
///  which is what the twenty-eight release files the 2026-12-07 move renamed are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateAndDestinationOfARow = (row) => Array.isArray(row) && row.length > 2 ? [row[0], `${row[1].split('/').at(-1)}/${row[2]}`] : undefined;
/// ```
fn crate_and_destination_of_a_row(value: &serde_json::Value) -> Option<(String, String)> {
    let row: &Vec<serde_json::Value> = value.as_array()?;
    let crate_name: String = text_at(row.first()?)?.to_owned();
    let folder: &str = text_at(row.get(1)?)?;
    let file: &str = text_at(row.get(2)?)?;
    return Some((crate_name, place_key(folder, file)));
}

/// What:
///  `fn crate_of_a_folder_target(target) -> Option<String>` is the crate a folder's target names,
///  taken from the `crate/folder` text the data writes it as.
/// Why:
///   A target is written `cli/copying_ignored_files` or `fix-packages-after-copying-a-folder/repairing_installed_packages`,
///  and only the crate is this ban's question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateOfAFolderTarget = (target) => target.split('/')[0];
/// ```
fn crate_of_a_folder_target(target: &str) -> Option<String> {
    let (crate_name, _folder) = target.split_once('/')?;
    return Some(String::from(crate_name));
}

/// What:
///  `fn the_plan() -> Result<ThePlan, String>` reads the plan's placement data,
///  its decided rows and its lifted list.
/// Why:
///   One reading answers every file's crate,
///  and the three places it reads are what `layout-placement/README.md` names as where a placement comes from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePlan = () => ({ placements, folderCrates, decided, lifted });
/// ```
fn the_plan() -> Result<ThePlan, String> {
    let root: PathBuf = repository_root();
    let data: serde_json::Value = json_at(root.join(THE_PLACEMENT_DATA).as_path())?;
    let whole: &serde_json::Map<String, serde_json::Value> = object_at(&data, "the plan's data")?;
    let after: &serde_json::Map<String, serde_json::Value> =
        object_at(member_at(whole, AFTER_THE_REFORMAT)?, AFTER_THE_REFORMAT)?;
    let mut plan: ThePlan = ThePlan {
        placements: BTreeMap::new(),
        placements_at_their_destination: BTreeMap::new(),
        folder_crates: BTreeMap::new(),
        decided: BTreeMap::new(),
        decided_at_their_destination: BTreeMap::new(),
        lifted: BTreeSet::new(),
    };
    for (module, row) in object_at(member_at(after, "placements")?, "placements")? {
        // A row this reading cannot read is left out, and the file it would have placed is then placed nowhere.
        let Some((crate_name, at_its_destination)) = crate_and_destination_of_a_row(row) else {
            continue;
        };
        plan.placements.insert(module.clone(), crate_name.clone());
        plan.placements_at_their_destination
            .insert(at_its_destination, crate_name);
    }
    for (folder, rows) in object_at(member_at(after, "folder_placement")?, "folder_placement")? {
        let Some(targets) = rows.as_array() else {
            continue;
        };
        let mut crates: BTreeSet<String> = BTreeSet::new();
        for row in targets {
            let Some(target) = row.get("target").and_then(text_at) else {
                continue;
            };
            if let Some(crate_name) = crate_of_a_folder_target(target) {
                crates.insert(crate_name);
            }
        }
        plan.folder_crates.insert(folder.clone(), crates);
    }
    let lifted: serde_json::Value = json_at(root.join(THE_LIFTED_LIBRARIES).as_path())?;
    let named: &serde_json::Map<String, serde_json::Value> =
        object_at(&lifted, THE_LIFTED_LIBRARIES)?;
    let listed: &serde_json::Value = member_at(named, LIFTED_IN_THE_ORDER_OF_THE_LIFTS)?;
    for name in listed.as_array().into_iter().flatten() {
        if let Some(crate_name) = text_at(name) {
            plan.lifted.insert(String::from(crate_name));
        }
    }
    read_the_decided_rows(root.join(THE_DECIDED_ROWS).as_path(), &mut plan)?;
    return Ok(plan);
}

/// What:
///  `fn read_the_decided_rows(folder, plan)` reads every row file of the decided folder
///  and records the crate each row names for its file.
/// Why:
///   One file of the folder holds the rows of one source folder,
///  and a row's key is the file's path under `src`,
///  so the decided answer is read the way the mover reads it:
///  every file of the folder,
///  whatever its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readTheDecidedRows = (folder, plan) => {
///   for (const name of readdirSync(folder).filter((entry) => entry.endsWith('.json')))
///     for (const [file, row] of Object.entries(JSON.parse(readFileSync(join(folder, name), 'utf8'))))
///       plan.decided.set(file, row.crate);
/// };
/// ```
fn read_the_decided_rows(
    folder: &Path,
    plan: &mut ThePlan,
) -> Result<(), String> {
    let entries: std::fs::ReadDir = match std::fs::read_dir(folder) {
        Ok(read) => read,
        Err(error) => {
            return Err(format!(
                "{} could not be read ({error}): the decided rows are the last place a file's placement comes from",
                folder.display()
            ));
        }
    };
    for entry in entries {
        let path: PathBuf = match entry {
            Ok(found) => found.path(),
            Err(error) => {
                return Err(format!(
                    "{} could not be listed ({error})",
                    folder.display()
                ));
            }
        };
        // What: `extension()` is the part after the last dot of the name, which a row file ends in `.json`.
        // Why:  the folder holds one row file per source folder and nothing else, and a file of another kind is no row.
        let is_a_row_file: bool =
            path.extension().and_then(std::ffi::OsStr::to_str) == Some("json");
        if !is_a_row_file {
            continue;
        }
        let data: serde_json::Value = json_at(path.as_path())?;
        for (file, row) in object_at(&data, "a decided row file")? {
            // What: `row.get("crate")` asks the row for the crate it names; a row without one places nothing.
            // Why:  the ban asks one member of each row here, and a row it cannot read is left out rather than guessed.
            let Some(crate_name) = row.get("crate").and_then(text_at) else {
                continue;
            };
            plan.decided.insert(file.clone(), String::from(crate_name));
            // What: the place a decided row sends its file to, which the file may already stand at.
            // Why:  a move renames a file and leaves its row keyed by the path it came from, so the destination places it.
            let (Some(target_folder), Some(name)) = (
                row.get("folder").and_then(text_at),
                row.get("file").and_then(text_at),
            ) else {
                continue;
            };
            plan.decided_at_their_destination
                .insert(place_key(target_folder, name), String::from(crate_name));
        }
    }
    return Ok(());
}

/// What:
///  `fn folder_and_file_of(identity) -> (&str, &str)` splits a file's path under `src/native`
///  into the folder it stands in and its own name.
/// Why:
///   The plan keys a row by a module's name and a decided row by the file's whole path,
///  so both parts are asked of one identity;
///  a file at the root of the source tree stands in the empty folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderAndFileOf = (identity) => { const at = identity.lastIndexOf('/'); return at < 0 ? ['', identity] : [identity.slice(0, at), identity.slice(at + 1)]; };
/// ```
fn folder_and_file_of(identity: &str) -> (&str, &str) {
    return match identity.rsplit_once('/') {
        Some((folder, file)) => (folder, file),
        None => ("", identity),
    };
}

/// What:
///  `fn module_of(file) -> &str` is a Rust source file's module name,
///  which is its name without the extension.
/// Why:
///   The planning data keys its rows by module,
///  so a file is placed by the name it is declared under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moduleOf = (file) => file.endsWith('.rs') ? file.slice(0, -'.rs'.length) : file;
/// ```
fn module_of(file: &str) -> &str {
    return file.strip_suffix(".rs").unwrap_or(file);
}

/// What:
///  `struct TheReleaseTree` is this crate's release files grouped by the source folder each one stands in:
///  the module names of one folder,
///  keyed by the folder's path under `src/native`.
/// Why:
///  The split rule asks which modules stand beside a file,
///  so one grouping answers that question for every file,
///  where handing the whole list in for each file asked it once per file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheReleaseTree = { modulesOf: Map<string, string[]> };
/// ```
struct TheReleaseTree {
    /// The modules one source folder holds,
    /// keyed by the folder's path,
    /// as in `native/repair`.
    modules_of: BTreeMap<String, Vec<String>>,
}

impl TheReleaseTree {
    /// What:
    ///  `fn of(release) -> TheReleaseTree` groups the release files' identities by the folder each stands in.
    /// Why:
    ///   One pass over the identities is what the grouping costs,
    ///  and every file's crate is asked of it afterwards.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const of = (release) => { const modulesOf = new Map(); for (const [identity] of release) { const [folder, file] = folderAndFileOf(identity); const held = modulesOf.get(folder) ?? []; held.push(moduleOf(file)); modulesOf.set(folder, held); } return { modulesOf }; };
    /// ```
    fn of(release: &[(String, String)]) -> TheReleaseTree {
        let mut modules_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (identity, _text) in release {
            let (folder, file): (&str, &str) = folder_and_file_of(identity.as_str());
            let held: &mut Vec<String> = modules_of.entry(String::from(folder)).or_default();
            held.push(String::from(module_of(file)));
        }
        return TheReleaseTree {
            modules_of,
        };
    }
}

/// What:
///  `fn crate_of_a_file(identity, tree, plan) -> Option<String>` is the crate the plan places one release file in,
///  or nothing when nothing places it.
/// Why:
///   `layout-placement/README.md` gives one order:
///  the data's row for the module,
///  the split rule that joins this folder's longest placed module the name begins,
///  the one target of its source folder,
///  and last a decided row.
///  A file none of those places is a file no crate can be named for,
///  and the ban says so rather than passing it.
///  A folder's own index file is placed by none of the four:
///  the plan replaces the old `mod.rs` files with index files a later round writes,
///  so such a file is one the ban reports when it names a path,
///  never one it assumes goes to the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateOfAFile = (identity, tree, plan) => {
///   const [folder, file] = folderAndFileOf(identity);
///   const module = moduleOf(file);
///   if (plan.placements.has(module)) return plan.placements.get(module);
///   const split = (tree.modulesOf.get(folder) ?? [])
///     .filter((name) => name !== module && module.startsWith(`${name}_`) && plan.placements.has(name))
///     .sort((left, right) => right.length - left.length)[0];
///   if (split !== undefined) return plan.placements.get(split);
///   const one = plan.folderCrates.get(`native/${folder}`);
///   if (one !== undefined && one.size === 1) return [...one][0];
///   return plan.decided.get(`native/${identity}`);
/// };
/// ```
fn crate_of_a_file(
    identity: &str,
    tree: &TheReleaseTree,
    plan: &ThePlan,
) -> Option<String> {
    let (folder, file): (&str, &str) = folder_and_file_of(identity);
    let module: &str = module_of(file);
    // What: the data's own row for this module, which places a file before any rule of the data does.
    // Why:  the plan knows the module by name, and its row is the first answer this file's crate comes from.
    if let Some(placed) = plan.placements.get(module) {
        return Some(placed.clone());
    }
    // What: the data's row whose file stands where this one stands, which is the row a move has already carried out.
    // Why:  a move renames a file and keeps its row keyed by the module the file came from, so reading only that key
    //       leaves every renamed file unplaced (`layout-placement/README.md`, "Where a file's placement comes from").
    let at_its_destination: String = place_key(folder, module);
    if let Some(placed) = plan
        .placements_at_their_destination
        .get(at_its_destination.as_str())
    {
        return Some(placed.clone());
    }
    let mut split: Option<&str> = None;
    for other_module in tree.modules_of.get(folder).into_iter().flatten() {
        // What: `starts_with(…)` plus a byte that must be `_` says this module's name begins the other at a boundary.
        // Why:  the split rule joins the module this one was split from, and a name that merely begins another is no split.
        let begins_it: bool = other_module != module
            && module.starts_with(other_module.as_str())
            && module.as_bytes().get(other_module.len()) == Some(&b'_');
        if !begins_it || !plan.placements.contains_key(other_module) {
            continue;
        }
        // What: `is_none_or` keeps the longest placed module the name begins and drops a shorter one.
        // Why:  a module split twice joins the module it was split from most recently, whose name is the longer.
        let longer: bool = split.is_none_or(|held| return other_module.len() > held.len());
        if longer {
            split = Some(other_module);
        }
    }
    if let Some(longest) = split {
        return plan.placements.get(longest).cloned();
    }
    // What: the crates the targets of this file's source folder name.
    // Why:  a folder whose files all go to one target places every file of it there, and several targets place none.
    let one_folder: Option<&BTreeSet<String>> =
        plan.folder_crates.get(format!("native/{folder}").as_str());
    if let Some(crates) = one_folder
        && crates.len() == 1
    {
        return crates.first().cloned();
    }
    // What: the row the coordinating session decided for this file's path, and the decided row whose file stands here.
    // Why:  a decided row is the last place a placement comes from, and it is keyed by the path a file came from, so a
    //       file that already stands where its row sends it is read through its destination.
    if let Some(placed) = plan
        .decided
        .get(format!("native/{identity}").as_str())
        .or_else(|| {
            return plan
                .decided_at_their_destination
                .get(at_its_destination.as_str());
        })
    {
        return Some(placed.clone());
    }
    return None;
}

/// What:
///  `fn release_sources() -> Result<Vec<(String, String)>, String>` is every release source of this crate,
///  as its path under `src/native` and its text.
/// Why:
///   The ban reads the crate's own code,
///  and the walk it uses enters each folder once and reads nothing through a `uses` link,
///  so the same file is never read twice and a control's sidecar is never taken for release code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const releaseSources = () => classifiedSources(sourceRoot(), realRoots())
///   .filter((file) => !file.testOnly)
///   .map((file) => [file.path, readFileSync(join(sourceRoot(), file.path), 'utf8')]);
/// ```
fn release_sources() -> Result<Vec<(String, String)>, String> {
    let root: PathBuf = source_root();
    let mut found: Vec<(String, String)> = Vec::new();
    for file in classified_sources(root.as_path(), real_roots().as_slice())? {
        if file.test_only {
            continue;
        }
        let text: String = match std::fs::read_to_string(root.join(file.path.as_str())) {
            Ok(read) => read,
            Err(error) => return Err(format!("cannot read {}: {error}", file.path)),
        };
        found.push((file.path, text));
    }
    return Ok(found);
}

/// What:
///  `struct Findings` is what the ban found:
///  the code lines of the library's release files that name one of the program's paths,
///  and those of a release file the plan places in no crate at all.
/// Why:
///   A line in the library and a line in a file no row places are two different repairs,
///  so they are named apart and the ban fails on either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Findings = { inTheLibrary: string[]; placedNowhere: string[] };
/// ```
struct Findings {
    /// The code lines of the library's release files that name a path of the program.
    in_the_library: Vec<String>,
    /// The code lines of a release file the plan places in no crate,
    /// which says nothing of which crate may take it.
    placed_nowhere: Vec<String>,
}

impl Findings {
    /// What:
    ///  `fn count_lines(&self) -> usize` is how many code lines this ban names,
    ///  which is the number it prints and the number it refuses.
    /// Why:
    ///   One count is what a reader compares with zero,
    ///  and it is the same number the failure and the passing run print.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const countLines = (findings) => findings.inTheLibrary.length;
    /// ```
    fn count_lines(&self) -> usize {
        return self.in_the_library.len();
    }
}

/// What:
///  `fn findings_of(plan, release) -> Findings` reads each release file's crate
///  and keeps the code lines that name one of the program's paths where they may not.
/// Why:
///   The whole ban is this one pass:
///  a file the plan places in the library may name neither path,
///  a file it places in the program may name both,
///  and a file it places nowhere is a finding of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const findingsOf = (plan, release) => {
///   const tree = TheReleaseTree.of(release);
///   const findings = { inTheLibrary: [], placedNowhere: [] };
///   for (const [identity, text] of release) {
///     const lines = linesHoldingOneOf([[identity, text]], THE_PROGRAMS_OWN);
///     const crate = crateOfAFile(identity, tree, plan);
///     for (const line of lines) {
///       const finding = `${line.file}:${line.number} (${line.text}) ${line.line}`;
///       if (crate === undefined) findings.placedNowhere.push(finding);
///       else if (crate === THE_LIBRARY_THIS_ROUND_LIFTS) findings.inTheLibrary.push(finding);
///     }
///   }
///   return findings;
/// };
/// ```
fn findings_of(
    plan: &ThePlan,
    release: &[(String, String)],
) -> Findings {
    let tree: TheReleaseTree = TheReleaseTree::of(release);
    let mut findings: Findings = Findings {
        in_the_library: Vec::new(),
        placed_nowhere: Vec::new(),
    };
    for (identity, text) in release {
        // What: this one file's identity and text, which the shared scan reads as it reads a whole tree's.
        // Why:  the scan reports the line it found in the file it was given, so one file at a time keeps that line's owner.
        let one_file: Vec<(String, String)> = vec![(identity.clone(), text.clone())];
        let lines: Vec<HoldingLine> = lines_holding_one_of(one_file.as_slice(), THE_PROGRAMS_OWN);
        if lines.is_empty() {
            continue;
        }
        let crate_name: Option<String> = crate_of_a_file(identity.as_str(), &tree, plan);
        for line in &lines {
            // What: the `file:line (banned text) the line` sentence a reader opens the place from.
            // Why:  one finding is one place to read, and this is the form every ban of this module reports.
            let finding: String = format!(
                "{}:{} ({}) {}",
                line.file, line.number, line.text, line.line
            );
            match crate_name.as_deref() {
                Some(THE_LIBRARY_THIS_ROUND_LIFTS) => findings.in_the_library.push(finding),
                Some(_placed_in_the_program_or_another_library) => {}
                None => findings.placed_nowhere.push(finding),
            }
        }
    }
    return findings;
}

/// No release file the plan places in the library names the program's directory reader or its ceilings,
/// and no release file that names one of them is placed in no crate at all.
/// The count it reads is printed,
/// so a run says what it found and not only that it passed.
#[test]
fn no_repair_library_file_names_the_program_directory_reader_or_its_ceilings() {
    let plan: ThePlan = the_plan().expect("the plan's placement data");
    assert!(
        plan.lifted.contains(THE_LIBRARY_THIS_ROUND_LIFTS),
        "{THE_LIBRARY_THIS_ROUND_LIFTS} is no crate `{}` lists as lifted, so this ban judges no library's files and proves nothing",
        THE_LIFTED_LIBRARIES
    );
    let release: Vec<(String, String)> = release_sources().expect("the crate's release sources");
    let findings: Findings = findings_of(&plan, release.as_slice());
    println!(
        "the ban read {} code lines of the release files the plan places in {THE_LIBRARY_THIS_ROUND_LIFTS} that name one of {:?}",
        findings.count_lines(),
        THE_PROGRAMS_OWN
    );
    assert!(
        findings.placed_nowhere.is_empty(),
        "these release files name a path of the program and no row of the plan places them, so nothing says which crate may name it:\n{}",
        findings.placed_nowhere.join("\n")
    );
    assert_eq!(
        findings.count_lines(),
        0,
        "the plan places these files in {THE_LIBRARY_THIS_ROUND_LIFTS}, and a library file may name neither {:?}: the directory a command was started in is read once where the command begins, and each ceiling has one owner in the program, so both arrive as values a caller hands the repair:\n{}",
        THE_PROGRAMS_OWN,
        findings.in_the_library.join("\n")
    );
}

/// The reading finds a planted use in a file the plan places in the library,
/// names a file the plan places nowhere,
/// and leaves a file the plan places in the program alone,
/// so a ban that stopped reading would fail here rather than passing every tree.
#[test]
fn the_reading_finds_a_planted_use_in_a_library_file() {
    let mut plan: ThePlan = ThePlan {
        placements: BTreeMap::new(),
        placements_at_their_destination: BTreeMap::new(),
        folder_crates: BTreeMap::new(),
        decided: BTreeMap::new(),
        decided_at_their_destination: BTreeMap::new(),
        lifted: BTreeSet::new(),
    };
    plan.placements.insert(
        String::from("a_module_the_library_holds"),
        String::from(THE_LIBRARY_THIS_ROUND_LIFTS),
    );
    plan.placements.insert(
        String::from("a_module_the_program_holds"),
        String::from("cli"),
    );
    plan.lifted
        .insert(String::from(THE_LIBRARY_THIS_ROUND_LIFTS));
    let release: Vec<(String, String)> = vec![
        (
            String::from("somewhere/a_module_the_library_holds.rs"),
            String::from("use crate::service::wait_ceilings::REPAIR_TOOL_CEILING;\n"),
        ),
        (
            String::from("somewhere/a_module_the_program_holds.rs"),
            String::from(
                "let start = crate::foundation::start_directory::StartDirectory::at(one);\n",
            ),
        ),
        (
            String::from("somewhere/no_row_places_this_module.rs"),
            String::from("pub start: crate::foundation::start_directory::StartDirectory,\n"),
        ),
        (
            String::from("somewhere/a_comment_is_no_use.rs"),
            String::from(
                "// a comment naming crate::foundation::start_directory is no use of it\n",
            ),
        ),
    ];
    let findings: Findings = findings_of(&plan, release.as_slice());
    assert_eq!(
        findings.count_lines(),
        1,
        "the planted use in a file the library holds was not found: {:?}",
        findings.in_the_library
    );
    assert!(
        findings.in_the_library[0].contains("a_module_the_library_holds.rs:1"),
        "the finding names another place than the planted use: {}",
        findings.in_the_library[0]
    );
    assert_eq!(
        findings.placed_nowhere.len(),
        1,
        "the planted use in a file no row places was not named apart: {:?}",
        findings.placed_nowhere
    );
    assert!(
        findings.placed_nowhere[0].contains("no_row_places_this_module.rs:1"),
        "the finding names another place than the planted use: {}",
        findings.placed_nowhere[0]
    );
}
