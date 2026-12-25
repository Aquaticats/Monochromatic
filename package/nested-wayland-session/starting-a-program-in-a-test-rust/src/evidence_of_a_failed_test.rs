//! What a failed test leaves for a person to see why,
//! in a folder under the checkout's `target`:
//! the program's log,
//! the compositor's log
//! and a picture of the window.
//! A session keeps all three by itself.
//! A test that starts its compositor itself holds a `PictureWhenItsTestFails` for the picture.
//!
//! CI uploads what a red window test left there
//! (`package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-window.ts`).

/// Read a stream line by line.
/// What:
///     `BufRead` is the trait that gives a buffered stream `read_line`.
/// Why:
///     The compositor answers one line for each command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline';
/// ```
use std::io::BufRead;
/// Read a stream in blocks.
/// What:
///     `BufReader` wraps a stream and keeps a block of it in memory,
///     which is what reading up to a newline needs.
/// Why:
///     `read_line` exists on it and not on the bare socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline';
/// ```
use std::io::BufReader;
/// Call the methods of a stream that write.
/// What:
///     `Write` is the standard trait (a set of methods,
///     like a TS interface) that gives a stream `write_all`.
/// Why:
///     The command is written to the compositor's socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `stream.write(text)`.
/// ```
use std::io::Write;
/// Talk to the compositor.
/// What:
///     `UnixStream` is a connection over a socket that is a file on this machine.
///     Its sibling `TcpStream` is the same over the network.
/// Why:
///     The compositor takes its commands on such a socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     as `str` is to `String`.
/// Why:
///     The test's folder is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const folder: string`.
/// ```
use std::path::Path;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns and may extend,
///     the sibling of the borrowed `Path`.
/// Why:
///     The folder of the evidence is built here and handed back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `let evidence: string`.
/// ```
use std::path::PathBuf;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     A picture that never comes must not hold the failing test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const limitMs: number`.
/// ```
use std::time::Duration;

/// What:
///     How long the compositor is given to answer a request for a picture.
///     `from_secs` builds the `Duration` from a count of seconds.
/// Why:
///     The test has already failed,
///     so a compositor that no longer answers must not keep it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PICTURE_LIMIT_MS = 60_000;
/// ```
const PICTURE_LIMIT: Duration = Duration::from_secs(60);

/// What:
///     Where the evidence goes,
///     from this crate's own folder:
///     three folders up is the top of the checkout.
///     `&str` is text that is only read.
/// Why:
///     Git ignores `target`,
///     so nothing a failed test leaves can be committed,
///     and the step of CI that runs the window tests reads this one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVIDENCE_FROM_THE_CRATE = '../../../target/window-test-evidence/from-the-tests';
/// ```
const EVIDENCE_FROM_THE_CRATE: &str = "../../../target/window-test-evidence/from-the-tests";

/// What:
///     Makes the folder of one test's evidence and answers it.
///     `&Path` lends the folder's name.
///     `Option<PathBuf>` is "a path or nothing":
///     nothing when the folder could not be made.
/// Why:
///     A test's own folder is removed when the test ends,
///     also when it failed,
///     so what is kept goes elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheFolder(name: string): string | undefined
/// ```
fn make_the_folder(name: &Path) -> Option<PathBuf> {
    // What:     `Path::new` views a text as a path, `env!("CARGO_MANIFEST_DIR")` is this crate's folder,
    //           written into the program while it is built, and `.join` appends to a path. The `!` marks a
    //           macro, code that writes code, and `::` walks a path of names, as `.` walks an object.
    // Why:      Each test keeps a folder of its own, so two tests never write one file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidence = join(crateFolder, EVIDENCE_FROM_THE_CRATE, name);
    // ```
    let evidence: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(EVIDENCE_FROM_THE_CRATE)
        .join(name);
    // What:     `std::fs::create_dir_all` makes a folder and its missing parents and answers "done or
    //           failed". `&evidence` lends the path, `.ok()` turns that answer into "a value or nothing",
    //           and `?` leaves with nothing when it failed.
    // Why:      A test that already fails must not fail a second time while it cleans up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { mkdirSync(evidence, { recursive: true }); } catch { return undefined; }
    // ```
    std::fs::create_dir_all(&evidence).ok()?;
    // What:     `Some(evidence)` is the "there is a value" case of "a path or nothing".
    // Why:      The caller writes its files there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return evidence;
    // ```
    return Some(evidence);
}

/// What:
///     Makes the folder of one session's evidence,
///     named as the test's folder is,
///     and copies the two logs of that folder into it,
///     then answers the evidence folder.
///     `pub(crate)` lets the other files of this crate call it and no test.
/// Why:
///     The logs say why a test failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepTheLogs(testFolder: string): string | undefined
/// ```
pub(crate) fn keep_the_logs(test_folder: &Path) -> Option<PathBuf> {
    // What:     `.file_name()` is the last name of a path, as "a name or nothing", `?` leaves the function
    //           with nothing when there is none, and `Path::new` views the name as a path.
    // Why:      The evidence folder is named as the test's own folder is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidence = makeTheFolder(basename(testFolder));
    // ```
    let evidence: PathBuf = make_the_folder(Path::new(test_folder.file_name()?))?;
    // What:     `for name in [a, b]` walks a list of the two names, as `for ... of` does.
    // Why:      These are the two logs of a session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const log of ['program.log', 'compositor.log']) { ... }
    // ```
    for log in ["program.log", "compositor.log"] {
        // What:     `std::fs::copy` copies one file and `let _ = ...` discards the answer, "done or
        //           failed".
        // Why:      A session that never started its program has no log of it, which is no second failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { copyFileSync(join(testFolder, log), join(evidence, log)); } catch {}
        // ```
        let _ = std::fs::copy(test_folder.join(log), evidence.join(log));
    }
    // `Some(evidence)` says there is a folder, which the session puts its picture into.
    return Some(evidence);
}

/// What:
///     Asks the compositor behind `socket` to write a picture of its screen into `evidence`,
///     and says on standard error where it went or why there is none.
///     `&Path` lends a path to read.
/// Why:
///     A session and a test with a compositor of its own ask for it in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeAPicture(socket: string, evidence: string): void
/// ```
pub(crate) fn take_a_picture(
    socket: &Path,
    evidence: &Path,
) {
    // `.join` names the picture inside the evidence folder.
    let picture: PathBuf = evidence.join("window.png");
    // What:     `ask_for_a_picture` answers "a line or nothing", an `Option<String>`, and `&picture` lends
    //           the path. `.unwrap_or_default()` takes the line, or the empty text when there is none.
    // Why:      A compositor that cannot be asked leaves an empty answer, which the line below says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = askForAPicture(socket, picture) ?? '';
    // ```
    let answer: String = ask_for_a_picture(socket, &picture).unwrap_or_default();
    // What:     `eprintln!` prints a line on standard error; `{answer}` puts the variable of that name in and
    //           `.display()` is the printable form of a path.
    // Why:      The output of a failed test says where its picture is, or that there is none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error(`the picture of the window: ${picture} (${answer})`);
    // ```
    eprintln!(
        "the picture of the window: {} ({answer})",
        picture.display()
    );
}

/// What:
///     Sends one `screenshot` command and answers the compositor's line.
///     `Option<String>` is "a line or nothing":
///     nothing when the compositor is not there to ask.
/// Why:
///     Each step of talking to the socket can fail,
///     and each failure means the same:
///     there is no picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askForAPicture(socket: string, picture: string): string | undefined
/// ```
fn ask_for_a_picture(
    socket: &Path,
    picture: &Path,
) -> Option<String> {
    // What:     `UnixStream::connect` opens the socket and answers "a connection or an error"; `.ok()?`
    //           leaves the function with nothing when it is an error.
    // Why:      A compositor that has ended has no socket to connect to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = tryConnect(socket); if (stream === undefined) return undefined;
    // ```
    let mut stream: UnixStream = UnixStream::connect(socket).ok()?;
    // `Some(PICTURE_LIMIT)` sets the limit (`None` would wait for ever), and `.ok()?` leaves on a failure.
    stream.set_read_timeout(Some(PICTURE_LIMIT)).ok()?;
    // What:     `format!` builds the command's text, `.as_bytes()` views it as bytes and `write_all` sends
    //           all of them.
    // Why:      `screenshot <path>` is the compositor's command for a picture of its screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stream.write(`screenshot ${picture}\n`);
    // ```
    stream
        .write_all(format!("screenshot {}\n", picture.display()).as_bytes())
        .ok()?;
    // `String::new()` is an empty owned text, which `read_line` fills.
    let mut reply: String = String::new();
    // `BufReader::new(stream)` reads in blocks up to the newline; `&mut reply` lends the text to fill.
    BufReader::new(stream).read_line(&mut reply).ok()?;
    // `.trim_end()` drops the newline and `.to_owned()` makes an owned copy; `Some` says there is a line.
    return Some(reply.trim_end().to_owned());
}

/// What:
///     A value that takes a picture of a compositor's window when the test that holds it fails.
///     `pub` lets a test of another crate hold one.
/// Why:
///     A test that starts its compositor itself has no `Session` to do it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PictureWhenItsTestFails = { socket: string; name: string; [Symbol.dispose](): void };
/// ```
pub struct PictureWhenItsTestFails {
    /// The control socket of the compositor to ask.
    socket: PathBuf,
    /// The name of the evidence folder of this test.
    name: String,
}

/// What:
///     `impl PictureWhenItsTestFails { ... }` adds functions to the record,
///     as the body of a TS `class` does.
///     `Self` is the record's own type.
/// Why:
///     Making one belongs to the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PictureWhenItsTestFails { /* methods */ }
/// ```
impl PictureWhenItsTestFails {
    /// What:
    ///     Records the socket to ask and the name of the test.
    ///     `&str` is text lent to read and `&Path` a lent path.
    /// Why:
    ///     Declare it after the value that ends the compositor:
    ///     values are dropped last first,
    ///     so the picture is taken while the compositor still runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(name: string, socket: string): PictureWhenItsTestFails
    /// ```
    pub fn new(
        name: &str,
        socket: &Path,
    ) -> Self {
        // What:     `format!` builds the folder's name from the test's name and the number of this process;
        //           `std::process::id()` answers that number. `.to_owned()` makes an owned copy of the path.
        // Why:      Two runs of a test never write one folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { socket, name: `${name}-${process.pid}` };
        // ```
        return Self {
            socket: socket.to_owned(),
            name: format!("{name}-{}", std::process::id()),
        };
    }
}

/// What:
///     `impl Drop` says what happens when the record goes out of scope,
///     also while a failed assertion unwinds the test.
/// Why:
///     That is the moment to take the picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void
/// ```
impl Drop for PictureWhenItsTestFails {
    /// Takes the picture when the test is failing,
    /// and does nothing for a test that passes.
    fn drop(&mut self) {
        // `std::thread::panicking()` answers whether a failed assertion is unwinding the test.
        if !std::thread::panicking() {
            return;
        }
        // What:     `let Some(x) = ... else { return; };` takes the value out of "a value or nothing" and
        //           leaves when there is nothing. `Path::new(&self.name)` views the name as a path.
        // Why:      Without a folder there is nowhere to put the picture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const evidence = makeEvidenceFolder(this.name); if (evidence === undefined) return;
        // ```
        let Some(evidence) = make_the_folder(Path::new(&self.name)) else {
            return;
        };
        // `&` lends the socket's path and the folder.
        take_a_picture(&self.socket, &evidence);
    }
}
