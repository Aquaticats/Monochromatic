//! What:
//! The program chosen as the real tool,
//! opened once and checked while open,
//! and the command that starts it through that open file.
//! Why:
//! The choice and the start are two steps,
//! and a path can be made to name a shadow between them;
//! starting the checked inode closes that window.
//! The kernel names a process after the last segment of the start's path
//! (`kbasename(bprm->filename)` in `fs/exec.c`),
//! so a start through `/proc/self/fd/<n>` would show `<n>` rather than `rg`;
//! the command here starts through a link whose own name is the tool's name,
//! which the kernel follows to the same checked file (`start_name_directory.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Vetted = { file: FileHandle; spelled: string; throughDescriptor: boolean };
//! function vet(program: string): Vetted { /* refuse a shadow, open O_PATH when unreadable */ }
//! ```
/// Imports the borrowed operating-system text type,
/// which carries the name the caller used when that name is not valid UTF-8
/// (its sibling `String` only holds valid UTF-8).
use std::ffi::OsStr;
/// Imports the owned operating-system text type,
/// which the path handed to the kernel is built as.
use std::ffi::OsString;
/// Imports the file-system module that opens and reads the chosen program.
use std::fs;
/// Imports the error type and its kinds,
/// which the start's message is chosen by.
use std::io::{
    Error,
    ErrorKind,
};
/// Imports the positioned-read trait for the open file.
use std::os::unix::fs::FileExt;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the command type that starts the vetted program.
use std::process::Command;

/// Imports the launcher record checks.
use super::launcher_chain::{
    has_launcher_record,
    identity_of_open_file_unless_launcher,
};
/// Imports the path one start is given,
/// whose last segment is the tool's own name.
use super::start_name_directory::StartName;

/// The first bytes of an ELF file.
const ELF_MAGIC: [u8; 4] = *b"\x7fELF";

/// `O_PATH` (`open(2)`):
/// the open file names the inode and is never read or written;
/// the same value on every Linux architecture built.
const OPEN_BY_PATH_ONLY: i32 = 0o10_000_000;

/// What:
/// `pub struct Vetted { ... }` is a program chosen as the real tool,
/// opened once and checked while open.
/// Why:
/// The choice of the real tool and its start are two steps,
/// and a path can be made to name a shadow between them.
/// A compiled program is started through the file that was checked,
/// so the swap cannot reach it.
pub struct Vetted {
    /// The open file (close-on-exec),
    /// which keeps the checked inode alive until the start.
    file: fs::File,
    /// The path the program was chosen under,
    /// which is the fallback name (`argv[0]`) of a start that cannot be named after the tool.
    spelled: PathBuf,
    /// The name the tool is started under,
    /// which is the name the caller used,
    /// kept as `argv[0]`:
    /// some programs pick what to do by the name they were started under,
    /// and the tool's own messages name the program with it.
    named: PathBuf,
    /// Whether the file can be started through the open file:
    /// a readable compiled program that no launcher record stands beside.
    through_descriptor: bool,
    /// The path this start is given,
    /// whose last segment is the tool's name and which points at the same checked file,
    /// or none when this machine gave the start no such path.
    /// It is made once,
    /// so every command built from this value starts the same way,
    /// and it removes itself when the value goes,
    /// which a child start returns to.
    start_name: Option<StartName>,
}

/// What:
/// `pub enum VetRefusal` says why `vet` handed back no program:
/// the system would not open the file,
/// or the file is,
/// or leads to,
/// a shadow.
/// Why:
/// The two need different messages,
/// and the shape the refusal itself carries is what chooses between them:
/// a file the system would not open keeps the system's error and its kind,
/// so a program that is no longer there reaches the arm about a program that is gone,
/// which a sentence with no kind cannot do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VetRefusal = { kind: 'not-opened'; error: Error } | { kind: 'leads-to-shadow'; sentence: string };
/// ```
#[derive(Debug)]
pub enum VetRefusal {
    /// The file could not be opened.
    NotOpened {
        /// The system's own answer,
        /// with its kind kept whole.
        error: Error,
    },
    /// The file is a shadow,
    /// or a launcher that leads to one.
    LeadsToShadow {
        /// The sentence that says which shadow,
        /// which names no program (issue 6764).
        sentence: String,
    },
}

/// What:
/// `impl Display for VetRefusal` prints the refusal in one line.
/// Why:
/// A caller that only wants the words can print it without destructuring the enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describe(refusal: VetRefusal): string
/// ```
impl std::fmt::Display for VetRefusal {
    /// Writes the system's own text for an unopened file,
    /// or the sentence about the shadow.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            VetRefusal::NotOpened {
                error,
            } => write!(formatter, "{error}"),
            VetRefusal::LeadsToShadow {
                sentence,
            } => write!(formatter, "{sentence}"),
        };
    }
}

/// What:
/// `pub fn vet(program: &Path, named: &OsStr) -> Result<Vetted, VetRefusal>` opens the chosen program and refuses it when it leads to a shadow.
/// `named` is the name the tool is started under,
/// which is the name the caller used and the last segment of the start's path.
/// Why:
/// The lookup skipped every shadow it could see;
/// this is the check at the moment of the start,
/// on the open file.
/// A file that cannot be read (execute-only) is opened by `O_PATH` and started by its path.
/// A file that cannot be opened keeps the system's answer and its kind,
/// so the message the caller prints is chosen by what happened.
/// The words of both answers name no program:
/// a shadow that prints them names the program on a line of its own,
/// so the path of a program stands at most once in the line a person reads,
/// and a shadow that wants it there adds it there (issue 6764).
pub fn vet(
    program: &Path,
    named: &OsStr,
) -> Result<Vetted, VetRefusal> {
    let (file, readable): (fs::File, bool) = match fs::File::open(program) {
        Ok(opened) => (opened, true),
        Err(error) if error.kind() == ErrorKind::PermissionDenied => {
            /// Imports the trait that adds `custom_flags` to the open options.
            use std::os::unix::fs::OpenOptionsExt;
            let by_path_result: Result<fs::File, Error> = fs::OpenOptions::new()
                .read(true)
                .custom_flags(OPEN_BY_PATH_ONLY)
                .open(program);
            let by_path: fs::File = match by_path_result {
                Ok(opened) => opened,
                Err(second) => {
                    // What:     Both attempts failed, so one error carries both answers and the second's kind.
                    // Why:      The reader needs both, and the arm of the start's message follows the kind.
                    //           The program stays out of these words, because every caller prints the path it chose
                    //           in front of them, so a name here would say the same path twice (issue 6764).
                    let both: Error = Error::new(
                        second.kind(),
                        format!(
                            "the file cannot be opened either way ({error}; by path only: {second})"
                        ),
                    );
                    return Err(VetRefusal::NotOpened {
                        error: both,
                    });
                }
            };
            (by_path, false)
        }
        // What:     The system's own error is handed on as it is, kind and text together.
        // Why:      A missing program has to be told apart from every other refusal.
        Err(error) => {
            return Err(VetRefusal::NotOpened {
                error,
            });
        }
    };
    // What:     `has_launcher_record` says whether a launcher's record stands beside the program.
    // Why:      The identity check and the way of starting both turn on it,
    //           and every command pays for each look at the drive, so it is asked once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hasRecord = hasLauncherRecord(program);
    // ```
    let has_record: bool = has_launcher_record(program);
    if let Some(identity) = identity_of_open_file_unless_launcher(&file, program, has_record) {
        // What:     `format!` builds the sentence about the shadow, and it names the program nowhere.
        // Why:      The shadow that prints it writes the program on its own line, so a path here would say the same file
        //           twice in the line a person reads (issue 6764).
        return Err(VetRefusal::LeadsToShadow {
            sentence: format!(
                "the program is or leads to {identity}, a shadow, so it was not started"
            ),
        });
    }
    let mut magic: [u8; 4] = [0; 4];
    let looks_compiled: bool =
        readable && file.read_exact_at(&mut magic, 0).is_ok() && magic == ELF_MAGIC;
    let through_descriptor: bool =
        looks_compiled && !has_record && Path::new("/proc/self/fd").is_dir();
    // What: the path this start is given is made here, beside the open file it points at, so the two cannot
    // disagree: `None` means this machine gave the start no path of the tool's name, and it starts the older way.
    let start_name: Option<StartName> = match through_descriptor {
        true => StartName::make(named, &file),
        false => None,
    };
    return Ok(Vetted {
        file,
        spelled: program.to_path_buf(),
        named: PathBuf::from(named),
        through_descriptor,
        start_name,
    });
}

/// The command that starts the program that was vetted.
impl Vetted {
    /// What:
    /// `pub fn spelled(&self) -> &Path` is the path the program was chosen under,
    /// which is the name a person typed on PATH.
    /// Why:
    /// The parts about a start that did not happen have to name the program the lookup chose,
    /// and this is that name,
    /// never the descriptor path the kernel was given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const spelled = (vetted: Vetted): string => vetted.spelled;
    /// ```
    pub fn spelled(&self) -> &Path {
        return &self.spelled;
    }

    /// What:
    /// `pub fn exec_target(&self) -> OsString` is the path the kernel is given to start the file that was checked:
    /// a link whose own name is the tool's name and which points at `/proc/self/fd/<n>` for a compiled program
    /// (`start_name_directory.rs`;
    /// `/proc/self/fd/<n>` itself when this machine gave the start no such link),
    /// and the path the program was found at for everything else.
    /// Why:
    /// A caller that starts the program with `execve` needs the same choice this type makes for the child it starts,
    /// and the choice is written once,
    /// here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function execTarget(vetted: Vetted): string {
    ///   return vetted.throughDescriptor ? `/proc/self/fd/${vetted.file.fd}` : vetted.spelled;
    /// }
    /// ```
    pub fn exec_target(&self) -> OsString {
        /// Imports the trait that gives an open file its descriptor number.
        use std::os::fd::AsRawFd;
        if self.through_descriptor {
            // What: the start's own path when this machine gave one, and the descriptor's path when it did not.
            let path: PathBuf = match &self.start_name {
                Some(start) => start.path().to_path_buf(),
                None => PathBuf::from(format!("/proc/self/fd/{}", self.file.as_raw_fd())),
            };
            return path.as_os_str().to_os_string();
        }
        return self.spelled.as_os_str().to_os_string();
    }

    /// What:
    /// `pub fn named(&self) -> &Path` is the name the tool is started under,
    /// which is the name the caller used,
    /// and which is what `argv[0]` carries.
    /// Why:
    /// The tool's own messages name the program with it,
    /// so a person reads `grep:` where they typed `grep` rather than the real tool's path
    /// (issue 6779),
    /// and a multi-call program still picks its applet by it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const named = (vetted: Vetted): string => vetted.named;
    /// ```
    pub fn named(&self) -> &Path {
        return &self.named;
    }
    /// What:
    /// `pub fn command(&self) -> Command` is the command that starts the vetted program.
    /// Why:
    /// A compiled program is started through the path made for this start,
    /// whose last segment is the tool's name and which points at the open file that was checked
    /// (`/proc/self/fd/<n>` names the inode that was checked,
    /// wherever the path points now).
    /// A start that has no such path falls back to that `/proc/self/fd/<n>` path itself,
    /// which is the older behaviour and shows the descriptor's number as the process's name.
    /// A script,
    /// an unreadable program and a launcher keep their path
    /// (an interpreter opens the path after the descriptor is closed,
    /// and a launcher finds its record by its own path);
    /// a swap in the instants before their start ends at the arrival stop of the shadow it reaches.
    /// Every start is given the tool's own name as `argv[0]`,
    /// so the tool's own messages name the program the way the caller typed it
    /// (issue 6779).
    pub fn command(&self) -> Command {
        /// Imports the trait that gives an open file its descriptor number.
        use std::os::fd::AsRawFd;
        /// Imports the trait that adds `arg0` to a command.
        use std::os::unix::process::CommandExt;
        if self.through_descriptor {
            // What: the start's own path when this machine gave one, and the descriptor's path when it did not.
            let path: PathBuf = match &self.start_name {
                Some(start) => start.path().to_path_buf(),
                None => PathBuf::from(format!("/proc/self/fd/{}", self.file.as_raw_fd())),
            };
            let mut command: Command = Command::new(path);
            command.arg0(&self.named);
            return command;
        }
        let mut command: Command = Command::new(&self.spelled);
        command.arg0(&self.named);
        return command;
    }

    /// What:
    /// `pub fn command_again(&mut self) -> Command` is a command for the same vetted program whose start name is made
    /// fresh now.
    /// Why:
    /// A start's own folder can be removed between the check and the start
    /// (a later start's sweep removes one older than its threshold,
    /// and the preparation of a build folder can take minutes),
    /// so a retried start needs a new folder and link rather than the removed path of the first command.
    /// The old link and folder are removed when its value drops.
    pub fn command_again(&mut self) -> Command {
        if self.through_descriptor {
            // What: a new folder and link for this start, or none when this machine gives no folder now.
            // Why: the previous start's link may already have gone, and the retry needs a path that stands.
            self.start_name = StartName::make(self.named.as_os_str(), &self.file);
        }
        return self.command();
    }
}
