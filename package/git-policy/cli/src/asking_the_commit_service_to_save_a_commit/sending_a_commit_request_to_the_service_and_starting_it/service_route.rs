//! What:
//!  How a commit reaches the resident service:
//! already listening,
//! or set up first by the wrapper.
//! Why:
//!  There is no switch and no install state for the person to manage (`doc/planning/cli-git-resident-service.md`,
//!  "Provisioning").
//! The route follows the machine:
//! a runtime directory and this wrapper's own executable (which is the service
//!  program too) mean the wrapper can start the service itself,
//! and it does so on every path that needs one,
//!  so a user session bus is an enhancement of the start and never a condition of it;
//! an address without them is used as it is;
//!  anything else has no route,
//! and the commit stops with its own words,
//! because the service is the only writer of a commit.
//! The decision reads the file system only and starts no process.
//! The Git directory has two faces:
//! the synchronous one a caller on a thread asks (`worktree_git_dir`),
//! and the awaited one a task of the runtime asks (`worktree_git_dir_awaiting`),
//! which reads the repository's layout as a job of the blocking pool,
//! awaited no longer than `ROUTE_STATE_CEILING`,
//! and awaits its Git child on the runtime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const route = chooseRoute({ runtimeDir, busAddress, configHome, homeDir, ownExecutable, realGit }); // undefined: no route
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::{
    TheAnswerOfAJobAwaited,
    run_a_job_awaited_no_longer_than,
};
/// A pathname from the bytes Git printed for it,
///  and one answer without its terminating line feed.
use crate::waits_logs_names_and_checksums_used_everywhere::reading_the_pathnames_git_prints_and_the_hook_paths_it_configures::hooks_path_values::{
    path_answer,
    without_the_terminator,
};
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::non_empty_path_variable;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::{
    RepoLayout,
    read_layout_in,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::{
    socket_address_of,
    the_address_is_there,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::{
    ServiceHost,
    state_dir_of,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::try_instance_of;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::ROUTE_STATE_CEILING;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_awaiting;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  The one path a release build remembers of its own executable,
///  whose sibling in a build made for tests is no path at all.
/// Why:
///  A test process's executable is the test binary,
///  and offering it to the account's manager is what issue 6586 measured,
///  so the cell a release fills is not even compiled there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let ownExecutable: string | undefined; // only in a release build
/// ```
#[cfg(not(test))]
static OWN_EXECUTABLE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// What:
///  Remembers where the running wrapper is,
///  once,
///  so the unit of the service can name it (the service is a mode of the same executable).
///  Identification only:
/// nothing is started from this path (`doc/planning/cli-git-no-self-invocation.md`);
/// the path is read to name this executable in a unit file that the operating system's manager runs,
/// as the program of its service mode.
/// Why:
///  A command's own path is the program a later restart of its worktree's service runs,
///  so the route names it once and every later commit of the process reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// once(() => { ownExecutable = process.execPath; });
/// ```
#[cfg(not(test))]
pub fn remember_own_executable(path: &Path) {
    let _first = OWN_EXECUTABLE.set(path.to_path_buf());
}

/// What:
///  Remembers nothing,
///  so a build made for tests never offers the manager a program of its own.
/// Why:
///   The running executable of a test process is the test binary,
///  which is libtest and not a wrapper:
///  a route that named it in a unit file had this account's own service manager run libtest
///  (`error: Unrecognized option: 'journal'`) until that unit's start limit hit,
///  while the shared program link every worktree's service is started through named that binary
///  (issue 6586).
///  A control that wants a route with a program in it hands one to [`choose_route`] itself,
///  which is where a release's answer comes from too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rememberOwnExecutable(path: string): void { /* a test process offers no program of its own */ }
/// ```
#[cfg(test)]
pub fn remember_own_executable(_path: &Path) {}

/// What:
///  The wrapper's own path,
///  when the process remembered it,
///  which a release build answers after the first command that resolved the real Git.
/// Why:
///  The route names the program a restart of a worktree's service runs,
///  so the release reads the path its own process remembered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rememberedOwnExecutable = () => ownExecutable;
/// ```
#[cfg(not(test))]
pub fn remembered_own_executable() -> Option<&'static Path> {
    return OWN_EXECUTABLE.get().map(PathBuf::as_path);
}

/// What:
///  Nothing at all,
///  because a build made for tests remembered no program to offer the manager.
/// Why:
///   A test process's own executable is the test binary,
///  and a route that offered it had this account's manager run libtest for a fixture's service
///  and the shared program link pointed at that binary (issue 6586).
///  A control whose subject is a route with a program in it hands [`choose_route`] one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rememberedOwnExecutable = () => undefined;
/// ```
#[cfg(test)]
pub fn remembered_own_executable() -> Option<&'static Path> {
    return None;
}

/// What the route decision reads.
#[derive(Clone, Copy, Debug)]
pub struct RouteInputs<'a> {
    /// `XDG_RUNTIME_DIR`.
    pub runtime_dir: Option<&'a Path>,
    /// What:
    ///  `XDG_RUNTIME_DIR` as this program resolved it,
    ///  or nothing when the route fell back to a folder under the home.
    /// Why:
    ///  The enhancement asks a manager only for the session whose runtime directory the environment named,
    ///  and a fallback folder is no session (`service_server_start_through_the_manager.rs`).
    pub(crate) named_runtime_dir: Option<&'a Path>,
    /// `DBUS_SESSION_BUS_ADDRESS`.
    pub bus_address: Option<&'a str>,
    /// `XDG_CONFIG_HOME`.
    pub config_home: Option<&'a Path>,
    /// `XDG_STATE_HOME`,
    /// where the services' journals live.
    pub state_home: Option<&'a Path>,
    /// `HOME`.
    pub home: Option<&'a Path>,
    /// The running wrapper's own executable.
    pub own_executable: Option<&'a Path>,
    /// The real Git the service will run.
    pub real_git: &'a Path,
    /// The worktree's own Git directory,
    /// which names the service instance the commit goes to.
    pub git_dir: &'a Path,
}

/// What:
///  How a commit reaches the service:
///  the address it looks at,
///  and what starting the server itself needs.
/// Why:
///  One way of making the service exist is named,
///  whichever session this is:
///  the wrapper's own start (`host`),
///  and it is absent only where an address another program made is used as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Route = { address: Bind } & ({ host: ServiceHost } | {});
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Route {
    /// Where the service listens.
    pub address: Bind,
    /// What starting the server itself needs;
    /// absent where an address another program made is used as it is.
    pub host: Option<ServiceHost>,
}

/// The directory a user's own unit files live in.
pub fn user_unit_dir(
    config_home: Option<&Path>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    // The configuration home when one is set, else `.config` under the home directory.
    if let Some(directory) = config_home {
        return Some(directory.join("systemd").join("user"));
    }
    let directory: &Path = home?;
    return Some(directory.join(".config").join("systemd").join("user"));
}

/// What:
///  Decides the route.
/// Why:
///   The wrapper starts the service itself,
/// so the route needs the wrapper's own executable and a folder,
/// and it is handed back whenever both are there,
///  even when the address exists:
/// the address outlives an upgrade,
/// and the service behind it may have stopped inside itself.
/// An address that exists without the means to start a service is used as it is,
/// whoever made it;
/// with neither the address nor the means there is no route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chooseRoute(inputs) // undefined when nothing can reach or start a service
/// ```
pub fn choose_route(inputs: &RouteInputs<'_>) -> Option<Route> {
    return choose_route_or_reason(inputs).ok();
}

/// What:
///  Why this command has no route to the commit service of a worktree.
/// Why:
///   The route's absence has three causes with different next steps:
///  a session that names neither a runtime directory nor a home has nowhere to put an address,
///  a Git directory that cannot be resolved names no service instance,
///  and a program that is not a file starts nothing.
///  A session that has a place of its own and a program always has a route:
///  the wrapper starts the server itself (`Route::host`),
///  so "nothing listened" is no absence at all and has no sentence of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NoRoute = { kind: 'no-runtime-directory' } | { kind: 'git-directory-unresolvable' } | { kind: 'program-is-no-file' };
/// ```
#[derive(Debug)]
pub(crate) enum NoRoute {
    /// The session names neither a runtime directory nor a home,
    /// so a service has no place to listen in.
    NoRuntimeDirectory,
    /// The worktree's Git directory cannot be resolved,
    /// so no service instance can be named for the worktree.
    GitDirectoryUnresolvable,
    /// The program a service runs is not a file this command can name,
    /// so nothing can be started,
    /// and the address is not there either.
    ProgramIsNoFile,
}

/// What:
///  `choose_route` with the cause of an absent route.
/// Why:
///   The commit's own stop has to say which absence it met (`NoRoute`),
///  and a control that only needs a route goes on calling `choose_route`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chooseRouteOrReason(inputs) // { ok: Route } | { err: NoRoute }
/// ```
pub(crate) fn choose_route_or_reason(inputs: &RouteInputs<'_>) -> Result<Route, NoRoute> {
    let Some(runtime_dir) = inputs.runtime_dir else {
        return Err(NoRoute::NoRuntimeDirectory);
    };
    // A Git directory that cannot be resolved (a link to a drive that is not mounted) names no instance: no socket path or
    // unit instance is made for it.
    let instance: String = match try_instance_of(inputs.git_dir) {
        Ok(instance) => instance,
        Err(_unresolvable) => return Err(NoRoute::GitDirectoryUnresolvable),
    };
    let socket: Bind = socket_address_of(runtime_dir, instance.as_str());
    // What: The host that starts this worktree's own server, whenever the worktree's program and its place are namable.
    // Why:  This is the base the whole design rests on (the owner's "Remove systemd as a hard dependency. Bazel doesn't need
    //       it."): a machine with no service manager is a machine where a commit still lands, and a manager is an
    //       enhancement where one is there. The route names the program and the folder the start needs, and a command that
    //       never needs the service starts nothing.
    let host: Option<ServiceHost> = starting_the_server_of(inputs);
    // What: An address that exists is used as it is where no start of this command's own is namable.
    // Why:  Whoever made it, something is already listening there; a route that refused would fail a commit Git can make.
    if host.is_some() || the_address_is_there(&socket) {
        return Ok(Route {
            address: socket,
            host,
        });
    }
    return Err(NoRoute::ProgramIsNoFile);
}

/// What:
///  The host that starts this worktree's own server,
///  whenever the worktree's program and its place are namable.
/// Why:
///  A command whose address exists may still meet a service that has stopped inside itself,
///  and the wrapper's own start is what replaces it,
///  so the route carries this host beside every address it names.
///  A command that starts nothing never reads it,
///  and a socket the note names no process beside is left alone by the ending and never bound over by the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const host = startingTheServerOf(inputs); // ServiceHost | undefined
/// ```
pub(crate) fn starting_the_server_of(inputs: &RouteInputs<'_>) -> Option<ServiceHost> {
    // What: `?` gives up on a session with no runtime directory, and names the folder otherwise.
    // Why: a service has no place to listen in without one, and the route above refuses that state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtimeDir = inputs.runtimeDir; if (runtimeDir === undefined) return undefined;
    // ```
    // What: `ok()?` reads the instance an unresolvable Git directory cannot name.
    // Why: a start writes the note of one instance, so a directory that names none has no start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const instance = tryInstanceOf(inputs.gitDir); if (instance === undefined) return undefined;
    // ```
    // What: `Some(ServiceHost { ... })` builds the start's own facts, with the state folder the journal needs.
    // Why: the journal lives where the manager's `StateDirectory=` used to put it, and the instance names every file beside
    //      the address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { runtimeDir, stateDir: stateDirOf(inputs.stateHome, inputs.home) ?? runtimeDir, program, git: inputs.realGit, instance, gitDir: inputs.gitDir, namedRuntimeDir, busAddress };
    // ```
    let runtime_dir: &Path = inputs.runtime_dir?;
    let state_dir: PathBuf = match state_dir_of(inputs.state_home, inputs.home) {
        Some(directory) => directory,
        None => runtime_dir.to_path_buf(),
    };
    // What: `filter` keeps only a program that is a file, and `?` gives up where there is none.
    // Why: the server is a mode of this program, and a path that is not a file starts nothing.
    let Some(service_binary) = inputs.own_executable else {
        return None;
    };
    if !service_binary.is_file() {
        return None;
    }
    // What: the runtime directory the environment named, and only while it is the one the route uses.
    // Why:  a folder this program fell back to is no session, so no manager is asked for it (issue 6293).
    let named_runtime_dir: Option<PathBuf> = match inputs.named_runtime_dir {
        Some(named) if named == runtime_dir => Some(named.to_path_buf()),
        _ => None,
    };
    return Some(ServiceHost {
        runtime_dir: runtime_dir.to_path_buf(),
        state_dir,
        service_binary: PathBuf::from(service_binary),
        git: inputs.real_git.to_path_buf(),
        instance: try_instance_of(inputs.git_dir).ok()?,
        git_dir: inputs.git_dir.to_path_buf(),
        named_runtime_dir,
        bus_address: inputs.bus_address.map(str::to_string),
    });
}

/// What:
///  The two facts one layout question names,
/// owned so that a job of the blocking pool can take them.
/// Why:
///  The reader walks up from the start directory and reads the configuration and the directory entries it finds,
/// so it runs as a job of the pool and never on the task that asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LayoutQuestion = { directory: string; overlay: [string, string][] };
/// ```
///
struct LayoutQuestion {
    /// The directory the reader starts walking up from.
    directory: PathBuf,
    /// The environment the reader judges the layout under.
    overlay: Vec<(OsString, OsString)>,
}

/// The reading one job of the pool does:
/// `read_layout_in` over the question's own directory and environment.
fn layout_of(question: LayoutQuestion) -> Option<RepoLayout> {
    return read_layout_in(question.directory.as_path(), question.overlay.as_slice());
}

/// What:
///  The repository's layout as a job of the blocking pool,
/// awaited no longer than `ceiling`.
/// Why:
///   A task of the runtime may not read the file system:
/// the walk up from the start directory,
/// the configuration
///  files it reads and the directory entries it checks wait in the kernel on a mount that stopped answering,
/// which would hold a worker the runtime needs,
/// and no timer on that worker can end it.
/// A reading the ceiling or a refused thread leaves without an answer answers nothing,
/// which is what the files answer when the layout is not one the reader models,
/// so the caller asks Git and the person reads Git's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function layoutWithin(ceilingMs: number, question: LayoutQuestion): Promise<RepoLayout | undefined>;
/// ```
async fn layout_within(
    ceiling: Duration,
    directory: &Path,
    overlay: &[(OsString, OsString)],
) -> Option<RepoLayout> {
    let question: LayoutQuestion = LayoutQuestion {
        directory: directory.to_path_buf(),
        overlay: overlay.to_vec(),
    };
    return match run_a_job_awaited_no_longer_than(ceiling, question, layout_of).await {
        TheAnswerOfAJobAwaited::Ran(answer) => answer,
        // No thread was given, or the job outlasted its ceiling: the files said nothing this task may wait for.
        TheAnswerOfAJobAwaited::NotRun | TheAnswerOfAJobAwaited::NoAnswer => None,
    };
}

/// What:
///  The question both faces ask Git for the worktree's Git directory.
/// Why:
///   A command line that names its repository selects the instance of that one,
/// so the question carries the selection and asks without the inherited prefix;
/// one request serves both faces,
/// so neither can select another repository than the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = { cwd, arguments: ['rev-parse', '--path-format=absolute', '--absolute-git-dir'], withoutPrefix: named, repositorySelection: selection };
/// ```
fn git_directory_request(
    cwd: &Path,
    selection: &[OsString],
    named: bool,
) -> GitRequest {
    let mut request: GitRequest = GitRequest::new(
        cwd,
        &["rev-parse", "--path-format=absolute", "--absolute-git-dir"],
    );
    if named {
        request.without_prefix = true;
        request.repository_selection = selection.to_vec();
    }
    return request;
}

/// What:
///  The Git directory Git's answer to `git_directory_request` names,
///  and nothing when it named none.
/// Why:
///  Both faces read Git's answer through this one function,
/// so a question Git could not answer and an answer that named nothing leave both of them without a directory.
///  The answer is a pathname,
/// so it is read as the bytes Git printed it as,
/// with only Git's one terminating line feed removed:
/// a spelling of it named a directory that does not exist when the name was not UTF-8,
/// and taking every ASCII whitespace byte after that terminator read a directory named `metadata `,
/// or one whose name ends in a line feed,
/// as `metadata`,
/// so the route named a directory that does not exist and the commit found no instance
///  to hand its work to instead of reaching the service of the repository the person selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitDirectoryAnswered(answered: GitOutput): string | undefined { if (!answered.succeeded) return undefined; const printed = withoutTheTerminator(answered.out); return printed.length ? pathAnswer(printed) : undefined; }
/// ```
fn git_directory_answered(output: &GitOutput) -> Option<PathBuf> {
    if !output.succeeded() {
        return None;
    }
    let printed: &[u8] = without_the_terminator(output.stdout.as_slice());
    return if printed.is_empty() {
        None
    } else {
        Some(path_answer(printed))
    };
}

/// What:
///  The real path of the Git directory of the worktree a command runs in,
/// read from the file system when the layout is a plain one and from Git otherwise.
/// Why:
///   The Git directory names the service instance,
/// so the route cannot be chosen without it;
/// the preparation of the commit
///  asks the same question later and shares the answer's cost when the file system can give it.
///  A command line that names its repository selects the instance of that one:
///  the reader answers for the directory it is given and cannot honour a Git directory beside the work tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeGitDir(context, cwd) // undefined outside a repository
/// ```
pub fn worktree_git_dir(
    context: &GitContext,
    cwd: &Path,
) -> Option<PathBuf> {
    let selection: Vec<std::ffi::OsString> =
        crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::from_global_options(
            cwd,
            context.global_prefix.as_slice(),
        );
    let named: bool = !selection.is_empty();
    if !named && let Some(layout) = read_layout_in(cwd, context.overlay.as_slice()) {
        return Some(layout.git_dir);
    }
    let output = run_git(
        context,
        &git_directory_request(cwd, selection.as_slice(), named),
    )
    .ok()?;
    return git_directory_answered(&output);
}

/// What:
///  `worktree_git_dir` with the layout read as a job of the blocking pool and its Git child awaited on the runtime.
/// Why:
///   A task of the runtime may wait on neither a file system nor a child it starts itself,
/// and the Git directory is what the route to the service is chosen from once the commit path is a task.
/// The order of the two answers (the files first,
/// then Git's own) and the selection each of them honours are the synchronous face's,
/// so the two cannot name different directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitDir = await worktreeGitDirAwaiting(context, cwd); // undefined outside a repository
/// ```
pub async fn worktree_git_dir_awaiting(
    context: &GitContext,
    cwd: &Path,
) -> Option<PathBuf> {
    let selection: Vec<std::ffi::OsString> =
        crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::from_global_options(
            cwd,
            context.global_prefix.as_slice(),
        );
    let named: bool = !selection.is_empty();
    if !named
        && let Some(layout) =
            layout_within(ROUTE_STATE_CEILING, cwd, context.overlay.as_slice()).await
    {
        return Some(layout.git_dir);
    }
    let output = run_git_awaiting(
        context,
        &git_directory_request(cwd, selection.as_slice(), named),
    )
    .await
    .ok()?;
    return git_directory_answered(&output);
}

/// What:
///  The route to the service of a worktree from this session's own places.
/// Why:
///   The commit and the commands that hand a push over after they moved a branch reach the service the same way,
///  and a build made for tests reaches it only where a control handed a runtime directory in
///  (`what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/session_runtime_directory_and_bus_address.rs`,
///  issue 6586).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// routeFromEnvironment(realGit, gitDir) // undefined: no way to reach a service
/// ```
pub fn route_from_environment(
    real_git: &Path,
    git_dir: &Path,
) -> Option<Route> {
    // What:     the runtime directory and the bus address, read in the one place this crate reads them
    //           (`what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/session_runtime_directory_and_bus_address.rs`).
    // Why:      a build the release ships reads this session's own two facts, and a build made for tests reads
    //           only what the control that started its body handed in,
    //           so a test process reaches this account's manager only when a control said it may (issue 6586).
    //           Nothing in the crate changes the wrapper's own environment, so a command started with another
    //           `XDG_RUNTIME_DIR` reads that one here, and no service picks a route (a service start goes to
    //           `service_main` before any command's route is chosen).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = session.runtimeDirectory(); const bus = session.busAddress();
    // ```
    let named: Option<PathBuf> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::runtime_directory();
    let config_home: Option<PathBuf> = non_empty_path_variable("XDG_CONFIG_HOME");
    let state_home: Option<PathBuf> = non_empty_path_variable("XDG_STATE_HOME");
    let home: Option<PathBuf> = non_empty_path_variable("HOME");
    // What: An account with no `XDG_RUNTIME_DIR` (a container, a service's own child, a cron job) keeps its sockets in a folder
    //       of its own under its home, so a commit lands there as real Git's does.
    // Why:  Real Git commits on such a machine, so this wrapper must; a command that refused would fail where Git succeeds.
    let runtime: Option<PathBuf> = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::runtime_directory(
        named.as_deref(),
        home.as_deref(),
    );
    let bus_address: Option<String> =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::bus_address();
    return choose_route(&RouteInputs {
        runtime_dir: runtime.as_deref(),
        named_runtime_dir: named.as_deref(),
        bus_address: bus_address.as_deref(),
        config_home: config_home.as_deref(),
        state_home: state_home.as_deref(),
        home: home.as_deref(),
        own_executable: remembered_own_executable(),
        real_git,
        git_dir,
    });
}

/// Route controls stay out of the release executable.
#[cfg(test)]
#[path = "service_route_tests.rs"]
mod tests;

/// Controls for the awaited Git directory stay out of the release executable.
#[cfg(test)]
#[path = "service_route_awaiting_tests.rs"]
mod awaiting_tests;
