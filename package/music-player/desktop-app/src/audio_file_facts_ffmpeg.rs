//! Reads facts through the installed ffprobe or ffmpeg,
//! and ends the child on cancel,
//! drop or parent death.

/// Import how FFmpeg's answers become the package's facts.
use monochromatic_audio_file_facts::{
    FfmpegFacts,
    facts_from_ffmpeg_report,
    facts_from_ffprobe_json,
};
/// Import the cancellation of this read.
use super::FactsStop;
/// Import the owned child process guard.
use std::io::Read;
/// Import the path types of the program and input.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child process types and standard streams.
use std::process::{
    Child,
    ChildStdout,
    ChildStderr,
    Command,
    ExitStatus,
    Stdio,
};
/// Import the time the wait loop sleeps between looks at the child.
use std::time::Duration;

/// How long the wait loop sleeps before looking at the child again.
const WAIT_STEP: Duration = Duration::from_millis(5);

/// One pipe read from a child process.
enum Pipe {
    /// Supported by ffprobe for its JSON answer.
    Stdout(ChildStdout),
    /// Supported by ffmpeg for its input report.
    Stderr(ChildStderr),
}

/// Reading the pipe of one started child.
impl Pipe {
    /// Reads the whole pipe into bytes.
    fn read_all(mut self) -> Vec<u8> {
        let mut bytes: Vec<u8> = Vec::new();
        let _ = self.read_into(&mut bytes);
        return bytes;
    }

    /// Reads the pipe's bytes into the vector.
    fn read_into(
        &mut self,
        bytes: &mut Vec<u8>,
    ) -> std::io::Result<()> {
        return match self {
            Pipe::Stdout(stream) => stream.read_to_end(bytes).map(|_| return ()),
            Pipe::Stderr(stream) => stream.read_to_end(bytes).map(|_| return ()),
        };
    }
}

/// The spawned child and its drive-open count,
/// killed and reaped on drop unless it already ended.
struct ChildGuard {
    /// The child process.
    child: Child,
    /// The open file count held while the child reads the file.
    _open: crate::files_on_the_drive::OpenOnTheDrive,
    /// The stop that names this child.
    stop: FactsStop,
    /// Process number of this child.
    pid: u32,
}

/// Ending the child when its guard drops.
impl Drop for ChildGuard {
    /// Kills and reaps the child unless it already exited.
    fn drop(&mut self) {
        if let Ok(Some(_)) = self.child.try_wait() {
            self.stop.child_ended(self.pid);
            return;
        }
        if let Err(error) = self.child.kill() {
            tracing::debug!(%error, "FFmpeg exited while stopping its facts read");
        }
        if let Err(error) = self.child.wait() {
            tracing::warn!(%error, "could not collect the FFmpeg facts exit status");
        }
        self.stop.child_ended(self.pid);
    }
}

/// Reads the facts of one file through the given programs.
pub(crate) fn read_facts_with_programs(
    path: &Path,
    extension: Option<&str>,
    ffmpeg: &Path,
    ffprobe: Option<&Path>,
    stop: &FactsStop,
) -> Option<FfmpegFacts> {
    let absolute: PathBuf = std::path::absolute(path).ok()?;
    if let Some(ffprobe_program) = ffprobe {
        let arguments = probe_arguments(&absolute);
        if let Some(output) = run(ffprobe_program, &arguments, true, stop) {
            let text = String::from_utf8_lossy(&output);
            if let Some(facts) = facts_from_ffprobe_json(&text, extension) {
                return Some(facts);
            }
            tracing::debug!(
                path = %path.display(),
                program = %ffprobe_program.display(),
                "ffprobe gave no usable facts"
            );
        }
        if stop.is_cancelled() {
            return None;
        }
    }
    let arguments = report_arguments(&absolute);
    let output = run(ffmpeg, &arguments, false, stop)?;
    let text = String::from_utf8_lossy(&output);
    return facts_from_ffmpeg_report(&text, extension);
}

/// The arguments that ask ffprobe for the file's format and streams as JSON.
fn probe_arguments(file: &Path) -> Vec<std::ffi::OsString> {
    let mut arguments: Vec<std::ffi::OsString> = vec![
        "-v".into(),
        "error".into(),
        "-print_format".into(),
        "json".into(),
        "-show_format".into(),
        "-show_streams".into(),
        "-i".into(),
    ];
    arguments.push(file.as_os_str().to_os_string());
    return arguments;
}

/// The arguments that make ffmpeg print its input report and decode nothing.
fn report_arguments(file: &Path) -> Vec<std::ffi::OsString> {
    let mut arguments: Vec<std::ffi::OsString> = vec![
        "-nostdin".into(),
        "-hide_banner".into(),
        "-i".into(),
    ];
    arguments.push(file.as_os_str().to_os_string());
    arguments.extend([
        "-map".into(),
        "0:a:0".into(),
        "-frames:a".into(),
        "0".into(),
        "-f".into(),
        "null".into(),
        "-".into(),
    ]);
    return arguments;
}

/// Runs one program and reads its answer pipe while the stop can end it.
fn run(
    program: &Path,
    arguments: &[std::ffi::OsString],
    capture_stdout: bool,
    stop: &FactsStop,
) -> Option<Vec<u8>> {
    let open = match crate::files_on_the_drive::OpenOnTheDrive::unless_the_drive_leaves() {
        Ok(open) => open,
        Err(error) => {
            tracing::debug!(%error, "the drive left before FFmpeg could read file facts");
            return None;
        }
    };
    let mut command = Command::new(program);
    command.args(arguments);
    command.stdin(Stdio::null());
    if capture_stdout {
        command.stdout(Stdio::piped()).stderr(Stdio::null());
    } else {
        command.stdout(Stdio::null()).stderr(Stdio::piped());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows::Win32::System::Threading::CREATE_NO_WINDOW;
        command.creation_flags(CREATE_NO_WINDOW.0);
    }
    #[cfg(target_os = "linux")]
    end_with_parent(&mut command);
    let child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            tracing::debug!(
                %error,
                program = %program.display(),
                "could not start FFmpeg to read file facts"
            );
            return None;
        }
    };
    let pid = child.id();
    stop.child_started(pid);
    let mut guard = ChildGuard {
        child,
        _open: open,
        stop: stop.clone(),
        pid,
    };
    let pipe = if capture_stdout {
        guard.child.stdout.take().map(Pipe::Stdout)
    } else {
        guard.child.stderr.take().map(Pipe::Stderr)
    };
    let Some(pipe) = pipe else {
        tracing::warn!(
            program = %program.display(),
            "FFmpeg started without its answer pipe"
        );
        return None;
    };
    let reader = match std::thread::Builder::new()
        .name("ffmpeg-facts-pipe".to_owned())
        .spawn(move || return pipe.read_all())
    {
        Ok(reader) => reader,
        Err(error) => {
            tracing::warn!(%error, "no thread could read the FFmpeg facts answer");
            return None;
        }
    };
    let status = wait_for(&mut guard.child, stop);
    drop(guard);
    let bytes = reader.join().unwrap_or_default();
    return match status {
        Some(status) if status.success() => Some(bytes),
        _ => None,
    };
}

/// Waits for the child or the stop,
/// handling a child that never ends.
fn wait_for(
    child: &mut Child,
    stop: &FactsStop,
) -> Option<ExitStatus> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if stop.is_cancelled() {
                    return None;
                }
                return Some(status);
            }
            Ok(None) => {}
            Err(error) => {
                tracing::debug!(%error, "could not ask whether FFmpeg ended");
                return None;
            }
        }
        if stop.is_cancelled() {
            return None;
        }
        std::thread::sleep(WAIT_STEP);
    }
}

/// Asks the kernel to end the child when this process dies,
/// also by `SIGKILL`.
#[cfg(target_os = "linux")]
fn end_with_parent(command: &mut Command) {
    /// Import the `pre_exec` hook that runs in the forked child.
    use std::os::unix::process::CommandExt;
    let parent = std::process::id() as libc::pid_t;
    // SAFETY: the hook calls only async-signal-safe `prctl` and `getppid`.
    unsafe {
        command.pre_exec(move || {
            let set = libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0);
            if set != 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::getppid() != parent {
                return Err(std::io::Error::from_raw_os_error(libc::ESRCH));
            }
            return Ok(());
        });
    }
}
