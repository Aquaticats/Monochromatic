//! The last process before user work starts inside a Pi systemd scope.
//! It checks the placement, offers the controller one launch, waits for
//! permission and reports what the kernel recorded while it is still a member.
//! The command is always an argument vector. The socket carries no command.

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, ExitStatus};

/// Read one counter by name. An unavailable counter cannot establish a kill.
fn counter(text: &str, name: &str) -> Option<u64> {
    for line in text.lines() {
        if let Some((key, value)) = line.split_once(' ')
            && key == name
        {
            return value.parse().ok();
        }
    }
    return None;
}

/// Capture counters while the monitor keeps the cgroup populated.
fn events(group: &Path) -> String {
    return fs::read_to_string(group.join("memory.events")).unwrap_or_default();
}

/// A missing or decreasing reading is unknown, even after a nonzero exit.
fn delta(before: &str, after: &str, key: &str) -> String {
    let Some(start) = counter(before, key) else {
        return String::from("-");
    };
    let Some(amount) = counter(after, key).and_then(|value| return value.checked_sub(start)) else {
        return String::from("-");
    };
    return amount.to_string();
}

/// Require the exact v2 cgroup. A neighboring scope with the same suffix
/// in a different slice is not this launch.
fn membership<'a>(text: &'a str, expected: &str) -> io::Result<&'a str> {
    for line in text.lines() {
        if let Some(path) = line.strip_prefix("0::")
            && path == expected
            && path.starts_with('/')
            && !path.split('/').any(|part| return matches!(part, ".." | "."))
        {
            return Ok(path);
        }
    }
    return Err(io::Error::other(format!(
        "Pi's monitor did not enter the expected scope {expected}"
    )));
}

/// A timed-out controller closes the connection. Only a complete matching
/// response can authorize one launch, even when setup finishes late.
fn await_start(socket: &mut UnixStream, nonce: &str) -> io::Result<()> {
    let expected = format!("start {nonce}\n");
    let mut reply = vec![0; expected.len()];
    socket.read_exact(&mut reply)?;
    if reply != expected.as_bytes() {
        return Err(io::Error::other("Pi's controller did not accept this launch"));
    }
    return Ok(());
}

/// Report either an ordinary exit code or the signal observed by waitpid.
fn result_number(value: Option<i32>) -> String {
    return match value {
        Some(number) => number.to_string(),
        None => String::from("-"),
    };
}

/// Shell-compatible signal status when the controller lost the final report.
fn exit_code(status: ExitStatus) -> ExitCode {
    if let Some(code) = status.code() {
        return ExitCode::from(code as u8);
    }
    // Bash reports a terminating signal as 128 plus the signal number.
    return match status.signal() {
        Some(signal) => ExitCode::from((128 + signal) as u8),
        None => ExitCode::FAILURE,
    };
}

/// Read command arguments as bytes, including the executable and the cwd.
fn monitor() -> io::Result<ExitCode> {
    let mut args = env::args_os().skip(1);
    let [Some(endpoint), Some(nonce_word), Some(profile_word), Some(group_word), Some(cwd), Some(executable)] =
        std::array::from_fn(|_| return args.next())
    else {
        return Err(io::Error::other("Pi's monitor needs a launch endpoint, nonce, profile, cgroup, folder and executable"));
    };
    let nonce = nonce_word.to_string_lossy();
    let profile = profile_word.to_string_lossy();
    if !matches!(profile.as_ref(), "session" | "command" | "process")
        || nonce.is_empty()
        || !nonce.bytes().all(|b| return b.is_ascii_hexdigit())
    {
        return Err(io::Error::other("Pi's monitor received an invalid launch identity"));
    }
    let cwd_path = PathBuf::from(cwd);
    if env::current_dir()? != cwd_path {
        return Err(io::Error::other(format!(
            "Pi's monitor expected working directory {}", cwd_path.display()
        )));
    }
    let current = fs::read_to_string("/proc/self/cgroup")?;
    let actual = membership(&current, &group_word.to_string_lossy())?;
    let group = Path::new("/sys/fs/cgroup").join(actual.trim_start_matches('/'));
    let before = events(&group);
    let mut socket = UnixStream::connect(endpoint)?;
    writeln!(socket, "ready {nonce} {profile} {actual}")?;
    await_start(&mut socket, &nonce)?;
    let status = Command::new(&executable).args(args).status().map_err(|error| {
        return io::Error::other(format!("starting {} failed after approval ({error})", executable.to_string_lossy()));
    })?;
    let after = events(&group);
    // Losing the listener after launch cannot change the command's status.
    let _reported = writeln!(
        socket,
        "done {nonce} {} {} {} {}",
        result_number(status.code()),
        result_number(status.signal()),
        delta(&before, &after, "oom"),
        delta(&before, &after, "oom_kill")
    );
    return Ok(exit_code(status));
}

/// Startup failures travel on stderr before Pi logging exists.
fn main() -> ExitCode {
    return match monitor() {
        Ok(status) => status,
        Err(error) => {
            eprintln!("Pi scope monitor: {error}");
            ExitCode::FAILURE
        }
    };
}

#[cfg(test)]
#[path = "scope_monitor_tests.rs"]
mod tests;
