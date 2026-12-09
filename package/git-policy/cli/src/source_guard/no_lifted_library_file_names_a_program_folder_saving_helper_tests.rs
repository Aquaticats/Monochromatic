//! What:
//!  The guard on the uses a library's files make of the program's folder-saving helpers:
//!  no release file the placement data puts in a lifted library names
//!  `a_record_made_durable_with_a_sync` or `a_record_or_folder_the_account_alone_may_read_and_write`,
//!  the two modules that make a folder durable and keep it to the account that made it.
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
//!  and round 11 lifts the library the Cargo-lock copy stands in,
//!  so a use that grows back here keeps `fix-packages-after-copying-a-folder` from standing alone.
//!  The placement data puts both modules in `safe-file-saving`
//!  (`layout-placement/decided/native__foundation.json`),
//!  which the owner's answer of 2026-11-07 folds into the program
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Which libraries are lifted"),
//!  so the published calls the verdict for that library names take both jobs:
//!  a folder's mode from the standard library's own directory builder
//!  and the folder's flush from `rustix`
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Round 5's rest:
//!  what the split's command counts,
//!  and what closes each part").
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
//! Excuses:
//!  none.
//!  A file of a lifted library that names a folder-saving helper is a use the lift cannot carry,
//!  so the guard has no list to grow and none to shrink.
//! Anchor:
//!  `the_cargo_lock_copy_this_round_cleared_is_still_placed_in_a_lifted_library` fails when the reading stops
//!  placing that file in its library,
//!  and the check itself fails when its reading placed no release file in any lifted library,
//!  so a reading that reached nothing cannot pass for a tree with no use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lifted = readLiftedLibraries(); // package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json
//! const placements = readPlacements(); // doc/planning/cli-git-source-layout-groups.json
//! const found = releaseSources().filter((file) => lifted.includes(libraryOf(file)))
//!   .flatMap((file) => codeLines(file).filter((line) => /a_record_made_durable_with_a_sync|a_record_or_folder_the_account_alone_may_read_and_write/.test(line)));
//! assert(found.length === 0, found.join('\n'));
//! ```

/// The placement reading this guard asks,
/// which the sibling guard for the text helpers wrote and this one shares:
/// the plan the data and the decided rows give,
/// the count one run of the check read,
/// the one measurement over a set of sources,
/// and the release sources with their text.
///  The borrowed `&[&str]` those two functions take is the names a check refuses,
///  which is why two bans read the same placement data through one body.
use super::no_lifted_library_file_names_a_program_text_helper_tests::{
    TheCount,
    ThePlan,
    count,
    sources_with_text,
};
/// The owned path a source root is held in.
/// `PathBuf` owns the text it names,
/// where its sibling `&Path` only borrows a name that outlives the read.
use std::path::PathBuf;

/// The two modules a lifted library may not name,
/// by the module name their path ends with.
///  `a_record_made_durable_with_a_sync` flushes a record's folder and makes its entry durable,
///  and `a_record_or_folder_the_account_alone_may_read_and_write` creates a folder with the private mode
///  and changes a path's permission bits;
///  both are `safe-file-saving`'s files,
///  which the project folds into the program,
///  so naming either is naming a file the library cannot carry.
pub(crate) const FOLDER_SAVING_HELPERS: &[&str] = &[
    "a_record_made_durable_with_a_sync",
    "a_record_or_folder_the_account_alone_may_read_and_write",
];

/// The one release file this round changed,
/// by the path under `src/` it stands at,
/// which the placement data reaches through the split rule.
///  The check reads the placement of it,
///  so a data change that stops placing it in a lifted library is a finding of its own and never a silent pass.
const THE_FILE_THIS_ROUND_CLEARED: &str = "repair/package_repair_cargo_lock_keeping_the_bytes.rs";

/// No code line of a release file the plan places in a lifted library names a folder-saving helper.
#[test]
fn no_release_file_a_lifted_library_is_placed_in_names_a_folder_saving_helper() {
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
    let counted: TheCount = count(sources.as_slice(), &plan, FOLDER_SAVING_HELPERS);
    // The one line this check prints, so a passing run says what it read and not only that it passed.
    println!(
        "lifted libraries: {} release files placed, {} placed nowhere, {} code lines naming a program folder-saving helper",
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
        "{} code line(s) of release files the plan places in a lifted library name a program folder-saving helper, and a lifted library cannot name a file of the program: {}",
        counted.lines.len(),
        counted.lines.join("; ")
    );
}

/// The release file this round cleared is still placed in a lifted library by the reading,
/// so a reading that misplaced it fails here instead of passing the ban silently.
#[test]
fn the_cargo_lock_copy_this_round_cleared_is_still_placed_in_a_lifted_library() {
    let root: PathBuf = super::source_scan_tests::source_root();
    let sources: Vec<(String, String)> =
        sources_with_text(root.as_path()).expect("this crate's release sources");
    let files: Vec<String> = sources
        .iter()
        .map(|(relative, _text)| return relative.clone())
        .collect();
    let plan: ThePlan =
        ThePlan::read(files.as_slice()).expect("the placement data and the lifted list");
    let placed: Option<String> = plan.place(THE_FILE_THIS_ROUND_CLEARED);
    assert!(
        placed
            .as_deref()
            .is_some_and(|library| return plan.is_lifted(library)),
        "the placement data puts {THE_FILE_THIS_ROUND_CLEARED} in {placed:?}, which is no lifted library, so this guard no longer reads the file it was written for"
    );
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
    let planted: &str = "let durable: std::io::Result<()> = crate::foundation::a_record_made_durable_with_a_sync::sync_directory(path);\n// a comment naming `a_record_or_folder_the_account_alone_may_read_and_write` is no use\n";
    let sources: Vec<(String, String)> = files
        .iter()
        .map(|relative| return (relative.clone(), String::from(planted)))
        .collect();
    let counted: TheCount = count(sources.as_slice(), &plan, FOLDER_SAVING_HELPERS);
    assert_eq!(
        counted.lines,
        vec![String::from(
            "lock/a_placed_module.rs:1 names `a_record_made_durable_with_a_sync`"
        )],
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
