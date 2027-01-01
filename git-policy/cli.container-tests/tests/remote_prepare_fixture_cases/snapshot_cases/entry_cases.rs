//! Snapshot entry and tar-word cases.

use super::*;

#[test]
fn snapshot_entry_cases_match_the_committed_fixture() {
    let fixture: Value = load_fixture("snapshot.json");
    let constants: &Value = &fixture["constants"];
    assert_eq!(field(constants, "SNAPSHOT_ARCHIVE"), SNAPSHOT_ARCHIVE);
    assert_eq!(field(constants, "sidecarCrate"), SIDECAR_CRATE);
    assert_eq!(
        field(constants, "GATE_SNAPSHOT_ARCHIVE"),
        GATE_SNAPSHOT_ARCHIVE
    );
    for case in fixture["repositoryRootEntriesCases"]
        .as_array()
        .expect("root cases")
    {
        let variant: &str = field(&case["input"], "files");
        let scratch = case_dir("root-entries-");
        let root: PathBuf = scratch.path().to_path_buf();
        if variant == "both" || variant == "current" {
            fs::write(
                root.join("monochromatic-git-policy-cli.config.jsonc"),
                "{}\n",
            )
            .expect("current file");
        }
        if variant == "both" || variant == "earlier" {
            fs::write(root.join("cli-git.config.jsonc"), "{}\n").expect("earlier file");
        }
        let actual: Vec<SnapshotEntry> =
            repository_root_entries(root.as_path()).expect("root entries");
        let root_text: String = path_text(root.as_path());
        assert_eq!(
            entries_value(actual.as_slice(), Some((root_text.as_str(), "<case>"))),
            case["expected"],
            "{variant}"
        );
    }
    assert_eq!(
        entries_value(
            sidecar_entries_of(Path::new("/work"))
                .expect("sidecar entries")
                .as_slice(),
            None
        ),
        fixture["sidecarEntries"]
    );
    let sidecar_entries: Vec<SnapshotEntry> =
        sidecar_entries_of(Path::new("/work")).expect("sidecar entries");
    assert_eq!(
        snapshot_entry_names(Path::new("/work"), sidecar_entries.as_slice())
            .expect("sidecar names"),
        string_list(&fixture["sidecarEntryNames"])
    );
    for case in fixture["snapshotEntryNamesCases"]
        .as_array()
        .expect("name cases")
    {
        let input: &Value = &case["input"];
        let root: &str = field(input, "root");
        let entries: Vec<SnapshotEntry> = entries_from_value(&input["entries"]);
        let actual: Value = match snapshot_entry_names(Path::new(root), entries.as_slice()) {
            Ok(names) => object_value(vec![
                ("kind", Value::String(String::from("ok"))),
                ("value", string_array(names.as_slice())),
            ]),
            Err(error) => object_value(vec![
                ("kind", Value::String(String::from("error"))),
                ("name", Value::String(String::from(error.name()))),
                ("message", Value::String(String::from(error.message()))),
            ]),
        };
        assert_eq!(actual, case["expected"], "{}", field(case, "name"));
    }
    let tar_words: Vec<String> =
        snapshot_tar_words_of("/logs/subject.tar.gz", "/logs/snapshot-files.txt", "/work");
    assert_eq!(tar_words, string_list(&fixture["snapshotTarWords"]));
    let gate_tar_words: Vec<String> = snapshot_tar_words_of(
        "/logs/gate-subject.tar.gz",
        "/logs/gate-snapshot-files.txt",
        "/work",
    );
    assert_eq!(
        gate_tar_words,
        string_list(&fixture["gateSnapshotTarWords"])
    );
    let root: PathBuf = repository_root();
    // Today's list is the manifests' crates, the root files and the sidecar, in that order.
    let mut expected_today: Vec<SnapshotEntry> =
        wrapper_snapshot_entries(root.join("package").as_path(), root.as_path());
    expected_today.extend(repository_root_entries(root.as_path()).expect("root entries"));
    expected_today.extend(sidecar_entries_of(root.as_path()).expect("sidecar entries"));
    assert_eq!(
        rented_snapshot_entries(root.as_path()).expect("rented entries"),
        expected_today
    );
    // The record holds the crates kept by hand when it was made, so they are handed in.
    let entries: Vec<SnapshotEntry> = recorded_rented_entries(root.as_path());
    let root_text: String = path_text(root.as_path());
    assert_eq!(
        entries_value(entries.as_slice(), Some((root_text.as_str(), "<repo>"))),
        fixture["rentedSnapshotEntries"]
    );
    assert_eq!(
        snapshot_entry_names(root.as_path(), entries.as_slice()).expect("rented names"),
        string_list(&fixture["rentedSnapshotEntryNames"])
    );
}
