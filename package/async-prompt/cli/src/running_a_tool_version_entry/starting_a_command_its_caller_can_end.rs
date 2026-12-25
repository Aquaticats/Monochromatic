//! What:
//! Starts one entry's command as a child process and lets its caller end it.
//! Why:
//! Every tool-version command may be slow,
//! and when a command starts or a new prompt appears the worker ends whatever is still running.
//! The caller gets a handle whose `end` method kills the child,
//! and a result that is `None` when the child was ended or failed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class StartedCommand {
//!   end(): void;
//!   result(): string | undefined;
//! }
//! ```

/// Import the borrowed operating system name type.
/// What:
/// `OsStr` is a borrowed view of a path or variable value whose bytes may be any the operating system allows.
/// Its sibling `OsString` owns its bytes.
/// Why:
/// The snapshot's `PATH` value is borrowed as an `OsStr` for the platform's own path splitting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::ffi::OsStr;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads file metadata.
/// Its functions hand back a failure as a value instead of throwing it.
/// Why:
/// Finding a program on the child's `PATH` checks that the file exists,
/// is a file and carries an execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The command runs in the prompt's folder and the found program is an owned path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the Unix permission bits.
/// What:
/// `PermissionsExt` adds `mode` to file permissions on Unix.
/// Why:
/// A candidate program on `PATH` must have at least one execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's statSync(path).mode carries the same permission bits.
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Import the way to start a program.
/// What:
/// `Command` describes a program,
/// its arguments,
/// its folder and its environment,
/// and starts it as a child process.
/// Why:
/// Each entry's `run` list names one program and its arguments,
/// and the prompt needs that child to be endable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the started child.
/// What:
/// `Child` is the running program the operating system gave this process.
/// Why:
/// The handle keeps the child so the caller can kill it or wait for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;

/// Import the empty and piped stream settings.
/// What:
/// `Stdio` says where the child's standard input,
/// output and error streams come from.
/// Why:
/// A prompt gives its children no terminal input and reads both output streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn options stdin: 'ignore', stdout: 'pipe', stderr: 'pipe'
/// ```
use std::process::Stdio;

/// What:
/// Import the machine view that holds the environment the child inherits.
/// `MachineThePromptRunsOn` keeps a file-tree root and the environment map.
/// Why:
/// Tests pass a snapshot with a stand-in `PATH` and disposable folders,
/// and the real prompt passes its own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// What:
/// Import the precautions every tool command's environment gets.
/// Why:
/// One list holds `RUSTUP_AUTO_INSTALL=0` and anything else a prompt's child must not do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PRECAUTIONS } from './the_precautions_a_tool_command_runs_with.ts';
/// ```
use crate::running_a_tool_version_entry::the_precautions_a_tool_command_runs_with::PRECAUTIONS;

/// What:
/// Import the function that turns a command's output into the entry's version text.
/// Why:
/// `StartedCommand::result` reads the output and puts the version text into one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { versionTextFromOutput } from './a_commands_output_as_version_text.ts';
/// ```
use crate::running_a_tool_version_entry::a_commands_output_as_version_text::version_text_from_output;

/// What:
/// Import the compiled output pattern type.
/// `OutputPattern` is the pattern and its source text,
/// or `None` when the entry has no pattern.
/// Why:
/// The command's result is the text the pattern keeps,
/// or the trimmed output when no pattern was configured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type OutputPattern } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::OutputPattern;

/// What:
/// One command started for a tool-version entry and still owned by its caller.
/// Why:
/// The worker can keep the handle while other work runs,
/// and can kill the child if a command starts or a new prompt appears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StartedCommand {
///   private child: ChildProcess;
///   private outputPattern: OutputPattern | undefined;
/// }
/// ```
pub struct StartedCommand {
    /// The running child process.
    child: Child,
    /// The entry's output pattern,
    /// or `None` when the whole output is the value.
    output_pattern: Option<OutputPattern>,
}

/// What:
/// Looks one program up on the `PATH` the child will have.
/// `Option<PathBuf>` is the program's full path or nothing when it is not found.
/// Why:
/// A tool that is not installed gives no result,
/// and Starship resolves every command explicitly instead of letting the current folder win.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findProgramOnPath(program: string, path: string | undefined): string | undefined
/// ```
fn find_program_on_path(
    program: &str,
    path: Option<&OsStr>,
) -> Option<PathBuf> {
    // What:
    // `program.contains(std::path::MAIN_SEPARATOR) || program.contains('/')` tests both separator spellings;
    // on Unix `MAIN_SEPARATOR` is `/` (siblings: `\\` is Windows's separator)
    // and on Windows a drive path or backslash path counts as one.
    // Why:
    // A name with a separator is a path the configuration chose and is used as it is,
    // so `C:\Program Files\node.exe` must not be looked up as a bare program name on `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (program.includes('/') || program.includes(path.sep)) return program;
    // ```
    if program.contains(std::path::MAIN_SEPARATOR) || program.contains('/') {
        return Some(PathBuf::from(program));
    }
    // What:
    // `path` is the child's `PATH` variable as an `OsStr`, or `None` when it is unset.
    // `?` returns `None` when it is absent.
    // Why:
    // Without a `PATH` no bare program name can be found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (path === undefined) return undefined;
    // ```
    let path_value: &OsStr = path?;
    // What:
    // `std::env::split_paths` splits the platform's `PATH` syntax into its folders;
    // an empty element becomes the program's name relative to the current folder.
    // Why:
    // The split follows the platform's own separator and needs no UTF-8 text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of pathText.split(':')) { ... }
    // ```
    for directory in std::env::split_paths(path_value) {
        // What:
        // `directory.join(program)` puts the directory and the program name together.
        // Why:
        // This is one candidate in the ordered `PATH` search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(directory, program);
        // ```
        let candidate: PathBuf = directory.join(program);
        // What:
        // `is_executable_candidate(&candidate)` checks that the candidate is a file,
        // with an execute bit on Unix.
        // Why:
        // Only an executable file can be the program the shell would start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isExecutableFile(candidate)) return candidate;
        // ```
        if is_executable_candidate(&candidate) {
            return Some(candidate);
        }
        // What:
        // On Windows a bare program name such as `node` names the file `node.exe` on `PATH`.
        // Why:
        // Windows programs carry the executable suffix while the configuration names the program without it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (process.platform === 'win32' && path.extname(program) === '') {
        //   const suffixed = join(directory, program + '.exe');
        //   if (isExecutableFile(suffixed)) return suffixed;
        // }
        // ```
        #[cfg(not(unix))]
        if Path::new(program).extension().is_none() {
            // `suffixed_program` is the bare name with this platform's executable suffix appended.
            let suffixed_program: String =
                format!("{program}{}", std::env::consts::EXE_SUFFIX);
            // `suffixed_candidate` joins that name into this `PATH` folder.
            let suffixed_candidate: PathBuf = directory.join(suffixed_program);
            // `if is_executable_candidate(&suffixed_candidate)` returns the suffixed program when found.
            if is_executable_candidate(&suffixed_candidate) {
                return Some(suffixed_candidate);
            }
        }
    }
    return None;
}

/// What:
/// Says whether one `PATH` candidate is a program this system would start.
/// `bool` is true when the path is a regular file and,
/// on Unix,
/// has an execute bit;
/// its siblings `Option<bool>` and `Result<bool, Error>` would carry absence or a failure reason.
/// Why:
/// Only a real executable file counts as a program,
/// while Windows has no Unix execute bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExecutableCandidate(candidate: string): boolean {
///   const stat = tryStat(candidate);
///   if (stat === undefined || !stat.isFile()) return false;
///   return process.platform === 'win32' || (stat.mode & 0o111) !== 0;
/// }
/// ```
fn is_executable_candidate(candidate: &Path) -> bool {
    // What:
    // `fs::metadata(candidate)` asks for the file's metadata, following a symbolic link.
    // `.ok()` drops a missing file's error into `None`.
    // Why:
    // Only a found file can be the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = tryStat(candidate);
    // ```
    let metadata: Option<fs::Metadata> = fs::metadata(candidate).ok();
    // `let Some(file_metadata) = metadata else { return false; }` keeps only a found file.
    let Some(file_metadata) = metadata else {
        return false;
    };
    // `if !file_metadata.is_file()` rejects folders and other entries.
    if !file_metadata.is_file() {
        return false;
    }
    // What:
    // On Unix, `permissions().mode()` gives the permission bits;
    // `0o111` is the mask of all three execute bits.
    // Why:
    // A file without an execute bit cannot be started as a program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((fileMetadata.mode & 0o111) !== 0) return candidate;
    // ```
    #[cfg(unix)]
    {
        let mode: u32 = file_metadata.permissions().mode();
        let execute_bits_mask: u32 = 0o111;
        // `mode & execute_bits_mask != 0` is true when any execute bit is set.
        return mode & execute_bits_mask != 0;
    }
    // What:
    // Windows has no Unix execute bits, so a regular file named on `PATH` counts as a program.
    // Why:
    // The shell starts such a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.platform === 'win32';
    // ```
    #[cfg(not(unix))]
    {
        return true;
    }
}

/// What:
/// Starts the entry's command in the prompt's folder.
/// `Option<StartedCommand>` is the handle or `None` when the program could not be started or named nothing.
/// Why:
/// The caller needs a handle it can end,
/// and a missing program is an ordinary "no version" answer rather than a crash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startEntryCommand(
///   folder: string,
///   command: string[],
///   machine: MachineThePromptRunsOn,
///   outputPattern?: OutputPattern,
/// ): StartedCommand | undefined
/// ```
pub fn start_entry_command(
    folder: &Path,
    command: &[String],
    machine: &MachineThePromptRunsOn,
    output_pattern: Option<OutputPattern>,
) -> Option<StartedCommand> {
    // What:
    // `.first()` borrows the program name or gives `None` for an empty command list.
    // The `?` returns `None` from this function then.
    // Why:
    // The configuration already refuses an empty `run`,
    // but a caller may still pass one and must get no child instead of a panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = command[0];
    // if (program === undefined || program === '') return undefined;
    // ```
    let program: &String = command.first()?;
    if program.is_empty() {
        return None;
    }
    // What:
    // `machine.variable("PATH")` borrows the child's `PATH` value when set.
    // Why:
    // The same snapshot supplies the program lookup and the child environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = machine.variables.get('PATH');
    // ```
    let path: Option<&OsStr> = machine.variable("PATH");
    // `?` returns `None` from this function when the program is not found.
    let program_path: PathBuf = find_program_on_path(program.as_str(), path)?;
    // What:
    // `Command::new` describes a program to start without a shell.
    // Why:
    // The run list goes straight to the operating system as arguments,
    // so no shell interprets a tool's arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(programPath, command.slice(1), { cwd: folder });
    // ```
    let mut child_command: Command = Command::new(&program_path);
    // What:
    // `.args(&command[1..])` passes every argument after the program name.
    // Why:
    // The entry's `run` list is the program followed by its arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child_args = command.slice(1);
    // ```
    child_command.args(&command[1..]);
    // What:
    // `.current_dir(folder)` makes the child run in the prompt's folder.
    // Why:
    // Tools look at the current directory for project files and versions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.cwd = folder;
    // ```
    child_command.current_dir(folder);
    // What:
    // `.env_clear()` removes the inherited process environment,
    // and `.envs(machine.environment.iter())` puts the snapshot's variables back.
    // Why:
    // The snapshot is the environment the prompt was started with,
    // and in tests it keeps the child off the real machine's variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.env = Object.fromEntries(machine.environment);
    // ```
    child_command.env_clear();
    child_command.envs(machine.environment.iter());
    // What:
    // `for &(name, value) in PRECAUTIONS` walks the fixed list,
    // borrowing each name and value pair as two `&str`s.
    // Why:
    // Every child gets the precautions a prompt requires.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of PRECAUTIONS) { ... }
    // ```
    for &(name, value) in PRECAUTIONS {
        // What:
        // `.env(name, value)` sets or replaces one variable in the child.
        // Why:
        // A person's own environment cannot undo the precaution a prompt needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // child.env[name] = value;
        // ```
        child_command.env(name, value);
    }
    // What:
    // `.stdin(Stdio::null())` gives the child no terminal input,
    // `.stdout(Stdio::piped())` and `.stderr(Stdio::piped())` let us read its output.
    // Why:
    // A prompt never waits on a program reading the terminal,
    // and both streams carry a tool's version text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.stdin = 'ignore';
    // child.stdout = 'pipe';
    // child.stderr = 'pipe';
    // ```
    child_command.stdin(Stdio::null());
    child_command.stdout(Stdio::piped());
    child_command.stderr(Stdio::piped());
    // What:
    // `.spawn()` starts the child and gives the handle or a failure.
    // `.ok()` drops the failure and the `?` returns `None` from this function when it fails.
    // Why:
    // A program that cannot be started gives no version text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(...);
    // if (child.error) return undefined;
    // ```
    let child: Child = child_command.spawn().ok()?;
    // What:
    // The struct literal keeps the child and the pattern together in one value.
    // Why:
    // The caller holds one handle for both ending and reading the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new StartedCommand(child, outputPattern);
    // ```
    return Some(StartedCommand {
        child,
        output_pattern,
    });
}

/// What:
/// The handle's methods:
/// ending its child and waiting for its version text.
/// Why:
/// Both operations need the child this handle owns,
/// so only the handle can do them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StartedCommand {
///   end(): void {}
///   result(): string | undefined { return undefined; }
/// }
/// ```
impl StartedCommand {
    /// What:
    /// Ends the child process while it is running.
    /// Why:
    /// The worker calls this when a command starts or a new prompt appears,
    /// and an ended child must give no result.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// end(): void { this.child.kill('SIGKILL'); }
    /// ```
    pub fn end(&mut self) {
        // What:
        // `.kill()` sends the operating system's kill signal to the child.
        // The returned `Result` is ignored because the child may have ended already,
        // and an already-ended child is the outcome the caller wants.
        // Why:
        // Ending one child is the caller's cancellation step;
        // there is nothing useful to do when it ended a moment before.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.child.kill();
        // ```
        let _ended: std::io::Result<()> = self.child.kill();
    }

    /// What:
    /// Waits for a child that ran to completion and gives its version text,
    /// with empty text for a successful run that had nothing to show.
    /// `Option<String>` is the version text (possibly empty) or `None` when the child failed,
    /// was ended,
    /// or could not be waited for;
    /// its sibling `String` could not tell a failed run from one that had nothing to show.
    /// Why:
    /// A finished check with nothing to show must replace the folder's kept value,
    /// while a child that failed or was ended before finishing keeps it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// completedResult(): string | undefined {
    ///   const output = this.child.waitForOutput();
    ///   if (output === undefined || !output.status.success) return undefined;
    ///   return versionTextFromOutput(output.stdout, output.stderr, this.outputPattern) ?? '';
    /// }
    /// ```
    pub fn completed_result(self) -> Option<String> {
        // What:
        // `wait_with_output()` waits for the child and reads both output streams,
        // returning the finished output or an I/O failure.
        // `.ok()` drops the failure and the `?` returns `None` when waiting failed.
        // Why:
        // A child that could not be waited for gives no fresh result,
        // and a killed child comes back with a non-success status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = await waitForChild(this.child);
        // if (output === undefined) return undefined;
        // ```
        let output: std::process::Output = self.child.wait_with_output().ok()?;
        // What:
        // `output.status.success()` checks that the child exited with status 0 and no signal.
        // Why:
        // A child ended early or ending with a failing status gives no fresh result and keeps the old value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!output.status.success) return undefined;
        // ```
        let succeeded: bool = output.status.success();
        if !succeeded {
            return None;
        }
        // What:
        // `self.output_pattern.as_ref()` borrows the optional pattern as `Option<&OutputPattern>`.
        // Why:
        // The output function only reads the pattern while the handle is still owned here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = versionTextFromOutput(output.stdout, output.stderr, this.outputPattern);
        // ```
        let pattern: Option<&OutputPattern> = self.output_pattern.as_ref();
        // What:
        // `version_text_from_output(...)` reads the version text and returns `None` when the successful run had nothing to show;
        // `.unwrap_or_default()` replaces `None` with an empty owned `String`.
        // Why:
        // The worker must distinguish a completed check with nothing to show from a failed child.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text ?? '';
        // ```
        let text: String =
            version_text_from_output(&output.stdout, &output.stderr, pattern).unwrap_or_default();
        // `Some(text)` wraps the completed check's text (possibly empty) as a fresh result.
        return Some(text);
    }

    /// What:
    /// Waits for the child and gives the version text the entry's pattern keeps,
    /// or `None` when there is no text to show.
    /// Why:
    /// Its callers only ask for a non-empty version text,
    /// while the worker asks `completed_result` to tell a completed empty check apart from a failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// result(): string | undefined {
    ///   const text = this.completedResult();
    ///   return text === undefined || text.length === 0 ? undefined : text;
    /// }
    /// ```
    pub fn result(self) -> Option<String> {
        // What:
        // `completed_result()` consumes the handle and gives the finished text or `None` for a failure.
        // Why:
        // This method keeps the earlier answer that a silent or unmatched run has no version text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const completed = this.completedResult();
        // ```
        let completed: Option<String> = self.completed_result();
        // What:
        // `match completed` turns an empty text into `None` and keeps any non-empty text.
        // Why:
        // Callers of `result` treat an empty version as no version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (completed === undefined || completed.length === 0) return undefined;
        // return completed;
        // ```
        return match completed {
            // `Some(text) if !text.is_empty()` keeps a non-empty version text.
            Some(text) if !text.is_empty() => Some(text),
            // `_other` covers `None` from a failed child and `Some("")` from a run with nothing to show.
            _other => None,
        };
    }
}
