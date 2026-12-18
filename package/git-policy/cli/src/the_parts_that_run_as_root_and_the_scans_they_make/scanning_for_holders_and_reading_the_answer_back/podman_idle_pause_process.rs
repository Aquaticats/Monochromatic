//! What:
//!  Whether one task is the idle process a rootless Podman leaves running:
//!  the process whose environment carries Podman's own `_PODMAN_PAUSE=1` marker.
//! Why:
//!  Rootless Podman keeps one process,
//!  `catatonit -P`,
//!  that holds its user and mount namespaces from the first Podman command on,
//!  and it marks that process with `_PODMAN_PAUSE=1` in an environment it clears first
//!  (`containers/podman` `pkg/rootless/rootless_linux.c`,
//!  `create_pause_process` and `is_pause_process`).
//!  Podman itself checks the same marker in `/proc/<pid>/environ` to recognise its own pause process,
//!  so a refusal that names the process as Podman's rests on the marker Podman wrote rather than on a command name or a guess.
//!  The kernel bounds one process's arguments and environment together at 6 MiB
//!  (`fs/exec.c`,
//!  `bprm_stack_limits`),
//!  so the read asks the shared plain-file reader for at most that many bytes,
//!  which refuses a named pipe or another file in place of the environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pause = isPodmanIdlePauseProcess('/proc/1234');   // readdir(environ).includes('_PODMAN_PAUSE=1')
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
use std::path::Path;

/// What:
///  Whether one byte of the environment is the terminator between entries.
/// Why:
///  Each entry ends at a zero byte,
///  so splitting on it gives one entry per variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (byte) => byte === 0
/// ```
fn is_entry_end(byte: &u8) -> bool {
    return *byte == 0;
}

/// The environment entry Podman writes into the process it clears the environment of before it execs its pause child.
pub(crate) const PODMAN_PAUSE_MARKER: &[u8] = b"_PODMAN_PAUSE=1";

/// The largest number of bytes one process's arguments and environment may take together,
/// `_STK_LIM / 4 x 3` of Linux `fs/exec.c`,
/// `bprm_stack_limits`.
const KERNEL_ARGUMENT_SPACE_CEILING_BYTES: u64 = 6 * 1024 * 1024;

/// What:
///  Whether one task folder is Podman's idle pause process,
///  read from the marker in its environment.
/// Why:
///  A marker this code could not read answers false,
///  so a task whose environment is unknown keeps the holder treatment it had before,
///  and the removal never claims a process is Podman's without having read Podman's own marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pause = isPodmanIdlePauseProcess(task);   // false when environ cannot be read
/// ```
pub(crate) fn a_podman_idle_pause_process(task: &Path) -> bool {
    let Ok(bytes) = read_plain_file(
        task.join("environ").as_path(),
        KERNEL_ARGUMENT_SPACE_CEILING_BYTES,
    ) else {
        return false;
    };
    for entry in bytes.split(is_entry_end) {
        if entry == PODMAN_PAUSE_MARKER {
            return true;
        }
    }
    return false;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "podman_idle_pause_process_tests.rs"]
mod tests;
