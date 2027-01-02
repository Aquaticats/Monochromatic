//! What:
//!     Answers `mvm shutdown`:
//!     asks the account's server to end,
//!     says in one line that it ends,
//!     or says that none runs and succeeds,
//!     and refuses words that have no meaning for the command.
//! Why:
//!     A person ends the server of this account with one word,
//!     and the server finishes any command it is running,
//!     takes no new one and then ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shutdown-command.ts: refusalOfGlobalWords(...), answerShutdown(...)
//! ```

/// Import the message type of a command that answered with streams or asked for a hand-over.
/// What:
///     `SizesAnswer` carries the lines and status of an answer,
///     or the wish to hand the call to today's program.
/// Why:
///     The command dispatcher converts this into its general answer type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SizesAnswer } from './answer-of-a-command.js';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the shared server build,
/// the account address name and the wait bound.
/// What:
///     `build_of` builds the identity the server compares,
///     `SERVER_PROGRAM_NAME` is the program name folded into the account address,
///     and `SERVER_WAIT` bounds the connect and the answer.
/// Why:
///     The shutdown client must speak to the same server address and build the same way as the listing client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM_NAME, SERVER_WAIT, buildOf } from './server-client-answer.js';
/// ```
use crate::answering_commands::server_client_answer::{
    SERVER_PROGRAM_NAME,
    SERVER_WAIT,
    build_of,
};

/// Import the call that asks a running server to end.
/// What:
///     `ask_the_server_to_end` sends the shared three-field request to end within a bound.
///     Its sibling is `connect_or_start`,
/// which returns a connection to the server.
/// Why:
///     The server-life library hears this request even when every place of the server is taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askTheServerToEnd } from 'monochromatic-server-life';
/// ```
use monochromatic_server_life::ask_the_server_to_end;

/// Import the connection library's account address and bounded connect.
/// What:
///     `address_of_this_login` builds the server's address from this login's runtime folder,
///     and `connect` says whether a server answers there within a bound.
/// Why:
///     A connect that finds nothing tells "no server runs" apart from a server that refused the request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressOfThisLogin, connect } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    address_of_this_login,
    connect,
};

/// Import who asked for this command.
/// What:
///     `WhoAsked` holds the caller's environment,
///     from which the test build identity is read.
/// Why:
///     The build identity must match the server's,
/// so a test can name it through the caller's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WhoAsked } from '@monochromatic-dev/who-asked-for-a-command';
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the error kind of a refused connection.
/// What:
///     `std::io::ErrorKind` names classes of system failures,
///     such as `ConnectionRefused` when nothing listens at the address.
/// Why:
///     A refused connection with no server behind it is the success case that says no server runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: error.code === 'ECONNREFUSED'.
/// ```
use std::io::ErrorKind;

/// What the command prints when the server accepted the end and will end.
/// What:
///     `ENDS_LINE` is the one line naming that the server ends,
///     takes no new command and waits for any command it is running.
/// Why:
///     A reader learns from one line that the server ends and what it waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENDS_LINE = 'mvm: the server ends: it takes no new command and waits for any command it is running to finish';
/// ```
pub(crate) const ENDS_LINE: &str =
    "mvm: the server ends: it takes no new command and waits for any command it is running to finish";

/// What the command prints when no server is running and it succeeded.
/// What:
///     `NO_SERVER_LINE` is the one line saying no server runs for this account.
/// Why:
///     Ending nothing is not a failure,
/// and the reader learns why nothing changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_SERVER_LINE = 'mvm: no server is running for this account';
/// ```
pub(crate) const NO_SERVER_LINE: &str = "mvm: no server is running for this account";

/// The sentence refusing `--backend` beside `shutdown`.
/// What:
///     `BACKEND_REFUSAL` names the word and says why it has no meaning for this command.
/// Why:
///     The account's server serves every backend,
/// so no backend word selects anything here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BACKEND_REFUSAL = '--backend has no meaning for shutdown: shutdown ends the server of this account, which serves every backend';
/// ```
pub(crate) const BACKEND_REFUSAL: &str =
    "--backend has no meaning for shutdown: shutdown ends the server of this account, which serves every backend";

/// The sentence refusing `--host` beside `shutdown`.
/// What:
///     `HOST_REFUSAL` names the word and says why it has no meaning for this command.
/// Why:
///     The account's server belongs to this login,
/// so no host word selects anything here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_REFUSAL = '--host has no meaning for shutdown: shutdown ends the server of this account, which belongs to this login';
/// ```
pub(crate) const HOST_REFUSAL: &str =
    "--host has no meaning for shutdown: shutdown ends the server of this account, which belongs to this login";

/// Refuse a word that names a backend or a host before the `--` boundary.
/// What:
///     `refusal` reads the caller's raw words before the boundary and answers the first refusal,
///     or nothing when none of those words is present.
/// Why:
///     Both programs strip the infrastructure words before their parsers,
///     so this check is what refuses them in words for `shutdown`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalOfGlobalWords(rawWords: string[], boundary: number): string | undefined { ... }
/// ```
pub(crate) fn refusal(
    raw_words: &[String],
    boundary: usize,
) -> Option<String> {
    // What: the slice of raw words before the `--` boundary.
    // Why:  words after `--` belong to the machine's command and not to this program's flags.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = rawWords.slice(0, boundary);
    // ```
    let end: usize = boundary.min(raw_words.len());
    for word in raw_words[..end].iter() {
        // What: `word == "--backend"` or its inline form `--backend=...` names a backend word.
        // Why:  a backend word has no meaning for shutdown and is refused in words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (word === '--backend' || word.startsWith('--backend=')) return BACKEND_REFUSAL;
        // ```
        if word == "--backend" || word.starts_with("--backend=") {
            return Some(BACKEND_REFUSAL.to_owned());
        }
        // What: `word == "--host"` or its inline form `--host=...` names a host word.
        // Why:  a host word has no meaning for shutdown and is refused in words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (word === '--host' || word.startsWith('--host=')) return HOST_REFUSAL;
        // ```
        if word == "--host" || word.starts_with("--host=") {
            return Some(HOST_REFUSAL.to_owned());
        }
    }
    // What: `None` says no word before the boundary has no meaning for shutdown.
    // Why:  the command then asks the server to end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// Answer `mvm shutdown` from the account's server state.
/// What:
///     `answer` connects once to see whether a server is there,
///     asks it to end through the shared request,
///     and answers the one line and status of each case.
/// Why:
///     The command ends the server when one runs,
///     says so when none runs and succeeds,
///     and reports any other failure in one line on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerShutdown(who: WhoAsked): SizesAnswer { ... }
/// ```
pub(crate) fn answer(who: &WhoAsked) -> SizesAnswer {
    // What: the executable's own path, from which the build identity is made.
    // Why:  the server compares the build it started with the one this client sends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = fs.realpathSync('/proc/self/exe');
    // ```
    let executable: Result<std::path::PathBuf, std::io::Error> = std::env::current_exe();
    let Ok(executable_path) = executable else {
        return failure("mvm: shutdown could not read its own executable to name its build");
    };
    // What: `build_of` answers the build message this program has, or nothing when it cannot be read.
    // Why:  sending a different build makes a running server give way, which still ends it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const build = buildOf(executable, who) ?? fail();
    // ```
    let Some(build) = build_of(executable_path.as_path(), who) else {
        return failure("mvm: shutdown could not read its own executable to name its build");
    };
    // What: the account's server address, or a failure when no runtime folder names one.
    // Why:  with no address no server can run for this login, so the command says so and succeeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = addressOfThisLogin('mvm') ?? return noServer();
    // ```
    let Ok(address) = address_of_this_login(SERVER_PROGRAM_NAME) else {
        return no_server();
    };
    // What: one bounded connect to learn whether any server answers at that address.
    // Why:  a refused connect with no server behind it is the no-server case, which succeeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { const probe = connect(address, SERVER_WAIT); probe.close(); } catch (error) { if (refused) return noServer(); }
    // ```
    match connect(&address, SERVER_WAIT) {
        Ok(connection) => {
            // What: `drop(connection)` closes the probe with no first message.
            // Why:  a server treats a closed probe as no request and goes on serving.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // connection.destroy();
            // ```
            drop(connection);
        }
        Err(error) if error.kind() == ErrorKind::ConnectionRefused => return no_server(),
        Err(_) => {}
    }
    // What: `ask_the_server_to_end` sends the shared request to end within the bound.
    // Why:  the server hears it even when every place is taken and begins its end after its work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { askTheServerToEnd(address, build, SERVER_WAIT); return ended(); } catch (error) { ... }
    // ```
    match ask_the_server_to_end(&address, &build, SERVER_WAIT) {
        Ok(()) => ended(),
        // What: a refused connection here means the server gave way or began ending meanwhile.
        // Why:  either way it takes no new command and ends, which is what this command asks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.kind === 'ConnectionRefused') return ended();
        // ```
        Err(error) if error.kind() == ErrorKind::ConnectionRefused => ended(),
        Err(error) => failure(
            format!("mvm: could not ask the server to end: {error}").as_str(),
        ),
    }
}

/// Wrap the one line of a server that accepted the end as this command's answer.
/// What:
///     `ended` answers status zero with `ENDS_LINE` and a trailing newline on standard output.
/// Why:
///     The reader sees one line saying the server ends and what it waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = () => ({ kind: 'answered', stdout: `${ENDS_LINE}\n`, stderr: '', status: 0 });
/// ```
fn ended() -> SizesAnswer {
    // What: `SizesAnswer::Answered` carries standard output, standard error and the exit status.
    // Why:  the dispatcher prints the line and exits zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'answered', stdout: `${ENDS_LINE}\n`, stderr: '', status: 0 };
    // ```
    return SizesAnswer::Answered {
        stdout: format!("{ENDS_LINE}\n"),
        stderr: String::new(),
        status: 0,
    };
}

/// Wrap the one line of no running server as this command's answer.
/// What:
///     `no_server` answers status zero with `NO_SERVER_LINE` and a trailing newline on standard output.
/// Why:
///     Ending nothing is not an error and the reader learns no server runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noServer = () => ({ kind: 'answered', stdout: `${NO_SERVER_LINE}\n`, stderr: '', status: 0 });
/// ```
fn no_server() -> SizesAnswer {
    // What: `SizesAnswer::Answered` with the no-server line on standard output.
    // Why:  the dispatcher prints it and exits zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'answered', stdout: `${NO_SERVER_LINE}\n`, stderr: '', status: 0 };
    // ```
    return SizesAnswer::Answered {
        stdout: format!("{NO_SERVER_LINE}\n"),
        stderr: String::new(),
        status: 0,
    };
}

/// Wrap one failure line as this command's answer.
/// What:
///     `failure` answers status one with the line on standard error and nothing on standard output.
/// Why:
///     A failure of another kind is reported in one line and ends nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failure = (line: string) => ({ kind: 'answered', stdout: '', stderr: `${line}\n`, status: 1 });
/// ```
fn failure(line: &str) -> SizesAnswer {
    // What: `format!("{line}\n")` adds the line ending the dispatcher writes verbatim.
    // Why:  the one line ends before the process ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'answered', stdout: '', stderr: `${line}\n`, status: 1 };
    // ```
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("{line}\n"),
        status: 1,
    };
}
