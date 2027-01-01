//! What:
//!  The `real-home` policy:
//!  a command whose `HOME` is another folder than the account's is refused
//!  when the account's home has served its repository,
//!  and a `HOME` whose own state has served the repository is never refused.
//! Why:
//!  A test or any other program that starts with an empty home makes the wrapper start a commit service
//!  for the real repository in that throwaway home (issue 7386).
//!  The service outlives the test,
//!  keeps its journal,
//!  its socket and the tools it installs there,
//!  and a later command waits on it.
//!  The wrapper refuses to serve such a repository from another home,
//!  names `HOME`,
//!  its value and the account's home,
//!  and gives both ways out:
//!  a repository of the test's own,
//!  or the real Git by its path.
//!  `--no-enforce-real-home` lets one command through.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! checkRealHome(facts, environment, notices);
//! ```

/// Import the question every check asks about the repository.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Import what one check answers.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
/// Import the answer "nothing found".
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::clean;
/// Import the answer "one finding about the command".
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::rejected;
/// Import the home of this account from the password database.
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::passwd_home_of;
/// Import the instance name of a worktree and its own and shared Git directories.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    common_directory,
    git_directory,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
/// Import the program's own names on disk.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
/// Import the journal folder of one instance.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::journal_of;
/// Import the socket of one instance.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path;
/// Import the note of one instance's worktree and the fallback folder under the home.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::note_path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::FALLBACK_FOLDER;
/// Import the reader of one variable of a command's environment.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
/// Import the one read of a test-only switch.
use crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches;
/// Import the spelling that lets one command through.
use crate::understanding_the_git_command_you_typed::spellings_that_switch_the_wrapper_off::escape_hatch_spellings::REAL_HOME_ESCAPE_HATCH;
/// Import raw text of the operating system and paths.
use std::ffi::{
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// The finding code of a command refused for serving this repository from another home.
pub(crate) const REAL_HOME_CODE: &str = "other-home";

/// The test-only switch that names the account home a control wants instead of the password database's.
/// Why:
///  A control cannot change the password database of the host its tests run on.
pub(crate) const ACCOUNT_HOME_SWITCH: &str = "CLI_GIT_TEST_ONLY_SESSION_ACCOUNT_HOME";

/// What:
///  Whether two paths name the same folder,
///  comparing the text first and the resolved folders when the texts differ.
/// Why:
///  A home reached through a link (`/home` for `/var/home`) is the same home,
///  and refusing it would refuse the account's own session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sameFolder = (a: string, b: string) => a === b || (realpathSync(a) === realpathSync(b));
/// ```
fn same_folder(
    a: &Path,
    b: &Path,
) -> bool {
    if a == b {
        return true;
    }
    return matches!(
        (std::fs::canonicalize(a), std::fs::canonicalize(b)),
        (Ok(first), Ok(second)) if first == second
    );
}

/// What:
///  The journal folder of one instance under `home`'s default state base.
/// Why:
///  A home whose journal folder is there has already served the worktree,
///  so the policy reads nothing else under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const journalFolderUnder = (home, instance) => journalOf(`${home}/.local/state/monochromatic-git-policy-cli`, instance);
/// ```
fn journal_folder_under(
    home: &Path,
    instance: &str,
) -> PathBuf {
    return journal_of(
        home.join(".local")
            .join("state")
            .join(SERVICE_UNIT.current)
            .as_path(),
        instance,
    );
}

/// What:
///  The first file under `home` that shows it served the instance:
///  its journal folder,
///  its worktree note or its socket.
/// Why:
///  A start writes the note or socket before the journal folder exists,
///  and any of them marks the repository as served by that home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const servedByHome = (home, instance) => firstExisting(journalFolderUnder(home, instance), notePath(`${home}/.run`, instance), socketPath(`${home}/.run`, instance));
/// ```
fn served_by_home(
    home: &Path,
    instance: &str,
) -> Option<PathBuf> {
    let journal: PathBuf = journal_folder_under(home, instance);
    if journal.exists() {
        return Some(journal);
    }
    let runtime: PathBuf = home.join(FALLBACK_FOLDER);
    let note: PathBuf = note_path(runtime.as_path(), instance);
    if note.exists() {
        return Some(note);
    }
    let socket: PathBuf = socket_path(runtime.as_path(), instance);
    if socket.exists() {
        return Some(socket);
    }
    return None;
}

/// What:
///  The sentence of the refusal:
///  `HOME` and its value,
///  the account's home,
///  the harm,
///  both ways out,
///  the branch that stops needing them,
///  and the opt-out.
/// Why:
///  A person or a test that just went red reads which home was refused
///  and what to do instead,
///  in the words the command line uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = (home, accountHome, realGit) => `...`;
/// ```
fn refusal(
    home: &Path,
    account_home: &Path,
    real_git: &Path,
) -> String {
    return format!(
        "HOME is {}, not this account's home {}. Serving this repository from another home would start a commit \
         service there and keep its journal, its socket and the tools it installs there. Use a repository of the \
         test's own instead, such as one `git init` makes under this home. Or run the real Git by its path: {}. \
         Tests of this repository get the real Git by themselves once the branch holds `main` of 2026-12-31 13:41 \
         or later. To continue from this home anyway, pass {REAL_HOME_ESCAPE_HATCH} directly after the subcommand.",
        home.display(),
        account_home.display(),
        real_git.display(),
    );
}

/// What:
///  The check over one invocation,
///  with a named account home or the password database's read only after the command's own home did not serve the
///  repository.
/// Why:
///  The check compares `HOME` with the account's home,
///  and a control names the account home of a fixture instead of the password database's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkRealHomeWith(facts, environment, accountHome); // accountHome: string | undefined, where undefined reads the account's
/// ```
pub(crate) fn check_real_home_with(
    facts: &mut dyn RepositoryFacts,
    environment: &[(OsString, OsString)],
    account_home: Option<&Path>,
) -> PolicyOutcome {
    // What: The home this command runs with, when `HOME` names one.
    // Why:  Only a differing `HOME` can refuse, and only a set `HOME` can show its own state.
    let home: Option<PathBuf> = match environment_value(environment, "HOME") {
        Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
        _other => None,
    };
    let Ok(location) = facts.location() else {
        return clean();
    };
    let Some(git_dir) = git_directory(&location.identity) else {
        return clean();
    };
    let worktree_instance: String = instance_of(git_dir);
    // What: The journal check of the home this command runs with.
    // Why:  A home that already served this worktree has nothing to refuse, and nothing more is read.
    if let Some(running_home) = &home
        && journal_folder_under(running_home.as_path(), worktree_instance.as_str()).exists()
    {
        return clean();
    }
    let main_instance: Option<String> = match common_directory(&location.identity) {
        Some(common) if common != git_dir => Some(instance_of(common)),
        _other => None,
    };
    if let Some(running_home) = &home
        && let Some(main) = &main_instance
        && journal_folder_under(running_home.as_path(), main.as_str()).exists()
    {
        return clean();
    }
    let the_home: PathBuf = match account_home {
        Some(named) => named.to_path_buf(),
        None => match account_home_of(environment) {
            Some(found) => found,
            None => return clean(),
        },
    };
    let Some(running_home) = home else {
        return clean();
    };
    if same_folder(running_home.as_path(), the_home.as_path()) {
        return clean();
    }
    let mut instances: Vec<String> = vec![worktree_instance];
    if let Some(main) = main_instance {
        instances.push(main);
    }
    let mut served: bool = false;
    for instance in &instances {
        if served_by_home(the_home.as_path(), instance.as_str()).is_some() {
            served = true;
            break;
        }
    }
    if !served {
        return clean();
    }
    let real_git: PathBuf = facts.transaction_context().real_git;
    return rejected(
        REAL_HOME_CODE,
        refusal(
            running_home.as_path(),
            the_home.as_path(),
            real_git.as_path(),
        ),
    );
}

/// What:
///  The account home this check compares against:
///  a control's switch when it names one,
///  and the password database's otherwise.
/// Why:
///  A release build reads the switch as nothing,
///  so it always answers the account's own passwd home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountHomeOf = (environment) => switchValueIn(environment, ACCOUNT_HOME_SWITCH) ?? passwdHomeOf(geteuid());
/// ```
pub(crate) fn account_home_of(environment: &[(OsString, OsString)]) -> Option<PathBuf> {
    if let Some(named) = test_only_switches::value_in(environment, ACCOUNT_HOME_SWITCH)
        && !named.is_empty()
    {
        return Some(PathBuf::from(named));
    }
    return passwd_home_of(rustix::process::geteuid().as_raw()).ok();
}

/// What:
///  The check over one invocation.
/// Why:
///  The engine calls it at the pre-forward lifecycle point,
///  and the early gate of a wrapped command calls it before anything asks the commit service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkRealHome(facts, environment, notices);
/// ```
pub(crate) fn check_real_home(
    facts: &mut dyn RepositoryFacts,
    environment: &[(OsString, OsString)],
    _notices: &mut Vec<String>,
) -> PolicyOutcome {
    return check_real_home_with(facts, environment, None);
}

/// Controls of this policy stay out of the release executable.
#[cfg(test)]
#[path = "policy_real_home_tests.rs"]
mod tests;
