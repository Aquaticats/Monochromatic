//! What:
//!  A disposable live process and a claim planted for its identity.
//! Why:
//!  Ownership tests need a live holder different from the test process without a Node helper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await using holder = await runClaimHolder({ claimModule, directory, prefix });
//! ```

use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_process_identity::{
    PidNamespace,
    read_pid_namespace,
    read_process_birth,
};
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_record::{
    ClaimPathInput,
    ClaimRecord,
    claim_path,
    encode_claim_record,
};
use std::fs;
use std::path::Path;
use std::process::{
    Child,
    Command,
    Stdio,
};

/// One sleeping child process used as a live claim owner.
pub struct LiveProcess {
    child: Option<Child>,
    /// The child's process id.
    pub pid: u64,
}

impl LiveProcess {
    /// Starts a sleeping child process.
    pub fn start() -> Self {
        let child = Command::new("sleep")
            .arg("60")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("live holder process starts");
        let pid: u64 = u64::from(child.id());
        return Self {
            child: Some(child),
            pid,
        };
    }

    /// Kills and reaps the child.
    pub fn kill(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        let _killed = child.kill();
        let _waited = child.wait();
    }
}

impl Drop for LiveProcess {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Writes a claim record naming a live process from `/proc`.
pub fn plant_live_claim(
    directory: &Path,
    prefix: &str,
    generation: u64,
    pid: u64,
) {
    let proc_root: &Path = Path::new("/proc");
    let boot_id: &Path = Path::new("/proc/sys/kernel/random/boot_id");
    let birth: String =
        match read_process_birth(pid, proc_root, boot_id).expect("process birth readable") {
            Some(found) => found,
            None => panic!("process {pid} has a birth"),
        };
    let namespace: Option<String> = match read_pid_namespace(pid, proc_root) {
        PidNamespace::Named {
            namespace,
        } => Some(namespace),
        PidNamespace::Unknown => None,
    };
    let record: ClaimRecord = ClaimRecord::Owned {
        pid,
        birth,
        namespace,
    };
    let path: String = claim_path(&ClaimPathInput {
        directory: directory.to_str().expect("UTF-8 root"),
        prefix,
        generation,
    });
    fs::write(path.as_str(), encode_claim_record(&record)).expect("live claim written");
}
