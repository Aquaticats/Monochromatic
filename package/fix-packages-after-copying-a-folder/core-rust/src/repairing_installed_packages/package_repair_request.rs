//! What:
//!  What a repair of a new worktree reads and is asked:
//! the person's switches,
//! what the process offers,
//! and the request
//!  that holds both with the paths of the repair.
//! Why:
//!  The repair and each tool's repair (pnpm,
//! Cargo,
//! the toolchain) all read these,
//! and the repair imports the tools;
//! the shared types live in a file that imports none of them,
//! so no two of these files use each other in a loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RepairRequest = { manifestDirectories: Result<string[], string> | undefined; commonDirectory: CommonDirectoryAskedAtMostOnce; gitProgram: string; source: string; destination: string; switch: RepairSwitch; environment: RepairEnvironment; exclusiveWrite: ExclusiveWrite; encodedNameOfAPath: EncodedNameOfAPath };
//! ```

/// The one exclusive,
/// synced write the program makes for a record this repair keeps,
/// which the lock repair's two copies are written with.
use crate::repairing_installed_packages::package_repair_cargo_lock_keeping_the_bytes::ExclusiveWrite;
/// The program's own encoder of a path into the name a directory is made from,
/// which names the directory a lock's displaced copies stand in.
use crate::repairing_installed_packages::package_repair_cargo_lock_names::EncodedNameOfAPath;
/// The two bounds one tool runs under.
use crate::repairing_installed_packages::package_repair_command_answers::ToolLimits;
/// Operating-system text,
/// and its borrowed form.
use std::ffi::{
    OsStr,
    OsString,
};
/// The wait the caller's ask makes,
/// and the box it travels in.
use std::future::Future;
/// A borrowed filesystem path,
/// and the owned one the request's list travels as.
use std::path::{
    Path,
    PathBuf,
};
/// The pointer that pins a boxed wait.
use std::pin::Pin;
/// A length of time.
use std::time::Duration;

/// The options of `worktree add` whose value is the next argument.
const VALUE_OPTIONS: &[&str] = &["-b", "-B", "--reason"];

/// How long one tool may show no sign of work before it is stopped;
/// a hung tool must not hold an add forever,
/// and a tool that works (an install that downloads for a long time) is never stopped for being slow.
///  Citation:
/// none,
/// and **unmeasured as a quiet window**.
/// The figure was the wall-clock limit of a tool,
/// and no log held a quiet gap before `quiet_ledger.rs`;
/// the add timing record now carries the longest gap of each tool under `quiet`
///  (`doc/planning/cli-git-shipped-limits-audit.md`,
/// "Package repair tool limit,
/// 600 seconds").
/// Owner pick 9 of that audit,
///  the coordinator's under the owner's delegation and open to the owner's veto:
/// end only on no progress.
pub const TOOL_QUIET_WINDOW: Duration = Duration::from_secs(600);

/// The longest one package-manager tool of a worktree repair (`pnpm install`,
/// `cargo metadata`,
/// `cargo clean`,
/// and the toolchain program's `install`,
/// `chromapm`) runs,
/// whatever it shows,
/// before the wrapper ends it with its whole process group.
/// The quiet window of 600 seconds
///  (`package_repair.rs`) ends a tool that shows nothing;
/// this ends one that keeps showing something (owner,
/// 2026-11-04,
/// "Silence
///  plus a ceiling (Recommended)":
/// "Keep ending on silence,
/// and add a generous overall ceiling per tool,
/// measured from real runs,
///  after which it's ended with an error naming the tool.
/// Con:
/// an extremely slow but working run on a huge repository can hit the ceiling").
///  Measured:
/// the add timing log of this repository (79 adds,
/// 2026-11-03T08:55:46Z to 2026-11-04T13:53:17Z;
/// 69 of them hold the per-tool `work` figures):
/// the longest `pnpm install` stage took 53.1 s,
/// the longest toolchain install stage 30.0 s,
/// and the longest whole Cargo stage 211.2 s (it holds every `cargo metadata` and `cargo clean` of an add,
/// 34 workspaces at most,
/// so it bounds any one of them).
/// Margin:
/// the smallest whole number of minutes that is at least five times the longest,
/// the factor the service-side ceilings use (`SERVICE_HOLD_CEILING`),
/// so 5 times 211.2 s is 1,056 s and 18 minutes is 1,080 s.
/// The sample is one repository over two days with warm package stores,
/// no cold `pnpm install` of a large dependency graph.
pub const REPAIR_TOOL_CEILING: Duration = Duration::from_secs(18 * 60);

/// What:
///  The switches of the person's `git worktree add` that change what a repair may do.
/// Why:
///   `--quiet` silences the report of success,
/// and `--no-checkout` asks for a worktree with no files,
/// which no tool can repair and which the wrapper leaves exactly as Git made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepairSwitch = { quiet: boolean; noCheckout: boolean };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RepairSwitch {
    /// Whether the person passed `--quiet` (or `-q`).
    pub quiet: bool,
    /// Whether the person passed `--no-checkout`.
    pub no_checkout: bool,
}

/// Whether a letter of a short-option cluster is `b` or `B`,
/// the options of `worktree add` that take a branch name.
///  `&u8` borrows the letter,
/// as `position` hands it over.
fn is_branch_letter(flag: &u8) -> bool {
    return *flag == b'b' || *flag == b'B';
}

impl RepairSwitch {
    /// What:
    ///  Read the switches from the arguments of a Git command.
    /// Why:
    ///   The ladder's plan declines forms it does not know (such as `--no-checkout`),
    /// so the switches are read from the arguments themselves:
    /// only the words after `worktree add`,
    /// up to `--` or `--end-of-options`,
    /// and never the value of an option.
    ///  Both terminators end the options in Git's own `parse-options`,
    /// and so they do here:
    /// a destination literally named `--no-checkout` stands after `--end-of-options`,
    /// where Git checks the worktree out,
    /// and reading it as the switch would skip the repair of a worktree that has files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromArguments(args: string[]): RepairSwitch;
    /// ```
    pub fn from_arguments(arguments: &[OsString]) -> RepairSwitch {
        let mut found: RepairSwitch = RepairSwitch::default();
        let mut add_position: Option<usize> = None;
        for (position, pair) in arguments.windows(2).enumerate() {
            if pair[0] == "worktree" && pair[1] == "add" {
                add_position = Some(position);
                break;
            }
        }
        let Some(add_at) = add_position else {
            return found;
        };
        let mut words = arguments[add_at + 2..].iter();
        while let Some(word) = words.next() {
            let bytes: &[u8] = word.as_encoded_bytes();
            // `--` and `--end-of-options` both end Git's options (parse-options.c:1113-1125), as
            // `src/worktree/worktree_add_plan.rs` reads them for the operands of the same command.
            if bytes == b"--" || bytes == b"--end-of-options" {
                break;
            }
            let mut takes_value: bool = false;
            for option in VALUE_OPTIONS {
                if bytes == option.as_bytes() {
                    takes_value = true;
                    break;
                }
            }
            if takes_value {
                words.next();
            } else if bytes == b"--quiet" {
                found.quiet = true;
            } else if bytes == b"--no-checkout" {
                found.no_checkout = true;
            } else if bytes == b"--checkout" {
                found.no_checkout = false;
            } else if bytes.len() > 1 && bytes[0] == b'-' && bytes[1] != b'-' {
                // A bundle of short flags: `q` quiets, and the first flag that takes a value ends the bundle.
                let flags: &[u8] = &bytes[1..];
                let end: usize = match flags.iter().position(is_branch_letter) {
                    Some(at) => at,
                    None => flags.len(),
                };
                found.quiet |= flags[..end].contains(&b'q');
                if end + 1 == flags.len() {
                    words.next();
                }
            }
        }
        return found;
    }
}

/// What:
///  How many threads the repairs use together on a host that offers `available`.
/// Why:
///   The repair of each Cargo workspace and each tool touches state of its own,
/// so the host's whole budget is the limit (the standard library reads it from the CPU quota of the control group,
/// so a capped session gets its own share);
/// a host that reports nothing still runs one worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// workersFor(navigator.hardwareConcurrency)
/// ```
pub fn workers_for(available: usize) -> usize {
    return available.max(1);
}

/// What:
///  Everything a repair holds of the process that started it:
/// the search path tools are found on,
/// the bounds every tool and every notice of one runs under,
/// how many threads the repairs may use,
/// and the directory that process was started in,
/// as a path or as the operating system's own words for why there is none.
/// Why:
///   Tests give fixtures instead of the real environment,
/// and the wrapper reads the process once per environment it builds,
///  so every value here is read where a caller builds a repair's request and handed to the repair as a value.
///  The directory travels as the two outcomes `PathBuf` and `String` carry rather than as the program's own type
///  (the program's `foundation/start_directory.rs`),
///  because a library may name no file of the program:
///  the repair reads no directory and reads no ceiling of its own,
///  so the library stands alone and no file of it asks the process again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepairEnvironment = { searchPath?: string; quietWindow: number; connectedWindow: number; ceiling: number; noticeAfter: number; startCeiling: number; noticeWriteCeiling: number; workers: number; cargoBuildBuildDir?: string; cargoBuildTargetDir?: string; cargoTargetDir?: string; cargoHome?: string; startDirectory: string | Error };
/// ```
#[derive(Clone, Debug)]
pub struct RepairEnvironment {
    /// The search path programs are found on;
    /// the person's `PATH`.
    pub search_path: Option<OsString>,
    /// How long one tool may show no sign of work before it is stopped.
    pub quiet_window: Duration,
    /// How long one tool whose connection to a remote is open may show no sign of work before it is stopped,
    ///  which is the program's figure and arrives from it:
    ///  a library that read the program's own ceiling could not stand beside another program.
    pub connected_window: Duration,
    /// The longest one tool runs,
    /// whatever it shows (`REPAIR_TOOL_CEILING`).
    pub ceiling: Duration,
    /// How long a tool of this repair runs before a line says what it waits for,
    /// which the program's `REPAIR_TOOL_NOTICE_AFTER` gives.
    pub notice_after: Duration,
    /// How long a tool of this repair is given to start,
    /// which the program's `REPAIR_TOOL_START_CEILING` gives.
    pub start_ceiling: Duration,
    /// How long the line that says what a tool waits for is given to be written,
    /// which the program's `REPAIR_NOTICE_WRITE_CEILING` gives.
    pub notice_write_ceiling: Duration,
    /// The most threads the repairs use together.
    pub workers: usize,
    /// What:
    ///  The value of Cargo's `CARGO_BUILD_BUILD_DIR` variable,
    ///  or nothing when it is unset.
    /// Why:
    ///  The placement reading chooses it over every configuration file,
    ///  and an unset variable is not the same as an empty one.
    pub cargo_build_build_dir: Option<OsString>,
    /// What:
    ///  The value of Cargo's `CARGO_BUILD_TARGET_DIR` variable,
    ///  or nothing when it is unset.
    /// Why:
    ///  Cargo reads it as the environment spelling of `build.target-dir`,
    ///  below the older `CARGO_TARGET_DIR` variable.
    pub cargo_build_target_dir: Option<OsString>,
    /// What:
    ///  The value of Cargo's `CARGO_TARGET_DIR` variable,
    ///  or nothing when it is unset.
    /// Why:
    ///  Cargo chooses it before `build.target-dir`,
    ///  and a relative value resolves against the manifest directory.
    pub cargo_target_dir: Option<OsString>,
    /// What:
    ///  Cargo's home directory,
    ///  whose `config` or `config.toml` is the user-level configuration,
    ///  or nothing when the program could not determine it.
    /// Why:
    ///  Cargo reads that file for every manifest directory,
    ///  and a missing home is a reading the placement cannot complete.
    pub cargo_home: Option<PathBuf>,
    /// The directory the process that repairs was started in,
    ///  read where the program builds that request,
    ///  once per repair environment;
    ///  a relative search path entry of a tool names a directory of it.
    ///  The outcome is the path,
    ///  or the operating system's own words for why a process has no directory to name.
    ///  A control names the fixture its repair happens in.
    pub start_directory: Result<PathBuf, String>,
}

impl RepairEnvironment {
    /// What:
    ///  The bounds one tool of this repair runs under,
    ///  which are the six durations this environment carries.
    /// Why:
    ///   One tool is run by one call,
    ///  and that call takes every bound it reads as one value,
    ///  so a ceiling has one owner and no file of a run reads one for itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const limits = (environment) => ({ window: environment.quietWindow, connectedWindow: environment.connectedWindow, ceiling: environment.ceiling, noticeAfter: environment.noticeAfter, start: environment.startCeiling, noticeWriteCeiling: environment.noticeWriteCeiling });
    /// ```
    pub fn limits(&self) -> ToolLimits {
        return ToolLimits {
            window: self.quiet_window,
            connected_window: self.connected_window,
            ceiling: self.ceiling,
            notice_after: self.notice_after,
            start: self.start_ceiling,
            notice_write_ceiling: self.notice_write_ceiling,
        };
    }

    /// The search path as a borrowed value.
    pub fn path(&self) -> Option<&OsStr> {
        return self.search_path.as_deref();
    }
}

/// What:
///  The variables a tool's own children read:
/// the search path the add resolved the program on.
/// Why:
///   A repair's tool is a program that starts others (in this repository the pnpm-shadow runs the real pnpm,
/// and the toolchain program runs `pnpm` and `cargo`),
/// and the owner decided the repair starts what the person's path names.
/// A service runs on its own path,
/// which may hold another pnpm or none,
/// so the recorded path is handed to the tool itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withThePersonsPath = (environment) => environment.searchPath === undefined ? [] : [['PATH', environment.searchPath]];
/// ```
pub fn with_the_persons_path(environment: &RepairEnvironment) -> Vec<(OsString, OsString)> {
    return match environment.path() {
        None => Vec::new(),
        Some(search_path) => vec![(OsString::from(PATH_VARIABLE), search_path.to_os_string())],
    };
}

/// What:
///  The variable a tool's children find their programs on.
/// Why:
///  The program reads the person's path out of this variable where the repair begins,
///  so the name is spelled once here and the repair names it.
pub const PATH_VARIABLE: &str = "PATH";

/// What:
///  Everything one repair needs.
/// Why:
///   One request per new worktree keeps the call sites short,
/// and the caller hands in what Git taught it,
/// so the repair runs no Git and reads no module of this program.
///  A fact the repair returns before it reads is handed as `None`,
/// so the caller asks Git for no answer that nobody reads:
/// an add Git fills no files for pays no Git process for the repair it does not run.
///  The common directory is handed as the caller's own ask,
/// because its two readers read it late and most repairs never read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepairRequest = { manifestDirectories: Result<string[], string> | undefined; commonDirectory: CommonDirectoryAskedAtMostOnce; gitProgram: string; source: string; destination: string; switch: RepairSwitch; environment: RepairEnvironment };
/// ```
pub struct RepairRequest<'a> {
    /// The directories of the worktree's tracked `Cargo.toml` files,
    /// which the caller lists with `git ls-files` before it calls,
    /// or the words that say why Git could not list them,
    /// and `None` where the caller asked Git for nothing because the repair returns before it reads one.
    pub manifest_directories: Option<Result<&'a [PathBuf], &'a str>>,
    /// The repository's common Git directory,
    /// which the repair asks its caller's ask for the first time one of its readers uses it,
    /// so an add whose repair reads none pays no Git process for it.
    /// The hand-over of a filling is queued under it.
    pub common_directory: &'a CommonDirectoryAskedAtMostOnce,
    /// The real Git program the caller resolved,
    /// which the hand-over of a filling names to the route it wakes.
    /// The repair runs it for no other purpose.
    pub git_program: &'a Path,
    /// The checkout the ignored files came from;
    /// never written.
    pub source: &'a Path,
    /// The new worktree.
    pub destination: &'a Path,
    /// The person's switches.
    pub switch: RepairSwitch,
    /// What the repairs read from the process.
    pub environment: &'a RepairEnvironment,
    /// The one exclusive,
    /// synced write of a private file every record this repair keeps is written with:
    /// the path and the bytes go in,
    /// and the operating system's own error comes back.
    /// The program hands its own `write_exclusive_synced`,
    /// which holds a name in process while it publishes,
    /// falls back to a checked rename on a disk that has neither a rename that refuses to replace nor hard links,
    /// and syncs the bytes;
    /// the repair may name no file of the program,
    /// so the write travels in on the request.
    pub exclusive_write: ExclusiveWrite,
    /// The program's own encoding of a path into the name a directory is made from,
    /// which every copy of a displaced lock is kept under.
    /// The library builds no such text itself:
    /// the plan's decision for this helper says the library takes the encoded name its caller builds
    /// (`doc/planning/cli-git-source-layout-target-tree.md`,
    ///  "Round 5's rest:
    ///  five questions of the round that wrote its briefs,
    ///  decided,
    ///  and the rows measured"),
    /// so the program hands its own encoder here,
    /// as it hands the write above.
    /// A lock belongs to one workspace and a request to a whole repair,
    /// so this is the encoder rather than one directory:
    /// the lane encodes each workspace's own lock with it.
    pub encoded_name_of_a_path: EncodedNameOfAPath,
}

/// What:
///  The repository's common Git directory,
///  asked through the caller's own ask the first time a reader of the repair reads it,
/// and answered from that one answer every time after.
/// Why:
///  A repair reads this fact in two places only:
/// the Cargo lane,
/// once the worktree has manifests and the `cargo` program is on the search path,
/// and the relink hand-over,
/// once a tool is needed.
/// A caller that asked before the repair started cost every ordinary add one Git process in series that nothing read.
/// The ask is a value rather than a function here,
/// because the folder this file stands in may name no folder that runs Git,
/// so the caller writes the ask and hands it in as one boxed closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CommonDirectoryAskedAtMostOnce { #asked?: Promise<string>; async named(): Promise<string> { return (this.#asked ??= await this.ask()); } }
/// ```
pub struct CommonDirectoryAskedAtMostOnce {
    /// What:
    ///  The caller's ask,
    /// one wait that runs Git and answers the directory or the words that say why Git named none.
    /// Why:
    ///  The repair decides when to ask,
    /// and the Git call stays in the caller's own folder,
    /// so no file of the repair runs Git.
    ask: Box<
        dyn Fn() -> Pin<Box<dyn Future<Output = Result<PathBuf, String>> + Send>> + Send + Sync,
    >,
    /// What:
    ///  The one answer,
    /// or the words that say why Git named none,
    /// held in a cell two lanes of one repair may await.
    /// Why:
    ///  The Cargo lane and the relink hand-over run beside each other,
    /// so without a cell the second lane would start a second Git.
    asked: tokio::sync::OnceCell<Result<PathBuf, String>>,
}

impl CommonDirectoryAskedAtMostOnce {
    /// What:
    ///  The value for one worktree,
    /// made from the caller's ask before anything is asked of Git.
    /// Why:
    ///  The caller of a repair builds it where the add's other facts are gathered,
    /// and it starts no process until a reader asks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const common = new CommonDirectoryAskedAtMostOnce(ask);
    /// ```
    pub fn of(
        ask: Box<
            dyn Fn() -> Pin<Box<dyn Future<Output = Result<PathBuf, String>> + Send>> + Send + Sync,
        >
    ) -> CommonDirectoryAskedAtMostOnce {
        // What: `new` makes the cell that holds no answer yet; the ask is kept as it was handed in.
        // Why:  the cell is what keeps the ask to one, and nothing runs until a reader reads.
        return CommonDirectoryAskedAtMostOnce {
            ask,
            asked: tokio::sync::OnceCell::new(),
        };
    }

    /// What:
    ///  The repository's common Git directory,
    ///  asked through the caller's ask the first time this is read.
    /// Why:
    ///  An add whose repair never uses the directory starts no Git process for it,
    /// and an add whose two lanes both use it pays one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async named(): Promise<string> { return (this.#asked ??= await this.ask()); }
    /// ```
    pub async fn named(&self) -> Result<PathBuf, String> {
        // What: `get_or_init` runs the caller's ask only while the cell holds no answer, and hands every caller a
        //       borrow of the one answer the cell keeps; `return async { ... }` gives it the wait that ask makes.
        // Why:  the two lanes of one repair meet here, and one Git process answers both.
        let answer: &Result<PathBuf, String> = self
            .asked
            .get_or_init(|| {
                return async {
                    return (self.ask)().await;
                };
            })
            .await;
        // What: `clone` hands the reader its own copy of the answer the cell keeps, a `PathBuf` or the words.
        // Why:  the borrow ends with this call, and the repair owns what it goes on to use.
        return answer.clone();
    }
}

/// What:
///  The manifest folders a repair is given,
/// lent from the owned answer a caller holds,
///  or `None` where the caller asked Git for nothing.
/// Why:
///  A caller keeps each answer as an owned value and the request lends it,
///  so the conversion is written once for both callers,
///  and the state "the repair answers before it reads this" travels as `None` rather than as an answer:
///  an add whose repair returns first pays no Git process for a fact nothing reads.
///  No generic stands here:
///  the two facts are one list of paths and one path,
///  so each has its own two lines and a reader of either keeps one concrete type in mind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lent = (answer) => answer === undefined ? undefined : answer;
/// ```
pub fn lent_manifest_directories(
    answer: &Option<Result<Vec<PathBuf>, String>>
) -> Option<Result<&[PathBuf], &str>> {
    // What: `as_ref` lends the answer instead of moving it, and `Result::as_deref` turns the owned list into the
    //       slice the repair reads; `given` names the lent answer, because this crate refuses a shadowed binding.
    // Why:  the caller keeps the answer for the length of the repair's call.
    return answer
        .as_ref()
        .map(|given| return given.as_deref().map_err(String::as_str));
}
