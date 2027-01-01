//! What:
//!  The Git LFS step before a push the caller typed:
//! the pre-check,
//! the plan and the upload,
//! with the caller's streams.
//! Why:
//!  The parent owns the whole step,
//! so a refusal,
//! a plan that cannot be worked out and a failed upload are all explained by the process that saw them,
//! and the push is not started after any of them.
//! The configuration the plan reads comes from the snapshot the wrapper already took when it planned the invocation,
//! so a push whose repository is known costs no Git start for it;
//! without a snapshot one `config --get-regexp` start reads it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stop = await uploadBeforePush({ prefix, region, realGit, environment, overlay, settings }); if (stop !== undefined) return stop;
//! ```

/// The invocation's directory option.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_command_directory::effective_directory;
/// The builder of real-Git commands.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::git_command;
/// Who a real-Git start runs for:
/// the wrapper's own work,
/// not the person's command.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner;
/// What to upload.
/// What to upload,
/// and the destination branches the push's discovery already read.
use crate::uploading_large_files::reading_what_a_push_would_upload::lfs_destination_confirms_tracking_refs::DestinationHeads;
/// Narrows the plan to the objects the push introduces.
use crate::uploading_large_files::reading_what_a_push_would_upload::exact_large_files_a_push_introduces::narrow_plan_with_commits;
/// The refusal texts.
use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push::plan_failed_message;
/// The pre-check that the program can start.
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_push_precheck::lfs_refusal;
/// The upload itself.
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_upload::{
    run_upload_interactive,
    submodule_notice,
};
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_upload_plan::plan_upload;
use crate::uploading_large_files::reading_what_a_push_would_upload::lfs_upload_plan_itself::UploadPlan;
use crate::uploading_large_files::reading_what_a_push_would_upload::settings_the_upload_plan_reads::{
    GitQuery,
    PlanError,
    Settings,
    read_settings,
};
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query::{
    query_window,
    run_bounded_query,
};
/// The wait a question that shows no sign of work is ended by,
/// and its grace.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
/// The repository found from the files.
use crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::with_real_git;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::read_layout_after_success_for;
/// Owned OS strings for Git arguments.
use std::ffi::OsString;
/// Standard error as a writable stream.
use std::io::Write;
/// The real Git.
use std::path::Path;

/// What the step needs from the invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InteractiveUpload = { prefix: string[]; region: string[]; realGit: string; environment; overlay; settings?: Settings; destination?: DestinationHeads };
/// ```
pub struct InteractiveUpload<'a> {
    /// The global options before `push`.
    pub prefix: &'a [OsString],
    /// The arguments after `push`.
    pub region: &'a [OsString],
    /// The real Git,
    /// whose queries fill in what the invocation does not hold.
    pub real_git: &'a Path,
    /// The invocation's environment.
    pub environment: &'a [(OsString, OsString)],
    /// Variables added to the environment of every Git the wrapper starts.
    pub overlay: &'a [(OsString, OsString)],
    /// The configuration entries the plan reads,
    /// when the invocation already holds them.
    pub settings: Option<&'a [(String, String)]>,
    /// The branches the destination reported when this push discovered its updates,
    /// so the plan asks the destination nothing of its own.
    pub destination: Option<&'a DestinationHeads>,
}

/// What:
///  The read-only Git questions of the upload plan,
/// asked by starting the real Git with the invocation's prefix and overlay,
/// each bounded by the push's stall window.
/// `&'a InteractiveUpload<'a>` lends the invocation's facts for as long as this value lives.
/// Why:
///   The plan asks through the `GitQuery` trait,
/// and the state a question needs is one borrowed value,
/// so a struct stands where a closure that captured it stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InteractiveQuery implements GitQuery { constructor(readonly request: InteractiveUpload) {} ask(args: string[]): string {} }
/// ```
struct InteractiveQuery<'a> {
    /// The invocation whose prefix,
    /// real Git and overlay every question uses.
    request: &'a InteractiveUpload<'a>,
}

impl GitQuery for InteractiveQuery<'_> {
    fn ask(
        &mut self,
        query_arguments: &[&str],
    ) -> Result<String, String> {
        let mut arguments: Vec<OsString> = self.request.prefix.to_vec();
        arguments.extend(query_arguments.iter().map(OsString::from));
        // The question is asked through the push's own bounded query, so a Git that never answers is stopped and named instead of
        //  holding the push for good; the wait is the push's stall window, as it is for every query of a push. That query also
        //  starts the child through `spawn_retrying_without_blocking`, so a start the system refuses for lack of processes is
        //  tried again instead of ending the push.
        // The question is the wrapper's own read-only Git, so it runs with the monitor and the hooks off (`StartOwner::Wrapper`),
        //  never with the person's setting.
        let command: std::process::Command = git_command(
            self.request.real_git,
            arguments.as_slice(),
            self.request.overlay,
            StartOwner::Wrapper,
        );
        let asked: String = query_arguments.join(" ");
        let output = match run_bounded_query(
            command,
            asked.as_str(),
            query_window(self.request.environment),
            STOP_GRACE,
            self.request.environment,
        ) {
            Ok(done) => done,
            Err(error) => return Err(error.to_string()),
        };
        let text: String = String::from_utf8_lossy(output.stdout.as_slice())
            .trim()
            .to_owned();
        return match output.code {
            Some(0) => Ok(text),
            Some(1) if text.is_empty() => Ok(text),
            code => Err(format!(
                "exited with {code:?}: {}",
                String::from_utf8_lossy(output.stderr.as_slice()).trim()
            )),
        };
    }
}

/// What:
///  Run the step;
/// the status to stop with when the push must not start,
/// or nothing when it may.
/// Why:
///   A missing `git-lfs`,
/// a plan that cannot be worked out and a failed upload each end the push before it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uploadFirst(request: InteractiveUpload): number | undefined;
/// ```
pub fn upload_first(request: &InteractiveUpload<'_>) -> Option<i32> {
    // The directory the upload's `git-lfs` runs in, which is where its own relative `PATH` entries are read.
    let directory: std::path::PathBuf = effective_directory(
        std::env::current_dir().unwrap_or_default().as_path(),
        request.prefix,
    );
    if let Some(refusal) = lfs_refusal(
        request.prefix,
        request.region,
        request.environment,
        directory.as_path(),
    ) {
        // Terminal output error: the exit status already carries the refusal.
        let _written = std::io::stderr().write_all(refusal.as_bytes());
        return Some(1);
    }
    let mut query: InteractiveQuery<'_> = InteractiveQuery {
        request,
    };
    let read: Result<Settings, PlanError> = match request.settings {
        Some(held) => Ok(held.to_vec()),
        None => read_settings(&mut query),
    };
    let planned: Result<Option<UploadPlan>, PlanError> = match read {
        Ok(settings) => plan_upload(
            request.prefix,
            request.region,
            request.environment,
            directory.as_path(),
            settings.as_slice(),
            request.destination,
            &mut query,
        ),
        Err(error) => Err(error),
    };
    match planned {
        Ok(Some(plan)) => {
            // The layout is read from the files; a repository the readers decline keeps the plan, which `git-lfs` scans.
            // The plan came from Git queries that exited with status 0 (the settings may be held from an earlier query),
            // so Git had its say about the values it consults;
            // the files are read again,
            // and a plan that cannot be narrowed is still pushed by `git-lfs` and Git.
            let layout = read_layout_after_success_for(
                request.prefix,
                with_real_git(request.overlay, request.real_git).as_slice(),
            );
            let submodules: bool = plan.submodules;
            let commits = crate::uploading_large_files::reading_what_a_push_would_upload::exact_large_files_a_push_introduces::new_commits_named_by_git(&plan, &mut query);
            let Some(narrowed) =
                narrow_plan_with_commits(plan, layout.as_ref(), commits.as_deref())
            else {
                // Nothing of this repository to upload, but Git still pushes the submodules, whose objects are not covered.
                if submodules {
                    // Terminal output error: the notice is advisory.
                    let _written = std::io::stderr().write_all(submodule_notice().as_bytes());
                }
                return None;
            };
            return run_upload_interactive(
                &narrowed,
                request.prefix,
                directory.as_path(),
                request.real_git,
                request.environment,
                request.overlay,
                &mut std::io::stderr(),
            );
        }
        Ok(None) => return None,
        Err(error) => {
            // Terminal output error: the exit status already carries the refusal.
            let _written =
                std::io::stderr().write_all(plan_failed_message(error.0.as_str()).as_bytes());
            return Some(1);
        }
    }
}

/// The questions are controlled in the test module.
#[cfg(test)]
#[path = "lfs_interactive_tests.rs"]
mod tests;
