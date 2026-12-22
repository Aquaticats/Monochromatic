//! What:
//!  Native stand-in `systemctl` role for the bounded check command tests.
//! Why:
//!  Tests exercise the real scope stop path without the session manager,
//!  signalling only process numbers the fixture cgroup lists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the stand-in systemctl program of stand-in-scope-programs-for-tests.ts
//! ```

/// Import filesystem operations for reading and removing the fixture cgroup.
///
/// What:
///     `read_to_string`,
///     `remove_dir_all` and `remove_file` read processes and remove the group and lease.
/// Why:
///     the stop stand-in ends only the listed processes and removes the fixture files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, rmSync } from 'node:fs';
/// ```
use std::fs::{
    read_to_string,
    remove_dir_all,
    remove_file,
};
/// Import rustix's process id and kill call.
///
/// What:
///     `Pid`,
///     `Signal` and `kill_process` signal only the fixture cgroup's processes.
/// Why:
///     the stop sends SIGKILL to each listed process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.kill(pid, 'SIGKILL')
/// ```
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};
/// Import path type for the fixture directory.
///
/// What:
///     `PathBuf` owns the joined fixture folder path.
/// Why:
///     the recording and cgroup folders live under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import `ExitCode` for the stop status.
///
/// What:
///     `ExitCode` is the typed process exit status.
/// Why:
///     the stop answers zero or the scripted refusal status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exit(status)
/// ```
use std::process::ExitCode;
/// Import `Duration` for the bounded stop wait.
///
/// What:
///     `Duration` is a time span.
/// Why:
///     the stop polls killed processes in short bounded intervals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Atomics.wait(cell, 0, 0, 10)
/// ```
use std::time::Duration;
/// Import the shared recording and fixture helpers.
///
/// What:
///     `append_json_line`,
///     `cgroup_path_for`,
///     `environment_text`,
///     `process_is_alive`,
///     `stand_in_directory` and `write_quietly` record and manage the fixture.
/// Why:
///     the stop role shares fixture paths and recording with every stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shared helpers of the stand-in modules
/// ```
use crate::bounded_check_command_stand_in_scope_files::{
    append_json_line,
    cgroup_path_for,
    environment_text,
    process_is_alive,
    stand_in_directory,
    write_quietly,
};

/// Act as `systemctl --user kill`:
/// record,
/// signal only the fixture cgroup's listed processes and remove its folder.
///
/// What:
///     reproduces the TypeScript stop stand-in in Rust.
/// Why:
///     the scope runner ends a scope by name without touching anything outside the fixture cgroup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInSystemctlProgram = `...`;
/// ```
pub fn systemctl(arguments: &[String]) -> ExitCode {
    // What: `directory` is the fixture recording folder.
    // Why:  calls and cgroup live there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = process.env.CHECK_STAND_IN_DIR;
    // ```
    let directory: PathBuf = stand_in_directory();
    // What: `append_json_line` records this stop call.
    // Why:  tests compare the exact stop arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.appendFileSync(path.join(directory, 'systemctl.jsonl'), JSON.stringify(args) + '\n');
    // ```
    append_json_line(
        directory.as_path(),
        "systemctl.jsonl",
        &arguments.to_vec(),
    );
    // What: `if environment_text("CHECK_STAND_IN_STOP_FAIL") == "1"` refuses the stop when asked.
    // Why:  tests cover a manager that could not end a scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.CHECK_STAND_IN_STOP_FAIL === '1') { process.stderr.write('Failed to stop unit: ...\n'); process.exit(1); }
    // ```
    if environment_text("CHECK_STAND_IN_STOP_FAIL") == "1" {
        // What: writes the stop refusal to standard error.
        // Why:  the runner carries these words into its refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write('Failed to stop unit: the stand-in was asked to refuse this stop\n');
        // ```
        write_quietly(
            std::io::stderr(),
            b"Failed to stop unit: the stand-in was asked to refuse this stop\n",
        );
        // What: `return ExitCode::from(1)` answers the failed stop.
        // Why:  the scope remains.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exit(1);
        // ```
        return ExitCode::from(1);
    }
    // What: `stopped` is the last argument, the unit name with `.scope`.
    // Why:  the runner passes the unit last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopped = args[args.length - 1];
    // ```
    let stopped: Option<&String> = arguments.last();
    // What: `if let Some(unit_argument)` handles only a `.scope` last argument.
    // Why:  the stand-in only stops named scopes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stopped?.endsWith('.scope')) { ... }
    // ```
    if let Some(unit_argument) = stopped
        && let Some(unit) = unit_argument.strip_suffix(".scope")
    {
        // What: `cgroup` is this unit's fixture control group.
        // Why:  only the processes its `cgroup.procs` lists are signalled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cgroup = path.join(directory, 'cgroup', ..., unit + '.scope');
        // ```
        let cgroup: PathBuf = cgroup_path_for(directory.as_path(), unit);
        // What: `listed` reads `cgroup.procs`, or empty when absent.
        // Why:  an empty or missing list means nothing to kill.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let listed = ''; try { listed = fs.readFileSync(path.join(cgroup, 'cgroup.procs'), 'utf8'); } catch {}
        // ```
        let listed: String =
            read_to_string(cgroup.join("cgroup.procs")).unwrap_or_default();
        // What: `pids` holds the positive process numbers listed.
        // Why:  the stand-in signals exactly these processes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pids = [];
        // ```
        let mut pids: Vec<u32> = Vec::new();
        for line in listed.split('\n') {
            // What: `if let Ok(pid)` accepts positive process numbers.
            // Why:  zero and malformed lines name no process.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pid = Number(line.trim()); if (Number.isInteger(pid) && pid > 0) pids.push(pid);
            // ```
            if let Ok(pid) = line.trim().parse::<u32>()
                && pid > 0
            {
                // What: `.push(pid)` records one process to signal.
                // Why:  the kill loop walks this list.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pids.push(pid);
                // ```
                pids.push(pid);
            }
        }
        // What: `for pid in &pids` sends SIGKILL to each listed process.
        // Why:  the stand-in ends the scope's processes as systemctl does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const pid of pids) { try { process.kill(pid, 'SIGKILL'); } catch {} }
        // ```
        for pid in &pids {
            // What: `Pid::from_raw` converts a positive process number.
            // Why:  rustix signals take a signed process id.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.kill(pid, 'SIGKILL');
            // ```
            if let Ok(raw) = i32::try_from(*pid)
                && let Some(process_id) = Pid::from_raw(raw)
            {
                // What: `kill_process(..., Signal::KILL)` kills one listed process.
                // Why:  only the fixture cgroup's process is signalled.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // process.kill(pid, 'SIGKILL');
                // ```
                let _sent: Result<(), rustix::io::Errno> =
                    kill_process(process_id, Signal::KILL);
            }
        }
        // What: `deadline` bounds the wait for the listed processes to vanish.
        // Why:  a busy host may take a moment to remove killed processes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = Date.now() + 5000;
        // ```
        let deadline = std::time::Instant::now() + Duration::from_millis(5_000);
        // What: `loop` polls until no listed process remains or the bound passes.
        // Why:  the cgroup folder is removed only once its processes are gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (Date.now() < deadline) { ... }
        // ```
        loop {
            // What: `any_alive` is true while one listed process is still known.
            // Why:  the wait ends when every process left the table.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let alive = pids.some((pid) => { try { process.kill(pid, 0); return true; } catch { return false; } });
            // ```
            let any_alive: bool =
                pids.iter().any(|pid| return process_is_alive(*pid));
            if !any_alive {
                break;
            }
            if std::time::Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        // What: `remove_dir_all` removes the fixture control group.
        // Why:  the stopped scope takes its group with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.rmSync(cgroup, { recursive: true, force: true });
        // ```
        let _removed = remove_dir_all(cgroup.as_path());
        // What: `remove_file` frees the active unit lease.
        // Why:  the unit name can be used again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.rmSync(path.join(directory, 'active-units', unit), { force: true });
        // ```
        let _lease_removed =
            remove_file(directory.join("active-units").join(unit));
    }
    // What: `return ExitCode::SUCCESS` answers a completed stop.
    // Why:  the manager ended the named scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(0);
    // ```
    return ExitCode::SUCCESS;
}
