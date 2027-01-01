//! What:
//!  The control that refuses a child start or a child wait in this crate's test sources
//!  that names no bound of its own,
//!  with the ledger of the sites the tree still holds and the entries the harness's five minutes excuses.
//! Why:
//!  The owner's rule for every wait is "nothing should ever wait forever or indefinitely",
//!  and it holds a control as much as the program it proves.
//!  A control file that ran `git --version` with no bound gave no verdict until a review's own deadline ended it,
//!  and a hung control file held a Pi run for six hours
//!  (issue 6436).
//!  A control owns every child it starts (`test_children_owned_tests.rs`),
//!  and owning a child ends it with the test rather than bounding the wait on it,
//!  so this guard reads the wait itself.
//!  The scans beside this one read the release files,
//!  the files no `cfg(test)` gates,
//!  so no guard saw a control's own start until this one.
//!
//! Scope:
//!  every file the module tree classifies as compiled for tests only
//!  (the classification `test_children_owned_tests.rs` uses),
//!  in this crate
//!  and in each library the split lifts whose package stands.
//!  The lifted libraries are the ones `layout-placement/the-libraries-the-split-lifts.json` names as lifted,
//!  read at run time,
//!  so no list of packages is typed in here
//!  and a package that does not stand is not read at all.
//!  A library the same file folds into the program is no place of its own,
//!  so its files stay under this crate's `src` and are read as the program's.
//!  A ledger line names a file by the path the file stands at:
//!  from this crate's `src` for a program file,
//!  and from the repository's top level for a lifted one,
//!  so one wait is found whichever crate holds it now.
//!  A file would be missed by moving out of that classification:
//!  a wait that a release file holds is read by `blocking_code_off_the_runtime_tests.rs`,
//!  whose `unretried-start` rule refuses `.spawn()` and `.output()` in any function of a release file that builds a
//!  `Command`,
//!  and a wait written in a `#[cfg(test)]`-gated helper of a release file that builds no `Command` there is read by
//!  neither guard;
//!  that is the shape a reader has to check.
//!
//! What it forbids:
//!  a line of a test source that waits on a child and is given no bound.
//!  The four waits it reads are `.output()`,
//!  `.status()`,
//!  `.wait()`,
//!  and `.wait_with_output()`.
//!  A `.spawn()` is not a site here:
//!  the wait it leads to is reported where it is written,
//!  and a child that no helper owns is `test_children_owned_tests.rs`'s subject.
//!  A bound the scan can see is either a helper call or a word:
//!  `Duration`,
//!  `BOUND`,
//!  `CEILING`,
//!  `DEADLINE`,
//!  `PATIENCE`,
//!  and `TIMEOUT`.
//!  A helper's bound is the helper's,
//!  and a word's is read where the wait is given it:
//!  the lines the wait's own argument list is written on,
//!  and the lines of the argument list of the call that takes the wait as an argument.
//!  A ceiling this crate computes and hands to that call by its name is read on the line above,
//!  where the `let` declares it.
//!  A `Duration` beside the wait instead of in that argument list is no bound for it (issue 6809).
//!
//! The repair is said once,
//! so every message sends the reader the same way:
//!  `real_git_within` for a query of real Git,
//!  `output_of_within_bound` for a command,
//!  `wait_within` for a child,
//!  and `passed` for a control of this test binary.
//!
//! Excuses and the ledger:
//!  a site whose bound is the harness's own is one line of `BOUNDED_BY_THE_HARNESS` with the record that decided it,
//!  and a site not moved yet is one line of a file of `test_waits_not_yet_bounded/` with its own reason,
//!  the way `test_children_not_yet_owned.txt` holds its own.
//!  The ledger is one file for each source folder under `src` that still holds a site,
//!  so a round pays one folder's file and touches no file of another round;
//!  this guard reads every file of the folder at run time,
//!  and a file's name is nothing it reads.
//!  Both name a site by the function it stands in and the call it makes,
//!  never by the number of the line it happens to sit on,
//!  because a line number moves with every line an edit writes above it,
//!  and the guard then reported a site no change had touched.
//!  A ledger line is counted for the place it names and not for its file:
//!  a wait written into a function the ledger already counts is a finding,
//!  where a count of the whole file would have covered it with a line naming another function.
//!  An entry whose function holds no such wait is a finding,
//!  an entry that would excuse two waits at once is one too,
//!  so an entry covers one site and the list can only shrink.
//!
//! What it does not cover:
//!  a bound a macro expands to,
//!  a bound a glob import brings in under another name,
//!  and a bound held in a name no `let` above the wait declares,
//!  which is how a value a receipt struct keeps is handed to a call.
//!  The anchor:
//!  the files that define the bounded helpers must stay inside the scope,
//!  or a guard that reached nothing would pass every tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(unboundedWaitsIn(testSources)).toEqual(ledgerSites());   // fewer sites every round
//! ```

// What:
//  `use serde_json::Value;` brings the JSON reader the decision file of the lifted libraries is read with into this
//  file, under the short name `Value` (siblings the crate also links:
//  `serde_json::Map`, the object a document may be;
//  `serde_json::from_str`, the call that reads a text into one).
// Why:
//  The one place the five lifted libraries are named is that JSON file, and a reader of it is what keeps this guard
//  from holding a second list of package names that could drift from the decision.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { JsonValue } from './json-value.ts'
// ```
use serde_json::Value;

use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

use super::every_test_wait_is_bounded_scan_tests::{
    Site,
    WAIT_CALLS,
    item_a_line_declares,
    unbounded_starts,
};
// What:
//  `use super::the_plan_the_placement_data_gives_each_file_tests::{THE_LIFTED_KEY, THE_LIFTED_LIST};` borrows the
//  two names the guard beside this one already holds for the decision file and for the key its libraries stand under
//  (siblings a reader might expect:
//  a second pair of constants written here, which would be a second spelling of one path;
//  a constant for each library's name, which would be the typed list the decision file replaces).
// Why:
//  One spelling of where the decision file stands and of what its list is called, so a round that moves either one
//  moves it in one place.
//
// In TS you'd write (pseudocode):
// ```ts
// import { THE_LIFTED_KEY, THE_LIFTED_LIST } from './no-lifted-library-file-names-a-program-text-helper-tests.ts'
// ```
use super::test_children_owned_tests::{
    test_root,
    test_source_paths,
    test_sources_in,
};
use super::the_plan_the_placement_data_gives_each_file_tests::{
    THE_LIFTED_KEY,
    THE_LIFTED_LIST,
};
// What:
//  `CrateRoot` is one file the compiler starts from, and `manifest_roots` is the reader that takes them out of a
//  manifest with the source prefix that manifest's paths are written under.
// Why:
//  Every tree this guard reads is read with the roots its own manifest lists, so a new target is covered the moment
//  the manifest has it and no second list of targets is kept here.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CrateRoot } from './source-scan-tree-tests.ts'
// import { manifestRoots } from './source-scan-tree-tests.ts'
// ```
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::{
    CrateRoot,
    manifest_roots,
};
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    SOURCE_PREFIX,
    source_root,
    write_tree,
};

/// The folder of ledger files beside this guard,
/// `/`-separated and relative to the crate's source root.
/// One file for each source folder under `src` that still holds a site,
/// each named after that folder and holding one line per site with the file it is written in,
/// the function it stands in,
/// the call that waits,
/// and why it is not moved yet.
/// A file's name is how the rounds that pay the ledger stay out of one another's way,
/// and it is nothing this guard reads:
/// every `.txt` file of the folder is read,
/// and only their lines are compared with the tree.
/// The folder's `README.md` says what its files hold,
/// and it is a file of the folder this guard passes over:
/// its lines are prose and no entry.
const LEDGER_FOLDER: &str = "source_guard/test_waits_not_yet_bounded";

/// The folder a lifted library's crate stands in,
/// inside its package.
///  `package/<the job>/core-rust` is where a lift writes the library's `Cargo.toml` and its `src`,
/// and it is the folder this guard looks for before it reads anything of the package.
/// Why a constant and not a word in each message:
///  The folder's name is one of the project's own (every Rust crate of a package stands in a `core-rust` folder),
/// so a round that renamed it would otherwise have to find every place this guard spells it.
const LIFTED_CRATE_FOLDER: &str = "core-rust";

/// The level of a file's path that says the file stands in a package beside this crate rather than in it.
/// Why the guard needs no test for it:
///  A lifted file's identity begins at this level and a program file's begins at `src`,
/// and this crate's `src` holds no folder named `package`,
/// so one spelling never stands for two files.
const PACKAGE_LEVEL: &str = "package";

/// What:
///  `fn ledger_texts(root) -> Result<Vec<(String, String)>, String>` is every ledger file this guard reads under `root`:
///  the name the ledger gives it,
///  and its own text.
///  `Vec<(String, String)>` is a list of pairs,
///  in the order of their file names (TS:
///  `[string, string][]`).
/// Why:
///  The ledger is data beside the code and one file for each source folder,
///  so it is read at run time rather than folded in by `include_str!`:
///  a round that pays a site's line then changes one file of the tree and no source of this guard,
///  and two rounds that pay two folders touch no file of one another.
///  A line is compared with the tree by its three names and never by the file it was read from,
///  so a file whose name no longer matches the folder its lines name costs nothing.
///  A folder that holds no ledger file is no ledger rather than a failure,
///  because the round that pays the last line of a file deletes the file it emptied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ledgerTexts(root: string): [string, string][]   // throws Error
/// ```
fn ledger_texts(root: &Path) -> Result<Vec<(String, String)>, String> {
    let folder: PathBuf = root.join(LEDGER_FOLDER);
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    // What: `names` is every `.txt` entry of the folder that is a file, by its own name, in name order.
    // Why:  a ledger file is a `.txt` file, so the folder's README is no ledger;
    //       and a fixed order is what makes a message about two files of one folder read the same twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = (await readdir(folder)).filter((name) => name.endsWith('.txt')).sort();
    // ```
    let listing: std::fs::ReadDir = std::fs::read_dir(folder.as_path())
        .map_err(|error| return format!("cannot read the folder {LEDGER_FOLDER}: {error}"))?;
    let mut names: Vec<String> = Vec::new();
    for entry in listing {
        let found = entry
            .map_err(|error| return format!("cannot read an entry of {LEDGER_FOLDER}: {error}"))?;
        if !found.path().is_file() {
            continue;
        }
        let name: String = found.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".txt") {
            continue;
        }
        names.push(name);
    }
    names.sort();
    let mut read: Vec<(String, String)> = Vec::new();
    for name in names {
        let path: PathBuf = folder.join(name.as_str());
        let ledger: String = format!("{LEDGER_FOLDER}/{name}");
        let text: String = std::fs::read_to_string(path.as_path())
            .map_err(|error| return format!("cannot read {ledger}: {error}"))?;
        read.push((ledger, text));
    }
    return Ok(read);
}

/// The repair every message names,
/// so a reader who never saw this guard can act on it.
/// Why the helpers and not a number:
///  a `Duration` a control picks itself is not the bound the crate owes,
/// and each helper carries the bound its own measurement sized.
const REPAIR: &str = "give the wait a bound of its own: a query of real Git goes through `real_git_within`, a command \
                      through `output_of_within_bound`, a child through `wait_within`, and a control of this test binary \
                      through `passed`; a `Duration` this line hands the wait needs nothing";

/// What:
///  `struct Harness { ... }` is one site whose bound is the harness's own five minutes:
///  the file that holds it,
///  the function it stands in,
///  the call that waits,
///  and the record that decided it stays.
///  `&'static str` is a borrowed text that lives as long as the program (sibling:
///  `String`,
///  the owned buffer).
/// Why:
///  `.config/nextest.toml` ends a test at five minutes,
///  so a hang ends the run with the test named instead of holding it,
///  and `doc/planning/cli-git-no-unbounded-waits.md` item 35 accepted four fixture helpers that way.
///  Naming the function and the call rather than the line is what makes a site that moved into another function a
///  finding,
///  and what leaves the entry standing when an edit writes a line above the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Harness = { file: string; item: string; call: string; why: string };
/// ```
struct Harness {
    /// The file that holds the site,
    /// `/`-separated:
    /// from this crate's `src` for a program file,
    /// and from the repository's top level for a file a lift moved into a library,
    /// which is where each file stands (`test_waits_not_yet_bounded/README.md` says what the field means).
    file: &'static str,
    /// The function the wait stands in,
    /// as its `fn` declaration names it.
    item: &'static str,
    /// The call that waits,
    /// as the scan spells it.
    call: &'static str,
    /// Why the harness's five minutes is the bound this site has.
    why: &'static str,
}

/// The sites `doc/planning/cli-git-no-unbounded-waits.md` item 35 leaves to the harness.
/// Why four entries and three files:
///  item 35 names four helpers and the line each sat on in the survey of 2026-11-03.
///  `umask_child_test_support.rs` hands its child to `child_test_process::finished`,
///  which is a bound the scan accepts,
///  so it holds no site now,
///  and two of the other three hold one more site beside the one the survey counted.
const BOUNDED_BY_THE_HARNESS: &[Harness] = &[
    Harness {
        file: "understanding_the_git_command_you_typed/what_each_git_command_accepts/command_test_support.rs",
        item: "git_output",
        call: ".output(",
        why: "the command folder's fixture Git run, which item 35's survey named at line 190 and left to the harness's five \
              minutes because a hang ends the run with the test named",
    },
    Harness {
        file: "understanding_the_git_command_you_typed/what_each_git_command_accepts/command_test_support.rs",
        item: "git_with_input",
        call: ".wait_with_output(",
        why: "the same folder's fixture Git fed on standard input, left to the harness by the reason item 35 gives for the \
              helper above",
    },
    Harness {
        file: "the_background_commit_helper/landing_commits/index_reset_support_git.rs",
        item: "git_with",
        call: ".wait_with_output(",
        why: "the index folder's fixture Git run, which item 35's survey named at line 58 of `index_reset_support.rs` \
              before that file split, and left to the harness's five minutes",
    },
];

/// The test source the guard reads that proves its scope still reaches the code the ban is about,
/// since the bounded helper file itself moved to the test-support package.
const HELPERS_IN_SCOPE: &[&str] = &[
    "package/git-policy-test-fixtures/core-rust/src/the_fixtures_a_git_policy_test_starts/fixture_git_commands_tests.rs",
];

/// What:
///  `struct SourceTree { ... }` is one source tree this guard reads:
///  the folder its walk starts in,
///  the text every identity of its files begins with,
///  and the roots its build starts from.
///  `PathBuf` is an owned file-system path (sibling:
///  `&Path`,
///  a borrowed one,
///  which cannot outlive the line that made it);
///  `String` is an owned text buffer (sibling:
///  `&str`,
///  a borrowed view);
///  `Vec<CrateRoot>` is a growable list of roots (sibling:
///  `&[CrateRoot]`,
///  a borrowed view of one).
/// Why:
///  The scope is more than one crate now,
///  and the three facts a tree's files are named and reached by differ per tree,
///  while the reading of one file is the same wherever it stands.
///  The prefix is what lets one spelling of a ledger line's first field serve both places:
///  a program file is named from `src`,
///  and a lifted file from the repository's top level,
///  which is where each stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourceTree = { root: string; prefix: string; roots: CrateRoot[] }
/// ```
#[derive(Debug)]
struct SourceTree {
    /// The folder the walk starts in,
    /// which is the tree's own `src`.
    root: PathBuf,
    /// The text each of the tree's identities begins with:
    /// empty for this crate's own `src`,
    /// and `package/<the job>/core-rust/src/` for a lifted library,
    /// which is the path one of its files stands at from the repository's top level.
    prefix: String,
    /// The roots the tree's build starts from,
    /// `/`-separated and relative to its `src`.
    roots: Vec<CrateRoot>,
}

/// What:
///  `fn the_crate_folder() -> PathBuf` is the folder this crate's `Cargo.toml` stands in.
///  `env!("CARGO_MANIFEST_DIR")` is a compile-time text the build fills in with that folder.
/// Why:
///  The manifest and the decision file are read from it and `src` is found below it,
///  so one place names the folder the crate's own reading starts at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theCrateFolder = (): string => process.env.CARGO_MANIFEST_DIR!
/// ```
fn the_crate_folder() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
}

/// What:
///  `fn the_repository(crate_folder) -> Result<PathBuf, String>` is the top level of the tree this crate stands in,
///  proved to be that level before it is handed back.
///  `Result<PathBuf, String>` is "the folder or one text saying why not" (sibling:
///  `Option<PathBuf>`,
///  which cannot say why).
/// Why:
///  A lifted library's package stands under `package/` at that level,
///  and the ledger names a lifted file from it,
///  so a wrong answer would look for packages where none stand,
///  read none of them,
///  and pass every tree.
///  The three `..` steps are how this crate's folder reaches it,
///  and the check is what turns a wrong count into a failure with the folder named (sibling spelling:
///  the guard beside this one makes the same three steps to read the planning data).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRepository(crateFolder: string): string  // throws Error
/// ```
fn the_repository(crate_folder: &Path) -> Result<PathBuf, String> {
    let repository: PathBuf = crate_folder.join("..").join("..").join("..");
    let proof: PathBuf = repository
        .join(PACKAGE_LEVEL)
        .join("git-policy")
        .join("cli")
        .join("Cargo.toml");
    if !proof.is_file() {
        return Err(format!(
            "{} holds no `package/git-policy/cli`, so it is not the repository this crate stands in, and its lifted \
             libraries cannot be found",
            repository.display()
        ));
    }
    return Ok(repository);
}

/// What:
///  `fn the_program_tree(crate_folder) -> Result<SourceTree, String>` is this crate's own sources:
///  its `src`,
///  the empty prefix,
///  and the roots its own manifest lists.
/// Why:
///  The program's files are named from `src` and read with the crate's own targets,
///  and a fixture hands in another crate folder to be read the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProgramTree(crateFolder: string): SourceTree  // throws Error
/// ```
fn the_program_tree(crate_folder: &Path) -> Result<SourceTree, String> {
    let manifest: PathBuf = crate_folder.join("Cargo.toml");
    let text: String = std::fs::read_to_string(manifest.as_path())
        .map_err(|error| return format!("cannot read {}: {error}", manifest.display()))?;
    let roots: Vec<CrateRoot> = manifest_roots(text.as_str(), SOURCE_PREFIX)
        .map_err(|error| return format!("{}: {error}", manifest.display()))?;
    // What: `String::new()` is the empty text, and it is the prefix of a program file's identity (sibling:
    //       `String::from("x")`, a text with something in it).
    // Why:  A program file's path is already relative to `src`, which is the level the ledger names it from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root: join(crateFolder, 'src'), prefix: '', roots }
    // ```
    return Ok(SourceTree {
        root: crate_folder.join("src"),
        prefix: String::new(),
        roots,
    });
}

/// What:
///  `fn lifted_source_trees(crate_folder, repository) -> Result<Vec<SourceTree>, String>` is one tree for each library
///  the split's decision names as lifted whose package stands:
///  the package's `src`,
///  the roots its manifest lists,
///  and the prefix its files are named by.
/// Why:
///  That decision file is the one place the lifted libraries are named,
///  so the guard reads it at run time and keeps no list of its own:
///  a library whose package does not stand is not read at all,
///  and the day a lift lands its test sources are read with no edit here.
///  A manifest that stands but names no target under its `src` stops the reading with its own path,
///  because a package the guard found and could not read would excuse every wait in it in silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function liftedSourceTrees(crateFolder: string, repository: string): SourceTree[]  // throws Error
/// ```
fn lifted_source_trees(
    crate_folder: &Path,
    repository: &Path,
) -> Result<Vec<SourceTree>, String> {
    let decision_file: PathBuf = crate_folder.join(THE_LIFTED_LIST);
    let decision: String = std::fs::read_to_string(decision_file.as_path())
        .map_err(|error| return format!("cannot read {}: {error}", decision_file.display()))?;
    let document: Value = serde_json::from_str(decision.as_str())
        .map_err(|error| return format!("{} is not JSON: {error}", THE_LIFTED_LIST))?;
    let libraries: &Vec<Value> = document
        .get(THE_LIFTED_KEY)
        .and_then(|held| return held.as_array())
        .ok_or_else(|| {
            return format!("{} holds no list under `{THE_LIFTED_KEY}`", THE_LIFTED_LIST);
        })?;
    let mut trees: Vec<SourceTree> = Vec::new();
    for library in libraries {
        // What: the library's folder name under `package/`; a list entry that is not text stops the reading.
        // Why:  the folder is the only way to the package, and a number or an object there names none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const job = typeof library === 'string' ? library : throwError(`${THE_LIFTED_LIST} names no library here`)
        // ```
        let job: &str = library.as_str().ok_or_else(|| {
            return format!("{THE_LIFTED_LIST} names a lifted library that is no text: {library}");
        })?;
        // What: the folder the library's crate stands in, which is `package/<the job>/core-rust` under the repository's
        //       top level.
        // Why:  that folder is where a lift writes the library's manifest and its `src`, so it is what says whether
        //       the package stands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const packageFolder = join(repository, PACKAGE_LEVEL, job, LIFTED_CRATE_FOLDER)
        // ```
        let package: PathBuf = repository
            .join(PACKAGE_LEVEL)
            .join(job)
            .join(LIFTED_CRATE_FOLDER);
        let manifest: PathBuf = package.join("Cargo.toml");
        // What: the package is read only when its manifest is a file; a library the decision names and no lift has
        //       reached yet stands nowhere.
        // Why:  reading a package that does not stand would fail the guard on a library the split has not lifted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!existsSync(manifest)) continue
        // ```
        if !manifest.is_file() {
            continue;
        }
        let text: String = std::fs::read_to_string(manifest.as_path())
            .map_err(|error| return format!("cannot read {}: {error}", manifest.display()))?;
        let roots: Vec<CrateRoot> = manifest_roots(text.as_str(), SOURCE_PREFIX)
            .map_err(|error| return format!("{}: {error}", manifest.display()))?;
        // What: the prefix a lifted file's identity begins with, which is the path its package's `src` stands at from
        //       the repository's top level.
        // Why:  the ledger names a file the way a reader finds it, and a lifted file is found from the top of the tree
        //       rather than from this crate's `src`, which no longer holds it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const prefix = `package/${job}/${LIFTED_CRATE_FOLDER}/${SOURCE_PREFIX}`
        // ```
        let prefix: String = format!("{PACKAGE_LEVEL}/{job}/{LIFTED_CRATE_FOLDER}/{SOURCE_PREFIX}");
        trees.push(SourceTree {
            root: package.join("src"),
            prefix,
            roots,
        });
    }
    return Ok(trees);
}

/// What:
///  `fn trees_of(crate_folder, repository) -> Result<Vec<SourceTree>, String>` is every tree this guard reads in a tree:
///  this crate's own `src` first,
///  then each lifted library whose package stands.
/// Why:
///  One list answers the scope sentence,
///  and every reader below asks its question of that one list,
///  so a file of a lifted library is read by the same walk,
///  the same classification and the same scan as a program file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treesOf(crateFolder: string, repository: string): SourceTree[]  // throws Error
/// ```
fn trees_of(
    crate_folder: &Path,
    repository: &Path,
) -> Result<Vec<SourceTree>, String> {
    let mut trees: Vec<SourceTree> = vec![the_program_tree(crate_folder)?];
    trees.extend(lifted_source_trees(crate_folder, repository)?);
    return Ok(trees);
}

/// What:
///  `fn every_tree() -> Vec<SourceTree>` is every tree this guard reads here:
///  this crate's own `src` and each lifted library whose package stands.
/// Why:
///  The control over the real tree and the control that an excuse still names a wait ask their questions of the same
///  scope,
///  so the scope is named once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const everyTree = (): SourceTree[] => treesOf(theCrateFolder(), theRepository(theCrateFolder()))
/// ```
fn every_tree() -> Vec<SourceTree> {
    let crate_folder: PathBuf = the_crate_folder();
    return trees_of(
        crate_folder.as_path(),
        the_repository(crate_folder.as_path())
            .expect("the repository this crate stands in")
            .as_path(),
    )
    .expect("the crate's own sources and the lifted libraries that stand");
}

/// What:
///  `fn sites_in(trees) -> Result<BTreeMap<String, Vec<Site>>, String>` maps each test source of every tree to the
///  unbounded child waits in it,
///  named by the identity the ledger spells.
///  `BTreeMap<String, Vec<Site>>` is a map from text to a list kept in key order (TS:
///  `Map`,
///  iterated sorted).
/// Why:
///  The ledger is read one place at a time,
///  and a file that holds no such wait is absent rather than present with an empty list,
///  so a ledger line for it is reported as one whose site is gone.
///  Every tree is read through the same walk and the same classification,
///  because a lifted library's test sources are the same kind of source in a package of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sitesIn(trees: SourceTree[]): Map<string, Site[]>  // throws Error
/// ```
fn sites_in(trees: &[SourceTree]) -> Result<BTreeMap<String, Vec<Site>>, String> {
    let mut found: BTreeMap<String, Vec<Site>> = BTreeMap::new();
    for tree in trees {
        for file in test_sources_in(tree.root.as_path(), tree.roots.as_slice())? {
            // What: the identity the ledger names this file by: the tree's prefix and the file's path below its `src`.
            // Why:  a message and a ledger line must spell one file one way, wherever the file stands.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const identity = `${tree.prefix}${file.path}`
            // ```
            let identity: String = format!("{}{}", tree.prefix, file.path);
            let text: String = std::fs::read_to_string(tree.root.join(file.path.as_str()))
                .map_err(|error| return format!("cannot read {identity}: {error}"))?;
            let sites: Vec<Site> = unbounded_starts(text.as_str())
                .map_err(|error| return format!("{identity}: {error}"))?;
            if sites.is_empty() {
                continue;
            }
            found.insert(identity, sites);
        }
    }
    return Ok(found);
}

/// What:
///  `fn test_source_paths_in(trees) -> Result<Vec<String>, String>` is the identity of every test-only file of every
///  tree.
/// Why:
///  The ledger names files by that identity,
///  so a line that names anything else has outlived the file it was written for,
///  and a lifted file's line has to be answered exactly as a program file's is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function testSourcePathsIn(trees: SourceTree[]): string[]  // throws Error
/// ```
fn test_source_paths_in(trees: &[SourceTree]) -> Result<Vec<String>, String> {
    let mut found: Vec<String> = Vec::new();
    for tree in trees {
        for path in test_source_paths(tree.root.as_path(), tree.roots.as_slice())? {
            found.push(format!("{}{path}", tree.prefix));
        }
    }
    return Ok(found);
}

/// What:
///  `fn without_the_harness_bound(sites, excused) -> BTreeMap<String, Vec<Site>>` is `sites` with every site an excused
///  entry names taken out.
/// Why:
///  A site the harness bounds is excused by the function it stands in and the call it makes,
///  and the ledger is compared with what is left,
///  so the two lists cannot excuse one site twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutTheHarnessBound(sites: Map<string, Site[]>, excused: Harness[]): Map<string, Site[]>
/// ```
fn without_the_harness_bound(
    sites: &BTreeMap<String, Vec<Site>>,
    excused: &[&Harness],
) -> BTreeMap<String, Vec<Site>> {
    let mut left: BTreeMap<String, Vec<Site>> = BTreeMap::new();
    for (path, found) in sites {
        let kept: Vec<Site> = found
            .iter()
            .filter(|site| {
                return !excused.iter().any(|entry| {
                    return entry.file == path.as_str()
                        && entry.item == site.item
                        && entry.call == site.call;
                });
            })
            .cloned()
            .collect();
        if !kept.is_empty() {
            left.insert(path.clone(), kept);
        }
    }
    return left;
}

/// What:
///  `fn harness_findings(sites, excused) -> Vec<String>` is every excused entry the tree no longer fits:
///  an entry that names no function,
///  an entry whose function holds no unbounded wait with that call,
///  and an entry whose function holds more than one.
/// Why:
///  An excuse covers one site,
///  so the list can only shrink,
///  and an entry that would excuse two waits at once would pass a wait nothing bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function harnessFindings(sites: Map<string, Site[]>, excused: Harness[]): string[]
/// ```
fn harness_findings(
    sites: &BTreeMap<String, Vec<Site>>,
    excused: &[&Harness],
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for entry in excused {
        if entry.item.is_empty() {
            found.push(format!(
                "{}: [{}]: this excuse names no function, and an excuse names the function its wait stands in: {}",
                entry.file, entry.call, entry.why
            ));
            continue;
        }
        // What: `map_or` answers zero for a file the map does not name, and `filter` counts the sites of that file the
        //       entry names.
        // Why:  an entry that names no site is stale, and one that names two says less than the guard needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const matching = (sites.get(entry.file) ?? []).filter((site) => site.item === entry.item && site.call === entry.call).length;
        // ```
        let matching: usize = sites.get(entry.file).map_or(0, |found_sites| {
            return found_sites
                .iter()
                .filter(|site| return site.item == entry.item && site.call == entry.call)
                .count();
        });
        if matching == 0 {
            found.push(format!(
                "{}: [{}] in `{}`: no unbounded wait with that call stands in that function any more, so remove this \
                 excuse: {}",
                entry.file, entry.call, entry.item, entry.why
            ));
            continue;
        }
        if matching > 1 {
            found.push(format!(
                "{}: [{}] in `{}`: {matching} unbounded waits with that call stand in that function, and an excuse \
                 covers one site: give all but one a bound of its own: {}",
                entry.file, entry.call, entry.item, entry.why
            ));
        }
    }
    return found;
}

/// What:
///  `fn lines_of(sites, path) -> Vec<usize>` is the line numbers of one file's sites,
///  which is what a control asserts on.
/// Why:
///  A control reads where a site stands rather than the whole record,
///  and a file the map does not name holds no site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesOf(sites: Map<string, Site[]>, path: string): number[]
/// ```
fn lines_of(
    sites: &BTreeMap<String, Vec<Site>>,
    path: &str,
) -> Vec<usize> {
    return sites
        .get(path)
        .map(|found| return found.iter().map(|site| return site.line).collect())
        .unwrap_or_default();
}

/// What:
///  `struct Debt { ... }` is one line of the ledger:
///  the file that holds the site,
///  the function it stands in,
///  the call that waits,
///  and why the site is not moved onto the bounded helper yet.
///  `String` is an owned text buffer (sibling:
///  `&str`,
///  a borrowed view).
/// Why:
///  A line names one site by what an edit above it does not move:
///  the function the wait stands in and the call it makes,
///  the same pair `Harness` names,
///  so a new wait written into a file the ledger already lists is a finding rather than a count that covers it.
///  `String` and not `&str` because the line outlives the ledger's text,
///  and its reason is read back in a failure message.
///  The ledger file's own name stands beside it,
///  so a message about a line sends its reader to the file of the ledger folder that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Debt = { ledger: string; file: string; item: string; call: string; reason: string }
/// ```
#[derive(Debug)]
struct Debt {
    /// The ledger file the line stands in,
    /// `/`-separated and relative to the crate's source root.
    ledger: String,
    /// The file that holds the site,
    /// `/`-separated and named as the ledger's first field names it:
    /// from `src` for a program file,
    /// and from the repository's top level for a lifted one.
    file: String,
    /// The function the wait stands in,
    /// as its `fn` declaration names it.
    item: String,
    /// The call that waits,
    /// as `WAIT_CALLS` spells it.
    call: String,
    /// Why the site is not moved onto a bounded helper yet.
    reason: String,
}

/// The character that ends a field of a ledger line and begins the next.
const SEPARATOR: char = '|';

/// How many fields a ledger line holds:
/// the file,
/// the function,
/// the call,
/// and the reason.
const FIELDS: usize = 4;

/// What:
///  `fn debts(ledger_file, ledger) -> Result<Vec<Debt>, String>` reads one ledger file's text into its lines.
///  A line that is blank or begins with `#` is a note and is skipped.
///  `Result<Vec<Debt>, String>` is "the lines or one text saying what is wrong" (sibling:
///  `Option<Vec<Debt>>`,
///  which cannot say why).
/// Why:
///  The ledger is data beside the code,
///  so a person can add a line while moving a folder,
///  and a malformed line fails here rather than silently excusing nothing.
///  A call is read against `WAIT_CALLS` because the scan spells a site's call one way,
///  and a line that spells it another way names no site this guard can find.
///  Every message names the file it read the line from,
///  because the ledger is a folder of files and a line's number means nothing without its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function debts(ledgerFile: string, ledger: string): Debt[]   // throws Error
/// ```
fn debts(
    ledger_file: &str,
    ledger: &str,
) -> Result<Vec<Debt>, String> {
    let mut read: Vec<Debt> = Vec::new();
    for (index, line) in ledger.lines().enumerate() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // What: `splitn` cuts the line at its first three separators only, so a reason may carry the character itself.
        // Why:  a reason is prose a person writes, and it is not read by any field after it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = trimmed.split('|', 3 + 1).map((each) => each.trim());
        // ```
        let parts: Vec<&str> = trimmed.splitn(FIELDS, SEPARATOR).collect();
        if parts.len() != FIELDS {
            return Err(format!(
                "{ledger_file}: ledger line {} names {} fields where a line names {FIELDS}, which are the file, the \
                 function, the call and the reason: {trimmed}",
                index + 1,
                parts.len()
            ));
        }
        let item: &str = parts[1].trim();
        if item.is_empty() {
            return Err(format!(
                "{ledger_file}: ledger line {} names no function, and a line names the function its wait stands in so \
                 that a wait that moved into another function is a finding: {trimmed}",
                index + 1
            ));
        }
        let call: &str = parts[2].trim();
        if !WAIT_CALLS.iter().any(|each| return *each == call) {
            return Err(format!(
                "{ledger_file}: ledger line {} names the call `{call}`, which is no call of `WAIT_CALLS` and so no \
                 site this guard reads",
                index + 1
            ));
        }
        // What: `Debt { ... }` builds the one line the loop read.
        // Why:  the caller compares it with the sites of the tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // read.push({ file: parts[0], item: parts[1], call: parts[2], reason: parts[3] });
        // ```
        read.push(Debt {
            ledger: String::from(ledger_file),
            file: String::from(parts[0].trim()),
            item: String::from(item),
            call: String::from(call),
            reason: String::from(parts[3].trim()),
        });
    }
    return Ok(read);
}

/// What:
///  `fn debts_in(ledgers) -> Result<Vec<Debt>, String>` is every line of every ledger file this guard read.
/// Why:
///  The ledger is one file for each source folder,
///  so the guard asks the same question of each of them and compares one list of lines with the one tree.
///  A malformed line of any file fails the whole reading,
///  because a file the guard skipped would excuse nothing while looking read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function debtsIn(ledgers: [string, string][]): Debt[]   // throws Error
/// ```
fn debts_in(ledgers: &[(String, String)]) -> Result<Vec<Debt>, String> {
    let mut read: Vec<Debt> = Vec::new();
    for (name, text) in ledgers {
        read.extend(debts(name.as_str(), text.as_str())?);
    }
    return Ok(read);
}

/// What:
///  `struct WhereAWaitStands { ... }` is how one site is named:
///  the file it is written in,
///  the function it stands in,
///  and the call that waits.
/// Why:
///  A line number moves with every line an edit writes above the wait,
///  while these three stay what the edit did not touch,
///  so a debt and a site are compared by these and by nothing else.
///  The type is also the key a count is kept under,
///  which is what stops one file's count from covering a wait written somewhere else in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhereAWaitStands = { file: string; item: string; call: string }
/// ```
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct WhereAWaitStands {
    /// The file the wait is written in,
    /// `/`-separated and named as the ledger's first field names it:
    /// from `src` for a program file,
    /// and from the repository's top level for a lifted one.
    file: String,
    /// The function the wait stands in,
    /// as its `fn` declaration names it.
    item: String,
    /// The call that waits,
    /// as `WAIT_CALLS` spells it.
    call: String,
}

/// What:
///  `fn waits_by_where_they_stand(sites) -> BTreeMap<WhereAWaitStands, Vec<usize>>` maps each place a wait stands in to
///  the lines of the waits written there.
///  `sites` maps a file to its sites.
/// Why:
///  The ledger names a place and a count of waits there,
///  and the message for a wait nothing names has to open at the line it is written on,
///  so the lines are kept beside the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitsByWhereTheyStand(sites: Map<string, Site[]>): Map<WhereAWaitStands, number[]>
/// ```
fn waits_by_where_they_stand(
    sites: &BTreeMap<String, Vec<Site>>
) -> BTreeMap<WhereAWaitStands, Vec<usize>> {
    let mut found: BTreeMap<WhereAWaitStands, Vec<usize>> = BTreeMap::new();
    for (file, found_sites) in sites {
        for site in found_sites {
            // What: the place this one site stands in, as the ledger names it.
            // Why:  a file's waits are counted one place at a time, never as one number for the file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const place = { file, item: site.item, call: site.call };
            // ```
            let place: WhereAWaitStands = WhereAWaitStands {
                file: file.clone(),
                item: site.item.clone(),
                call: String::from(site.call),
            };
            found.entry(place).or_default().push(site.line);
        }
    }
    return found;
}

/// What:
///  `fn debts_by_where_they_stand(debts) -> BTreeMap<WhereAWaitStands, Vec<String>>` is the ledger's lines per place,
///  each with the ledger file that holds it.
/// Why:
///  A place may hold more than one wait of one call,
///  so the ledger's answer for a place is how many lines it writes for that place,
///  and a count of one is what a place with one wait needs.
///  The ledger file stands beside each line,
///  because the ledger is a folder of files and the line to remove is one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function debtsByWhereTheyStand(debts: Debt[]): Map<WhereAWaitStands, string[]>
/// ```
fn debts_by_where_they_stand(debts: &[Debt]) -> BTreeMap<WhereAWaitStands, Vec<String>> {
    let mut found: BTreeMap<WhereAWaitStands, Vec<String>> = BTreeMap::new();
    for debt in debts {
        // What: the place this one ledger line names.
        // Why:  the line's file, function and call are the same three the scan answers for a site.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const place = { file: debt.file, item: debt.item, call: debt.call };
        // ```
        let place: WhereAWaitStands = WhereAWaitStands {
            file: debt.file.clone(),
            item: debt.item.clone(),
            call: debt.call.clone(),
        };
        found.entry(place).or_default().push(debt.ledger.clone());
    }
    return found;
}

/// What:
///  `fn ledger_files_of(ledgers) -> Vec<&str>` is the ledger files a place's lines stand in,
///  each named once and in the order the reading met them.
/// Why:
///  A message that sends a reader to remove lines names the files those lines are in,
///  and two lines of one file are one file to open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ledgerFilesOf(ledgers: string[]): string[]
/// ```
fn ledger_files_of(ledgers: &[String]) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    for ledger in ledgers {
        if !found.contains(&ledger.as_str()) {
            found.push(ledger.as_str());
        }
    }
    return found;
}

/// What:
///  `fn unexplained_by_the_ledger(sites, test_sources, debts) -> Vec<String>` lists every way the tree's unbounded waits
///  and the ledger disagree.
///  `sites` maps a file to the waits in it,
///  `test_sources` holds the crate's test-only files,
///  `debts` is the ledger,
///  each line with the ledger file it stands in.
/// Why:
///  A finding here is either a wait no line names,
///  a line whose wait the file no longer holds,
///  a line whose reason is empty,
///  or a line naming a file that is no test source,
///  and each sentence says which of those it is so the way out is the repair written beside it.
///  A sentence about a line names the ledger file that holds it,
///  because the ledger is a folder of files and the line to remove is one of them.
///  Comparing one place at a time is what makes a wait added to a file the ledger already lists a finding:
///  a count of a whole file would cover it with a line that names another function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unexplainedByTheLedger(sites: Map<string, Site[]>, testSources: string[], debts: Debt[]): string[]
/// ```
fn unexplained_by_the_ledger(
    sites: &BTreeMap<String, Vec<Site>>,
    test_sources: &[String],
    debts: &[Debt],
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut reported_absent: Vec<String> = Vec::new();
    for debt in debts {
        if debt.reason.is_empty() {
            found.push(format!(
                "{}: the ledger line for `{}` in `{}` of {} gives no reason, and a line without one says nothing to the \
                 round that takes the site",
                debt.ledger, debt.call, debt.item, debt.file
            ));
        }
        let is_a_source: bool = test_sources.iter().any(|path| return *path == debt.file);
        if !is_a_source && !reported_absent.contains(&debt.file) {
            reported_absent.push(debt.file.clone());
            found.push(format!(
                "{}: {} names it as a test source, and no `mod` declaration makes it one, so its lines outlived the \
                 file",
                debt.file, debt.ledger
            ));
        }
    }
    let waits: BTreeMap<WhereAWaitStands, Vec<usize>> = waits_by_where_they_stand(sites);
    let named: BTreeMap<WhereAWaitStands, Vec<String>> = debts_by_where_they_stand(debts);
    for (place, lines) in &waits {
        let counted: usize = named.get(place).map_or(0, |ledgers| return ledgers.len());
        if lines.len() <= counted {
            continue;
        }
        // What: `unnamed` borrows the first line of the place that the ledger's lines do not account for.
        // Why:  the message sends a reader to one line to open, and the ledger's lines are read as the first ones here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unnamed = lines[counted];
        // ```
        let unnamed: usize = lines[counted];
        found.push(format!(
            "{}:{unnamed}: `{}` in `{}` is an unbounded wait the ledger does not name: the ledger names {counted} of \
             the {} waits of that call that function holds; {REPAIR}",
            place.file,
            place.call,
            place.item,
            lines.len()
        ));
    }
    for (place, ledgers) in &named {
        if reported_absent.contains(&place.file) {
            continue;
        }
        let held: usize = waits.get(place).map_or(0, |lines| return lines.len());
        let counted: usize = ledgers.len();
        if held < counted {
            // What: the ledger files the place's lines stand in, each once, as one text a message can name.
            // Why:  a reader opens the file a line is in, and two lines of one file are one file to open.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const files = [...new Set(ledgers)].join('`, `');
            // ```
            let files: String = ledger_files_of(ledgers).join("`, `");
            found.push(format!(
                "{}: the ledger still names {counted} `{}` wait(s) in `{}` and the function holds {held}, so remove {} \
                 ledger line(s): `{files}`",
                place.file,
                place.call,
                place.item,
                counted - held
            ));
        }
    }
    return found;
}

/// What:
///  `fn findings_in(trees, ledgers, excused) -> Result<Vec<String>, String>` is every way the trees' unbounded waits,
///  the excused entries and `ledgers` disagree,
///  read from the sources of every tree.
///  `ledgers` is every ledger file this guard read,
///  each with its own text,
///  and `excused` the sites the harness bounds,
///  so a control can hand in a planted pair.
/// Why:
///  The control over the real tree and the control over a planted tree ask the same question,
///  so only the trees and the two lists differ between them,
///  and a lifted library's files are answered by the same sentences as the program's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsIn(trees: SourceTree[], ledgers: [string, string][], excused: Harness[]): string[]  // throws Error
/// ```
fn findings_in(
    trees: &[SourceTree],
    ledgers: &[(String, String)],
    excused: &[&Harness],
) -> Result<Vec<String>, String> {
    let sites: BTreeMap<String, Vec<Site>> = sites_in(trees)?;
    let mut found: Vec<String> = harness_findings(&sites, excused);
    let left: BTreeMap<String, Vec<Site>> = without_the_harness_bound(&sites, excused);
    let read: Vec<Debt> = debts_in(ledgers)?;
    found.extend(unexplained_by_the_ledger(
        &left,
        test_source_paths_in(trees)?.as_slice(),
        read.as_slice(),
    ));
    return Ok(found);
}

/// The sites the harness bounds,
/// borrowed so the callers below read one list.
fn excused_by_the_harness() -> Vec<&'static Harness> {
    return BOUNDED_BY_THE_HARNESS.iter().collect();
}

/// The findings in this crate's own test sources and in the lifted libraries' test sources,
/// read against every file of the crate's own ledger folder.
fn findings() -> Vec<String> {
    let ledgers: Vec<(String, String)> =
        ledger_texts(source_root().as_path()).expect("the crate's own ledger folder");
    return findings_in(
        every_tree().as_slice(),
        ledgers.as_slice(),
        excused_by_the_harness().as_slice(),
    )
    .expect("the crate's own sources and the lifted libraries that stand");
}

/// What:
///  `fn missing_helpers(trees) -> Result<Vec<String>, String>` is every file of `HELPERS_IN_SCOPE` the scope no longer
///  reads.
/// Why:
///  A scan that reached nothing would pass every tree,
///  and the files that define the bounded helpers are the proof that this scope still reads the code the ban is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingHelpers(trees: SourceTree[]): string[]  // throws Error
/// ```
fn missing_helpers(trees: &[SourceTree]) -> Result<Vec<String>, String> {
    let paths: Vec<String> = test_source_paths_in(trees)?;
    return Ok(HELPERS_IN_SCOPE
        .iter()
        .filter(|file| {
            return !paths.iter().any(|path| return path == *file);
        })
        .map(|file| return String::from(*file))
        .collect());
}

/// What:
///  `fn planted_trees(root, roots) -> Vec<SourceTree>` is the one tree a control's fixture holds:
///  the folder the control wrote its files in,
///  the roots that make them test sources,
///  and the empty prefix,
///  because a fixture's files are named as this crate's own are.
/// Why:
///  A control's fixture stands where a crate's `src` would stand,
///  so the reading that takes a list of trees is handed one and the control asserts on the identities its own files
///  have.
///  `&Path` and not `PathBuf` because the caller keeps its own path to remove the fixture folder with,
///  which a moved-in `PathBuf` would take away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plantedTrees = (root: string, roots: CrateRoot[]): SourceTree[] => [{ root, prefix: '', roots }]
/// ```
fn planted_trees(
    root: &Path,
    roots: Vec<CrateRoot>,
) -> Vec<SourceTree> {
    return vec![SourceTree {
        root: root.to_path_buf(),
        prefix: String::new(),
        roots,
    }];
}

/// What:
///  `fn one_ledger(text) -> Vec<(String, String)>` is one planted ledger file holding `text`.
/// Why:
///  The controls that plant a ledger hand in lines rather than a folder of files,
///  and the file's name is what a message about one of its lines names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oneLedger = (text: string): [string, string][] => [['planted_wait_ledger.txt', text]];
/// ```
fn one_ledger(text: &str) -> Vec<(String, String)> {
    return vec![(String::from("planted_wait_ledger.txt"), String::from(text))];
}

/// What:
///  `PLANTED_WAITS` is one planted test file,
///  one entry per line so the line numbers this control asserts on are the file's own.
/// Why:
///  A text folded across the source's own lines would put a wait on whichever line the folding chose,
///  and the control would assert on a line the plant never meant.
const PLANTED_WAITS: &[&str] = &[
    "fn unbounded() -> std::process::Output {",
    "    let mut command: Command = Command::new(\"git\");",
    "    return command.output().expect(\"the fixture Git runs\");",
    "}",
    "",
    "fn through_the_helper() -> QueryAnswer {",
    "    return real_git_within(real_git(), None, &[], &[], None, FIXTURE_GIT_BOUND);",
    "}",
    "",
    "fn with_a_duration_on_its_line() -> std::process::Output {",
    "    return finished_within_at(Duration::from_secs(5), || return command.output().expect(\"runs\"));",
    "}",
    "",
    "// A comment naming command.output() and child.wait() says nothing.",
    "const A_NEEDLE: &str = \"command.output() and child.wait()\";",
    "",
    "fn starts_only() -> std::io::Result<()> {",
    "    let mut command: Command = Command::new(\"git\");",
    "    let _child: Child = command.spawn()?;",
    "    return Ok(());",
    "}",
    "",
    "fn waits_with_no_bound() -> std::process::ExitStatus {",
    "    return child.wait().expect(\"the child ends\");",
    "}",
];

/// No test source of this crate waits on a child without a bound,
/// beyond the sites the harness's five minutes excuses and the sites the ledger names with their reason.
#[test]
fn every_test_wait_is_bounded() {
    let found: Vec<String> = findings();
    assert!(found.is_empty(), "{REPAIR}:\n{}", found.join("\n"));
}

/// The scope still reaches the files that define the bounded helpers,
/// so a guard that reached nothing fails here instead of passing every tree.
#[test]
fn the_scope_still_reaches_the_bounded_helpers() {
    let missing: Vec<String> = missing_helpers(every_tree().as_slice())
        .expect("the crate's own sources and the lifted libraries that stand");
    assert!(
        missing.is_empty(),
        "these files are no test source any more, so this guard reads none of the code its repair names:\n{}",
        missing.join("\n")
    );
}

/// Every site the harness excuses is still a wait of this crate's test sources,
/// so an excuse that outlived its line fails here.
#[test]
fn every_excused_site_is_still_a_wait() {
    let sites: BTreeMap<String, Vec<Site>> = sites_in(every_tree().as_slice())
        .expect("the crate's own sources and the lifted libraries that stand");
    let stale: Vec<String> = harness_findings(&sites, excused_by_the_harness().as_slice());
    assert!(stale.is_empty(), "{}", stale.join("\n"));
}

/// The scan finds a planted wait and passes over one a helper bounds,
/// one a `Duration` bounds and one only a comment or a text names,
/// so a scan that stopped reading would fail here rather than passing every tree.
#[test]
fn the_scan_finds_a_planted_wait_and_passes_a_bounded_one() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("source-guard-test-wait-bounds");
    let planted: String = PLANTED_WAITS.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", planted.as_str())]);
    let roots: Vec<CrateRoot> = vec![test_root("planted_tests.rs")];
    let trees: Vec<SourceTree> = planted_trees(root.as_path(), roots);
    let sites: BTreeMap<String, Vec<Site>> =
        sites_in(trees.as_slice()).expect("the fixture sources");
    let found: Vec<usize> = lines_of(&sites, "planted_tests.rs");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found,
        vec![3, 24],
        "the wait with no bound beside it and the plain `child.wait()` are the sites: {sites:?}"
    );
}

/// A planted start through the bounded helper is not reported,
/// and the same start written without the helper is,
/// so the helper this guard names is the one the scan accepts.
#[test]
fn a_planted_start_through_the_bounded_helper_is_not_reported() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("source-guard-test-wait-helper");
    let planted: &[&str] = &[
        "fn unbounded() -> std::process::Output {",
        "    return command.output().expect(\"the fixture Git runs\");",
        "}",
        "",
        "fn bounded_by_the_helper() -> Option<std::process::Output> {",
        "    return finished_within(move || return command.output().expect(\"runs\"));",
        "}",
    ];
    let text: String = planted.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", text.as_str())]);
    let roots: Vec<CrateRoot> = vec![test_root("planted_tests.rs")];
    let trees: Vec<SourceTree> = planted_trees(root.as_path(), roots);
    let sites: BTreeMap<String, Vec<Site>> =
        sites_in(trees.as_slice()).expect("the fixture sources");
    let found: Vec<usize> = lines_of(&sites, "planted_tests.rs");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found,
        vec![2],
        "the helper's line is no site, and the same wait with no helper above it is: {sites:?}"
    );
}

/// A planted wait with a `Duration` inside the argument list it is given is not reported,
/// and the same wait with the `Duration` beside that list is,
/// so the bound is read where the wait is given it.
#[test]
fn a_planted_wait_with_a_duration_the_scan_sees_is_not_reported() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("source-guard-test-wait-duration");
    let planted: &[&str] = &[
        "fn bounded_by_a_duration() -> std::process::Output {",
        "    return ended_within(child.wait().expect(\"the child ends\"), Duration::from_secs(5));",
        "}",
        "",
        "fn the_same_wait_with_no_duration() -> std::process::ExitStatus {",
        "    return child.wait().expect(\"the child ends\");",
        "}",
    ];
    let text: String = planted.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", text.as_str())]);
    let roots: Vec<CrateRoot> = vec![test_root("planted_tests.rs")];
    let trees: Vec<SourceTree> = planted_trees(root.as_path(), roots);
    let sites: BTreeMap<String, Vec<Site>> =
        sites_in(trees.as_slice()).expect("the fixture sources");
    let found: Vec<usize> = lines_of(&sites, "planted_tests.rs");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found,
        vec![6],
        "only the wait with no `Duration` beside it is a site: {sites:?}"
    );
}

/// What:
///  One planted file whose waits name no bound,
///  with a `Duration` written beside them in the three ways a line-based scan reads by accident:
///  two lines below,
///  on the line above with no name the wait writes,
///  and on the line above with the name the wait is given.
/// Why:
///  Issue 6809 was read from `bounded_near`,
///  which answered true on any bound word within one line above and two below,
///  so the first two of those three excused a wait nothing bounded.
///  The third is the shape a ceiling is handed to a call in,
///  and it is the one the scan must keep reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_WAITS_BESIDE_A_BOUND = ['fn times_something_else() ...', '    let _status = child.wait() ...', '    let taken: Duration = began.elapsed();', '    return taken;', '}', '', 'fn below_a_ceiling_it_does_not_name() ...', '    let ceiling: Duration = Duration::from_secs(5);', '    return child.wait() ...', '}', '', 'fn below_a_ceiling_it_is_given() ...', '    let ceiling: Duration = Duration::from_secs(5);', '    return ended_within(child.wait() ..., ceiling);', '}'];
/// ```
const PLANTED_WAITS_BESIDE_A_BOUND: &[&str] = &[
    "fn times_something_else() -> Duration {",
    "    let _status: std::process::ExitStatus = child.wait().expect(\"the child ends\");",
    "    let taken: Duration = began.elapsed();",
    "    return taken;",
    "}",
    "",
    "fn below_a_ceiling_it_does_not_name() -> std::process::ExitStatus {",
    "    let ceiling: Duration = Duration::from_secs(5);",
    "    return child.wait().expect(\"the child ends\");",
    "}",
    "",
    "fn below_a_ceiling_it_is_given() -> std::process::ExitStatus {",
    "    let ceiling: Duration = Duration::from_secs(5);",
    "    return ended_within(child.wait().expect(\"the child ends\"), ceiling);",
    "}",
];

/// A wait with a `Duration` two lines below it is reported,
/// and so is one with an unrelated ceiling on the line above,
/// while the wait that is handed the ceiling is not,
/// so a bound that stands beside a wait excuses nothing.
#[test]
fn a_planted_wait_with_a_duration_beside_it_that_it_is_not_given_is_reported() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("source-guard-test-wait-beside");
    let planted: String = PLANTED_WAITS_BESIDE_A_BOUND.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", planted.as_str())]);
    let roots: Vec<CrateRoot> = vec![test_root("planted_tests.rs")];
    let trees: Vec<SourceTree> = planted_trees(root.as_path(), roots);
    let sites: BTreeMap<String, Vec<Site>> =
        sites_in(trees.as_slice()).expect("the fixture sources");
    let found: Vec<usize> = lines_of(&sites, "planted_tests.rs");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found,
        vec![2, 9],
        "the wait with the `Duration` below it and the one below a ceiling it never writes are the sites: {sites:?}"
    );
}

/// What:
///  One planted test file's wait,
///  written once and planted in two folders so each folder's ledger file has a site of its own.
/// Why:
///  The ledger is one file for each source folder,
///  so a guard that read one file of it would report the other folder's wait as one nothing names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_WAIT_IN_EACH_OF_TWO_FOLDERS = ['fn its_wait() ...', '    return child.wait() ...', '}'];
/// ```
const A_WAIT_IN_EACH_OF_TWO_FOLDERS: &[&str] = &[
    "fn its_wait() -> std::process::ExitStatus {",
    "    return child.wait().expect(\"the child ends\");",
    "}",
];

/// An entry of a second file of the ledger folder names its site,
/// and a line of either file that the source no longer holds is reported with the file it stands in,
/// so the ledger is every file of its folder and never one of them.
#[test]
fn a_ledger_entry_in_a_second_file_of_the_ledger_folder_is_read() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("source-guard-test-wait-ledger-two-files");
    let planted: String = A_WAIT_IN_EACH_OF_TWO_FOLDERS.join("\n");
    write_tree(
        root.as_path(),
        &[
            ("first/planted_tests.rs", planted.as_str()),
            ("second/planted_tests.rs", planted.as_str()),
            (
                "source_guard/test_waits_not_yet_bounded/first.txt",
                "first/planted_tests.rs | its_wait | .wait( | the first folder's line, not moved yet\n",
            ),
            (
                "source_guard/test_waits_not_yet_bounded/second.txt",
                "second/planted_tests.rs | its_wait | .wait( | the second folder's line, not moved yet\n",
            ),
        ],
    );
    let roots: Vec<CrateRoot> = vec![
        test_root("first/planted_tests.rs"),
        test_root("second/planted_tests.rs"),
    ];
    let trees: Vec<SourceTree> = planted_trees(root.as_path(), roots);
    let ledgers: Vec<(String, String)> =
        ledger_texts(root.as_path()).expect("the fixture ledger folder");
    let found: Vec<String> =
        findings_in(trees.as_slice(), ledgers.as_slice(), &[]).expect("the fixture sources");
    // What: the second reading leaves the second file naming a function its own source no longer holds.
    // Why:  a sentence about a line sends its reader to the ledger file that holds it, which one file of the folder
    //       cannot do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFixtureFile({ root, path: 'source_guard/test_waits_not_yet_bounded/second.txt', text: STALE_LINE });
    // ```
    write_tree(
        root.as_path(),
        &[(
            "source_guard/test_waits_not_yet_bounded/second.txt",
            "second/planted_tests.rs | a_function_the_file_no_longer_holds | .wait( | the line an edit left behind\n",
        )],
    );
    let stale_ledgers: Vec<(String, String)> =
        ledger_texts(root.as_path()).expect("the fixture ledger folder");
    let stale: Vec<String> =
        findings_in(trees.as_slice(), stale_ledgers.as_slice(), &[]).expect("the fixture sources");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert!(
        found.is_empty(),
        "an entry of either file of the ledger folder names its site, and a guard that reads one file of the folder \
         reports the other folder's wait as one nothing names: {found:?}"
    );
    assert_eq!(
        stale.len(),
        2,
        "the second folder's wait no line names, and the line the source no longer holds: {stale:?}"
    );
    assert!(
        stale
            .iter()
            .any(|each| return each.contains("second/planted_tests.rs:2")),
        "the wait no line names is reported at its own line: {stale:?}"
    );
    assert!(
        stale.iter().any(|each| {
            return each.contains("second.txt") && each.contains("so remove 1 ledger line(s)");
        }),
        "the line the source no longer holds is reported with the ledger file that holds it: {stale:?}"
    );
}

/// A ledger line whose site is gone fails,
/// and one for a file that is no test source fails too,
/// so the list can only shrink.
#[test]
fn a_ledger_line_whose_site_is_gone_is_reported() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("source-guard-test-wait-ledger-stale");
    let planted: &[&str] = &[
        "fn unbounded() -> std::process::ExitStatus {",
        "    return child.wait().expect(\"the child ends\");",
        "}",
    ];
    let text: String = planted.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", text.as_str())]);
    let roots: Vec<CrateRoot> = vec![test_root("planted_tests.rs")];
    let trees: Vec<SourceTree> = planted_trees(root.as_path(), roots);
    let stale: &str = "planted_tests.rs | unbounded | .wait( | one site, not moved yet\nplanted_tests.rs | unbounded | \
                       .wait( | a second site the file no longer holds\nmoved_away_tests.rs | gone | .wait( | a site of a \
                       file that is gone\n";
    let found: Vec<String> = findings_in(trees.as_slice(), one_ledger(stale).as_slice(), &[])
        .expect("the fixture sources");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert!(
        found
            .iter()
            .any(|each| return each.contains("still names 2 `.wait(` wait(s)")),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .any(|each| return each.contains("moved_away_tests.rs")),
        "{found:?}"
    );
    assert_eq!(
        found.len(),
        2,
        "one stale count and one absent file: {found:?}"
    );
}

/// A new site the ledger does not name fails,
/// and the message names the line,
/// the call and the bounded helper.
#[test]
fn a_new_site_the_ledger_does_not_name_is_reported() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("source-guard-test-wait-ledger-new");
    let planted: &[&str] = &[
        "fn unbounded() -> std::process::ExitStatus {",
        "    return child.wait().expect(\"the child ends\");",
        "}",
    ];
    let text: String = planted.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", text.as_str())]);
    let roots: Vec<CrateRoot> = vec![test_root("planted_tests.rs")];
    let trees: Vec<SourceTree> = planted_trees(root.as_path(), roots);
    let found: Vec<String> = findings_in(trees.as_slice(), &[], &[]).expect("the fixture sources");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found.len(),
        1,
        "an empty ledger reports the one site: {found:?}"
    );
    assert!(found[0].contains("planted_tests.rs:2"), "{found:?}");
    assert!(REPAIR.contains("real_git_within"), "{REPAIR}");
    assert!(found[0].contains("real_git_within"), "{found:?}");
}

/// What:
///  One planted file with two functions,
///  the first holding three waits and the second holding one,
///  and the ledger text the controls below hand in.
/// Why:
///  A count of a whole file covers the second function's wait with a line naming the first,
///  which is what issue 6809 read the ledger doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_WAITS_IN_TWO_FUNCTIONS = ['fn first() ...', '    let a = child.wait() ...', '    let b = child.wait() ...', '    let c = child.wait() ...', '}', '', 'fn second() ...', '    let d = child.wait() ...', '}'];
/// ```
const PLANTED_WAITS_IN_TWO_FUNCTIONS: &[&str] = &[
    "fn first() -> std::process::ExitStatus {",
    "    let _a: std::process::ExitStatus = child.wait().expect(\"the child ends\");",
    "    let _b: std::process::ExitStatus = child.wait().expect(\"the child ends\");",
    "    return child.wait().expect(\"the child ends\");",
    "}",
    "",
    "fn second() -> std::process::ExitStatus {",
    "    return child.wait().expect(\"the child ends\");",
    "}",
];

/// What:
///  The ledger that names the three waits of `first`,
///  and one wait in a function the planted file no longer holds.
/// Why:
///  Its lines and the file's waits are four each,
///  so a count of the file leaves the file's waits unexplained by nothing,
///  while a count of the place it names finds the second function's wait and the stale line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEDGER_OF_ONE_FUNCTION = 'planted_tests.rs | first | .wait( | a wait of the first function\n'.repeat(3)
///   + 'planted_tests.rs | a_function_the_file_no_longer_holds | .wait( | the line an edit left behind\n';
/// ```
const LEDGER_OF_ONE_FUNCTION: &str = "planted_tests.rs | first | .wait( | a wait of the first function, not moved yet\n\
                                       planted_tests.rs | first | .wait( | a wait of the first function, not moved yet\n\
                                       planted_tests.rs | first | .wait( | a wait of the first function, not moved yet\n\
                                       planted_tests.rs | a_function_the_file_no_longer_holds | .wait( | the line an \
                                       edit left behind\n";

/// A wait written into a function the ledger does not count is reported,
/// although the file's own count of waits is no higher than the ledger's lines,
/// and the stale line is reported beside it,
/// so a line counts the place it names and never the whole file.
#[test]
fn a_wait_in_another_function_of_a_listed_file_is_reported() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("source-guard-test-wait-ledger-place");
    let planted: String = PLANTED_WAITS_IN_TWO_FUNCTIONS.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", planted.as_str())]);
    let roots: Vec<CrateRoot> = vec![test_root("planted_tests.rs")];
    let trees: Vec<SourceTree> = planted_trees(root.as_path(), roots);
    let found: Vec<String> = findings_in(
        trees.as_slice(),
        one_ledger(LEDGER_OF_ONE_FUNCTION).as_slice(),
        &[],
    )
    .expect("the fixture sources");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found.len(),
        2,
        "the wait of the function the ledger does not count, and the line naming a place the file no longer holds: \
         {found:?}"
    );
    assert!(
        found
            .iter()
            .any(|each| return each.contains("planted_tests.rs:8") && each.contains("in `second`")),
        "the finding opens at the second function's wait and names the function it stands in: {found:?}"
    );
    assert!(
        found.iter().any(|each| {
            return each.contains("a_function_the_file_no_longer_holds")
                && each.contains("so remove 1 ledger line(s)");
        }),
        "the stale line is reported as one to remove: {found:?}"
    );
}

/// A ledger line that names a call the scan does not read is an error,
/// so a line misspelt by hand fails instead of excusing nothing.
#[test]
fn a_ledger_line_that_names_no_wait_call_is_an_error() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("source-guard-test-wait-ledger-misspelt");
    let planted: String = PLANTED_WAITS_IN_TWO_FUNCTIONS.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", planted.as_str())]);
    let roots: Vec<CrateRoot> = vec![test_root("planted_tests.rs")];
    let trees: Vec<SourceTree> = planted_trees(root.as_path(), roots);
    let outcome: Result<Vec<String>, String> = findings_in(
        trees.as_slice(),
        one_ledger("planted_tests.rs | first | .waited( | a call the scan does not read\n")
            .as_slice(),
        &[],
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    let error: String = outcome.expect_err("a misspelt call is an error");
    assert!(error.contains(".waited("), "{error}");
}

/// A file whose literal never closes is an error,
/// so an unterminated text hides no wait from the guard.
#[test]
fn a_file_with_an_unterminated_literal_is_an_error() {
    let outcome = unbounded_starts("fn a() {\n    let text = \"starts and never ends;\n");
    assert!(outcome.is_err(), "{outcome:?}");
}

/// What:
///  The one library this file's two controls have lifted,
///  and the one whose package does not stand.
///  `&str` is borrowed text (sibling:
///  `String`,
///  an owned buffer,
///  which a `format!` would have to make).
/// Why:
///  One name is the package a wait is planted in and the other is the package the same wait is written in and never
///  read,
///  so one tree proves both halves of the scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LIFTED_LIBRARY = 'a-lifted-library'
/// const A_LIBRARY_WHOSE_PACKAGE_DOES_NOT_STAND = 'a-library-whose-package-does-not-stand'
/// ```
const A_LIFTED_LIBRARY: &str = "a-lifted-library";
const A_LIBRARY_WHOSE_PACKAGE_DOES_NOT_STAND: &str = "a-library-whose-package-does-not-stand";

/// What:
///  The function one planted wait stands in,
///  so a control that reads the wait's place names the function the ledger would name.
/// Why:
///  A site is named by its function and its call and never by its line,
///  and the control holds a ledger line to the same two names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FUNCTION_THAT_WAITS = 'the_function_that_waits'
/// ```
const THE_FUNCTION_THAT_WAITS: &str = "the_function_that_waits";

/// What:
///  The wait every fixture of this file's two controls plants,
///  one entry per line so the line a control asserts on is the file's own.
/// Why:
///  A text folded across the source's own lines would put the wait on whichever line the folding chose,
///  and the control asserts on a line the plant never meant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_WAIT_IN_A_LIFTED_PACKAGE = ['fn the_function_that_waits() -> std::process::ExitStatus {', '    return child.wait().expect("the child ends");', '}']
/// ```
const A_WAIT_IN_A_LIFTED_PACKAGE: &[&str] = &[
    "fn the_function_that_waits() -> std::process::ExitStatus {",
    "    return child.wait().expect(\"the child ends\");",
    "}",
];

/// What:
///  The one test source a fixture package's library root declares,
///  written with `#[cfg(test)]` so the module tree classifies it as test-only.
/// Why:
///  The guard reads a package's test sources through that package's own manifest and module tree,
///  so a fixture file the root does not declare is one the walk would refuse as unreached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LIBRARY_ROOT_DECLARING_ONE_TEST_MODULE = '//! A fixture library root.\n#[cfg(test)]\nmod planted_tests;\n'
/// ```
const A_LIBRARY_ROOT_DECLARING_ONE_TEST_MODULE: &str = "//! A fixture library root, which declares one module the test build compiles.\n#[cfg(test)]\nmod planted_tests;\n";

/// What:
///  The manifest a fixture package stands with:
///  one library target,
///  whose path is written under the package's `src`.
/// Why:
///  A target path is what the guard's manifest reader turns into a root,
///  and without one there is no tree to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LIBRARY_MANIFEST = '[package]\nname = "a-lifted-library"\nversion = "0.0.0"\nedition = "2024"\n\n[lib]\nname = "a_lifted_library"\npath = "src/lib.rs"\n'
/// ```
const A_LIBRARY_MANIFEST: &str = concat!(
    "[package]\n",
    "name = \"a-lifted-library\"\n",
    "version = \"0.0.0\"\n",
    "edition = \"2024\"\n",
    "\n",
    "[lib]\n",
    "name = \"a_lifted_library\"\n",
    "path = \"src/lib.rs\"\n",
);

/// What:
///  The one test source of the crate the fixture reads,
///  which holds no wait at all.
/// Why:
///  The program's tree is read through its own manifest in the fixture too,
///  and a tree whose root file held a wait would add a second finding to the one a control counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PROGRAM_TEST_SOURCE_WITH_NO_WAIT = 'fn nothing_here() -> u8 {\n    return 1;\n}\n'
/// ```
const A_PROGRAM_TEST_SOURCE_WITH_NO_WAIT: &str = "fn nothing_here() -> u8 {\n    return 1;\n}\n";

/// What:
///  `fn a_tree_with_a_lifted_package(name) -> (PathBuf, Vec<SourceTree>)` writes the fixture tree this file's two
///  controls read:
///  a program crate of one test source,
///  the decision that lifts two libraries,
///  the first library's package with its manifest and its one test source,
///  and the second library's `src` holding the same test source with no manifest above it.
///  `PathBuf` is an owned path (sibling:
///  `&Path`,
///  a borrow of one),
///  and the pair is what the caller needs:
///  the folder to remove and the trees to read.
/// Why:
///  One tree answers both questions the scope raises:
///  a wait under a lifted package's `src` is read from that package,
///  and the same wait under a package whose manifest declares nothing is not read at all,
///  because nothing says the package stands.
///  The program's tree is in the fixture as well,
///  so the reading is asked of two trees at once and not only of the lifted one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aTreeWithALiftedPackage(name: string): [string, SourceTree[]]  // throws Error
/// ```
fn a_tree_with_a_lifted_package(name: &str) -> (PathBuf, Vec<SourceTree>) {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(name);
    let wait: String = A_WAIT_IN_A_LIFTED_PACKAGE.join("\n");
    // What: the decision file's own text, which names the two libraries in the order the real one names its five.
    // Why:  the guard reads that list at run time, so the fixture hands it the same shape of document.
    let decision: String = format!(
        "{{\n  \"{THE_LIFTED_KEY}\": [\n    \"{A_LIFTED_LIBRARY}\",\n    \"{A_LIBRARY_WHOSE_PACKAGE_DOES_NOT_STAND}\"\n  ]\n}}\n"
    );
    // What: where the decision file stands in the fixture, under the fixture crate's own folder.
    // Why:  the guard looks for it in the crate's folder and nowhere else, so the fixture puts it there.
    let decision_file: String = format!("crate/{THE_LIFTED_LIST}");
    // What: the manifest of the one package that stands, at the path a lift writes it at.
    // Why:  that path is what the guard's own reading looks for: `package/<the job>/core-rust/Cargo.toml`.
    let standing_manifest: String =
        format!("{PACKAGE_LEVEL}/{A_LIFTED_LIBRARY}/{LIFTED_CRATE_FOLDER}/Cargo.toml");
    // What: the library root of the package that stands, with the module its test build compiles.
    // Why:  the package's module tree starts at the root its manifest names, and the test source is reached only
    // through a `mod` declaration under a test gate.
    let standing_root: String =
        format!("{PACKAGE_LEVEL}/{A_LIFTED_LIBRARY}/{LIFTED_CRATE_FOLDER}/src/lib.rs");
    let standing_wait: String =
        format!("{PACKAGE_LEVEL}/{A_LIFTED_LIBRARY}/{LIFTED_CRATE_FOLDER}/src/planted_tests.rs");
    // What: the same two files under the library whose package has no manifest.
    // Why:  that is the state a library the decision names sits in before its lift lands, and the guard must read none
    // of it.
    let absent_root: String = format!(
        "{PACKAGE_LEVEL}/{A_LIBRARY_WHOSE_PACKAGE_DOES_NOT_STAND}/{LIFTED_CRATE_FOLDER}/src/lib.rs"
    );
    let absent_wait: String = format!(
        "{PACKAGE_LEVEL}/{A_LIBRARY_WHOSE_PACKAGE_DOES_NOT_STAND}/{LIFTED_CRATE_FOLDER}/src/planted_tests.rs"
    );
    write_tree(
        root.as_path(),
        &[
            (
                "crate/src/planted_tests.rs",
                A_PROGRAM_TEST_SOURCE_WITH_NO_WAIT,
            ),
            ("crate/Cargo.toml", A_PROGRAM_MANIFEST),
            (decision_file.as_str(), decision.as_str()),
            (standing_manifest.as_str(), A_LIBRARY_MANIFEST),
            (
                standing_root.as_str(),
                A_LIBRARY_ROOT_DECLARING_ONE_TEST_MODULE,
            ),
            (standing_wait.as_str(), wait.as_str()),
            (
                absent_root.as_str(),
                A_LIBRARY_ROOT_DECLARING_ONE_TEST_MODULE,
            ),
            (absent_wait.as_str(), wait.as_str()),
        ],
    );
    let trees: Vec<SourceTree> = trees_of(root.join("crate").as_path(), root.as_path())
        .expect("the fixture's program and the one library whose package stands");
    return (root, trees);
}

/// What:
///  The manifest of the fixture's program crate:
///  one test target,
///  written under the crate's `src`,
///  whose file holds no wait.
/// Why:
///  The program's own reading takes its roots from a manifest,
///  and one test target is what makes a fixture file a test source at all;
///  the fixture writes no library root,
///  so its manifest names none (sibling spelling:
///  the package beside it names a library target,
///  because a lifted library's test sources are reached through one).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PROGRAM_MANIFEST = '[package]\nname = "a-program"\nversion = "0.0.0"\nedition = "2024"\n\n[[test]]\nname = "planted"\npath = "src/planted_tests.rs"\n'
/// ```
const A_PROGRAM_MANIFEST: &str = concat!(
    "[package]\n",
    "name = \"a-program\"\n",
    "version = \"0.0.0\"\n",
    "edition = \"2024\"\n",
    "\n",
    "[[test]]\n",
    "name = \"planted\"\n",
    "path = \"src/planted_tests.rs\"\n",
);

/// A wait given no bound under a lifted package's `src` is reported,
/// the same wait under a package whose manifest declares nothing is not read at all,
/// and the program's own test source yields nothing,
/// so the scope reaches a package the moment that package's manifest stands.
#[test]
fn a_wait_of_a_lifted_packages_test_source_is_read_and_a_package_that_does_not_stand_is_not() {
    let (root, trees) = a_tree_with_a_lifted_package("source-guard-test-wait-lifted-package");
    let found: Vec<String> = findings_in(trees.as_slice(), &[], &[]).expect("the fixture sources");
    let identities: Vec<String> =
        test_source_paths_in(trees.as_slice()).expect("the fixture sources");
    let ledger: Vec<(String, String)> = ledger_texts(root.join("crate").join("src").as_path())
        .expect("the fixture's ledger folder");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        identities,
        vec![
            String::from("planted_tests.rs"),
            format!(
                "{PACKAGE_LEVEL}/{A_LIFTED_LIBRARY}/{LIFTED_CRATE_FOLDER}/src/planted_tests.rs"
            ),
        ],
        "the program's test target and the standing package's test module are the two test sources read, and the \
         package whose manifest declares nothing contributes none"
    );
    assert_eq!(
        found.len(),
        1,
        "the standing package's wait is the one finding: {found:?}"
    );
    assert!(
        found[0].starts_with(
            format!(
                "{PACKAGE_LEVEL}/{A_LIFTED_LIBRARY}/{LIFTED_CRATE_FOLDER}/src/planted_tests.rs"
            )
            .as_str()
        ),
        "the finding opens at the lifted file's own identity and its line: {found:?}"
    );
    assert!(
        !found.iter().any(|each| {
            return each.contains(A_LIBRARY_WHOSE_PACKAGE_DOES_NOT_STAND);
        }),
        "no finding names a library whose package does not stand: {found:?}"
    );
    assert!(
        ledger.is_empty(),
        "the fixture holds no ledger file, which is the state a tree of one finding is read in"
    );
}

/// A ledger line whose file stands in a lifted package names that file where it stands,
/// and the same line is reported once the package's file holds no such wait,
/// so a line of a lifted file is found by the reading that read the file and not by an empty one.
#[test]
fn a_ledger_line_of_a_lifted_packages_test_source_names_it_where_it_stands() {
    let (root, trees) = a_tree_with_a_lifted_package("source-guard-test-wait-ledger-of-a-package");
    let lifted_file: String =
        format!("{PACKAGE_LEVEL}/{A_LIFTED_LIBRARY}/{LIFTED_CRATE_FOLDER}/src/planted_tests.rs");
    // What: the one ledger line a round for a lifted folder writes: the file from the repository's top level, the
    //       function, the call and the reason.
    // Why:  that is the whole shape the first field's other spelling has to be matched by.
    let line: String = format!(
        "{lifted_file} | {THE_FUNCTION_THAT_WAITS} | .wait( | the library is lifted and the wait is not paid yet\n"
    );
    // What: the first reading, with the one line naming the lifted file where it stands.
    // Why:  an empty answer here is the whole claim: the line is found, so the file it names is a test source of a
    //       tree this guard read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = findingsIn(trees, oneLedger(line), [])
    // ```
    let named: Vec<String> =
        findings_in(trees.as_slice(), one_ledger(line.as_str()).as_slice(), &[])
            .expect("the fixture sources");
    // What: the second reading, taken after the package's own test source is written again holding no wait.
    // Why:  the same line must then be reported, or the first reading would also have passed had the guard read no
    //       file of that package at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeTree({ root, files: [[liftedFile, A_PROGRAM_TEST_SOURCE_WITH_NO_WAIT]] })
    // ```
    write_tree(
        root.as_path(),
        &[(lifted_file.as_str(), A_PROGRAM_TEST_SOURCE_WITH_NO_WAIT)],
    );
    let stale: Vec<String> =
        findings_in(trees.as_slice(), one_ledger(line.as_str()).as_slice(), &[])
            .expect("the fixture sources");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert!(
        named.is_empty(),
        "a line naming a lifted file where it stands is no finding, and a guard that read only the crate reports it \
         as stale: {named:?}"
    );
    assert_eq!(
        stale.len(),
        1,
        "the line the package's file no longer holds is the one finding: {stale:?}"
    );
    assert!(
        stale[0].contains("still names 1 `.wait(` wait(s)")
            && stale[0].contains(THE_FUNCTION_THAT_WAITS),
        "the line is reported with the function it names and as one to remove: {stale:?}"
    );
}

/// What:
///  The two helpers the excuse controls below plant,
///  written one line each so the line a wait stands on is the control's own.
/// Why:
///  One helper holds the wait an excuse names and the other holds a wait no excuse names,
///  and the control writes a doc line above them to prove what moves and what does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_EXCUSED_WAITS = ['fn excused_helper() ...', '    return command.output() ...', '}', '', 'fn an_unexcused_helper() ...', '    return command.output() ...', '}'];
/// ```
const PLANTED_EXCUSED_WAITS: &[&str] = &[
    "fn excused_helper() -> std::process::Output {",
    "    return command.output().expect(\"the fixture Git runs\");",
    "}",
    "",
    "fn an_unexcused_helper() -> std::process::Output {",
    "    return command.output().expect(\"the fixture Git runs\");",
    "}",
];

/// The two doc lines a control writes above `PLANTED_EXCUSED_WAITS`,
/// which move every wait in that text two lines down.
const AN_EDIT_ABOVE_THE_EXCUSED_HELPER: &[&str] = &[
    "/// A doc line the edit wrote above the helper.",
    "/// A second one, so every wait below it stands two lines lower.",
];

/// What:
///  The helpers a control plants so the wait an excuse names has moved into another function.
/// Why:
///  A line number would still match the moved wait,
///  and the excuse names a function that holds nothing now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_WAIT_THAT_MOVED = ['fn excused_helper() ...', '    return command.stdout_read() ...', '}', '', 'fn the_function_the_wait_moved_into() ...', '    return command.output() ...', '}'];
/// ```
const PLANTED_WAIT_THAT_MOVED: &[&str] = &[
    "fn excused_helper() -> std::process::Output {",
    "    return command.output_where_no_wait_is_made();",
    "}",
    "",
    "fn the_function_the_wait_moved_into() -> std::process::Output {",
    "    return command.output().expect(\"the fixture Git runs\");",
    "}",
];

/// What:
///  The one helper a control plants with two unbounded waits in it.
/// Why:
///  An excuse covers one site,
///  and an entry that would excuse both must fail rather than pass the second wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_TWO_WAITS_IN_ONE_FUNCTION = ['fn a_helper_with_two_waits() ...', '    let first = command.output() ...', '    return command.output() ...', '}'];
/// ```
const PLANTED_TWO_WAITS_IN_ONE_FUNCTION: &[&str] = &[
    "fn a_helper_with_two_waits() -> std::process::Output {",
    "    let first: std::process::Output = command.output().expect(\"runs\");",
    "    return command.output().expect(\"runs again\");",
    "}",
];

/// What:
///  `fn findings_of_a_planted_tree(name, text, excused) -> Vec<String>` writes one planted test file,
///  reads the findings of that tree with no ledger,
///  and removes the tree.
///  `&[Harness]` is a borrowed list of excuses (sibling:
///  `Vec<Harness>`,
///  the list such a borrow is taken from).
/// Why:
///  Every excuse control asks the same question of a different tree and the same empty ledger,
///  so only the text and the excuses differ between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsOfAPlantedTree(name, text, excused): string[]  // throws Error
/// ```
fn findings_of_a_planted_tree(
    name: &str,
    text: &str,
    excused: &[&Harness],
) -> Vec<String> {
    let root: std::path::PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(name);
    write_tree(root.as_path(), &[("planted_tests.rs", text)]);
    let roots: Vec<CrateRoot> = vec![test_root("planted_tests.rs")];
    let trees: Vec<SourceTree> = planted_trees(root.as_path(), roots);
    let found: Vec<String> =
        findings_in(trees.as_slice(), &[], excused).expect("the fixture sources");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    return found;
}

/// The excuse the controls below hand in,
/// which names the planted helper's own function and call.
fn the_planted_excuse() -> Harness {
    return Harness {
        file: "planted_tests.rs",
        item: "excused_helper",
        call: ".output(",
        why: "a planted excuse, whose site this control plants and reads",
    };
}

/// An excuse names the function its wait stands in,
/// so a doc line written above that function leaves the excuse standing,
/// and the wait no excuse names is still reported.
#[test]
fn an_excuse_outlives_a_line_an_edit_wrote_above_its_wait() {
    let mut lines: Vec<&str> = AN_EDIT_ABOVE_THE_EXCUSED_HELPER.to_vec();
    lines.extend(PLANTED_EXCUSED_WAITS);
    let planted: String = lines.join("\n");
    let excuse: Harness = the_planted_excuse();
    let found: Vec<String> = findings_of_a_planted_tree(
        "source-guard-wait-excuse-above",
        planted.as_str(),
        &[&excuse],
    );
    assert_eq!(
        found.len(),
        1,
        "the excused wait is taken out and the other one is reported: {found:?}"
    );
    assert!(
        found[0].contains("planted_tests.rs:8"),
        "the wait no excuse names is reported at its own line: {found:?}"
    );
}

/// An excuse whose function holds no such wait is reported,
/// and the wait that moved into another function is reported as one nothing names.
#[test]
fn an_excuse_whose_wait_moved_into_another_function_is_reported() {
    let planted: String = PLANTED_WAIT_THAT_MOVED.join("\n");
    let excuse: Harness = the_planted_excuse();
    let found: Vec<String> = findings_of_a_planted_tree(
        "source-guard-wait-excuse-moved",
        planted.as_str(),
        &[&excuse],
    );
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found.iter().any(|each| {
            return each.contains("no unbounded wait with that call stands in that function");
        }),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .any(|each| return each.contains("planted_tests.rs:6")),
        "the wait that moved is reported at the line it moved to: {found:?}"
    );
}

/// An excuse that would cover two waits in one function is reported,
/// so an entry always covers one site.
#[test]
fn an_excuse_that_would_cover_two_waits_is_reported() {
    let planted: String = PLANTED_TWO_WAITS_IN_ONE_FUNCTION.join("\n");
    let excuse: Harness = Harness {
        file: "planted_tests.rs",
        item: "a_helper_with_two_waits",
        call: ".output(",
        why: "a planted excuse that names a function holding two waits",
    };
    let found: Vec<String> = findings_of_a_planted_tree(
        "source-guard-wait-excuse-two-waits",
        planted.as_str(),
        &[&excuse],
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("2 unbounded waits with that call stand in that function"),
        "{found:?}"
    );
}

/// An excuse that names no function is reported,
/// so no entry excuses a wait the guard could not place.
#[test]
fn an_excuse_that_names_no_function_is_reported() {
    let planted: String = PLANTED_EXCUSED_WAITS.join("\n");
    let excuse: Harness = Harness {
        file: "planted_tests.rs",
        item: "",
        call: ".output(",
        why: "a planted excuse that names no function at all",
    };
    let found: Vec<String> = findings_of_a_planted_tree(
        "source-guard-wait-excuse-no-function",
        planted.as_str(),
        &[&excuse],
    );
    assert!(
        found
            .iter()
            .any(|each| return each.contains("this excuse names no function")),
        "{found:?}"
    );
}

/// What:
///  A `fn` declaration names the function it declares,
///  whatever visibility or qualifier stands before it,
///  and a line that declares no function names none.
/// Why:
///  The host carries no rustfmt,
///  so the guard cannot ask a formatter,
///  and a reader that took any line holding `fn` for a declaration would name a wait after a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(itemALineDeclares('pub(crate) fn git_with(')).toBe('git_with');
/// expect(itemALineDeclares('let f = |x| x;')).toBeUndefined();
/// ```
#[test]
fn a_declaration_names_its_function_and_another_line_names_none() {
    assert_eq!(
        item_a_line_declares("pub(crate) fn git_with("),
        Some(String::from("git_with"))
    );
    assert_eq!(
        item_a_line_declares("    fn a_method("),
        Some(String::from("a_method"))
    );
    assert_eq!(
        item_a_line_declares("pub(super) fn a_super_visor("),
        Some(String::from("a_super_visor")),
        "a visibility whose bracket closes in its own word is one word"
    );
    assert_eq!(
        item_a_line_declares("async fn run("),
        Some(String::from("run"))
    );
    assert_eq!(
        item_a_line_declares("pub(in crate::a) fn inside("),
        Some(String::from("inside"))
    );
    assert_eq!(
        item_a_line_declares("pub unsafe extern     fn called("),
        Some(String::from("called")),
        "the ABI's literal is spaces in the text this reader is given"
    );
    assert_eq!(
        item_a_line_declares("let f: fn() = nothing;"),
        None,
        "a `fn` written as a type declares no function"
    );
    assert_eq!(
        item_a_line_declares("    let f = |x: u8| return x;"),
        None,
        "a closure declares no named function"
    );
    assert_eq!(item_a_line_declares(""), None);
    assert_eq!(
        item_a_line_declares("fn"),
        None,
        "a `fn` keyword with no name after it declares nothing"
    );
}
