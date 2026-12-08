//! What:
//!  The guard on the uses a library's files make of the program's file-saving helpers:
//!  no release file the placement data puts in a lifted library names `plain_file`,
//!  `rename_that_never_replaces` or `private_storage`,
//!  the modules that describe `safe-file-saving`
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
//!  and rounds 11 lift the two libraries this round's files belong to,
//!  so a use that grows back here keeps one of them from standing alone.
//!  The verdict for `safe-file-saving`
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Verdict for each library"),
//!  decided that file saving is nothing this project owns,
//!  and named the published calls that take each job:
//!  `tempfile` for the staging name and the no-replace publish,
//!  `rustix` for the directory sync and the exchange,
//!  and `tokio::fs` for the create-new.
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
//!  A file of a lifted library that names a file-saving helper is a use the lift cannot carry,
//!  so the guard has no list to grow and none to shrink.
//! Anchor:
//!  `the_seven_files_this_round_cleared_are_still_placed_in_a_lifted_library` fails when the reading stops placing
//!  those seven files in their libraries,
//!  and the check itself fails when its reading placed no release file in any lifted library,
//!  so a reading that reached nothing cannot pass for a tree with no use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lifted = readLiftedLibraries(); // package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json
//! const placements = readPlacements(); // doc/planning/cli-git-source-layout-groups.json
//! const found = releaseSources().filter((file) => lifted.includes(libraryOf(file)))
//!   .flatMap((file) => codeLines(file).filter((line) => /plain_file|rename_that_never_replaces|private_storage/.test(line)));
//! assert(found.length === 0, found.join('\n'));
//! ```

/// The placement reading this guard asks,
/// which its sibling wrote for the text helpers:
/// the plan the data and the decided rows give,
/// the count one run of the check read,
/// and the release sources with their text.
///  `&Path` is the borrowed path a source root is named by.
use super::no_lifted_library_file_names_a_program_text_helper_tests::{
    TheCount,
    ThePlan,
    count,
    sources_with_text,
};
/// The owned path a source root is held in.
use std::path::PathBuf;

/// The three modules a lifted library may not name,
/// by the module name their path ends with.
///  `plain_file` reads a file only when it is a plain one,
///  `rename_that_never_replaces` holds the two renames that lose nothing,
///  and `private_storage` holds the private,
///  crash-safe file primitives;
///  all three are `safe-file-saving`'s files,
///  which the project folds into the program,
///  so naming any of them is naming a file the library cannot carry.
pub(crate) const FILE_SAVING_HELPERS: &[&str] = &[
    "plain_file",
    "rename_that_never_replaces",
    "private_storage",
];

/// The seven release files this round changed,
/// by the path under `src/` each one stands at,
/// which the placement data spells with a key under `native/`.
///  The check reads the placement of each of them,
///  so a data change that stops placing one in a lifted library is a finding of its own and never a silent pass.
const THE_FILES_THIS_ROUND_CLEARED: &[&str] = &[
    "starting_and_watching_programs/which_programs_are_running_and_since_when/open_file_of_a_descriptor.rs",
    "starting_and_watching_programs/which_programs_are_running_and_since_when/process_tree_thread_child_lists.rs",
    "fix_packages_after_copying_a_folder/repairing_installed_packages/package_repair_cargo_lock_keeping_the_bytes.rs",
    "fix_packages_after_copying_a_folder/repairing_installed_packages/package_repair_cargo_lock_never_replacing.rs",
    "fix_packages_after_copying_a_folder/repairing_installed_packages/package_repair_toolchain_launcher_records.rs",
    "fix_packages_after_copying_a_folder/repairing_installed_packages/package_repair_toolchain_names_and_bounds.rs",
    "fix_packages_after_copying_a_folder/repairing_installed_packages/package_repair_toolchain_object_identity.rs",
];

/// No code line of a release file the plan places in a lifted library names a file-saving helper.
#[test]
fn no_release_file_a_lifted_library_is_placed_in_names_a_program_file_saving_helper() {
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
    let counted: TheCount = count(sources.as_slice(), &plan, FILE_SAVING_HELPERS);
    // The one line this check prints, so a passing run says what it read and not only that it passed.
    println!(
        "lifted libraries: {} release files placed, {} placed nowhere, {} code lines naming a program file-saving helper",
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
        "{} code line(s) of release files the plan places in a lifted library name a program file-saving helper, and a lifted library cannot name a file of the program: {}",
        counted.lines.len(),
        counted.lines.join("; ")
    );
}

/// The seven files this round cleared are still placed in a lifted library by the reading,
/// so a reading that misplaced them fails here instead of passing the ban silently.
#[test]
fn the_seven_files_this_round_cleared_are_still_placed_in_a_lifted_library() {
    let root: PathBuf = super::source_scan_tests::source_root();
    let sources: Vec<(String, String)> =
        sources_with_text(root.as_path()).expect("this crate's release sources");
    let files: Vec<String> = sources
        .iter()
        .map(|(relative, _text)| return relative.clone())
        .collect();
    let plan: ThePlan =
        ThePlan::read(files.as_slice()).expect("the placement data and the lifted list");
    for relative in THE_FILES_THIS_ROUND_CLEARED {
        let placed: Option<String> = plan.place(relative);
        assert!(
            placed
                .as_deref()
                .is_some_and(|library| return plan.is_lifted(library)),
            "the placement data puts {relative} in {placed:?}, which is no lifted library, so this guard no longer reads the files it was written for"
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
    let planted: &str = "let text: String = crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::plain_file::read_plain_text_at(path, 4096)?;\n// a comment naming `private_storage` is no use\n";
    let sources: Vec<(String, String)> = files
        .iter()
        .map(|relative| return (relative.clone(), String::from(planted)))
        .collect();
    let counted: TheCount = count(sources.as_slice(), &plan, FILE_SAVING_HELPERS);
    assert_eq!(
        counted.lines,
        vec![String::from("lock/a_placed_module.rs:1 names `plain_file`")],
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
