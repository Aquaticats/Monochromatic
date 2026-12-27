//! Reads facts through the installed ffprobe,
//! and ends ffprobe with the player on Linux.

/// Import how ffprobe's JSON becomes the package's facts.
use monochromatic_audio_file_facts::{
    AudioFileFacts,
    facts_from_ffprobe_json,
};
/// Import the path types of the program and input.
use std::path::Path;
/// Import the child process types and standard streams.
use std::process::{
    Command,
    Stdio,
};

/// Reads the facts of one file through the installed ffprobe.
pub(crate) fn read_facts(
    path: &Path,
    extension: Option<&str>,
) -> Option<AudioFileFacts> {
    let Some(program) = crate::decode::installed_ffprobe() else {
        return None;
    };
    return read_facts_with_program(&program, path, extension);
}

/// Reads the facts of one file through the named ffprobe program.
pub(crate) fn read_facts_with_program(
    program: &Path,
    path: &Path,
    extension: Option<&str>,
) -> Option<AudioFileFacts> {
    let absolute = std::path::absolute(path).ok()?;
    // Counted until ffprobe ends and its answer is read.
    let _open = crate::files_on_the_drive::OpenOnTheDrive::unless_the_drive_leaves().ok()?;
    let mut command = Command::new(program);
    command
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
            "-i",
        ])
        .arg(&absolute)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        /// Windows command extension for process creation flags.
        use std::os::windows::process::CommandExt;
        /// Creation flag suppressing the console window.
        use windows::Win32::System::Threading::CREATE_NO_WINDOW;
        command.creation_flags(CREATE_NO_WINDOW.0);
    }
    #[cfg(target_os = "linux")]
    end_with_parent(&mut command);
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => {
            tracing::debug!(
                %error,
                program = %program.display(),
                "could not start ffprobe to read file facts"
            );
            return None;
        }
    };
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    return facts_from_ffprobe_json(&text, extension);
}

/// Asks the kernel to end ffprobe when this process dies,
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
