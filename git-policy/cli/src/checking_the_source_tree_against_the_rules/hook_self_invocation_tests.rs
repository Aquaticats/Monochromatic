//! Guard for the ban on Git starting the wrapper for a hook,
//! and on the wrapper running external hook programs.
//!
//! The commit path must write no hook entry that names the wrapper,
//! point `core.hooksPath` at a directory of its own making,
//! or start Git's hook runner,
//! and the executable reads a start name in one comparison,
//! of the ZED history event's own name,
//! and nowhere else.
//! The binary controls (`binary_external_hook_tests.rs`) prove the behavior end to end:
//! no configured hook runs,
//! a declared action does,
//! and a wrapper link named like a former entry behaves as `git`.
//! These controls prove the source shape,
//! so a reintroduced entry writer,
//! hook runner or `argv[0]` branch fails here
//! before any repository is built.
//!
//! The ban holds over every release source of the commit path,
//! which is stated as the modules the path's files declare plus the ban's own words,
//! so a file a split makes inside those modules is covered without anyone remembering it
//! (issue 6599:
//! the ban named ten files,
//! and the split of `the_commit_command/running_the_commit_command_and_saying_what_the_service_answered/commit_command.rs` and `the_commit_command/running_the_commit_command_and_saying_what_the_service_answered/service_commit.rs` left four receivers
//! no ban read).
//! The folders that path stood in scatter into other folders when the split's move carries them,
//! and a module name is what such a move leaves alone,
//! so the scope is read by module name (`THE_COMMIT_PATH_MODULES`) and by the words a violation writes
//! (`commit_path_sources`).
//! A commit-path file that neither names one of those words nor stands under one of those module names
//! is one this ban does not read,
//! and `SCOPE_ANCHORS` is what proves the scope still reaches the commit path;
//! a file that moves a hook entry out of it is found by a reader and by no rule here.
//! Two files of the path make a link for a reason that is not a hook,
//! and `MAY_HOLD` records each use by the line it is written on and the reason it may.
//! A link is banned by its name where a line spells it as a call,
//! as a path's last segment,
//! with its types written out,
//! or as the name a rename takes,
//! so a rename's import (`use std::os::unix::fs::symlink as make_link;`,
//! and the braced `use std::os::unix::fs::{symlink as make_link};`) and a function taken as a value are findings too.
//! The deprecated standard-library spelling of a symlink (`std::fs::soft_link`) is one of those names,
//! so a line that writes it is a finding as well.
//! A syscall entry is banned as the call that makes it (`libc::syscall`),
//! and never by the constant that numbers it,
//! because `libc::SYS_symlinkat` writes the system call's name inside a longer one.
//! What this ban does not see is a call a macro of another file expands to,
//! a name a glob import (`use super::*;`) or a type alias brings into scope,
//! and a call whose name and `(` a line break separates;
//! a reader checks each of those in a file that adds one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(commitPathSources().flatMap(([file, text]) => linesNoEntryExcuses([...linesHoldingOneOf([[file, text]], FORBIDDEN), ...linesCallingOneOf([[file, text]], LINKS)], MAY_HOLD))).toEqual([]);
//! ```

/// The pins' reader and the comment rule:
/// a line as written,
/// and comments on their own line only.
use super::{
    HoldingLine,
    MayHold,
    anchors_the_scope_no_longer_holds,
    assert_whole_line_comments_only,
    entries_that_match_nothing,
    lines_calling_one_of,
    lines_holding_one_of,
    lines_no_entry_excuses,
    module_name_of,
    modules_the_scope_no_longer_reads,
    pinned_code_lines,
};
/// The one walk of this crate's release sources,
/// which the scope below filters by module name and by the ban's words.
use crate::checking_the_source_tree_against_the_rules::the_plan_the_placement_data_gives_each_file_tests::sources_with_text;

/// The executable entry point,
/// whole.
const MAIN_SOURCE: &str = include_str!("../main.rs");

/// `main.rs`'s code text,
/// whole and in order:
/// comments cut,
/// leading and trailing blanks trimmed.
/// A change to any line here is a change to what `main` may do with the argument vector,
/// so the pin and the code change in one commit,
/// and a reviewer reads the two diffs together.
const MAIN_CODE: &[&str] = &[
    "#[cfg(test)]",
    "use monochromatic_empty_home as _;",
    "use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::write_what_waits as write_every_diagnostic_line_that_waits;",
    "use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_log_lines_off_the_calling_thread::{",
    "WAIT_BEFORE_AN_EXIT,",
    "write_what_waits,",
    "};",
    "#[cfg(target_os = \"linux\")]",
    "use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::root_mode_names::{",
    "self,",
    "RootModeStart,",
    "};",
    "use std::ffi::OsString;",
    "fn main() {",
    "git_policy_cli::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::state_the_words(",
    "git_policy_cli::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::DiagnosticWords {",
    "message_prefix: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::MESSAGE_PREFIX",
    ".current,",
    "longest_wait: WAIT_BEFORE_AN_EXIT,",
    "},",
    ");",
    "git_policy_cli::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::install_the_output_layer();",
    "git_policy_cli::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::state_the_service_log_entry(",
    "git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::say_it_as_the_service_log_says_it,",
    ");",
    "monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::the_build_of_the_process_runtime::state_the_pause(",
    "git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does::the_pause_a_control_states(),",
    ");",
    "#[allow(clippy::disallowed_methods)]",
    "let arguments: Vec<OsString> = std::env::args_os().collect();",
    "#[cfg(target_os = \"linux\")]",
    "{",
    "match root_mode_names::root_mode_start(arguments.as_slice()) {",
    "RootModeStart::Wrapper => {}",
    "RootModeStart::Arguments(mode_arguments) => {",
    "git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::message_when_the_program_panics::install_payload_free_panic_hook();",
    "let code: i32 = git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::run(mode_arguments);",
    "end_after_the_log(code);",
    "}",
    "RootModeStart::Refused(misuse) => {",
    "git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::message_when_the_program_panics::install_payload_free_panic_hook();",
    "let code: i32 =",
    "git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::refuse_root_mode_misuse(misuse);",
    "end_after_the_log(code);",
    "}",
    "}",
    "}",
    "let handed: &[OsString] = arguments.get(1..).unwrap_or_default();",
    "if git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::is_service_start(handed) {",
    "let code: i32 = match git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::service_options(handed) {",
    "Ok(options) => git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::run(options.as_slice()),",
    "Err(word) => {",
    "git_policy_cli::service_error!(",
    "\"an argument of the service is not text: {}\",",
    "word.to_string_lossy()",
    ");",
    "git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::EXIT_REFUSED",
    "}",
    "};",
    "end_after_the_log(code);",
    "}",
    "git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::message_when_the_program_panics::install_payload_free_panic_hook();",
    "let environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();",
    "let start_directory: git_policy_cli::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory =",
    "git_policy_cli::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::read_from_the_process();",
    "let forced_arm: git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::TheForcedArmThisBuildHas =",
    "git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::TheForcedArmThisBuildHas;",
    "let code: i32 = git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does_the_run_and_the_steps_it_drives::run_process(",
    "handed,",
    "environment.as_slice(),",
    "&start_directory,",
    "&forced_arm,",
    ");",
    "end_after_the_log(code);",
    "}",
    "fn end_after_the_log(code: i32) -> ! {",
    "let _diagnosed: bool = write_every_diagnostic_line_that_waits(WAIT_BEFORE_AN_EXIT);",
    "let _written: bool = write_what_waits(WAIT_BEFORE_AN_EXIT);",
    "std::process::exit(code);",
    "}",
];

/// What:
///  `THE_COMMIT_PATH_MODULES` is every module the commit path's ban was written about,
///  by its own name:
///  the three outside the two folders that decide what a commit's Git is started with or how a hook is found,
///  and the two files `MAY_HOLD` names.
/// Why:
///  The ban below is over the commit path and not over the whole tree,
///  because the wrapper starts Git and links names elsewhere by design,
///  and the folders that path was made of scatter into the target folders of the split's move.
///  A module name is what a move leaves alone,
///  so a file here is found wherever it stands,
///  and a module that stops answering to a release file fails the check below rather than passing as a scope of nothing.
///  What this does not read is a commit-path file that neither names one of the ban's own words nor stands under one of
///  these module names,
///  which is what the doc of `commit_path_sources` says beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COMMIT_PATH_MODULES = ['external_hooks', 'hooks_off', 'shadow_config', 'conclusion_copy', 'service_index_placement'];
/// ```
const THE_COMMIT_PATH_MODULES: &[&str] = &[
    "hooks_set_in_git_settings",
    "hooks_off",
    "shadow_config",
    "conclusion_copy",
    "putting_the_marked_file_in_place_as_the_lock",
];

/// What:
///  `THE_COMMIT_PATH_WORDS` are the words a file of the commit path writes to do what this ban forbids,
///  and the only words it reads to choose the files it reads:
///  the hook path setting the commit neutralises,
///  the way Git's hook runner is started,
///  and the entry writer's own two names.
/// Why:
///  A lane over the ban's own `FORBIDDEN_IN_COMMIT_PATH` would also choose files that name a raw literal start or the
///  executable's own path for their own work (the program that reads the process table starts `ps` by its literal name,
///  and the file that resolves the real Git names `current_exe`),
///  so the words that choose the files and the words that are findings are two lists.
///  A file of the commit path that writes a hook entry through a name another file hands it writes none of these words
///  and is not read;
///  the three modules outside the ban's own files are why `THE_COMMIT_PATH_MODULES` names files as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COMMIT_PATH_WORDS = ['hooksPath', 'write_hook_dispatch', 'hook_entry_name', 'hook_dispatch::', 'format!("core.hooksPath={}"', '"hook", "run"', 'PreparationHooks'];
/// ```
const THE_COMMIT_PATH_WORDS: &[&str] = &[
    "hooksPath",
    "write_hook_dispatch",
    "hook_entry_name",
    "hook_dispatch::",
    "format!(\"core.hooksPath={}\"",
    "\"hook\", \"run\"",
    "PreparationHooks",
];

/// What:
///  `THE_TREE_MODULES` is every module of that list the scope must still answer for by name.
/// Why:
///  A lane over the ban's own words selects the files that name them,
///  so a file whose own words change would leave the scope unnoticed;
///  these names are what fails instead of a scope that quietly shrank.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TREE_MODULES = [...THE_COMMIT_PATH_MODULES];
/// ```
const THE_TREE_MODULES: &[&str] = THE_COMMIT_PATH_MODULES;

/// What:
///  `SCOPE_ANCHORS` is the text that proves the scope still reaches the code this ban is about.
/// Why:
///  A scope that reached nothing would pass every tree,
///  and the hook paths the commit path neutralises are what the ban exists beside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCOPE_ANCHORS = [['hooksPath', 'the commit path still decides where Git looks for a hook']];
/// ```
const SCOPE_ANCHORS: &[(&str, &str)] = &[(
    "hooksPath",
    "no release file of the commit path still decides where Git looks for a hook, so this ban reaches nothing",
)];

/// What a commit-path source must never contain:
/// a way to write an entry,
/// a way to name this executable,
/// Git's hook runner,
/// a hooks path built from a transaction directory,
/// the former entry vocabulary,
/// or a rename of the type that starts a program.
/// Why the link names are read as calls rather than as `NAME(`:
///  a link is made by a call,
///  and its name also stands in the import that brings it in and in the value it is taken as,
///  which are the spellings a rename leaves visible;
///  `link` read as text is the tail of `read_link` and the middle of a word in a sentence a person reads,
///  so the name is read at its boundary and only where the line spells the call.
/// Why `Command as ` is here:
///  `Spawn::new("sh")` after `use std::process::Command as Spawn;` is the same start as `Command::new("sh")`,
///  and the line that says the name is the import.
const FORBIDDEN_IN_COMMIT_PATH: &[&str] = &[
    "current_exe",
    "write_hook_dispatch",
    "hook_entry_name",
    "hook_dispatch::",
    "format!(\"core.hooksPath={}\"",
    "\"hook\", \"run\"",
    "hook run",
    "PreparationHooks",
    "Command::new(\"",
    "Command::new(r",
    "Command as ",
];

/// What:
///  `LINKS_A_FILE_MAY_NOT_MAKE` is every call that makes one name lead to another,
///  spelled as the standard library and the C library spell them.
/// Why:
///  The ban exists so no commit path writes a hook entry,
///  and an entry is a link written under one of these names:
///  the call behind its path,
///  the bare call of an imported name,
///  the `at` form a directory descriptor goes through,
///  the name any other crate gives the same system call (`rustix::fs::linkat`),
///  the deprecated standard-library spelling of a symlink (`std::fs::soft_link`),
///  and the syscall entry itself,
///  because `libc::syscall(libc::SYS_symlinkat, ...)` writes the system call's name inside a longer constant
///  (`SYS_symlinkat`) where no name boundary reads it.
///  A name is read here where no longer name touches it,
///  so `link` is a finding and `hard_link`,
///  `read_link`,
///  `unlink` and `is_symlink` are not,
///  and the control beside this list plants every spelling and every one of those readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINKS_A_FILE_MAY_NOT_MAKE = ['symlink', 'symlinkat', 'soft_link', 'hard_link', 'link', 'linkat', 'syscall'];
/// ```
const LINKS_A_FILE_MAY_NOT_MAKE: &[&str] = &[
    "symlink",
    "symlinkat",
    "soft_link",
    "hard_link",
    "link",
    "linkat",
    "syscall",
];

/// What:
///  `MAY_HOLD` is the two commit-path files that make a link for a reason that is not a hook,
///  each with the one use of its name that file holds.
/// Why:
///  The ban holds over the two folders rather than over ten named files,
///  so the links those folders make for their own work are recorded where a reader of the ban meets them,
///  and an entry whose line went fails here instead of excusing a file for ever.
///  The line is what an entry names rather than a count:
///  a second link added to one of these files is a finding of its own,
///  and a link removed and another added leaves this entry naming a line that is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAY_HOLD = [{ file: 'a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/conclusion_copy.rs', text: 'symlink', line: '...', why: '...' }];
/// ```
const MAY_HOLD: &[MayHold] = &[
    MayHold {
        file: "a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/conclusion_copy.rs",
        text: "symlink",
        line: "std::os::unix::fs::symlink(std::fs::read_link(entry.path())?, &target)?;",
        why: "it copies the source's own links into the private index so a commit sees the tree it was made \
              in, which writes a link beside the copy and is no hook entry; the entry goes when the copy stops \
              following the source's links",
    },
    MayHold {
        file: "waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/putting_the_marked_file_in_place_as_the_lock.rs",
        text: "hard_link",
        line: "return std::fs::hard_link(from, to);",
        why: "it places an index file into the private index by linking it, which names no hook and starts \
              nothing; the entry goes when that placement stops linking",
    },
];

/// What:
///  `commit_path_sources()` is every release source of the commit path,
///  each as its `/`-separated identity and its text,
///  read through the one walk of the crate's sources:
///  the files that name one of `THE_COMMIT_PATH_WORDS`,
///  and the modules `THE_COMMIT_PATH_MODULES` names.
/// Why:
///  A ban over a place reads the place,
///  never a list of the files somebody remembered,
///  so a split's receivers are covered the day the split lands;
///  the folders the commit path was made of scatter into the target folders of the split's move,
///  and a module name and the words a violation must write are what a move leaves alone.
///  A file of the commit path that writes its hook entry through a name another file hands it writes none of these
///  words and is not read,
///  and neither is a call a macro of another file expands to;
///  that is what this scope does not cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commitPathSources = () => sourcesWithText(sourceRoot()).filter(([file, text]) => THE_COMMIT_PATH_MODULES.some((name) => moduleNameOf(file) === name) || THE_COMMIT_PATH_WORDS.some((word) => text.includes(word)));
/// ```
fn commit_path_sources() -> Vec<(String, String)> {
    let root: std::path::PathBuf = super::source_scan_tests::source_root();
    // What: every release source of the crate with its text, read one file at a time through the one walk.
    // Why:  the lane and the named modules are two readings of the same list, so the tree is read once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources = sourcesWithText(sourceRoot());
    // ```
    let sources: Vec<(String, String)> =
        sources_with_text(root.as_path()).expect("this crate's release sources");
    // What: the pairs the ban reads: a module the ban names, or a file that says one of the ban's words.
    // Why:  a violation writes one of the words, and a file the ban is about is found by its module name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = sources.filter(([file, text]) => named(file) || saysAWord(text));
    // ```
    let chosen: Vec<(String, String)> = sources
        .iter()
        .filter(|(relative, text)| {
            let named: bool = THE_COMMIT_PATH_MODULES
                .iter()
                .any(|name| return module_name_of(relative.as_str()) == *name);
            let says_a_word: bool = THE_COMMIT_PATH_WORDS
                .iter()
                .any(|word| return text.contains(*word));
            return named || says_a_word;
        })
        .map(|(relative, text)| return (relative.clone(), text.clone()))
        .collect();
    let unread: Vec<String> =
        modules_the_scope_no_longer_reads(chosen.as_slice(), THE_TREE_MODULES);
    assert!(
        unread.is_empty(),
        "these modules of the commit path answer to no release file, so the ban reaches less than it says:\n{}",
        unread.join("\n")
    );
    assert!(
        !chosen.is_empty(),
        "no release file of this crate names the commit path's words, so this ban reads nothing"
    );
    return chosen;
}

/// What:
///  The executable is the reviewed handful of statements,
///  whole.
/// Why:
///  `main` is where a start becomes a root mode,
///  so its code text is pinned line for line:
///  any line added,
///  removed,
///  reordered,
///  reworded or re-spelled fails here,
///  and the commit that changes it changes this list in the same diff.
///  A whole-line comment and a blank line are not code,
///  so an explanation re-pins nothing.
#[test]
fn main_is_the_reviewed_handful_of_statements() {
    assert_whole_line_comments_only("main.rs", MAIN_SOURCE);
    let code: Vec<String> = pinned_code_lines(MAIN_SOURCE, "main.rs")
        .into_iter()
        .filter(|line| {
            return !line.is_empty();
        })
        .collect();
    assert_eq!(
        code.len(),
        MAIN_CODE.len(),
        "main.rs has {} code line(s), and the reviewed text has {}: {code:#?}",
        code.len(),
        MAIN_CODE.len()
    );
    for (at, (found, want)) in code.iter().zip(MAIN_CODE.iter()).enumerate() {
        assert_eq!(
            found.as_str(),
            *want,
            "main.rs's code line {} is not the reviewed one",
            at + 1
        );
    }
}

/// What:
///  `lines_the_commit_path_may_not_hold(sources)` is every code line of those sources that holds one of
///  `FORBIDDEN_IN_COMMIT_PATH` or calls one of `LINKS_A_FILE_MAY_NOT_MAKE`.
/// Why:
///  The ban is one list of findings over one scope,
///  so the two readings are joined here rather than in each control that asks what the ban found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesTheCommitPathMayNotHold = (sources) => [...linesHoldingOneOf(sources, FORBIDDEN_IN_COMMIT_PATH), ...linesCallingOneOf(sources, LINKS_A_FILE_MAY_NOT_MAKE)];
/// ```
fn lines_the_commit_path_may_not_hold(sources: &[(String, String)]) -> Vec<HoldingLine> {
    let mut holding: Vec<HoldingLine> = lines_holding_one_of(sources, FORBIDDEN_IN_COMMIT_PATH);
    holding.extend(lines_calling_one_of(sources, LINKS_A_FILE_MAY_NOT_MAKE));
    return holding;
}

/// No release source of the commit path can write an entry,
/// name this executable,
/// run Git's hook runner or a shell,
/// make a link,
/// or build a hooks path of the transaction,
/// beyond the links `MAY_HOLD` records.
#[test]
fn the_commit_path_writes_no_entry_and_runs_no_hook_program() {
    let sources: Vec<(String, String)> = commit_path_sources();
    let holding = lines_the_commit_path_may_not_hold(sources.as_slice());
    let unexplained: Vec<String> = lines_no_entry_excuses(holding.as_slice(), MAY_HOLD);
    assert!(
        unexplained.is_empty(),
        "the commit path never writes a hook entry, names this executable, runs Git's hook runner, starts a \
         program by a literal name or makes a link:\n{}",
        unexplained.join("\n")
    );
}

/// Every `MAY_HOLD` entry still excuses a line,
/// so a link that went leaves the list no longer than it is.
#[test]
fn every_entry_of_the_list_still_excuses_a_line() {
    let sources: Vec<(String, String)> = commit_path_sources();
    let holding = lines_the_commit_path_may_not_hold(sources.as_slice());
    let stale: Vec<String> = entries_that_match_nothing(holding.as_slice(), MAY_HOLD);
    assert!(
        stale.is_empty(),
        "an entry names a line that no longer holds its text, so the list can only shrink:\n{}",
        stale.join("\n")
    );
}

/// The scope still reads the modules the commit path's ban was written about,
/// and still reaches the hook paths the commit path decides.
#[test]
fn the_scope_still_reads_the_commit_path_it_is_about() {
    let sources: Vec<(String, String)> = commit_path_sources();
    let unread: Vec<String> =
        modules_the_scope_no_longer_reads(sources.as_slice(), THE_TREE_MODULES);
    assert!(
        unread.is_empty(),
        "these modules of the commit path answer to no release file, so the ban reaches less than it says:\n{}",
        unread.join("\n")
    );
    let unanchored: Vec<String> =
        anchors_the_scope_no_longer_holds(sources.as_slice(), SCOPE_ANCHORS);
    assert!(
        unanchored.is_empty(),
        "the scope reached no file holding what this ban is about:\n{}",
        unanchored.join("\n")
    );
}

/// The scan flags each kind of violation it exists for,
/// one planted line per token,
/// and ignores comments:
/// a guard
///  that flagged nothing would pass every real source.
#[test]
fn the_scan_flags_every_forbidden_token_in_code_and_none_in_comments() {
    for token in FORBIDDEN_IN_COMMIT_PATH {
        let planted_code: String = format!("fn planted() {{\n    let _ = {token};\n}}\n");
        let sources: Vec<(String, String)> = vec![(String::from("planted.rs"), planted_code)];
        let holding = lines_holding_one_of(sources.as_slice(), FORBIDDEN_IN_COMMIT_PATH);
        assert!(
            lines_no_entry_excuses(holding.as_slice(), MAY_HOLD)
                .iter()
                .any(|sentence| return sentence.contains(token)),
            "{token} in code"
        );
        let planted_comment: String = format!("// {token} is explained here\nfn fine() {{}}\n");
        let commented: Vec<(String, String)> = vec![(String::from("planted.rs"), planted_comment)];
        assert!(
            lines_holding_one_of(commented.as_slice(), FORBIDDEN_IN_COMMIT_PATH).is_empty(),
            "{token} in a comment"
        );
    }
}

/// What:
///  The lines that make a link,
///  one per spelling the ban has to fail on,
///  and the lines that read a name's type or its target,
///  which make none.
/// Why:
///  A ban that failed on one spelling and passed another would be a ban a rename walks around,
///  and a ban that read `symlink` as text would fail every file that asks `is_symlink()`.
const SPELLINGS_OF_A_LINK: &[&str] = &[
    "let _ = std::os::unix::fs::symlink(from, to);",
    "let _ = libc::symlink(from, to);",
    "let _ = symlink(from, to);",
    "let _ = std::os::unix::fs::symlinkat(from, to, at);",
    "let _ = std::fs::soft_link(from, to);",
    "let _ = std::os::unix::fs::soft_link(from, to);",
    "let _ = soft_link(from, to);",
    "let _ = std::fs::hard_link(from, to);",
    "let _ = std::fs::link(from, to);",
    "let _ = libc::linkat(from, to, at);",
    "let _ = libc::syscall(libc::SYS_symlinkat, from, to);",
    "let _ = libc::syscall(libc::SYS_linkat, from, to, at);",
    "let _ = std::os::unix::fs::symlink::<_, _>(from, to);",
    "let _ = symlink::<_, _>(from, to);",
    "let _ = std::os::unix::fs::symlink (from, to);",
    "use std::os::unix::fs::symlink as make_link;",
    "use std::os::unix::fs::{symlink as make_link};",
    "let f = std::os::unix::fs::symlink;",
];

/// What:
///  `READINGS_OF_A_NAME` is the names that end in a banned call's name and make no link,
///  and the paths that end in one without calling it.
/// Why:
///  `is_symlink`,
///  `symlink_metadata` and `read_link` are how this crate asks what a name is and where it leads,
///  a ban that failed on them would fail every file that asks,
///  and `waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/putting_the_marked_file_in_place_as_the_lock.rs` holds a field named `link` that makes nothing.
const READINGS_OF_A_NAME: &[&str] = &[
    "let _ = kind.is_symlink();",
    "let _ = std::fs::symlink_metadata(path);",
    "let _ = std::fs::read_link(path);",
    "let _ = path.symlink_metadata();",
    "let _ = metadata.file_type().is_symlink();",
    "let _ = libc::unlink(path);",
    "pub link: &'a dyn Fn(&Path, &Path) -> std::io::Result<()>,",
    "let _ = (platform.link)(staged, lock);",
];

/// Every spelling of a call that makes a link is a finding,
/// every name the ban was narrowed away from is none,
/// and a comment naming either is no finding.
#[test]
fn the_ban_fails_on_every_spelling_of_a_link_and_on_no_reading_of_one() {
    let mut caught: Vec<&str> = Vec::new();
    for spelling in SPELLINGS_OF_A_LINK {
        let planted: Vec<(String, String)> = vec![(
            String::from("planted.rs"),
            format!("fn planted() {{\n    {spelling}\n}}\n"),
        )];
        let holding = lines_calling_one_of(planted.as_slice(), LINKS_A_FILE_MAY_NOT_MAKE);
        assert_eq!(
            holding.len(),
            1,
            "{spelling} makes one link and is {} finding(s)",
            holding.len()
        );
        let unexplained: Vec<String> = lines_no_entry_excuses(holding.as_slice(), MAY_HOLD);
        assert_eq!(
            unexplained.len(),
            1,
            "{spelling} is a link no entry excuses, and this is a file no entry names: {unexplained:?}"
        );
        caught.extend(holding.iter().map(|held| return held.text));
    }
    for call in LINKS_A_FILE_MAY_NOT_MAKE {
        assert!(
            caught.contains(call),
            "{call} is banned and no spelling of it was planted"
        );
    }
    for reading in READINGS_OF_A_NAME {
        let planted: Vec<(String, String)> = vec![(
            String::from("planted.rs"),
            format!("fn planted() {{\n    {reading}\n}}\n"),
        )];
        assert!(
            lines_calling_one_of(planted.as_slice(), LINKS_A_FILE_MAY_NOT_MAKE).is_empty(),
            "{reading} makes no link"
        );
    }
    for call in LINKS_A_FILE_MAY_NOT_MAKE {
        let commented: Vec<(String, String)> = vec![(
            String::from("planted.rs"),
            format!("// a {call} here is explained and makes nothing\nfn fine() {{}}\n"),
        )];
        assert!(
            lines_calling_one_of(commented.as_slice(), LINKS_A_FILE_MAY_NOT_MAKE).is_empty(),
            "{call} in a comment"
        );
    }
}

/// A link a split carried into a receiver is a finding,
/// and a second link in a file `MAY_HOLD` excuses fails,
/// because the entry names the one line the file's link stands on.
#[test]
fn the_ban_reads_a_receiver_of_the_split_and_the_entry_names_the_line_it_excuses() {
    let split: Vec<(String, String)> = vec![(
        String::from("a_receiver_the_split_made.rs"),
        String::from(
            "fn planted(a: &std::path::Path, b: &std::path::Path) {\n    let _ = std::fs::hard_link(a, b);\n}\n",
        ),
    )];
    assert!(
        !lines_no_entry_excuses(
            lines_the_commit_path_may_not_hold(split.as_slice()).as_slice(),
            MAY_HOLD
        )
        .is_empty(),
        "a link in a file the ban's folders hold is a finding whatever the file is named"
    );
    let second_use: Vec<(String, String)> = vec![(
        String::from(
            "a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/conclusion_copy.rs",
        ),
        String::from(
            "fn copied(from: &std::path::Path, to: &std::path::Path) {\n    let _ = std::fs::symlink(from, to);\n    let _ = std::fs::symlink(from, to);\n}\n",
        ),
    )];
    let two: Vec<String> = lines_no_entry_excuses(
        lines_the_commit_path_may_not_hold(second_use.as_slice()).as_slice(),
        MAY_HOLD,
    );
    assert_eq!(
        two.len(),
        2,
        "both links are findings, because the entry names the one line the file's link stands on: {two:?}"
    );
    let one_line: Vec<(String, String)> = vec![(
        String::from(
            "a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/conclusion_copy.rs",
        ),
        String::from(
            "fn copied(from: &std::path::Path, to: &std::path::Path) { let _ = std::fs::symlink(from, to); let _ = std::fs::symlink(from, to); }\n",
        ),
    )];
    let twice_on_one_line: Vec<String> = lines_no_entry_excuses(
        lines_the_commit_path_may_not_hold(one_line.as_slice()).as_slice(),
        MAY_HOLD,
    );
    assert_eq!(
        twice_on_one_line.len(),
        1,
        "the line that holds both links is the one finding: {twice_on_one_line:?}"
    );
    assert!(
        twice_on_one_line[0].contains("a_hidden_copy_of_git_data_for_preparing_commits/the_hidden_second_git_folder/conclusion_copy.rs"),
        "the finding names the file a reader opens: {twice_on_one_line:?}"
    );
}

/// What:
///  The spellings of a start the commit path may not make:
///  a literal name,
///  a raw literal name,
///  and a rename of the type
///  that spells a start.
/// Why:
///  A rename makes the call `Spawn::new("sh")`,
///  which holds neither literal text,
///  so the import that brings the name in is the line the ban reads.
const SPELLINGS_OF_A_START: &[&str] = &[
    "let _ = Command::new(\"sh\");",
    "let _ = Command::new(r\"sh\");",
    "use std::process::Command as Spawn;",
];

/// What:
///  The spellings of a start the commit path may still make:
///  the type imported under its own name,
///  and a start named by the path its caller resolved.
/// Why:
///  `waits_logs_names_and_checksums_used_everywhere/the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/hooks_off.rs` imports `std::process::Command` and starts Git by a value,
///  which names no program the ban is about,
///  so a ban that read the name anywhere would fail the file the commit path starts Git in.
const STARTS_THE_PATH_MAY_MAKE: &[&str] =
    &["use std::process::Command;", "let _ = Command::new(git);"];

/// Every spelling of a program start is a finding,
/// and the two the commit path makes are none.
#[test]
fn the_ban_reads_a_start_however_the_type_is_written() {
    for spelling in SPELLINGS_OF_A_START {
        let planted: Vec<(String, String)> = vec![(
            String::from("planted.rs"),
            format!("fn planted() {{\n    {spelling}\n}}\n"),
        )];
        let holding = lines_holding_one_of(planted.as_slice(), FORBIDDEN_IN_COMMIT_PATH);
        assert!(
            !lines_no_entry_excuses(holding.as_slice(), MAY_HOLD).is_empty(),
            "{spelling} is a start no entry excuses"
        );
    }
    for fine in STARTS_THE_PATH_MAY_MAKE {
        let planted: Vec<(String, String)> = vec![(
            String::from("hooks_off.rs"),
            format!("fn planted() {{\n    {fine}\n}}\n"),
        )];
        assert!(
            lines_holding_one_of(planted.as_slice(), FORBIDDEN_IN_COMMIT_PATH).is_empty(),
            "{fine} names no program the ban is about"
        );
    }
}
