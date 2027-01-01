//! What:
//!  The one per-user link a commit service unit's `ExecStart=` names,
//!  pointed at the program of the release that is running.
//! Why:
//!  The unit's text names that link and never a release
//!  (`service_instance.rs`'s `PROGRAM_LINK`,
//!  `doc/planning/git-wrapper-reload-remedy.md`
//!  and the option there that names a stable program link in the shared template),
//!  so an upgrade and a downgrade write no text a manager read,
//!  and the manager starts the release the link names at that moment.
//!  Provisioning pointed the link on every start,
//!  and the layer that did is deleted with the unit writer
//!  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
//!  `:134` to `:143`),
//!  so since that cut nothing has pointed it:
//!  a toolchain update that replaces a release leaves the link naming the folder it deleted,
//!  the manager cannot exec a unit an earlier release left,
//!  and the first commit that needs the service there was refused
//!  (`doc/troubleshooting/git-wrapper-leftover-commit-service-unit-names-a-dangling-program-link.md`).
//!  A commit never fails,
//!  and that is not a rule about running it again,
//!  so the link is pointed before the first connection that asks a manager to start such a unit.
//!  Only a link that leads nowhere is written:
//!  a link naming a program is a release that is there,
//!  and taking the link from a release another command is running would gain nothing,
//!  so a start on a machine whose link already leads to a program writes nothing at all.
//!  A machine that has no link at all gets one,
//!  which is the contract every unit text was written against
//!  and one symbolic link in the runtime directory that goes at logout.
//!  A link that cannot be pointed is one line of warning and never a failed commit:
//!  the start goes on,
//!  and the commit is served the way it was before this file existed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! pointItAtThisRelease(server); // the link is server.runtimeDir's program link, pointed at server.program
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::program_link;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_start_what_a_start_needs::ServerToStart;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A tag every diagnostic of this file carries.
/// Why:
///  a person who reads the one line this file writes can find the code that wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAG = 'serviceProgramLink';
/// ```
const TAG: &str = "serviceProgramLink";

/// What:
///  Point the program link of the worktree a start was handed at that start's own program,
///  before the first connection asks a manager to start such a unit.
/// Why:
///  It is the one call the start makes and the whole of what a reader needs at that line,
///  so it names the two facts it reads from the start instead of the start naming them,
///  and a control that builds a start's facts exercises the call the release makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointItAtThisRelease(server: ServerToStart): void { pointTheProgramLinkAt(server.runtimeDir, server.program); }
/// ```
pub(crate) fn point_it_at_this_release(server: &ServerToStart) {
    // What: The link of the runtime directory this start was handed, pointed at the program this start runs.
    // Why:  the answer is this call's own record of what it wrote, and the start asks for nothing back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pointed: string | undefined = pointTheProgramLinkAt(server.runtimeDir, server.program);
    // ```
    // A link this call could not point is already one line of the log, and the start goes on either way.
    let _pointed: Option<PathBuf> =
        point_the_program_link_at(server.runtime_dir.as_path(), server.program.as_path());
}

/// What:
///  Point the program link of `runtime_dir` at `program`,
///  unless it already leads to a program,
///  and answer the link it wrote or nothing.
/// Why:
///  A unit an earlier release left starts `program` again once the link leads to it,
///  which is what makes a commit land on its first attempt after a toolchain update,
///  and a link that already leads to a program is a release that is there.
///  The caller reads the path it wrote for its own record;
///  a link it could not point is a warning and never a refusal,
///  because the commit this call precedes is still worth making.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointTheProgramLinkAt(runtimeDir: string, program: string): string | undefined { const link = programLink(runtimeDir); if (leadsToAProgram(link)) return undefined; try { pointIt(link, program); return link; } catch (e) { warn(TAG, `${link} cannot be pointed at ${program}: ${e}`); return undefined; } }
/// ```
pub(crate) fn point_the_program_link_at(
    runtime_dir: &Path,
    program: &Path,
) -> Option<PathBuf> {
    let link: PathBuf = program_link(runtime_dir);
    // What: `leads_to_a_program` answers whether this link is a release that is there, and the call returns nothing when it is.
    // Why:  writing a link that already leads to a program moves it away from another release for no gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (leadsToAProgram(link)) return undefined;
    // ```
    if leads_to_a_program(link.as_path()) {
        return None;
    }
    // What: The link is replaced whole by a new one, and a refusal is one line of the log.
    // Why:  a runtime directory this account may not write keeps every commit from being served by a unit,
    //       and a person who reads the line learns which link and which program it is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { pointIt(link, program); } catch (refused) { warn(TAG, `${link} cannot be pointed at ${program}: ${refused}`); return undefined; }
    // ```
    return match point_it(link.as_path(), program) {
        Ok(()) => Some(link),
        Err(refused) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
                TAG,
                format!(
                    "the program link {} that a commit service unit's ExecStart= names cannot be pointed at this release's \
                     program {}: {refused}; a unit an earlier release left starts nothing until that link is gone or that \
                     directory is writable again",
                    link.display(),
                    program.display()
                )
                .as_str(),
            );
            None
        }
    };
}

/// What:
///  Whether this link leads to a program:
///  a symbolic link the kernel can follow to a file.
/// Why:
///  A link whose target an update deleted leads nowhere and is the state this file mends,
///  and a link to a directory or to nothing at all is no program a manager can start.
///  `std::fs::metadata` follows the link,
///  which is what tells a link that leads nowhere from one that leads somewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadsToAProgram(link: string): boolean { try { return statSync(link).isFile(); } catch { return false; } }
/// ```
fn leads_to_a_program(link: &Path) -> bool {
    return matches!(std::fs::metadata(link), Ok(metadata) if metadata.is_file());
}

/// What:
///  Replace the link at `link` with one to `program`,
///  in two steps that leave a whole link at every moment.
/// Why:
///  The link is made whole under a name of its own and renamed onto the link,
///  so a manager that reads it between the two steps reads the old link or the new one and never a missing file:
///  a file removed and made again is a name the manager fails to exec.
///  The temporary name carries this process's number,
///  so two commands that point the link at once never share it,
///  and the rename that ends this call is the one step that replaces the link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointIt(link: string, program: string): void { const beside = `${dirname(link)}/.${basename(link)}.${process.pid}`; symlinkSync(program, beside); try { renameSync(beside, link); } catch (e) { unlinkSync(beside); throw e; } }
/// ```
fn point_it(
    link: &Path,
    program: &Path,
) -> std::io::Result<()> {
    let beside: PathBuf = link.with_file_name(format!(
        ".{}.{}",
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::PROGRAM_LINK,
        std::process::id()
    ));
    std::os::unix::fs::symlink(program, beside.as_path())?;
    return match std::fs::rename(beside.as_path(), link) {
        Ok(()) => Ok(()),
        Err(refused) => {
            // What: The link this call made under its own name is removed, and the rename's refusal is the answer.
            // Why:  a temporary link left behind is a file of this program's in the person's runtime directory forever.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // unlinkSync(beside); throw refused;
            // ```
            let _removed: std::io::Result<()> = std::fs::remove_file(beside.as_path());
            Err(refused)
        }
    };
}

/// Controls of the link stay out of the release executable.
#[cfg(test)]
#[path = "the_program_link_a_service_unit_runs_tests.rs"]
mod tests;
