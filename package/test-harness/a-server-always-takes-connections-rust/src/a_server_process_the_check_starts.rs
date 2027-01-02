//! What:
//!  A server process the check starts and kills when a state ends.
//! Why:
//!  A failed check must leave nothing running,
//!  and the running process id is where the open-file and thread limits are set.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const running = startServer(command);
//! ```

/// What:
///  Input and output failures.
///  Its sibling is `fmt::Error`,
///  which is only for formatting.
/// Why:
///  Starting the program and waiting for it can both fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// What:
///  Putting the child in a process group of its own.
///  Its sibling is the plain start,
///  which shares the test's group.
/// Why:
///  Killing the group catches helper processes the server started too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // detached: true in spawn options.
/// ```
use std::os::unix::process::CommandExt;
/// What:
///  The started child process.
///  Its sibling is `Command`,
///  the description it came from.
/// Why:
///  The guard kills its whole process group and reaps this child when the state ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;
/// What:
///  A program start description.
///  Its sibling is `Child`,
///  a program already started.
/// Why:
///  The caller builds it and the check starts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///  A server process started by the check and killed when this value drops.
///  Its sibling is a bare `Child`,
///  which leaves its helpers running.
/// Why:
///  Returning an error or finishing a state must leave no server process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RunningServer { child: ChildProcess; pid(): number { return this.child.pid; } }
/// ```
pub(crate) struct RunningServer {
    /// The one child process the check started.
    child: Child,
}

/// What:
///  Methods on the started server handle.
///  Its sibling is the `Drop` impl below that kills it.
/// Why:
///  The check asks the running process for its id so `prlimit` can name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // running.pid();
/// ```
impl RunningServer {
    /// What:
    ///  The process id whose running limits the check changes.
    ///  Its sibling is the child handle used only for killing and reaping.
    /// Why:
    ///  `prlimit` names the running server by its process id.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // running.pid();
    /// ```
    pub(crate) fn pid(&self) -> u32 {
        return self.child.id();
    }
}

/// What:
///  Starts `command` in a process group of its own.
///  Its sibling is `Command::spawn`,
///  which shares the test's process group.
/// Why:
///  Each state starts a fresh real server program whose limits are set on the running process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startServer(command: Command): RunningServer {
///   command.processGroup = 0;
///   return { child: command.spawn() };
/// }
/// ```
pub(crate) fn start_server(mut command: Command) -> io::Result<RunningServer> {
    command.process_group(0);
    let child: Child = command.spawn()?;
    return Ok(RunningServer {
        child,
    });
}

/// What:
///  Kills the server process group and reaps the child when the guard drops.
///  Its sibling is a plain `Child`,
///  whose drop leaves the program running.
/// Why:
///  Every state ends with the next fresh process and nothing left running,
///  also after a panicking or failing check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// server.child.kill('SIGKILL'); // plus kill process group
/// ```
impl Drop for RunningServer {
    /// Kills the process group,
    /// then kills and waits for the child.
    fn drop(&mut self) {
        // SAFETY: `killpg` sends a signal to the process group number of the child this guard started.
        let group = self.child.id() as libc::pid_t;
        let _ = unsafe { libc::killpg(group, libc::SIGKILL) };
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
