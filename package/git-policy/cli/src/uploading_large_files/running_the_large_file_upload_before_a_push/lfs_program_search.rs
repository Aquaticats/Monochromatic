//! What:
//!  The folders a push's children find their programs in,
//! where that list came from,
//! and the refusal that names both
//!  when `git-lfs` is not in it.
//! Why:
//!   A push typed in a shell searches that shell's `PATH`,
//! and a push the commit service runs searches the service's own,
//!  which the manager fixed at the service's start;
//! a refusal that names only `PATH` leaves the person unable to tell
//!  which list was searched or how to change it.
//! The list and the refusal sit beside `lfs_pre_push` because both files together are more than the
//! package's length limit allows one file (`rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const search = ProgramSearch.of(environment); const refusal = missingProgramMessage(search);
//! ```

/// The program the upload runs,
/// named in the refusal.
use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push::LFS_PROGRAM;
/// The bounded query a stopped upload starts to read the program's version.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query::{
    query_window,
    run_bounded_query,
    run_bounded_query_awaiting,
};
/// The grace a stopped child gets.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
/// Owned operating-system text for the arguments.
use std::ffi::OsString;
/// A borrowed filesystem path.
use std::path::Path;
/// A program and its arguments.
use std::process::Command;

/// The variable the commit service marks the environment of a push it runs with,
/// so the refusal says whose list was searched.
/// The mark is written by the service and read here as present or absent;
/// where the service sets it,
/// the value it writes is `1` and nothing reads that value.
pub(crate) const PUSH_FROM_SERVICE: &str = "MONOCHROMATIC_PUSH_RUNS_IN_THE_COMMIT_SERVICE";

/// The variable the commit service adds to a push it runs with the list the command that asked for it gave,
/// so the refusal names that command's list rather than the service's.
/// The mark is written by the service and read here as present or absent;
/// where the service sets it,
/// the value it writes is `1` and nothing reads that value.
pub(crate) const PUSH_FROM_THE_REQUEST: &str =
    crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::FROM_THE_REQUEST;

/// What:
///  The folders a push's children find their programs in,
///  and where that list came from.
/// Why:
///   A push typed in a shell searches that shell's `PATH`,
/// and a push the commit service runs searches the service's own,
/// which the user manager fixed at the service's start and which no command of the person reaches.
/// A refusal that names only `PATH` leaves the person unable to tell which list was searched or how to change it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProgramSearch {
    /// The `PATH` the push's children receive.
    pub path: OsString,
    /// Where that list came from.
    pub source: ProgramSearchSource,
}

/// What:
///  Where a push's program search list came from.
/// Why:
///   The refusal says it,
/// so a person learns whether their own shell was searched or the service's list,
/// and which one to change.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProgramSearchSource {
    /// The environment of the command that is pushing.
    ThisCommand,
    /// The list the command that asked for the push gave,
    /// carried in the memory of the service that runs it.
    TheCommandThatAsked,
    /// The commit service's own environment,
    /// because it runs the push of a commit and no list came with the request.
    ServiceEnvironment,
}

impl ProgramSearch {
    /// What:
    ///  The list the given environment holds,
    ///  and where it came from,
    /// read from the marker the commit service puts on a push it runs.
    /// Why:
    ///   Only the service composes a push environment,
    /// so it marks it,
    /// and every other push searches the environment of its own command.
    /// The refusal then names the list it really searched,
    /// never one of another push.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const source = env[PUSH_FROM_THE_REQUEST] ? { kind: 'theCommandThatAsked' } : env[PUSH_FROM_SERVICE] ? { kind: 'serviceEnvironment' } : { kind: 'thisCommand' };
    /// ```
    pub fn of(environment: &[(OsString, OsString)]) -> ProgramSearch {
        let from_the_request: Option<OsString> =
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(
                environment,
                PUSH_FROM_THE_REQUEST,
            );
        let from_the_service: Option<OsString> =
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(environment, PUSH_FROM_SERVICE);
        let source: ProgramSearchSource = match (from_the_request, from_the_service) {
            (Some(_), _) => ProgramSearchSource::TheCommandThatAsked,
            (None, Some(_)) => ProgramSearchSource::ServiceEnvironment,
            (None, None) => ProgramSearchSource::ThisCommand,
        };
        let path: OsString =
            crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value(environment, "PATH")
                .unwrap_or_default();
        return ProgramSearch {
            path,
            source,
        };
    }

    /// What:
    ///  The folders the list names,
    ///  as one line,
    ///  an empty entry standing for the current directory as `PATH` reads it.
    /// Why:
    ///   The refusal must name what was searched,
    /// and `PATH` itself is not a list of folders a person can read at a glance.
    fn folders(&self) -> String {
        let mut names: Vec<String> = Vec::new();
        for folder in std::env::split_paths(self.path.as_os_str()) {
            let shown: String = if folder.as_os_str().is_empty() {
                String::from(".")
            } else {
                folder.display().to_string()
            };
            names.push(shown);
        }
        return if names.is_empty() {
            String::from("none (the list is empty)")
        } else {
            names.join(", ")
        };
    }

    /// What:
    ///  Where the searched list came from,
    ///  in words that say what the person could change.
    /// Why:
    ///   The list is the whole question:
    /// a push that fails on the service's list would succeed on the shell's.
    fn origin(&self) -> String {
        return match &self.source {
            ProgramSearchSource::ThisCommand => {
                String::from("The list is this command's own `PATH`")
            }
            ProgramSearchSource::TheCommandThatAsked => String::from(
                "The list is the `PATH` of the shell that asked for this push, which travelled with the request to the commit service that runs it",
            ),
            ProgramSearchSource::ServiceEnvironment => format!(
                "No list of the shell that made the commit came with this push, so it searched the commit service's own `PATH`, which the manager that started the service fixed, and that `PATH` is not the one the shell that made the commit searches; that shell may hold `{LFS_PROGRAM}` anyway"
            ),
        };
    }

    /// What:
    ///  Where the person can put the program so the same push finds it,
    ///  with the push that follows it.
    /// Why:
    ///  A remedy that names a list the person cannot change sends them nowhere,
    /// and a remedy that promises an effect the named command does not have sends them round a circle.
    /// A push typed in that shell runs the upload in that shell's environment,
    /// and the commit service runs no part of that shell.
    fn remedy(&self) -> String {
        return match &self.source {
            ProgramSearchSource::ThisCommand => {
                String::from("on this command's `PATH` and push again")
            }
            // Making the commit again is what brings that shell's list to the service, so it is the remedy that fits this list.
            ProgramSearchSource::TheCommandThatAsked => {
                String::from("on the `PATH` of the shell that commits, then make the commit again")
            }
            ProgramSearchSource::ServiceEnvironment => String::from(
                "on the `PATH` of a shell and push by hand once from that shell (`git push`), which searches that shell's own `PATH`",
            ),
        };
    }
}

/// What:
///  The version `git-lfs` reports for `version`,
///  read with the push's quiet window and grace,
///  or nothing when it printed none or could not start.
/// Why:
///  A stopped upload names the version that was stopped,
///  and only the stop path starts this extra query,
///  so a working push never pays for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await runBoundedQuery([program, 'version'], queryWindow(env)); return versionInOutput(answer)
/// ```
pub(crate) fn git_lfs_version(
    program: &Path,
    directory: &Path,
    environment: &[(OsString, OsString)],
) -> Option<String> {
    let mut command: Command = Command::new(program);
    command.current_dir(directory).arg("version");
    let output = match run_bounded_query(
        command,
        "version",
        query_window(environment),
        STOP_GRACE,
        environment,
    ) {
        Ok(answer) => answer,
        Err(_) => return None,
    };
    return version_in_output(output.code, output.stdout.as_slice());
}

/// What:
///  The same version query when the caller is itself a task of the runtime.
/// Why:
///  The auto-push's awaiting face runs the upload as a task,
///  and the synchronous query would be refused from inside the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await runBoundedQueryAwaiting([program, 'version'], queryWindow(env)); return versionInOutput(answer)
/// ```
pub(crate) async fn git_lfs_version_awaiting(
    program: &Path,
    directory: &Path,
    environment: &[(OsString, OsString)],
) -> Option<String> {
    let mut command: Command = Command::new(program);
    command.current_dir(directory).arg("version");
    let output = match run_bounded_query_awaiting(
        command,
        "version",
        query_window(environment),
        STOP_GRACE,
        environment,
    )
    .await
    {
        Ok(answer) => answer,
        Err(_) => return None,
    };
    return version_in_output(output.code, output.stdout.as_slice());
}

/// Whether a character belongs to a version number such as `3.8.1`.
fn belongs_to_a_version_number(character: char) -> bool {
    return character.is_ascii_digit() || character == '.';
}

/// What:
///  The version in a successful `git-lfs version` answer.
/// Why:
///  `git-lfs` prints its version in `git-lfs/<version> (...)`,
///  and a program that failed or printed none gives no version to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = stdout.split('\n').map((l) => l.trim()).find((l) => l.startsWith('git-lfs/')); return line?.slice(8).split(' ')[0];
/// ```
fn version_in_output(
    code: Option<i32>,
    stdout: &[u8],
) -> Option<String> {
    if code != Some(0) {
        return None;
    }
    let text: String = String::from_utf8_lossy(stdout).into_owned();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("git-lfs/") else {
            continue;
        };
        let version: &str = rest.split_whitespace().next().unwrap_or_default();
        if !version.is_empty() && version.chars().all(belongs_to_a_version_number) {
            return Some(version.to_owned());
        }
    }
    return None;
}

/// What:
///  The words of the refusal that say the program was not found,
///  which the service's failure record reads,
///  so a program that was found and would not start is not read as a missing one.
/// Why:
///   The record a retried push leaves adds its own promise to a refusal it knows,
///  and a promise about a missing program must not be printed over a program that is there.
/// The message below writes these words,
/// so the reading and the refusal cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LFS_PROGRAM_NOT_FOUND = 'was not found in the folders this push searches';
/// ```
pub(crate) const LFS_PROGRAM_NOT_FOUND: &str = "was not found in the folders this push searches";

/// What:
///  The refusal printed when `git-lfs` is not in the folders the push searches.
/// Why:
///   Without the program the objects cannot be uploaded,
/// and pushing anyway would publish pointers the server cannot serve;
/// the refusal names the program,
/// the folders that were searched and where that list came from,
/// and every valid way forward,
/// including leaving LFS if the repository does not need it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: this push was stopped before it sent anything: ... not found in ${search.folders()}; ${search.origin()} ...`
/// ```
pub fn missing_program_message(search: &ProgramSearch) -> String {
    return format!(
        "monochromatic-git-policy-cli: this push was stopped before it sent anything. The Git configuration of this repository has Git LFS \
         keys (`filter.lfs.*` or `lfs.*`), so the wrapper runs `{LFS_PROGRAM} push` to upload the large \
         files the pushed commits point to before it publishes the pointer files, but `{LFS_PROGRAM}` {LFS_PROGRAM_NOT_FOUND}: \
         {folders}. {origin}. Pushing without that upload would publish pointers whose content the LFS server does \
         not have. Ways forward: put the folder that holds `{LFS_PROGRAM}` {remedy}; or install Git LFS so that a folder the list \
         names holds it; or, if this \
         repository does not use Git LFS, remove its configuration (`git lfs uninstall`, or delete the `filter.lfs.*` \
         and `lfs.*` keys); or accept pointers without objects for this push with `git push --no-verify` and upload \
         the objects later with `git lfs push --all <remote>` once Git LFS is installed.\n",
        folders = search.folders(),
        origin = search.origin(),
        remedy = search.remedy(),
    );
}
