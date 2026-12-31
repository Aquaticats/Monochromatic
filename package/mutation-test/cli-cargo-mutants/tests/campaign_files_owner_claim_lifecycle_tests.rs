//! What:
//!  Direct controls for owner-claim lifecycle terms not visible in the inert corpus.
//! Why:
//!  Child-process holders,
//!  release generations and foreign or earlier-boot claims use host process state the corpus cannot freeze.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // it('takes over the claim of a run that was killed', async () => { ... });
//! ```

use monochromatic_empty_home as _;

/// Import the owner claim API.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_owner_claim::{
    ClaimOutcome,
    OwnerClaim,
    take_claim,
};
/// Import process birth and boot id readers.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_process_identity::{
    DEFAULT_BOOT_ID_PATH,
    DEFAULT_PROC_ROOT,
    current_process_identity,
    read_boot_id,
    read_process_birth,
};
/// Import the claim record text and generation listing helpers.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_record::{
    ClaimPathInput,
    ClaimRecord,
    ListGenerationsInput,
    claim_path,
    encode_claim_record,
    list_generations,
};
/// Import filesystem setup calls.
use std::fs;
use std::fs::FileTimes;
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
    SystemTime,
};

/// Keeps a disposable directory under Cargo's target temporary tree.
fn disposable_root() -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).join("campaign-owner-claim");
    fs::create_dir_all(&base).expect("owner claim test base exists");
    return tempfile::Builder::new()
        .prefix("case-")
        .tempdir_in(&base)
        .expect("owner claim disposable root");
}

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
            // What: Kill and wait for a still-running child.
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

/// Writes one owned claim record into a disposable claims directory.
fn plant_claim(
    directory: &Path,
    prefix: &str,
    generation: u64,
    pid: u64,
    birth: &str,
    namespace: Option<&str>,
) -> String {
    let directory_text: String = directory.to_string_lossy().into_owned();
    let path: String = claim_path(&ClaimPathInput {
        directory: directory_text.as_str(),
        prefix,
        generation,
    });
    let record = ClaimRecord::Owned {
        pid,
        birth: birth.to_owned(),
        namespace: namespace.map(str::to_owned),
    };
    fs::write(path.as_str(), encode_claim_record(&record)).expect("planted claim is written");
    return path;
}

/// Returns the first unused process id from the kernel's own limit.
fn unused_process_id() -> u64 {
    let text: String = fs::read_to_string("/proc/sys/kernel/pid_max").expect("pid_max is readable");
    return text.trim().parse().expect("pid_max is a number");
}

/// Returns the live owner of a held outcome.
fn busy_owner(
    outcome: ClaimOutcome
) -> monochromatic_mutation_test_cli_cargo_mutants::campaign_files_owner_claim::BusyOwner {
    return match outcome {
        ClaimOutcome::Busy {
            owner,
        } => owner,
        ClaimOutcome::Held {
            claim,
        } => panic!("expected busy but took generation {}", claim.generation()),
    };
}

/// Returns the held claim of a held outcome.
fn held_claim(outcome: ClaimOutcome) -> OwnerClaim {
    return match outcome {
        ClaimOutcome::Held {
            claim,
        } => claim,
        ClaimOutcome::Busy {
            owner,
        } => panic!("expected held but found owner {}", owner.pid),
    };
}

/// Releasing generation one and two never reuses a number and keeps one tombstone.
#[test]
fn owner_claim_release_tombstone_and_next_generations() {
    let root = disposable_root();
    let directory: PathBuf = root.path().join("claims");
    fs::create_dir_all(&directory).expect("claims directory");
    let directory_text: String = directory.to_string_lossy().into_owned();
    let mut first =
        held_claim(take_claim(directory_text.as_str(), "item.owner").expect("first claim"));
    assert_eq!(first.generation(), 1);
    first.release().expect("first release");
    let after_first = list_generations(&ListGenerationsInput {
        directory: directory_text.as_str(),
        prefix: "item.owner",
    })
    .expect("generation listing");
    assert_eq!(after_first, vec![1]);
    let mut second =
        held_claim(take_claim(directory_text.as_str(), "item.owner").expect("second claim"));
    assert_eq!(second.generation(), 2);
    second.release().expect("second first release");
    second.release().expect("second idempotent release");
    let after_second = list_generations(&ListGenerationsInput {
        directory: directory_text.as_str(),
        prefix: "item.owner",
    })
    .expect("generation listing");
    assert_eq!(after_second, vec![2]);
    let mut third =
        held_claim(take_claim(directory_text.as_str(), "item.owner").expect("third claim"));
    assert_eq!(third.generation(), 3);
    third.release().expect("third release");
    let tombstone: String =
        fs::read_to_string(directory.join("item.owner.3")).expect("tombstone card");
    assert_eq!(tombstone, "cargo-mutants owner-claim v1\nreleased\n");
}

/// A native child holds the claim until killed,
/// then the next generation is taken over.
#[test]
fn owner_claim_refuses_live_child_and_takes_over_after_kill() {
    let root = disposable_root();
    let directory: PathBuf = root.path().join("claims");
    fs::create_dir_all(&directory).expect("claims directory");
    let mut child = SleepingChild::start();
    let child_pid: u64 = child.pid();
    let child_birth: String = read_process_birth(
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
    let path: String = plant_claim(
        &directory,
        "item.owner",
        1,
        child_pid,
        child_birth.as_str(),
        own.namespace.as_deref(),
    );
    let directory_text: String = directory.to_string_lossy().into_owned();
    let owner = busy_owner(take_claim(directory_text.as_str(), "item.owner").expect("busy lookup"));
    assert_eq!(owner.pid, child_pid);
    assert_eq!(owner.path, path);
    child.kill_and_wait();
    let mut taken =
        held_claim(take_claim(directory_text.as_str(), "item.owner").expect("take over"));
    assert_eq!(taken.generation(), 2);
    taken.release().expect("release takeover");
    let generations = list_generations(&ListGenerationsInput {
        directory: directory_text.as_str(),
        prefix: "item.owner",
    })
    .expect("generation listing");
    assert_eq!(generations, vec![2]);
}

/// An old foreign claim file is still live because file age ends no claim.
#[test]
fn owner_claim_foreign_old_claim_stays_live_without_age_rule() {
    let root = disposable_root();
    let directory: PathBuf = root.path().join("claims");
    fs::create_dir_all(&directory).expect("claims directory");
    let boot_id: String = read_boot_id(Path::new(DEFAULT_BOOT_ID_PATH)).expect("boot id");
    let birth: String = format!("linux:1@{boot_id}");
    let path: String = plant_claim(
        &directory,
        "item.owner",
        1,
        unused_process_id(),
        birth.as_str(),
        Some("pid:[not-this-namespace]"),
    );
    let old_time = SystemTime::now() - Duration::from_secs(100 * 3_600);
    let file = fs::OpenOptions::new()
        .write(true)
        .open(path.as_str())
        .expect("claim file opens");
    file.set_times(FileTimes::new().set_modified(old_time))
        .expect("old modification time is set");
    let directory_text: String = directory.to_string_lossy().into_owned();
    let owner =
        busy_owner(take_claim(directory_text.as_str(), "item.owner").expect("foreign old claim"));
    assert_eq!(owner.path, path);
    assert_eq!(owner.pid, unused_process_id());
}

/// A foreign claim from an earlier boot is replaced by the next generation.
#[test]
fn owner_claim_foreign_earlier_boot_is_replaced() {
    let root = disposable_root();
    let directory: PathBuf = root.path().join("claims");
    fs::create_dir_all(&directory).expect("claims directory");
    let _planted: String = plant_claim(
        &directory,
        "item.owner",
        1,
        unused_process_id(),
        "linux:1@an-earlier-boot",
        Some("pid:[not-this-namespace]"),
    );
    let directory_text: String = directory.to_string_lossy().into_owned();
    let mut taken =
        held_claim(take_claim(directory_text.as_str(), "item.owner").expect("replacement"));
    assert_eq!(taken.generation(), 2);
    taken.release().expect("release replacement");
}

/// A nameless claim with an unused process id stays live because no visible process disproves it.
#[test]
fn owner_claim_nameless_claim_with_unused_id_stays_live() {
    let root = disposable_root();
    let directory: PathBuf = root.path().join("claims");
    fs::create_dir_all(&directory).expect("claims directory");
    let boot_id: String = read_boot_id(Path::new(DEFAULT_BOOT_ID_PATH)).expect("boot id");
    let birth: String = format!("linux:1@{boot_id}");
    let path: String = plant_claim(
        &directory,
        "item.owner",
        1,
        unused_process_id(),
        birth.as_str(),
        None,
    );
    let directory_text: String = directory.to_string_lossy().into_owned();
    let owner =
        busy_owner(take_claim(directory_text.as_str(), "item.owner").expect("nameless claim"));
    assert_eq!(owner.path, path);
}
