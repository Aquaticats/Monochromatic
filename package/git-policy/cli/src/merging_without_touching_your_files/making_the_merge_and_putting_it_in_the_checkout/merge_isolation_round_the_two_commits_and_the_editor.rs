//! What:
//!  The two commits one round of an isolated merge works on,
//!  the merge settings it reads,
//!  whether its message opens an editor,
//!  and whether the merge is a fast-forward.
//! Why:
//!  A round decides all of these before it reads the paths the merge changes,
//!  so they stand beside the round that asks for them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const start = readTheTwoCommits(session, gitDir, reference, shape, environment); // { ids, config, opensEditor, fetched, fastForwardable, mergeCommitWanted }
//! ```

/// The merge settings and the round's ending.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    MergeConfig,
};
/// The merge command line and its fast-forward choice.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::{
    FastForwardChoice,
    MergeShape,
};
/// The Git questions an isolated merge asks.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::{
    GitAnswerFailure,
    Session,
    lines_of,
    read_config,
    read_fetch_head,
};
/// The two questions a finish asks about the terminal before it ends an operation Git left stopped.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish::{
    editor_would_open,
    stdin_and_stdout_are_one_terminal,
};
/// Reading an environment value.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
/// An owned operating system string of the inherited environment.
use std::ffi::OsString;
/// A borrowed filesystem path to the Git directory.
use std::path::Path;

/// What:
///  The two commits one round works on and the settings that govern its merge.
/// Why:
///  The round reads the paths of these commits and hands them on to the merge tree.
pub(crate) struct TheTwoCommits {
    /// Whether the merge's message opens an editor.
    pub(crate) opens_editor: bool,
    /// The merge settings read from Git.
    pub(crate) config: MergeConfig,
    /// The commits a pull names in `FETCH_HEAD`,
    /// when the reference is `FETCH_HEAD`.
    pub(crate) fetched: Option<(String, String)>,
    /// The branch head and the target commit,
    /// in that order.
    pub(crate) ids: Vec<String>,
    /// Whether the branch head is an ancestor of the target.
    pub(crate) fast_forwardable: bool,
    /// Whether the merge must create a merge commit.
    pub(crate) merge_commit_wanted: bool,
}

/// What:
///  Read the two commits,
///  the merge settings and the editor choice of one round.
/// Why:
///  The round needs all of them before it reads the paths the merge changes,
///  and a command that native Git must run is handed on here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheTwoCommits(session, gitDir, reference, shape, environment): TheTwoCommits;
/// ```
pub(crate) fn read_the_two_commits(
    session: &Session,
    git_dir: &Path,
    reference: &str,
    shape: &MergeShape,
    environment: &[(OsString, OsString)],
) -> Result<TheTwoCommits, Bail> {
    // The value as text, with bytes that are not text replaced; `.map` takes the two steps by path.
    let auto_edit: Option<String> = environment_value(environment, "GIT_MERGE_AUTOEDIT")
        .as_deref()
        .map(std::ffi::OsStr::to_string_lossy)
        .map(std::borrow::Cow::into_owned);
    // `-m` gives the message and `--no-edit` declines the editor; without either a terminal opens one. The decision is
    //  only taken here: a merge whose paths hold the person's own work is this command's, whether an editor opens or not.
    let opens_editor: bool = shape.message.is_none()
        && !shape.no_edit
        && editor_would_open(auto_edit.as_deref(), stdin_and_stdout_are_one_terminal())
            .unwrap_or(true);
    let config: MergeConfig = read_config(session).map_err(GitAnswerFailure::into_message)?;
    if config.deferred {
        return Err(Bail::Forward(None));
    }
    // `FETCH_HEAD` is the merge of a pull: the one head the file lists for merging, and the file's lines name it in the message.
    let fetched: Option<(String, String)> = if reference == "FETCH_HEAD" {
        Some(read_fetch_head(git_dir)?)
    } else {
        None
    };
    let target_spec: String = match &fetched {
        Some((oid, _)) => format!("{oid}^{{commit}}"),
        None => format!("{reference}^{{commit}}"),
    };
    let both = session.run(&["rev-parse", "HEAD^{commit}", target_spec.as_str()])?;
    let ids: Vec<String> = lines_of(&both);
    if both.code != Some(0) || ids.len() != 2 {
        return Err(Bail::Forward(None));
    }
    let (head, target): (&str, &str) = (ids[0].as_str(), ids[1].as_str());
    let bases: Vec<String> = lines_of(&session.run(&["merge-base", "--all", head, target])?);
    let fast_forwardable: bool = bases.len() == 1 && bases[0] == head;
    if bases.len() == 1 && bases[0] == target {
        return Err(Bail::Forward(None));
    }
    if bases.is_empty() && !shape.allow_unrelated_histories {
        return Err(Bail::Forward(None));
    }
    let merge_commit_wanted: bool = match shape.fast_forward {
        FastForwardChoice::Never => true,
        FastForwardChoice::Allowed => false,
        FastForwardChoice::Default => config.fast_forward == Some(false),
    };
    return Ok(TheTwoCommits {
        opens_editor,
        config,
        fetched,
        ids,
        fast_forwardable,
        merge_commit_wanted,
    });
}
