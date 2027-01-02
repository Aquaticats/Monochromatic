//! The build of the gate's program running beside the making of the machine,
//! and the running of it in this process.

/// Import the owned path type.
///
/// What:
///     `PathBuf` is an owned filesystem path;
///     its sibling `Path` is a borrowed one that cannot move into a thread.
/// Why:
///     The thread outlives the call that starts it,
///     so it owns its folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Folder = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the handle of a started thread.
///
/// What:
///     `JoinHandle<T>` is the ticket for a thread that answers a `T`.
/// Why:
///     The gate asks for the answer only when the machine is ready.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Handle<T> = Promise<T>;
/// ```
use std::thread::JoinHandle;

/// Import the locked toolchain's folder reader.
use crate::gate_arguments_clippy_toolchain::gate_clippy_toolchain;
/// Import the bounded command runner and its request.
use crate::remote_prepare_gate_command::{
    GateCommandRequest,
    GateCommandRunner,
    PlainGateCommands,
};
/// Import the build itself.
use crate::remote_ready_program_build::{
    PROGRAM_CRATE_FOLDER,
    ReadyProgram,
    ReadyProgramInputs,
    ready_program_of,
};
/// Import the plain Git the tree is asked with.
use git_policy_rented_try::rented_commit_git_query::PlainGit;

/// How long removing an abandoned build container may take.
const REMOVE_DEADLINE_MILLISECONDS: u64 = 60_000;

/// What starts a build of the gate's program.
/// The gate's machine operations carry it,
/// so a test stands in for it as for every other command.
pub trait StartsProgramBuild {
    /// Start building the program of the tree at `root`,
    /// for the commit the gate checks.
    fn start_the_program_build(
        &self,
        root: &Path,
        checked_commit: Option<&str>,
    ) -> Box<dyn RunningProgramBuild>;
}

/// A build of the gate's program that is under way.
pub trait RunningProgramBuild {
    /// Wait for it to end and answer what it came to.
    fn wait(&mut self) -> ReadyProgram;
}

/// The thread's answer,
/// absent when it panicked.
fn joined(handle: JoinHandle<ReadyProgram>) -> Option<ReadyProgram> {
    return handle.join().ok();
}

/// What a thread that panicked leaves.
fn ended_without_an_answer() -> ReadyProgram {
    return ReadyProgram::NotBuilt {
        reason: String::from("the thread building it ended without an answer"),
        build_seconds: 0,
    };
}

/// The build in a thread of this process.
struct ThreadProgramBuild {
    /// Taken by the one `wait`.
    handle: Option<JoinHandle<ReadyProgram>>,
    /// The build container,
    /// removed when nobody waits for it.
    container_name: String,
}

/// Waiting joins the thread.
impl RunningProgramBuild for ThreadProgramBuild {
    /// Answer what the thread came to,
    /// or that it ended without an answer.
    fn wait(&mut self) -> ReadyProgram {
        let answer: Option<ReadyProgram> = self.handle.take().and_then(joined);
        return answer.unwrap_or_else(ended_without_an_answer);
    }
}

/// A build nobody waited for is stopped.
impl Drop for ThreadProgramBuild {
    /// Remove the build container of a call that ended early.
    fn drop(&mut self) {
        // A call that ends early leaves no build container running.
        if self.handle.is_none() {
            return;
        }
        let words: Vec<String> = [
            "rm",
            "--force",
            "--ignore",
            "--time=0",
            self.container_name.as_str(),
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let _removed = PlainGateCommands::new().run_gate(&GateCommandRequest {
            program: "podman",
            args: &words,
            deadline_milliseconds: REMOVE_DEADLINE_MILLISECONDS,
            working_directory: None,
            environment_additions: &[],
            environment_removals: &[],
        });
    }
}

/// Cargo's home of this account.
fn cargo_home_of_this_process() -> PathBuf {
    if let Some(set) = std::env::var_os("CARGO_HOME") {
        return PathBuf::from(set);
    }
    return PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cargo");
}

/// Start building the program of the tree at `root` in a thread.
pub fn start_the_program_build_here(
    root: PathBuf,
    checked_commit: Option<String>,
) -> Box<dyn RunningProgramBuild> {
    // One build for a process, so its number keeps two gates' containers apart.
    let container_name: String = format!("git-policy-rented-program-build-{}", std::process::id());
    let name: String = container_name.clone();
    let cargo_home: PathBuf = cargo_home_of_this_process();
    let handle: JoinHandle<ReadyProgram> = std::thread::spawn(move || {
        let crate_folder: PathBuf = root.join(PROGRAM_CRATE_FOLDER);
        let toolchain = match gate_clippy_toolchain(&crate_folder.to_string_lossy(), None) {
            Ok(found) => found,
            Err(error) => {
                return ReadyProgram::NotBuilt {
                    reason: format!("the locked Rust toolchain cannot be had: {error}"),
                    build_seconds: 0,
                };
            }
        };
        return ready_program_of(
            &PlainGit::new(),
            &mut PlainGateCommands::new(),
            &ReadyProgramInputs {
                root: root.as_path(),
                checked_commit: checked_commit.as_deref(),
                cargo_home: cargo_home.as_path(),
                toolchain_sysroot: toolchain.sysroot.as_str(),
                container_name: name.as_str(),
            },
        );
    });
    return Box::new(ThreadProgramBuild {
        handle: Some(handle),
        container_name,
    });
}
