//! What:
//!  A small child process that either holds a Linux abstract Unix socket or no extra socket.
//! Why:
//!  The client connection test checks `/proc/<pid>/fd` on a real process
//!  it started itself and stops it through the pipes it opened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const server = net.createServer().listen(socketPath);
//! process.stdout.write('ready\n');
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the command line parser.
/// What:
///     `Parser` builds the option struct from command line arguments.
/// Why:
///     The test starts this helper with an optional `--socket` path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import standard input reading,
/// standard output writing and error formatting.
/// What:
///     `Stdin::read_line` reads the parent's stop signal,
///     `Write` flushes the ready line,
///     and `io` carries the standard streams.
/// Why:
///     The parent waits for `ready` and ends this process by closing standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdin.resume(); process.stdout.write('ready\n');
/// ```
use std::io::{
    self,
    Write,
};
/// Import the Linux abstract socket address builder.
/// What:
///     `SocketAddrExt` builds a Linux abstract-namespace address from a name.
/// Why:
///     The workspace path is longer than the filesystem socket path limit,
///     and an abstract socket holds the same kind of `socket:` descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node binds a filesystem path; Linux also offers the abstract namespace.
/// ```
use std::os::linux::net::SocketAddrExt;
/// Import the Unix listener and address types.
/// What:
///     `UnixListener` owns one local socket descriptor while it stays in scope,
///     and `SocketAddr` is the address value passed to `bind_addr`.
/// Why:
///     A bound Unix socket gives the process one descriptor whose link starts with `socket:`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// net.createServer().listen(path, 'unix')
/// ```
use std::os::unix::net::{
    SocketAddr,
    UnixListener,
};
/// Import the process exit status type.
/// What:
///     `ExitCode` reports success or a failed bind or output write.
/// Why:
///     The parent distinguishes a ready probe from a failed start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(1);
/// ```
use std::process::ExitCode;

/// What:
///  The helper's optional Linux abstract socket name.
/// Why:
///  Omitting the option gives a live process that holds no extra socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { socket?: string }
/// ```
#[derive(Parser)]
struct Arguments {
    /// Linux abstract socket name to listen on.
    #[arg(long)]
    socket: Option<String>,
}

/// What:
///  Start the probe,
///  announce readiness and wait for standard input to end.
/// Why:
///  The parent decides both the process state and the moment it stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const server = socket ? net.createServer().listen(socket) : undefined;
/// process.stdout.write('ready\n');
/// process.stdin.resume();
/// process.stdin.on('end', () => server?.close(() => process.exit(0)));
/// ```
fn main() -> ExitCode {
    // What: Parse the optional socket path.
    // Why: The test chooses between a socket holder and a plain live process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { socket } = parseArgs(...);
    // ```
    let arguments: Arguments = Arguments::parse();
    // What: Bind the Unix socket when a path was supplied.
    // Why: A live listener keeps one socket descriptor open in this process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listener = socket === undefined ? undefined : net.createServer().listen(socket);
    // ```
    let _listener: Option<UnixListener> = match arguments.socket {
        Some(name) => match SocketAddr::from_abstract_name(name.as_bytes()) {
            Ok(address) => match UnixListener::bind_addr(&address) {
                Ok(listener) => Some(listener),
                Err(error) => {
                    // What: Report a failed bind and end nonzero.
                    // Why: The parent must not wait for a ready line from a failed start.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // process.stderr.write(String(error)); process.exit(1);
                    // ```
                    let _ = writeln!(io::stderr(), "{error}");
                    return ExitCode::from(1);
                }
            },
            Err(error) => {
                // What: Report a failed address build and end nonzero.
                // Why: An invalid abstract name is a rejected start like a failed bind.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // process.stderr.write(String(error)); process.exit(1);
                // ```
                let _ = writeln!(io::stderr(), "{error}");
                return ExitCode::from(1);
            }
        },
        None => None,
    };
    // What: Write the ready line the parent waits for.
    // Why: The process must have its socket open before the parent checks descriptors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stdout.write('ready\n');
    // ```
    if let Err(error) = writeln!(io::stdout(), "ready") {
        // What: Report a failed ready write and end nonzero.
        // Why: The parent cannot observe this process without the signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exit(1);
        // ```
        let _ = writeln!(io::stderr(), "{error}");
        return ExitCode::from(1);
    }
    // What: Flush the ready line to the pipe.
    // Why: Line buffering could otherwise delay the parent's read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node writes to a pipe immediately.
    // ```
    if let Err(error) = io::stdout().flush() {
        // What: Report a failed flush and end nonzero.
        // Why: The parent waits for the ready line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exit(1);
        // ```
        let _ = writeln!(io::stderr(), "{error}");
        return ExitCode::from(1);
    }
    // What: Wait for one line or end of standard input.
    // Why: The parent stops the child by closing its input pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stdin.resume(); process.stdin.on('end', () => process.exit(0));
    // ```
    let mut line: String = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(_) => return ExitCode::SUCCESS,
        Err(error) => {
            // What: Report a failed input read and end nonzero.
            // Why: An unexpected stream error is not the parent's stop signal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write(String(error)); process.exit(1);
            // ```
            let _ = writeln!(io::stderr(), "{error}");
            return ExitCode::from(1);
        }
    }
}
