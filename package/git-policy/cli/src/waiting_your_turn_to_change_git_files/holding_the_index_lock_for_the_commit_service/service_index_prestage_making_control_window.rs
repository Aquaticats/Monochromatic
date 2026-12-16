//! What:
//!  The one instant of a marker made ahead that a control may take hold of:
//!  the moment a making job holds the step the service's last sweep also takes,
//!  and has not made its file yet.
//! Why:
//!  A control of the end of a stopped service needs a sweep that does not answer,
//!  and the sweep's one wait on another thread is this step:
//!  `make_and_record` holds it from its read of whether the marker is still wanted through the file's creation,
//!  its write and its record.
//!  A probe that holds a real file system there is forbidden
//!  (`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
//!  the FUSE incident),
//!  so a control holds the step itself and the sweep waits for it exactly as it waits for a disk.
//!  The call that makes the step wait stands in the release executable and the read of the variable does not:
//!  `waits_logs_names_and_checksums_used_everywhere/the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs` answers nothing for it in a build without the `test-only-switches` feature
//!  (`doc/decision/cli-git-test-only-switches-compiled-out-of-release.md`),
//!  as `service_warm_request_control_window.rs` and `service_fault.rs` read their own,
//!  so a release build holds no read of the variable at all and a making takes that nothing and goes on at once.
//!  Only a build made for a control can park a making.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const step = creatingAndRecording.lock(); theMakingWaitsWhereAControlSays(); // held until the control releases it
//! ```

use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// Environment variable naming where a control holds a making:
/// the making leaves `<path>.held` there and makes no file until `<path>.release` is there,
/// or at `CONTROL_PARK_CEILING`.
/// Why:
///   A file is the control's own hand:
/// it says when the step is held,
/// so the control sends its stop in the instant it knows the sweep will wait,
/// and nothing is decided by a sleep.
pub const PARK_VARIABLE: &str = "CLI_GIT_TEST_ONLY_PRESTAGE_MAKING_PARK";

/// The longest a control's park holds a making.
/// Why:
///   A control that ended without releasing its making must leave no job of the blocking pool parked for good;
/// a minute is longer than any control of the end of a service takes,
/// and a control that needs longer leaves a `.release` file and the making goes on.
const CONTROL_PARK_CEILING: Duration = Duration::from_secs(60);

/// The pause between two looks for the release,
/// so a parked making costs no processor time.
const RELEASE_POLL: Duration = Duration::from_millis(2);

/// The file a control leaves or waits for,
/// beside the path it named.
fn marker(
    where_the_control_holds_it: &Path,
    what: &str,
) -> PathBuf {
    let mut path: PathBuf = where_the_control_holds_it.to_path_buf();
    let name: String = format!(
        "{}.{what}",
        where_the_control_holds_it
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
    );
    path.set_file_name(name);
    return path;
}

/// What:
///  Holds the step a making takes,
///  when a control named where to hold it,
///  until the control leaves its release file or `CONTROL_PARK_CEILING` passes.
/// Why:
///   The hold is the control's,
///  and the making is the same before and after it:
/// a control that holds the step proves what the service's last sweep does while another thread holds the step,
///  and a making that carries no variable pays one environment read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theMakingWaitsWhereAControlSays(); // the held file, then the release file, then on
/// ```
pub(crate) fn the_making_waits_where_a_control_says() {
    // Where a control holds the making, which a release build never reads.
    let Some(named) = crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::value(PARK_VARIABLE) else {
        return;
    };
    let where_the_control_holds_it: PathBuf = PathBuf::from(named);
    let held: PathBuf = marker(where_the_control_holds_it.as_path(), "held");
    if let Err(error) = std::fs::write(held.as_path(), b"") {
        warn(
            format!(
                "cannot leave the control's held file {}: {error}",
                held.display()
            )
            .as_str(),
        );
        return;
    }
    let release: PathBuf = marker(where_the_control_holds_it.as_path(), "release");
    let until: Instant = Instant::now() + CONTROL_PARK_CEILING;
    while !release.exists() && Instant::now() < until {
        std::thread::sleep(RELEASE_POLL);
    }
}
