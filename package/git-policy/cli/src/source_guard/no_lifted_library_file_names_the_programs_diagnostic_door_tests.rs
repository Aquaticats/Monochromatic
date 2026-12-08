//! What:
//!  The guard on the uses a library's files make of the program's diagnostic door
//!  (`foundation/diagnostic_log`) and of the program's error-line macro (`service_error!`).
//! Why:
//!  A lifted library is moved into a package of its own,
//!  and a file of it that names a file of the program cannot go:
//!  the program is not a crate the library may depend on.
//!  The owner answered how a library writes log lines
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  the owner's answer of 2026-11-07T11:05:21-05:00,
//!  section "The owner's words and the rules that bind this"):
//!  "libraries emit through the `tracing` crate;
//!  the program installs the output,
//!  keeps today's line format and the URL credential masking in that output layer."
//!  The split's method counts exactly this
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "The crate split":
//!  "for every surviving library,
//!  every use of a file that goes into the program is printed with the item names,
//!  and the run reports how many there are.
//!  A surviving library must show none").
//!  Round 5 of the split says `tracing` closes the paths that name the door
//!  (the same page,
//!  section "Round 5's rest:
//!  what the split's command counts,
//!  and what closes each part"),
//!  and round 11 lifts three of these libraries,
//!  so a use that grows back here keeps one of them from standing alone.
//! Scope:
//!  every release source of this crate (`release_sources_in`),
//!  placed by the one order `layout-placement/README.md` writes:
//!  a row of the planning data
//!  (`doc/planning/cli-git-source-layout-groups.json`,
//!  `after_the_reformat`),
//!  then the split rule
//!  (the longest module of the same source folder whose name a file's name begins,
//!  on an underscore boundary,
//!  when that module has a row),
//!  then the one target of its source folder,
//!  then a row of `layout-placement/decided/`.
//!  The reading is the one `source_guard::no_lifted_library_file_names_a_program_text_helper_tests` holds,
//!  so the two guards cannot disagree about where a file goes.
//!  A release file none of those places is outside this guard,
//!  because the placement data says nothing about it;
//!  the check prints how many such files it met.
//!  A finding is a code line,
//!  never a comment line:
//!  the text is cut at a leading `//`,
//!  as `source_scan_tests::code_lines` cuts it.
//! Excuses:
//!  none.
//!  A file of a lifted library that names the door or the macro is a use the lift cannot carry,
//!  so the guard has no list to grow and none to shrink.
//! Anchor:
//!  `the_twenty_files_this_round_cleared_are_still_placed_in_a_library` fails when the reading stops placing those
//!  files in their libraries,
//!  and the check itself fails when its reading placed no release file in any lifted library,
//!  so a reading that reached nothing cannot pass for a tree with no use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lifted = readLiftedLibraries(); // package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json
//! const found = releaseSources().filter((file) => lifted.includes(libraryOf(file)))
//!   .flatMap((file) => codeLines(file).filter((line) => NAMES.some((name) => line.includes(name))));
//! assert(found.length === 0, found.join('\n'));
//! ```

/// What:
///  `THE_PROGRAMS_OWN_NAMES` are the names a library's file may not carry:
///  the program's diagnostic door,
///  by the path under `crate`,
///  and the program's error-line macro in its two spellings.
/// Why:
///  The macro is reached as `crate::service_error!` from a file of this crate,
///  and a file that spelled the crate's own name would be the same use,
///  so both spellings are refused rather than the one a search happens to find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAMS_OWN_NAMES = ['crate::foundation::diagnostic_log', 'crate::service_error', 'git_policy_cli::service_error'];
/// ```
pub(crate) const THE_PROGRAMS_OWN_NAMES: &[&str] = &[
    "crate::foundation::diagnostic_log",
    "crate::service_error",
    "git_policy_cli::service_error",
];

/// What:
///  `ThePlan` is the placement answer this guard shares with the text-helper guard:
///  the plan,
///  read once,
///  and the one question asked of it.
///  `count` is that guard's measurement with the names a caller refuses.
///  `TheCount` is what one run of it read,
///  and `sources_with_text` is this crate's release sources,
///  one file's text at a time.
/// Why:
///  Two guards that read the same data must place a file the same way,
///  or one of them reports a use of a file the other never looked at,
///  and a second reading of the same three data files would be a second answer to keep in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TheCount, ThePlan, count, sourcesWithText } from './no_lifted_library_file_names_a_program_text_helper_tests';
/// ```
use super::no_lifted_library_file_names_a_program_text_helper_tests::{
    TheCount,
    ThePlan,
    count,
    sources_with_text,
};

/// What:
///  `source_root` is the crate's own source folder,
///  from the shared source scan.
/// Why:
///  This check walks the tree exactly as every other check of the crate's sources does,
///  so a file the module tree does not reach is no release file here either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sourceRoot } from './source_scan_tests';
/// ```
use super::source_scan_tests::source_root;

/// What:
///  `PathBuf` is an owned file-system path,
///  whose sibling `Path` cannot outlive the call that builds it.
/// Why:
///  The source root outlives the reading and is handed to each file this guard opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PathBuf } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///  `read_the_placement_of_this_tree` is the one reading this guard makes:
///  this crate's release sources,
///  with their text,
///  and the placement data keyed by them.
///  The pair a caller gets is those sources and the plan.
/// Why:
///  The check and its plant ask the same two questions of the same tree,
///  and a reading that stops reaching a lifted library must fail here rather than pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = () => { const sources = sourcesWithText(sourceRoot()); const files = sources.map(([f]) => f); const plan = ThePlan.read(files); return [sources, plan]; }
/// ```
fn read_the_placement_of_this_tree() -> (Vec<(String, String)>, ThePlan) {
    let root: PathBuf = source_root();
    let sources: Vec<(String, String)> =
        sources_with_text(root.as_path()).expect("this crate's release sources");
    // The source files' paths alone, which the split rule needs to find a folder's modules.
    let files: Vec<String> = sources
        .iter()
        .map(|(relative, _text)| return relative.clone())
        .collect();
    let plan: ThePlan =
        ThePlan::read(files.as_slice()).expect("the placement data and the lifted list");
    return (sources, plan);
}

/// No code line of a release file the plan places in a lifted library names the program's diagnostic door,
///  nor its error-line macro.
#[test]
fn no_release_file_a_lifted_library_is_placed_in_names_the_programs_diagnostic_door() {
    let (sources, plan): (Vec<(String, String)>, ThePlan) = read_the_placement_of_this_tree();
    let counted: TheCount = count(sources.as_slice(), &plan, THE_PROGRAMS_OWN_NAMES);
    // The one line this check prints, so a passing run says what it read and not only that it passed.
    println!(
        "lifted libraries: {} release files placed, {} placed nowhere, {} code lines naming the program's diagnostic \
         door or its error-line macro",
        counted.placed,
        counted.unplaced,
        counted.lines.len()
    );
    assert!(
        counted.placed > 0,
        "the placement data placed no release file in any lifted library, so a reading of {} files says nothing about \
         the uses that keep one from standing alone",
        sources.len()
    );
    assert!(
        counted.lines.is_empty(),
        "{} code line(s) of release files the plan places in a lifted library name the program's diagnostic door or \
         its error-line macro, and a lifted library writes its lines through `tracing` instead: {}",
        counted.lines.len(),
        counted.lines.join("; ")
    );
}

/// The twenty files this round cleared are still placed in a lifted library by the reading,
///  so a reading that misplaced them fails here instead of passing the ban silently.
#[test]
fn the_twenty_files_this_round_cleared_are_still_placed_in_a_library() {
    let (_sources, plan): (Vec<(String, String)>, ThePlan) = read_the_placement_of_this_tree();
    // The files this round changed, by the library the placement data gives each.
    let cleared: &[(&str, &str)] = &[
        (
            "foundation/work_awaited_within_a_ceiling.rs",
            "parallel-work-within-a-budget",
        ),
        (
            "process/signal_relay_child_published_to_the_handler.rs",
            "starting-and-watching-programs",
        ),
        (
            "process/step_output_read_whole_through_pipes.rs",
            "starting-and-watching-programs",
        ),
        (
            "push/child_watch.rs",
            "starting-and-watching-programs",
        ),
        (
            "push/child_watch_clock_marks_and_stopping.rs",
            "starting-and-watching-programs",
        ),
        (
            "push/child_watch_one_shot_run.rs",
            "starting-and-watching-programs",
        ),
        (
            "push/child_watch_signalling_only_the_child_that_was_started.rs",
            "starting-and-watching-programs",
        ),
        (
            "push/child_watch_task_loop_and_notice.rs",
            "starting-and-watching-programs",
        ),
        ("push/start_retry.rs", "starting-and-watching-programs"),
        (
            "lock/proc_fd_holder_scan.rs",
            "starting-and-watching-programs",
        ),
        (
            "repair/package_repair.rs",
            "fix-packages-after-copying-a-folder",
        ),
        (
            "repair/package_repair_cargo.rs",
            "fix-packages-after-copying-a-folder",
        ),
        (
            "repair/package_repair_cargo_concurrent.rs",
            "fix-packages-after-copying-a-folder",
        ),
        (
            "repair/package_repair_cargo_lock.rs",
            "fix-packages-after-copying-a-folder",
        ),
        (
            "repair/package_repair_cargo_one_workspace.rs",
            "fix-packages-after-copying-a-folder",
        ),
        (
            "repair/package_repair_pnpm.rs",
            "fix-packages-after-copying-a-folder",
        ),
        (
            "repair/package_repair_toolchain_copy_removal.rs",
            "fix-packages-after-copying-a-folder",
        ),
        (
            "repair/package_repair_toolchain_install.rs",
            "fix-packages-after-copying-a-folder",
        ),
        (
            "repair/package_repair_toolchain_launcher_records.rs",
            "fix-packages-after-copying-a-folder",
        ),
        (
            "repair/package_repair_toolchain_object_identity.rs",
            "fix-packages-after-copying-a-folder",
        ),
    ];
    for (relative, library) in cleared {
        let placed: Option<String> = plan.place(relative);
        assert_eq!(
            placed.as_deref(),
            Some(*library),
            "the placement data puts {relative} in {placed:?}, so this guard no longer reads the files it was written \
             for"
        );
    }
}

/// A planted name in a file the plan places in a lifted library is a finding,
///  and the same name reads as nothing when the plan places the file in the program.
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
    let planted: &str = "crate::foundation::diagnostic_log::warn(\"aTag\", \"a refusal\");\n\
                         // a comment naming `crate::service_error` is no use\n";
    let sources: Vec<(String, String)> = files
        .iter()
        .map(|relative| return (relative.clone(), String::from(planted)))
        .collect();
    let counted: TheCount = count(sources.as_slice(), &plan, THE_PROGRAMS_OWN_NAMES);
    assert_eq!(
        counted.lines,
        vec![String::from(
            "lock/a_placed_module.rs:1 names `crate::foundation::diagnostic_log`"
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
