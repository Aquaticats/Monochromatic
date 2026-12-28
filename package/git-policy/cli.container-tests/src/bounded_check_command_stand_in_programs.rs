//! What:
//!  Native stand-in `pants` and scripted command roles for the bounded check command tests.
//! Why:
//!  Tests exercise the scope runner and CLI with real processes but no Node,
//!  shell scripts or real task runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the stand-in node scripts of native-capped-scope-command.unit.test.ts and native-ts-checks.unit.test.ts
//! ```

/// Import the shared record and helper functions from the scope stand-in module.
///
/// What:
///     `append_json_line`,
///     `environment_text`,
///     `stand_in_directory` and `write_quietly` record calls and write output.
/// Why:
///     all stand-in roles use one recording and output path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shared helpers of the stand-in modules
/// ```
use crate::bounded_check_command_stand_in_scope_files::{
    append_json_line,
    environment_text,
    stand_in_directory,
    write_quietly,
};
/// Import the named pipe maker for the scope's last counter file.
///
/// What:
///     `mkfifoat` makes the `cpu.stat` pipe with `CWD` and `Mode`.
/// Why:
///     the watch reads that last file only after it has taken the other files of a sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mkfifoSync(join(written, 'cpu.stat'), 0o600)
/// ```
use rustix::fs::{
    CWD,
    Mode,
    mkfifoat,
};
/// Import rustix process and signal calls for the leftover child.
///
/// What:
///     `Pid`,
///     `Signal`,
///     `kill_process` and `test_kill_process` signal and probe the fixture child.
/// Why:
///     the leftover case sends SIGTERM and checks the child survived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.kill(child.pid, 'SIGTERM')
/// ```
use rustix::process::{
    Pid,
    Signal,
    kill_process,
    test_kill_process,
};
/// Import serde's serializer for recorded calls.
///
/// What:
///     `Serialize` turns a recorded call object into JSON text.
/// Why:
///     the fixture reads `pants.jsonl` and `git.jsonl` records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(...)
/// ```
use serde::Serialize;
/// Import filesystem operations for the fixture files.
///
/// What:
///     `create_dir_all`,
///     `write`,
///     `rename`,
///     `remove_dir_all` and `remove_file` create and remove the scripted fixture files.
/// Why:
///     the command scenarios write cgroup files and leftover-child markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, mkdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    create_dir_all,
    remove_dir_all,
    remove_file,
    rename,
    write,
};
/// Import `Write` to put the captured counter text into its pipe.
///
/// What:
///     `Write::write_all` writes whole bytes to the pipe.
/// Why:
///     the watch receives the last counter file only after this write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pipe.write('nr_periods 557\nnr_throttled 314\nusage_usec 74283909\n')
/// ```
use std::io::Write as _;
/// Import `Path` and `PathBuf` for fixture paths.
///
/// What:
///     `Path` borrows and `PathBuf` owns a joined path.
/// Why:
///     the command reads cgroup and child marker paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import `ExitCode` for the stand-in's status.
///
/// What:
///     `ExitCode` is the typed process exit status.
/// Why:
///     every command scenario ends with an explicit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exit(status)
/// ```
use std::process::ExitCode;
/// Import command construction for the leftover child.
///
/// What:
///     `Command` starts this helper again as the child that ignores SIGTERM.
/// Why:
///     the leftover case needs a real child in the fixture cgroup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};
/// Import `Duration` for bounded waits and scripted holds.
///
/// What:
///     `Duration` is a time span.
/// Why:
///     the command scenarios wait known short spans and never busy loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout(...); Atomics.wait(..., 10)
/// ```
use std::time::{
    Duration,
    Instant,
};

/// How long a stand-in hangs that a deadline is to stop:
/// so long that no machine is slow enough to see it end by itself,
/// and an end all the same when nobody stops it.
const HANGS_UNTIL_STOPPED: Duration = Duration::from_secs(600);

/// Set the C library's SIGTERM disposition to ignore it.
///
/// What:
///     calls the C `signal` function with `SIG_IGN` for signal fifteen.
/// Why:
///     the leftover child must survive the polite termination signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.on('SIGTERM', () => {});
/// ```
fn ignore_sigterm() {
    // What: the C library's `signal` function sets one signal's disposition.
    // Why:  the leftover child ignores SIGTERM so the scope kill is proven.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.on('SIGTERM', () => {});
    // ```
    unsafe extern "C" {
        /// What:
        ///     `signal(signum, handler)` sets the disposition of one signal to `handler`
        ///     and answers the disposition that was there before — the C library call.
        /// Why:
        ///     `ignore_sigterm` calls it to ignore SIGTERM for the leftover child,
        ///     so the scope's kill is proven rather than the polite signal ending it.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// process.on('SIGTERM', () => {});
        /// ```
        fn signal(
            signum: i32,
            handler: usize,
        ) -> usize;
    }
    /// Linux's signal number for a termination request.
    const SIGTERM_NUMBER: i32 = 15;
    /// The C library's ignore disposition value.
    const SIG_IGN: usize = 1;
    // SAFETY: `signal` takes two integers and writes no memory of ours; this
    // disposable helper ignores only SIGTERM for its own life.
    let _previous: usize = unsafe { signal(SIGTERM_NUMBER, SIG_IGN) };
}

/// One recorded `pants` call with its arguments and working directory.
///
/// What:
///     `RecordedPants` owns the argument array and current directory text;
///     its sibling a tuple would lose field names.
/// Why:
///     the CLI fixture compares the recorded call object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedCall = { args: string[]; cwd: string };
/// ```
#[derive(Serialize)]
struct RecordedPants {
    /// Arguments after the program name.
    args: Vec<String>,
    /// Directory the stand-in ran in.
    cwd: String,
}

/// Act as the `pants` task runner stand-in.
///
/// What:
///     records args and current directory,
///     then hangs,
///     fails with TypeScript failure lines or prints suite pass lines as environment variables ask.
/// Why:
///     the CLI tests exercise its real child process,
///     streams and deadlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInMise = `...`;
/// ```
pub fn pants(arguments: &[String]) -> ExitCode {
    // What: `directory` is the fixture recording folder.
    // Why:  `pants.jsonl` is written there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = process.env.CHECK_STAND_IN_DIR;
    // ```
    let directory: PathBuf = stand_in_directory();
    // What: `cwd` is the directory this stand-in runs in.
    // Why:  the fixture checks each check ran in the checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cwd = process.cwd();
    // ```
    let cwd: String = match std::env::current_dir() {
        Ok(path) => path.to_string_lossy().into_owned(),
        Err(_error) => String::new(),
    };
    // What: `record` pairs the arguments and directory for one JSON line.
    // Why:  tests read both from the recorded object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { args, cwd };
    // ```
    let record = RecordedPants {
        args: arguments.to_vec(),
        cwd,
    };
    // What: `append_json_line` records the call in `pants.jsonl`.
    // Why:  tests compare every call's arguments and working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.appendFileSync(path.join(directory, 'pants.jsonl'), JSON.stringify(record) + '\n');
    // ```
    append_json_line(directory.as_path(), "pants.jsonl", &record);
    // What: `task` is the third argument after `--no-pantsd export-codegen`.
    // Why:  the fixture names one task to fail or hang.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const task = args[2] ?? '';
    // ```
    let task: &str = match arguments.get(2) {
        Some(found) => found.as_str(),
        None => "",
    };
    // What: `if environment_text("CHECK_TEST_HANG_TASK") == task` runs the hang branch.
    // Why:  a check outlasting its deadline is covered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.CHECK_TEST_HANG_TASK === task) { Atomics.wait(..., HANGS_UNTIL_STOPPED); ... }
    // ```
    if environment_text("CHECK_TEST_HANG_TASK") == task {
        std::thread::sleep(HANGS_UNTIL_STOPPED);
        write_quietly(std::io::stdout(), b"the hanging check ended by itself\n");
        return ExitCode::SUCCESS;
    }
    // What: `if environment_text("CHECK_TEST_FAIL_TASK") == task` runs the fail branch.
    // Why:  a failing check's captured lines and status 2 are covered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.CHECK_TEST_FAIL_TASK === task) { stdout.write('FAIL ...'); exit(1); }
    // ```
    if environment_text("CHECK_TEST_FAIL_TASK") == task {
        write_quietly(
            std::io::stdout(),
            b"FAIL [   0.4s] (1/2) the suite a test names\n",
        );
        write_quietly(
            std::io::stdout(),
            b"error TS2322: Type string is not assignable to type number.\n",
        );
        write_quietly(std::io::stdout(), b"  at bin/a.ts:3:1\n");
        return ExitCode::from(1);
    }
    // What: `pass_lines` is the asked number of passing suite lines.
    // Why:  the suite-count refusal and success cases vary it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passLines = Number(process.env.CHECK_TEST_PASS_LINES ?? '0');
    // ```
    let pass_lines: usize = environment_text("CHECK_TEST_PASS_LINES")
        .parse::<usize>()
        .unwrap_or_default();
    // What: `for index in 0..pass_lines` prints one info suite pass line per suite.
    // Why:  the result checker counts these lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < passLines; index += 1) stdout.write(`[info] [...] [suite ${index}] [PASS] a test (1ms)\n`);
    // ```
    for index in 0..pass_lines {
        // What: `line` is one harness-shaped passing suite record.
        // Why:  the checker matches the info prefix and PASS tag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stdout.write('[info] [2026-11-27T17:18:33.609Z] [suite ' + index + '] [PASS] a test (1ms)\n');
        // ```
        let line: String =
            format!("[info] [2026-11-27T17:18:33.609Z] [suite {index}] [PASS] a test (1ms)\n");
        write_quietly(std::io::stdout(), line.as_bytes());
    }
    // What: writes the ordinary passing summary line.
    // Why:  the TypeScript stand-in always ended with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stdout.write('ok 2 tests\n');
    // ```
    write_quietly(std::io::stdout(), b"ok 2 tests\n");
    return ExitCode::SUCCESS;
}

/// Write the fixed scope accounting files into a fixture cgroup folder.
///
/// What:
///     creates `<directory>.written`,
///     writes the peak,
///     max,
///     event and cpu files and renames the folder into place.
/// Why:
///     a watch must read a control group the kernel-like fixture wrote as one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.mkdirSync(written, { recursive: true }); fs.writeFileSync(...); fs.renameSync(written, directory);
/// ```
fn write_scope_cgroup_files(
    cgroup_text: &str,
    cpu_stat_waits_for_a_reader: bool,
) -> String {
    // What: `written` is the temporary folder renamed into the group path.
    // Why:  the watcher sees a complete folder rather than files appearing one by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = directory + '.written';
    // ```
    let written: String = format!("{cgroup_text}.written");
    // What: `create_dir_all` makes the temporary folder.
    // Why:  files are written into it before the rename.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(written, { recursive: true });
    // ```
    let _made = create_dir_all(written.as_str());
    // What: `entries` lists the captured accounting file texts by name.
    // Why:  the watch reads these kernel-shaped files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(path.join(written, 'pids.peak'), '434\n'); ...
    // ```
    let entries: [(&str, &str); 7] = [
        ("pids.peak", "434\n"),
        ("pids.max", "400\n"),
        ("pids.events", "max 6\n"),
        ("memory.peak", "1953531904\n"),
        ("memory.events", "oom_kill 2\n"),
        ("cpu.max", "200000 100000\n"),
        (
            "cpu.stat",
            "nr_periods 557\nnr_throttled 314\nusage_usec 74283909\n",
        ),
    ];
    for (name, text) in entries {
        if cpu_stat_waits_for_a_reader && name == "cpu.stat" {
            continue;
        }
        // What: `write` creates one cgroup file with its captured text.
        // Why:  the accounting reader parses these exact shapes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.writeFileSync(path.join(written, name), text);
        // ```
        let _written = write(Path::new(written.as_str()).join(name), text);
    }
    if cpu_stat_waits_for_a_reader {
        // What: `cpu.stat` is a named pipe with no content until this script writes it.
        // Why:  the watch reads the last file of a sample only when its look runs,
        //  so the writer blocks until the look has started and then gives the whole sample.
        let pipe_path: PathBuf = Path::new(written.as_str()).join("cpu.stat");
        mkfifoat(CWD, pipe_path.as_path(), Mode::RUSR | Mode::WUSR)
            .expect("the CPU stat pipe is made");
    }
    // What: `rename` moves the complete folder to the scope's cgroup path.
    // Why:  the watcher reads it as the live control group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.renameSync(written, directory);
    // ```
    let _renamed = rename(written.as_str(), cgroup_text);
    return written;
}

/// Act as the scripted command one scope runs.
///
/// What:
///     reads the scenario word after `-e` and writes output/accounting files,
///     waits,
///     prints the working directory or leaves an ignoring child as the case names.
/// Why:
///     the scope runner tests use real child processes and real cgroup files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = `...`;
/// ```
pub fn command(
    arguments: &[String],
    program_path: &str,
) -> ExitCode {
    // What: `scenario` is the word after `-e`.
    // Why:  the native helper substitutes for the Node script the capture used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = args[1] ?? '';
    // ```
    let scenario: &str = match arguments.get(1) {
        Some(found) => found.as_str(),
        None => "",
    };
    match scenario {
        "write-and-exit-3" => {
            // What: writes the captured standard output.
            // Why:  the runner's outcome carries both streams.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write('the check ran\n');
            // ```
            write_quietly(std::io::stdout(), b"the check ran\n");
            write_quietly(std::io::stderr(), b"and said why\n");
            return ExitCode::from(3);
        }
        "hang" => {
            std::thread::sleep(HANGS_UNTIL_STOPPED);
            return ExitCode::SUCCESS;
        }
        "write-cgroup-remove" => {
            let cgroup_text: String = environment_text("CHECK_TEST_CGROUP_PATH");
            let _written = write_scope_cgroup_files(cgroup_text.as_str(), true);
            // What: opening the last file's named pipe waits until the watch reaches it.
            // Why:  the scope is removed only after a whole look has read its figures.
            let pipe_path: PathBuf = Path::new(cgroup_text.as_str()).join("cpu.stat");
            let mut cpu_stat_pipe: std::fs::File = std::fs::OpenOptions::new()
                .write(true)
                .open(pipe_path.as_path())
                .expect("the CPU stat pipe opens when the watch reads it");
            let _wrote_stat: std::io::Result<()> =
                cpu_stat_pipe.write_all(b"nr_periods 557\nnr_throttled 314\nusage_usec 74283909\n");
            // What: `gone` is the folder renamed away before deletion.
            // Why:  it is removed while the pipe still holds the reader,
            //  so a later look finds no group instead of waiting at the pipe again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // fs.renameSync(directory, directory + ".gone"); fs.rmSync(directory + ".gone", { recursive: true, force: true });
            // ```
            let gone: String = format!("{cgroup_text}.gone");
            let _renamed = rename(cgroup_text.as_str(), gone.as_str());
            let _removed = remove_dir_all(gone.as_str());
            drop(cpu_stat_pipe);
            return ExitCode::SUCCESS;
        }
        "write-cgroup-lose-parts" => {
            let cgroup_text: String = environment_text("CHECK_TEST_CGROUP_PATH");
            let _written = write_scope_cgroup_files(cgroup_text.as_str(), false);
            std::thread::sleep(Duration::from_millis(400));
            // What: removes two of the group's files, leaving the folder behind.
            // Why:  the final look answers a partial reading that must not replace the whole one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // fs.rmSync(path.join(directory, 'pids.events')); fs.rmSync(path.join(directory, 'cpu.stat'));
            // ```
            let _removed_pids = remove_file(Path::new(cgroup_text.as_str()).join("pids.events"));
            let _removed_cpu = remove_file(Path::new(cgroup_text.as_str()).join("cpu.stat"));
            return ExitCode::SUCCESS;
        }
        "print-cwd" => {
            // What: `directory` is the resolved current directory.
            // Why:  the recorded case checks the runner set the working directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write(process.cwd());
            // ```
            if let Ok(directory) = std::env::current_dir() {
                write_quietly(std::io::stdout(), directory.to_string_lossy().as_bytes());
            }
            return ExitCode::SUCCESS;
        }
        "leave-child-ignoring-term" => {
            // What: `child` starts this helper again as the ignoring child.
            // Why:  the leftover case needs a real child in the scope's cgroup.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const child = spawn(process.execPath, ['-e', "..."], { stdio: 'ignore', env: process.env });
            // ```
            let child_result = Command::new(program_path)
                .args(["-e", "child-ignores-term"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            let mut child = match child_result {
                Ok(started) => started,
                Err(_error) => return ExitCode::from(8),
            };
            // What: `ready_file` is where the child writes it installed its handler.
            // Why:  the parent waits for that mark before signalling.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ready = process.env.CHECK_TEST_CHILD_READY;
            // ```
            let ready_file: String = environment_text("CHECK_TEST_CHILD_READY");
            // What: `deadline` bounds the ready wait to five seconds.
            // Why:  a child that never signals ready fails the fixture instead of hanging.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const deadline = Date.now() + 5000;
            // ```
            let deadline: Instant = Instant::now() + Duration::from_millis(5_000);
            // What: `loop` waits until the ready file exists or the bound passes.
            // Why:  the child must install its SIGTERM handler before the probe.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (!fs.existsSync(ready) && Date.now() < deadline) Atomics.wait(cell, 0, 0, 10);
            // ```
            loop {
                if Path::new(ready_file.as_str()).exists() {
                    break;
                }
                if Instant::now() >= deadline {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            if !Path::new(ready_file.as_str()).exists() {
                // What: kills the child when it never became ready.
                // Why:  a failed fixture leaves no process running.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // process.exit(8);
                // ```
                let _killed = child.kill();
                let _waited = child.wait();
                return ExitCode::from(8);
            }
            // What: `raw_pid` converts the child's id for rustix.
            // Why:  the fixture sends SIGTERM and later probes it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pid = child.pid;
            // ```
            let raw_pid: i32 = match i32::try_from(child.id()) {
                Ok(found) => found,
                Err(_error) => return ExitCode::from(8),
            };
            // What: `child_pid` is that id as a rustix `Pid`.
            // Why:  rustix signals take a `Pid`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pid = child.pid;
            // ```
            let child_pid: Pid = match Pid::from_raw(raw_pid) {
                Some(found) => found,
                None => return ExitCode::from(8),
            };
            // What: sends SIGTERM to prove the child ignores it.
            // Why:  the case names a child that ignores a terminate signal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.kill(child.pid, 'SIGTERM');
            // ```
            let _sent: Result<(), rustix::io::Errno> = kill_process(child_pid, Signal::TERM);
            std::thread::sleep(Duration::from_millis(100));
            // What: `test_kill_process` probes whether the child survived SIGTERM.
            // Why:  the case refuses a child that ended by the polite signal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { process.kill(child.pid, 0); } catch { process.exit(9); }
            // ```
            if test_kill_process(child_pid).is_err() {
                let _waited = child.wait();
                return ExitCode::from(9);
            }
            // What: `pid_file` receives the surviving child's number.
            // Why:  the test reads the number and checks the child is gone after the stop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // fs.writeFileSync(process.env.CHECK_TEST_CHILD_PID, String(child.pid));
            // ```
            let pid_file: String = environment_text("CHECK_TEST_CHILD_PID");
            let _written = write(pid_file.as_str(), format!("{}\n", child.id()));
            // What: writes the check's captured output before it exits leaving the child.
            // Why:  the runner keeps the check's zero verdict and reports the leftover.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write('the check ended, leaving its child\n');
            // ```
            write_quietly(std::io::stdout(), b"the check ended, leaving its child\n");
            // What: `child` is dropped without waiting so it stays in the scope.
            // Why:  the leftover process is what the scope runner must end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(0);
            // ```
            drop(child);
            return ExitCode::SUCCESS;
        }
        "child-ignores-term" => {
            ignore_sigterm();
            // What: `ready_file` marks that the SIGTERM handler is installed.
            // Why:  the parent waits for it before signalling.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // fs.writeFileSync(process.env.CHECK_TEST_CHILD_READY, 'ready');
            // ```
            let ready_file: String = environment_text("CHECK_TEST_CHILD_READY");
            let _written = write(ready_file.as_str(), "ready");
            // What: `loop` keeps this helper alive until the scope stops it.
            // Why:  the leftover child must still be running when the check exits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // setInterval(() => {}, 1000);
            // ```
            loop {
                std::thread::sleep(Duration::from_secs(1));
            }
        }
        _ => {
            // What: `return ExitCode::SUCCESS` answers the benign command.
            // Why:  the missing scope-program case only needs a program name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(0);
            // ```
            return ExitCode::SUCCESS;
        }
    }
}
