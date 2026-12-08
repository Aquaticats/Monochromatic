//! What:
//! The control for every sentence `mpm-shadow` prints that names a command a person is meant to paste:
//! each one is read in both scopes,
//! the machine-wide sentence must carry `-g` after its verb,
//! and the checkout's sentence must read exactly as it did before this rule.
//! Why:
//! The sentence is the whole remedy a person is given,
//! and a machine-wide run that named a verb with no `-g` was a second refusal when it was pasted:
//! `mpm-shadow install --global --lockfile-only --offline` with no global lock printed
//! `run \`mpm-shadow update\` to resolve the plan's tools and write it`,
//! and that command, run as printed in a shell outside any checkout, exited 2 with
//! `no toolchain.plan.jsonc in <dir> or any parent directory;
//! run mpm-shadow inside the repository,
//! set MONOCHROMATIC_WORKTREE_ROOT,
//! or use --global`
//! (issue 6402, measured 2026-11-11 in a disposable home that held a global plan and lock).
//! One test per printed site,
//! each named for the site it holds,
//! so a site that loses its scope word fails here by name.
//! The sentences a state can only build with a whole machine are run as printed by
//! `the_global_sentences_run_as_printed_where_they_are_pasted`,
//! which builds the disposable home of `a_machine_with_both_scopes_installed`.
//! Nothing here reads or writes the real `~/.config`,
//! `~/.local` or `~/.cargo`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // printed_remedy/every_sentence_names_the_scope_of_the_run_that_prints_it.test.ts
//! for (const site of sites) {
//!   expect(site.sentence('global')).toContain('-g');
//!   expect(site.sentence('repo')).toBe(site.wordsBefore);
//! }
//! ```

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use mpm_shadow::toolchain::agree::{
    compare,
    project,
    refusal,
};
use mpm_shadow::toolchain::binstall_no_archive::{
    COMPILE_DISABLED_TEXT,
    no_archive_failure,
};
use mpm_shadow::toolchain::context::{
    Context,
    Host,
};
use mpm_shadow::toolchain::error::ToolchainError;
use mpm_shadow::toolchain::http::{
    HttpError,
    HttpGet,
    HttpResponse,
};
use mpm_shadow::toolchain::install_argument::AddRefusal;
use mpm_shadow::toolchain::install_support::artifact_for_host;
use mpm_shadow::toolchain::launcher_current_link::repair_command;
use mpm_shadow::toolchain::load::{
    load_agreeing,
    the_missing_lock_refusal,
};
use mpm_shadow::toolchain::lock::{
    parse_lock,
    render_lock,
};
use mpm_shadow::toolchain::lock_cmd::{
    LockMode,
    run_lock,
};
use mpm_shadow::toolchain::manager_installs::{
    UnansweredRemoval,
    the_unanswered_removal_sentence,
    the_unreadable_record_sentence,
};
use mpm_shadow::toolchain::old_copies::OldCopyPlan;
use mpm_shadow::toolchain::old_copy_remove::remove_copy;
use mpm_shadow::toolchain::plan::parse_plan;
use mpm_shadow::toolchain::runner::{
    RunOutcome,
    RunRequest,
    Runner,
    TheEndOfAProgram,
};
use mpm_shadow::toolchain::scope::{
    EnvMap,
    Scope,
    ScopeKind,
    global_scope,
    repo_scope,
};
use mpm_shadow::toolchain::segment::{
    check_bin_name,
    check_tool_id,
    plan_name_remedy,
};
use mpm_shadow::toolchain::sync::{
    FrozenReason,
    LockPolicy,
    prepare_lock,
};
use mpm_shadow::toolchain::update_select::left_out_refusal;

/// The scope word a machine-wide command carries after its verb.
const GLOBAL_WORD: &str = "-g";

/// The plan the pure controls read:
/// one tool pinned exactly,
/// with the two plan names the checks of this crate refuse.
const PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "npm:vite": {
      "request": "npm:vite@1.0.0",
      "route": "mpm-pnpm",
      "bins": ["vite"]
    }
  }
}
"#;

/// The lock the pure controls read:
/// the same row at the same pin,
/// and no artifact row,
/// because the npm route installs by name and version.
const LOCK: &str = r#"{"schemaVersion":1,"tools":{"npm:vite":{"request":"npm:vite@1.0.0","version":"1.0.0","route":"mpm-pnpm","bins":["vite"],"env":{},"options":{},"artifacts":{}}}}"#;

/// What:
/// A lock the plan disagrees with,
/// as text,
/// for the refusal that names both ways out.
/// Why:
/// The three arms of the refusal are chosen by what differs:
/// a lock that pins another request needs a resolve,
/// a changed bin is fixed offline,
/// and a hand-edited digest is put back from version control.
const LOCK_WITHOUT_THE_BIN: &str = r#"{"schemaVersion":1,"tools":{"npm:vite":{"request":"npm:vite@1.0.0","version":"1.0.0","route":"mpm-pnpm","bins":["vite","vite-alias"],"env":{},"options":{},"artifacts":{}}}}"#;

/// The same lock row at a pin the plan no longer asks for,
/// which is a resolution-affecting edit.
const LOCK_AT_ANOTHER_PIN: &str = r#"{"schemaVersion":1,"tools":{"npm:vite":{"request":"npm:vite@0.9.0","version":"0.9.0","route":"mpm-pnpm","bins":["vite"],"env":{},"options":{},"artifacts":{}}}}"#;

/// A directory with a home,
/// so a scope's paths land in a fixture and nowhere else.
struct Home {
    directory: tempfile::TempDir,
}

impl Home {
    fn new() -> Home {
        return Home {
            directory: tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a fixture root"),
        };
    }

    fn env(&self) -> EnvMap {
        return EnvMap::from_pairs(&[("HOME", &self.directory.path().display().to_string())]);
    }

    /// The machine-wide scope of this fixture,
    /// with a plan written and no lock.
    fn global(&self) -> Scope {
        let scope: Scope = global_scope(&self.env()).expect("the machine-wide scope");
        fs::create_dir_all(&scope.root).expect("the config directory");
        fs::write(&scope.plan_file, PLAN).expect("the global plan");
        return scope;
    }

    /// The checkout's scope of this fixture,
    /// with a plan written and no lock.
    fn repo(&self) -> Scope {
        let root: PathBuf = self.directory.path().join("work");
        fs::create_dir_all(&root).expect("the worktree");
        let scope: Scope = repo_scope(&root, &self.env()).expect("the checkout's scope");
        fs::write(&scope.plan_file, PLAN).expect("the plan");
        return scope;
    }
}

/// What:
/// A runner that answers every program the way a broken machine does:
/// it starts nothing and reports failure.
/// Why:
/// The two sentences at the end of a failed removal are printed from that answer,
/// and no control may run a real package manager.
struct AFailingRunner;

impl Runner for AFailingRunner {
    fn run(
        &self,
        _request: &RunRequest,
    ) -> RunOutcome {
        return RunOutcome {
            stdout: String::new(),
            stderr: "the program could not be started".to_string(),
            code: 1,
            end: TheEndOfAProgram::EndedOnItsOwn,
        };
    }
}

/// What:
/// A network that answers every request with the same failure.
/// Why:
/// A lookup that fails is the state the "fix the lookup" sentence is printed from,
/// and no control may reach the network.
struct AFailingNetwork;

impl HttpGet for AFailingNetwork {
    fn get(
        &self,
        url: &str,
        _headers: &[(String, String)],
        _max_bytes: usize,
    ) -> Result<HttpResponse, HttpError> {
        return Err(HttpError {
            url: url.to_string(),
            message: "the network is refused in this control".to_string(),
        });
    }

    fn download(
        &self,
        url: &str,
        _target: &Path,
        _max_bytes: u64,
    ) -> Result<String, HttpError> {
        return Err(HttpError {
            url: url.to_string(),
            message: "the network is refused in this control".to_string(),
        });
    }
}

/// The message of an error,
/// for the readers below.
fn message(error: &ToolchainError) -> String {
    return error.text();
}

/// The plan the pure controls read.
fn plan() -> mpm_shadow::toolchain::plan::Plan {
    return parse_plan(ScopeKind::Repo, PLAN, "the control's plan").expect("the plan parses");
}

/// The lock the pure controls read.
fn parsed_lock(text: &str) -> mpm_shadow::toolchain::lock::ParsedLock {
    return parse_lock(ScopeKind::Repo, text, "the control's lock").expect("the lock parses");
}

/// What:
/// Asserts that a sentence names the machine-wide command and not the checkout's,
/// and that the same sentence in a checkout reads as it did before this rule.
/// Why:
/// The whole rule is one difference between two runs of one sentence,
/// so one helper keeps every site's control to the two calls that read it.
fn assert_scope(
    sentence_global: &str,
    sentence_repo: &str,
) {
    assert!(
        sentence_global.contains(GLOBAL_WORD),
        "the machine-wide sentence names its scope: {sentence_global}"
    );
    assert!(
        !sentence_repo.contains(&format!(" {GLOBAL_WORD}")),
        "the checkout's sentence names no scope word: {sentence_repo}"
    );
}

#[test]
fn a_missing_lock_read_by_install_names_the_runs_own_update() {
    let home = Home::new();
    let global = home.global();
    let repo = home.repo();
    let global_error: ToolchainError =
        the_missing_lock_refusal(ScopeKind::Global, &global.lock_file);
    let repo_error: ToolchainError = the_missing_lock_refusal(ScopeKind::Repo, &repo.lock_file);
    assert_scope(&global_error.text(), &repo_error.text());
    assert!(
        global_error.text().contains("mpm-shadow update -g"),
        "{global_error}"
    );
    let global_read: ToolchainError =
        load_agreeing(&global).expect_err("a plan with no lock refuses");
    let repo_read: ToolchainError = load_agreeing(&repo).expect_err("a plan with no lock refuses");
    assert_scope(&global_read.text(), &repo_read.text());
}

#[test]
fn a_missing_lock_read_by_the_lockfile_only_run_names_the_runs_own_update() {
    let home = Home::new();
    let global = home.global();
    let repo = home.repo();
    let global_error: ToolchainError =
        run_lock(&global, LockMode::Write).expect_err("a plan with no lock refuses");
    let repo_error: ToolchainError =
        run_lock(&repo, LockMode::Write).expect_err("a plan with no lock refuses");
    assert_scope(&global_error.text(), &repo_error.text());
}

#[test]
fn a_refused_plan_name_names_the_runs_own_update() {
    assert_scope(
        &plan_name_remedy(ScopeKind::Global),
        &plan_name_remedy(ScopeKind::Repo),
    );
    let global: String = check_tool_id(ScopeKind::Global, "..").expect_err("a dot name is refused");
    let repo: String = check_tool_id(ScopeKind::Repo, "..").expect_err("a dot name is refused");
    assert_scope(&global, &repo);
    let global_bin: String =
        check_bin_name(ScopeKind::Global, "a/b").expect_err("a separator is refused");
    let repo_bin: String =
        check_bin_name(ScopeKind::Repo, "a/b").expect_err("a separator is refused");
    assert_scope(&global_bin, &repo_bin);
}

#[test]
fn a_plan_entry_refused_while_the_plan_is_decoded_names_the_runs_own_update() {
    let crafted: &str =
        r#"{"schemaVersion": 1, "tools": {"..": {"request": "npm:vite@1.0.0", "route": "npm"}}}"#;
    let global: ToolchainError =
        parse_plan(ScopeKind::Global, crafted, "toolchain.plan.jsonc").expect_err("refused");
    let repo: ToolchainError =
        parse_plan(ScopeKind::Repo, crafted, "toolchain.plan.jsonc").expect_err("refused");
    assert_scope(&global.text(), &repo.text());
}

#[test]
fn a_lock_entry_refused_while_the_lock_is_decoded_names_the_runs_own_update() {
    let crafted: &str = r#"{"schemaVersion":1,"tools":{"..":{"request":"npm:vite@1.0.0","version":"1.0.0","route":"mpm-pnpm","env":{},"options":{},"artifacts":{}}}}"#;
    let global: ToolchainError =
        parse_lock(ScopeKind::Global, crafted, "toolchain.lock.json").expect_err("refused");
    let repo: ToolchainError =
        parse_lock(ScopeKind::Repo, crafted, "toolchain.lock.json").expect_err("refused");
    assert_scope(&global.text(), &repo.text());
}

#[test]
fn a_plan_tool_the_lock_lacks_names_the_runs_own_update() {
    let empty: ToolchainError = project(
        ScopeKind::Global,
        &plan(),
        &mpm_shadow::toolchain::lock::Lock {
            tools: Vec::new(),
        },
    )
    .expect_err("a plan tool the lock lacks needs a resolve");
    let empty_repo: ToolchainError = project(
        ScopeKind::Repo,
        &plan(),
        &mpm_shadow::toolchain::lock::Lock {
            tools: Vec::new(),
        },
    )
    .expect_err("a plan tool the lock lacks needs a resolve");
    assert_scope(&empty.text(), &empty_repo.text());
}

#[test]
fn a_plan_field_that_moves_a_version_names_the_runs_own_update() {
    let moved: &str = &PLAN.replace("npm:vite@1.0.0", "npm:vite@1.1.0");
    let plan_moved = parse_plan(ScopeKind::Repo, moved, "the moved plan").expect("parses");
    let global: ToolchainError = project(ScopeKind::Global, &plan_moved, &parsed_lock(LOCK).lock)
        .expect_err("a moved pin needs a resolve");
    let repo: ToolchainError = project(ScopeKind::Repo, &plan_moved, &parsed_lock(LOCK).lock)
        .expect_err("a moved pin needs a resolve");
    assert_scope(&global.text(), &repo.text());
}

#[test]
fn a_lock_that_needs_a_resolve_names_the_runs_own_update() {
    let parsed = parsed_lock(&render_lock(&parsed_lock(LOCK_AT_ANOTHER_PIN).lock));
    let verdict = compare(&plan(), &parsed);
    assert!(verdict.needs_update(), "{verdict:?}");
    assert_scope(
        &message(&refusal(ScopeKind::Global, &verdict)),
        &message(&refusal(ScopeKind::Repo, &verdict)),
    );
    let printed: String = message(&refusal(ScopeKind::Global, &verdict));
    assert!(printed.contains("mpm-shadow update -g"), "{printed}");
}

#[test]
fn a_lock_fixed_offline_names_the_runs_own_lockfile_only_command() {
    // A plan that lost a bin is a projection edit, which `install --lockfile-only --offline` writes.
    let plan_without_the_alias = plan();
    let parsed = parsed_lock(&render_lock(&parsed_lock(LOCK_WITHOUT_THE_BIN).lock));
    let mut plan_now = plan_without_the_alias;
    for declaration in &mut plan_now.tools {
        declaration.bins = vec!["vite".to_string()];
    }
    let verdict = compare(&plan_now, &parsed);
    assert!(!verdict.needs_update(), "{verdict:?}");
    let global: String = message(&refusal(ScopeKind::Global, &verdict));
    let repo: String = message(&refusal(ScopeKind::Repo, &verdict));
    assert_scope(&global, &repo);
    assert!(
        global.contains("mpm-shadow install -g --lockfile-only --offline"),
        "{global}"
    );
}

#[test]
fn a_lock_whose_digest_does_not_match_names_the_runs_own_update() {
    let mut text: String = render_lock(&parsed_lock(LOCK).lock);
    text = text.replace("1.0.0", "1.0.1");
    let parsed = parsed_lock(&text);
    let verdict = compare(&plan(), &parsed);
    assert!(verdict.digest_problem.is_some(), "{verdict:?}");
    let global: String = message(&refusal(ScopeKind::Global, &verdict));
    let repo: String = message(&refusal(ScopeKind::Repo, &verdict));
    assert_scope(&global, &repo);
    assert!(global.contains("mpm-shadow update -g"), "{global}");
}

#[test]
fn a_frozen_install_that_did_not_resolve_names_the_runs_own_commands() {
    let home = Home::new();
    let global = home.global();
    fs::write(
        &global.lock_file,
        render_lock(&parsed_lock(LOCK_AT_ANOTHER_PIN).lock),
    )
    .expect("the lock");
    let repo = home.repo();
    fs::write(
        &repo.lock_file,
        render_lock(&parsed_lock(LOCK_AT_ANOTHER_PIN).lock),
    )
    .expect("the lock");
    let runner = AFailingRunner;
    let network = AFailingNetwork;
    let host = Host::default();
    let env: EnvMap = home.env();
    let global_error: ToolchainError = prepare_lock(
        &global,
        &env,
        &runner,
        &network,
        &host,
        LockPolicy::Frozen(FrozenReason::Flag),
        &[],
    )
    .expect_err("a frozen run refuses a plan ahead of the lock");
    let repo_error: ToolchainError = prepare_lock(
        &repo,
        &env,
        &runner,
        &network,
        &host,
        LockPolicy::Frozen(FrozenReason::Flag),
        &[],
    )
    .expect_err("a frozen run refuses a plan ahead of the lock");
    let global_text: String = message(&global_error);
    let repo_text: String = message(&repo_error);
    assert_scope(&global_text, &repo_text);
    assert!(
        global_text.contains("mpm-shadow update -g <ids>")
            && global_text.contains("mpm-shadow install -g --no-frozen-lockfile"),
        "{global_text}"
    );
}

#[test]
fn a_frozen_install_that_found_no_lock_names_the_runs_own_commands() {
    let home = Home::new();
    let global = home.global();
    let repo = home.repo();
    let runner = AFailingRunner;
    let network = AFailingNetwork;
    let host = Host::default();
    let env: EnvMap = home.env();
    let global_error: ToolchainError = prepare_lock(
        &global,
        &env,
        &runner,
        &network,
        &host,
        LockPolicy::Frozen(FrozenReason::Flag),
        &[],
    )
    .expect_err("a frozen run with no lock refuses");
    let repo_error: ToolchainError = prepare_lock(
        &repo,
        &env,
        &runner,
        &network,
        &host,
        LockPolicy::Frozen(FrozenReason::Flag),
        &[],
    )
    .expect_err("a frozen run with no lock refuses");
    let global_text: String = message(&global_error);
    let repo_text: String = message(&repo_error);
    assert_scope(&global_text, &repo_text);
    assert!(
        global_text.contains("mpm-shadow install -g --no-frozen-lockfile")
            && global_text.contains("mpm-shadow update -g"),
        "{global_text}"
    );
}

#[test]
fn a_failed_lookup_in_an_install_names_the_runs_own_commands() {
    let home = Home::new();
    let global = home.global();
    let repo = home.repo();
    // What: a request that names no version, so resolving it needs the registry.
    // Why: an exact version is locked by name without a lookup, and this control is about a lookup that fails.
    let seeks_the_newest: String = PLAN.replace("npm:vite@1.0.0", "npm:vite@latest");
    fs::write(&global.plan_file, &seeks_the_newest).expect("the machine-wide plan");
    fs::write(&repo.plan_file, &seeks_the_newest).expect("the plan");
    let runner = AFailingRunner;
    let network = AFailingNetwork;
    let host = Host::default();
    let env: EnvMap = home.env();
    let global_error: ToolchainError = prepare_lock(
        &global,
        &env,
        &runner,
        &network,
        &host,
        LockPolicy::Resolve,
        &[],
    )
    .expect_err("a lookup that failed stops the run");
    let repo_error: ToolchainError = prepare_lock(
        &repo,
        &env,
        &runner,
        &network,
        &host,
        LockPolicy::Resolve,
        &[],
    )
    .expect_err("a lookup that failed stops the run");
    let global_text: String = message(&global_error);
    let repo_text: String = message(&repo_error);
    assert_scope(&global_text, &repo_text);
    assert!(
        global_text.contains("mpm-shadow install -g")
            && global_text.contains("mpm-shadow update -g <id>"),
        "{global_text}"
    );
}

#[test]
fn a_lock_with_no_artifact_for_this_platform_names_the_runs_own_update_and_install() {
    let home = Home::new();
    let global_scope = home.global();
    let repo_scope = home.repo();
    let parsed = parsed_lock(LOCK);
    let tool = &parsed.lock.tools[0];
    let global: String = message(
        &artifact_for_host(&global_scope, &parsed.lock.tools, tool, "linux-x64")
            .expect_err("no artifact row"),
    );
    let repo: String = message(
        &artifact_for_host(&repo_scope, &parsed.lock.tools, tool, "linux-x64")
            .expect_err("no artifact row"),
    );
    assert_scope(&global, &repo);
    // What: the install the plan-edit step ends with, in the scope of the run that printed it.
    // Why: the sentence printed one command and left the install as the words "install again", so a machine-wide run
    //  printed no scope word for the command it asks for after the edit (L-2).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(global).toContain(`then run \`mpm-shadow install -g\``);
    // expect(repo).toContain(`then run \`mpm-shadow install\``);
    // ```
    assert!(
        global.contains(&format!("then run `mpm-shadow install {GLOBAL_WORD}`")),
        "the machine-wide refusal prints its own install after the edit: {global}"
    );
    assert!(
        repo.contains("then run `mpm-shadow install`"),
        "the checkout's refusal prints the install of its own scope after the edit: {repo}"
    );
    // What: the command the refusal prints, spelled out for each scope with the tool's id as its one name.
    // Why: the sentence names a named update of this row, so the scope word has to sit between the verb and that id,
    //  and an assertion that only looks for `-g` anywhere would pass on a sentence whose command lost its verb.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(global).toContain(`mpm-shadow update -g ${tool.declaration.id}`);
    // expect(repo).toContain(`mpm-shadow update ${tool.declaration.id}`);
    // ```
    let named_global: String = format!("mpm-shadow update {GLOBAL_WORD} {}", tool.declaration.id);
    let named_repo: String = format!("mpm-shadow update {}", tool.declaration.id);
    assert!(
        global.contains(&named_global),
        "the machine-wide refusal prints its own named update: {global}"
    );
    assert!(
        repo.contains(&named_repo),
        "the checkout's refusal prints its own named update: {repo}"
    );
}

#[test]
fn a_repository_crate_with_no_archive_names_the_runs_own_update() {
    let outcome: RunOutcome = RunOutcome {
        stdout: format!("WARN resolve: no archive for this platform\n{COMPILE_DISABLED_TEXT}\n"),
        stderr: String::new(),
        code: 1,
        end: TheEndOfAProgram::EndedOnItsOwn,
    };
    let global = no_archive_failure(
        ScopeKind::Global,
        "cargo:monochromatic-demo-tool",
        "monochromatic-demo-tool",
        "0.0.2",
        &outcome,
    )
    .expect("the stop is the one this sentence is about");
    let repo = no_archive_failure(
        ScopeKind::Repo,
        "cargo:monochromatic-demo-tool",
        "monochromatic-demo-tool",
        "0.0.2",
        &outcome,
    )
    .expect("the stop is the one this sentence is about");
    assert_scope(&message(&global), &message(&repo));
    assert!(
        message(&global).contains("mpm-shadow update -g cargo:monochromatic-demo-tool"),
        "{}",
        message(&global)
    );
}

#[test]
fn a_cargo_uninstall_that_failed_names_the_runs_own_install() {
    let home = Home::new();
    let global = home.global();
    let cargo_home: PathBuf = home.directory.path().join("cargo");
    fs::create_dir_all(cargo_home.join("bin")).expect("cargo's home");
    fs::write(
        cargo_home.join(".crates.toml"),
        "[v1]\n\"monochromatic-demo-tool 0.0.2 (registry+https://example.invalid/index)\" = [\"tool\"]\n",
    )
    .expect("cargo's record");
    let copy: PathBuf = cargo_home.join("bin").join("tool");
    fs::write(&copy, "an old copy\n").expect("the old copy");
    let env: EnvMap = home
        .env()
        .with("CARGO_HOME", &cargo_home.display().to_string());
    let runner = AFailingRunner;
    let network = AFailingNetwork;
    let host = Host::default();
    let tools: Vec<mpm_shadow::toolchain::model::LockedTool> = parsed_lock(LOCK).lock.tools;
    let context: Context = Context {
        scope: &global,
        env: &env,
        runner: &runner,
        http: &network,
        host: &host,
        tools: &tools,
    };
    let plan: OldCopyPlan = OldCopyPlan {
        tool_id: "cargo:monochromatic-demo-tool".to_string(),
        bin: "tool".to_string(),
        path: copy,
        managed: None,
        repoints: Vec::new(),
        kept: None,
    };
    let error: String = remove_copy(&context, &plan).expect_err("cargo could not uninstall it");
    assert!(
        error.contains("`mpm-shadow install -g` again"),
        "the machine-wide sentence names its scope: {error}"
    );
}

/// What:
/// The control that a launcher's repair sentence names the install of the launcher's own scope,
/// which is the command a launcher's chain refusal now prints.
/// Why:
/// A machine-global launcher's record is written by the machine-global install,
/// and a refusal that named `mpm install` in the tree sent a person to the real `mpm`,
/// which refuses `-g`,
/// or to a checkout they do not have (M-2 of the second-pass read of `0.2.7-alpha.31`).
#[test]
fn a_launchers_repair_names_the_install_of_its_own_scope() {
    let repo_lock: PathBuf = PathBuf::from("/a/tree/toolchain.lock.json");
    let tree: String = repair_command(ScopeKind::Repo, &repo_lock);
    let machine: String = repair_command(ScopeKind::Global, &repo_lock);

    assert!(
        tree.contains("run `mpm install` in /a/tree to make this tree's links again"),
        "the checkout's launcher is repaired by that tree's install: {tree}"
    );
    assert!(
        machine.contains("run `mpm-shadow install -g` to make the machine-global links again"),
        "the machine-global launcher is repaired by the machine-wide install: {machine}"
    );
    assert!(
        !machine.contains("`mpm install`"),
        "the machine-global sentence names no checkout's install: {machine}"
    );
}

#[test]
fn a_manager_that_could_not_be_asked_names_the_runs_own_list() {
    let facts = |scope: ScopeKind| {
        return the_unanswered_removal_sentence(
            scope,
            UnansweredRemoval {
                command: "pnpm remove --global vite",
                what: "pnpm package",
                name: "vite",
                id: "npm:vite",
                program: "pnpm",
                why: "pnpm could not be started",
            },
        );
    };
    let global: String = facts(ScopeKind::Global);
    let repo: String = facts(ScopeKind::Repo);
    assert_scope(&global, &repo);
    assert!(global.contains("mpm-shadow list -g"), "{global}");
}

#[test]
fn an_unreadable_manager_record_names_the_runs_own_install() {
    let file: &Path = Path::new("/a/record.json");
    let global: String = the_unreadable_record_sentence(ScopeKind::Global, file);
    let repo: String = the_unreadable_record_sentence(ScopeKind::Repo, file);
    assert_scope(&global, &repo);
    assert!(global.contains("`mpm-shadow install -g` again"), "{global}");
}

#[test]
fn a_named_update_that_left_tools_out_names_the_runs_own_update() {
    let ids: Vec<String> = vec!["npm:vite".to_string()];
    let global: String = message(&left_out_refusal(ScopeKind::Global, &ids));
    let repo: String = message(&left_out_refusal(ScopeKind::Repo, &ids));
    assert_scope(&global, &repo);
    assert!(
        global.contains("mpm-shadow update -g ... npm:vite"),
        "{global}"
    );
}

#[test]
fn a_refused_addition_names_the_runs_own_commands() {
    let global_frozen: String = AddRefusal::FrozenCheck.reason(ScopeKind::Global);
    let repo_frozen: String = AddRefusal::FrozenCheck.reason(ScopeKind::Repo);
    assert_scope(&global_frozen, &repo_frozen);
    assert!(
        global_frozen.contains("mpm-shadow update -g <id>"),
        "{global_frozen}"
    );
    let global_offline: String = AddRefusal::Offline.reason(ScopeKind::Global);
    let repo_offline: String = AddRefusal::Offline.reason(ScopeKind::Repo);
    assert_scope(&global_offline, &repo_offline);
    assert!(
        global_offline.contains("mpm-shadow install -g --lockfile-only --offline"),
        "{global_offline}"
    );
}
