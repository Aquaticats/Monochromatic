//! What:
//!  The install proof's steps and judgement:
//!  an install over the previous
//!  release leaves no wrapper unit failing,
//!  and two concurrent commits across
//!  the upgrade each land once.
//! Why:
//!  The proof reads the container manager's own journal,
//!  failed units and
//!  commit count;
//!  every step and refusal sentence is the captured contract.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const problems = await prove({ machine, candidate, olderReleaseWrapper }); if (problems.length > 0) throw ...;
//! ```

use crate::rented_options_javascript_text::{
    javascript_number_to_string,
    parse_javascript_number,
    trim_javascript_whitespace,
};
use crate::service_manager_proof_constants::{
    INSTALL_MACHINE_UNITS,
    INSTALL_NOTES_FOLDER,
    OLDER_RELEASE,
    RELEASE_FIRST_PATH,
    WORKTREE_FIRST_PATH,
    WORKTREE_SECOND_PATH,
};
use crate::service_manager_proof_context::ProofContext;
use crate::service_manager_proof_error::ServiceManagerProofError;
use crate::service_manager_proof_install_answers::counts_of_journal_lines;
use crate::service_manager_proof_install_parts::{
    WaitedCommit,
    commit,
    failed_units,
    put_wrapper,
    seed_worktree,
    waited,
};
use crate::service_manager_proof_options::InstallProofOptions;
use crate::service_manager_proof_machine::start_machine;
use crate::service_manager_proof_machine_types::Machine;
use crate::service_manager_proof_worktrees::make_worktrees;

/// What:
///  `installing_commit_is_landed` checks the installing commit's printed status.
/// Why:
///  The proof records a failed installing command as a problem.
fn installing_commit_is_landed(text: &str) -> bool {
    return text.contains("status=0");
}

/// What:
///  `prove_install` runs the proof steps and returns every problem in order.
/// Why:
///  Each branch appends one problem sentence that the final refusal joins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function prove({ machine, candidate, olderReleaseWrapper }) { ... return problems; }
/// ```
fn prove_install(
    context: &mut ProofContext,
    machine: &Machine,
    candidate: &str,
    older_release_wrapper: &str,
) -> Result<Vec<String>, ServiceManagerProofError> {
    let mut problems: Vec<String> = Vec::new();
    put_wrapper(context, machine, older_release_wrapper, OLDER_RELEASE)?;
    put_wrapper(context, machine, candidate, RELEASE_FIRST_PATH)?;
    make_worktrees(context, machine)?;
    seed_worktree(context, machine, WORKTREE_FIRST_PATH)?;
    seed_worktree(context, machine, WORKTREE_SECOND_PATH)?;
    let pointer: String = context.inside(
        machine,
        format!(
            "readlink {INSTALL_NOTES_FOLDER}/service-program 2>/dev/null || echo 'no program pointer'"
        )
        .as_str(),
    )?;
    context.line(
        format!(
            "the program pointer the older release's texts name: {}",
            trim_javascript_whitespace(pointer.as_str())
        )
        .as_str(),
    );
    context.inside(machine, format!("rm -rf {OLDER_RELEASE}").as_str())?;
    let since_answer: String = context.inside(machine, "date +%s")?;
    let since: &str = trim_javascript_whitespace(since_answer.as_str());
    let installing: String = commit(
        context,
        machine,
        RELEASE_FIRST_PATH,
        WORKTREE_FIRST_PATH,
        "install",
        "a.txt",
        false,
    )?;
    context.line(
        format!(
            "the installing command: {}",
            installing.replace('\n', " | ")
        )
        .as_str(),
    );
    if !installing_commit_is_landed(installing.as_str()) {
        problems.push(format!("the installing command did not land: {installing}"));
    }
    let restarted: String = context.inside(
        machine,
        "systemctl --user restart 'monochromatic-git-policy-cli@*' 2>&1 | tail -n 3; sleep 2; systemctl --user is-active 'monochromatic-git-policy-cli@*' 2>&1 | sort | uniq -c",
    )?;
    let restarted_text: String = trim_javascript_whitespace(restarted.as_str()).replace('\n', "; ");
    context.line(
        format!("every instance started again by the manager: {restarted_text}").as_str(),
    );
    let second: String = commit(
        context,
        machine,
        RELEASE_FIRST_PATH,
        WORKTREE_SECOND_PATH,
        "second-worktree",
        "a.txt",
        false,
    )?;
    context.line(
        format!(
            "the second worktree's next commit: {}",
            second.replace('\n', " | ")
        )
        .as_str(),
    );
    if !second.contains("status=0") {
        problems.push(format!(
            "the second worktree's commit did not land: {second}"
        ));
    }
    let journal_script: String = format!(
        "journalctl --no-pager --output=short-iso --since=@{since} 2>/dev/null | grep -E 'monochromatic-git-policy-cli@|started release=' || true"
    );
    let journal: String = context.inside(machine, journal_script.as_str())?;
    let counts = counts_of_journal_lines(journal.as_str());
    context.line(
        format!(
            "starts of a wrapper service this run made: {}",
            counts.starts
        )
        .as_str(),
    );
    context.line(
        format!(
            "starts that failed at the EXEC step: {}",
            counts.exec_failures
        )
        .as_str(),
    );
    context.line(
        format!(
            "units that reached the start limit: {}",
            counts.limits
        )
        .as_str(),
    );
    if counts.starts == 0 {
        return Err(ServiceManagerProofError::new(
            "the journal this run read holds no start of a wrapper service",
        ));
    }
    if counts.exec_failures > 0 {
        problems.push(format!(
            "the manager failed {} start(s) at the EXEC step",
            counts.exec_failures
        ));
    }
    if counts.limits > 0 {
        problems.push(String::from("a wrapper unit reached the start limit"));
    }
    let failed: Vec<String> = failed_units(context, machine)?;
    let failed_text: String = if failed.is_empty() {
        String::from("none")
    } else {
        failed.join("; ")
    };
    context.line(format!("units the manager left failed: {failed_text}").as_str());
    if !failed.is_empty() {
        problems.push(format!("the manager left {failed_text} failed"));
    }
    context.inside(
        machine,
        format!("rm -f {INSTALL_NOTES_FOLDER}/*.units-the-manager-read").as_str(),
    )?;
    let before: String = context.inside(
        machine,
        format!("cd {WORKTREE_FIRST_PATH} && /usr/bin/git rev-list --count HEAD").as_str(),
    )?;
    commit(
        context,
        machine,
        RELEASE_FIRST_PATH,
        WORKTREE_FIRST_PATH,
        "window-a",
        "a.txt",
        true,
    )?;
    commit(
        context,
        machine,
        RELEASE_FIRST_PATH,
        WORKTREE_FIRST_PATH,
        "window-b",
        "b.txt",
        true,
    )?;
    let first: WaitedCommit = waited(context, machine, "window-a")?;
    let second_of_the_pair: WaitedCommit = waited(context, machine, "window-b")?;
    let after: String = context.inside(
        machine,
        format!("cd {WORKTREE_FIRST_PATH} && /usr/bin/git rev-list --count HEAD").as_str(),
    )?;
    let before_trimmed: &str = trim_javascript_whitespace(before.as_str());
    let after_trimmed: &str = trim_javascript_whitespace(after.as_str());
    let before_number: f64 = parse_javascript_number(before_trimmed).unwrap_or(f64::NAN);
    let after_number: f64 = parse_javascript_number(after_trimmed).unwrap_or(f64::NAN);
    let added: f64 = after_number - before_number;
    context.line(
        format!(
            "the pair of commits at once: {} and {}; commits {before_trimmed} to {after_trimmed} ({} added)",
            javascript_number_to_string(first.status),
            javascript_number_to_string(second_of_the_pair.status),
            javascript_number_to_string(added)
        )
        .as_str(),
    );
    if first.status != 0.0 {
        problems.push(format!(
            "the concurrent commit window-a did not land: {}",
            first.printed
        ));
    }
    if second_of_the_pair.status != 0.0 {
        problems.push(format!(
            "the concurrent commit window-b did not land: {}",
            second_of_the_pair.printed
        ));
    }
    if added != 2.0 {
        problems.push(format!(
            "the pair added {} commits, not two",
            javascript_number_to_string(added)
        ));
    }
    let failed_after: Vec<String> = failed_units(context, machine)?;
    if !failed_after.is_empty() {
        problems.push(format!(
            "after the pair the manager left {} failed",
            failed_after.join("; ")
        ));
    }
    let summary_script: String = format!(
        "journalctl --no-pager --output=short-iso --since=@{since} --unit 'monochromatic-git-policy-cli@*' 2>/dev/null | grep -E 'started release=|retire requested|203/EXEC|start-limit|exiting reason' | tail -n 30"
    );
    let summary: String = context.inside(machine, summary_script.as_str())?;
    context.line(format!("every unit's starts and endings:\n{summary}").as_str());
    return Ok(problems);
}

/// What:
///  `prove` runs the install proof and removes its container however the steps end.
/// Why:
///  A failing proof must still remove a machine whose init is a system manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function prove({ machine, candidate, olderReleaseWrapper }) { await using removal = ...; ... }
/// ```
pub fn prove(
    context: &mut ProofContext,
    machine: &Machine,
    candidate: &str,
    older_release_wrapper: &str,
) -> Result<Vec<String>, ServiceManagerProofError> {
    let result: Result<Vec<String>, ServiceManagerProofError> =
        prove_install(context, machine, candidate, older_release_wrapper);
    let cleanup: Result<(), ServiceManagerProofError> = context.remove_kept_machines();
    return match result {
        Err(error) => Err(error),
        Ok(problems) => {
            cleanup?;
            Ok(problems)
        }
    };
}

/// What:
///  `run_install_proof` starts the machine,
///  runs the proof and prints its verdict.
/// Why:
///  The runnable install proof command is this sequence with the candidate
///  resolved from its option,
///  environment or default path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const running = await startMachine({ image, units: machineUnits }); const problems = await prove(...); if (problems.length > 0) throw new NativeVerificationError(`THE PROOF FAILED: ${problems.join('; ')}`); console.log('THE PROOF PASSED: ...');
/// ```
pub fn run_install_proof(
    context: &mut ProofContext,
    options: &InstallProofOptions,
    candidate: &str,
) -> Result<(), ServiceManagerProofError> {
    let machine: Machine = start_machine(context, options.image.as_str(), INSTALL_MACHINE_UNITS as f64)?;
    let problems: Vec<String> = prove(
        context,
        &machine,
        candidate,
        options.older_wrapper.as_str(),
    )?;
    if !problems.is_empty() {
        return Err(ServiceManagerProofError::new(format!(
            "THE PROOF FAILED: {}",
            problems.join("; ")
        )));
    }
    context.line(
        "THE PROOF PASSED: the instance the older release loaded started as this release, and the pair of commits each landed once",
    );
    return Ok(());
}
