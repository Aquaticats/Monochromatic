//! What:
//!  The removal of a stage's untracked paths by Git's own clean,
//! handed only the paths the stage's listing named,
//! as literal pathspecs.
//! Why:
//!  `git clean --force -d` over the whole stage walks every folder of the clone to find the untracked paths
//! the listing already named;
//! with the collapsed folders as arguments it walks only those folders and leaves the same tree,
//! and an add whose listing names nothing starts no clean at all (`SPEC.md`).
//!
//! In TS you'd write (pseudicode):
//! ```ts
//! await cleanTheStage({ context, stage, environment, untracked });
//! ```

/// Import the runner for one captured Git start in the stage.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// Import the request and context types of one Git run.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
/// Import the keeping of a captured run's words in the journal.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::inner_git_words::record_words;
/// Import the bound on the pathspec bytes of one start,
/// and the literal pathspec prefix.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::{
    IGNORED_PATHS_QUERY_BYTES,
    TOP_LITERAL_PATHSPEC,
};
/// Import the owned argument text type.
use std::ffi::OsString;
/// Import the making of an argument from path bytes that are not text.
use std::os::unix::ffi::OsStringExt;
/// Import the borrowed path type.
use std::path::Path;

/// What:
///  Remove from the stage the untracked files and empty folders the listing named,
/// keeping ignored files and nested repositories,
/// by running `git clean --force -d` with only those paths as literal pathspecs,
/// and run nothing when the listing named none.
/// Why:
///  The listing already named every untracked path,
/// so Git walks only those and no other tree;
///  a list of paths can exceed the system's bound on one command line,
/// and the shared bound (`IGNORED_PATHS_QUERY_BYTES`,
///  whose note states
/// `MAX_ARG_STRLEN` for one argument and `ARG_MAX` for a whole command line)
/// leaves room for the rest of the command,
///  so the paths go in batches under it.
/// The `clean` carries no `--quiet`,
///  and what it says is kept in the journal and not printed,
/// because those paths belong to a stage the person's command never names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const arguments of [['clean', '--force', '-d', '--', ...]]) await runGit(arguments);
/// ```
pub(super) fn clean_the_stage(
    context: &GitContext,
    stage: &Path,
    environment: &[(OsString, OsString)],
    paths: &[Vec<u8>],
) -> Result<(), String> {
    let mut batch: Vec<OsString> = Vec::new();
    let mut batch_bytes: usize = 0;
    for path in paths {
        let cost: usize = TOP_LITERAL_PATHSPEC.len() + path.len() + 1;
        if !batch.is_empty() && batch_bytes + cost > IGNORED_PATHS_QUERY_BYTES {
            run_one_batch(context, stage, environment, &batch)?;
            batch = Vec::new();
            batch_bytes = 0;
        }
        // What: one literal pathspec argument, `:(top,literal)` followed by the path's bytes.
        // Why:  Git matches the repository-relative name byte for byte, whatever bytes it holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // batch.push(':(top,literal)' + path);
        // ```
        let mut spec: Vec<u8> = TOP_LITERAL_PATHSPEC.to_vec();
        spec.extend_from_slice(path.as_slice());
        batch.push(OsString::from_vec(spec));
        batch_bytes += cost;
    }
    if !batch.is_empty() {
        run_one_batch(context, stage, environment, &batch)?;
    }
    return Ok(());
}

/// What:
///  One `git clean --force -d -- :(top,literal)<path>...` start in the stage,
/// its words kept in the journal.
/// Why:
///  Every batch runs the same captured request in the same stage under the same Git directory,
/// and a batch that ends other than succeeded ends the restore naming the clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clean = await runGit(['clean', '--force', '-d', '--', ...specs]);
/// ```
fn run_one_batch(
    context: &GitContext,
    stage: &Path,
    environment: &[(OsString, OsString)],
    specs: &[OsString],
) -> Result<(), String> {
    let mut arguments: Vec<OsString> = vec![
        OsString::from("clean"),
        OsString::from("--force"),
        OsString::from("-d"),
        OsString::from("--"),
    ];
    arguments.extend(specs.iter().cloned());
    let clean_request: GitRequest = GitRequest {
        cwd: stage.to_path_buf(),
        arguments,
        without_prefix: true,
        environment: environment.to_vec(),
        ..GitRequest::default()
    };
    let clean = match run_git(context, &clean_request) {
        Ok(finished) => finished,
        Err(error) => return Err(format!("`git clean --force -d` could not start ({error})")),
    };
    if !clean.succeeded() {
        return Err(format!(
            "`git clean --force -d` ended with {:?}",
            clean.code
        ));
    }
    record_words(&["clean", "--force", "-d"], &clean);
    return Ok(());
}
