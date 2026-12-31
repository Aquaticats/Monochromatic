//! What:
//!  The `real-home` policy:
//!  a repository whose wrapper state lives under this account's home is refused
//!  when this command's environment leads to another home.
//! Why:
//!  A test or any other program that starts with an empty home makes the wrapper start a commit service
//!  for the real repository in that throwaway home (issue 7386).
//!  The service outlives the test,
//!  keeps its journal,
//!  its socket and the tools it installs there,
//!  and a later command waits on it.
//!  The wrapper refuses to serve such a repository from another home,
//!  names the environment variable that leads elsewhere,
//!  and gives both ways out:
//!  a throwaway repository,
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
/// Import the instance name of a worktree and its own Git directory.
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
///  One environment variable that leads to another home than the account's,
///  with the folder it names and the folder the account's home gives.
/// Why:
///  The refusal names every variable that differs,
///  so a test that just went red reads the variable that made its home throwaway.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HomeDifference = { variable: string; value: string; account: string };
/// ```
struct HomeDifference {
    /// The variable's name as the person types it.
    variable: &'static str,
    /// The folder this command's environment names through it.
    value: PathBuf,
    /// The folder the account's own home gives for the same variable.
    account: PathBuf,
}

/// What:
///  The folder of the wrapper's state under a state base (`XDG_STATE_HOME` or `~/.local/state`).
/// Why:
///  The journal and the wrapper's scratch live under this folder,
///  and the account's state and the command's state are compared as these folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapperStateFolder = (stateBase: string) => `${stateBase}/${SERVICE_UNIT.current}`;
/// ```
fn wrapper_state_folder(state_base: &Path) -> PathBuf {
    return state_base.join(SERVICE_UNIT.current);
}

/// What:
///  The state base the account's home gives.
/// Why:
///  An account's home has no `XDG_STATE_HOME` of its own,
///  so the default under the home is the folder the state lives in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountStateBase = (home: string) => `${home}/.local/state`;
/// ```
fn account_state_base(account_home: &Path) -> PathBuf {
    return account_home.join(".local").join("state");
}

/// What:
///  The runtime base the account's home gives when no session names one.
/// Why:
///  The fallback folder under the home holds the sockets and notes of this account's services.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountRuntimeBase = (home: string) => `${home}/${FALLBACK_FOLDER}`;
/// ```
fn account_runtime_base(account_home: &Path) -> PathBuf {
    return account_home.join(FALLBACK_FOLDER);
}

/// What:
///  The data base the account's home gives.
/// Why:
///  A commit service starts with its command's environment,
///  and the tools it installs go under the data home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountDataBase = (home: string) => `${home}/.local/share`;
/// ```
fn account_data_base(account_home: &Path) -> PathBuf {
    return account_home.join(".local").join("share");
}

/// What:
///  The cache base the account's home gives.
/// Why:
///  The wrapper's git version and system-configuration caches live under the cache home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountCacheBase = (home: string) => `${home}/.cache`;
/// ```
fn account_cache_base(account_home: &Path) -> PathBuf {
    return account_home.join(".cache");
}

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
///  A non-empty value of one environment variable as a path,
///  or nothing.
/// Why:
///  An empty value names no folder,
///  and the wrapper reads both of them the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nonEmptyPath = (environment, name) => { const v = environmentValue(environment, name); return v && v !== '' ? v : undefined; };
/// ```
fn non_empty_path(
    environment: &[(OsString, OsString)],
    name: &str,
) -> Option<PathBuf> {
    let value: OsString = environment_value(environment, name)?;
    if value.is_empty() {
        return None;
    }
    return Some(PathBuf::from(value));
}

/// What:
///  An absolute value of one environment variable as a path,
///  or nothing.
/// Why:
///  The XDG rule ignores a relative folder,
///  and the wrapper's own readers ignore one too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absolutePath = (environment, name) => { const v = nonEmptyPath(environment, name); return v && isAbsolute(v) ? v : undefined; };
/// ```
fn absolute_path(
    environment: &[(OsString, OsString)],
    name: &str,
) -> Option<PathBuf> {
    let path: PathBuf = non_empty_path(environment, name)?;
    if !path.is_absolute() {
        return None;
    }
    return Some(path);
}

/// What:
///  The standard runtime folder of this account (`/run/user/<uid>`).
/// Why:
///  A login session's `XDG_RUNTIME_DIR` names this folder,
///  so a command naming it is the account's own session and not another home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountStandardRuntime = () => `/run/user/${process.geteuid()}`;
/// ```
fn account_standard_runtime() -> PathBuf {
    let uid: u32 = rustix::process::geteuid().as_raw();
    return PathBuf::from(format!("/run/user/{uid}"));
}

/// What:
///  Every variable of this environment that leads to another home than the account's.
/// Why:
///  The refusal names the variables that differ,
///  and only a differing variable lets a command that serves this repository be refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const differences = (environment, accountHome) => [ ... ];
/// ```
fn home_differences(
    environment: &[(OsString, OsString)],
    account_home: &Path,
) -> Vec<HomeDifference> {
    let mut differences: Vec<HomeDifference> = Vec::new();
    // What: The home itself, when the variable names one.
    // Why:  A HOME, XDG_CACHE_HOME or XDG_DATA_HOME that is unset is the account's when HOME is the account's.
    if let Some(home) = non_empty_path(environment, "HOME")
        && !same_folder(home.as_path(), account_home)
    {
        differences.push(HomeDifference {
            variable: "HOME",
            value: home,
            account: account_home.to_path_buf(),
        });
    }
    // What: A set XDG_STATE_HOME that does not lead to the account's state folder.
    // Why:  It moves the journal and the scratch of a service that would be started here.
    if let Some(state_home) = absolute_path(environment, "XDG_STATE_HOME")
        && !same_folder(
            wrapper_state_folder(state_home.as_path()).as_path(),
            wrapper_state_folder(account_state_base(account_home).as_path()).as_path(),
        )
    {
        differences.push(HomeDifference {
            variable: "XDG_STATE_HOME",
            value: state_home,
            account: account_state_base(account_home),
        });
    }
    // What: A set XDG_CACHE_HOME that does not lead to the account's cache folder.
    // Why:  The wrapper's own caches move with it.
    if let Some(cache_home) = absolute_path(environment, "XDG_CACHE_HOME")
        && !same_folder(
            wrapper_state_folder(cache_home.as_path()).as_path(),
            wrapper_state_folder(account_cache_base(account_home).as_path()).as_path(),
        )
    {
        differences.push(HomeDifference {
            variable: "XDG_CACHE_HOME",
            value: cache_home,
            account: account_cache_base(account_home),
        });
    }
    // What: A set XDG_DATA_HOME that does not lead to the account's data folder.
    // Why:  A service started with this environment installs the tools it needs under the data home.
    if let Some(data_home) = absolute_path(environment, "XDG_DATA_HOME")
        && !same_folder(data_home.as_path(), account_data_base(account_home).as_path())
    {
        differences.push(HomeDifference {
            variable: "XDG_DATA_HOME",
            value: data_home,
            account: account_data_base(account_home),
        });
    }
    // What: A set XDG_RUNTIME_DIR that is neither this account's session folder nor its fallback folder.
    // Why:  Sockets and notes of a service started with this environment would go in another folder.
    if let Some(runtime) = non_empty_path(environment, "XDG_RUNTIME_DIR")
        && !same_folder(runtime.as_path(), account_standard_runtime().as_path())
        && !same_folder(runtime.as_path(), account_runtime_base(account_home).as_path())
    {
        differences.push(HomeDifference {
            variable: "XDG_RUNTIME_DIR",
            value: runtime,
            account: account_runtime_base(account_home),
        });
    }
    return differences;
}

/// What:
///  The path of this worktree's wrapper state under the account's home,
///  or nothing when the account's home holds no state for it.
/// Why:
///  A state folder or a socket or worktree note of this instance under the account's home
///  is the proof that this repository belongs to this account's real home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountStateFor = (accountHome, instance) => firstExisting(journal, note, socket);
/// ```
fn account_state_for(
    account_home: &Path,
    instance: &str,
) -> Option<PathBuf> {
    let journal: PathBuf = journal_of(
        wrapper_state_folder(account_state_base(account_home).as_path()).as_path(),
        instance,
    );
    if journal.exists() {
        return Some(journal);
    }
    let runtime: PathBuf = account_runtime_base(account_home);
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
///  the variable that differs,
///  the harm,
///  both ways out,
///  and the opt-out.
/// Why:
///  A person or a test that just went red reads which variable made the home throwaway
///  and what to do instead,
///  in the words the command line uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = (differences, accountHome, evidence, realGit) => `...`;
/// ```
fn refusal(
    differences: &[HomeDifference],
    account_home: &Path,
    evidence: &Path,
    real_git: &Path,
) -> String {
    let mut named: String = String::new();
    for difference in differences {
        if !named.is_empty() {
            named.push_str("; ");
        }
        named.push_str(
            format!(
                "{} is {}, not {}",
                difference.variable,
                difference.value.display(),
                difference.account.display()
            )
            .as_str(),
        );
    }
    return format!(
        "this repository's wrapper state stands under this account's home ({}), at {}, and this command's environment leads \
         to another home: {named}. Serving this repository from another home starts a commit service that keeps its journal, \
         its socket and the tools it installs in that folder. Use a throwaway repository instead: run the command in a \
         repository of its own, such as one `git init` makes in a folder under this home. Or point at the real Git by its \
         path: run {} instead of `git`. To serve this repository from this home anyway, pass {REAL_HOME_ESCAPE_HATCH} \
         directly after the subcommand, as in `git <subcommand> {REAL_HOME_ESCAPE_HATCH} ...`.",
        account_home.display(),
        evidence.display(),
        real_git.display(),
    );
}

/// What:
///  The check over one invocation,
///  with the account home given rather than read.
/// Why:
///  The check compares this command's environment with the account's home,
///  and a control names the account home of a fixture instead of the password database's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkRealHomeWith(facts, environment, accountHome);
/// ```
pub(crate) fn check_real_home_with(
    facts: &mut dyn RepositoryFacts,
    environment: &[(OsString, OsString)],
    account_home: Option<&Path>,
) -> PolicyOutcome {
    let Some(the_home) = account_home else {
        return clean();
    };
    let Ok(location) = facts.location() else {
        return clean();
    };
    let Some(git_dir) = git_directory(&location.identity) else {
        return clean();
    };
    // What: The state of this worktree's instance, and of the repository's main worktree when they differ.
    // Why:  A new linked worktree of a repository whose state stands under the account's home is that repository's too.
    let mut evidence: Option<PathBuf> = account_state_for(the_home, instance_of(git_dir).as_str());
    if evidence.is_none()
        && let Some(common) = common_directory(&location.identity)
        && common != git_dir
    {
        evidence = account_state_for(the_home, instance_of(common).as_str());
    }
    let Some(evidence) = evidence else {
        return clean();
    };
    let differences: Vec<HomeDifference> = home_differences(environment, the_home);
    if differences.is_empty() {
        return clean();
    }
    let real_git: PathBuf = facts.transaction_context().real_git;
    return rejected(
        REAL_HOME_CODE,
        refusal(
            differences.as_slice(),
            the_home,
            evidence.as_path(),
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
    let account_home: Option<PathBuf> = account_home_of(environment);
    return check_real_home_with(facts, environment, account_home.as_deref());
}

/// Controls of this policy stay out of the release executable.
#[cfg(test)]
#[path = "policy_real_home_tests.rs"]
mod tests;
