//! What:
//!  Direct controls for campaign-lock terms that need a live native child process.
//! Why:
//!  The committed corpus freezes inert files;
//!  a real child holder and its killed takeover are checked here against the host process table.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // it('refuses at once and never waits when another process holds the claim', async () => { ... });
//! ```

use monochromatic_empty_home as _;

/// Import the campaign lock entry point and claim prefix.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_lock::{
    CAMPAIGN_CLAIM_PREFIX,
    acquire_campaign_lock,
};
/// Import process birth and identity readers.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_process_identity::{
    DEFAULT_BOOT_ID_PATH,
    DEFAULT_PROC_ROOT,
    current_process_identity,
    read_process_birth,
};
/// Import claim record text and path helpers.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_record::{
    ClaimPathInput,
    ClaimRecord,
    claim_path,
    encode_claim_record,
};
/// Import filesystem and process setup calls.
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
};
use std::time::{
    Duration,
    Instant,
};

/// A sleeping native child killed and reaped when its control leaves scope.
struct SleepingChild {
    /// The running child process.
    child: Child,
}

impl SleepingChild {
    /// Starts a native sleep process used only as a live process identity.
    fn start() -> Self {
        let child = Command::new("sleep")
            .arg("30")
            .spawn()
            .expect("sleep child starts");
        return Self {
            child,
        };
    }

    /// Returns the child's process id as a number.
    fn pid(&self) -> u64 {
        return u64::from(self.child.id());
    }

    /// Kills and waits for the child so its claim can be taken over.
    fn kill_and_wait(&mut self) {
        let _ignored: std::io::Result<()> = self.child.kill();
        let _status: std::io::Result<std::process::ExitStatus> = self.child.wait();
    }
}

impl Drop for SleepingChild {
    /// What:
    ///  Kills the child if the test failed before its explicit cleanup.
    /// Why:
    ///  A failed control must not leave a sleeping process behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await using child = await runChild(...);
    /// ```
    fn drop(&mut self) {
        if let Ok(None) = self.child.try_wait() {
            // What: Kill and wait for the still-running child.
            // Why:  The test owns this process and must reap it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // child.kill('SIGKILL'); await once(child, 'close');
            // ```
            self.kill_and_wait();
        }
    }
}

/// Makes one disposable evidence directory under Cargo's target temporary tree.
fn disposable_root() -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join("campaign-lock-tests");
    fs::create_dir_all(&base).expect("lock test base exists");
    return tempfile::Builder::new()
        .prefix("case-")
        .tempdir_in(&base)
        .expect("lock disposable root");
}

/// Plants a live child-owned campaign claim generation one.
fn plant_child_claim(
    evidence: &Path,
    child: &SleepingChild,
) -> String {
    let child_pid: u64 = child.pid();
    let birth: String = read_process_birth(
        child_pid,
        Path::new(DEFAULT_PROC_ROOT),
        Path::new(DEFAULT_BOOT_ID_PATH),
    )
    .expect("child birth read")
    .expect("child birth exists");
    let own = current_process_identity(
        u64::from(std::process::id()),
        Path::new(DEFAULT_PROC_ROOT),
        Path::new(DEFAULT_BOOT_ID_PATH),
    )
    .expect("own identity read");
    let directory_text: String = evidence.to_string_lossy().into_owned();
    let path: String = claim_path(&ClaimPathInput {
        directory: directory_text.as_str(),
        prefix: CAMPAIGN_CLAIM_PREFIX,
        generation: 1,
    });
    let record = ClaimRecord::Owned {
        pid: child_pid,
        birth,
        namespace: own.namespace,
    };
    fs::write(path.as_str(), encode_claim_record(&record)).expect("planted campaign claim");
    return path;
}

/// A live native child claim refuses acquisition at once and is named in the message.
#[test]
fn campaign_lock_refuses_live_native_child_claim_without_waiting() {
    let root = disposable_root();
    let evidence: PathBuf = root.path().join("evidence");
    fs::create_dir_all(&evidence).expect("evidence directory");
    let mut child = SleepingChild::start();
    let claim_file: String = plant_child_claim(&evidence, &child);
    let evidence_text: String = evidence.to_string_lossy().into_owned();
    let started: Instant = Instant::now();
    let error = acquire_campaign_lock(evidence_text.as_str())
        .expect_err("another process holds the campaign claim");
    let elapsed: Duration = started.elapsed();
    assert!(elapsed < Duration::from_secs(5));
    let message: String = error.to_string();
    assert!(
        message.contains("Another run of this campaign is alive"),
        "{message}"
    );
    assert!(
        message.contains(format!("process {}", child.pid()).as_str()),
        "{message}"
    );
    assert!(message.contains(claim_file.as_str()), "{message}");
    child.kill_and_wait();
}

/// A killed child's claim is replaced by generation two and older files are removed.
#[test]
fn campaign_lock_takes_over_killed_child_claim_as_next_generation() {
    let root = disposable_root();
    let evidence: PathBuf = root.path().join("evidence");
    fs::create_dir_all(&evidence).expect("evidence directory");
    let mut child = SleepingChild::start();
    let _claim_file: String = plant_child_claim(&evidence, &child);
    let evidence_text: String = evidence.to_string_lossy().into_owned();
    let refused = acquire_campaign_lock(evidence_text.as_str());
    assert!(refused.is_err(), "live child claim must refuse the lock");
    child.kill_and_wait();
    let mut taken = acquire_campaign_lock(evidence_text.as_str()).expect("take over killed claim");
    taken.release().expect("release taken claim");
    let entries = fs::read_dir(&evidence)
        .expect("evidence directory read")
        .map(|entry| {
            return entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
        .collect::<Vec<String>>();
    assert_eq!(entries, vec![String::from("campaign.owner.2")]);
    let content: String =
        fs::read_to_string(evidence.join("campaign.owner.2")).expect("tombstone read");
    assert_eq!(content, "cargo-mutants owner-claim v1\nreleased\n");
}

/// A missing evidence directory is refused as not a directory,
/// not as a second run.
#[test]
fn campaign_lock_refuses_missing_directory_as_not_a_directory() {
    let root = disposable_root();
    let missing: PathBuf = root.path().join("missing");
    let missing_text: String = missing.to_string_lossy().into_owned();
    let error =
        acquire_campaign_lock(missing_text.as_str()).expect_err("missing directory refuses");
    let message: String = error.to_string();
    assert!(message.contains("is not a directory"), "{message}");
    assert!(!message.contains("Another run"), "{message}");
}
