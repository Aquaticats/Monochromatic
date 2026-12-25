//! What:
//!  What starting a worktree's service needs,
//!  and what one call to the start came to.
//! Why:
//!  The start itself reads these two types and nothing else reads them,
//!  and one file holds them because the start's own file is at the repository linter's line bound
//!  (`rust/max-lines`):
//!  the address,
//!  the folder the instance's files sit in,
//!  the instance,
//!  the worktree's Git directory,
//!  the journal,
//!  the real Git and the program are the whole of what a start is handed,
//!  and the three answers are the whole of what it gives back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ServerToStart = { address, directory, runtimeDir, instance, gitDir, journal, git, program };
//! type StartAttempt = 'greeted' | 'another-command-starts-it' | { didNotGreet: string };
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_log_file_of_an_instance as log_file;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
/// What:
///  `BackgroundServer` is what the program library's start of a server is handed,
///  and `argument` and `text_argument` keep a path and a word apart.
/// Why:
///  The start itself stands in that library,
///  which knows nothing of Git,
///  so this file turns what a commit service needs into what any server needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type BackgroundServer, argument, textArgument } from 'monochromatic-starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::{
    BackgroundServer,
    argument,
    text_argument,
};
use std::path::PathBuf;

/// The ending of the marker the one command that starts a worktree's service creates.
pub(crate) const STARTER_MARKER_ENDING: &str = ".starting";

/// What one call to `start` came to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StartAttempt {
    /// The service answered,
    /// either before this call started anything or once it had.
    Greeted,
    /// Another command of this worktree holds the starter marker,
    /// or holds the address,
    /// so this one waits for the service that command is starting.
    AnotherCommandStartsIt,
    /// This command started the service and it sent no greeting within the wait;
    /// the file the service's output went to.
    DidNotGreet(PathBuf),
}

/// What one start needs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServerToStart {
    /// What:
    ///  Where the service listens:
    ///  a socket file when the runtime directory's path fits one address,
    ///  and the kernel's own name for it when it does not (`service_address_of_a_worktree.rs`).
    /// Why:
    ///  A runtime directory is the person's to choose,
    ///  and a path too long for a socket address made every commit in it fail where real Git made the commit.
    pub address: Bind,
    /// What:
    ///  The folder the instance's own files sit in:
    ///  its log,
    ///  the marker of the command that starts it,
    ///  and the address itself when it is a file.
    /// Why:
    ///  They are files beside the socket's name,
    ///  and an address the kernel names has no file there at all,
    ///  so the folder is what they are made in either way.
    pub directory: PathBuf,
    /// What:
    ///  The runtime directory this command found or fell back to.
    /// Why:
    ///  The note that names an instance's worktree lives under the runtime directory,
    ///  where the sweep of removed worktrees reads it.
    pub runtime_dir: PathBuf,
    /// The worktree's instance name,
    /// which names its files beside the socket.
    pub instance: String,
    /// What:
    ///  The worktree's own Git directory.
    /// Why:
    ///  The note that names the worktree of an instance is written before a server is started,
    ///  and that note is what tells a service whose service it is and what the sweep of a removed worktree reads:
    ///  without it a first start maps its worktree to nothing,
    ///  never asks again,
    ///  and a service of a removed worktree listens until its idle exit.
    pub git_dir: PathBuf,
    /// The folder the service keeps its journal in.
    pub journal: PathBuf,
    /// The real Git the service runs.
    pub git: PathBuf,
    /// The wrapper's own executable,
    /// which is the service's program too.
    pub program: PathBuf,
    /// What:
    ///  The manager's own client program this command may ask for a scope,
    ///  and nothing when the base starts the server itself.
    /// Why:
    ///  The decision belongs where the environment is read
    ///  (`service_host_of_a_worktree.rs`'s `manager_of_this_session`),
    ///  and a start must not read it again:
    ///  a control hands in the answer it pins,
    ///  and every failure of the ask falls through to the plain start.
    pub manager: Option<PathBuf>,
}

impl ServerToStart {
    /// The folder the instance's files sit in.
    pub(crate) fn directory(&self) -> PathBuf {
        return self.directory.clone();
    }

    /// The file the service's output is appended to.
    pub(crate) fn log(&self) -> PathBuf {
        return log_file::path(self.directory().as_path(), self.instance.as_str());
    }

    /// The marker the one starting command holds.
    pub fn starter_marker(&self) -> PathBuf {
        return self
            .directory()
            .join(format!("{}{STARTER_MARKER_ENDING}", self.instance));
    }

    /// What:
    ///  The words the service's mode is started with.
    /// Why:
    ///  The address is given,
    ///  never inherited:
    ///  nothing hands this process a socket,
    ///  so the two words that name it are the address itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// server.arguments() // ['monochromatic-git-policy-cli', 'service', 'run', '--path', path, '--journal', journal, '--git', git, '--instance', instance]
    /// ```
    pub(crate) fn arguments(&self) -> Vec<std::ffi::OsString> {
        // The three words that select the service mode, then the ones it needs to serve this worktree.
        let mut words: Vec<std::ffi::OsString> = vec![
            text_argument("monochromatic-git-policy-cli"),
            text_argument("service"),
            text_argument("run"),
        ];
        match &self.address {
            Bind::Path(path) => {
                words.push(text_argument("--path"));
                words.push(argument(path.as_path()));
            }
            Bind::Abstract(name) => {
                words.push(text_argument("--abstract"));
                words.push(text_argument(name.as_str()));
            }
            // A server this command starts is given its address; it is never handed a descriptor, and the service refuses an
            // address it was told nothing about.
            Bind::Inherited => {}
        }
        words.extend(vec![
            text_argument("--log"),
            argument(self.log().as_path()),
            text_argument("--journal"),
            argument(self.journal.as_path()),
            text_argument("--git"),
            argument(self.git.as_path()),
            text_argument("--instance"),
            text_argument(self.instance.as_str()),
        ]);
        return words;
    }

    /// What:
    ///  This start as the program library takes it:
    ///  the program,
    ///  the service's words,
    ///  the log beside the socket and the manager this command may ask.
    /// Why:
    ///  The library starts any server,
    ///  so the facts only a commit service has stay here,
    ///  and reach it as the words and the log file made from them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// server.backgroundServer() // { program, arguments: server.arguments(), log: server.log(), manager }
    /// ```
    pub(crate) fn background_server(&self) -> BackgroundServer {
        return BackgroundServer {
            program: self.program.clone(),
            arguments: self.arguments(),
            log: self.log(),
            manager: self.manager.clone(),
        };
    }
}

/// Controls of what a start hands the program library stay out of the release executable.
#[cfg(test)]
#[path = "service_server_start_what_a_start_needs_tests.rs"]
mod tests;
