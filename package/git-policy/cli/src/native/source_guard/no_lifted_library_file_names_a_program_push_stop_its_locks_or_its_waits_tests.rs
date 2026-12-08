//! What:
//!  The guard on the uses a lifted library's files make of the program's stop of a push,
//!  of the lock files a stopped push can leave,
//!  and of the rule that picks the bound a stalled step is waited for:
//!  no release file the placement data puts in `starting-and-watching-programs` names `bounded_push`,
//!  `stopped_git_locks` or `wait_ceilings`.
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
//!  and round 11 lifts `starting-and-watching-programs`,
//!  so a use that grows back here keeps it from standing alone.
//!  The coordinating session decided the shape of each closing
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Round 5's rest":
//!  "A library that waits on a child stops the child with its own stop,
//!  and takes the sweep of locks as the after-stop value round 4 built",
//!  and "The rule that picks a stall ceiling stays in the program,
//!  and the wait takes two durations").
//!  So the library ends a child it owns itself,
//!  the caller hands it what to run once that child is gone,
//!  and the caller hands it both bounds of a stalled step.
//! Scope:
//!  every release source of this crate (`sources_with_text`),
//!  placed by the one order `layout-placement/README.md` writes:
//!  a row of the planning data
//!  (`doc/planning/cli-git-source-layout-groups.json`,
//!  `after_the_reformat`),
//!  then the split rule (the longest module of the same source folder that the file's name begins,
//!  on an underscore boundary,
//!  when that module has a row),
//!  then the one target of its source folder,
//!  then a row of `layout-placement/decided/`.
//!  The check reads the library this round clears and not every lifted library,
//!  because the repair library's own four lines naming `wait_ceilings`
//!  (`repair/package_repair_command.rs`, three of them,
//!  and `package_repair_command_words.rs`, one)
//!  are the plan's to name or the owner's to decide,
//!  as round six's page says
//!  (`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`,
//!  "The repair's program folder, 9 uses"),
//!  and a round closes the uses of the library its brief names.
//!  The reading is `no_lifted_library_file_names_a_program_text_helper_tests`,
//!  which holds the placement reader and the line reader,
//!  so no list of the library's files stands in this control
//!  and a file the placement data moves into the library is read here without an edit.
//!  A release file none of those places is outside this guard,
//!  because the placement data says nothing about it;
//!  the check prints how many such files it met,
//!  and the number it prints is the one a round reads when it says the data places no file.
//!  A finding is a code line,
//!  never a comment line:
//!  the text is cut at a leading `//`,
//!  as `source_scan_tests::code_lines` cuts it.
//!  A name is matched wherever it stands on the line,
//!  so a line that names a longer module beginning with one of these is a finding too:
//!  that over-reports a program use and never misses one.
//! Excuses:
//!  none.
//!  A file of this library that names the program's stop,
//!  its lock ledger or its wait ceilings is a use the lift
//!  cannot carry,
//!  so the guard has no list to grow and none to shrink.
//! Anchor:
//!  `the_files_this_round_cleared_are_still_placed_in_the_library` fails when the reading stops placing the three files this
//!  round cleared in the library,
//!  and the check itself fails when its reading placed no release file in the library,
//!  so a reading that reached nothing cannot pass for a tree with no use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lifted = readLiftedLibraries(); // package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json
//! const placements = readPlacements(); // doc/planning/cli-git-source-layout-groups.json
//! const found = releaseSources().filter((file) => libraryOf(file) === 'starting-and-watching-programs')
//!   .flatMap((file) => codeLines(file).filter((line) => /bounded_push|stopped_git_locks|wait_ceilings/.test(line)));
//! assert(found.length === 0, found.join('\n'));
//! ```

/// The placement reading and the line reader the text-helper guard of this folder holds,
/// which this check asks of its own three module names.
use super::no_lifted_library_file_names_a_program_text_helper_tests::{
    TheCount,
    ThePlan,
    findings_naming_in,
    sources_with_text,
};
/// The borrowed file system path the source root is read from;
/// `PathBuf` is its owned sibling.
use std::path::PathBuf;

/// What:
///  `THE_PROGRAM_MODULES` is each program module a file of the library may not name,
///  by the last segment of the path that reaches it:
///  `bounded_push` holds the run and the stop of a push,
///  `stopped_git_locks` the lock files a stopped push leaves and the ledger that finds them,
///  and `wait_ceilings` the rule that picks the bound a stalled step is waited for.
/// Why:
///   A path names a module by its segments,
///  and the segment that decides which file is meant is the last one,
///  so the check matches these three names wherever a code line writes them.
///  All three are program files
///  (`doc/planning/cli-git-source-layout-groups.json`,
///  `after_the_reformat.placements`,
///  each row's crate `cli`),
///  so naming one is a use the lift cannot carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAM_MODULES: readonly string[] = ['bounded_push', 'stopped_git_locks', 'wait_ceilings'];
/// ```
pub(crate) const THE_PROGRAM_MODULES: &[&str] =
    &["bounded_push", "stopped_git_locks", "wait_ceilings"];

/// What:
///  `THE_LIBRARY_THIS_ROUND_CLEARS_FOR` is the lifted library whose files this check reads,
///  as the plan's own list of the libraries it lifts names it.
/// Why:
///   The ban is one library's,
///  so a use that stands in another lifted library is another round's to close and never a red here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LIBRARY_THIS_ROUND_CLEARS_FOR = 'starting-and-watching-programs';
/// ```
pub(crate) const THE_LIBRARY_THIS_ROUND_CLEARS_FOR: &str = "starting-and-watching-programs";

/// What:
///  `THE_FILES_THIS_ROUND_CLEARED` is each release file the placement data puts in that library whose use of one of those
///  three modules this round closed:
///  the wait of a step that owns its child and stops it at its ceiling,
///  the wait of a step that owns its child and stops it when the service is stopped,
///  and the clock that judges whether a started program still makes progress.
/// Why:
///   The anchor reads each one again,
///  so a reading that misplaced them fails here instead of passing the ban over a tree it no longer reads,
///  as the text-helper guard's own anchor does for its four readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FILES_THIS_ROUND_CLEARED: readonly string[] = ['process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs', 'process/child_awaited_until_it_exits_or_the_service_is_stopped.rs', 'push/push_progress.rs'];
/// ```
pub(crate) const THE_FILES_THIS_ROUND_CLEARED: &[&str] = &[
    "process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs",
    "process/child_awaited_until_it_exits_or_the_service_is_stopped.rs",
    "push/push_progress.rs",
];

/// What:
///  `count_in_the_library(sources, plan, names) -> TheCount` is the guard's one measurement:
///  every code line of a release file the plan places in `THE_LIBRARY_THIS_ROUND_CLEARS_FOR` that names one of `names`,
///  beside how many release files the plan placed there and how many it placed nowhere.
///  `&[(String, String)]` borrows the pairs of file and text a caller read;
///  `&[&str]` borrows the names this guard bans.
/// Why:
///  The check and its fixture both ask one question of one library,
///  so one body answers both,
///  and a fixture's planted data is read exactly as the real data is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countInTheLibrary = (sources, plan, names) => ({ lines: sources.flatMap(([file, text]) => plan.place(file) === LIBRARY ? findingsNamingIn(file, text, names) : []), placed, unplaced });
/// ```
pub(crate) fn count_in_the_library(
    sources: &[(String, String)],
    plan: &ThePlan,
    names: &[&str],
) -> TheCount {
    let mut lines: Vec<String> = Vec::<String>::new();
    let mut placed: usize = 0;
    let mut unplaced: usize = 0;
    for (relative, text) in sources {
        // What: The library the placement data puts this file's folder in, or nothing when no rule places it.
        // Why:  A file outside this library is another round's to read, and one no rule places is counted apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const library = plan.place(relative);
        // ```
        let Some(library) = plan.place(relative.as_str()) else {
            unplaced += 1;
            continue;
        };
        if library != THE_LIBRARY_THIS_ROUND_CLEARS_FOR {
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

/// No code line of a release file the placement data puts in `starting-and-watching-programs` names the program's stop of a
/// push,
/// its lock ledger,
/// or its rule for the bound of a stalled step.
#[test]
fn no_release_file_of_the_library_names_a_program_stop_or_a_wait_bound() {
    // `source_root` is the crate's `src` folder, which every source path here is read under.
    let root: PathBuf = super::source_scan_tests::source_root();
    // What: Every release source of the crate with its text, or the reason one could not be read.
    // Why:  The count asks one question of the whole release tree, and a file that cannot be read must stop the check by
    //       name rather than pass as an empty one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources = releaseSources(root).map((p) => [p, readFileSync(p, 'utf8')]);
    // ```
    let sources: Vec<(String, String)> =
        sources_with_text(root.as_path()).expect("this crate's release sources");
    // The release files' paths alone, which the split rule needs to find a folder's modules.
    let files: Vec<String> = sources
        .iter()
        .map(|(relative, _text)| return relative.clone())
        .collect();
    // The placement data, the decided rows and the lifted list, read once.
    let plan: ThePlan =
        ThePlan::read(files.as_slice()).expect("the placement data and the lifted list");
    let counted: TheCount = count_in_the_library(sources.as_slice(), &plan, THE_PROGRAM_MODULES);
    // The one line this check prints, so a passing run says what it read and not only that it passed.
    println!(
        "{}: {} release files placed there, {} placed nowhere, {} code lines naming the program's stop, its lock ledger or its wait ceilings",
        THE_LIBRARY_THIS_ROUND_CLEARS_FOR,
        counted.placed,
        counted.unplaced,
        counted.lines.len()
    );
    assert!(
        counted.placed > 0,
        "the placement data placed no release file in {}, so a reading of {} files says nothing about the uses that keep it from standing alone",
        THE_LIBRARY_THIS_ROUND_CLEARS_FOR,
        sources.len()
    );
    assert!(
        counted.lines.is_empty(),
        "{} code line(s) of release files the plan places in {} name the program's stop, its lock ledger or its wait ceilings, and a lifted library cannot name a file of the program: {}",
        counted.lines.len(),
        THE_LIBRARY_THIS_ROUND_CLEARS_FOR,
        counted.lines.join("; ")
    );
}

/// The three files this round cleared are still placed in the library by the reading,
/// so a reading that misplaced them fails here instead of passing the ban silently.
#[test]
fn the_files_this_round_cleared_are_still_placed_in_the_library() {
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
        // What: The library the placement data sends this file's folder to, or nothing when no rule places it.
        // Why:  A file the data places nowhere is outside the ban, so an anchor that read it as placed would be wrong.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const placed = plan.place(relative);
        // ```
        let placed: Option<String> = plan.place(relative);
        assert_eq!(
            placed.as_deref(),
            Some(THE_LIBRARY_THIS_ROUND_CLEARS_FOR),
            "the placement data puts {relative} in {placed:?}, so this guard no longer reads the files it was written for"
        );
    }
}

/// A planted name in a file the plan places in the library is a finding,
/// the same name reads as nothing when the plan places the file in the program,
/// and a name in another lifted library is no finding here,
/// so the check fails by name and never because it read nothing.
#[test]
fn a_planted_name_is_a_finding_only_in_the_library_this_round_clears() {
    // What: The planning data a fixture writes, holding one module in this library, one in another lifted library, and one
    //       in the program.
    // Why:  The real data places this crate's files by rules of its own, and a fixture's rows exercise those same rules on
    //       files whose answers the test states itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const planning = '{"after_the_reformat":{"placements":{"a_placed_module":["starting-and-watching-programs","reading","a_placed_module"],"a_other_module":["fix-packages-after-copying-a-folder","reading","a_other_module"],"a_program_module":["cli","the_lock","a_program_module"]},"folder_placement":{}}}';
    // ```
    let planning: &str = r#"{"after_the_reformat":{"placements":{"a_placed_module":["starting-and-watching-programs","reading","a_placed_module"],"a_other_module":["fix-packages-after-copying-a-folder","reading","a_other_module"],"a_program_module":["cli","the_lock","a_program_module"]},"folder_placement":{}}}"#;
    // What: The lifted list a fixture writes, naming both libraries the planning data uses.
    // Why:  A file placed in a library the list does not name is no lifted library's file, and the ban must not reach it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lifted = '{"lifted, in the order of the lifts":["starting-and-watching-programs","fix-packages-after-copying-a-folder"]}';
    // ```
    let lifted: &str = r#"{"lifted, in the order of the lifts":["starting-and-watching-programs","fix-packages-after-copying-a-folder"]}"#;
    // The crate's own folder, which the decided rows are read from.
    let crate_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // What: The four files the fixture hands the reading: one in this library, one in another, one in the program, and one
    //       no rule places.
    // Why:  The fourth is what the check counts as unplaced, and the other library is what it must leave alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = ['lock/a_placed_module.rs', 'lock/a_other_module.rs', 'lock/a_program_module.rs', 'lock/a_module_no_rule_places.rs'];
    // ```
    let files: Vec<String> = vec![
        String::from("lock/a_placed_module.rs"),
        String::from("lock/a_other_module.rs"),
        String::from("lock/a_program_module.rs"),
        String::from("lock/a_module_no_rule_places.rs"),
    ];
    let plan: ThePlan = ThePlan::of(planning, lifted, crate_folder.as_path(), files.as_slice())
        .expect("the planted documents");
    // What: One code line naming two of the banned modules, and one comment line naming a third, which is no use.
    // Why:  The finding must be the code line alone, and each name it writes must be reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const planted = 'let a = crate::push::bounded_push::stop_push(child, grace, crate::lock::stopped_git_locks::LockLedger::none());\n// a comment naming `wait_ceilings` is no use\n';
    // ```
    let planted: &str = "let a_stop = crate::push::bounded_push::stop_push(child, grace, crate::lock::stopped_git_locks::LockLedger::none());\n// a comment naming `wait_ceilings` is no use\n";
    let sources: Vec<(String, String)> = files
        .iter()
        .map(|relative| return (relative.clone(), String::from(planted)))
        .collect();
    let counted: TheCount = count_in_the_library(sources.as_slice(), &plan, THE_PROGRAM_MODULES);
    assert_eq!(
        counted.lines,
        vec![
            String::from("lock/a_placed_module.rs:1 names `bounded_push`"),
            String::from("lock/a_placed_module.rs:1 names `stopped_git_locks`"),
        ],
        "the planted names were read as {:?}, and only a file the plan places in this library may be a finding",
        counted.lines
    );
    assert_eq!(
        counted.placed, 1,
        "the planted files placed in this library, and the one in the other lifted library is not counted here"
    );
    assert_eq!(
        counted.unplaced, 1,
        "the planted files no rule places, which the guard must count and cannot read"
    );
    assert!(!plan.is_lifted("cli"), "the program is no lifted library");
}
