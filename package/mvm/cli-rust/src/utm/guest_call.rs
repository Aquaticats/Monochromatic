//! What:
//!     Runs one command in a Linux guest on the Mac over `ssh`,
//!     giving `ssh` today's jump and key arguments and one shell line,
//!     and answers what `ssh` printed and its status.
//! Why:
//!     Today's program reaches a Linux guest with `-J <alias>`,
//!     the machine's key and mvm's guest account,
//!     and `ssh`'s own exit status and streams come back unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/utm-ssh.ts and utm-ssh-keys.ts
//! ```

/// Import the shell-line builder shared with every backend's exec.
/// What:
///     `shell_line_from_words` turns the caller's words into one line a POSIX shell reads,
///     leaving one word whole and quoting several.
///     Its sibling is today's `shellLineFromWords` with a Windows join.
/// Why:
///     The guest's shell reads the same line from this program as from today's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellLineFromWords } from './exec-shell.ts';
/// ```
use crate::reading_words_and_printing::shell_line_from_exec_words::shell_line_from_words;

/// Import the finished program answer.
/// What:
///     `run_program` starts one executable with its words and an optional deadline,
///     and `ProgramAnswer` holds its status and streams.
///     Its sibling is the streaming runner that forwards bytes while the program runs.
/// Why:
///     An `ssh` call is waited for with today's host deadline and both streams kept whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommandKeepingItsOutput } from './backend/running-a-command-keeping-its-output.ts';
/// ```
/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and working folder.
///     Its sibling is this process's own value for other providers not moved yet.
/// Why:
///     The guest ssh call starts with the environment and folder of who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the shared program runner for who asked and its answer type.
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::{
    ProgramAnswer,
    run_program_for,
};

/// Account the base image's cloud-init creates in every guest,
/// copied from `UTM_GUEST_USER` in `package/mvm/cli/src/backend/utm/utm-ssh-keys.ts:27`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UTM_GUEST_USER = 'mvm';
/// ```
const UTM_GUEST_USER: &str = "mvm";

/// Exit status `ssh` reports when it could not be started,
/// copied from `answer.status ?? 255` in `package/mvm/cli/src/backend/utm/utm-ssh.ts:74`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = answer.status ?? 255;
/// ```
const NO_STATUS_EXIT_CODE: i32 = 255;

/// What running one guest command came to.
/// What:
///     `GuestAnswer` holds the guest command's streams and status.
///     Its sibling is today's `ExecResult` from the guest SSH call.
/// Why:
///     Today's command line prints both streams and exits with the guest command's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExecResult = { stdout: string; stderr: string; exitCode: number };
/// ```
pub(crate) struct GuestAnswer {
    /// Everything the guest command wrote on standard output.
    pub(crate) stdout: String,
    /// Everything it wrote on standard error.
    pub(crate) stderr: String,
    /// Exit status the guest command reported.
    pub(crate) exit_code: i32,
}

/// Build `ssh`'s arguments for one command in a guest,
/// through the Mac's alias.
/// What:
///     `fn guest_ssh_args` answers today's arguments after `ssh`'s own:
///     the key,
///     the jump host,
///     the batch-mode,
///     host-key and known-hosts options,
///     the connect timeout,
///     the guest account and address,
///     and the shell line.
///     Its sibling is today's `guestSshArgs`.
/// Why:
///     The Mac forwards the connection and the guest checks the machine's own key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guestSshArgs = ({ address, alias, command, keyPath }) => ['-i', keyPath, '-J', alias, '-o', 'BatchMode=yes', '-o', 'StrictHostKeyChecking=no', '-o', 'UserKnownHostsFile=/dev/null', '-o', 'ConnectTimeout=10', '-l', UTM_GUEST_USER, address, command];
/// ```
fn guest_ssh_args(
    address: &str,
    alias: &str,
    command: &str,
    key_path: &str,
) -> Vec<String> {
    return vec![
        String::from("-i"),
        key_path.to_owned(),
        String::from("-J"),
        alias.to_owned(),
        String::from("-o"),
        String::from("BatchMode=yes"),
        String::from("-o"),
        String::from("StrictHostKeyChecking=no"),
        String::from("-o"),
        String::from("UserKnownHostsFile=/dev/null"),
        String::from("-o"),
        String::from("ConnectTimeout=10"),
        String::from("-l"),
        String::from(UTM_GUEST_USER),
        address.to_owned(),
        command.to_owned(),
    ];
}

/// Run one command in a guest over SSH.
/// What:
///     `pub(crate) fn run_guest_command` builds today's line from the caller's words,
///     starts the configured guest `ssh` command with today's arguments and the host deadline,
///     and answers its status and streams,
///     or status 255 and empty streams when the command cannot start.
///     Its sibling is today's `utmGuestExec` with input at its end.
/// Why:
///     A guest whose address answers not and a command that fails both keep their words and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function utmGuestExec({ address, alias, keyPath, words }) { const [program, ...leading] = utmSshCommand(); try { const answer = await runCommandKeepingItsOutput({ args: [...leading, ...guestSshArgs(...)], executable: program }); return { exitCode: answer.status ?? 255, stderr: answer.stderr, stdout: answer.stdout }; } catch (error) { if (isMissingExecutable(error)) return { exitCode: 255, stderr: '', stdout: '' }; throw error; } }
/// ```
pub(crate) fn run_guest_command(
    who: &WhoAsked,
    executable: &str,
    leading: &[String],
    alias: &str,
    address: &str,
    key_path: &str,
    words: &[String],
    deadline_ms: u64,
) -> Result<GuestAnswer, std::io::Error> {
    let line: String = shell_line_from_words(words);
    let args: Vec<String> = guest_ssh_args(address, alias, line.as_str(), key_path);
    let mut borrowed: Vec<&str> = Vec::with_capacity(args.len());
    for word in args.iter() {
        borrowed.push(word.as_str());
    }
    let answer: ProgramAnswer = match run_program_for(
        who,
        executable,
        leading,
        borrowed.as_slice(),
        &[],
        Option::None,
        Some(deadline_ms),
    ) {
        Ok(found) => found,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(GuestAnswer {
                    stdout: String::new(),
                    stderr: String::new(),
                    exit_code: NO_STATUS_EXIT_CODE,
                });
            }
            return Err(error);
        }
    };
    return Ok(GuestAnswer {
        stdout: answer.stdout,
        stderr: answer.stderr,
        exit_code: answer.status.unwrap_or(NO_STATUS_EXIT_CODE),
    });
}
