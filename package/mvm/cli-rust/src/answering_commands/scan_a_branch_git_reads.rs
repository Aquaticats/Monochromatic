//! What:
//!     Reads what one branch adds and what its tree holds through Git.
//! Why:
//!     The scan needs the branch's added lines,
//!     new file names,
//!     commit messages and the tree lines holding a live label.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-what-a-branch-adds.ts and branch-scan-tree.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and working folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Every Git read of the scan runs with the caller's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the borrowed and owned filesystem path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot walk up parent folders.
/// Why:
///     The checkout top is found by walking up from the scan's working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname, join, resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the crate's tree-answer reader and its place type.
/// What:
///     `tree_label_places_in` turns a `git grep` answer into file and line places without the matched text.
///     `TreeLabelPlace` owns one place's path and line.
///     Their siblings are the crate's classifiers (`refusing_classes_in_line` and others).
/// Why:
///     The tree read's answer holds a live machine's label and only file and line may stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { treeLabelPlacesIn, type TreeLabelPlace } from './branch-scan-tree.ts';
/// ```
use monochromatic_machine_traces_in_text::{
    TreeLabelPlace,
    tree_label_places_in,
};

/// Import this crate's Git runner.
/// What:
///     `run_git` starts Git with a deadline and `run_git_answer` keeps only its refusal text.
///     Their siblings are the constants and the running code in that module.
/// Why:
///     Every read starts `git` by name with today's limit and error words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from './spawn.ts';
/// ```
use crate::starting_programs_and_ssh::running_git_with_a_deadline::{
    run_git,
    run_git_answer,
};

/// How long one read of what a branch adds may take.
/// What:
///     This is today's `GIT_READ_MILLISECONDS` value from `package/mvm/cli/src/branch-scan-what-a-branch-adds.ts`.
///     Its sibling {@link TREE_READ_MILLISECONDS} bounds the tree read.
/// Why:
///     A read that hangs would hold the round that runs the scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_READ_MILLISECONDS = 120_000;
/// ```
const GIT_READ_MILLISECONDS: u64 = 120_000;

/// How long the read of the branch's whole tree may take.
/// What:
///     This is today's `TREE_READ_MILLISECONDS` value from `package/mvm/cli/src/branch-scan-tree.ts`.
///     Its sibling {@link GIT_READ_MILLISECONDS} bounds the three branch reads.
/// Why:
///     The tree read walks every file the branch carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TREE_READ_MILLISECONDS = 300_000;
/// ```
const TREE_READ_MILLISECONDS: u64 = 300_000;

/// What `git grep` ends with when the tree holds none of the names.
/// What:
///     Today's `branch-scan-tree.ts` names `1` as `NO_MATCH_STATUS` and treats it as answer,
/// not error.
///     Its sibling is any other nonzero exit status.
/// Why:
///     A tree holding no live label is a clean branch,
/// not a failed read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_MATCH_STATUS = 1;
/// ```
const NO_MATCH_STATUS: i32 = 1;

/// The name that marks the folder a checkout starts at.
/// What:
///     This is today's `CHECKOUT_MARKER` from `package/mvm/cli/src/folder-git-reads-run-in.ts`.
///     Its sibling is every other file a checkout holds.
/// Why:
///     The top is found from the scan's working folder without asking Git,
/// because the repository's wrapper refuses a Git command below that top.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKOUT_MARKER = '.git';
/// ```
const CHECKOUT_MARKER: &str = ".git";

/// What:
///     `BranchText` holds the three answers one branch's Git reads give.
/// Why:
///     The scan cuts these three texts into the places it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BranchText = { readonly diff: string; readonly names: string; readonly log: string };
/// ```
pub(crate) struct BranchText {
    /// What:
    ///     `diff` owns what `git diff --unified=0` printed for the branch against its base.
    ///     Its sibling is the borrowed `&str`,
    ///     which could not outlive the read's answer.
    /// Why:
    ///     The scan reads the added lines out of it.
    pub(crate) diff: String,
    /// What:
    ///     `names` owns what `git diff --name-only --diff-filter=A` printed for the same range.
    ///     Its sibling is the borrowed `&str`.
    /// Why:
    ///     The scan reads the new file names out of it.
    pub(crate) names: String,
    /// What:
    ///     `log` owns what `git log --format=@%h%n%B` printed for the commits the branch adds.
    ///     Its sibling is the borrowed `&str`.
    /// Why:
    ///     The scan reads the commit message lines out of it.
    pub(crate) log: String,
}

/// What:
///     `pub(crate) fn git_what_the_branch_adds(who: &WhoAsked, base: &str, head: &str, repo: &str) -> Result<BranchText, String>`
///     runs the three Git reads of what a branch adds for who asked.
/// Why:
///     The scan needs the branch's added lines,
///     new file names and commit messages.
///     `Err` carries the refusal message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function gitWhatTheBranchAdds({ base, head, repo }): Promise<BranchText>
/// ```
pub(crate) fn git_what_the_branch_adds(
    who: &WhoAsked,
    base: &str,
    head: &str,
    repo: &str,
) -> Result<BranchText, String> {
    // What: the range with three dots is what a branch adds to its base, and the two-dot range names the commits.
    // Why:  both ranges name the two sides once so each read's words stay short.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const threeDot = `${base}...${head}`; const twoDot = `${base}..${head}`;
    // ```
    let three_dot: String = format!("{base}...{head}");
    let two_dot: String = format!("{base}..{head}");
    // What: `Vec<String>` owns the argument words of one Git read.
    // Why:  the args outlive the call to the read and the read needs them as an owned list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const diffArgs: string[] = ['-C', repo, 'diff', ...];
    // ```
    let diff_args: Vec<String> = vec![
        String::from("-C"),
        repo.to_owned(),
        String::from("diff"),
        String::from("--unified=0"),
        String::from("--no-color"),
        String::from("--no-ext-diff"),
        String::from("--no-textconv"),
        three_dot.clone(),
    ];
    // What: the added line read's answer, trimmed as today's `spawn` trims it.
    // Why:  a trailing newline would count as a line the branch's text does not hold.
    // What: `?` unwraps an `Ok` answer and returns an `Err` early.
    // Why:  a failed read's message is the refusal the scan prints.
    let diff: String = run_git_answer(who, diff_args.as_slice(), GIT_READ_MILLISECONDS)?;
    let names_args: Vec<String> = vec![
        String::from("-C"),
        repo.to_owned(),
        String::from("diff"),
        String::from("--name-only"),
        String::from("--no-color"),
        String::from("--diff-filter=A"),
        three_dot,
    ];
    // The same early return for the new file names.
    let names: String = run_git_answer(who, names_args.as_slice(), GIT_READ_MILLISECONDS)?;
    let log_args: Vec<String> = vec![
        String::from("-C"),
        repo.to_owned(),
        String::from("log"),
        String::from("--format=@%h%n%B"),
        two_dot,
    ];
    // The same early return for the commit messages.
    let log: String = run_git_answer(who, log_args.as_slice(), GIT_READ_MILLISECONDS)?;
    // What: `BranchText { ... }` builds the three answers as one owned value.
    // Why:  the caller reads all three through one result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { diff, names, log };
    // ```
    return Ok(BranchText {
        diff,
        names,
        log,
    });
}

/// What:
///     `pub(crate) fn places_holding_live_names(who: &WhoAsked, names: &[String], repo: &str, revision: &str) -> Result<Vec<TreeLabelPlace>, String>`
///     asks Git which lines of the branch's tree hold a standing machine's name.
/// Why:
///     A branch publishes its whole tree,
/// and a label may stand in a file the diff does not name.
///     `Err` carries the refusal message unless Git answered that nothing matched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function placesHoldingLiveNames({ names, repo, revision }): Promise<TreeLabelPlace[]>
/// ```
pub(crate) fn places_holding_live_names(
    who: &WhoAsked,
    names: &[String],
    repo: &str,
    revision: &str,
) -> Result<Vec<TreeLabelPlace>, String> {
    // A tree read with no name to look for matches nothing and asks Git nothing.
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let mut args: Vec<String> = vec![
        String::from("-C"),
        repo.to_owned(),
        String::from("grep"),
        String::from("--line-number"),
        String::from("--fixed-strings"),
        String::from("--word-regexp"),
        String::from("--no-color"),
    ];
    for name in names {
        args.push(String::from("-e"));
        args.push(name.clone());
    }
    args.push(revision.to_owned());
    args.push(String::from("--"));
    args.push(String::from("."));
    let answer: String = match run_git(who, args.as_slice(), TREE_READ_MILLISECONDS) {
        Ok(answer) => answer,
        Err(error) => {
            if error.exit_code == Some(NO_MATCH_STATUS) {
                return Ok(Vec::new());
            }
            return Err(error.message);
        }
    };
    // What: `tree_label_places_in` keeps only each answer line's file and line.
    // Why:  the matched text holds a live label that must never reach the output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return treeLabelPlacesIn({ grepAnswer: answer, revision });
    // ```
    return Ok(tree_label_places_in(answer.as_str(), revision));
}

/// What:
///     `pub(crate) fn folder_git_reads_run_in(folder: &Path) -> PathBuf`
///     answers the top of the checkout the folder stands in,
/// or the folder itself when nothing above it marks a checkout.
/// Why:
///     Every Git read names this folder with `-C`,
/// which the repository's wrapper allows and which keeps the read on the worktree the scan was started in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderGitReadsRunIn({ folder }): string
/// ```
pub(crate) fn folder_git_reads_run_in(folder: &Path) -> PathBuf {
    // What: `Vec<PathBuf>` collects the folder and every folder above it, nearest first.
    // Why:  the nearest one holding `.git` is the checkout's top.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folders: string[] = [];
    // ```
    let mut folders: Vec<PathBuf> = Vec::new();
    let mut current: PathBuf = folder.to_path_buf();
    loop {
        folders.push(current.clone());
        // What: `parent()` borrows the folder above, or nothing at the filesystem's own top.
        // Why:  the top folder has no folder above it, which ends the walk.
        let parent: Option<&Path> = current.parent();
        let Some(parent_folder) = parent else {
            break;
        };
        current = parent_folder.to_path_buf();
    }
    for candidate in folders.iter() {
        // What: `.exists()` asks whether `.git` stands there as a folder or a file.
        // Why:  a linked worktree holds `.git` as a file and the main checkout as a folder.
        if candidate.join(CHECKOUT_MARKER).exists() {
            return candidate.clone();
        }
    }
    return folder.to_path_buf();
}
