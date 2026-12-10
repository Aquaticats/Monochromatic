//! What:
//!  The one-shot Git questions of this crate are asked through the captured run,
//!  and no release file that asks one blocks a thread on `Command::output`.
//! Why:
//!  This is a check of the program's own release files,
//!  found by the words such a file writes rather than by the folder it stands in,
//!  because a split moves such a call into a sibling file and leaves behind the file it left,
//!  and the folder move of the layout rounds scatters a folder's files into the target folders their
//!  modules belong to;
//!  it reads the crate's sources through the program's source scan,
//!  and a folder of a lifted library may name no file of the program,
//!  so it stands here rather than beside `process/captured_child_run_to_its_end.rs`,
//!  which it names no file of.
//!  The round for issue 6540 moved `output_of_within_bound` out of `git_system_config`
//!  into `git_system_config_asking` on 2026-11-27 (`e58254244d`),
//!  and a control that named the file it left asserted a line that file no longer held (issue 6573).
//!  What this reading does not cover is said where the lane is:
//!  a file that asks Git one-shot through another crate's call writes neither word below and is no file
//!  this reading takes,
//!  and the crate's blocking-wait ban (`checking_the_source_tree_against_the_rules/blocking_code_off_the_runtime_tests.rs`) is what
//!  reads a blocking wait in release code that no file of this lane holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lane = releaseSourcesHolding(THE_ASKING_WORDS);
//! expect(modulesTheScopeNoLongerReads(lane, THE_TREE_MODULES)).toEqual([]);
//! expect(lane.filter(([, text]) => codeLines(text).includes(BLOCKING_ON_OUTPUT))).toEqual([]);
//! expect(lane.some(([, text]) => codeLines(text).includes(THE_CAPTURED_RUN))).toBe(true);
//! ```

use crate::checking_the_source_tree_against_the_rules::{
    modules_the_scope_no_longer_reads,
    release_sources_holding,
};

/// What:
///  `THE_CAPTURED_RUN` is the call a one-shot Git question is asked through:
///  a child awaited to its own end,
///  with its output read from files rather than through a pipe.
/// Why:
///  A question asked any other way waits for its child with no bound,
///  which is the failure the questions of this crate were changed to lose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CAPTURED_RUN = 'output_of_within_bound';
/// ```
const THE_CAPTURED_RUN: &str = "output_of_within_bound";

/// What:
///  `BLOCKING_ON_OUTPUT` is the standard library's call that waits for a child with no bound
///  and collects its whole output in memory.
/// Why:
///  Naming it once keeps both assertions of the control below about one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BLOCKING_ON_OUTPUT = '.output()';
/// ```
const BLOCKING_ON_OUTPUT: &str = ".output()";

/// What:
///  `THE_ASKING_WORDS` is the lane the control below reads:
///  the captured run a one-shot Git question is asked through,
///  and the blocking wait such a question is asked with when a file goes back to it.
/// Why:
///  A folder name is what the folder move changes,
///  so the scope is stated as the words a file writes to ask a question or to block on one,
///  and a file of either kind is read wherever a move puts it.
///  The blocking word is in the lane for the sake of the reading itself:
///  a file that went back to `Command::output` holds that word and is read,
///  so the ban below fails on it rather than missing it for holding none of the captured run's name.
///  A file that asks Git one-shot through another crate's call writes neither word,
///  and this reading does not take it;
///  the crate's blocking-wait ban
///  (`checking_the_source_tree_against_the_rules/blocking_code_off_the_runtime_tests.rs`) is what reads such a file's waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ASKING_WORDS = [THE_CAPTURED_RUN, BLOCKING_ON_OUTPUT];
/// ```
const THE_ASKING_WORDS: &[&str] = &[THE_CAPTURED_RUN, BLOCKING_ON_OUTPUT];

/// What:
///  `THE_TREE_MODULES` is every release module that asks a one-shot Git question today,
///  which the lane above must still answer for.
/// Why:
///  A lane that matched no file would pass every tree,
///  and a rename of one of these files leaves the lane reading fewer files than the claim is about;
///  the round that renames one writes the new name here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TREE_MODULES = ['git_system_config_asking', 'management_service_repository_selection', 'the_remote_a_typed_command_names'];
/// ```
const THE_TREE_MODULES: &[&str] = &[
    "git_system_config_asking",
    "management_service_repository_selection",
    "the_remote_a_typed_command_names",
];

/// The one-shot Git questions are asked through the captured run,
/// and no release file that asks one blocks a thread on `Command::output`.
///
/// What:
///  The call is required of the lane of files that ask a one-shot question,
///  and the failure names every file of the lane that blocks or none that asks.
/// Why:
///  A split moves a call into a sibling file:
///  `git_system_config.rs` lost `output_of_within_bound` to `git_system_config_asking.rs` on 2026-11-27,
///  so a control that named the file it left failed on `main` for a move that changed nothing
///  about the question it guards (issue 6573).
///  A module is what the claim is about:
///  the question is still asked by the same three modules,
///  and a caller that goes back to `Command::output` is read wherever it stands.
/// Gotcha:
///  The scan reads the tree's module declarations,
///  so a file no `mod` declaration reaches is an error,
///  rather than a file this control silently skips.
#[test]
fn the_one_shot_git_questions_no_longer_block_a_thread_on_command_output() {
    // What: `release_sources_holding` is every release source that names one of the lane's words,
    //       each with its text, read one file at a time through the crate's one walk.
    // Why:  The lane is the scope, so a file that moved into another folder is still read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lane = releaseSourcesHolding(THE_ASKING_WORDS);
    // ```
    let lane: Vec<(String, String)> =
        release_sources_holding(THE_ASKING_WORDS).expect("the crate's release sources");
    // What: `unread` is every module of the claim that no file of the lane answers to.
    // Why:  A lane of nothing passes every tree, so the modules the claim is about fail here instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unread = modulesTheScopeNoLongerReads(lane, THE_TREE_MODULES);
    // ```
    let unread: Vec<String> = modules_the_scope_no_longer_reads(lane.as_slice(), THE_TREE_MODULES);
    assert!(
        unread.is_empty(),
        "these modules that ask Git a one-shot question answer to no release file, so this ban reaches \
         less than it says:\n{}",
        unread.join("\n")
    );
    assert!(
        !lane.is_empty(),
        "no release file of this crate names `{THE_CAPTURED_RUN}` or `{BLOCKING_ON_OUTPUT}`, so this \
         control reads nothing"
    );
    // What: `asking` is the files of the lane that reach the captured run, and `blocking` is the files
    //       that call `Command::output`.
    // Why:  The two lists are the two halves of the claim, and each failure names its own list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asking: string[] = [];
    // const blocking: string[] = [];
    // ```
    let mut asking: Vec<&str> = Vec::new();
    let mut blocking: Vec<&str> = Vec::new();
    for (relative, text) in lane.iter() {
        // What: `code` is the file's code lines, so a doc comment that names a call is no finding.
        // Why:  A ban on a call reads the lines that write it and never the prose about it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const code = codeLines(text);
        // ```
        let code: String = super::source_scan_tests::code_lines(text.as_str());
        if code.contains(THE_CAPTURED_RUN) {
            asking.push(relative.as_str());
        }
        if code.contains(BLOCKING_ON_OUTPUT) {
            blocking.push(relative.as_str());
        }
    }
    assert!(
        blocking.is_empty(),
        "these release files block a thread on `Command::output`, which no ceiling ends; each asks its \
         question through `{THE_CAPTURED_RUN}`: {blocking:?}"
    );
    assert!(
        !asking.is_empty(),
        "no release file of the lane asks Git through `{THE_CAPTURED_RUN}` any more, so a one-shot \
         question is waited for with no bound"
    );
}
