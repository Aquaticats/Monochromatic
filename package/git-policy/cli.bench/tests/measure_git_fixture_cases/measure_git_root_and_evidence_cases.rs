//! What:
//!  Replays the scratch root layout and evidence fixtures against the Rust modules.
//! Why:
//!  directory modes,
//!  links,
//!  ordered timing records and service landings pin the captured behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of rootFixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Shared fixture reading and placeholders.
use crate::measure_git_support::{
    JsonValue,
    case_id,
    cases_with_operation,
    expected_value,
    field,
    fixture_directory,
    from_json,
    load_fixture,
    normalize_text,
    string_value,
};
/// The evidence reader under replay.
use git_policy_cli_bench::measure_git_evidence::{
    Evidence,
    collect_evidence,
    parse_records,
};
/// The root builder under replay.
use git_policy_cli_bench::measure_git_root::make_root;
/// Ordered collections for compared names and links.
use std::collections::BTreeMap;
/// File-system error kinds used by metadata checks.
use std::os::unix::fs::PermissionsExt;

/// The committed root document.
const ROOT_FIXTURE: &str = include_str!("../../fixtures/service-measurement/root.json");
/// The committed evidence document.
const EVIDENCE_FIXTURE: &str = include_str!("../../fixtures/service-measurement/evidence.json");

/// The scratch root layout,
/// binary mode and links match the captured structure.
#[test]
fn make_root_matches_captured_layout() {
    let fixture: JsonValue = load_fixture(ROOT_FIXTURE);
    for case in cases_with_operation(&fixture, "makeRoot") {
        // What: Create one disposable parent, wrapper file and two tool files.
        // Why:  the root layout is compared with the captured placeholders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = await makeRoot({ scratchParent, binary: wrapper, tools: [toolA, toolB] });
        // ```
        let temp = fixture_directory("measure-git-root-");
        let scratch_parent = temp.path().join("parent");
        std::fs::create_dir_all(scratch_parent.as_path()).expect("scratch parent exists");
        let wrapper = temp.path().join("wrapper");
        std::fs::write(wrapper.as_path(), "wrapper-bytes\n").expect("wrapper file exists");
        let tool_a = temp.path().join("tool-a").join("git-lfs");
        let tool_b = temp.path().join("tool-b").join("helper");
        std::fs::create_dir_all(temp.path().join("tool-a")).expect("tool-a exists");
        std::fs::create_dir_all(temp.path().join("tool-b")).expect("tool-b exists");
        std::fs::write(tool_a.as_path(), "tool-a\n").expect("tool-a file exists");
        std::fs::write(tool_b.as_path(), "tool-b\n").expect("tool-b file exists");
        let root = make_root(
            scratch_parent.as_path(),
            wrapper.as_path(),
            &[tool_a, tool_b],
        )
        .expect("scratch root is made");
        let expected = expected_value(case);
        let root_text: String = root.to_string_lossy().into_owned();
        let temp_text: String = temp.path().to_string_lossy().into_owned();
        // What: Read the root's top-level directory names in sorted order.
        // Why:  the captured directories are bin, home and tools.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (await readdir(root)).sort()
        // ```
        let mut directories: Vec<String> = Vec::new();
        for directory_entry in std::fs::read_dir(root.as_path()).expect("root lists") {
            // `directory_entry` borrows one root child; names are compared sorted.
            let found_entry = directory_entry.expect("root entry reads");
            directories.push(found_entry.file_name().to_string_lossy().into_owned());
        }
        directories.sort();
        let expected_directories: Vec<String> = from_json(field(expected, "directories"));
        assert_eq!(directories, expected_directories, "{}", case_id(case));
        let binary_path = root.join("bin").join("monochromatic-git-policy-cli");
        let binary_mode: u32 = std::fs::metadata(binary_path.as_path())
            .expect("wrapper copy has metadata")
            .permissions()
            .mode()
            & 0o777;
        let expected_mode = match field(expected, "binaryMode") {
            JsonValue::Number(value) => *value as u32,
            _ => panic!("binary mode is a number"),
        };
        assert_eq!(binary_mode, expected_mode, "{}", case_id(case));
        let binary_content =
            std::fs::read_to_string(binary_path.as_path()).expect("wrapper copy is readable");
        assert_eq!(
            binary_content,
            string_value(field(expected, "binaryContent")),
            "{}",
            case_id(case)
        );
        let git_link = std::fs::read_link(root.join("bin").join("git")).expect("git link reads");
        let actual_git_link: String = normalize_text(
            git_link.to_string_lossy().as_ref(),
            &[
                (root_text.as_str(), "<root>"),
                (temp_text.as_str(), "<scratch>"),
            ],
        );
        assert_eq!(
            actual_git_link,
            string_value(field(expected, "gitLink")),
            "{}",
            case_id(case)
        );
        // What: Read every tool link target in sorted name order.
        // Why:  the captured map names both tool basenames and absolute targets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const toolLinks = {};
        // ```
        let mut tool_links: BTreeMap<String, String> = BTreeMap::new();
        for tool_entry in std::fs::read_dir(root.join("tools")).expect("tools directory lists") {
            // `tool_entry` borrows one tool link; its target is normalized below.
            let found_entry = tool_entry.expect("tool entry reads");
            let name: String = found_entry.file_name().to_string_lossy().into_owned();
            let target = std::fs::read_link(found_entry.path()).expect("tool link reads");
            let normalized_target: String = normalize_text(
                target.to_string_lossy().as_ref(),
                &[
                    (root_text.as_str(), "<root>"),
                    (temp_text.as_str(), "<scratch>"),
                ],
            );
            tool_links.insert(name, normalized_target);
        }
        let expected_links: BTreeMap<String, String> = from_json(field(expected, "toolLinks"));
        assert_eq!(tool_links, expected_links, "{}", case_id(case));
    }
}

/// Every captured JSON-lines list matches the ordered record parser.
#[test]
fn parse_records_matches_captured_cases() {
    let fixture: JsonValue = load_fixture(EVIDENCE_FIXTURE);
    for case in cases_with_operation(&fixture, "parseRecords") {
        // What: Read the fixture text input and call the production parser.
        // Why:  torn and blank lines are skipped while valid values keep order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parseRecords(input.text);
        // ```
        let input: &JsonValue = field(case, "input");
        let text: String = string_value(field(input, "text")).to_string();
        let actual: Vec<JsonValue> = parse_records(text.as_str());
        let expected: Vec<JsonValue> = from_json(expected_value(case));
        assert_eq!(actual, expected, "{}", case_id(case));
    }
}

/// Evidence collection keeps the captured timing records and landing lines in order.
#[tokio::test]
async fn collect_evidence_matches_captured_case() {
    let fixture: JsonValue = load_fixture(EVIDENCE_FIXTURE);
    for case in cases_with_operation(&fixture, "collectEvidence") {
        // What: Create two disposable repositories and a service log in a scratch root.
        // Why:  the captured case reads one timing file, one missing file and the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const evidence = await collectEvidence({ root, repositories: { 'commit-service': repoOne, 'commit-signed-service': repoTwo } });
        // ```
        let temp = fixture_directory("measure-git-evidence-");
        let root = temp.path().join("root");
        let repo_one = root.join("one");
        let repo_two = root.join("two");
        std::fs::create_dir_all(repo_one.join(".git")).expect("first git dir exists");
        std::fs::create_dir_all(repo_two.join(".git")).expect("second git dir exists");
        std::fs::write(
            repo_one
                .join(".git")
                .join("monochromatic-git-policy-cli-commit-timing.jsonl"),
            "{\"phase\":\"prepare\",\"ms\":1}\n\n{\"phase\":\"submit\",\"ms\":2}\n",
        )
        .expect("timing file is written");
        std::fs::write(
            root.join("service.log"),
            "starting\nanswered request=one\nother\nanswered request=two trailing\n",
        )
        .expect("service log is written");
        let expected: &JsonValue = expected_value(case);
        let scenarios: Vec<String> = from_json(field(field(case, "input"), "scenarios"));
        // What: Build the repository pairs in the scenario order from the captured input.
        // Why:  `commitTiming` keys preserve that order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const repositories: [string, string][] = [['commit-service', repoOne], ['commit-signed-service', repoTwo]];
        // ```
        let mut repositories: Vec<(String, std::path::PathBuf)> = Vec::new();
        for scenario in scenarios {
            // `scenario` owns one name; its directory is chosen by the name.
            let directory = match scenario.as_str() {
                "commit-service" => repo_one.clone(),
                "commit-signed-service" => repo_two.clone(),
                other => panic!("unknown evidence scenario {other}"),
            };
            repositories.push((scenario, directory));
        }
        let evidence: Evidence = collect_evidence(root.as_path(), repositories.as_slice())
            .await
            .expect("evidence reads");
        let actual_text: String = serde_json::to_string(&evidence).expect("evidence serializes");
        let expected_text: String =
            serde_json::to_string(expected).expect("fixture evidence serializes");
        assert_eq!(actual_text, expected_text, "{}", case_id(case));
    }
}
