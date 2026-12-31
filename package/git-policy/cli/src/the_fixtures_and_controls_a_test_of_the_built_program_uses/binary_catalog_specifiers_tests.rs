//! What:
//!  `mono/catalog-specifiers` through the built executable:
//! a real `git commit` that a listed `error` policy blocks and a `warn` policy reports,
//! the same commit landing untouched under an older configuration,
//! and the direct `git monochromatic-git-policy-cli check --policy` runs for an off,
//! warning and blocking policy.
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

/// A manifest with a literal version.
const LITERAL: &str = "{\n  \"dependencies\": {\n    \"zod\": \"^4.6.7\"\n  }\n}\n";

/// The same manifest written as the rule wants it.
const CATALOG: &str = "{\n  \"dependencies\": {\n    \"zod\": \"catalog:\"\n  }\n}\n";

/// The configuration that turns the policy on at `error`.
const ERROR_CONFIGURATION: &str = "{ \"policies\": { \"mono/catalog-specifiers\": \"error\" } }\n";

/// The stand-in `chromapm` that answers as the built command does over the same framed input.
/// It is written into each fixture's own `bin` folder,
/// so a control finds the program it means
/// and never one of this account.
const STAND_IN: &str = include_str!("../running_every_check_in_order/the_built_in_policies/catalog_specifier_stand_in.py");

/// A fixture whose `bin` folder holds the stand-in `chromapm`.
fn chromapm_fixture(name: &str) -> Fixture {
    let fixture: Fixture = fixture(name);
    install_chromapm(&fixture, STAND_IN);
    return fixture;
}

/// A fixture whose `bin/chromapm` is this program,
/// or none when given nothing.
fn chromapm_fixture_with(name: &str, program: Option<&str>) -> Fixture {
    let fixture: Fixture = fixture(name);
    if let Some(text) = program {
        install_chromapm(&fixture, text);
    }
    return fixture;
}

/// Write `text` at the fixture's `bin/chromapm` and make it runnable.
fn install_chromapm(fixture: &Fixture, text: &str) {
    let program: PathBuf = fixture.root.join("bin/chromapm");
    std::fs::write(program.as_path(), text.as_bytes()).expect("fixture chromapm");
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(program.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("fixture chromapm mode");
}

/// Whether the fixture's `chromapm` was started.
fn chromapm_started(fixture: &Fixture) -> bool {
    return fixture.root.join("bin/chromapm.started").exists();
}

/// The pre-forward finding of `LITERAL` at `severity`,
/// as the event line with its newline.
fn literal_finding(
    trigger: &str,
    severity: &str,
) -> String {
    return format!(
        "{{\"schemaVersion\":1,\"sequence\":0,\"type\":\"finding\",\"trigger\":\"{trigger}\",\
         \"policyId\":\"mono/catalog-specifiers\",\"severity\":\"{severity}\",\
         \"code\":\"mono/catalog-specifiers/disallowed-specifier\",\
         \"message\":\"package.json: dependencies `zod` is \\\"^4.6.7\\\"; move the version into the `catalog:` section \
         of pnpm-workspace.yaml and write `catalog:`, or write `workspace:*` for a package of this workspace\",\
         \"path\":\"package.json\",\"fix\":\"none\"}}\n"
    );
}

/// A repository with one commit and the configuration text,
/// when there is one,
/// and a manifest in the worktree.
fn configured(
    fixture: &Fixture,
    configuration: Option<&str>,
    manifest: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    if let Some(text) = configuration {
        std::fs::write(repo.join("monochromatic-git-policy-cli.config.jsonc"), text)
            .expect("repository configuration");
    }
    std::fs::write(repo.join("package.json"), manifest).expect("manifest");
    return repo;
}

/// The wrapped commit of the manifest alone.
fn commit_manifest(
    fixture: &Fixture,
    repo: &Path,
) -> Observed {
    return run_commit(
        fixture,
        repo,
        &["commit", "--message=manifest", "--", "package.json"],
    );
}

/// A listed `error` policy blocks a real commit that holds a literal version and nothing lands;
/// the same commit with the specifier written as `catalog:` lands and prints nothing.
#[test]
fn an_error_policy_blocks_a_literal_version_and_lets_a_catalog_one_land() {
    let fixture: Fixture = chromapm_fixture("catalog-commit-error");
    let repo: PathBuf = configured(&fixture, Some(ERROR_CONFIGURATION), LITERAL);
    let head: String = git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let blocked: Observed = commit_manifest(&fixture, repo.as_path());
    assert_eq!(
        (blocked.code, stderr_of(&blocked)),
        (Some(1), literal_finding("pre-forward", "error"))
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        head
    );
    assert_nothing_left(&fixture, repo.as_path());
    std::fs::write(repo.join("package.json"), CATALOG).expect("fixed manifest");
    let landed: Observed = commit_manifest(&fixture, repo.as_path());
    // A loaded host stretches the service's branch write past a beat, and the client then reads the service's
    //  notice about the write it is inside; this control means the policy's words, so it drops that notice.
    assert_eq!(
        (landed.code, stderr_without_wait_notices(&landed)),
        (Some(0), String::new())
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:package.json"]),
        CATALOG
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A tracked `package.yaml` blocks a commit at `error` too,
/// and its bytes are never read.
#[test]
fn an_error_policy_blocks_an_unsupported_manifest_name() {
    let fixture: Fixture = chromapm_fixture("catalog-commit-yaml");
    let repo: PathBuf = configured(&fixture, Some(ERROR_CONFIGURATION), CATALOG);
    std::fs::write(repo.join("package.yaml"), b"\xff\xfe not yaml, never read").expect("yaml");
    let blocked: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=yaml", "--", "package.yaml"],
    );
    let stderr: String = stderr_of(&blocked);
    assert_eq!(blocked.code, Some(1), "{stderr}");
    assert!(
        stderr.contains("\"code\":\"mono/catalog-specifiers/unsupported-manifest-format\""),
        "{stderr}"
    );
    assert!(stderr.contains("\"path\":\"package.yaml\""), "{stderr}");
    assert_eq!(stderr.matches('\n').count(), 1, "{stderr}");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// At `warn` the commit lands with the finding and the unsafe-warn notice on standard error.
#[test]
fn a_warn_policy_reports_and_lets_the_commit_land() {
    let fixture: Fixture = chromapm_fixture("catalog-commit-warn");
    let repo: PathBuf = configured(
        &fixture,
        Some("{ \"policies\": { \"mono/catalog-specifiers\": \"warn\" } }\n"),
        LITERAL,
    );
    let landed: Observed = commit_manifest(&fixture, repo.as_path());
    // The commit lands however slow its landing is, so a beat's "inside a write" notice is not this control's subject.
    let stderr: String = stderr_without_wait_notices(&landed);
    assert_eq!(landed.code, Some(0), "{stderr}");
    assert!(
        stderr.starts_with(literal_finding("pre-forward", "warn").as_str()),
        "{stderr}"
    );
    assert!(stderr.contains("\"code\":\"warn-unsafe\""), "{stderr}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:package.json"]),
        LITERAL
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
        let fixture: Fixture = chromapm_fixture(format!("catalog-commit-before-{name}").as_str());
        let repo: PathBuf = configured(&fixture, configuration, LITERAL);
        let landed: Observed = commit_manifest(&fixture, repo.as_path());
        // A landing that runs past a beat of the service prints the owner's "inside a write" notice (2026-11-04,
        //  "Short extra wait"), so the control means the words the command said and not the host's speed.
        assert_eq!(
            (landed.code, stderr_without_wait_notices(&landed)),
            (Some(0), String::new()),
            "{name}"
        );
        assert_eq!(
            git_text(&fixture, repo.as_path(), &["show", "HEAD:package.json"]),
            LITERAL,
            "{name}"
        );
        remove_settled(&fixture);
    }
}

/// A listed `error` policy refuses a catalog reference whose package has no entry in the workspace catalog,
/// naming the manifest,
/// the package,
/// the catalog and the override that is not an entry.
#[test]
fn an_error_policy_blocks_a_missing_catalog_entry_and_names_the_override() {
    let fixture: Fixture = chromapm_fixture("catalog-missing-entry");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        ERROR_CONFIGURATION,
    )
    .expect("configuration");
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        "packages:\n  - 'package/*/*'\noverrides:\n  'fast-xml-parser': '>=5.7.0'\n",
    )
    .expect("workspace");
    let workspace: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=workspace", "--", "pnpm-workspace.yaml"],
    );
    assert_eq!(workspace.code, Some(0), "{}", stderr_of(&workspace));
    std::fs::create_dir_all(repo.join("package/example/cli")).expect("package directory");
    std::fs::write(
        repo.join("package/example/cli/package.json"),
        b"{\n  \"dependencies\": {\n    \"fast-xml-parser\": \"catalog:\"\n  }\n}\n",
    )
    .expect("manifest");
    let blocked: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=manifest",
            "--",
            "package/example/cli/package.json",
        ],
    );
    let stderr: String = stderr_of(&blocked);
    assert_eq!(blocked.code, Some(1), "{stderr}");
    assert!(
        stderr.contains("\"code\":\"mono/catalog-specifiers/missing-catalog-entry\""),
        "{stderr}"
    );
    assert!(
        stderr.contains("package/example/cli/package.json"),
        "{stderr}"
    );
    assert!(stderr.contains("fast-xml-parser"), "{stderr}");
    assert!(stderr.contains("catalog 'default'"), "{stderr}");
    assert!(stderr.contains("overrides"), "{stderr}");
    assert!(stderr.contains("not a catalog entry"), "{stderr}");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// The direct `check --all` path of the push checks refuses a missing catalog entry.
#[test]
fn a_direct_check_refuses_a_missing_catalog_entry() {
    let fixture: Fixture = chromapm_fixture("catalog-direct-missing");
    let repo: PathBuf = configured(&fixture, Some(ERROR_CONFIGURATION), CATALOG);
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        "packages:\n  - 'package/*/*'\ncatalog:\n  'zod': '>=4.6.7'\n",
    )
    .expect("workspace");
    std::fs::create_dir_all(repo.join("package/example/cli")).expect("package directory");
    std::fs::write(
        repo.join("package/example/cli/package.json"),
        b"{\n  \"dependencies\": {\n    \"fast-xml-parser\": \"catalog:\"\n  }\n}\n",
    )
    .expect("manifest");
    let args: [&str; 5] = [
        "monochromatic-git-policy-cli",
        "check",
        "--all",
        "--policy",
        "mono/catalog-specifiers",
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
    let fixture: Fixture = chromapm_fixture("catalog-staged-workspace");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        ERROR_CONFIGURATION,
    )
    .expect("configuration");
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        "packages:\n  - 'package/*/*'\ncatalog:\n  'fast-xml-parser': '>=5.7.0'\n",
    )
    .expect("workspace");
    std::fs::create_dir_all(repo.join("package/example/cli")).expect("package directory");
    std::fs::write(
        repo.join("package/example/cli/package.json"),
        b"{\n  \"dependencies\": {\n    \"fast-xml-parser\": \"catalog:\"\n  }\n}\n",
    )
    .expect("manifest");
    let initial: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=initial",
            "--",
            "pnpm-workspace.yaml",
            "package/example/cli/package.json",
        ],
    );
    assert_eq!(initial.code, Some(0), "{}", stderr_of(&initial));
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        "packages:\n  - 'package/*/*'\ncatalog:\n",
    )
    .expect("removal");
    let staged: Observed = run_direct(
        &fixture,
        repo.as_path(),
        &["add", "--", "pnpm-workspace.yaml"],
    );
    assert_eq!(staged.code, Some(0), "{}", stderr_of(&staged));
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        "packages:\n  - 'package/*/*'\ncatalog:\n  'fast-xml-parser': '>=5.7.0'\n",
    )
    .expect("worktree copy");
    std::fs::write(
        repo.join("package/example/cli/package.json"),
        b"{\n  \"dependencies\": {\n    \"fast-xml-parser\": \"catalog:\"\n  },\n  \"type\": \"module\"\n}\n",
    )
    .expect("changed manifest");
    let staged_manifest: Observed = run_direct(
        &fixture,
        repo.as_path(),
        &["add", "--", "package/example/cli/package.json"],
    );
    assert_eq!(
        staged_manifest.code,
        Some(0),
        "{}",
        stderr_of(&staged_manifest)
    );
    let blocked: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--no-only", "--message=manifest"],
    );
    let stderr: String = stderr_of(&blocked);
    assert_eq!(blocked.code, Some(1), "{stderr}");
    assert!(stderr.contains("missing-catalog-entry"), "{stderr}");
    assert!(stderr.contains("fast-xml-parser"), "{stderr}");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A new package comes in the order this repository's rules give:
/// the new manifest is added first,
/// then one commit names it and the version list.
/// The `git add` passes and the commit lands;
/// a commit of the manifest alone is refused.
#[test]
fn a_new_manifest_is_added_before_the_list_and_lands_with_it() {
    let fixture: Fixture = chromapm_fixture("catalog-add-then-commit");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        ERROR_CONFIGURATION,
    )
    .expect("configuration");
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        "packages:\n  - 'package/*/*'\ncatalog:\n",
    )
    .expect("workspace");
    let initial: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=initial", "--", "pnpm-workspace.yaml"],
    );
    assert_eq!(initial.code, Some(0), "{}", stderr_of(&initial));
    std::fs::create_dir_all(repo.join("package/example/cli")).expect("package directory");
    std::fs::write(
        repo.join("package/example/cli/package.json"),
        b"{\n  \"dependencies\": {\n    \"fast-xml-parser\": \"catalog:\"\n  }\n}\n",
    )
    .expect("manifest");
    let added: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["add", "--", "package/example/cli/package.json"],
    );
    assert_eq!(added.code, Some(0), "{}", stderr_of(&added));
    let alone: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=manifest alone",
            "--",
            "package/example/cli/package.json",
        ],
    );
    let refusal: String = stderr_of(&alone);
    assert_eq!(alone.code, Some(1), "{refusal}");
    assert!(refusal.contains("missing-catalog-entry"), "{refusal}");
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        "packages:\n  - 'package/*/*'\ncatalog:\n  'fast-xml-parser': '>=5.7.0'\n",
    )
    .expect("the entry");
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--message=manifest and list",
            "--",
            "pnpm-workspace.yaml",
            "package/example/cli/package.json",
        ],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// `git monochromatic-git-policy-cli check --all --policy mono/catalog-specifiers` exits 2 and names the key while the policy is off,
///  exits 0 with the finding at `warn`,
/// and exits 1 at `error`.
#[test]
fn a_direct_check_of_the_policy_follows_its_severity() {
    let fixture: Fixture = chromapm_fixture("catalog-direct");
    let repo: PathBuf = configured(&fixture, None, LITERAL);
    let arguments: [&str; 5] = [
        "monochromatic-git-policy-cli",
        "check",
        "--all",
        "--policy",
        "mono/catalog-specifiers",
    ];
    let off: Observed = run_wrapped(&fixture, repo.as_path(), &arguments);
    let stdout: String = String::from_utf8_lossy(off.stdout.as_slice()).into_owned();
    assert_eq!((off.code, stderr_of(&off)), (Some(2), String::new()));
    assert!(stdout.contains("\"code\":\"config-invalid\""), "{stdout}");
    assert!(stdout.contains("Policy mono/catalog-specifiers is off, so --policy mono/catalog-specifiers would check nothing"), "{stdout}");
    assert!(stdout.contains("\\\"policies\\\": { \\\"mono/catalog-specifiers\\\": \\\"error\\\" } in monochromatic-git-policy-cli.config.jsonc"), "{stdout}");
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
        assert!(
            printed.starts_with(literal_finding("direct-check", severity).as_str()),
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
            "--all",
            "--policy",
            "mono/catalog-specifiers",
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
    let fixture: Fixture = chromapm_fixture("catalog-real-configuration");
    let repo: PathBuf = configured(&fixture, None, LITERAL);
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
            "--all",
            "--policy",
            "mono/forbidden-root-context",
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
            "--all",
            "--policy",
            "mono/catalog-specifiers",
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
    let fixture: Fixture = chromapm_fixture("catalog-stand-in-started");
    let repo: PathBuf = configured(&fixture, Some(ERROR_CONFIGURATION), LITERAL);
    let blocked: Observed = commit_manifest(&fixture, repo.as_path());
    assert_eq!(blocked.code, Some(1), "{}", stderr_of(&blocked));
    assert!(chromapm_started(&fixture), "chromapm was not started");
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A commit of ordinary files starts no `chromapm`,
/// and lands as before.
#[test]
fn ordinary_files_commit_without_starting_chromapm() {
    let fixture: Fixture = chromapm_fixture("catalog-ordinary-files");
    let repo: PathBuf = configured(&fixture, Some(ERROR_CONFIGURATION), CATALOG);
    std::fs::write(repo.join("README.md"), "ordinary\n").expect("ordinary file");
    let landed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--message=ordinary", "--", "README.md"],
    );
    assert_eq!(landed.code, Some(0), "{}", stderr_of(&landed));
    assert!(
        !chromapm_started(&fixture),
        "chromapm was started for an ordinary file"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// An absent `chromapm` lets the commit land and prints one line that the rule was not checked.
#[test]
fn an_absent_chromapm_lets_the_commit_land_with_one_line() {
    let fixture: Fixture = chromapm_fixture_with("catalog-chromapm-absent", None);
    let repo: PathBuf = configured(&fixture, Some(ERROR_CONFIGURATION), LITERAL);
    let landed: Observed = commit_manifest(&fixture, repo.as_path());
    let stderr: String = stderr_without_wait_notices(&landed);
    assert_eq!(landed.code, Some(0), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("not checked"), "{stderr}");
    assert!(stderr.contains("chromapm"), "{stderr}");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:package.json"]),
        LITERAL
    );
    remove_settled(&fixture);
}

/// A `chromapm` too old to know the verb lets the commit land and names the verb and its refusal.
#[test]
fn an_old_chromapm_lets_the_commit_land_with_one_line() {
    let fixture: Fixture = chromapm_fixture_with(
        "catalog-chromapm-old",
        Some("#!/bin/sh\n: > \"$0.started\"\nprintf '%s\\n' \"error: unrecognized subcommand 'catalog-specifiers'\" >&2\nexit 2\n"),
    );
    let repo: PathBuf = configured(&fixture, Some(ERROR_CONFIGURATION), LITERAL);
    let landed: Observed = commit_manifest(&fixture, repo.as_path());
    let stderr: String = stderr_without_wait_notices(&landed);
    assert_eq!(landed.code, Some(0), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("not checked"), "{stderr}");
    assert!(stderr.contains("catalog-specifiers"), "{stderr}");
    assert!(stderr.contains("unrecognized subcommand"), "{stderr}");
    assert!(chromapm_started(&fixture), "old chromapm was not started");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:package.json"]),
        LITERAL
    );
    remove_settled(&fixture);
}

/// A `chromapm` that answers an error lets the commit land and names its own reason.
#[test]
fn a_failing_chromapm_lets_the_commit_land_with_one_line() {
    let fixture: Fixture = chromapm_fixture_with(
        "catalog-chromapm-error",
        Some("#!/bin/sh\n: > \"$0.started\"\nprintf '%s\\n' \"chromapm catalog-specifiers: the workspace bytes could not be read\" >&2\nexit 1\n"),
    );
    let repo: PathBuf = configured(&fixture, Some(ERROR_CONFIGURATION), LITERAL);
    let landed: Observed = commit_manifest(&fixture, repo.as_path());
    let stderr: String = stderr_without_wait_notices(&landed);
    assert_eq!(landed.code, Some(0), "{stderr}");
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("not checked"), "{stderr}");
    assert!(
        stderr.contains("the workspace bytes could not be read"),
        "{stderr}"
    );
    assert!(chromapm_started(&fixture), "failing chromapm was not started");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:package.json"]),
        LITERAL
    );
    remove_settled(&fixture);
}
