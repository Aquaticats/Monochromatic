//! What:
//!  Native stand-in `systemd-run` role for the bounded check command tests.
//! Why:
//!  Tests exercise the real scope runner without Node,
//!  shell scripts,
//!  a real unit or the session manager.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the stand-in systemd-run program of stand-in-scope-programs-for-tests.ts
//! ```

/// Import the shared recording and fixture helpers.
///
/// What:
///     `append_json_line`,
///     `cgroup_path_for`,
///     `clean_up_scope`,
///     `environment_text`,
///     `processes_in_group`,
///     `stand_in_directory` and `write_quietly` record and manage the fixture.
/// Why:
///     the start role shares fixture paths and recording with every stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shared helpers of the stand-in modules
/// ```
use crate::bounded_check_command_stand_in_scope_files::{
    append_json_line,
    cgroup_path_for,
    clean_up_scope,
    environment_text,
    processes_in_group,
    stand_in_directory,
    write_quietly,
};
/// Import filesystem creation and file writes for the fixture cgroup.
///
/// What:
///     `create_dir_all` and `write` make the fixture cgroup and list its processes.
/// Why:
///     the scope runner reads this group while the command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    create_dir_all,
    write,
};
/// Import command extension for a new process group.
///
/// What:
///     `CommandExt::process_group(0)` makes the child lead its own group.
/// Why:
///     the process group stands in for the scope's control group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(program, args, { detached: true })
/// ```
use std::os::unix::process::CommandExt;
/// Import `PathBuf` for fixture folder paths.
///
/// What:
///     `PathBuf` owns a joined path;
///     its sibling `Path` is the borrowed form `join` builds from.
/// Why:
///     the recording and cgroup folders need owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import command construction and standard streams for the child.
///
/// What:
///     `Command` starts the scripted child and `Stdio` configures its streams.
/// Why:
///     the scope stand-in runs the check's command as its own child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitCode,
    Stdio,
};

/// Act as `systemd-run --scope`:
/// record,
/// lease the unit name,
/// Act as `systemd-run --scope`:
/// record,
/// lease the unit name,
/// run the command in its own process group and leave surviving members listed.
///
/// What:
///     reproduces the TypeScript scope stand-in's behavior in Rust.
/// Why:
///     tests exercise the real scope runner and its stop path without systemd.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInSystemdRunProgram = `...`;
/// ```
pub fn systemd_run(arguments: &[String]) -> ExitCode {
    // What: `directory` is the fixture recording folder.
    // Why:  calls and the active-unit lease live there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = process.env.CHECK_STAND_IN_DIR;
    // ```
    let directory: PathBuf = stand_in_directory();
    // What: `append_json_line(..., arguments)` records this start call.
    // Why:  tests compare the exact argument array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.appendFileSync(path.join(directory, 'systemd-run.jsonl'), JSON.stringify(args) + '\n');
    // ```
    append_json_line(
        directory.as_path(),
        "systemd-run.jsonl",
        &arguments.to_vec(),
    );
    // What: `if environment_text(...) == "1"` refuses the start when asked.
    // Why:  tests cover a manager that refuses a start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.CHECK_STAND_IN_SCOPE_FAIL === '1') { ... }
    // ```
    if environment_text("CHECK_STAND_IN_SCOPE_FAIL") == "1" {
        // What: writes the refusal sentence to standard error.
        // Why:  the runner's captured streams show why the start failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write('Failed to start transient scope unit: the stand-in was asked to refuse this start\n');
        // ```
        write_quietly(
            std::io::stderr(),
            b"Failed to start transient scope unit: the stand-in was asked to refuse this start\n",
        );
        // What: `return ExitCode::from(1)` answers the refusal status.
        // Why:  the start failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exit(1);
        // ```
        return ExitCode::from(1);
    }
    // What: `unit` is the value after `--unit=`.
    // Why:  every scope start and stop is named by this unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unitArgument = args.find((a) => a.startsWith('--unit='));
    // ```
    let mut unit: Option<String> = None;
    for argument in arguments {
        // What: `strip_prefix("--unit=")` finds the unit argument.
        // Why:  the runner always sends it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (argument.startsWith('--unit=')) unit = argument.slice('--unit='.length);
        // ```
        if let Some(found) = argument.strip_prefix("--unit=") {
            // What: `unit = Some(found.to_string())` stores the unit name.
            // Why:  the lease and cgroup path use it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // unit = argument.slice('--unit='.length);
            // ```
            unit = Some(found.to_string());
        }
    }
    // What: `unit_name` is the found unit or a refusal.
    // Why:  a start without a unit cannot be recorded against one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (unitArgument === undefined) { stderr.write('the stand-in systemd-run was given no unit name\n'); process.exit(2); }
    // ```
    let unit_name: String = match unit {
        Some(found) => found,
        None => {
            // What: writes the missing-unit refusal.
            // Why:  the fixture needs one unit per scope.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('the stand-in systemd-run was given no unit name\n');
            // ```
            write_quietly(
                std::io::stderr(),
                b"the stand-in systemd-run was given no unit name\n",
            );
            // What: `return ExitCode::from(2)` answers the usage refusal.
            // Why:  the start was malformed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(2);
            // ```
            return ExitCode::from(2);
        }
    };
    // What: `active` is the folder holding active unit leases.
    // Why:  a second start of an active unit must fail as systemd refuses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const active = path.join(directory, 'active-units'); fs.mkdirSync(active, { recursive: true });
    // ```
    let active: PathBuf = directory.join("active-units");
    // What: `create_dir_all` makes the lease folder.
    // Why:  the lease file lands in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(active, { recursive: true });
    // ```
    let _made = create_dir_all(active.as_path());
    // What: `lease` is this unit's active marker.
    // Why:  `create_new` refuses an already-active unit name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lease = path.join(active, unit);
    // ```
    let lease: PathBuf = active.join(unit_name.as_str());
    // What: `lease_file` holds the active unit open while the child runs.
    // Why:  a duplicate start sees the file and refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leaseDescriptor = fs.openSync(lease, 'wx');
    // ```
    let _lease_file = match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(lease.as_path())
    {
        Ok(file) => file,
        Err(_error) => {
            // What: writes the already-active-unit refusal.
            // Why:  the real manager refuses one active scope name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('Failed to start transient scope unit: Unit ' + unit + '.scope already exists.\n');
            // ```
            let message: String = format!(
                "Failed to start transient scope unit: Unit {unit_name}.scope already exists.\n"
            );
            write_quietly(std::io::stderr(), message.as_bytes());
            // What: `return ExitCode::from(1)` answers the refused start.
            // Why:  two active scopes may not share one name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(1);
            // ```
            return ExitCode::from(1);
        }
    };
    // What: `separator` is the position of `--`.
    // Why:  everything after it is the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const separator = args.indexOf('--');
    // ```
    let separator: usize = match arguments
        .iter()
        .position(|argument| return argument == "--")
    {
        Some(found) => found,
        None => {
            // What: `clean_up_scope` frees the unit lease after malformed input.
            // Why:  a refused start leaves no active unit behind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // fs.closeSync(leaseDescriptor); fs.rmSync(lease, { force: true });
            // ```
            clean_up_scope(directory.as_path(), unit_name.as_str());
            // What: writes the missing-command refusal.
            // Why:  the start needs a command after `--`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('the stand-in systemd-run was given no command after --\n');
            // ```
            write_quietly(
                std::io::stderr(),
                b"the stand-in systemd-run was given no command after --\n",
            );
            // What: `return ExitCode::from(2)` answers the usage refusal.
            // Why:  the start was malformed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(2);
            // ```
            return ExitCode::from(2);
        }
    };
    // What: `command_words` borrows the words after `--`.
    // Why:  the command receives them whole after its program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [program, ...rest] = args.slice(separator + 1);
    // ```
    let command_words: &[String] = match arguments.get(separator + 1..) {
        Some(found) => found,
        None => &[],
    };
    // What: `program` is the command word after `--`.
    // Why:  a start without a command is refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [program, ...rest] = commandWords;
    // ```
    let program: &str = match command_words.first() {
        Some(found) => found.as_str(),
        None => {
            // What: frees the lease for a command-less start.
            // Why:  the start is refused.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // fs.rmSync(lease, { force: true });
            // ```
            clean_up_scope(directory.as_path(), unit_name.as_str());
            // What: writes the missing-command refusal.
            // Why:  the fixture expects a command after `--`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('the stand-in systemd-run was given no command after --\n');
            // ```
            write_quietly(
                std::io::stderr(),
                b"the stand-in systemd-run was given no command after --\n",
            );
            // What: `return ExitCode::from(2)` answers the usage refusal.
            // Why:  the start was malformed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(2);
            // ```
            return ExitCode::from(2);
        }
    };
    // What: `child` starts the command in a process group of its own.
    // Why:  the group stands in for the scope's control group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(program, rest, { stdio: 'inherit', detached: true });
    // ```
    let child_result = Command::new(program)
        .args(&command_words[1..])
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .process_group(0)
        .spawn();
    let mut child = match child_result {
        Ok(started) => started,
        Err(error) => {
            // What: removes the lease and cgroup after a failed start.
            // Why:  no scope exists for a command that never started.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // cleanUpScope();
            // ```
            clean_up_scope(directory.as_path(), unit_name.as_str());
            // What: writes the start refusal with the program and reason.
            // Why:  the runner's captured stderr shows why the scope client failed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('the stand-in systemd-run could not start ' + program + ': ' + error.message + '\n');
            // ```
            let message: String =
                format!("the stand-in systemd-run could not start {program}: {error}\n");
            write_quietly(std::io::stderr(), message.as_bytes());
            // What: `return ExitCode::from(1)` answers the failed start.
            // Why:  the client exited nonzero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.exit(1);
            // ```
            return ExitCode::from(1);
        }
    };
    // What: `child_pid` is the process group and cgroup member id.
    // Why:  the fixture cgroup lists this process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pgid = child.pid;
    // ```
    let child_pid: u32 = child.id();
    // What: `cgroup` is the fixture path for this unit scope.
    // Why:  the runner reads its processes and counters from this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cgroup = path.join(directory, 'cgroup', ...);
    // ```
    let cgroup: PathBuf = cgroup_path_for(directory.as_path(), unit_name.as_str());
    // What: `create_dir_all` makes the control-group folder.
    // Why:  the runner lists its `cgroup.procs`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(cgroup, { recursive: true });
    // ```
    let _cgroup_made = create_dir_all(cgroup.as_path());
    // What: `write` puts the child's process number into `cgroup.procs`.
    // Why:  the stop stand-in reads this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(path.join(cgroup, 'cgroup.procs'), String(child.pid) + '\n');
    // ```
    let _listed = write(cgroup.join("cgroup.procs"), format!("{child_pid}\n"));
    // What: `waited` is the child's exit status or wait error.
    // Why:  the stand-in answers after the command ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.once('exit', (code, signal) => { ... });
    // ```
    let waited = child.wait();
    // What: `remaining` lists group members still running after the child ended.
    // Why:  a leftover child keeps the scope active.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remaining = processesInGroup(child.pid).filter((pid) => pid !== child.pid);
    // ```
    let remaining: Vec<u32> = processes_in_group(child_pid);
    // What: `if !remaining.is_empty()` keeps the cgroup and lease for the stop.
    // Why:  the runner reads the leftovers and ends the scope by name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (remaining.length > 0) fs.writeFileSync(path.join(cgroup, 'cgroup.procs'), remaining.map(String).join('\n') + '\n');
    // else cleanUpScope();
    // ```
    if !remaining.is_empty() {
        // What: `listed` joins every remaining process number with newlines.
        // Why:  `cgroup.procs` lists one process per line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = remaining.map(String).join('\n') + '\n';
        // ```
        let mut listed: String = String::new();
        for pid in &remaining {
            // What: `push_str(format!(...))` appends one process line.
            // Why:  the cgroup file holds a newline-separated list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // listed += String(pid) + '\n';
            // ```
            listed.push_str(format!("{pid}\n").as_str());
        }
        // What: `write` replaces `cgroup.procs` with the surviving members.
        // Why:  the runner's leftover reader sees only the processes still there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.writeFileSync(path.join(cgroup, 'cgroup.procs'), listed);
        // ```
        let _updated = write(cgroup.join("cgroup.procs"), listed);
    } else {
        // What: `clean_up_scope` removes the group and lease when no child survives.
        // Why:  a finished scope leaves nothing in the fixture tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // cleanUpScope();
        // ```
        clean_up_scope(directory.as_path(), unit_name.as_str());
    }
    // What: `match waited` maps the child's exit status.
    // Why:  the client answers the command's own status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (code !== null) process.exit(code); process.exit(1);
    // ```
    return match waited {
        Ok(status) => match status.code() {
            Some(code) => match u8::try_from(code) {
                Ok(found) => ExitCode::from(found),
                Err(_error) => ExitCode::from(1),
            },
            None => ExitCode::from(1),
        },
        Err(_error) => ExitCode::from(1),
    };
}
