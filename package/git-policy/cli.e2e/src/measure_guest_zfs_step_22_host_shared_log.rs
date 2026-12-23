//! What:
//!  The host-side readers of a mounted guest share's log files:
//!  building the share path,
//!  reading a log's last non-empty line,
//!  pulling a log into the run's log folder and removing a previous log.
//! Why:
//!  A backend that mounts the share in the guest keeps the log on this host,
//!  so the step 22 driver reads it without asking the guest agent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/e2e/step-22-arms/host-shared-log.ts
//! sharedFile({ home, name, file });
//! await lastLineWithText({ path });
//! await pullSharedLog({ home, name, file, logDir });
//! await discardSharedLog({ home, name, file });
//! ```

/// What:
///  `trim_javascript` removes JavaScript whitespace exactly as `String.prototype.trim` does.
///  `&str` borrows the line text and returns a slice of it (sibling `String` would allocate for every line).
/// Why:
///  The shared log is guest output,
///  and the trimmed lines are what the caller judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.trim();
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;

/// What:
///  `join_posix` joins path parts with Node's POSIX `path.join` rules.
///  It takes borrowed owned strings and returns an owned `String` because the result outlives the call.
/// Why:
///  The captured share paths follow `path.join` normalization,
///  not Rust `Path::join`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// What:
///  `GuestScriptRefusal` is the typed error a guest driver step returns.
///  It owns the error class name and message (sibling `String` alone would lose the class name).
/// Why:
///  A failed pull write or share removal is reported with the same refusal shape as the other guest steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(caught.message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  `OpenOptions`,
///  `Write`,
///  `OpenOptionsExt` and `Permissions` open the pulled log with owner-only mode.
///  `LOG_FILE_MODE` names the captured `0o600` mode.
/// Why:
///  A pulled guest log holds guest output,
///  and the captured mode is `0600` regardless of the process umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFile } from 'node:fs/promises';
/// import { LOG_FILE_MODE } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::LOG_FILE_MODE;
/// What:
///  `OpenOptions` builds the flags for opening one file for writing,
///  creating it and truncating what was there.
///  Its sibling `std::fs::write` writes a whole file in one call but takes no mode.
/// Why:
///  the shared-log copy below opens its host file with the creation mode,
///  which the one-call `fs::write` cannot take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from 'node:fs/promises';
/// ```
use std::fs::OpenOptions;
/// What:
///  `Write` is the trait that gives a writer `write_all`,
///  which writes every byte of a slice or reports the first failure.
///  Its sibling `BufWriter` wraps a writer to batch small writes.
/// Why:
///  the shared-log copy below writes the whole received text through it in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await file.writeFile(text);
/// ```
use std::io::Write;
/// What:
///  `OpenOptionsExt` is the Unix-only trait that adds `mode` to the option builder of an opened file,
///  setting the permission bits at creation time.
///  Its sibling on the standard builder is `write`,
///  which only says what may be done with the file.
/// Why:
///  the shared-log copy below creates its host file already at `LOG_FILE_MODE`,
///  so no moment exists where another account can read the guest's log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// open(path, 'w', 0o600);
/// ```
use std::os::unix::fs::OpenOptionsExt;

/// What:
///  The host path of one file inside a mounted guest's shared folder,
///  built with Node POSIX `path.join` rules.
///  Borrowed `&str` inputs keep callers from copying their words,
///  and the result owns the joined path.
/// Why:
///  The host-side reader finds a libvirt guest's share under the machine store without asking the guest agent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(home, '.local', 'share', 'mvm', 'vms', name, 'shared', file);
/// ```
pub fn shared_file(
    home: &str,
    name: &str,
    file: &str,
) -> String {
    // Copy every part into one owned list for `join_posix`.
    // Why: The shared helper takes owned strings, matching `path.join` parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = [home, '.local', 'share', 'mvm', 'vms', name, 'shared', file];
    // ```
    let parts: Vec<String> = vec![
        home.to_owned(),
        String::from(".local"),
        String::from("share"),
        String::from("mvm"),
        String::from("vms"),
        name.to_owned(),
        String::from("shared"),
        file.to_owned(),
    ];
    // Return the joined path.
    // Why: The caller reads or removes that exact host file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(...parts);
    // ```
    return join_posix(parts.as_slice());
}

/// What:
///  Read one file as UTF-8 text with replacement for invalid bytes,
///  or answer empty text when it cannot be read.
///  `path` borrows the path and the result owns the text because the file is closed before returning.
/// Why:
///  A file the guest has not written yet and one it is still writing both answer as no text yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await readFile(path, 'utf8'); } catch { return ''; }
/// ```
fn read_if_there(path: &str) -> String {
    // Read the whole file as bytes so invalid UTF-8 becomes replacement text,
    // as Node's UTF-8 decode does.
    // Why: The capture reads Node's decoded text for any file content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = await readFile(path);
    // const text = new TextDecoder().decode(bytes);
    // ```
    let bytes: Vec<u8> = match std::fs::read(path) {
        // Borrow the read bytes for decoding below.
        // Why: A successful read is the only branch with file text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = bytes;
        // ```
        Ok(read) => read,
        // Answer empty text on any read error.
        // Why: A missing or still-written file is no answer yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '';
        // ```
        Err(_) => return String::new(),
    };
    // Decode the bytes to owned UTF-8 text.
    // Why: The caller compares and writes the decoded text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new TextDecoder().decode(bytes);
    // ```
    return String::from_utf8_lossy(bytes.as_slice()).into_owned();
}

/// What:
///  The last line of a file that has text after trimming,
///  or empty text.
///  `path` is borrowed and the returned line is owned because the file text is dropped when the call returns.
/// Why:
///  A log that ends with its newline has an empty last element,
///  which is not a line,
///  and a missing file answers no line while the host waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = text.split('\n').map((line) => line.trim()).filter((line) => line.length > 0);
/// return lines.at(-1) ?? '';
/// ```
pub fn last_line_with_text(path: &str) -> String {
    // Read the file text,
    // answering empty text when it cannot be read.
    // Why: A file the guest has not created is not an error while waiting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { ... } catch { return ''; }
    // ```
    let text: String = read_if_there(path);
    // Start with empty text as the answer when no line holds text.
    // Why: An empty file has no last line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let last = '';
    // ```
    let mut last_line: String = String::new();
    for line in text.split('\n') {
        // Trim this line with JavaScript's whitespace rules.
        // Why: The captured reader trims each line before keeping it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trim();
        // ```
        let trimmed: &str = trim_javascript(line);
        if !trimmed.is_empty() {
            // Replace the answer with this non-empty line.
            // Why: The last non-empty line wins.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // last = trimmed;
            // ```
            last_line = trimmed.to_owned();
        }
    }
    return last_line;
}

/// What:
///  Write one pulled log into the run's log folder with owner-only mode.
///  `path` borrows the destination and `text` borrows the exact file text;
///  errors become the guest refusal shape.
/// Why:
///  The host keeps the guest's log as run evidence beside the step logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(path, text, { mode: 0o600 });
/// ```
fn write_pulled_log(
    path: &str,
    text: &str,
) -> Result<(), GuestScriptRefusal> {
    // Open the destination with truncation and the captured owner-only mode.
    // Why: Each pull replaces the previous copy and other accounts may not read it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = await open(path, 'w', 0o600);
    // ```
    let mut file = match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(LOG_FILE_MODE)
        .open(path)
    {
        // Keep the opened file for writing below.
        // Why: A successful open is the only branch with a handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const opened = file;
        // ```
        Ok(opened) => opened,
        // Return a plain refusal on an open error.
        // Why: A failed write is a step refusal with the captured error class.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(error.message);
        // ```
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    };
    // Write the whole text, mapping a write error to a refusal.
    // Why: A partial copy is not the log the guest wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await file.writeFile(text);
    // ```
    if let Err(error) = file.write_all(text.as_bytes()) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    return Ok(());
}

/// What:
///  Pull one guest log from the host's side of a mounted share into the run's log folder and answer its whole text.
///  Paths are borrowed and the returned text is owned because the copied file is read back from disk.
/// Why:
///  The driver keeps the guest's log in its log folder and judges that copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulled = await readIfThere({ path });
/// await writeFile(join(logDir, file), pulled, { mode: 0o600 });
/// return pulled;
/// ```
pub fn pull_shared_log(
    home: &str,
    name: &str,
    file: &str,
    log_dir: &str,
) -> Result<String, GuestScriptRefusal> {
    // Build the source path inside the guest's mounted share.
    // Why: The share is read on this host without asking the guest agent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = sharedFile({ home, name, file });
    // ```
    let source_path: String = shared_file(home, name, file);
    // Read the log text,
    // answering empty text when the file is not there yet.
    // Why: A missing log is preserved as an empty copy rather than a refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = await readIfThere({ path });
    // ```
    let pulled: String = read_if_there(source_path.as_str());
    // Build the destination path inside the run's log folder.
    // Why: The copy lands beside the step logs under the same file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const destination = join(logDir, file);
    // ```
    let destination: String = join_posix(&[log_dir.to_owned(), file.to_owned()]);
    // Write the copy with owner-only mode.
    // Why: The pulled log is the run's evidence and must keep the captured mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(destination, pulled, { mode: 0o600 });
    // ```
    write_pulled_log(destination.as_str(), pulled.as_str())?;
    return Ok(pulled);
}

/// What:
///  Remove one guest log from the host's side of a mounted share,
///  ignoring an absent file.
///  `home`,
///  `name` and `file` are borrowed;
///  errors become the refusal shape.
/// Why:
///  A previous attempt's log still ends with its own status line and would be read as this script's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(sharedFile({ home, name, file }), { force: true });
/// ```
pub fn discard_shared_log(
    home: &str,
    name: &str,
    file: &str,
) -> Result<(), GuestScriptRefusal> {
    // Build the host path of the log to remove.
    // Why: `rm --force` removes the file at that exact share path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = sharedFile({ home, name, file });
    // ```
    let path: String = shared_file(home, name, file);
    // Remove the file,
    // treating absence as success and any other error as a refusal.
    // Why: A first attempt has no old log, while a real removal error must fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rm(path, { force: true });
    // ```
    match std::fs::remove_file(path.as_str()) {
        // The file was removed.
        // Why: The share now holds no earlier status line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        Ok(()) => return Ok(()),
        // An absent file is the same success `force` gives.
        // Why: A first attempt has no previous log to remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'ENOENT') return;
        // ```
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        // Any other removal error becomes a plain refusal.
        // Why: A removal that failed leaves the old status line behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(error.message);
        // ```
        Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
    }
}

/// Sidecar tests for the host shared log helpers.
#[cfg(test)]
#[path = "measure_guest_zfs_step_22_host_shared_log_tests.rs"]
mod tests;
