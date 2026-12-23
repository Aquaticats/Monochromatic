//! What:
//! Starts one prompt's worker as the leader of a new process group and returns at once.
//! Why:
//! The hook calls `async-prompt start` on the shell's hot path,
//! so it reads the configuration and creates the prompt's results folder,
//! then leaves the slow segment work to a detached worker
//! and prints the results folder path the shell reads.
//!
//! The liveness pipe is a numbered descriptor named by `--liveness-fd`.
//! The shell keeps the pipe's writing end open and hands the reading end to `start`;
//! `start` reopens it read-only,
//! closes every other inherited descriptor on the worker's exec,
//! and passes that descriptor number to the worker.
//! That choice keeps the worker's standard input,
//! output and error on `/dev/null`,
//! as the design requires,
//! and works even when the shell opened the pipe read-write to avoid blocking on a FIFO.
//!

/// Import the process environment and current folder readers.
/// What:
/// `std::env` holds `current_dir` and `current_exe`,
/// which give the working folder and this program's own binary path.
/// Why:
/// The worker runs in the folder the prompt shows and is started from this same binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const cwd = process.cwd();
/// const exe = process.execPath;
/// ```
#[cfg(unix)]
use std::env;

/// Import the file type,
/// its option builder and the folder lister.
/// What:
/// `File::open` opens the liveness path read-only;
/// `OpenOptions` opens the result pipe write-only without truncating it;
/// `read_dir` lists this process's `/proc/self/fd` entries so other inherited descriptors can be closed on exec.
/// Why:
/// The worker needs a read-only liveness descriptor and a write-only result notification descriptor,
/// and must not inherit the shell's writing end of the liveness pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, readdirSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::fs::{
    File,
    OpenOptions,
    read_dir,
};

/// Import the write trait.
/// What:
/// `Write` gives `write`,
/// `writeln` and `flush` to standard output and error.
/// Why:
/// `start` prints the results folder path and flushes it before returning,
/// and prints configuration notices without holding the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `process.stdout.write` writes.
/// ```
use std::io::Write;

/// Import the raw-descriptor reader and the borrowed descriptor wrapper.
/// What:
/// `AsRawFd` gives a `File`'s descriptor number;
/// `BorrowedFd` lends an existing descriptor number to a call without closing it.
/// Why:
/// The liveness file's number is passed to the worker,
/// and every other inherited descriptor is marked close-on-exec by number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Node descriptors are plain numbers.
/// ```
#[cfg(unix)]
use std::os::fd::{
    AsRawFd,
    BorrowedFd,
};

/// Import the Unix command extension trait.
/// What:
/// `CommandExt` adds `pre_exec`,
/// which registers code to run in the child between fork and exec.
/// Why:
/// The worker must become the leader of its own process group before it starts,
/// and its liveness descriptor must lose close-on-exec in the forked child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
#[cfg(unix)]
use std::os::unix::process::CommandExt;

/// Import the borrowed path type for the Unix spawn helpers.
/// What:
/// `Path` is a borrowed file path whose bytes may be any the operating system allows.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The Unix `spawn_the_worker` takes borrowed paths while Windows returns only owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
#[cfg(unix)]
use std::path::Path;

/// Import the owned path type.
/// What:
/// `PathBuf` is a file path that owns its text and can grow;
/// its sibling `Path` only borrows one.
/// Why:
/// The results folder path is built here and handed to the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the program starter and stream selections.
/// What:
/// `Command` describes a program and its arguments;
/// `Stdio` chooses what its three standard streams connect to.
/// Why:
/// The worker starts detached with `/dev/null` for all three standard streams so it holds no shell pipe open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
#[cfg(unix)]
use std::process::{
    Command,
    Stdio,
};

/// Import the rustix descriptor flags.
/// What:
/// `FdFlags::CLOEXEC` is the close-on-exec flag,
/// and `FdFlags::empty()` clears every descriptor flag.
/// Why:
/// Other inherited descriptors are marked close-on-exec,
/// while the worker's liveness descriptor clears it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node sets CLOEXEC on descriptors it opens itself.
/// ```
#[cfg(unix)]
use rustix::io::FdFlags;

/// Import the rustix descriptor-flag setter.
/// What:
/// `fcntl_setfd` sets or clears the per-descriptor flags of one open descriptor.
/// Why:
/// `start` clears close-on-exec on the liveness descriptor in the child and sets it on every other inherited one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct Node call; Node tracks descriptors internally.
/// ```
#[cfg(unix)]
use rustix::io::fcntl_setfd;

/// Import the rustix process-group call.
/// What:
/// `setpgid(Some(pid), Some(pgid))` moves a process into a process group;
/// `None` for the pid means this process and `None` for the group means its own process number.
/// Why:
/// The design makes the worker the leader of a new process group through rustix,
/// and doing it in `pre_exec` happens before the worker can start any child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no process-group creation call; a native addon or shell would do it.
/// ```
#[cfg(unix)]
use rustix::process::setpgid;

/// Import the results folder creation and removal functions.
/// What:
/// `create_results_folder_in` makes one private folder under the runtime folder;
/// `remove_results_folder` removes a folder and everything inside it;
/// `runtime_directory` reads `XDG_RUNTIME_DIR`.
/// Why:
/// `start` makes the prompt's folder before starting the worker and removes it if the worker does not start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createResultsFolderIn, removeResultsFolder, runtimeDirectory } from '../keeping_results_for_a_prompt/where_the_results_folder_of_a_prompt_lives.ts';
/// ```
use crate::keeping_results_for_a_prompt::reading_writing_and_removing_results::remove_results_folder;
use crate::keeping_results_for_a_prompt::where_the_results_folder_of_a_prompt_lives::{
    create_results_folder_in,
    runtime_directory,
};

/// Import the configuration reader.
/// What:
/// `load_configuration` merges the shipped default and the person's configuration files.
/// Why:
/// `start` reads the configuration before creating the folder or starting the worker,
/// and prints every notice it found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadConfiguration } from '../reading_the_configuration/reading_the_configuration_folder.ts';
/// ```
use crate::reading_the_configuration::reading_the_configuration_folder::load_configuration;

/// Import the painting settings type.
/// What:
/// `PaintingSettings` holds the shell,
/// width,
/// reserved row count and render values the worker paints with.
/// Why:
/// `start` receives these from the shell hook and passes them to the hidden worker subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PaintingSettings } from './painting_the_reserved_rows.ts';
/// ```
use crate::running_a_prompt_worker::painting_the_reserved_rows::PaintingSettings;

/// Import the worker loop that runs the slow segments inside this process on Windows.
/// What:
/// `run_the_worker` creates the job object,
/// adopts the results folder,
/// starts every slow segment,
/// writes each result and ends when standard input reaches end of file.
/// Why:
/// On Windows `start` is the worker process the shell pipes to and reads from,
/// so the shell holds the worker's own standard input and output directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTheWorker } from './a_worker_that_runs_a_prompts_slow_segments.ts';
/// ```
#[cfg(not(unix))]
use crate::running_a_prompt_worker::a_worker_that_runs_a_prompts_slow_segments::run_the_worker;

/// What:
/// Starts one prompt's worker and prints the results folder path it will write into.
/// `liveness_fd` is the optional descriptor number the shell passed for the pipe's reading end.
/// `liveness_path` is the optional named-pipe path fish passes instead,
/// which fish writes to and the worker removes.
/// `result_pipe_fd` is the optional descriptor number of the pipe the shell watches for arriving results.
/// `shell_pid` is the optional fish shell process number the worker signals after each stored result.
/// `painting` is the optional settings the worker paints reserved rows with,
/// or `None` when the shell redraws itself.
/// `Result<(), String>` is success or a message;
/// `Result` carries failure as a value
/// and its sibling `Option` could not say why.
/// Why:
/// This is the whole `async-prompt start` command:
/// read configuration,
/// make the folder,
/// start the detached worker,
/// print the folder path,
/// and return before any slow segment runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheWorker(livenessFd: number | undefined, livenessPath: string | undefined, resultPipeFd: number | undefined, shellPid: number | undefined, painting: PaintingSettings | undefined): void | Error
/// ```
pub fn start_the_worker(
    liveness_fd: Option<i32>,
    liveness_path: Option<PathBuf>,
    result_pipe_fd: Option<i32>,
    shell_pid: Option<i32>,
    painting: Option<PaintingSettings>,
) -> Result<(), String> {
    // What:
    // `remove_hook_pipe_path` removes the named-pipe paths the shell created for its liveness pipe
    // and for its optional result notification pipe, once this process holds their open descriptors.
    // Why:
    // Bash and zsh hold their liveness pipe on a descriptor, whose path must not stay after `start` takes it;
    // fish passes a path the worker removes on every way it ends, so its path stands until then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (livenessFd !== undefined) removeHookPipePath(livenessFd, 'async-prompt-liveness-');
    // if (resultPipeFd !== undefined) removeHookPipePath(resultPipeFd, 'async-prompt-results-');
    // ```
    // What:
    // On Unix the two hooks' named-pipe paths are removed once `start` holds their descriptors;
    // on Windows no `/proc/self/fd` link names them.
    // Why:
    // Removing the link target keeps the runtime folder clean on Unix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform !== 'win32') { removeHookPipePath(...); }
    // ```
    #[cfg(unix)]
    {
        if let Some(fd) = liveness_fd {
            remove_hook_pipe_path(fd, "async-prompt-liveness-");
        }
        if let Some(result_fd) = result_pipe_fd {
            remove_hook_pipe_path(result_fd, "async-prompt-results-");
        }
    }
    // What:
    // `load_configuration()?` reads the configuration folder and returns any folder-listing failure early.
    // Why:
    // The task says `start` reads the configuration before it creates the folder or starts the worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loaded = loadConfiguration();
    // ```
    let loaded = load_configuration()?;
    // What:
    // `for notice in &loaded.notices` borrows each notice and `notice.text()` returns its one line.
    // `writeln!(std::io::stderr(), "{line}")` prints it to standard error; `let _ =` ignores a closed stream.
    // Why:
    // A configuration mistake is shown once per prompt with its file and rule, and never the account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const notice of loaded.notices) console.error(notice.text());
    // ```
    for notice in &loaded.notices {
        let notice_line: String = notice.text();
        let _written: std::io::Result<()> = writeln!(std::io::stderr(), "{notice_line}");
    }
    // What:
    // `runtime_directory()` returns the runtime folder wrapped in `Option<PathBuf>`.
    // `let Some(runtime_folder) = ... else { ... }` takes it out or returns an error.
    // Why:
    // Without a usable `XDG_RUNTIME_DIR` there is no private place the design allows for the prompt's folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = runtimeDirectory();
    // if (runtime === undefined) throw new Error('XDG_RUNTIME_DIR is not usable');
    // ```
    let Some(runtime_folder) = runtime_directory() else {
        // What:
        // `Err(String::from(...))` builds the failure with the message explaining what is missing.
        // Why:
        // The hook sees a failed `start` and falls back to a plain prompt.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('XDG_RUNTIME_DIR is not usable');
        // ```
        // `missing_runtime_message` explains which variable was missing for the operating system this binary runs on.
        let missing_runtime_message: &str = if cfg!(windows) {
            "neither an absolute XDG_RUNTIME_DIR nor an absolute TEMP or TMP is set, so no results folder was made"
        } else {
            "XDG_RUNTIME_DIR is unset, empty or not an absolute path, so no results folder was made"
        };
        return Err(String::from(missing_runtime_message));
    };
    // What:
    // `create_results_folder_in(&runtime_folder)` makes the private `0700` folder and returns its path or a message.
    // `&runtime_folder` lends the runtime path and `?` returns a creation failure early.
    // Why:
    // The shell and the worker both need one folder of this prompt's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = createResultsFolderIn(runtimeFolder);
    // ```
    let results_folder_path: PathBuf = create_results_folder_in(&runtime_folder)?;
    // What:
    // On Unix `match spawn_the_worker(...)` handles a started worker and a failed start.
    // Why:
    // On success the worker now owns the folder, while on failure this function removes the folder it made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { spawnTheWorker(folder, livenessFd); } catch (error) { removeResultsFolder(folder); throw error; }
    // ```
    #[cfg(unix)]
    match spawn_the_worker(
        &results_folder_path,
        liveness_fd,
        liveness_path.as_deref(),
        result_pipe_fd,
        shell_pid,
        painting.as_ref(),
    ) {
        Ok(()) => {
            // What:
            // `std::io::stdout()` borrows this process's standard output, and `writeln!` writes the folder path line.
            // `.map_err(|error| ...)` turns a write failure into this function's message, and `?` returns it.
            // Why:
            // The hook reads the results folder path from standard output.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const line = `${folder}\n`;
            // process.stdout.write(line);
            // ```
            let mut stdout = std::io::stdout();
            writeln!(stdout, "{}", results_folder_path.display()).map_err(|error| {
                return format!("cannot print the results folder path: {error}");
            })?;
            // What:
            // `stdout.flush()` pushes buffered bytes out before `main` calls `process::exit`, which does not wait for a buffer.
            // `.map_err(...)` and `?` return a flush failure to the caller.
            // Why:
            // A shell reading the path through a pipe must receive it before this process ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Node writes synchronously enough for this small line.
            // ```
            stdout.flush().map_err(|error| {
                return format!("cannot flush the results folder path: {error}");
            })?;
            // What:
            // `Ok(())` constructs the success variant with no value.
            // Why:
            // The hook sees exit code zero and goes on to render the prompt from the results folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return Ok(());
        }
        Err(error) => {
            // What:
            // `remove_results_folder(&results_folder_path)` removes the folder made before the failed start.
            // `let _ = ...` discards a cleanup failure because the start failure is the one to report.
            // Why:
            // No worker exists to remove a folder no prompt will use.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // removeResultsFolder(resultsFolderPath);
            // ```
            let _removed: Result<(), String> = remove_results_folder(&results_folder_path);
            // What:
            // `if let Some(path) = &liveness_path` removes the fish liveness named pipe this run did not hand to a worker.
            // `let _ = std::fs::remove_file(path)` ignores a missing path because the failure to report is the start error.
            // Why:
            // A failed start leaves no named pipe in the runtime folder for the shell to write into later.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (livenessPath !== undefined) try { unlinkSync(livenessPath); } catch {}
            // ```
            if let Some(path) = &liveness_path {
                let _remove_result: Result<(), std::io::Error> = std::fs::remove_file(path);
            }
            // What:
            // `Err(error)` hands the start failure back to the command line.
            // Why:
            // The hook then leaves a plain prompt.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(error);
        }
    }
    // What:
    // On Windows `start` is the worker itself: it prints the results folder path first,
    // then runs the slow segments in this process while the shell holds its standard input and output.
    // Why:
    // The shell ends the worker by closing its standard input pipe,
    // and reads each fresh result as a line on the worker's standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform === 'win32') {
    //   process.stdout.write(`${resultsFolderPath}\n`);
    //   runTheWorker(livenessFd ?? 0, livenessPath, resultPipeFd, shellPid, resultsFolderPath, process.cwd(), painting);
    //   return;
    // }
    // ```
    #[cfg(not(unix))]
    {
        // `stdout` borrows standard output for the results folder path line.
        let mut stdout = std::io::stdout();
        // `writeln!` writes the folder path line the hook reads.
        let path_write_result: std::io::Result<()> = writeln!(stdout, "{}", results_folder_path.display());
        // `path_print_result` turns a write failure into this function's message.
        let path_print_result: Result<(), String> = path_write_result
            .and_then(|()| return stdout.flush())
            .map_err(|error| return format!("cannot print the results folder path: {error}"));
        // What:
        // `if let Err(error) = path_print_result` cleans the folder when the path line could not be written.
        // Why:
        // No worker has adopted the folder yet, so a failed start must leave no prompt folder behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pathPrintResult instanceof Error) { removeResultsFolder(resultsFolderPath); return pathPrintResult; }
        // ```
        if let Err(error) = path_print_result {
            // `_removed` discards a cleanup failure because the print failure is reported instead.
            let _removed: Result<(), String> = remove_results_folder(&results_folder_path);
            // `return Err(error)` hands the path print failure back to the command line.
            return Err(error);
        }
        // `working_folder` is the folder the prompt shows and where Git and tool commands run.
        let working_folder: PathBuf = std::env::current_dir().map_err(|error| {
            return format!("cannot read the working folder: {error}");
        })?;
        // What:
        // `results_folder_path.clone()` lends the worker its own path copy while this function keeps one for cleanup.
        // Why:
        // A failure before the worker adopts the folder must still leave no prompt folder behind.
        let worker_results_folder: PathBuf = results_folder_path.clone();
        // `worker_result` runs the worker in this process until all results arrive or standard input reaches end of file.
        let worker_result: Result<(), String> = run_the_worker(
            liveness_fd.unwrap_or(0),
            liveness_path,
            result_pipe_fd,
            shell_pid,
            worker_results_folder,
            working_folder,
            painting,
        );
        // What:
        // `match worker_result` returns a failed run after cleaning any folder the worker did not adopt.
        // Why:
        // A failed job setup can happen before the folder owner exists, and a failed run must not leave it behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (workerResult instanceof Error) { removeResultsFolder(resultsFolderPath); throw workerResult; }
        // return;
        // ```
        match worker_result {
            // `Ok(())` means the worker ended its prompt and removed its folder.
            Ok(()) => return Ok(()),
            // `Err(error)` names why the worker failed after the folder is removed if it still exists.
            Err(error) => {
                // `_removed` discards a cleanup failure because the worker failure is reported instead.
                let _removed: Result<(), String> = remove_results_folder(&results_folder_path);
                // `return Err(error)` hands the worker failure back to the command line.
                return Err(error);
            }
        }
    }
}

/// What:
/// Starts the detached worker for one prompt and returns once the child has started.
/// `liveness_fd` is the optional descriptor number the shell passed for the liveness pipe's reading end.
/// `liveness_path` is the optional named-pipe path fish passed instead,
/// opened read-write here.
/// `result_pipe_fd` is the optional descriptor number of the pipe the shell watches for arriving results.
/// `shell_pid` is the optional fish shell process number the worker signals after each stored result.
/// `painting` is borrowed so the spawn passes its settings to the worker when present.
/// Why:
/// Starting is kept apart from the folder's creation so a spawn failure cleans that folder up in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnTheWorker(resultsFolder: string, livenessFd: number | undefined, livenessPath: string | undefined, resultPipeFd: number | undefined, shellPid: number | undefined, painting: PaintingSettings | undefined): void
/// ```
#[cfg(unix)]
fn spawn_the_worker(
    results_folder: &Path,
    liveness_fd: Option<i32>,
    liveness_path: Option<&Path>,
    result_pipe_fd: Option<i32>,
    shell_pid: Option<i32>,
    painting: Option<&PaintingSettings>,
) -> Result<(), String> {
    // What:
    // `match (liveness_fd, liveness_path)` picks the one liveness source the shell gave:
    // a descriptor number or fish's named-pipe path.
    // Why:
    // Bash and zsh hand a read descriptor; fish cannot hold one across prompts, so it names the pipe path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let livenessFile: File;
    // if (livenessFd !== undefined && livenessPath === undefined) {
    //   livenessFile = openSync(`/proc/self/fd/${livenessFd}`, 'r');
    // } else if (livenessFd === undefined && livenessPath !== undefined) {
    //   livenessFile = openSync(livenessPath, 'rw');
    // } else {
    //   throw new Error('give exactly one of --liveness-fd and --liveness-path');
    // }
    // ```
    let liveness_file: File = match (liveness_fd, liveness_path) {
        // `Some(fd)` names the inherited descriptor the shell opened for its FIFO.
        (Some(fd), None) => {
            // `format!` builds the `/proc/self/fd` path of the descriptor number the shell passed.
            let descriptor_path: String = format!("/proc/self/fd/{fd}");
            // What:
            // `File::open(&descriptor_path)` opens a new read-only descriptor on the same pipe,
            // returning `Result<File, io::Error>`; `.map_err(|error| ...)` turns its failure into this function's message.
            // Why:
            // A read-only duplicate never holds a writing end open, so closing the shell's end yields EOF at the worker.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const livenessFile = openSync(descriptorPath, 'r');
            // ```
            File::open(&descriptor_path).map_err(|error| {
                return format!("cannot open the liveness descriptor {fd}: {error}");
            })?
        }
        // `Some(path)` is fish's named pipe, opened read-write so its later write never blocks on no reader.
        (None, Some(path)) => OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map_err(|error| {
                return format!("cannot open the liveness path {}: {error}", path.display());
            })?,
        // Any other pair gives neither source or both, which cannot identify one liveness pipe.
        _ => {
            return Err(String::from(
                "give exactly one of --liveness-fd and --liveness-path",
            ));
        }
    };
    // What:
    // `open_result_pipe(result_pipe_fd)?` opens the optional result notification pipe write-only,
    // removes the shell's named-pipe path when there was one, and returns its `File` or `None`.
    // Why:
    // The worker writes one notification line into this pipe after each result it stores.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resultPipe = openResultPipe(resultPipeFd);
    // ```
    let result_pipe: Option<File> = open_result_pipe(result_pipe_fd)?;
    // What:
    // `.as_raw_fd()` gives the new file's descriptor number as `i32`, the type the worker argument takes.
    // Why:
    // The worker is told which inherited descriptor is its liveness pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workerFd = livenessFile.fd;
    // ```
    let worker_fd: i32 = liveness_file.as_raw_fd();
    // What:
    // `result_pipe.as_ref().map(...)` borrows the optional result pipe and reads its descriptor number when present.
    // `Option<i32>` is the descriptor number or `None` when this shell gets no result pipe.
    // Why:
    // The worker is told which descriptor to write its result notifications to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resultWorkerFd: number | undefined = resultPipe?.fd;
    // ```
    let result_worker_fd: Option<i32> =
        result_pipe.as_ref().map(|file| return file.as_raw_fd());
    // What:
    // `env::current_dir()` reads this process's working folder and returns a `Result<PathBuf, io::Error>`.
    // `.map_err(|error| ...)` turns its failure into this function's message; `?` returns it.
    // Why:
    // The worker runs Git and the tool commands in the folder the prompt shows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workingFolder = process.cwd();
    // ```
    let working_folder: PathBuf = env::current_dir().map_err(|error| {
        return format!("cannot read the working folder: {error}");
    })?;
    // What:
    // `env::current_exe()` returns this program's own binary path, which starts the worker subcommand.
    // `.map_err(...)` and `?` report a failure to read it.
    // Why:
    // The worker is the same program, so no second executable is installed or found on `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = process.execPath;
    // ```
    let executable: PathBuf = env::current_exe().map_err(|error| {
        return format!("cannot find the program's own executable: {error}");
    })?;
    // What:
    // `mark_other_descriptors_close_on_exec(worker_fd)` marks every inherited descriptor except the worker's liveness one.
    // Why:
    // The worker must not inherit the shell's writing end of the pipe or any other open descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // markOtherDescriptorsCloseOnExec(workerFd);
    // ```
    mark_other_descriptors_close_on_exec(worker_fd, result_worker_fd);
    // What:
    // `Command::new(&executable)` describes the program to start; it runs nothing yet.
    // `mut` lets the following calls add arguments and settings.
    // Why:
    // The worker runs as `async-prompt worker --liveness-fd ... --results-folder ... --folder ...`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnCommand(executable);
    // ```
    let mut command: Command = Command::new(&executable);
    // What:
    // `.arg("worker")` adds the hidden worker subcommand,
    // `.arg("--liveness-fd").arg(worker_fd.to_string())` names the liveness descriptor,
    // `.arg("--results-folder").arg(results_folder)` names the folder the worker owns,
    // and `.arg("--folder").arg(&working_folder)` gives the working folder.
    // `&results_folder` and `&working_folder` lend paths to the argument list.
    // Why:
    // The worker needs the pipe, the prompt's folder and the folder whose segments it runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(['worker', '--liveness-fd', String(workerFd), '--results-folder', resultsFolder, '--folder', workingFolder]);
    // ```
    command
        .arg("worker")
        .arg("--liveness-fd")
        .arg(worker_fd.to_string());
    // What:
    // `if let Some(result_fd) = result_worker_fd` adds the optional result notification descriptor argument.
    // Why:
    // A shell that watches a result pipe needs the worker to write to it;
    // shells that redraw another way pass no descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (resultWorkerFd !== undefined) command.args(['--result-pipe-fd', String(resultWorkerFd)]);
    // ```
    if let Some(result_fd) = result_worker_fd {
        // `.arg(...)` adds the option name and its decimal descriptor number.
        command.arg("--result-pipe-fd").arg(result_fd.to_string());
    }
    // What:
    // `if let Some(path) = liveness_path` adds the named-pipe path the worker removes when it ends.
    // Why:
    // Fish's hook writes to that path to end the worker, and the worker removes it on every way it ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (livenessPath !== undefined) command.args(['--liveness-path', livenessPath]);
    // ```
    if let Some(path) = liveness_path {
        // `.arg(...)` adds the option name and the named-pipe path.
        command.arg("--liveness-path").arg(path);
    }
    // What:
    // `if let Some(pid) = shell_pid` adds the fish shell process number the worker signals after each result.
    // Why:
    // Fish's `SIGUSR1` handler repaints its prompt when the worker reports a fresh result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (shellPid !== undefined) command.args(['--shell-pid', String(shellPid)]);
    // ```
    if let Some(pid) = shell_pid {
        // `.arg(...)` adds the option name and its decimal process number.
        command.arg("--shell-pid").arg(pid.to_string());
    }
    command
        .arg("--results-folder")
        .arg(results_folder)
        .arg("--folder")
        .arg(&working_folder);
    // What:
    // `if let Some(settings) = painting` adds the worker's painting arguments only when this prompt has settings.
    // Why:
    // An older hook that passes no shell keeps the worker unpainted and its arguments as they were.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (painting) command.args(['--shell', painting.shell, '--window-width', String(painting.windowWidth), '--reserved-rows', String(painting.reservedRows), '--exit-status', String(painting.exitStatus), '--background-jobs', String(painting.backgroundJobs)]);
    // ```
    if let Some(settings) = painting {
        // `command.arg(...)` adds each option and value the worker's command line expects.
        command
            .arg("--shell")
            .arg(settings.shell.command_line_word())
            .arg("--window-width")
            .arg(settings.window_width.to_string())
            .arg("--reserved-rows")
            .arg(settings.reserved_rows.to_string())
            .arg("--exit-status")
            .arg(settings.exit_status.to_string())
            .arg("--background-jobs")
            .arg(settings.background_jobs.to_string());
        // What:
        // `if let Some(started_at) = &settings.command_started_at` adds the optional command start time.
        // Why:
        // The duration segment needs it only when a command ran since the last prompt.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (settings.commandStartedAt !== undefined) command.args(['--command-started-at', settings.commandStartedAt]);
        // ```
        if let Some(started_at) = &settings.command_started_at {
            // `command.arg("--command-started-at").arg(started_at)` passes the epoch seconds text.
            command.arg("--command-started-at").arg(started_at);
        }
        // What:
        // `parent_pid` is this `start` process's parent number, and on Linux the match walks its ancestors for the named shell.
        // Why:
        // A wrapper script around `start` can sit between the shell and this process,
        // and the painter needs the real bash or PowerShell process number.
        let parent_pid: i32 = std::os::unix::process::parent_id() as i32;
        // `prompt_owner_pid` is the shell process number the worker is told to watch.
        let prompt_owner_pid: i32 = {
            // What:
            // On Linux find the nearest ancestor whose command name is this painting shell's name.
            // Why:
            // That ancestor is the interactive shell whose prompt the painter waits for.
            #[cfg(target_os = "linux")]
            {
                // `expected_name` is the shell command name to look for, or `None` for shells that do not paint.
                let expected_name: Option<&str> = match settings.shell {
                    // `PromptShell::Bash` waits for bash's line-editor wait.
                    crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell::Bash => {
                        Some("bash")
                    }
                    // `PromptShell::PowerShell` waits for PowerShell's prompt-drawn marker.
                    crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell::PowerShell => {
                        Some("pwsh")
                    }
                    // Other shells are not painted by the worker.
                    _ => None,
                };
                // `expected_name.and_then(...).unwrap_or(parent_pid)` walks up the process tree and falls back to the direct parent.
                expected_name
                    .and_then(|name| {
                        return crate::running_a_prompt_worker::painting_the_reserved_rows::find_ancestor_with_command_name(
                            parent_pid,
                            name,
                        );
                    })
                    .unwrap_or(parent_pid)
            }
            // What:
            // Outside Linux the direct parent is passed unchanged.
            // Why:
            // The painter only waits on Linux, and the argument still names a valid process.
            #[cfg(not(target_os = "linux"))]
            {
                parent_pid
            }
        };
        // `command.arg("--prompt-owner-pid")...` passes that shell process number to the worker.
        command
            .arg("--prompt-owner-pid")
            .arg(prompt_owner_pid.to_string());
        // `if let Some(appeared_at) = &settings.prompt_appeared_at` adds the optional prompt appearance time.
        // Why:
        // The worker's late paint draws the same clock and duration as the prompt's first draw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (settings.promptAppearedAt !== undefined) command.args(['--prompt-appeared-at', settings.promptAppearedAt]);
        // ```
        if let Some(appeared_at) = &settings.prompt_appeared_at {
            // `command.arg("--prompt-appeared-at").arg(appeared_at)` passes the epoch seconds text.
            command.arg("--prompt-appeared-at").arg(appeared_at);
        }
    }
    // What:
    // `.current_dir(&working_folder)` makes the child start in the prompt's folder.
    // Why:
    // A relative path in the worker or its children resolves from the folder the prompt shows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.cwd(workingFolder);
    // ```
    command.current_dir(&working_folder);
    // What:
    // `.stdin(Stdio::null())`, `.stdout(Stdio::null())` and `.stderr(Stdio::null())` connect all three streams to `/dev/null`.
    // Why:
    // The worker must not read the terminal and must not hold the hook's command-substitution pipe open,
    // or `start` would not return until the worker ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.stdio = ['ignore', 'ignore', 'ignore'];
    // ```
    command.stdin(Stdio::null());
    command.stdout(Stdio::null());
    command.stderr(Stdio::null());
    // What:
    // `command.pre_exec(move || { ... })` registers code that runs in the forked child before exec.
    // The `unsafe` block is required because `pre_exec` runs between fork and exec;
    // the closure calls only `fcntl_setfd` and `setpgid`, both async-signal-safe operating system calls,
    // and owns `liveness_file`, so it touches no allocation or lock.
    // `move` gives the closure ownership of `liveness_file`.
    // Why:
    // The child becomes its group leader before it runs any segment,
    // and clears close-on-exec on its liveness descriptor so the worker still holds it after exec.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // No direct Node equivalent; a native layer would call setpgid and fcntl here.
    // ```
    unsafe {
        command.pre_exec(move || {
            // What:
            // `fcntl_setfd(&liveness_file, FdFlags::empty())` clears every descriptor flag, including close-on-exec.
            // `.map_err(std::io::Error::from)?` converts and returns a rustix error as an I/O error.
            // Why:
            // The worker program must inherit the liveness descriptor across exec.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // clearCloseOnExec(workerFd);
            // ```
            fcntl_setfd(&liveness_file, FdFlags::empty()).map_err(std::io::Error::from)?;
            // What:
            // `if let Some(result_file) = result_pipe.as_ref()` clears close-on-exec on the result pipe when one exists.
            // Why:
            // The worker must inherit the result notification descriptor across exec.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (resultPipe !== undefined) clearCloseOnExec(resultPipe.fd);
            // ```
            if let Some(result_file) = result_pipe.as_ref() {
                // `fcntl_setfd(result_file, FdFlags::empty())` clears every descriptor flag, including close-on-exec.
                fcntl_setfd(result_file, FdFlags::empty()).map_err(std::io::Error::from)?;
            }
            // What:
            // `setpgid(None, None)` sets this child's process group to its own process number,
            // making it the leader of a new process group.
            // `.map_err(std::io::Error::from)?` converts and returns a rustix error as an I/O error.
            // Why:
            // The design makes the worker and every process it starts one group through rustix,
            // and doing it before exec leaves no moment in the old group.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // setpgid(0, 0);
            // ```
            setpgid(None, None).map_err(std::io::Error::from)?;
            // `return Ok(())` tells the standard library the child prelude succeeded.
            return Ok(());
        });
    }
    // What:
    // `command.spawn()` starts the child and returns `Result<Child, io::Error>`; `.map_err(...)` turns failure into our message.
    // `?` returns a spawn failure, while `_child` drops the handle immediately without waiting.
    // Why:
    // `start` must return at once; the worker is not waited for and becomes an orphan owned by the system.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = command.spawn(); // not awaited
    // ```
    let _child: std::process::Child = command.spawn().map_err(|error| {
        return format!("cannot start the worker: {error}");
    })?;
    // What:
    // `Ok(())` constructs the success variant with no value.
    // Why:
    // The caller now prints the results folder path and returns without waiting for the worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
/// Removes one hook-created named pipe path once `start` has opened it.
/// `pipe_fd` is the inherited descriptor number whose link target is looked up;
/// `name_prefix` is the file-name prefix the hook gave that pipe.
/// Why:
/// The hook creates named pipes without starting background processes so `$!`
/// stays unchanged,
/// and the paths must not stay in the runtime folder after the
/// worker holds the pipes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeHookPipePath(pipeFd: number, namePrefix: string): void {
///   try {
///     const target = fs.readlinkSync(`/proc/self/fd/${pipeFd}`);
///     if (path.basename(target).startsWith(namePrefix)) fs.unlinkSync(target);
///   } catch {}
/// }
/// ```
#[cfg(unix)]
fn remove_hook_pipe_path(
    pipe_fd: i32,
    name_prefix: &str,
) {
    // What:
    // `format!` builds the `/proc/self/fd` link path for the inherited descriptor number.
    // Why:
    // Reading that link names the named pipe path the hook created, when there is one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linkPath = `/proc/self/fd/${pipeFd}`;
    // ```
    let link_path: String = format!("/proc/self/fd/{pipe_fd}");
    // What:
    // `std::fs::read_link` answers the link's target path or an error for an anonymous pipe.
    // `let Ok(target) = ... else { return; }` leaves this function when no path is named.
    // Why:
    // Anonymous pipes have a `pipe:[...]` target and no file to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let target;
    // try { target = fs.readlinkSync(linkPath); } catch { return; }
    // ```
    let Ok(target) = std::fs::read_link(&link_path) else {
        return;
    };
    // What:
    // `.file_name()` gives the target's last path piece and `.and_then(...)` lends it as text;
    // `let Some(name) = ... else { return; }` leaves when no text name exists.
    // Why:
    // Only a path whose file name starts with the hook's prefix is this hook's named pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = path.basename(target);
    // ```
    let Some(name) = target.file_name().and_then(|name| return name.to_str()) else {
        return;
    };
    // What:
    // `starts_with` checks the hook's chosen file-name prefix.
    // Why:
    // An unrelated path passed by another caller must not be removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!name.startsWith('async-prompt-liveness-')) return;
    // ```
    if !name.starts_with(name_prefix) {
        return;
    }
    // What:
    // `std::fs::remove_file(&target)` deletes the named pipe path;
    // `let _remove_result` ignores a failure because the open descriptor still works.
    // Why:
    // The shell already holds the pipe open, so a removal failure does not stop the worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { fs.unlinkSync(target); } catch {}
    // ```
    let _remove_result: Result<(), std::io::Error> = std::fs::remove_file(&target);
}

/// What:
/// Opens the optional result notification pipe write-only and removes its hook-created path.
/// `result_pipe_fd` is the inherited descriptor number or `None` when the shell gave none.
/// `Result<Option<File>, String>` is the opened pipe or `None`,
/// and one error message;
/// its sibling `Option<File>` could not say why opening failed.
/// Why:
/// The worker writes result notifications to its own write-only descriptor,
/// while the shell keeps its descriptor open to the same pipe for `zle -F`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openResultPipe(resultPipeFd: number | undefined): File | undefined | Error {
///   if (resultPipeFd === undefined) return undefined;
///   const file = openSync(`/proc/self/fd/${resultPipeFd}`, 'w');
///   removeHookPipePath(resultPipeFd, 'async-prompt-results-');
///   return file;
/// }
/// ```
#[cfg(unix)]
fn open_result_pipe(result_pipe_fd: Option<i32>) -> Result<Option<File>, String> {
    // What:
    // `let Some(fd) = result_pipe_fd else { ... }` takes the descriptor number or returns `Ok(None)`.
    // Why:
    // Shells that redraw without a result pipe pass no descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (resultPipeFd === undefined) return undefined;
    // ```
    let Some(fd) = result_pipe_fd else {
        // `Ok(None)` constructs the success variant with no pipe.
        return Ok(None);
    };
    // `format!` builds the `/proc/self/fd` path of the inherited descriptor number.
    let source_path: String = format!("/proc/self/fd/{fd}");
    // What:
    // `OpenOptions::new().write(true).open(&source_path)` opens a write-only duplicate on the same pipe.
    // `.map_err(|error| ...)` turns its failure into this function's message and `?` returns it early.
    // Why:
    // The worker gets a writing end of the result pipe and never truncates it like `File::create` would.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync(sourcePath, 'w');
    // ```
    let file: File = OpenOptions::new()
        .write(true)
        .open(&source_path)
        .map_err(|error| {
            return format!("cannot open the result pipe descriptor {fd}: {error}");
        })?;
    // `Ok(Some(file))` wraps the opened pipe as the present answer.
    return Ok(Some(file));
}

/// What:
/// Marks every open descriptor of this process except standard input,
/// output,
/// error,
/// `keep_fd` and `keep_result_fd` close-on-exec.
/// Why:
/// A shell passing a liveness pipe may also hold its writing end open in another descriptor;
/// the worker must not inherit that writing end or the pipe would never close,
/// and it must inherit its liveness and result notification descriptors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markOtherDescriptorsCloseOnExec(keepFd: number, keepResultFd: number | undefined): void {
///   for (const fd of listOpenDescriptors()) {
///     if (fd > 2 && fd !== keepFd && fd !== keepResultFd) setCloseOnExec(fd);
///   }
/// }
/// ```
#[cfg(unix)]
fn mark_other_descriptors_close_on_exec(
    keep_fd: i32,
    keep_result_fd: Option<i32>,
) {
    // What:
    // `read_dir("/proc/self/fd")` lists this process's open descriptor entries and returns a `Result`.
    // `let Ok(entries) = ... else { return; }` returns without marking when the listing fails.
    // Why:
    // The owned-pipe check needs the descriptors inherited from the shell, which `/proc/self/fd` names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let entries;
    // try { entries = readdirSync('/proc/self/fd'); } catch { return; }
    // ```
    let Ok(entries) = read_dir("/proc/self/fd") else {
        return;
    };
    // What:
    // `for entry_result in entries` yields each entry as a `Result<DirEntry, io::Error>`.
    // Why:
    // One descriptor number is marked at a time while the listing's own directory descriptor is skipped by number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) { ... }
    // ```
    for entry_result in entries {
        // What:
        // `let Ok(entry) = entry_result else { continue; }` skips an entry that could not be read.
        // Why:
        // An unreadable entry cannot be marked and must not stop the other descriptors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = entryResult;
        // if (entry === undefined) continue;
        // ```
        let Ok(entry) = entry_result else {
            continue;
        };
        // What:
        // `.file_name()` returns an owned `OsString`; `.to_str()` borrows it as text and `let Some(name) = ... else { continue; }` skips a non-text name.
        // Why:
        // Descriptor names in `/proc/self/fd` are ASCII numbers, and another process's odd name needs no handling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.name;
        // if (name === undefined) continue;
        // ```
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        // What:
        // `name.parse::<i32>()` reads the descriptor number; `let Ok(fd) = ... else { continue; }` skips a name that is not a number.
        // `i32` is the type `as_raw_fd` and `BorrowedFd` use; its siblings `u32` and `usize` would need conversions.
        // Why:
        // The descriptor is compared with the keep number and passed to the flag call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fd = Number(name);
        // if (!Number.isInteger(fd)) continue;
        // ```
        let Ok(fd) = name.parse::<i32>() else {
            continue;
        };
        // What:
        // `if fd <= 2 || fd == keep_fd` checks whether this is a standard stream or the descriptor the worker keeps.
        // `continue` leaves its flags unchanged.
        // Why:
        // Standard streams are set to `/dev/null` by the command's own stream selection,
        // and the liveness descriptor must reach the worker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (fd <= 2 || fd === keepFd) continue;
        // ```
        if fd <= 2 || fd == keep_fd || Some(fd) == keep_result_fd {
            continue;
        }
        // What:
        // `unsafe { BorrowedFd::borrow_raw(fd) }` lends the raw descriptor number without closing it.
        // The `unsafe` is required because the number must name an open descriptor;
        // it came from this process's own `/proc/self/fd` listing just read, and this program has one thread here.
        // Why:
        // `fcntl_setfd` takes a descriptor value rather than a raw number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const descriptor = fd;
        // ```
        let descriptor: BorrowedFd<'_> = unsafe { BorrowedFd::borrow_raw(fd) };
        // What:
        // `fcntl_setfd(descriptor, FdFlags::CLOEXEC)` sets the close-on-exec flag on that descriptor.
        // `let _ = ...` ignores a failure for an entry that closed while the listing ran.
        // Why:
        // Every descriptor except the worker's liveness one closes when the worker program starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setCloseOnExec(fd);
        // ```
        let _set_result: Result<(), rustix::io::Errno> = fcntl_setfd(descriptor, FdFlags::CLOEXEC);
    }
}
