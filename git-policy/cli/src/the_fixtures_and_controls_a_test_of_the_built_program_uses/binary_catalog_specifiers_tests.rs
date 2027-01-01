//! What:
//!  `mono/catalog-specifiers` through the built executable:
//! a real `git commit` that a listed `error` policy blocks and a `warn` policy reports,
//! the same commit landing untouched under an older configuration,
//! the direct `git monochromatic-git-policy-cli check --policy` runs,
//! and the three failures of `chromapm` that leave the rule unchecked and the commit going.
//! Why:
//!  The policy ships switched off,
//! so what a repository sees is decided by its configuration file.
//!  These are the commands a person or a CI step runs;
//! the controls read exit status,
//! events and the repository.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(run(wrappedGit, ['commit', '--message=x', '--', 'package.json']).code).toBe(1);
//! ```

/// Import the shared fixtures and the commit controls' helpers.
use super::commit::{
    assert_nothing_left,
    git_text,
    keep_maintenance_in_the_foreground,
    remove_settled,
    run_commit,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    repository,
    run_direct,
    run_wrapped,
    stderr_of,
    stderr_without_wait_notices,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// The configuration that turns the policy on at `error` and keeps the samples' bytes as written,
/// because the sample exchanges' manifests end without a final newline.
const ERROR_CONFIGURATION: &str =
    "{ \"policies\": { \"mono/catalog-specifiers\": \"error\", \"final-newline\": \"off\" } }\n";

/// The stand-in `chromapm` that compares its input with one sample exchange and prints the sample's answer.
/// It is written into each fixture's own `bin` folder,
/// so a control finds the program it means
/// and never one of this account.
const STAND_IN: &str = include_str!(
    "../running_every_check_in_order/the_built_in_policies/catalog_specifier_stand_in.py"
);

/// The bytes of one file of chromapm's sample exchange.
fn sample_file(
    scenario: &str,
    name: &str,
) -> Vec<u8> {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../chromapm/cli/tests/what_other_programs_read")
        .join(scenario)
        .join(name);
    return std::fs::read(path.as_path()).expect("sample exchange file");
}

/// Read one length-prefixed byte string from a frame stream.
fn read_blob(
    bytes: &[u8],
    cursor: &mut usize,
) -> Vec<u8> {
    let mut length_bytes: [u8; 8] = [0; 8];
    length_bytes.copy_from_slice(&bytes[*cursor..*cursor + 8]);
    *cursor += 8;
    let length: usize = usize::try_from(u64::from_be_bytes(length_bytes))
        .expect("a frame length fits this machine");
    let value: Vec<u8> = bytes[*cursor..*cursor + length].to_vec();
    *cursor += length;
    return value;
}

/// The frames of one sample exchange,
/// each with its exact path bytes and its content when present.
fn sample_frames(scenario: &str) -> Vec<(Vec<u8>, Option<Vec<u8>>)> {
    let bytes: Vec<u8> = sample_file(scenario, "frames");
    let mut frames: Vec<(Vec<u8>, Option<Vec<u8>>)> = Vec::new();
    let mut cursor: usize = 0;
    while cursor < bytes.len() {
        let path: Vec<u8> = read_blob(bytes.as_slice(), &mut cursor);
        let presence: u8 = bytes[cursor];
        cursor += 1;
        let content: Option<Vec<u8>> = match presence {
            0 => None,
            1 => Some(read_blob(bytes.as_slice(), &mut cursor)),
            other => panic!("a frame's presence byte is {other}"),
        };
        frames.push((path, content));
    }
    return frames;
}

/// The content one sample frame gives a path.
fn sample_content(
    scenario: &str,
    path: &str,
) -> Vec<u8> {
    for (frame_path, content) in sample_frames(scenario) {
        if frame_path == path.as_bytes() {
            return content.expect("the wanted sample frame holds content");
        }
    }
    panic!("the sample {scenario} holds no frame for {path}");
}

/// Write the stand-in `chromapm` and one sample exchange into the fixture's `bin` folder.
fn install_sample(
    fixture: &Fixture,
    scenario: &str,
) {
    let bin: PathBuf = fixture.root.join("bin");
    std::fs::create_dir_all(bin.as_path()).expect("fixture bin folder");
    let sample: PathBuf = bin.join("sample");
    let _ = std::fs::remove_dir_all(sample.as_path());
    std::fs::create_dir_all(sample.as_path()).expect("sample folder");
    let source: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../chromapm/cli/tests/what_other_programs_read")
        .join(scenario);
    for name in ["changed-paths", "wanted-paths", "frames", "findings"] {
        std::fs::copy(source.join(name), sample.join(name)).expect("sample file copy");
    }
    let all_tracked: PathBuf = source.join("all-tracked");
    if all_tracked.exists() {
        std::fs::copy(all_tracked.as_path(), sample.join("all-tracked"))
            .expect("all-tracked sample copy");
    }
    if scenario == "unfinished-commit" {
        std::fs::write(sample.join("unfinished"), b"").expect("unfinished marker");
    }
    install_chromapm(fixture, STAND_IN);
}

/// A fixture whose `bin` folder holds the stand-in `chromapm` with one sample exchange.
fn chromapm_fixture(
    name: &str,
    scenario: &str,
) -> Fixture {
    let fixture: Fixture = fixture(name);
    install_sample(&fixture, scenario);
    return fixture;
}

/// A fixture whose `bin/chromapm` is this program,
/// or none when given nothing.
fn chromapm_fixture_with(
    name: &str,
    program: Option<&str>,
) -> Fixture {
    let fixture: Fixture = fixture(name);
    if let Some(text) = program {
        install_chromapm(&fixture, text);
    }
    return fixture;
}

/// Write `text` at the fixture's `bin/chromapm` and make it runnable.
fn install_chromapm(
    fixture: &Fixture,
    text: &str,
) {
    let program: PathBuf = fixture.root.join("bin/chromapm");
    std::fs::create_dir_all(program.parent().expect("bin folder")).expect("fixture bin folder");
    std::fs::write(program.as_path(), text.as_bytes()).expect("fixture chromapm");
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(program.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("fixture chromapm mode");
}

/// Whether the fixture's `chromapm` was started.
fn chromapm_started(fixture: &Fixture) -> bool {
    return fixture.root.join("bin/chromapm.started").exists();
}

/// The number of times the fixture's `chromapm` was started.
fn chromapm_starts(fixture: &Fixture) -> usize {
    return std::fs::read_to_string(fixture.root.join("bin/chromapm.started"))
        .map(|text| return text.lines().count())
        .unwrap_or(0);
}

/// The event line of the sample's first finding at `trigger` and `severity`.
fn sample_finding_event(
    scenario: &str,
    trigger: &str,
    severity: &str,
) -> String {
    let text: String =
        String::from_utf8(sample_file(scenario, "findings")).expect("sample findings are text");
    let line: &str = text.lines().next().expect("the sample has a finding");
    let value: serde_json::Value = serde_json::from_str(line).expect("sample finding is JSON");
    let kind: &str = value["kind"].as_str().expect("finding kind");
    let message: &str = value["message"].as_str().expect("finding message");
    let path: &str = value["path"].as_str().expect("finding path");
    return format!(
        "{{\"schemaVersion\":1,\"sequence\":0,\"type\":\"finding\",\"trigger\":\"{trigger}\",\
         \"policyId\":\"mono/catalog-specifiers\",\"severity\":\"{severity}\",\
         \"code\":\"mono/catalog-specifiers/{kind}\",\
         \"message\":{},\"path\":{},\"fix\":\"none\"}}\n",
        serde_json::to_string(message).expect("message JSON"),
        serde_json::to_string(path).expect("path JSON"),
    );
}

/// Run real Git in the fixture and require success.
fn raw_git(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
) {
    let observed: Observed = run_direct(fixture, repo, arguments);
    assert_eq!(
        observed.code,
        Some(0),
        "git {arguments:?}: {}",
        stderr_of(&observed)
    );
}

/// A repository with the configuration text,
/// when there is one.
fn configured_repo(
    fixture: &Fixture,
    name: &str,
    configuration: Option<&str>,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    if let Some(text) = configuration {
        std::fs::write(repo.join("monochromatic-git-policy-cli.config.jsonc"), text)
            .expect("repository configuration");
    }
    return repo;
}

/// A repository whose base commit holds the sample's workspace file
/// and whose worktree changes the sample manifest and its README.
fn one_manifest_repo(
    fixture: &Fixture,
    name: &str,
    configuration: Option<&str>,
) -> PathBuf {
    let repo: PathBuf = configured_repo(fixture, name, configuration);
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        sample_content("one-manifest-with-a-literal-version", "pnpm-workspace.yaml"),
    )
    .expect("workspace");
    raw_git(
        fixture,
        repo.as_path(),
        &["add", "--", "pnpm-workspace.yaml"],
    );
    raw_git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(
        repo.join("package.json"),
        sample_content("one-manifest-with-a-literal-version", "package.json"),
    )
    .expect("manifest");
    std::fs::write(repo.join("README.md"), "changed\n").expect("README");
    return repo;
}

/// A repository whose base commit holds the sample's three tracked files
/// and whose worktree changes the workspace file.
fn workspace_changed_repo(
    fixture: &Fixture,
    name: &str,
    configuration: Option<&str>,
) -> PathBuf {
    let repo: PathBuf = configured_repo(fixture, name, configuration);
    std::fs::write(repo.join("README.md"), "README\n").expect("README");
    std::fs::create_dir_all(repo.join("package/example/cli")).expect("package directory");
    std::fs::write(
        repo.join("package/example/cli/package.json"),
        sample_content("workspace-file-changed", "package/example/cli/package.json"),
    )
    .expect("manifest");
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        sample_content("one-manifest-with-a-literal-version", "pnpm-workspace.yaml"),
    )
    .expect("workspace");
    raw_git(
        fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            "README.md",
            "package/example/cli/package.json",
            "pnpm-workspace.yaml",
        ],
    );
    raw_git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        sample_content("workspace-file-changed", "pnpm-workspace.yaml"),
    )
    .expect("changed workspace");
    return repo;
}

/// A listed `error` policy blocks a real commit that holds a literal version and nothing lands.
#[test]
fn an_error_policy_blocks_a_literal_version() {
    let fixture: Fixture = chromapm_fixture(
        "catalog-commit-error",
        "one-manifest-with-a-literal-version",
    );
    let repo: PathBuf = one_manifest_repo(&fixture, "repo", Some(ERROR_CONFIGURATION));
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let blocked: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=manifest",
            "--",
            "package.json",
            "README.md",
        ],
    );
    assert_eq!(
        (blocked.code, stderr_without_wait_notices(&blocked)),
        (
            Some(1),
            sample_finding_event(
                "one-manifest-with-a-literal-version",
                "pre-forward",
                "error"
            )
        )
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A tracked `package.yaml` blocks a commit at `error` too,
/// and its bytes are never read.
#[test]
fn an_error_policy_blocks_an_unsupported_manifest_name() {
    let fixture: Fixture = chromapm_fixture("catalog-commit-yaml", "a-package-yaml");
    let repo: PathBuf = configured_repo(&fixture, "repo", Some(ERROR_CONFIGURATION));
    std::fs::create_dir_all(repo.join("deep")).expect("deep directory");
    std::fs::write(
        repo.join("deep/package.yaml"),
        sample_content("a-package-yaml", "deep/package.yaml"),
    )
    .expect("yaml");
    let blocked: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=yaml", "--", "deep/package.yaml"],
    );
    let stderr: String = stderr_without_wait_notices(&blocked);
    assert_eq!(blocked.code, Some(1), "{stderr}");
    assert_eq!(
        stderr,
        sample_finding_event("a-package-yaml", "pre-forward", "error")
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// At `warn` the commit lands with the finding and the unsafe-warn notice on standard error.
#[test]
fn a_warn_policy_reports_and_lets_the_commit_land() {
    let fixture: Fixture =
        chromapm_fixture("catalog-commit-warn", "one-manifest-with-a-literal-version");
    let repo: PathBuf = one_manifest_repo(
        &fixture,
        "repo",
        Some(
            "{ \"policies\": { \"mono/catalog-specifiers\": \"warn\", \"final-newline\": \"off\" } }\n",
        ),
    );
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=manifest",
            "--",
            "package.json",
            "README.md",
        ],
    );
    let stderr: String = stderr_without_wait_notices(&landed);
    assert_eq!(landed.code, Some(0), "{stderr}");
    let expected: String =
        sample_finding_event("one-manifest-with-a-literal-version", "pre-forward", "warn");
    assert!(stderr.starts_with(expected.as_str()), "{stderr}");
    assert!(stderr.contains("\"code\":\"warn-unsafe\""), "{stderr}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:package.json"]),
        String::from_utf8(sample_content(
            "one-manifest-with-a-literal-version",
            "package.json"
        ))
        .expect("manifest text")
    );
    remove_settled(&fixture);
}

/// A repository with no configuration,
/// an empty one,
/// or one that lists only the older policies commits the same manifest as it did before the policy shipped:
/// exit 0,
/// nothing printed,
/// the manifest in the commit.
#[test]
fn a_configuration_that_does_not_name_the_policy_commits_as_before() {
    for (name, configuration) in [
        ("none", None),
        ("empty", Some("{}\n")),
        (
            "older",
            Some(
                "{ \"policies\": { \"mono/forbidden-root-context\": \"error\", \"mono/dependent-version-bump\": \"error\" } }\n",
            ),
        ),
        (
            "off",
            Some("{ \"policies\": { \"mono/catalog-specifiers\": \"off\" } }\n"),
        ),
    ] {
        let fixture: Fixture = fixture(format!("catalog-commit-before-{name}").as_str());
        let repo: PathBuf = configured_repo(&fixture, "repo", configuration);
        std::fs::write(
            repo.join("package.json"),
            b"{\"dependencies\": {\"zod\": \"^4.6.7\"}}\n",
        )
        .expect("manifest");
        let landed: Observed = run_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--message=manifest", "--", "package.json"],
        );
        assert_eq!(
            (landed.code, stderr_without_wait_notices(&landed)),
            (Some(0), String::new()),
            "{name}"
        );
        assert!(!chromapm_started(&fixture), "{name}");
        remove_settled(&fixture);
    }
}

/// A listed `error` policy refuses a missing catalog entry after the all-tracked call,
/// naming the manifest,
/// the package and the catalog.
#[test]
fn an_error_policy_blocks_a_missing_catalog_entry_after_the_all_tracked_call() {
    let fixture: Fixture = chromapm_fixture("catalog-missing-entry", "workspace-file-changed");
    let repo: PathBuf = workspace_changed_repo(&fixture, "repo", Some(ERROR_CONFIGURATION));
    let blocked: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=workspace", "--", "pnpm-workspace.yaml"],
    );
    let stderr: String = stderr_without_wait_notices(&blocked);
    assert_eq!(blocked.code, Some(1), "{stderr}");
    assert_eq!(
        stderr,
        sample_finding_event("workspace-file-changed", "pre-forward", "error")
    );
    assert_eq!(chromapm_starts(&fixture), 3);
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// The direct `check` path refuses a missing catalog entry for the workspace file's scope.
#[test]
fn a_direct_check_refuses_a_missing_catalog_entry() {
    let fixture: Fixture = chromapm_fixture("catalog-direct-missing", "workspace-file-changed");
    let repo: PathBuf = workspace_changed_repo(&fixture, "repo", Some(ERROR_CONFIGURATION));
    let args: [&str; 6] = [
        "monochromatic-git-policy-cli",
        "check",
        "--policy",
        "mono/catalog-specifiers",
        "--",
        "pnpm-workspace.yaml",
    ];
    let checked: Observed = run_wrapped(&fixture, repo.as_path(), &args);
    let stdout: String = String::from_utf8_lossy(checked.stdout.as_slice()).into_owned();
    assert_eq!(checked.code, Some(1), "{stdout}");
    assert!(stdout.contains("missing-catalog-entry"), "{stdout}");
    assert!(
        stdout.contains("package/example/cli/package.json"),
        "{stdout}"
    );
    assert!(stdout.contains("fast-xml-parser"), "{stdout}");
    assert!(stdout.contains("catalog 'default'"), "{stdout}");
    remove_settled(&fixture);
}

/// A manifest is judged with the staged workspace file,
/// not with the worktree copy that differs.
#[test]
fn a_manifest_is_judged_with_the_staged_workspace_not_the_worktree_one() {
    let fixture: Fixture = chromapm_fixture("catalog-staged-workspace", "workspace-file-changed");
    let repo: PathBuf = workspace_changed_repo(&fixture, "repo", Some(ERROR_CONFIGURATION));
    raw_git(
        &fixture,
        repo.as_path(),
        &["add", "--", "pnpm-workspace.yaml"],
    );
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        sample_content("one-manifest-with-a-literal-version", "pnpm-workspace.yaml"),
    )
    .expect("worktree copy");
    let blocked: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--no-only", "--message=workspace"],
    );
    let stderr: String = stderr_without_wait_notices(&blocked);
    assert_eq!(blocked.code, Some(1), "{stderr}");
    assert_eq!(
        stderr,
        sample_finding_event("workspace-file-changed", "pre-forward", "error")
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A `git add` judges the spelling only,
/// with the unfinished sample exchange.
#[test]
fn a_git_add_judges_the_spelling_only() {
    let fixture: Fixture = chromapm_fixture("catalog-add", "unfinished-commit");
    let repo: PathBuf = configured_repo(&fixture, "repo", Some(ERROR_CONFIGURATION));
    std::fs::create_dir_all(repo.join("package/example/cli")).expect("package directory");
    std::fs::write(
        repo.join("package/example/cli/package.json"),
        sample_content("unfinished-commit", "package/example/cli/package.json"),
    )
    .expect("manifest");
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        b"packages:\n  - 'package/*/*'\ncatalog:\n",
    )
    .expect("workspace");
    let added: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            "package/example/cli/package.json",
            "pnpm-workspace.yaml",
        ],
    );
    assert_eq!(
        (added.code, stderr_without_wait_notices(&added)),
        (Some(0), String::new())
    );
    assert_eq!(chromapm_starts(&fixture), 2);
    remove_settled(&fixture);
}

/// `git monochromatic-git-policy-cli check --policy mono/catalog-specifiers` exits 2 and names the key while the policy is off,
///  exits 0 with the finding at `warn`,
/// and exits 1 at `error`.
#[test]
fn a_direct_check_of_the_policy_follows_its_severity() {
    let fixture: Fixture =
        chromapm_fixture("catalog-direct", "one-manifest-with-a-literal-version");
    let repo: PathBuf = one_manifest_repo(&fixture, "repo", None);
    let arguments: [&str; 7] = [
        "monochromatic-git-policy-cli",
        "check",
        "--policy",
        "mono/catalog-specifiers",
        "--",
        "package.json",
        "README.md",
    ];
    let off: Observed = run_wrapped(&fixture, repo.as_path(), &arguments);
    let stdout: String = String::from_utf8_lossy(off.stdout.as_slice()).into_owned();
    assert_eq!((off.code, stderr_of(&off)), (Some(2), String::new()));
    assert!(stdout.contains("\"code\":\"config-invalid\""), "{stdout}");
    assert!(stdout.contains("Policy mono/catalog-specifiers is off, so --policy mono/catalog-specifiers would check nothing"), "{stdout}");
    assert!(stdout.contains("\\\"policies\\\": { \\\"mono/catalog-specifiers\\\": \\\"error\\\" } in monochromatic-git-policy-cli.config.jsonc"), "{stdout}");
    assert_eq!(chromapm_starts(&fixture), 0);
    for (severity, code) in [("warn", 0), ("error", 1)] {
        std::fs::write(
            repo.join("monochromatic-git-policy-cli.config.jsonc"),
            format!("{{ \"policies\": {{ \"mono/catalog-specifiers\": \"{severity}\" }} }}\n"),
        )
        .expect("configuration");
        let ran: Observed = run_wrapped(&fixture, repo.as_path(), &arguments);
        let printed: String = String::from_utf8_lossy(ran.stdout.as_slice()).into_owned();
        assert_eq!(
            (ran.code, stderr_of(&ran)),
            (Some(code), String::new()),
            "{severity}"
        );
        let expected: String = sample_finding_event(
            "one-manifest-with-a-literal-version",
            "direct-check",
            severity,
        );
        assert!(
            printed.starts_with(expected.as_str()),
            "{severity}: {printed}"
        );
    }
    // The policy is on at `error`, but a direct fix does not run it: that is a refusal, not a clean exit.
    let fix: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "fix",
            "--policy",
            "mono/catalog-specifiers",
            "--",
            "package.json",
            "README.md",
        ],
    );
    let refusal: String = String::from_utf8_lossy(fix.stdout.as_slice()).into_owned();
    assert_eq!(
        (fix.code, stderr_of(&fix)),
        (Some(2), String::new()),
        "{refusal}"
    );
    assert!(
        refusal.contains("does not run for monochromatic-git-policy-cli fix"),
        "{refusal}"
    );
    remove_settled(&fixture);
}

/// This repository's own settings file (found by the wrapper's lookup,
/// current name then earlier),
/// read by the built executable:
/// it loads,
/// the older optional policies it lists run (a clean check of one exits 0),
/// and selecting the catalog policy does what the file says about it:
/// listed,
/// it runs and refuses the literal specifier (exit 1);
/// not listed,
/// it exits 2.
/// The expectation is read from the file,
/// so turning the policy on or off in the repository changes no test.
#[test]
fn the_repository_configuration_loads_and_the_catalog_policy_follows_it() {
    let fixture: Fixture = chromapm_fixture(
        "catalog-real-configuration",
        "one-manifest-with-a-literal-version",
    );
    let repo: PathBuf = one_manifest_repo(&fixture, "repo", None);
    // The file is found by the wrapper's own lookup (current name, then the earlier one) and copied under the current name.
    let shipped: PathBuf = git_policy_cli::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::settings_file_of(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .as_path(),
    );
    std::fs::copy(
        &shipped,
        repo.join(git_policy_cli::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::CONFIG_FILE_NAME),
    )
    .expect("the repository's own configuration");
    let shipped_text: String =
        std::fs::read_to_string(&shipped).expect("the repository's own configuration text");
    // On means listed with a value other than "off"; a line's `//` comment is not configuration.
    let lists_catalog: bool = shipped_text.lines().any(|line| {
        let code: &str = line.split("//").next().unwrap_or_default();
        return code.contains("\"mono/catalog-specifiers\"") && !code.contains("\"off\"");
    });
    let listed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "check",
            "--policy",
            "mono/forbidden-root-context",
            "--",
            "package.json",
            "README.md",
        ],
    );
    assert_eq!((listed.code, stderr_of(&listed)), (Some(0), String::new()));
    assert!(
        listed.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(listed.stdout.as_slice())
    );
    let selected: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "check",
            "--policy",
            "mono/catalog-specifiers",
            "--",
            "package.json",
            "README.md",
        ],
    );
    let stdout: String = String::from_utf8_lossy(selected.stdout.as_slice()).into_owned();
    if lists_catalog {
        assert_eq!(selected.code, Some(1), "{stdout}");
        assert!(
            stdout.contains("mono/catalog-specifiers/disallowed-specifier"),
            "{stdout}"
        );
    } else {
        // Not listed and listed as "off" both refuse with exit 2 and name the policy.
        assert_eq!(selected.code, Some(2), "{stdout}");
        assert!(stdout.contains("mono/catalog-specifiers"), "{stdout}");
    }
    remove_settled(&fixture);
}

/// A literal version is judged by starting the fixture's `chromapm`,
/// and the finding blocks the commit.
#[test]
fn a_literal_version_is_judged_by_the_chromapm_program() {
    let fixture: Fixture = chromapm_fixture(
        "catalog-stand-in-started",
        "one-manifest-with-a-literal-version",
    );
    let repo: PathBuf = one_manifest_repo(&fixture, "repo", Some(ERROR_CONFIGURATION));
    let blocked: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=manifest",
            "--",
            "package.json",
            "README.md",
        ],
    );
    assert_eq!(blocked.code, Some(1), "{}", stderr_of(&blocked));
    assert_eq!(chromapm_starts(&fixture), 2);
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A commit of ordinary files starts `chromapm` once at each trigger,
/// takes no second call,
/// and lands as before.
#[test]
fn ordinary_files_commit_starts_chromapm_once_at_each_trigger() {
    let fixture: Fixture = chromapm_fixture("catalog-ordinary-files", "nothing-wanted");
    let repo: PathBuf = configured_repo(&fixture, "repo", Some(ERROR_CONFIGURATION));
    std::fs::write(repo.join("README.md"), "README\n").expect("ordinary file");
    std::fs::write(repo.join("package-lock.json"), "{}\n").expect("lock file");
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=ordinary",
            "--",
            "README.md",
            "package-lock.json",
        ],
    );
    assert_eq!(
        (landed.code, stderr_without_wait_notices(&landed)),
        (Some(0), String::new()),
        "{}",
        stderr_of(&landed)
    );
    assert_eq!(chromapm_starts(&fixture), 2);
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// An absent `chromapm` lets the commit land and prints one line at each trigger that the rule was not checked.
#[test]
fn an_absent_chromapm_lets_the_commit_land_with_one_line_at_each_trigger() {
    let fixture: Fixture = chromapm_fixture_with("catalog-chromapm-absent", None);
    let repo: PathBuf = one_manifest_repo(&fixture, "repo", Some(ERROR_CONFIGURATION));
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=manifest", "--", "package.json"],
    );
    let stderr: String = stderr_without_wait_notices(&landed);
    assert_eq!(landed.code, Some(0), "{stderr}");
    assert_eq!(stderr.lines().count(), 2, "{stderr}");
    assert!(stderr.contains("not checked"), "{stderr}");
    assert!(stderr.contains("chromapm"), "{stderr}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:package.json"]),
        String::from_utf8(sample_content(
            "one-manifest-with-a-literal-version",
            "package.json"
        ))
        .expect("manifest text")
    );
    remove_settled(&fixture);
}

/// A `chromapm` too old to know the verb lets the commit land and names the verb and its refusal at each trigger.
#[test]
fn an_old_chromapm_lets_the_commit_land_with_one_line_at_each_trigger() {
    let fixture: Fixture = chromapm_fixture_with(
        "catalog-chromapm-old",
        Some(
            "#!/bin/sh\n: > \"$0.started\"\nprintf '%s\\n' \"error: unrecognized subcommand 'catalog-specifiers'\" >&2\nexit 2\n",
        ),
    );
    let repo: PathBuf = one_manifest_repo(&fixture, "repo", Some(ERROR_CONFIGURATION));
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=manifest", "--", "package.json"],
    );
    let stderr: String = stderr_without_wait_notices(&landed);
    assert_eq!(landed.code, Some(0), "{stderr}");
    assert_eq!(stderr.lines().count(), 2, "{stderr}");
    assert!(stderr.contains("not checked"), "{stderr}");
    assert!(stderr.contains("catalog-specifiers"), "{stderr}");
    assert!(stderr.contains("unrecognized subcommand"), "{stderr}");
    assert!(chromapm_started(&fixture), "old chromapm was not started");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:package.json"]),
        String::from_utf8(sample_content(
            "one-manifest-with-a-literal-version",
            "package.json"
        ))
        .expect("manifest text")
    );
    remove_settled(&fixture);
}

/// A `chromapm` that answers an error lets the commit land and names its own reason at each trigger.
#[test]
fn a_failing_chromapm_lets_the_commit_land_with_one_line_at_each_trigger() {
    let fixture: Fixture = chromapm_fixture_with(
        "catalog-chromapm-error",
        Some(
            "#!/bin/sh\n: > \"$0.started\"\nprintf '%s\\n' \"chromapm catalog-specifiers: the workspace bytes could not be read\" >&2\nexit 1\n",
        ),
    );
    let repo: PathBuf = one_manifest_repo(&fixture, "repo", Some(ERROR_CONFIGURATION));
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=manifest", "--", "package.json"],
    );
    let stderr: String = stderr_without_wait_notices(&landed);
    assert_eq!(landed.code, Some(0), "{stderr}");
    assert_eq!(stderr.lines().count(), 2, "{stderr}");
    assert!(stderr.contains("not checked"), "{stderr}");
    assert!(
        stderr.contains("the workspace bytes could not be read"),
        "{stderr}"
    );
    assert!(
        chromapm_started(&fixture),
        "failing chromapm was not started"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:package.json"]),
        String::from_utf8(sample_content(
            "one-manifest-with-a-literal-version",
            "package.json"
        ))
        .expect("manifest text")
    );
    remove_settled(&fixture);
}
