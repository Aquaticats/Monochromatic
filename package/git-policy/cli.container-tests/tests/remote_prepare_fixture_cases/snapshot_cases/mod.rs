//! Captured snapshot entry,
//! list file and disposable Git case comparisons.

use super::support::case_dir;
use super::support::field;
use super::support::load_fixture;
use super::support::object_value;
use super::support::repository_root;
use super::support::string_array;
use super::support::string_list;
use git_policy_cli_container_tests::fuzz_options_inputs::SnapshotEntry;
use git_policy_cli_container_tests::guest_script_backend_words::{
    GuestHostnameRule,
    GuestScriptBackendWords,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::remote_prepare_gate_command::PlainGateCommands;
use git_policy_cli_container_tests::remote_prepare_gate_snapshot::{
    GATE_SNAPSHOT_ARCHIVE,
    push_the_gate_snapshot_with,
    tracked_names_of_with,
};
use git_policy_cli_container_tests::remote_prepare_snapshot_entries::{
    SIDECAR_CRATE,
    SNAPSHOT_ARCHIVE,
    rented_snapshot_entries,
    rented_snapshot_entries_after,
    repository_root_entries,
    sidecar_entries_of,
    snapshot_entry_names,
    snapshot_tar_words_of,
};
use git_policy_cli_container_tests::remote_prepare_snapshot_host::{
    SnapshotHostCommands,
    SnapshotPushError,
};
use git_policy_cli_container_tests::fuzz_options_snapshot::{
    CRATE_ENTRIES,
    snapshot_entries_of,
    wrapper_snapshot_entries,
};
use git_policy_cli_container_tests::remote_prepare_worktree_snapshot::push_the_snapshot_entries_with;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

/// The entries a rented machine's snapshot held when the fixtures were recorded:
/// the crates kept by hand then,
/// the repository root files and the sidecar.
pub fn recorded_rented_entries(root: &Path) -> Vec<SnapshotEntry> {
    let wrapper_entries: Vec<SnapshotEntry> =
        snapshot_entries_of(CRATE_ENTRIES, root.join("package").as_path(), root);
    return rented_snapshot_entries_after(root, wrapper_entries).expect("recorded entries");
}

/// Render one path with forward slashes as the captured paths do.
pub fn path_text(path: &Path) -> String {
    return path.to_string_lossy().replace('\\', "/");
}

/// Convert snapshot entries into JSON with one root placeholder applied.
pub fn entries_value(
    entries: &[SnapshotEntry],
    replace: Option<(&str, &str)>,
) -> Value {
    let mut items: Vec<Value> = Vec::new();
    for entry in entries {
        let mut from: String = path_text(entry.from.as_path());
        let mut to: String = path_text(entry.to.as_path());
        if let Some((search, replacement)) = replace {
            from = from.replace(search, replacement);
            to = to.replace(search, replacement);
        }
        items.push(object_value(vec![
            ("from", Value::String(from)),
            ("to", Value::String(to)),
        ]));
    }
    return Value::Array(items);
}

/// Build entries from a fixture entry array.
pub fn entries_from_value(value: &Value) -> Vec<SnapshotEntry> {
    let mut entries: Vec<SnapshotEntry> = Vec::new();
    for item in value.as_array().expect("entry list") {
        entries.push(SnapshotEntry {
            from: PathBuf::from(field(item, "from")),
            to: PathBuf::from(field(item, "to")),
        });
    }
    return entries;
}

/// The libvirt backend words used by the snapshot fixtures.
pub fn libvirt_backend() -> GuestScriptBackendWords {
    return GuestScriptBackendWords {
        mvm_argument_words: vec![String::from("--backend"), String::from("libvirt")],
        root_words: Vec::new(),
        action_words: None,
        guest_shared_folder: String::from("/mnt/shared"),
        push_destination_prefix: String::from("/shared/"),
        makes_the_shared_folder: None,
        hostname_rule: GuestHostnameRule::TheNameItself,
    };
}

/// A recording host runner that creates empty log files like the real one.
pub struct RecordingHosts {
    /// Recorded command calls in order.
    calls: Vec<(String, Vec<String>)>,
    /// Log folder the calls name.
    log_dir: String,
}

impl SnapshotHostCommands for RecordingHosts {
    fn ensure_shared_folder(
        &mut self,
        _chosen: &GuestChosen,
        _backend: &GuestScriptBackendWords,
    ) -> Result<(), GuestScriptRefusal> {
        return Ok(());
    }

    fn host_command(
        &mut self,
        chosen: &GuestChosen,
        command: &str,
        args: &[String],
        log: &str,
        _timeout_milliseconds: Option<u64>,
    ) -> Result<(), GuestScriptRefusal> {
        let path: String = join_posix(&[chosen.log_dir.clone(), log.to_owned()]);
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path.as_str())
            .expect("log file opens");
        use std::io::Write;
        let _ = file.write_all(&[]);
        self.calls.push((command.to_owned(), args.to_vec()));
        return Ok(());
    }
}

impl RecordingHosts {
    /// Build a recorder for one disposable log directory.
    pub fn new(log_dir: &str) -> Self {
        return Self {
            calls: Vec::new(),
            log_dir: log_dir.to_owned(),
        };
    }

    /// Convert and normalize recorded calls with the disposable paths replaced.
    pub fn normalized_calls(&self) -> Value {
        let mut items: Vec<Value> = Vec::new();
        for (program, args) in &self.calls {
            let mut words: Vec<String> = Vec::new();
            for arg in args {
                words.push(
                    arg.replace(self.log_dir.as_str(), "<case>")
                        .replace(path_text(repository_root().as_path()).as_str(), "<repo>"),
                );
            }
            items.push(object_value(vec![
                ("program", Value::String(program.clone())),
                ("args", string_array(words.as_slice())),
            ]));
        }
        return Value::Array(items);
    }
}

/// Make a disposable Git fixture folder outside every repository worktree.
pub fn git_scratch_dir(prefix: &str) -> tempfile::TempDir {
    let home: PathBuf = std::env::var_os("HOME")
        .map(PathBuf::from)
        .expect("HOME is set");
    let parent: PathBuf = home.join("temp/agent");
    fs::create_dir_all(parent.as_path()).expect("agent scratch folder");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(parent)
        .expect("disposable Git folder");
}

/// Apply the isolated Git environment to one child command.
pub fn isolate_git(
    command: &mut Command,
    home: &Path,
    runtime: &Path,
) {
    command.env("HOME", home);
    command.env("XDG_RUNTIME_DIR", runtime);
    command.env(
        "GIT_CONFIG_GLOBAL",
        git_policy_cli_container_tests::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG,
    );
    command.env("GIT_CONFIG_NOSYSTEM", "1");
    command.env("PATH", "/usr/bin:/bin");
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
}

/// Build the child-only environment additions for isolated Git queries.
pub fn isolated_additions(
    home: &Path,
    runtime: &Path,
) -> Vec<(String, String)> {
    return vec![
        (String::from("HOME"), path_text(home)),
        (String::from("XDG_RUNTIME_DIR"), path_text(runtime)),
        (String::from("GIT_CONFIG_GLOBAL"), String::from(git_policy_cli_container_tests::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG)),
        (String::from("GIT_CONFIG_NOSYSTEM"), String::from("1")),
        (String::from("PATH"), String::from("/usr/bin:/bin")),
    ];
}

/// Run one Git command with isolated state.
pub fn run_git(
    repo: &Path,
    args: &[&str],
    home: &Path,
    runtime: &Path,
) {
    let mut command: Command = Command::new("git");
    command.args(args);
    command.current_dir(repo);
    isolate_git(&mut command, home, runtime);
    let status = command.status().expect("git starts");
    assert!(status.success(), "git {args:?} succeeds");
}

/// Create the disposable checkout both tracked-path cases use.
pub fn make_checkout(
    case_root: &Path,
    home: &Path,
    runtime: &Path,
) -> String {
    let repo: PathBuf = case_root.join("repo");
    fs::create_dir_all(repo.as_path()).expect("repo folder");
    run_git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main", "."],
        home,
        runtime,
    );
    fs::write(repo.join("tracked.txt"), "tracked\n").expect("tracked file");
    fs::write(repo.join("untracked.txt"), "untracked\n").expect("untracked file");
    run_git(repo.as_path(), &["add", "tracked.txt"], home, runtime);
    return path_text(repo.as_path());
}

pub mod entry_cases;
pub mod push_cases;
