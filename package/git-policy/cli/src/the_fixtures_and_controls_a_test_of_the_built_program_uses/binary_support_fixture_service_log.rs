//! What:
//!  What a fixture's commit services write on their standard error:
//! the pipe that keeps it while they run,
//! the end of it that a failure carries,
//! and the event that says the copy of it has ended.
//! Why:
//!  A service that refuses a step or ends says so only on its own error stream,
//! an inherited stream mixes that line with the output of every other control running at the same moment,
//! and a panic removes the fixture the line belongs to;
//! so the words go to a file beside the fixture and to the stream a person reads.
//!  The copy runs on a thread of its own,
//!  so the file holds what a service wrote only once that thread has written it:
//! the pipe closes when the last service holding it ends,
//! the thread then ends,
//! and `kept_stderr_pipe` answers a channel that says so.
//! A read that decides anything waits for that event first
//! (`end_the_pressure` does),
//! or,
//! while the service goes on,
//! for the words it decides on
//! (`service_log_once_it_says`);
//! a single read of the log is never what a control's verdict rests on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { writer, copyEnded } = keptStderrPipe(root); // copies into `${root}/service.log` and into process.stderr
//! await copyEnded; const said = serviceLog(root).slice(-8 * 1024);
//! ```

use std::os::fd::OwnedFd;
use std::path::Path;

/// The file under the fixture root that keeps what its services wrote on standard error.
/// A failure names it,
/// so the service's own words outlive the fixture that a panic removes.
pub const SERVICE_LOG_FILE: &str = "service.log";

/// How many bytes of a service log a failure carries:
/// a service writes a line per landing,
/// so the end of the log says how it ended,
/// and the rest would bury the failure it belongs to.
const SERVICE_LOG_KEPT_BYTES: u64 = 8 * 1024;

/// What:
///  The writing end of a pipe whose other end copies what a service writes on standard error into
///  `SERVICE_LOG_FILE` under `root` and into this test's own error stream,
///  and the end of a channel that says the copy has ended.
/// Why:
///   An inherited stream loses the line that explains a failure with the fixture a panic removes,
/// and a file alone would take the service's words off the output a person reads while it runs;
/// the copy keeps both.
///  A read that decides anything cannot wait on the clock for the copy:
///  the pipe closes when the service's own end closes it,
///  and the copy ends after that,
///  so the channel's message is the event the read waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [reader, writer] = os.pipe(); const copyEnded = spawn(() => copy(reader, [logFile, process.stderr])); return { writer, copyEnded };
/// ```
pub fn kept_stderr_pipe(root: &Path) -> std::io::Result<(OwnedFd, std::sync::mpsc::Receiver<()>)> {
    let (mut reader, writer): (std::io::PipeReader, std::io::PipeWriter) = std::io::pipe()?;
    let path: std::path::PathBuf = root.join(SERVICE_LOG_FILE);
    let (ended, when_it_ends): (std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>) =
        std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut file: Option<std::fs::File> = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path.as_path())
            .ok();
        let mut chunk: [u8; 4096] = [0; 4096];
        loop {
            match std::io::Read::read(&mut reader, &mut chunk) {
                Ok(0) => break,
                Ok(read) => {
                    let said: &[u8] = &chunk[..read];
                    if let Some(held) = file.as_mut() {
                        let _written = std::io::Write::write_all(held, said);
                    }
                    let _shown = std::io::Write::write_all(&mut std::io::stderr(), said);
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        // The end of the copy is the event a deciding read waits for; a receiver already dropped is no one to tell.
        let _said = ended.send(());
    });
    return Ok((OwnedFd::from(writer), when_it_ends));
}

/// What:
///  The end of the log of a fixture's services,
/// as a failure carries it.
/// Why:
///   The line that settles a failure is one line;
/// a whole log would bury the failure it belongs to.
///  What this reads is evidence for a person,
/// never the event a control's verdict rests on:
/// the file holds what a service wrote only once the copy of its stream has ended,
/// so this is read after the pressure has ended and the copy's end was waited for (`end_the_pressure`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = serviceLog(root).slice(-8 * 1024); // after copyEnded
/// ```
pub fn service_log(root: &Path) -> String {
    use std::io::{
        Read,
        Seek,
    };
    let path: std::path::PathBuf = root.join(SERVICE_LOG_FILE);
    let Ok(mut file) = std::fs::File::open(path.as_path()) else {
        return String::from("(the fixture's service wrote nothing)");
    };
    let length: u64 = file
        .metadata()
        .map(|metadata| {
            return metadata.len();
        })
        .unwrap_or_default();
    let _skipped = file.seek(std::io::SeekFrom::Start(
        length.saturating_sub(SERVICE_LOG_KEPT_BYTES),
    ));
    let mut kept: Vec<u8> = Vec::new();
    let _read = file.read_to_end(&mut kept);
    return format!(
        "the service logged ({} bytes kept):\n{}",
        kept.len(),
        String::from_utf8_lossy(kept.as_slice())
    );
}

/// How long a look at the log rests before the next one.
const LOOK_EVERY: std::time::Duration = std::time::Duration::from_millis(20);

/// What:
///  The service log under `root` once it holds `words`,
///  or what it holds when `patience` is over.
/// Why:
///  The copy of the service's words runs on a thread of its own,
///  so a control that reads the file once,
///  right after an answer of the service,
///  can read it before that thread has written the line it looks for:
///  with two tests for each processor such a control was red once at GitHub.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const log = await serviceLogOnceItSays(root, 'framing newline', PATIENCE); expect(log).toContain('framing newline');
/// ```
pub fn service_log_once_it_says(
    root: &Path,
    words: &str,
    patience: std::time::Duration,
) -> String {
    let path: std::path::PathBuf = root.join(SERVICE_LOG_FILE);
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        let said: String = std::fs::read_to_string(path.as_path()).unwrap_or_default();
        if said.contains(words) || began.elapsed() >= patience {
            return said;
        }
        std::thread::sleep(LOOK_EVERY);
    }
}

/// What:
///  Every fact a killed-service failure needs to tell why the restarted service did not listen:
///  the service log,
///  the journal folder with its records,
///  the index lock and its owner record,
///  the abstract socket line,
///  and every process of the fixture with its open files.
/// Why:
///  A restarted service's words went to a stream the failure never carried,
///  and the killed service's lock,
///  children and socket owner are all outside the client's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = failureFacts(root, repo, address);
/// ```
pub fn failure_facts(
    root: &Path,
    repo: &Path,
    address: &str,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let mut lines: Vec<String> = Vec::new();
    lines.push(service_log(root));
    let journal: std::path::PathBuf = root.join("journal");
    lines.push(format!("journal folder {}:", journal.display()));
    if let Ok(entries) = std::fs::read_dir(journal.as_path()) {
        let mut names: Vec<String> = entries
            .flatten()
            .map(|entry| {
                let name: String = entry.file_name().to_string_lossy().into_owned();
                let body: String = std::fs::read_to_string(entry.path())
                    .unwrap_or_default()
                    .chars()
                    .take(4000)
                    .collect();
                return format!("  {name}: {body:?}");
            })
            .collect();
        names.sort();
        lines.extend(names);
    } else {
        lines.push(String::from("  (no journal folder)"));
    }
    let lock: std::path::PathBuf = repo.join(".git/index.lock");
    let lock_text: String = match std::fs::read_to_string(lock.as_path()) {
        Ok(text) => text,
        Err(error) => format!("no lock ({error})"),
    };
    lines.push(format!("index lock {}: {lock_text:?}", lock.display()));
    let unix_lines: Vec<String> = std::fs::read_to_string("/proc/net/unix")
        .unwrap_or_default()
        .lines()
        .filter(|line| line.contains(address))
        .map(str::to_string)
        .collect();
    lines.push(format!(
        "abstract socket lines for {address}: {unix_lines:?}"
    ));
    let socket_inodes: Vec<String> = unix_lines
        .iter()
        .filter_map(|line| {
            // `/proc/net/unix` has Inode in the seventh column and the optional Path last, so `.last()` is a name.
            return line
                .split_whitespace()
                .nth(6)
                .map(|inode| format!("socket:[{inode}]"));
        })
        .collect();
    lines.push(String::from(
        "processes of the fixture and what they hold open:",
    ));
    if let Ok(processes) = std::fs::read_dir("/proc") {
        for process in processes.flatten() {
            let pid: String = process.file_name().to_string_lossy().into_owned();
            if !pid.chars().all(|character| character.is_ascii_digit()) {
                continue;
            }
            let base: std::path::PathBuf = process.path();
            let cmdline: String = std::fs::read(base.join("cmdline"))
                .map(|bytes| String::from_utf8_lossy(bytes.as_slice()).replace('\0', " "))
                .unwrap_or_default();
            let cwd: String = std::fs::read_link(base.join("cwd"))
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default();
            let mut open: Vec<String> = Vec::new();
            let mut socket_holder: bool = false;
            if let Ok(fds) = std::fs::read_dir(base.join("fd")) {
                for fd in fds.flatten() {
                    let name: String = fd.file_name().to_string_lossy().into_owned();
                    let target: String = std::fs::read_link(fd.path())
                        .map(|path| path.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    if socket_inodes.iter().any(|inode| target == *inode) {
                        socket_holder = true;
                    }
                    if target.contains(root_text.as_str()) || target.starts_with("socket:[") {
                        open.push(format!("{name}->{target}"));
                    }
                }
            }
            let of_the_fixture: bool = cmdline.contains(root_text.as_str())
                || cmdline.contains(address)
                || cwd.contains(root_text.as_str())
                || socket_holder
                || open.iter().any(|entry| entry.contains(root_text.as_str()));
            if of_the_fixture {
                lines.push(format!(
                    "  pid {pid}: cmdline={cmdline:?} cwd={cwd:?} open={open:?} holds_abstract_socket={socket_holder}"
                ));
            }
        }
    }
    return lines.join("\n");
}

/// Controls of the facts a killed-service failure prints stay in the test binary.
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{
        SocketAddr,
        UnixListener,
    };

    /// What:
    ///  A failure's facts name the process that holds the abstract socket.
    /// Why:
    ///  The seventh column of `/proc/net/unix` is the inode and the last is the name;
    /// reading the last column as an inode found no holder.
    #[test]
    fn a_process_holding_the_name_is_named_in_failure_facts() {
        let name: String = format!(
            "cli-git-service-log-holder-{}-{}",
            std::process::id(),
            line!()
        );
        let socket: SocketAddr =
            SocketAddr::from_abstract_name(name.as_bytes()).expect("an abstract name");
        let _held: UnixListener = UnixListener::bind_addr(&socket).expect("the name is held");
        let fixture: crate::support_fixture_service::Fixture =
            crate::support_fixture_directories::fixture("service-log-holder");
        let facts: String = failure_facts(
            fixture.root.as_path(),
            fixture.root.join("repo").as_path(),
            name.as_str(),
        );
        let own: String = format!("pid {}:", std::process::id());
        assert!(
            facts.contains(own.as_str()) && facts.contains("holds_abstract_socket=true"),
            "the holder is named in the facts:\n{facts}"
        );
    }
}
