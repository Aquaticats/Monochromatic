//! What:
//!  Shared recording,
//!  fixture path and process-group helpers of the bounded check command stand-ins.
//! Why:
//!  The scope start and stop roles and the program roles record calls and agree on fixture paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shared helpers of stand-in-scope-programs-for-tests.ts
//! ```

/// Import serde's serializer for recorded calls.
///
/// What:
///     `Serialize` turns one argument array or record into JSON text.
/// Why:
///     the fixture reads recorded calls as JSON lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(...)
/// ```
use serde::Serialize;
/// Import filesystem operations for recording and the fixture cgroup.
///
/// What:
///     `OpenOptions`,
///     `create_dir_all`,
///     `read_to_string`,
///     `remove_dir_all` and `remove_file`
///     create,
///     read and remove fixture files.
/// Why:
///     the stand-ins record calls and stand a process group in for a scope cgroup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, mkdirSync, readFileSync, rmSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    create_dir_all,
    read_to_string,
    remove_dir_all,
    remove_file,
};
/// Import `Write` for appending JSON lines.
///
/// What:
///     `Write::write_all` writes whole byte slices to files and streams.
/// Why:
///     the stand-in records calls and writes its scripted output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fs.appendFileSync; process.stdout.write
/// ```
use std::io::Write;
/// Import path types for executable names and fixture paths.
///
/// What:
///     `Path` borrows paths and `PathBuf` owns joined paths.
/// Why:
///     the fixture directory and cgroup path are joined per call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, basename } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import rustix's uid and process probe calls.
///
/// What:
///     `getuid`,
///     `Pid` and `test_kill_process` name the account and probe fixture processes.
/// Why:
///     the fixture cgroup path depends on the account and stop waits probe listed processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.getuid(); process.kill(pid, 0)
/// ```
use rustix::process::{
    Pid,
    getuid,
    test_kill_process,
};

/// What:
///     wraps `std::env::var` with an empty fallback.
/// Why:
///     every stand-in mode reads optional fixture variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.NAME ?? ''
/// ```
pub fn environment_text(name: &str) -> String {
    // What: `match` returns the variable or empty text.
    // Why:  absent variables mean a default behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.env[name] ?? '';
    // ```
    return std::env::var(name).unwrap_or_default();
}

/// The fixture directory recorded calls go to.
///
/// What:
///     reads `CHECK_STAND_IN_DIR` as a path.
/// Why:
///     all stand-ins of one test share one recording folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.CHECK_STAND_IN_DIR
/// ```
pub fn stand_in_directory() -> PathBuf {
    // What: `PathBuf::from(...)` owns the folder path.
    // Why:  the caller joins a file name into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.env.CHECK_STAND_IN_DIR;
    // ```
    return PathBuf::from(environment_text("CHECK_STAND_IN_DIR"));
}

/// Write bytes to one stream and ignore a broken pipe.
///
/// What:
///     writes all bytes of a slice and drops the result.
/// Why:
///     a stand-in stopped by a deadline may write to a closed stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { stream.write(bytes); } catch {}
/// ```
pub fn write_quietly(
    mut stream: impl Write,
    bytes: &[u8],
) {
    // What: `let _written = ...` ignores a closed-pipe error.
    // Why:  the stand-in must not panic when the runner already stopped it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stream.write(bytes); } catch {}
    // ```
    let _written: std::io::Result<()> = stream.write_all(bytes);
}

/// Append one JSON record as a line to a fixture file.
///
/// What:
///     creates the folder,
///     serializes the record and appends it plus a newline.
/// Why:
///     tests read each recorded call in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(dir, { recursive: true }); appendFileSync(path, JSON.stringify(record) + '\n');
/// ```
pub fn append_json_line<T: Serialize>(
    directory: &Path,
    file_name: &str,
    record: &T,
) {
    // What: `create_dir_all` makes the recording folder if absent.
    // Why:  a fresh fixture has no folder yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(directory, { recursive: true });
    // ```
    let _made = create_dir_all(directory);
    // What: `serde_json::to_string` serializes the record.
    // Why:  the fixture lines hold JSON.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = JSON.stringify(record);
    // ```
    let text: String = match serde_json::to_string(record) {
        Ok(serialized) => serialized,
        Err(_error) => String::from("null"),
    };
    // What: `OpenOptions::new().create(true).append(true).open(...)` opens the call log.
    // Why:  every call appends one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.appendFileSync(path, text + '\n');
    // ```
    match OpenOptions::new()
        .create(true)
        .append(true)
        .open(directory.join(file_name))
    {
        Ok(mut file) => {
            // What: `write_all` appends the record and newline.
            // Why:  each line is one recorded call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // file.write(text + '\n');
            // ```
            let line: String = format!("{text}\n");
            let _written: std::io::Result<()> = file.write_all(line.as_bytes());
        }
        Err(_error) => {
            // What: drops a failed open of the recording file.
            // Why:  the recorded call is test evidence and a fresh folder is expected to open.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // appendFileSync throws
            // ```
        }
    }
}

/// Whether one process number is still known to the kernel.
///
/// What:
///     probes the process number without sending a signal.
/// Why:
///     the stand-in waits for a killed scope process to leave the process table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { process.kill(pid, 0); return true; } catch { return false; }
/// ```
pub(crate) fn process_is_alive(pid: u32) -> bool {
    // What: `i32::try_from(pid)` converts the positive process number to a raw id.
    // Why:  `Pid::from_raw` takes a signed number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = Number(pid);
    // ```
    let raw: i32 = match i32::try_from(pid) {
        Ok(found) => found,
        Err(_error) => return false,
    };
    // What: `Pid::from_raw(raw)` builds a process id, answering none for zero or negative.
    // Why:  only positive process numbers name a process to probe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = Number(line);
    // ```
    let process_id = match Pid::from_raw(raw) {
        Some(found) => found,
        None => return false,
    };
    // What: `test_kill_process` succeeds while the kernel knows the process.
    // Why:  the stop waits until every listed process is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return testKill(pid);
    // ```
    return match test_kill_process(process_id) {
        Ok(()) => true,
        Err(_error) => false,
    };
}

/// Every process number in the process group led by one id.
///
/// What:
///     scans `/proc/<pid>/stat` after the closing parenthesis and compares the process group field.
/// Why:
///     the stand-in process group stands in for a scope's control group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processesInGroup(pgid) { ... readdirSync('/proc') ... }
/// ```
pub(crate) fn processes_in_group(pgid: u32) -> Vec<u32> {
    // What: `Vec::new()` starts the found process numbers.
    // Why:  the fixture writes every surviving group member.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = [];
    // ```
    let mut members: Vec<u32> = Vec::new();
    // What: `match std::fs::read_dir("/proc")` lists process folders.
    // Why:  the process group membership is read from each process's stat file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of fs.readdirSync('/proc')) ...
    // ```
    let entries = match std::fs::read_dir("/proc") {
        Ok(list) => list,
        Err(_error) => return members,
    };
    for entry_result in entries {
        // What: `let Ok(entry) = entry_result else { continue }` skips an unreadable entry.
        // Why:  processes come and go while `/proc` is listed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // continue on read errors
        // ```
        let Ok(entry) = entry_result else {
            continue;
        };
        // What: `entry.file_name().to_string_lossy()` names one `/proc` entry.
        // Why:  only numeric entries are processes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.name;
        // ```
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // What: `name.parse::<u32>()` accepts only numeric process folders.
        // Why:  `self`, `stat` and other entries are not process numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!/^[0-9]+$/.test(name)) continue;
        // ```
        if name.parse::<u32>().is_err() {
            continue;
        }
        // What: `read_to_string` reads one process's stat text.
        // Why:  the process group is a field after the process name's closing parenthesis.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stat = fs.readFileSync(`/proc/${name}/stat`, 'utf8');
        // ```
        let stat: String = match read_to_string(format!("/proc/{name}/stat")) {
            Ok(text) => text,
            Err(_error) => continue,
        };
        // What: `stat.rfind(')')` finds the end of the process name field.
        // Why:  the name itself may contain spaces or parentheses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const close = stat.lastIndexOf(')');
        // ```
        let closing: usize = match stat.rfind(')') {
            Some(found) => found,
            None => continue,
        };
        // What: `&stat[closing + 2..]` borrows fields after the parenthesis and space.
        // Why:  the process group is the third field of this tail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fields = stat.slice(close + 2).split(' ');
        // ```
        let tail: &str = match stat.get(closing + 2..) {
            Some(found) => found,
            None => continue,
        };
        // What: `tail.split(' ')` gives the tail fields.
        // Why:  field index two is the process group number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fields = tail.split(' ');
        // ```
        let fields: Vec<&str> = tail.split(' ').collect();
        // What: `fields.get(2)` reads the process group field.
        // Why:  a short stat line names no group.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const group = Number(fields[2]);
        // ```
        let group_text: &&str = match fields.get(2) {
            Some(found) => found,
            None => continue,
        };
        // What: `group_text.parse::<u32>()` compares the group with the child's id.
        // Why:  only group members belong to this scope stand-in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Number(fields[2]) === pgid) found.push(Number(name));
        // ```
        match group_text.parse::<u32>() {
            Ok(group) => {
                if group == pgid {
                    // What: `name.parse::<u32>()` returns the process number.
                    // Why:  the cgroup lists numeric process ids.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // found.push(Number(name));
                    // ```
                    if let Ok(pid) = name.parse::<u32>() {
                        // What: `.push(pid)` records one member of the group.
                        // Why:  surviving members are listed for the stop stand-in.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // found.push(pid);
                        // ```
                        members.push(pid);
                    }
                }
            }
            Err(_error) => {
                // What: skips a malformed process group field.
                // Why:  `/proc` can hold a disappearing process's partial line.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // continue
                // ```
            }
        }
    }
    // What: `return members` hands every group member back.
    // Why:  the stand-in writes them into the fixture cgroup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found;
    // ```
    return members;
}

/// The fixture cgroup path of one scope unit.
///
/// What:
///     joins the stand-in folder,
///     user slices and scope file name with the current account id.
/// Why:
///     the runner and stand-ins agree on the path without asking the manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.join(directory, 'cgroup', 'user.slice', 'user-' + uid + '.slice', 'user@' + uid + '.service', 'app.slice', unit + '.scope');
/// ```
pub(crate) fn cgroup_path_for(
    directory: &Path,
    unit: &str,
) -> PathBuf {
    // What: `getuid().as_raw()` reads the current real account id.
    // Why:  the scope path names this account's user manager.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uid = process.getuid();
    // ```
    let uid: u32 = getuid().as_raw();
    // What: `directory.join(...)` builds the whole control-group path.
    // Why:  every stand-in derives the same path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path.join(directory, 'cgroup', ..., unit + '.scope');
    // ```
    return directory
        .join("cgroup")
        .join("user.slice")
        .join(format!("user-{uid}.slice"))
        .join(format!("user@{uid}.service"))
        .join("app.slice")
        .join(format!("{unit}.scope"));
}

/// Remove the fixture cgroup and the active-unit lease of one scope.
///
/// What:
///     removes the cgroup folder recursively and the lease file.
/// Why:
///     a finished scope leaves neither the group nor the active unit name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.rmSync(cgroup, { recursive: true, force: true }); fs.rmSync(lease, { force: true });
/// ```
pub(crate) fn clean_up_scope(
    directory: &Path,
    unit: &str,
) {
    // What: `remove_dir_all` removes the fixture cgroup tree.
    // Why:  the real manager removes the scope's group when it ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.rmSync(cgroup, { recursive: true, force: true });
    // ```
    let _removed = remove_dir_all(cgroup_path_for(directory, unit));
    // What: `remove_file` removes the active unit lease.
    // Why:  the unit name is free once the scope ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.rmSync(path.join(active, unit), { force: true });
    // ```
    let _lease_removed = remove_file(directory.join("active-units").join(unit));
}
