//! What:
//!     `mvm` hands every command line to today's TypeScript program in this checkout,
//!     unchanged and with nothing printed by the wrapper itself.
//! Why:
//!     The first part of step two of `doc/planning/mvm-in-rust.md`:
//!     the Rust program becomes the command while the TypeScript still does all the work.
//!     Reading the command line,
//!     printing the help and the refusals are its own before Node starts.
//!
//!     On Unix `exec` replaces this process with Node,
//!     so arguments, streams, working folder, environment, exit status and signals all pass through.
//!     On every other system the program refuses with one message.
//!
//! The source folders,
//! lowest first:
//!
//! - `files_and_records_of_this_computer`
//! - `reading_words_and_printing`
//! - `ending_a_started_program`
//! - `ending_this_process`
//! - `starting_programs_and_ssh`
//! - `prices_and_sizes`
//! - `checking_and_wording_a_destroy`
//! - `answering_host_commands`
//! - `aws`
//! - `beam`
//! - `gcloud`
//! - `hyper_v`
//! - `libvirt`
//! - `podman`
//! - `utm`
//! - `windows_sandbox`
//! - `answering_commands`

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Holds this computer's files,
/// clock,
/// cache folders,
/// kept records,
/// hosts file and random bytes.
#[cfg(unix)]
mod files_and_records_of_this_computer;

/// Reads command words,
/// masks provider text and prints listing rows,
/// warnings and the answer shape of a command.
#[cfg(unix)]
mod reading_words_and_printing;

/// Ends a started program the one way every command shares,
/// when a deadline passes or an ending signal came.
#[cfg(unix)]
mod ending_a_started_program;

/// Names an ending signal and ends this program by the signal that asked it to end.
#[cfg(unix)]
mod ending_this_process;

/// Starts programs with deadlines and streams output,
/// runs SSH calls and reads the notes of a host.
#[cfg(unix)]
mod starting_programs_and_ssh;

/// Holds the shared sizes settings and the floors a size listing reads.
#[cfg(unix)]
mod prices_and_sizes;

/// Holds the shared destroy checks,
/// destroy lines and machine-name rules.
#[cfg(unix)]
mod checking_and_wording_a_destroy;

/// Answers the host backends' list and destroy calls from hosts,
/// notes and SSH.
#[cfg(unix)]
mod answering_host_commands;

/// Answers the Amazon commands and talks to Amazon EC2 over HTTPS.
#[cfg(unix)]
mod aws;

/// Answers the Beam commands and runs the Beam CLI.
#[cfg(unix)]
mod beam;

/// Answers the Google Cloud commands and talks to Compute Engine over HTTPS and SSH.
#[cfg(unix)]
mod gcloud;

/// Answers the Hyper-V commands and runs them on Windows hosts over SSH and PowerShell.
#[cfg(unix)]
mod hyper_v;

/// Answers the libvirt commands and runs virsh and the guest agent.
#[cfg(unix)]
mod libvirt;

/// Answers the Podman commands and runs Podman.
#[cfg(unix)]
mod podman;

/// Answers the UTM commands and runs them on a Mac over SSH.
#[cfg(unix)]
mod utm;

/// Answers the Windows Sandbox commands and runs their tasks on a Windows host.
#[cfg(unix)]
mod windows_sandbox;

/// Reads a command line,
/// chooses the backend that answers it and hands other calls to today's program.
#[cfg(unix)]
mod answering_commands;

/// Import who asked for this command.
/// What:
///     `WhoAsked` owns this process's words,
/// environment,
/// working folder,
/// home,
/// streams and ending wish.
///     Its sibling `WhoAskedParts` builds one for a server or a test.
/// Why:
///     `main` makes the process's value once and the dispatcher hands it to every provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
#[cfg(unix)]
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the borrowed open-file view of the process's streams.
/// What:
///     `AsFd::as_fd` lends a standard stream as the open file the server can receive.
///     Its sibling `AsRawFd` gives only its number.
/// Why:
///     The client hands its open output and error to the server through the connection library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.stdout.fd and process.stderr.fd.
/// ```
#[cfg(unix)]
use std::os::fd::AsFd as _;

/// Hand every argument to today's TypeScript program,
/// or print one refusal and exit nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // if handOver fails, print the message and set the exit status to 1; on success exec replaces this process.
/// ```
#[cfg(unix)]
fn main() {
    // What:     this process's words, environment, folder, home, streams and ending wish.
    // Why:      every answer reads who asked from this one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const who = WhoAsked.ofThisProcess();
    // ```
    let who: WhoAsked = WhoAsked::of_this_process();
    // What: whether this process was started as the account's server.
    // Why:  the same built program runs the server loop when the internal server word is first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.argv[2] === SERVER_ARGUMENT) { runServer(who, process.execPath); return; }
    // ```
    if let Some(argument) = std::env::args_os().nth(1)
        && answering_commands::server_client_answer::is_server_argument(argument.as_os_str())
    {
        let executable = std::env::current_exe();
        let served = match executable {
            Ok(path) => answering_commands::server_answer::run_server(&who, path.as_path()),
            Err(error) => Err(error),
        };
        if let Err(error) = served {
            eprintln!("mvm server: {error}");
            std::process::exit(1);
        }
        return;
    }
    // What: this process's open output and error, kept alive while the server door lends them.
    // Why:  the client hands the open files themselves to the server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = process.stdout; const error = process.stderr;
    // ```
    let output = std::io::stdout();
    let error_stream = std::io::stderr();
    // What: the server door when the switch is set and this executable can be named.
    // Why:  main owns the process's open streams; the dispatcher reads the words from who asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const streams = askedForTheServer(who) ? { output: output.fd, error: error.fd, executable: process.execPath } : undefined;
    // ```
    let server_streams = if answering_commands::server_client_answer::asked_for_the_server(&who) {
        match std::env::current_exe() {
            Ok(executable) => Some(answering_commands::server_client_answer::ClientStreams {
                output: output.as_fd(),
                error: error_stream.as_fd(),
                executable,
            }),
            Err(_) => None,
        }
    } else {
        None
    };
    // What:     ask this program to answer or hand over the command line.
    // Why:      help and refusals must answer without starting Node or reading the checkout's script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = answerCommandLineWithServer(who, streams);
    // ```
    match answering_commands::command_line_answer::answer_with_server(&who, server_streams) {
        answering_commands::command_line_answer::Answer::Help {
            error,
        } => {
            // What: `error.print()` writes clap's help to standard output with clap's colour choice.
            // Why:  a help call prints on standard output and exits zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write(answer.message); return;
            // ```
            let _ = error.print();
        }
        answering_commands::command_line_answer::Answer::Refusal {
            error,
        } => {
            // What: `error.print()` writes clap's refusal to standard error with its usage and suggestion.
            // Why:  a wrong call ends with clap's own message and status one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write(answer.message); process.exit(1);
            // ```
            let _ = error.print();
            std::process::exit(1);
        }
        answering_commands::command_line_answer::Answer::Answered {
            stdout,
            stderr,
            status,
        } => {
            // What: write the command's lines on the stream each goes to and end with its status.
            // Why:  spot-providers and scan-a-branch print today's streams and exit statuses themselves.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write(stdout); process.stderr.write(stderr); process.exit(status);
            // ```
            print!("{stdout}");
            eprint!("{stderr}");
            std::process::exit(status);
        }
        answering_commands::command_line_answer::Answer::Backend {
            sentence,
        } => {
            // What: prefix the backend sentence with `mvm: ` as today's program does.
            // Why:  the reader sees today's refusal and the call never starts Node.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(`mvm: ${sentence}`); process.exit(1);
            // ```
            eprintln!("mvm: {sentence}");
            std::process::exit(1);
        }
        answering_commands::command_line_answer::Answer::HandOver => {
            // What:     the name this program was started under and this executable's path.
            // Why:      the hand-over finds its checkout from these two facts of this program rather than of the caller.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const startedBy = process.argv[0]; const executable = process.execPath;
            // ```
            let started_by: Option<std::ffi::OsString> = std::env::args_os().next();
            let executable: Result<std::path::PathBuf, std::io::Error> = std::env::current_exe();
            // What:     `if let Err(message) = ...` runs the body only when the call answered an error.
            // Why:      On success `exec` never returns; an error is the one time this program speaks.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { handOver(); } catch (error) { console.error(error.message); process.exit(1); }
            // ```
            if let Err(message) = answering_commands::handing_over_to_the_typescript_program::run(
                &who,
                started_by.as_deref(),
                executable,
            ) {
                // `eprintln!` writes one line to standard error, as `console.error` does.
                eprintln!("{message}");
                // `std::process::exit(1)` ends this process with status 1.
                std::process::exit(1);
            }
        }
    }
}

/// Refuse on a system where `exec` does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('this wrapper hands calls over only on Unix');
/// ```
#[cfg(not(unix))]
fn main() {
    // What: `MVM_SERVER=1` asks for the account's server, which Windows does not have yet.
    // Why:  the person learns the one fact instead of the wrapper's hand-over refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.MVM_SERVER === '1') { console.error('mvm: this system has no server yet'); process.exit(1); }
    // ```
    if std::env::var_os("MVM_SERVER")
        .is_some_and(|value| return value.as_os_str() == std::ffi::OsStr::new("1"))
    {
        eprintln!("mvm: this system has no server yet");
        std::process::exit(1);
    }
    // One message names the limit and what to run instead.
    eprintln!(
        "mvm: this wrapper hands every call over only on Unix, because it replaces itself with Node using exec; on this system run `node /path/to/checkout/package/mvm/cli/src/cli.ts` with the caller's arguments"
    );
    // Nonzero status says no call was handed over.
    std::process::exit(1);
}
