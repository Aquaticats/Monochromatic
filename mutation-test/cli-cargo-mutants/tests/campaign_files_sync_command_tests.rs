//! What:
//!  Direct controls for sync command arguments,
//!  option-like paths and the real shared-supervisor deadline.
//! Why:
//!  The inert corpus uses injected runners for failure texts,
//!  so the native command builder and supervisor stop are proved here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // it('passes the option-like directory with spaces, quotes and a newline as one operand after --', ...);
//! ```

use monochromatic_empty_home as _;

/// Import claim publication and readback to prove a flushed target.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_claim_files::{
    ClaimFileLookup,
    publish_new,
    read_claim_record,
};
/// Import the sync builder and bounded supervisor entry point.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_sync::{
    sync_command,
    sync_written_path_with_command,
};
/// Import the minimal claim record.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_record::ClaimRecord;
/// Import filesystem and process setup calls.
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::{
    Duration,
    Instant,
};

/// The direct sync command passes `--data`,
/// `--` and the path as three separate arguments.
#[test]
fn sync_command_arguments_keep_option_like_path_after_end_of_options() {
    let path: &str = "-claims 'one' \"two\"\nnext";
    let command: Command = sync_command(path);
    let program: String = command.get_program().to_string_lossy().into_owned();
    let arguments: Vec<String> = command
        .get_args()
        .map(|argument| return argument.to_string_lossy().into_owned())
        .collect();
    assert_eq!(program, "sync");
    assert_eq!(
        arguments,
        vec![
            String::from("--data"),
            String::from("--"),
            String::from(path),
        ]
    );
}

/// A stalled native command is ended by the shared supervisor at its deadline.
#[test]
fn sync_shared_supervisor_stops_a_stalled_command_at_the_deadline() {
    let mut stalled = Command::new("sleep");
    stalled.arg("5");
    let started: Instant = Instant::now();
    let error = sync_written_path_with_command("/e", &mut stalled, Duration::from_millis(400))
        .expect_err("stalled command reaches the deadline");
    let elapsed: Duration = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(3),
        "stalled sync command outlasted its bound by {elapsed:?}"
    );
    assert_eq!(
        error.to_string(),
        "Cannot sync /e with GNU coreutils sync --data: CargoMutantsToolingError: sync was still running after 400 ms; stopped waiting and requested SIGKILL."
    );
    assert_eq!(error.name(), "CargoMutantsToolingError");
}

/// Publishing into a directory with spaces,
/// quotes and a newline succeeds as one operand.
#[test]
fn publish_new_handles_directory_with_spaces_quotes_and_newline() {
    let base: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join("campaign-sync-argv");
    fs::create_dir_all(&base).expect("sync test base exists");
    let root = tempfile::Builder::new()
        .prefix("case-")
        .tempdir_in(&base)
        .expect("sync disposable root");
    let directory: PathBuf = root.path().join("-claims 'one' \"two\"\nnext");
    fs::create_dir_all(&directory).expect("option-like directory exists");
    let target: PathBuf = directory.join("item.owner.1");
    let directory_text: String = directory.to_string_lossy().into_owned();
    let target_text: String = target.to_string_lossy().into_owned();
    let created = publish_new(
        directory_text.as_str(),
        target_text.as_str(),
        &ClaimRecord::Released,
    )
    .expect("publish into option-like directory");
    assert!(created);
    let lookup = read_claim_record(target_text.as_str()).expect("published claim reads");
    assert_eq!(
        lookup,
        ClaimFileLookup::Record {
            record: ClaimRecord::Released,
        }
    );
}
