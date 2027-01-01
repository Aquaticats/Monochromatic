//! Snapshot push and disposable Git cases.

use super::*;
use git_policy_cli_container_tests::git_not_a_repository_sentence::normalize_git_not_a_repository_sentence;

#[test]
fn snapshot_push_and_git_cases_match_the_committed_fixture() {
    let fixture: Value = load_fixture("snapshot.json");
    let backend: GuestScriptBackendWords = libvirt_backend();
    let scratch = case_dir("worktree-snapshot-");
    let log_dir: PathBuf = scratch.path().join("logs");
    fs::create_dir_all(log_dir.as_path()).expect("log folder");
    let log_text: String = path_text(log_dir.as_path());
    let chosen: GuestChosen = GuestChosen {
        name: String::from("test-r1"),
        log_dir: log_text.clone(),
    };
    let mut hosts: RecordingHosts = RecordingHosts::new(log_text.as_str());
    let root: PathBuf = repository_root();
    // The record holds the crates kept by hand when it was made, so they are handed in.
    let entries: Vec<SnapshotEntry> = recorded_rented_entries(root.as_path());
    push_the_snapshot_entries_with(
        &chosen,
        root.as_path(),
        &backend,
        &mut hosts,
        entries.as_slice(),
    )
    .expect("worktree snapshot pushes");
    let expected_wt: &Value = &fixture["pushWorktreeSnapshot"]["expected"];
    assert_eq!(hosts.normalized_calls(), expected_wt["calls"]);
    let list_path: PathBuf = log_dir.join("snapshot-files.txt");
    assert_eq!(
        fs::read_to_string(list_path.as_path()).expect("list text"),
        field(expected_wt, "listText")
    );
    assert_eq!(
        fs::metadata(list_path.as_path())
            .expect("list metadata")
            .permissions()
            .mode()
            & 0o777,
        expected_wt["listMode"].as_u64().expect("list mode") as u32
    );
    for log in expected_wt["logs"].as_array().expect("logs") {
        let name: &str = field(log, "name");
        let path: PathBuf = log_dir.join(name);
        assert_eq!(
            fs::metadata(path.as_path())
                .expect("log metadata")
                .permissions()
                .mode()
                & 0o777,
            log["mode"].as_u64().expect("log mode") as u32,
            "{name} mode"
        );
        assert_eq!(
            fs::read_to_string(path.as_path()).expect("log text"),
            field(log, "text"),
            "{name} text"
        );
    }

    let scratch_git = git_scratch_dir("remote-prepare-gate-snapshot-");
    let home: PathBuf = scratch_git.path().join("home");
    let runtime: PathBuf = scratch_git.path().join("runtime");
    fs::create_dir_all(home.as_path()).expect("home");
    fs::create_dir_all(runtime.as_path()).expect("runtime");
    let additions: Vec<(String, String)> = isolated_additions(home.as_path(), runtime.as_path());
    let removals: Vec<String> = vec![String::from("DBUS_SESSION_BUS_ADDRESS")];
    let repo_text: String = make_checkout(scratch_git.path(), home.as_path(), runtime.as_path());
    let mut git_commands: PlainGateCommands =
        PlainGateCommands::with_environment(additions.clone(), removals.clone());
    let names: Vec<String> =
        tracked_names_of_with(&mut git_commands, repo_text.as_str()).expect("tracked names");
    assert_eq!(names, string_list(&fixture["trackedNames"]["names"]));
    let no_checkout: PathBuf = scratch_git.path().join("no-checkout");
    fs::create_dir_all(no_checkout.as_path()).expect("no checkout folder");
    fs::write(no_checkout.join("a-file.txt"), "a file\n").expect("a file");
    let no_checkout_text: String = path_text(no_checkout.as_path());
    let refusal: SnapshotPushError =
        tracked_names_of_with(&mut git_commands, no_checkout_text.as_str())
            .expect_err("no checkout is refused");
    let expected_refusal: &Value = &fixture["trackedNames"]["noCheckout"];
    assert_eq!(refusal.name(), field(expected_refusal, "name"));
    assert_eq!(
        normalize_git_not_a_repository_sentence(refusal.message().as_str()),
        normalize_git_not_a_repository_sentence(field(expected_refusal, "message"))
    );

    let gate_log_dir: PathBuf = scratch_git.path().join("gate-log");
    fs::create_dir_all(gate_log_dir.as_path()).expect("gate log folder");
    let gate_log_text: String = path_text(gate_log_dir.as_path());
    let gate_chosen: GuestChosen = GuestChosen {
        name: String::from("test-r1"),
        log_dir: gate_log_text.clone(),
    };
    let mut gate_hosts: RecordingHosts = RecordingHosts::new(gate_log_text.as_str());
    let mut gate_git: PlainGateCommands = PlainGateCommands::with_environment(additions, removals);
    push_the_gate_snapshot_with(
        &gate_chosen,
        repo_text.as_str(),
        &backend,
        &mut gate_git,
        &mut gate_hosts,
    )
    .expect("gate snapshot pushes");
    let expected_gate: &Value = &fixture["pushGateSnapshot"]["expected"];
    let mut gateway_calls: Value = gate_hosts.normalized_calls();
    if let Some(items) = gateway_calls.as_array_mut() {
        for item in items {
            if let Some(args) = item["args"].as_array_mut() {
                for arg in args {
                    if let Some(text) = arg.as_str() {
                        *arg = Value::String(text.replace(repo_text.as_str(), "<repo>"));
                    }
                }
            }
        }
    }
    assert_eq!(gateway_calls, expected_gate["calls"]);
    let gate_list: PathBuf = gate_log_dir.join("gate-snapshot-files.txt");
    assert_eq!(
        fs::read_to_string(gate_list.as_path()).expect("gate list text"),
        field(expected_gate, "listText")
    );
    assert_eq!(
        fs::metadata(gate_list.as_path())
            .expect("gate list metadata")
            .permissions()
            .mode()
            & 0o777,
        expected_gate["listMode"].as_u64().expect("gate list mode") as u32
    );
    for log in expected_gate["logs"].as_array().expect("gate logs") {
        let name: &str = field(log, "name");
        let path: PathBuf = gate_log_dir.join(name);
        assert_eq!(
            fs::metadata(path.as_path())
                .expect("gate log metadata")
                .permissions()
                .mode()
                & 0o777,
            log["mode"].as_u64().expect("gate log mode") as u32,
            "{name} mode"
        );
        assert_eq!(
            fs::read_to_string(path.as_path()).expect("gate log text"),
            field(log, "text"),
            "{name} text"
        );
    }
}
