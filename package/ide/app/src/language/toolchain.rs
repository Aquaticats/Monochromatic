//! Servers that the project's toolchain provides.
//!
//! When the opened folder sits in a worktree that carries a `chromapm.plan.jsonc` at or above it,
//! the tools that the worktree's `chromapm` lists are where the language servers are looked up
//! (before the application's `PATH`),
//! and their
//! directories are on the `PATH` the confined server gets,
//! so a Node launcher finds its `node`.
//! A folder without one keeps the plain `PATH` lookup.
//!
//! A worktree made before the rename to `chromapm` holds `toolchain.plan.jsonc` and links `mpm-shadow` instead.
//! The plan file a worktree holds names its era,
//! and each era's plan is asked with that era's own program,
//! never with the other's.
//!
//! The lookup is asked once per registry build,
//! never per server,
//! and only for what it resolves:
//! `chromapm bin --json`,
//! run by the explicit path `.cache/toolchain-bin/chromapm` of the worktree,
//! the published bin interface
//! (`package/mpm-shadow/cli/README.md`).
//! It runs in the servers' sandbox
//! (`command.rs`),
//! with a time
//! limit,
//! on the language thread.
//! It never runs a located tool
//! (that would execute project code to answer a question about paths)
//! and never installs or repairs anything.
//! A worktree whose plan exists but whose program link does not (nothing installed yet)
//! is a failed lookup with a notice that names `mise run chromapm:install`.

/// The lookup's command line,
///  the sandbox,
///  and the time-limited run.
pub mod command;
/// What the lookup prints,
///  read as text.
pub mod parse;
/// A run that cannot outlast its time limit.
mod run;
/// Program lookup and the `PATH` a server gets.
pub mod search;
/// The outcome of asking the toolchain about a project.
pub mod state;

/// What the lookup and the reader need from the outcome.
pub use state::{
    Failed,
    Provided,
    ToolchainState,
};

/// The sandbox the run uses.
use crate::language::confine::BUBBLEWRAP;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths;
///  `Duration` and `Instant` are a time span and a clock reading.
/// Why:
///  The lookup has one time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::{
    path::{
        Path,
        PathBuf,
    },
    time::{
        Duration,
        Instant,
    },
};

/// One era's names:
///  the file that makes a directory a toolchain worktree,
///  the program that answers the lookup,
///  the lookup as a person types it,
///  and the root task that installs the era.
/// Why one value and not four constants:
///  the four are chosen together,
///  so a worktree of one era can never be asked with the other era's program
///  nor sent to the other era's install task.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// The plan file,
    ///  relative to a worktree root.
    pub plan_file: &'static str,
    /// The program that answers the lookup,
    ///  relative to a worktree root:
    ///  the exposure link of the plan's own program,
    ///  named explicitly because no `PATH` of the application holds it.
    pub program: &'static str,
    /// The lookup as a person types it,
    ///  for messages.
    pub command_line: &'static str,
    /// The root task that installs this era's tools,
    ///  as `mise run` takes it.
    pub install_task: &'static str,
}

/// The names written since the rename to `chromapm`:
///  its plan is `chromapm.plan.jsonc`,
///  its link `.cache/toolchain-bin/chromapm`,
///  and its install task `chromapm:install`.
pub const LAYOUT: Layout = Layout {
    plan_file: "chromapm.plan.jsonc",
    program: ".cache/toolchain-bin/chromapm",
    command_line: "chromapm bin --json",
    install_task: "chromapm:install",
};

/// The names written before the rename:
///  a worktree made then still holds `toolchain.plan.jsonc`,
///  links `mpm-shadow`,
///  and has the `toolchain:install` task in its own root.
/// Its plan is asked with that program alone;
///  `mpm` is the retired alias of that era and is never run.
pub const EARLIER_LAYOUT: Layout = Layout {
    plan_file: "toolchain.plan.jsonc",
    program: ".cache/toolchain-bin/mpm-shadow",
    command_line: "mpm-shadow bin --json",
    install_task: "toolchain:install",
};

/// The lookup's arguments after the program name:
///  the IDE launcher document both eras print.
pub const ARGUMENTS: [&str; 2] = ["bin", "--json"];

/// Longest time the lookup run may take.
///  Chosen,
///  not measured:
///  the run it replaces took 25 to 600 ms in the measurements of
///  `doc/troubleshooting/mise-servers-for-the-confined-ide.md`.
pub const TIME_LIMIT: Duration = Duration::from_secs(10);

/// Shortest time between two resolutions of the same project.
///  Chosen,
///  not measured:
///  a failed or incomplete resolution is tried again when a file is displayed,
///  but not at every display.
pub const RETRY_AFTER: Duration = Duration::from_secs(2);

/// What:
///  What the policy needs to know about the project.
/// Why:
///  The sandbox binds the project and the private state like it does for a server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolchainRequest = { projectRoot: string; projectSpellings: string[]; stateRoot?: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolchainRequest {
    /// Canonical project root.
    pub project_root: PathBuf,
    /// Other spellings of the project root that servers are given.
    pub project_spellings: Vec<PathBuf>,
    /// Private application state directory,
    ///  when the application has one.
    pub state_root: Option<PathBuf>,
}

/// What:
///  The function that resolves a project's toolchain,
///  held by the setup.
/// Why:
///  Like the launch policy,
///  one explicit function decides,
///  and the unconfined setup of tests never runs the lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolchainPolicy = (request: ToolchainRequest) => ToolchainState;
/// ```
pub type ToolchainPolicy = fn(&ToolchainRequest) -> ToolchainState;

/// What:
///  How one run is made.
///  A type that implements this trait makes the runs of the sandboxed lookup,
///  or answers them in a test without node.
/// Why:
///  The decision logic is the same for both,
///  and a named type carries what each needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Runner { run(invocation: Invocation, limit: number): Completed | RunFailure }
/// ```
pub trait Runner {
    /// Make one run within `limit`.
    fn run(
        &self,
        invocation: &command::Invocation,
        limit: Duration,
    ) -> Result<command::Completed, command::RunFailure>;
}

/// The runner of the production policy:
///  the worktree's own program link run in the sandbox.
struct ConfinedRunner<'a> {
    /// The project whose toolchain is asked about.
    request: &'a ToolchainRequest,
}

/// Each run is confined by bubblewrap.
impl Runner for ConfinedRunner<'_> {
    /// Run `invocation` in the sandbox.
    fn run(
        &self,
        invocation: &command::Invocation,
        limit: Duration,
    ) -> Result<command::Completed, command::RunFailure> {
        return command::run_confined(invocation, self.request, limit, BUBBLEWRAP);
    }
}

/// What:
///  The toolchain worktree of a project root,
///  and the era it was made in.
/// Why:
///  The plan file marks one directory as a toolchain worktree,
///  and a folder opened below the worktree root is served by the same worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EntryPoint = { worktreeRoot: string; layout: Layout; program: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryPoint {
    /// The worktree root the plan file belongs to.
    pub worktree_root: PathBuf,
    /// The era whose plan file marks the worktree,
    ///  which also names the program that answers the lookup.
    pub layout: Layout,
    /// The worktree's program link of that era,
    ///  an absolute path that may not exist yet.
    pub program: PathBuf,
}

/// What:
///  The toolchain worktree at `root` or at the closest directory above it.
///  `Option<EntryPoint>` is that worktree and its program path,
///  or nothing when no ancestor carries a plan file of either era.
/// Why:
///  A folder without a plan has no toolchain this lookup can ask,
///  and the walk stops at the file system root.
///  The current era is checked first at each directory,
///  so a directory holding both plans is read as the current one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entryPoint = (root: string) => ...
/// ```
pub fn entry_point(root: &Path) -> Option<EntryPoint> {
    for worktree in root.ancestors() {
        for era in [LAYOUT, EARLIER_LAYOUT] {
            if worktree.join(era.plan_file).is_file() {
                return Some(EntryPoint {
                    worktree_root: worktree.to_path_buf(),
                    layout: era,
                    program: worktree.join(era.program),
                });
            }
        }
    }
    return None;
}

/// What:
///  The names of the era that marks `root`,
///  or the current era's when no plan is there.
/// Why:
///  A notice tells the user what to run,
///  and a worktree of the earlier era answers only its own program
///  and has only its own install task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layoutOf = (root: string) => (entryPoint(root)?.layout ?? LAYOUT);
/// ```
pub fn layout(root: &Path) -> Layout {
    return match entry_point(root) {
        Some(entry) => entry.layout,
        None => LAYOUT,
    };
}

/// What:
///  The policy of the unconfined setup:
///  the lookup is never run.
/// Why:
///  Tests and guard controls on disposable projects must not depend on the machine's toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolveDisabled: ToolchainPolicy = () => ({ kind: 'disabled' });
/// ```
pub fn resolve_disabled(_request: &ToolchainRequest) -> ToolchainState {
    return ToolchainState::Disabled;
}

/// What:
///  The production policy:
///  run the worktree's own program link in the sandbox,
/// and read what it says.
/// Why:
///  The program is found by the worktree's own path,
///  so no program of the machine is looked up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolveConfined: ToolchainPolicy = request => resolveWith(request, runConfined);
/// ```
pub fn resolve_confined(request: &ToolchainRequest) -> ToolchainState {
    let runner = ConfinedRunner {
        request,
    };
    return resolve_with(request, &runner);
}

/// What:
///  A message for a run that did not succeed.
/// Why:
///  An empty standard error still needs words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failure(completed: Completed, commandLine: string): Failed
/// ```
fn failure(
    completed: &command::Completed,
    command_line: &str,
) -> Failed {
    let message = parse::message(&completed.stderr);
    if message.is_empty() {
        return Failed {
            message: format!(
                "`{command_line}` ended with {} and printed no message",
                completed.status
            ),
        };
    }
    return Failed {
        message,
    };
}

/// What:
///  Ask the toolchain about a project with `runner`.
///  `&dyn Runner` is a borrowed value that makes one run.
/// Why:
///  The decision logic is the same for the sandboxed run and a test double:
///  the plan file at or above the project root is what makes the folder a
///  toolchain project,
///  and the program's answer is the tool directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveWith(request: ToolchainRequest, runner: Runner): ToolchainState
/// ```
pub fn resolve_with(
    request: &ToolchainRequest,
    runner: &dyn Runner,
) -> ToolchainState {
    let Some(entry) = entry_point(&request.project_root) else {
        tracing::debug!(
            root = %request.project_root.display(),
            "no toolchain entry point at or above the project; servers are looked up on PATH"
        );
        return ToolchainState::Unused("the project has no toolchain plan".to_string());
    };
    let started = Instant::now();
    let command_line = entry.layout.command_line;
    // A plan without the program link means nothing is installed in this worktree yet;
    //  a dangling link counts as missing.
    if !entry.program.is_file() {
        tracing::warn!(
            program = %entry.program.display(),
            "the worktree has a toolchain plan but no program link; the toolchain is not installed"
        );
        return ToolchainState::Failed(Failed {
            message: format!(
                "`{command_line}` cannot run: {} does not exist, so the toolchain is not installed in this worktree yet",
                entry.program.display()
            ),
        });
    }
    // The program is named by the worktree's own link path,
    //  never by the file behind it:
    //  the launcher that the link reaches learns the tree from the path it was started under.
    let invocation = command::Invocation {
        program: entry.program.clone(),
        arguments: ARGUMENTS.iter().copied().map(String::from).collect(),
        directory: request.project_root.clone(),
    };
    let done = match runner.run(&invocation, TIME_LIMIT) {
        Ok(done) => done,
        Err(command::RunFailure::Refused(reason)) => {
            tracing::warn!(%reason, "the toolchain lookup is not run: the sandbox is not available");
            return ToolchainState::Unused(reason);
        }
        Err(command::RunFailure::Failed(reason)) => {
            tracing::warn!(%reason, "the toolchain lookup could not serve the project");
            return ToolchainState::Failed(Failed {
                message: format!("`{command_line}` {reason}"),
            });
        }
    };
    if !done.success {
        let failed = failure(&done, command_line);
        tracing::warn!(status = %done.status, message = %failed.message, "the toolchain lookup could not serve the project");
        return ToolchainState::Failed(failed);
    }
    let directories = match parse::bin_paths(&done.stdout) {
        Ok(directories) => directories,
        Err(reason) => {
            tracing::warn!(%reason, "the toolchain lookup printed an answer that cannot be read");
            return ToolchainState::Failed(Failed {
                message: reason,
            });
        }
    };
    let warnings = parse::message(&done.stderr);
    tracing::info!(
        directories = directories.len(),
        elapsed_ms = started.elapsed().as_millis(),
        "the toolchain provides tool directories for the project"
    );
    return ToolchainState::Provided(Provided {
        directories,
        warnings,
    });
}

/// What:
///  Whether the state should be resolved again now.
///  `age` is the time since the last resolution;
///  `server_missing` says a server of the language being displayed was not found.
/// Why:
///  A failure may have been fixed (the user provisioned the toolchain),
///  and a missing server may have been installed.
///  A project the toolchain does not serve stays as it is until the application restarts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const due = (state: ToolchainState, ageMs: number, serverMissing: boolean) => ...
/// ```
pub fn due(
    state: &ToolchainState,
    age: Duration,
    server_missing: bool,
) -> bool {
    return match state {
        ToolchainState::Failed(_) => age >= RETRY_AFTER,
        ToolchainState::Provided(_) => server_missing && age >= RETRY_AFTER,
        ToolchainState::Disabled | ToolchainState::Unused(_) => false,
    };
}

/// Resolution against a double that answers like the entry point,
///  the notice text,
///  and the retry rule.
#[cfg(test)]
#[path = "toolchain_tests.rs"]
mod tests;
