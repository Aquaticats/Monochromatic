//! The typed host seam and its production implementation for planted guard runs.
//!
//! What:
//!  `PlantedGuardHost` exposes the Podman commands,
//!  text reads and writes and console line one planted control uses.
//! Why:
//!  Tests replay recorded inert stand-ins while production runs the shared process supervisor and standard filesystem.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runCommand } from './native-verification-process.ts';
//! // import { readFile, writeFile } from 'node:fs/promises';
//! ```

/// Import the shared planted-evidence refusal type.
///
/// What:
///     `PlantedEvidenceError` carries NativeVerificationError,
///     Node-style IO errors and tooling errors.
///     Its sibling a plain `String` would lose the error class name and Node code.
/// Why:
///     run failures and file refusals compare by name,
///     code and exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the shared captured command outcome.
///
/// What:
///     `CommandOutcome` holds optional status,
///     optional signal name and both captured streams.
///     Its sibling `std::process::Output` has no TypeScript signal name.
/// Why:
///     the production runner and recorded stand-in answer with the same outcome type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandOutcome = { status?: number; signal?: string; stdout: string; stderr: string };
/// ```
use git_policy_cli_container_tests::base_image_command_process::CommandOutcome;
/// Import the shared process-supervisor command request.
///
/// What:
///     `CommandRequest` holds a program,
///     complete argument array,
///     capture and allow-failure flags,
///     optional environment and optional deadline.
///     Its sibling a shell string would let a shell split arguments.
/// Why:
///     every Podman command executes directly through the shared supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandRequest = { command: string; args: readonly string[]; capture: boolean; allowFailure: boolean };
/// ```
use git_policy_cli_container_tests::base_image_command_process::CommandRequest;
/// Import the shared process-supervisor runner.
///
/// What:
///     `run_command` starts a child without a shell,
///     captures both streams and reports nonzero exits as refusals unless allowed.
///     Its sibling spawning `Command` directly would bypass the shared wait and stop.
/// Why:
///     the planted runner uses the repository's existing verification process helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-verification-process.ts';
/// ```
use git_policy_cli_container_tests::base_image_command_process::run_command;
/// Import standard filesystem read and write calls.
///
/// What:
///     `fs::read` and `fs::write` are direct filesystem operations without a shell.
///     Their siblings `File` handles would need explicit closing in the trait implementation.
/// Why:
///     the runner reads the image copy,
///     writes the planted copy and writes the evidence log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// Import the sink trait for one captured console line.
///
/// What:
///     `Write` lets the production host print to an injected sink.
///     Its sibling raw `println!` would write to global stdout and cannot be captured in one process.
/// Why:
///     run functions stay testable without changing process output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line);
/// ```
use std::io::Write;
/// Import borrowed file paths.
///
/// What:
///     `Path` is a borrowed filesystem path;
///     its sibling `PathBuf` owns a path the caller keeps.
/// Why:
///     host operations borrow each path for one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string path
/// ```
use std::path::Path;

/// The external effects one planted control performs.
///
/// What:
///     `PlantedGuardHost` provides Podman command execution,
///     text file reading and writing and console line output.
///     Its siblings a struct of closures and a free function per OS call would thread state less clearly.
/// Why:
///     production and tests share one runner while tests supply recorded inert stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface PlantedGuardHost {
///   runPodman(args: readonly string[], allowFailure: boolean): Promise<CommandOutcome>;
///   readText(path: string): Promise<string>;
///   writeText(path: string, text: string): Promise<void>;
///   log(line: string): void;
/// }
/// ```
pub trait PlantedGuardHost {
    /// Run one complete `podman` argument array.
    fn run_podman(
        &mut self,
        args: &[String],
        allow_failure: bool,
    ) -> Result<CommandOutcome, PlantedEvidenceError>;
    /// Read one file as JavaScript's UTF-8 decoding does.
    fn read_text(
        &mut self,
        path: &Path,
    ) -> Result<String, PlantedEvidenceError>;
    /// Write one text file,
    /// creating or replacing it.
    fn write_text(
        &mut self,
        path: &Path,
        text: &str,
    ) -> Result<(), PlantedEvidenceError>;
    /// Emit one console line without its trailing newline.
    fn log_line(
        &mut self,
        line: &str,
    );
}

/// Production host backed by the shared supervisor and the filesystem.
///
/// What:
///     `NativePlantedGuardHost` borrows one stdout sink and implements every host effect.
///     Its sibling a global stdout host would make in-process tests share output.
/// Why:
///     callers print console lines to a chosen sink while commands use the shared runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativePlantedGuardHost {
///   constructor(private readonly stdout: string[]) {}
/// }
/// ```
pub struct NativePlantedGuardHost<'sink> {
    /// Sink receiving each logged line followed by one newline.
    stdout: &'sink mut dyn Write,
}

/// Methods that build and use one production host.
impl<'sink> NativePlantedGuardHost<'sink> {
    /// Borrow one output sink as a planted guard host.
    ///
    /// What:
    ///     `new` stores the borrowed sink without taking ownership.
    ///     Its sibling owning a `Vec<u8>` would prevent the caller reading printed lines.
    /// Why:
    ///     production supplies stdout and tests may supply to a buffer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativePlantedGuardHost({ stdout });
    /// ```
    pub fn new(stdout: &'sink mut dyn Write) -> NativePlantedGuardHost<'sink> {
        // What: Store the borrowed sink in the host record.
        // Why:  Each log call writes through this one borrow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { stdout };
        // ```
        return NativePlantedGuardHost {
            stdout,
        };
    }
}

/// Production effects through the shared process runner and standard filesystem.
impl PlantedGuardHost for NativePlantedGuardHost<'_> {
    /// Run `podman` with this complete argument array through the shared supervisor.
    ///
    /// What:
    ///     Builds one captured request with no deadline and maps its refusal sentence to the planted error.
    ///     Its sibling a shell line would interpret arguments and lose the exact step sentence.
    /// Why:
    ///     the planted runner uses the already ported verification process semantics.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runCommand({ command: 'podman', args, capture: true, allowFailure });
    /// ```
    fn run_podman(
        &mut self,
        args: &[String],
        allow_failure: bool,
    ) -> Result<CommandOutcome, PlantedEvidenceError> {
        // What: `request` specifies the captured Podman command with no custom environment or deadline.
        // Why:  The TypeScript call inherits the process environment and passes no deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const request = { command: 'podman', args, capture: true, allowFailure: allow_failure };
        // ```
        let request: CommandRequest<'_> = CommandRequest {
            program: "podman",
            args,
            capture: true,
            allow_failure,
            environment: None,
            deadline: None,
        };
        // What: Run the request and convert a shared refusal into a NativeVerificationError value.
        // Why:  Planted control callers compare the class name and exact sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return await runCommand(request); }
        // catch (error) { throw new NativeVerificationError(error.message); }
        // ```
        return match run_command(&request) {
            Ok(outcome) => Ok(outcome),
            Err(error) => Err(PlantedEvidenceError::verification(String::from(
                error.message(),
            ))),
        };
    }

    /// Read one file and replace invalid UTF-8 sequences as Node does.
    ///
    /// What:
    ///     Reads the whole file as bytes and decodes UTF-8 lossily.
    ///     Its sibling `fs::read_to_string` would refuse invalid bytes where Node `readFile(..., 'utf8')` replaces them.
    /// Why:
    ///     the image copy text comparison must match the TypeScript decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readFile(imageCopy, 'utf8');
    /// ```
    fn read_text(
        &mut self,
        path: &Path,
    ) -> Result<String, PlantedEvidenceError> {
        // What: `bytes` holds the file's complete bytes or a typed Node-style refusal.
        // Why:  Node reads raw bytes before decoding them as UTF-8.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = await readFile(path);
        // ```
        let bytes: Vec<u8> = match fs::read(path) {
            Ok(content) => content,
            Err(error) => return Err(PlantedEvidenceError::from_io(&error)),
        };
        // What: Decode the bytes lossily into an owned string.
        // Why:  Invalid UTF-8 becomes replacement characters as in Node's UTF-8 decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bytes.toString('utf8');
        // ```
        return Ok(String::from_utf8_lossy(bytes.as_slice()).into_owned());
    }

    /// Write one text file through the standard library.
    ///
    /// What:
    ///     Creates or truncates `path` and writes the UTF-8 bytes of `text`.
    ///     Its sibling atomic write would add a temporary sibling the TypeScript does not create.
    /// Why:
    ///     the planted copy and evidence log are written with the plain `writeFile` semantics.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeFile(path, text);
    /// ```
    fn write_text(
        &mut self,
        path: &Path,
        text: &str,
    ) -> Result<(), PlantedEvidenceError> {
        // What: Match the write result and convert an IO failure to its Node-style error fields.
        // Why:  Missing parents and directory destinations keep their Node code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeFile(path, text);
        // ```
        return match fs::write(path, text.as_bytes()) {
            Ok(()) => Ok(()),
            Err(error) => Err(PlantedEvidenceError::from_io(&error)),
        };
    }

    /// Write one console line and one newline to the borrowed sink.
    ///
    /// What:
    ///     `writeln!` appends the line plus a newline and ignores sink failure.
    ///     Its sibling `console.log` would write to global stdout.
    /// Why:
    ///     the TypeScript console line ends with one newline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(line);
    /// ```
    fn log_line(
        &mut self,
        line: &str,
    ) {
        // What: Write the line and newline into the borrowed sink.
        // Why:  The sink receives the same console output bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stdout.write(`${line}\n`);
        // ```
        let _written: std::io::Result<()> = writeln!(self.stdout, "{line}");
    }
}
