//! What:
//!  Run one bounded `git push` of the auto-push,
//! preceded by the Git LFS upload when the repository has one.
//! Why:
//!  The auto-push and its reconcile pushes publish refs,
//! so they upload the LFS objects the pushed commits point to exactly as a typed `git push` does.
//! The wrapper is the parent of both children and captures their output,
//! so it owns the explanation:
//! a missing `git-lfs` is refused before anything starts,
//! a failed upload ends the attempt with the full explanation after the program's own output,
//! and the push is not started.
//! The push carries no hook,
//! and no process other than Git and `git-lfs` is started for this,
//! none of them the wrapper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const failed = plan && await uploadBounded(plan); if (failed) return failed; return await runBoundedPush(pushCommand(git, args));
//! ```

/// What to upload and the bounded run of it.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget;
/// Narrows the plan to the objects the push introduces.
use crate::uploading_large_files::reading_what_a_push_would_upload::exact_large_files_a_push_introduces::narrow_plan_with_commits;
use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push::plan_failed_message;
/// The check that the program can start.
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_push_precheck::lfs_refusal;
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_upload::{
    refused_job,
    run_upload_bounded,
    run_upload_bounded_awaiting,
};
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_upload_plan::plan_upload;
/// The same plan,
/// worked out with every wait on the runtime.
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_upload_plan_awaiting::plan_upload_awaiting;
use crate::uploading_large_files::reading_what_a_push_would_upload::lfs_upload_plan_itself::UploadPlan;
use crate::uploading_large_files::reading_what_a_push_would_upload::settings_the_upload_plan_reads::{
    GitQuery,
    GitQueryAwaiting,
    PlanError,
    Settings,
    read_settings,
    read_settings_awaiting,
};
/// The bounded push of the fetch,
/// which clears a stale reference lock before it runs.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::clearing_locks_around_a_push::run_bounded_push;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    git_command,
    run_query,
    run_query_awaiting,
};
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_push::run_bounded_push_awaiting;
/// The grace a stopped child gets,
/// and how long a push's patience lets a wait pass.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
/// The attempt record,
/// the coordinator's Git and its error type.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::{
    PushAttempt,
    SingleFlightError,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::push_patience;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::strip_one_line_break;
/// The repository found from the files.
use crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::with_real_git;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::read_layout_after_success;
/// Owned OS strings for Git arguments.
use std::ffi::OsString;
/// The clock of the service's push,
/// which each step of this one is charged to.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::{
    PushStep,
    enter,
};
/// Keep planning in the checkout and long transfers in a stable directory when possible.
use super::where_a_service_transfer_starts::{verified_transfer, verified_transfer_awaiting};
use super::which_settings_a_linked_lfs_upload_uses::{pin_upload, pin_upload_awaiting};
/// The directory the worktree's layout is read from.
use std::path::PathBuf;

/// Exit status of a push the wrapper refused before anything started.
const REFUSED_EXIT_CODE: i64 = 1;

/// What:
///  The read-only Git questions of the upload plan,
/// asked through the coordinator's own bounded queries.
///  `&'a PushGit` lends the coordinator's Git for as long as this value lives.
/// Why:
///   The plan asks through the `GitQuery` trait,
/// and the state a question needs (the real Git,
/// the directory,
/// the environment) is one borrowed value,
/// so a struct stands where a closure that captured it stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PushQuery implements GitQuery { constructor(readonly git: PushGit) {} ask(args: string[]): string {} }
/// ```
struct PushQuery<'a> {
    /// The coordinator's Git,
    /// whose queries are bounded.
    git: &'a PushGit,
}

impl GitQuery for PushQuery<'_> {
    fn ask(
        &mut self,
        query_arguments: &[&str],
    ) -> Result<String, String> {
        let owned: Vec<OsString> = query_arguments.iter().map(OsString::from).collect();
        let output = match run_query(self.git, owned.as_slice()) {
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
///  The same read-only Git questions,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The landing round's push plans its upload as a task,
/// and the synchronous `PushQuery` enters the runtime for each question and is refused from there.
/// The questions and the reading of their answers are the synchronous struct's,
/// so the two plan from the same configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PushQueryAwaiting implements GitQueryAwaiting { constructor(readonly git: PushGit) {} async ask(args: string[]): string {} }
/// ```
struct PushQueryAwaiting<'a> {
    /// The coordinator's Git,
    /// whose queries are bounded.
    git: &'a PushGit,
}

impl GitQueryAwaiting for PushQueryAwaiting<'_> {
    fn ask<'a>(
        &'a mut self,
        query_arguments: &'a [&'a str],
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, String>> + Send + 'a>>
    {
        return Box::pin(async move {
            let owned: Vec<OsString> = query_arguments.iter().map(OsString::from).collect();
            let output = match run_query_awaiting(self.git, owned.as_slice()).await {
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
        });
    }
}

/// What:
///  Run `git <arguments>` (a `push`) as a bounded child,
/// after the upload when the repository has LFS keys.
/// Why:
///   `arguments[0]` is `push`;
/// what follows is its option region,
/// which the pre-check and the plan read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runLfsAwarePush(git: PushGit, args: string[]): Promise<PushAttempt>;
/// ```
pub fn run_push(
    git: &PushGit,
    arguments: &[OsString],
) -> Result<PushAttempt, SingleFlightError> {
    let region: &[OsString] = arguments.get(1..).unwrap_or_default();
    let layout = read_layout_after_success(
        git.cwd.as_path(),
        with_real_git(git.environment.as_slice(), git.real_git.as_path()).as_slice(),
    );
    let outside_tree = verified_transfer(git, layout.as_ref(), arguments);
    if git.lfs {
        if let Some(refusal) =
            lfs_refusal(&[], region, git.environment.as_slice(), git.cwd.as_path())
        {
            return Ok(PushAttempt {
                exit_code: REFUSED_EXIT_CODE,
                signal: None,
                output: strip_one_line_break(refusal.as_str()).to_owned(),
            });
        }
        let mut query: PushQuery<'_> = PushQuery {
            git,
        };
        let read: Result<Settings, PlanError> = read_settings(&mut query);
        let planned: Result<Option<UploadPlan>, PlanError> = match read {
            Ok(settings) => plan_upload(
                &[],
                region,
                git.environment.as_slice(),
                git.cwd.as_path(),
                settings.as_slice(),
                None,
                &mut query,
            ),
            Err(error) => Err(error),
        };
        match planned {
            Ok(Some(plan)) => {
                let commits = crate::uploading_large_files::reading_what_a_push_would_upload::exact_large_files_a_push_introduces::new_commits_named_by_git(&plan, &mut query);
                if let Some(narrowed) =
                    narrow_plan_with_commits(plan, layout.as_ref(), commits.as_deref())
                {
                    let fixed = pin_upload(git, outside_tree.as_ref(), layout.as_ref());
                    let transfer = match &fixed {
                        Some(checkout) => &checkout.git,
                        None => git,
                    };
                    if let Some(failed) = run_upload_bounded(transfer, &narrowed)? {
                        return Ok(failed);
                    }
                }
            }
            Ok(None) => {}
            Err(error) => {
                return Ok(PushAttempt {
                    exit_code: REFUSED_EXIT_CODE,
                    signal: None,
                    output: strip_one_line_break(plan_failed_message(error.0.as_str()).as_str())
                        .to_owned(),
                });
            }
        }
    }
    // No low-speed abort of the wrapper's own is added to a push (`bounded_push.rs`): it waits while
    //  its connection is open. A limit and time the person set in the environment or in `http.lowSpeedLimit` and
    //  `http.lowSpeedTime` still reach Git (`http.c`, lines 453 to 460 and 1477 to 1478) and still apply.
    let command = git_command(outside_tree.as_ref().unwrap_or(git), arguments);
    return run_bounded_push(
        command,
        push_patience(git.environment.as_slice()),
        STOP_GRACE,
        git.environment.as_slice(),
    );
}

/// What:
///  The same push,
/// awaited by a caller that is itself a task of the runtime.
/// Why:
///   The landing round's push runs as a task,
/// and every Git question of the upload plan and the wait for the push itself enter the
///  runtime on the synchronous face and are refused from there.
/// The pre-check,
/// the plan and what a plan that cannot be worked out says are the synchronous face's,
/// so the two cannot upload different objects.
/// A plan that cannot be narrowed is still pushed by `git-lfs` and Git,
/// as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failed = plan && await uploadBoundedAwaiting(plan); if (failed) return failed; return await runBoundedPushAwaiting(gitCommand(git, args));
/// ```
pub async fn run_push_awaiting(
    git: &PushGit,
    arguments: &[OsString],
) -> Result<PushAttempt, SingleFlightError> {
    // Every way out of the push, a refusal or an error included, is followed by what comes after it.
    let attempt: Result<PushAttempt, SingleFlightError> =
        upload_and_push_awaiting(git, arguments).await;
    enter(PushStep::AfterPush);
    return attempt;
}

/// What:
///  The steps of `run_push_awaiting`,
/// each told to the push's clock as it begins.
/// Why:
///   A body of its own has many ways out,
/// and its caller marks the end of all of them in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function uploadAndPush(git: PushGit, args: string[]): Promise<PushAttempt>;
/// ```
async fn upload_and_push_awaiting(
    git: &PushGit,
    arguments: &[OsString],
) -> Result<PushAttempt, SingleFlightError> {
    enter(PushStep::TransferQuestions);
    let region: &[OsString] = arguments.get(1..).unwrap_or_default();
    let directory: PathBuf = git.cwd.clone();
    let config = with_real_git(git.environment.as_slice(), git.real_git.as_path());
    let layout = run_blocking_job_within_the_budget(move || {
        return read_layout_after_success(directory.as_path(), config.as_slice());
    })
    .await
    .map_err(refused_job)?;
    let outside_tree = verified_transfer_awaiting(git, layout.as_ref(), arguments).await;
    if git.lfs {
        enter(PushStep::LargeFileQuestions);
        // The pre-check looks `git-lfs` up on the caller's `PATH`, which asks the filesystem, so it is a job of the
        //  blocking pool and never the task that other work of the round shares.
        let looked_up: PushGit = git.clone();
        let region_owned: Vec<OsString> = region.to_vec();
        let refusal: Option<String> = run_blocking_job_within_the_budget(move || {
            return lfs_refusal(
                &[],
                region_owned.as_slice(),
                looked_up.environment.as_slice(),
                looked_up.cwd.as_path(),
            );
        })
        .await
        .map_err(refused_job)?;
        if let Some(refused) = refusal {
            return Ok(PushAttempt {
                exit_code: REFUSED_EXIT_CODE,
                signal: None,
                output: strip_one_line_break(refused.as_str()).to_owned(),
            });
        }
        let mut query: PushQueryAwaiting<'_> = PushQueryAwaiting {
            git,
        };
        let read: Result<Settings, PlanError> = read_settings_awaiting(&mut query).await;
        let planned: Result<Option<UploadPlan>, PlanError> = match read {
            Ok(settings) => {
                plan_upload_awaiting(
                    &[],
                    region,
                    git.environment.as_slice(),
                    git.cwd.as_path(),
                    settings.as_slice(),
                    None,
                    &mut query,
                )
                .await
            }
            Err(error) => Err(error),
        };
        match planned {
            Ok(Some(plan)) => {
                // The plan came from Git queries that exited with status 0, so Git had its say about the values it consults;
                //  the files are read again, and a plan that cannot be narrowed is still pushed by `git-lfs` and Git.
                // The reading of the worktree's layout asks the filesystem, so it is a job of the blocking pool and never
                //  the task that other work of the round shares.
                enter(PushStep::PointerScan);
                let commits = crate::uploading_large_files::reading_what_a_push_would_upload::exact_large_files_a_push_introduces::new_commits_named_by_git_awaiting(&plan, &mut query).await;
                let scan_plan: UploadPlan = plan;
                let scan_layout: Option<crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout> = layout.clone();
                let scan_commits: Option<Vec<String>> = commits;
                // The scan has no end of its own and reads the object store, so it is a job of the blocking pool and
                //  never the task that other work of the round shares.
                let narrowed_plan = run_blocking_job_within_the_budget(move || {
                    return crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::around_blocking_job(|| {
                        return narrow_plan_with_commits(
                            scan_plan,
                            scan_layout.as_ref(),
                            scan_commits.as_deref(),
                        );
                    });
                })
                .await
                .map_err(refused_job)?;
                if let Some(narrowed) = narrowed_plan {
                    enter(PushStep::LargeFileUpload);
                    let fixed =
                        pin_upload_awaiting(git, outside_tree.as_ref(), layout.as_ref()).await;
                    let transfer = match &fixed {
                        Some(checkout) => &checkout.git,
                        None => git,
                    };
                    if let Some(failed) = run_upload_bounded_awaiting(transfer, &narrowed).await? {
                        return Ok(failed);
                    }
                }
            }
            Ok(None) => {}
            Err(error) => {
                return Ok(PushAttempt {
                    exit_code: REFUSED_EXIT_CODE,
                    signal: None,
                    output: strip_one_line_break(plan_failed_message(error.0.as_str()).as_str())
                        .to_owned(),
                });
            }
        }
    }
    // No low-speed abort of the wrapper's own is added to a push (`bounded_push.rs`): it waits while
    //  its connection is open. A limit and time the person set in the environment or in `http.lowSpeedLimit` and
    //  `http.lowSpeedTime` still reach Git (`http.c`, lines 453 to 460 and 1477 to 1478) and still apply.
    enter(PushStep::GitPush);
    let command = git_command(outside_tree.as_ref().unwrap_or(git), arguments);
    return run_bounded_push_awaiting(
        command,
        push_patience(git.environment.as_slice()),
        STOP_GRACE,
        git.environment.as_slice(),
    )
    .await;
}
