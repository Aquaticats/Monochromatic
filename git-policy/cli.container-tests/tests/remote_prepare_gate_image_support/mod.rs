//! Scripted command runner and disposable repository tree for gate image tests.

use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use git_policy_cli_container_tests::remote_prepare_gate_command::{
    GateCommandOutcome,
    GateCommandRequest,
    GateCommandRunner,
};
use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use tempfile::TempDir;

/// One recorded gate command request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedRequest {
    /// Program name.
    pub program: String,
    /// Argument array.
    pub args: Vec<String>,
    /// Deadline in milliseconds.
    pub deadline_milliseconds: u64,
    /// Child environment additions.
    pub environment_additions: Vec<(String, String)>,
}

/// A runner returning scripted outcomes and recording every request.
pub struct ScriptedRunner {
    /// Outcomes returned in order.
    outcomes: VecDeque<GateCommandOutcome>,
    /// Requests received in order.
    pub requests: Vec<RecordedRequest>,
}

impl ScriptedRunner {
    /// Build a runner from outcomes.
    pub fn new(outcomes: Vec<GateCommandOutcome>) -> Self {
        return Self {
            outcomes: VecDeque::from(outcomes),
            requests: Vec::new(),
        };
    }

    /// Build a runner from status/stdout/stderr triples.
    pub fn from_triples(triples: Vec<(i32, &str, &str)>) -> Self {
        let mut outcomes: Vec<GateCommandOutcome> = Vec::new();
        for (status, stdout, stderr) in triples {
            outcomes.push(outcome(status, stdout, stderr));
        }
        return Self::new(outcomes);
    }
}

impl GateCommandRunner for ScriptedRunner {
    fn run_gate(
        &mut self,
        request: &GateCommandRequest<'_>,
    ) -> GateCommandOutcome {
        self.requests.push(RecordedRequest {
            program: request.program.to_owned(),
            args: request.args.to_vec(),
            deadline_milliseconds: request.deadline_milliseconds,
            environment_additions: request.environment_additions.to_vec(),
        });
        return self
            .outcomes
            .pop_front()
            .expect("a scripted command outcome exists for every request");
    }
}

/// Build one successful command outcome.
pub fn outcome(
    status: i32,
    stdout: &str,
    stderr: &str,
) -> GateCommandOutcome {
    return GateCommandOutcome {
        status,
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
        timed_out: false,
        problem: None,
    };
}

/// Create a disposable repository root with every wrapper snapshot entry.
pub fn make_repository_root(root: &Path) {
    fs::create_dir_all(root.join("doc/planning")).expect("planning folder");
    fs::write(root.join("clippy.toml"), "doc = false\n").expect("clippy.toml");
    fs::write(
        root.join("monochromatic-git-policy-cli.config.jsonc"),
        "{}\n",
    )
    .expect("settings");
    fs::write(
        root.join("doc/planning/cli-git-source-layout-groups.json"),
        "{}\n",
    )
    .expect("planning data");
    fs::write(
        root.join("browserslist-data.lock.json"),
        "{\"lock\":true}\n",
    )
    .expect("browserslist lock");
    fs::create_dir_all(root.join("package/git-policy/cli/native-test-base")).expect("base folder");
    fs::write(
        root.join("package/git-policy/cli/native-test-base/browserslist-data-download.py"),
        "print('download')\n",
    )
    .expect("download program");
    fs::write(
        root.join("package/git-policy/cli/native-test-base.Containerfile"),
        "FROM ${CACHYOS_IMAGE}\n",
    )
    .expect("base containerfile");
    fs::write(
        root.join("chromapm.lock.json"),
        "{\"tools\":{\"rust\":{\"version\":\"nightly-2026-11-30\"}}}\n",
    )
    .expect("lock");
    for crate_entries in CRATE_ENTRIES {
        let crate_dir: PathBuf = root.join("package").join(crate_entries.crate_folder);
        fs::create_dir_all(crate_dir.as_path()).expect("crate directory");
        for name in crate_entries.names {
            let path: PathBuf = crate_dir.join(name);
            if *name == "Cargo.toml" {
                fs::write(path.as_path(), manifest_of(crate_entries.crate_folder))
                    .expect("manifest");
            } else if *name == "Cargo.lock" {
                fs::write(path.as_path(), "version = 3\n").expect("lockfile");
            } else {
                fs::create_dir_all(path.as_path()).expect("entry folder");
            }
        }
    }
}

/// The manifest of one crate of the made-up repository.
/// The wrapper's names every recorded crate as a path dependency,
/// which is what the gate reads its crates from.
fn manifest_of(crate_folder: &str) -> String {
    let mut manifest: String = String::from("[package]\nname = \"fixture\"\n");
    if crate_folder == "git-policy/cli" {
        manifest.push_str("[dependencies]\n");
        for (index, row) in CRATE_ENTRIES.iter().enumerate().skip(1) {
            manifest.push_str(&format!(
                "crate-{index} = {{ path = \"../../{}\" }}\n",
                row.crate_folder
            ));
        }
    }
    return manifest;
}

/// Build scripted metadata,
/// vendor and podman outcomes for one full context write.
pub fn context_write_outcomes(
    context: &Path,
    crates: &[String],
    build_status: i32,
) -> Vec<GateCommandOutcome> {
    let metadata: GateCommandOutcome = outcome(0, "{\"packages\":[{\"targets\":[]}]}\n", "");
    let mut outcomes: Vec<GateCommandOutcome> = Vec::new();
    for _crate in crates {
        outcomes.push(metadata.clone());
    }
    let vendor_path: PathBuf = context.join("image-root/vendor");
    let vendor_json: String = serde_json::to_string(&vendor_path.to_string_lossy().into_owned())
        .expect("vendor path JSON");
    let vendor_stdout: String = format!("[source.vendored-sources]\ndirectory = {vendor_json}\n");
    outcomes.push(outcome(0, vendor_stdout.as_str(), ""));
    outcomes.push(outcome(build_status, "", ""));
    return outcomes;
}

/// Make a disposable folder under the package target directory.
pub fn temp_dir(prefix: &str) -> TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/remote-prepare-gate-image-tests");
    fs::create_dir_all(base.as_path()).expect("base folder");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base)
        .expect("disposable folder");
}
