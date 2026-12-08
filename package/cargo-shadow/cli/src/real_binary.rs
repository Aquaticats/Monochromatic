//! What:
//! Finds the real `cargo` on PATH while skipping the shadow itself.
//! Why:
//! The shadow is first on PATH under the name `cargo`,
//! so a plain PATH search would find the shadow again and run
//! itself forever.
//! Every candidate that resolves to this executable is skipped,
//! not only the first,
//! because a
//! repository directory and a global directory can both hold a link to it.
//! The list itself is read as operating-system text and split at this platform's separator,
//! so an entry whose bytes are not valid UTF-8 is an entry like any other
//! and never costs the rest of the list (issue 6802).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // real-binary.ts
//! export function findInPath(name: string, pathVariable: Buffer, skip: string): string | undefined { ... }
//! ```

/// What:
/// `use crate::constants::{PATH_VARIABLE, SHADOWED_NAME};` imports two fixed values of this crate:
/// the name of the environment variable that holds the list of folders to search,
/// and the name the shadow is started under.
/// Why:
/// The read of the list and the sentence about a list with no real tool in it name both,
/// and one spelling each keeps the variable's name and the tool's name in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PATH_VARIABLE, SHADOWED_NAME } from 'crate/constants';
/// ```
use crate::constants::{
    PATH_VARIABLE,
    SHADOWED_NAME,
};
/// Imports the error type the check's refusal about an unopened file carries,
/// with its family of failure kept whole.
/// Why:
/// The sentence about what to do is chosen by that family:
/// a file that is not there, a mode that denies it, and a descriptor shortage are three different states.
/// The siblings a reader might expect are `String`,
/// which the check answered before and keeps no family, and `std::io::ErrorKind`, which keeps the family and no words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: `Error` is the standard error type.
/// ```
use std::io::Error;
/// What:
/// `use std::env;` imports the process-environment module for the two functions this file needs:
/// `var_os`,
/// which reads a variable as operating-system text,
/// and `split_paths`,
/// which splits a path list at this platform's own separator.
/// Why:
/// The list is the platform's to spell,
/// and a value whose bytes are not valid UTF-8 is still a value (issue 6802).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { delimiter } from 'node:path';
/// ```
use std::env;
/// What:
/// `use std::ffi::{OsStr, OsString};` imports the borrowed and the owned form of operating-system text:
/// a value whose bytes need not be valid UTF-8.
/// The sibling a reader might expect is `String`,
/// which holds valid text only,
/// and `&str` is its borrowed form.
/// Why:
/// The list is taken in that shape and never converted to `String`:
/// the conversion is what refused a list holding bytes that are not text (issue 6802).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a Node string is UTF-16 text, and the byte form is a Buffer.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};
/// Imports the file-system module (resolves symlinks,
/// reads permissions).
use std::fs;

/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports a trait (a named bundle of methods that types opt into,
/// like a
/// TS interface) that makes `.mode()` available on file permissions.
/// Why:
/// The execute bits live in the Unix mode number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: in TS `stats.mode` is always available.
/// ```
use std::os::unix::fs::PermissionsExt;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `const EXECUTE_BITS: u32 = 0o111;` is an unsigned 32-bit integer (siblings:
/// `i32`,
/// `u64`).
/// The `0o` prefix writes
/// it in base 8:
/// the owner,
/// group and other execute bits.
/// Why:
/// A file is runnable when any of those bits is set;
/// `u32` because `.mode()` returns that type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTE_BITS = 0o111;
/// ```
const EXECUTE_BITS: u32 = 0o111;

/// What:
/// `fn is_executable_file(path: &Path) -> bool` is a private function over a borrowed path.
/// Why:
/// The search must ignore directories,
/// missing files and files without an execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableFile(path: string): boolean { return statSync(path, { throwIfNoEntry: false })?.isFile() === true && (statSync(path).mode & 0o111) !== 0; }
/// ```
fn is_executable_file(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    // `fs::metadata(path)` returns a `Result`; `if let Ok(metadata)` runs the block only on success.
    if let Ok(metadata) = fs::metadata(path) {
        return (metadata.permissions().mode() & EXECUTE_BITS) != 0;
    }
    return false;
}

/// What:
/// `pub fn find_in_path(name: &str, path_variable: impl AsRef<OsStr>, skip: &[PathBuf]) -> Option<PathBuf>` takes three borrowed
/// inputs and returns `Some(path)` when found,
/// `None` when not.
/// `Option` is Rust's "value or nothing" (a TS
/// `T | undefined`).
/// `&[PathBuf]` is a borrowed view of a list of owned paths (siblings:
/// `Vec<PathBuf>`,
/// the owned list).
/// `impl AsRef<OsStr>` is a promise about the argument's type:
/// the list may arrive as `&OsStr`,
/// `&OsString`,
/// `&str` or `&String`,
/// and every one of them can lend itself as operating-system text.
/// Why:
/// `skip` holds resolved paths the loop must never return:
/// the shadow's own executable,
/// and every candidate an earlier
/// shadow instance already picked (`guard.rs`),
/// because a launcher or other link that leads back to the shadow resolves to
/// a path that is not the shadow's own.
/// `PathBuf` (owned) and not `&Path` (borrowed) because the result outlives the
/// borrowed inputs.
/// The list is not `&str` because a value the caller's environment holds may carry bytes that are not valid text,
/// and `&str` cannot carry them (issue 6802);
/// a bound rather than `&OsStr` alone so a caller holding text or an owned value calls it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findInPath(name: string, pathVariable: Buffer, skip: string[]): string | undefined
/// ```
pub fn find_in_path(
    name: &str,
    path_variable: impl AsRef<OsStr>,
    skip: &[PathBuf],
) -> Option<PathBuf> {
    return find_in_path_with_image(name, path_variable, skip, running_image_identity());
}

/// What:
/// `pub fn find_in_path_with_image(name, path_variable, skip, image) -> Option<PathBuf>` is `find_in_path` with the identity of the
/// running executable image given.
/// Why:
/// The identity of the image that is running comes from the open image,
/// not from a pathname:
/// an installer may replace the installed
/// path while the shadow runs,
/// after which the path names another file (or reads with a ` (deleted)` suffix) and a hard link of the
/// image still on PATH would not be recognized.
/// A test gives the identity it took before such a replacement.
/// The list is taken as operating-system text for the reason `find_in_path` gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findInPathWithImage(name: string, pathVariable: Buffer, skip: string[], image: [bigint, bigint] | undefined): string | undefined
/// ```
pub fn find_in_path_with_image(
    name: &str,
    path_variable: impl AsRef<OsStr>,
    skip: &[PathBuf],
    image: Option<(u64, u64)>,
) -> Option<PathBuf> {
    // The skipped executables by file identity: a hard link to the shadow resolves to another pathname than the shadow's own and is
    // still the same file, so the pathname alone cannot tell it (certification, third pass); the running image is one of them.
    let mut skipped: Vec<(u64, u64)> = Vec::new();
    for path in skip {
        if let Some(found) = identity_of(path) {
            skipped.push(found);
        }
    }
    skipped.extend(image);
    // What: `env::split_paths(path_variable.as_ref())` takes the loan the bound promises, reads it as `&OsStr`,
    // and splits it at
    // this platform's own separator (`:` on Linux). Each entry's bytes are handed over untouched, one entry at a time,
    // as an
    // owned `PathBuf`.
    // Why: The separator is the platform's rule,
    // and its reading is the standard library's rather than a second rule of ours;
    // a value that is not valid text splits into the same entries a shell would read (issue 6802).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of pathVariable.split(delimiter)) {
    // ```
    for directory in env::split_paths(path_variable.as_ref()) {
        // What: `directory.as_os_str().is_empty()` asks whether this entry holds no bytes at all.
        // Why: An empty PATH entry means the current directory in a shell; the shadow ignores it on purpose,
        // because that folder
        // is the one the cargo command was pointed at,
        // and a plain file named `cargo` there would become the program that runs it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (directory.length === 0) continue;
        // ```
        if directory.as_os_str().is_empty() {
            continue;
        }
        // What: `directory.join(name)` appends the file name to the entry, giving an owned `PathBuf`.
        // Why: This is the full path of the candidate tool.
        let candidate: PathBuf = directory.join(name);
        if !is_executable_file(&candidate) {
            continue;
        }

        // `fs::canonicalize(&candidate)` resolves every symlink to the final path, so every link to the shadow
        // resolves to the one executable and is recognized under whatever name it was found. The `&&` joins two
        // conditions inside one `if let`.
        if has_skipped_identity(&candidate, &skipped) {
            continue;
        }
        if let Ok(resolved) = fs::canonicalize(&candidate)
            && (skip.contains(&resolved) || leads_back_to(&resolved, skip, &skipped))
        {
            continue;
        }

        // A candidate that is a shadow of any version, or a launcher that leads to one, is skipped without being started:
        // what a file is does not depend on its path or its version (`shadow_identity.rs`).
        if crate::shadow_identity::shadow_behind(&candidate).is_some() {
            continue;
        }

        // `Some(candidate)` wraps the found path in the present case of `Option`: the first real cargo in PATH order wins.
        return Some(candidate);
    }
    return None;
}

/// The suffix of the record that the toolchain writes beside a launcher (`mpm-shadow`,
/// `package/mpm-shadow/cli/README.md`,
/// section "The launcher").
pub const LAUNCH_RECORD_SUFFIX: &str = ".launch";

/// How many launchers in a row are followed before the chain is taken as one that never reaches a program:
/// a record chain longer than
/// this is a loop,
/// and a loop leads back.
const MAX_LAUNCHER_HOPS: usize = 8;

/// What:
/// `pub enum CheckRefusal` says why the check of a chosen program handed back no program:
/// the system would not open the file,
/// the file names this program itself,
/// or the file is,
/// or leads to,
/// a shadow.
/// Why:
/// The three states are repaired by three different sentences,
/// and a bare sentence cannot tell them apart:
/// a caller that read the text back to guess would hold a second rule that can disagree with this one.
/// The open's own error keeps its family,
/// so a file that is no longer there reaches the sentence about a program that is gone,
/// which a sentence with no family cannot do
/// (`package/cargo-shadow/cli/src/refused_start.rs`,
/// `the_what_to_do_after_the_check_refused`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckRefusal =
///   | { kind: 'not-opened'; error: Error }
///   | { kind: 'this-program-itself'; sentence: string }
///   | { kind: 'leads-to-shadow'; sentence: string };
/// ```
#[derive(Debug)]
pub enum CheckRefusal {
    /// What:
    /// `NotOpened { error }` is the file the system would not open,
    /// with the error's own family kept in it.
    /// Why:
    /// The family chooses the repair, and the error's text is the whole first line a person reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'not-opened'; error: Error }
    /// ```
    NotOpened {
        /// What the open answered,
        /// whose message names the path and what the system found there.
        error: Error,
    },
    /// What:
    /// `ThisProgramItself { sentence }` is a path that named this very program at the moment of the start.
    /// Why:
    /// That is the window a swap opens,
    /// and the way out of it is the way out of any shadow on PATH,
    /// so the sentence is kept for the first line and the repair is chosen by the shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'this-program-itself'; sentence: string }
    /// ```
    ThisProgramItself {
        /// The sentence naming the path and what was found,
        /// owned because the check has nothing left to lend it from.
        sentence: String,
    },
    /// What:
    /// `LeadsToShadow { sentence }` is a file that is another shadow,
    /// or a launcher whose record leads to one.
    /// Why:
    /// It is the state a person repairs on `PATH`,
    /// and the sentence names which shadow was found.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'leads-to-shadow'; sentence: string }
    /// ```
    LeadsToShadow {
        /// The sentence naming the path and the shadow behind it,
        /// owned because the check has nothing left to lend it from.
        sentence: String,
    },
}

/// What:
/// `impl Display for CheckRefusal` prints the refusal as the one line a person reads,
/// in the words this check answered before the shape became a value.
/// Why:
/// The first line of a refusal is this sentence,
/// and three callers that only want the words (the install step's runner among them) print it as they did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describe(refusal: CheckRefusal): string {
///   return refusal.kind === 'not-opened' ? String(refusal.error) : refusal.sentence;
/// }
/// ```
impl std::fmt::Display for CheckRefusal {
    /// What:
    /// `fn fmt(&self, formatter)` writes the system's own text for an unopened file,
    /// or the sentence about this program or about a shadow.
    /// Why:
    /// Every caller's first line is this text, and it names the path once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(`{refusal.error}`) or write(refusal.sentence)
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        // What:     `match self` picks the text this shape owns; `write!` hands it to the formatter.
        // Why:      The open's error carries its own words, and the other two shapes carry a sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (refusal.kind) { case 'not-opened': return write(refusal.error); default: return write(refusal.sentence); }
        // ```
        return match self {
            CheckRefusal::NotOpened {
                error,
            } => write!(formatter, "{error}"),
            CheckRefusal::ThisProgramItself {
                sentence,
            } => write!(formatter, "{sentence}"),
            CheckRefusal::LeadsToShadow {
                sentence,
            } => write!(formatter, "{sentence}"),
        };
    }
}

/// What:
/// `impl std::error::Error for CheckRefusal` makes the refusal an error type of its own.
/// Why:
/// A start hands its failure back as `std::io::Error`,
/// and the refusal rides inside it as this value so the caller prints it as the check's own state
/// (`package/cargo-shadow/cli/src/shim.rs`,
/// `run_program`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckRefusal extends Error {}
/// ```
impl std::error::Error for CheckRefusal {}

/// What:
/// `impl From<CheckRefusal> for String` turns a refusal into the sentence a caller that reports text prints.
/// Why:
/// The install step's runner answers `Err(String)` and reaches the check through `?`,
/// so this conversion keeps its signature while the check answers a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `String(refusal)`.
/// ```
impl From<CheckRefusal> for String {
    /// What:
    /// `fn from(refusal: CheckRefusal) -> String` reads the refusal's one line.
    /// Why:
    /// A caller that keeps only text keeps exactly the words the shape printed before.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return String(refusal);
    /// ```
    fn from(refusal: CheckRefusal) -> String {
        // What:     `.to_string()` formats the refusal through its `Display`, which is the line a person read before.
        // Why:      One spelling of the words, in `fmt` above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return String(refusal);
        // ```
        return refusal.to_string();
    }
}

/// What:
/// `pub fn refuse_if_ourselves(program: &Path) -> Result<(), CheckRefusal>` fails when the file a chosen program names is now the running image
/// (or a recorded launcher that leads to it).
/// Why:
/// The choice of the real cargo and its start are two steps,
/// and a path can be made to name the shadow between them (an ordinary
/// installation swapping a link).
/// The check is repeated right before each start,
/// so the window shrinks to the instants between this
/// check and the start itself;
/// the shadow no longer starts itself for a path that already named it when the start was made
/// (fifth certification pass).
/// Round 21 closes the window for a compiled program:
/// `vet` opens the file once and `Vetted::command`
/// starts it through that descriptor.
/// A script,
/// and the cargo of an install step (started by the scope's launcher from its own
/// process),
/// keep the pathname and this repeated check;
/// their remaining window ends at the arrival stop of the second cargo-shadow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function refuseIfOurselves(program: string): void  // throws the reason
/// ```
pub fn refuse_if_ourselves(program: &Path) -> Result<(), CheckRefusal> {
    let Some(image) = running_image_identity() else {
        return Ok(());
    };
    let named_us: bool = identity_of(program) == Some(image) || leads_back_through(program, image);
    if named_us {
        return Err(CheckRefusal::ThisProgramItself {
            sentence: format!(
                "{} names this program itself at the moment of the start, so it was not started",
                program.display()
            ),
        });
    }
    return Ok(());
}

/// `O_PATH` (`open(2)`):
/// the open file names the inode and is never read or written;
/// the same value on every Linux architecture the
/// shadow is built for (x86-64 and aarch64 use the generic `0o10000000`).
const OPEN_BY_PATH_ONLY: i32 = 0o10_000_000;

/// A program chosen as the real cargo,
/// opened once:
/// the identity checks ran on the open file,
/// and a readable compiled (ELF) program is
/// started through it (the launcher-record check reads pathnames).
pub struct Vetted {
    /// The open file (close-on-exec).
    /// It keeps the inode that was checked alive until the start.
    file: fs::File,
    /// The path the program was chosen under,
    /// which is the path a start by name uses.
    spelled: PathBuf,
    /// The name the tool was started under,
    /// which is the name the caller used,
    /// kept as the program's own name (`argv[0]`),
    /// so a proxy such as rustup's still picks the
    /// tool by the name it was started under.
    named: PathBuf,
    /// Whether the file is a compiled (ELF) program,
    /// which can be started through the open file.
    compiled: bool,
    /// The path this start is given,
    /// whose last segment is the tool's name and which points at the same checked file,
    /// or none when this machine gave the start no such path (`shadow_identity/start_name_directory.rs`).
    start_name: Option<crate::shadow_identity::StartName>,
}

// A test swaps what the chosen path names between the check and the start, right where a swap would hurt.
#[cfg(test)]
thread_local! {
    static AFTER_CHECK: std::cell::RefCell<Option<std::rc::Rc<dyn Fn()>>> = const { std::cell::RefCell::new(None) };
}

/// What:
/// `pub fn after_check_for_test(hook: Option<Rc<dyn Fn()>>)` sets the hook that runs between the check and the start of a chosen program.
/// Why:
/// The race of the fifth certification pass (group 15,
/// b) is a path made to name the shadow after it was checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function afterCheckForTest(hook?: () => void): void
/// ```
#[cfg(test)]
pub fn after_check_for_test(hook: Option<std::rc::Rc<dyn Fn()>>) {
    AFTER_CHECK.with(|slot| {
        *slot.borrow_mut() = hook;
    });
}

/// What:
/// `pub fn vet(program: &Path, named: &std::ffi::OsStr) -> Result<Vetted, CheckRefusal>` opens the chosen program and checks the open file:
/// it must not be the running
/// image,
/// nor a recorded launcher that leads to it.
/// Why:
/// The check and the start used to be two uses of a pathname,
/// and a path can be made to name the shadow in between:
/// the shadow would
/// start itself (owner rule:
/// "We should never invoke ourselves recursively.").
/// A compiled program is now started through the file that
/// was checked,
/// so the swap cannot reach it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function vet(program: string): Vetted  // throws the reason
/// ```
pub fn vet(
    program: &Path,
    named: &std::ffi::OsStr,
) -> Result<Vetted, CheckRefusal> {
    /// Reads the first bytes of the file to see whether it is a script or a compiled program.
    use std::io::Read;
    /// The raw descriptor number that names the opened file in `/proc/self/fd`.
    use std::os::fd::AsRawFd;
    /// The device and inode numbers that identify the file whatever its name.
    use std::os::unix::fs::MetadataExt;
    // Executing a program needs no read permission, and the PATH search accepts an execute-only file, so a refused read is not a refusal
    // to start: the file is opened by `O_PATH` instead (an identity for the checks, no reading). What cannot be read cannot be told from
    // a script (the kernel reads an interpreter line itself, and an interpreter such as `echo` never opens the script), and a script must
    // be given its own pathname, so it is started by path with the check repeated, like every program that is not known to be compiled.
    let (file, readable): (fs::File, bool) = match fs::File::open(program) {
        Ok(opened) => (opened, true),
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
            /// The raw open flag `O_PATH`,
            /// which opens a file only as an identity when its content cannot be read.
            use std::os::unix::fs::OpenOptionsExt;
            let by_path: fs::File = match fs::OpenOptions::new()
                .read(true)
                .custom_flags(OPEN_BY_PATH_ONLY)
                .open(program)
            {
                Ok(opened) => opened,
                Err(second) => {
                    // What:     Both attempts failed, so one error carries both answers and the second's family.
                    // Why:      The reader needs both, and the sentence about what to do follows the family.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return { kind: 'not-opened', error: new Error(`...`) };
                    // ```
                    return Err(CheckRefusal::NotOpened {
                        error: Error::new(
                            second.kind(),
                            format!(
                                "{} cannot be opened ({error}; by path only: {second})",
                                program.display()
                            ),
                        ),
                    });
                }
            };
            (by_path, false)
        }
        // What:     The system's own error is handed on inside the refusal, kind and text together.
        // Why:      A missing program has to be told apart from every other refusal, and its text is the first line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'not-opened', error: new Error(`${program} cannot be opened (${error})`) };
        // ```
        Err(error) => {
            return Err(CheckRefusal::NotOpened {
                error: Error::new(
                    error.kind(),
                    format!("{} cannot be opened ({error})", program.display()),
                ),
            });
        }
    };
    // What:     `file.metadata()` asks the open file what it is, and the `Err(error)` arm turns that failure into the
    //           refusal about a file the check could not examine, with that error's family kept.
    // Why:      The family chooses the sentence about what to do, and the text is the first line a person reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metadata: Stats; try { metadata = fstat(file); } catch (error) { return { kind: 'not-opened', error }; }
    // ```
    let metadata: fs::Metadata = match file.metadata() {
        Ok(found) => found,
        Err(error) => {
            return Err(CheckRefusal::NotOpened {
                error: Error::new(
                    error.kind(),
                    format!(
                        "{} cannot be examined ({error})",
                        program.display()
                    ),
                ),
            });
        }
    };
    let image: Option<(u64, u64)> = running_image_identity();
    let named_us: bool = image == Some((metadata.dev(), metadata.ino()))
        || match image {
            Some(found) => leads_back_through(
                Path::new(&format!("/proc/self/fd/{}", file.as_raw_fd())),
                found,
            ),
            None => false,
        };
    if named_us {
        return Err(CheckRefusal::ThisProgramItself {
            sentence: format!(
                "{} names this program itself at the moment of the start, so it was not started",
                program.display()
            ),
        });
    }
    // Any other shadow, of any version, or a launcher that leads to one (`shadow_identity.rs`): judged on the open file when no launcher
    // record stands beside it, and by where the record leads when one does (a launcher is a copy of mpm-shadow, which carries the identity).
    if let Some(identity) =
        crate::shadow_identity::identity_of_open_file_unless_launcher(&file, program)
    {
        return Err(CheckRefusal::LeadsToShadow {
            sentence: format!(
                "{} is {identity}, a shadow, so it was not started",
                program.display()
            ),
        });
    }
    let mut magic: [u8; 4] = [0; 4];
    let looks_compiled: bool =
        readable && (&file).read_exact(&mut magic).is_ok() && magic == *b"\x7fELF";
    let compiled: bool = looks_compiled && Path::new("/proc/self/fd").is_dir();
    // What: the path this start is given is made here, beside the open file it points at, so the kernel names the
    // process after the tool and the checked file is still the one that runs.
    let start_name: Option<crate::shadow_identity::StartName> = match compiled {
        true => crate::shadow_identity::StartName::make(named, &file),
        false => None,
    };
    return Ok(Vetted {
        file,
        spelled: program.to_path_buf(),
        named: PathBuf::from(named),
        compiled,
        start_name,
    });
}

/// The methods of the type above.
impl Vetted {
    /// What:
    /// `pub fn command(&self) -> Result<Command, CheckRefusal>` is the command that starts the vetted program.
    /// Why:
    /// A compiled program is started through the open file (`/proc/self/fd/<n>` names the inode that was checked,
    /// wherever the path
    /// points now),
    /// with its own name as `argv[0]`.
    /// A script cannot be:
    /// an interpreter opens the path it is given after the descriptor
    /// is closed,
    /// so a script keeps its pathname,
    /// checked again right here;
    /// the instants between this check and the start remain for
    /// scripts,
    /// and a hit ends at the arrival stop of the second cargo-shadow (exit 2,
    /// nothing runs twice).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command(): Command  // throws the reason
    /// ```
    pub fn command(&self) -> Result<std::process::Command, CheckRefusal> {
        /// The raw descriptor number the vetted file is started through.
        use std::os::fd::AsRawFd;
        /// The exec call that replaces the current process image with the vetted program.
        use std::os::unix::process::CommandExt;
        #[cfg(test)]
        if let Some(hook) = AFTER_CHECK.with(|slot| {
            return slot.borrow().clone();
        }) {
            hook();
        }
        if self.compiled {
            let path: PathBuf = match &self.start_name {
                Some(start) => start.path().to_path_buf(),
                None => PathBuf::from(format!("/proc/self/fd/{}", self.file.as_raw_fd())),
            };
            let mut command: std::process::Command = std::process::Command::new(path);
            // What: the program's own name is the word the caller typed, so cargo's messages name `cargo` rather
            // than the path the search found (issue 6779).
            command.arg0(&self.named);
            return Ok(command);
        }
        return self.command_by_path();
    }

    /// What:
    /// `pub fn command_by_path(&self) -> Result<Command, CheckRefusal>` is the command that starts the program by the path it was chosen
    /// under,
    /// after the check is repeated.
    /// Why:
    /// A program started by another process (a scope's launcher takes its path as an argument and starts it itself) cannot be named
    /// by a descriptor of this one,
    /// and a script cannot be started through a descriptor at all.
    /// The instants between the repeated
    /// check and the start remain for these starts;
    /// a hit there reaches the arrival stop of the second cargo-shadow (exit status 2),
    /// so nothing runs twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// commandByPath(): Command  // throws the reason
    /// ```
    pub fn command_by_path(&self) -> Result<std::process::Command, CheckRefusal> {
        /// The trait that adds `arg0` to a command.
        use std::os::unix::process::CommandExt;
        refuse_if_ourselves(&self.spelled)?;
        let mut command: std::process::Command = std::process::Command::new(&self.spelled);
        command.arg0(&self.named);
        return Ok(command);
    }
}

/// What:
/// `pub fn running_image_identity() -> Option<(u64, u64)>` is the device and inode of the executable image this process runs.
/// Why:
/// `/proc/self/exe` opened as a file names the open image even when its installed path was replaced or removed;
/// `None` where it
/// cannot be opened,
/// in which case only the pathname-based skips apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runningImageIdentity(): [bigint, bigint] | undefined
/// ```
pub fn running_image_identity() -> Option<(u64, u64)> {
    /// The device and inode numbers that identify an executable whatever its name.
    use std::os::unix::fs::MetadataExt;
    let image: fs::File = fs::File::open("/proc/self/exe").ok()?;
    let found: fs::Metadata = image.metadata().ok()?;
    return Some((found.dev(), found.ino()));
}

/// What:
/// `fn identity_of(path: &Path) -> Option<(u64, u64)>` is the device and inode of the file a path names,
/// through links.
/// Why:
/// Two names of one executable (hard links) have different resolved pathnames and one identity;
/// `None` for a path that cannot be
/// examined,
/// which then matches nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identityOf(path: string): [bigint, bigint] | undefined { const s = statSync(path, { bigint: true, throwIfNoEntry: false }); return s && [s.dev, s.ino]; }
/// ```
fn identity_of(path: &Path) -> Option<(u64, u64)> {
    /// The device and inode numbers that identify an executable whatever its name.
    use std::os::unix::fs::MetadataExt;
    let found: fs::Metadata = fs::metadata(path).ok()?;
    return Some((found.dev(), found.ino()));
}

/// What:
/// `fn has_skipped_identity(path: &Path, skipped: &[(u64, u64)]) -> bool` says whether the file a path names is one of the skipped files.
/// Why:
/// A function replaces the closure that compared the identity with the skipped list.
fn has_skipped_identity(
    path: &Path,
    skipped: &[(u64, u64)],
) -> bool {
    return match identity_of(path) {
        Some(found) => skipped.contains(&found),
        None => false,
    };
}

/// What:
/// `fn leads_back_through(path: &Path, image: (u64, u64)) -> bool` says whether a path,
/// once resolved,
/// is a launcher whose record leads back to the running image.
/// Why:
/// A function replaces the closure that `is_ok_and` ran after the resolution.
fn leads_back_through(
    path: &Path,
    image: (u64, u64),
) -> bool {
    return match fs::canonicalize(path) {
        Ok(resolved) => leads_back_to(&resolved, &[], &[image]),
        Err(_) => false,
    };
}

/// What:
/// `fn real_path_of_record(text: &str) -> Option<PathBuf>` reads the `real` path from the JSON text of a launch record.
/// Why:
/// A function replaces the closure that `and_then` ran on the parsed value.
fn real_path_of_record(text: &str) -> Option<PathBuf> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    return value.get("real")?.as_str().map(PathBuf::from);
}

/// What:
/// `fn leads_back_to(resolved: &Path, skip: &[PathBuf]) -> bool` says whether a PATH candidate is a launcher whose record names a
/// binary that is one of the skipped paths,
/// directly or through further launchers.
/// Why:
/// The toolchain puts a launcher between the link on PATH and the shadow:
/// the launcher is a file of its own,
/// so its resolved path is
/// not the shadow's,
/// yet starting it starts the shadow again.
/// The record beside the launcher (`<launcher>.launch`,
/// a JSON object
/// with the `real` binary) names the program it starts,
/// and reading it starts nothing,
/// so the candidate is skipped before it is run
/// and no second instance of the shadow exists.
/// An unreadable or unparsable record is not a launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadsBackTo(resolved: string, skip: string[]): boolean
/// ```
fn leads_back_to(
    resolved: &Path,
    skip: &[PathBuf],
    skipped: &[(u64, u64)],
) -> bool {
    let mut current: PathBuf = resolved.to_path_buf();
    for _hop in 0..MAX_LAUNCHER_HOPS {
        let mut record_name: std::ffi::OsString = current.as_os_str().to_os_string();
        record_name.push(LAUNCH_RECORD_SUFFIX);
        let Ok(text) = fs::read_to_string(PathBuf::from(record_name)) else {
            return false;
        };
        let Some(real) = real_path_of_record(&text) else {
            return false;
        };
        let Ok(target) = fs::canonicalize(&real) else {
            return false;
        };
        if skip.contains(&target) || has_skipped_identity(&target, skipped) {
            return true;
        }
        current = target;
    }
    return true;
}

/// What:
/// `pub fn own_real_path() -> PathBuf` is the shadow's own resolved executable path,
/// or an empty path when the system cannot
/// say.
/// Why:
/// The PATH search skips every entry that resolves to it;
/// an empty path matches nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function ownRealPath(): string { return fs.realpathSync(process.execPath); }
/// ```
pub fn own_real_path() -> PathBuf {
    if let Ok(executable) = std::env::current_exe() {
        if let Ok(resolved) = fs::canonicalize(&executable) {
            return resolved;
        }
        return executable;
    }
    return PathBuf::new();
}

/// What:
/// `pub fn path_variable() -> Option<OsString>` is the list of folders this program searches,
/// as the operating system holds it:
/// `Some(value)` when the variable is set,
/// whatever bytes the value holds,
/// and `None` when it is not set at all.
/// Why:
/// This is the one read of the variable in the crate's shipped code,
/// so every other place takes the list from here and the guard `src/path_read_as_text_guard_tests.rs` has one subject.
/// `std::env::var` answers the same error for a value that is not valid text as for an absent variable,
/// so a read through it cannot tell the two apart and reads a list that is not text as an empty list (issue 6802).
/// `OsString` (sibling:
/// `String`,
/// which holds valid text only) because an entry need not be text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pathVariable(): Buffer | undefined { return process.env.PATH === undefined ? undefined : Buffer.from(process.env.PATH); }
/// ```
pub fn path_variable() -> Option<OsString> {
    // What: `std::env::var_os(PATH_VARIABLE)` reads the variable as operating-system text and answers `Option`:
    // `Some(value)` when it is there, whatever its bytes, and `None` when it is not there at all.
    // Why: `Some("")` and `None` are different states: an empty value is one empty entry,
    // while `None` is no list at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.env.PATH === undefined ? undefined : Buffer.from(process.env.PATH);
    // ```
    return std::env::var_os(PATH_VARIABLE);
}

/// What:
/// `pub fn no_real_cargo_line(purpose: &str) -> String` is the one sentence the shadow prints when the list it read holds no real
/// `cargo`,
/// and the different sentence it prints when there is no list at all.
/// `purpose` is the phrase that says what needed the tool,
/// with the space that separates it from the sentence before it (`""` for the shadow's own run,
/// `" for the install step"` for the step).
/// Why:
/// A person whose search found nothing has to be told which state they are in:
/// a list that was read and holds no real tool,
/// or no list at all.
/// Asking them to fix a `PATH` that is not there sends them to a variable that does not exist,
/// and the sentence about a readable list stays true for every list the shadow can read,
/// including one whose entries are not text (issue 6802).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function noRealCargoLine(purpose: string): string {
///   if (pathVariable() === undefined) return `cargo-shadow: PATH is not set, so there is no list of folders to search for the real cargo${purpose}, and the shadow keeps no default path of its own; set PATH and run the command again`;
///   return `cargo-shadow: no real cargo found on PATH${purpose}`;
/// }
/// ```
pub fn no_real_cargo_line(purpose: &str) -> String {
    // What: `format!(...)` builds an owned `String` from a template (a TS template literal), and `{PATH_VARIABLE}` and
    // `{SHADOWED_NAME}` paste the two constants in.
    // Why: The sentence names the variable and the tool, and both names are typed once in `constants.rs`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cargo-shadow: PATH is not set, ...`;
    // ```
    if path_variable().is_none() {
        // What: `format!(...)` fills three named arguments into the template: `variable` is the variable's name,
        // `tool` is the name the shadow is started under, and `purpose` is the phrase the caller passes.
        // Why: `concat!` pastes the pieces into one literal, and a template a macro expanded captures no variable by its name,
        // so every filled value is named here; the pieces stay short enough that no line of this file is a long one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return format('cargo-shadow: {variable} is not set, ...', { variable: PATH_VARIABLE, tool: SHADOWED_NAME, purpose });
        // ```
        return format!(
            concat!(
                "cargo-shadow: {variable} is not set, so there is no list of folders to search for the real ",
                "{tool}{purpose}, and the shadow keeps no default path of its own; set {variable} ",
                "and run the command again"
            ),
            variable = PATH_VARIABLE,
            tool = SHADOWED_NAME,
            purpose = purpose
        );
    }
    return format!("cargo-shadow: no real {SHADOWED_NAME} found on {PATH_VARIABLE}{purpose}");
}

/// What:
/// `pub fn find_real_cargo() -> Option<PathBuf>` is the first `cargo` on PATH that is not this binary.
/// Why:
/// The install step and the catalog commands run cargo themselves,
/// and they must never run the shadow again.
/// The result keeps
/// the PATH entry's own name (not its resolved path):
/// `~/.cargo/bin/cargo` is a rustup proxy that picks the toolchain from
/// the name it was started under,
/// so only the skip test uses resolved paths.
/// `None` answers both states that give no program,
/// and the caller tells them apart with `no_real_cargo_line`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findRealCargo(): string | undefined { const list = pathVariable(); return list === undefined ? undefined : findInPath('cargo', list, [ownRealPath()]); }
/// ```
pub fn find_real_cargo() -> Option<PathBuf> {
    // What: `path_variable()` is this crate's one read of the list, as operating-system text.
    // Why: A value that is not valid text is a list like any other,
    // so the search below reads it instead of an empty text.
    let list: Option<OsString> = path_variable();
    // What: `list.as_deref()` lends the owned value as a borrowed `&OsStr`,
    // and `and_then(...)` answers `None` at once when the variable is not set,
    // so no folder is searched then.
    // Why: With no list there is no search, and the shadow keeps no default path of its own.
    return list.as_deref().and_then(|value| {
        return find_in_path(SHADOWED_NAME, value, &[own_real_path()]);
    });
}

/// What:
/// `#[cfg(test)] mod real_binary_tests;` declares the tests in `src/real_binary_tests.rs`;
/// the attribute compiles it only for test builds (a TS test file that production code never imports).
/// Why:
/// Its header says:
/// "The unit tests of the PATH lookup:"
/// so the behavior of `real_binary` is pinned where a change shows up as a red test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // real_binary_tests.test.ts, run by the test runner only
/// ```
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "real_binary_tests.rs"]
mod real_binary_tests;
