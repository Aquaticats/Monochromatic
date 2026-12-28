//! What:
//! The controls of a `rustup-toolchain` row whose options ask for its toolchain to be rustup's default toolchain.
//! Why:
//! A terminal,
//! an editor and an agent built with another version than the push checks read rustup's default,
//! so a machine-global row can ask for its toolchain to be that default,
//! an install repairs a different default,
//! `list` reports a different default as drift,
//! and a checkout refuses the option because it must not change a setting of the whole account.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-accounts-default-toolchain.test.ts
//! ```

/// Imports `fs` from `std`,
/// the file system the global scope's plan and lock are written into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Imports `Value` and `Map` from `serde_json`,
/// the JSON value and object the fixture plan is built from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Map, Value } from './json.ts';
/// ```
use serde_json::{
    Map,
    Value,
};

/// Imports `compare` and `project` from the agreement validator,
/// which name a plan and a lock that differ in one option.
use super::agree::{
    compare,
    project,
};
/// Imports `Context` from the toolchain context,
/// the bundle of seams each install and status call borrows.
use super::context::Context;
/// Imports `Host` from the toolchain context,
/// the pretended machine these controls run on.
use super::context::Host;
/// Imports the error type,
/// whose kind the checkout refusal is checked with.
use super::error::{
    ErrorKind,
    ToolchainError,
};
/// Imports the recording fake runner and the table-driven fake network.
use super::fakes::{
    FakeHttp,
    FakeRunner,
};
/// Imports the sample lock,
/// whose Rust row is the one these controls change.
use super::fixtures::sample_lock;
/// Imports `install_tool` from the installer switch,
/// which is what one route's install runs.
use super::install::install_tool;
/// Imports what a lock is,
/// what a plan is,
/// and the readers and writers the fixture shares.
use super::lock::{
    Lock,
    parse_lock,
    render_lock,
};
/// Imports `OsFamily` from the model,
/// which the pretended machine's family is.
use super::model::OsFamily;
/// Imports `Declaration` and `LockedTool` from the model,
/// which hold the row and its option.
use super::model::{
    Declaration,
    LockedTool,
};
/// Imports the lock row encoder and pretty JSON printer,
/// so the fixture plan has the shape this program writes.
use super::model_encode::{
    lock_entry_value,
    render_pretty_json,
};
/// Imports `parse_plan` from the plan reader,
/// which decodes the fixture plan and refuses the checkout's option.
use super::plan::{
    Plan,
    parse_plan,
};
/// Imports `ScopeKind`,
/// `Scope`,
/// `EnvMap` and `global_scope`,
/// which build the disposable machine-global scope.
use super::scope::{
    EnvMap,
    Scope,
    ScopeKind,
    global_scope,
};
/// Imports `run_status`,
/// the read-only report a person reads as `list`.
use super::status_cmd::run_status;
/// Imports `sync_tools`,
/// the install every row of a lock runs through.
use super::sync::sync_tools;

/// The channel the sample Rust row names,
/// which is what `rustup default` is told to set.
const THE_CHANNEL: &str = "nightly-2026-10-30";

/// The host triple a real `rustup` prints after the channel it installed,
/// copied from the capture in
/// `doc/the-answers-of-rustup-default-that-the-account-default-option-reads-2026-12-28.txt`.
const THE_HOST_TRIPLE: &str = "x86_64-unknown-linux-gnu";

/// The line a real `rustup default` prints when the row's toolchain is the default,
/// copied from the capture in
/// `doc/the-answers-of-rustup-default-that-the-account-default-option-reads-2026-12-28.txt`.
fn the_rows_default_answer() -> String {
    return format!("{THE_CHANNEL}-{THE_HOST_TRIPLE} (default)\n");
}

/// The line a real `rustup default` prints when another toolchain is the default,
/// a stand-in whose shape is the same `(default)` line the capture shows for a custom linked toolchain.
fn another_default_answer() -> String {
    return format!("stable-{THE_HOST_TRIPLE} (default)\n");
}

/// What:
/// A disposable machine-global scope with its plan and lock holding only the Rust row.
/// Why:
/// The option belongs to the machine-global scope,
/// and the controls need both files on disk for `list` and `install` to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GlobalRig { scope; env; runner = new FakeRunner(); http = new FakeHttp(); host; lock }
/// ```
struct GlobalRig {
    /// Keeps the disposable directory alive until the rig drops.
    _directory: tempfile::TempDir,
    /// The machine-global scope on disk.
    scope: Scope,
    /// The fake environment naming the disposable home.
    env: EnvMap,
    /// The recording fake runner.
    runner: FakeRunner,
    /// The table-driven fake network.
    http: FakeHttp,
    /// The pretended Linux x64 machine.
    host: Host,
    /// The lock whose only row is the Rust row.
    lock: Lock,
}

/// The sample Rust row with its `rustupDefault` option set as `option` asks.
fn the_rust_row(option: bool) -> LockedTool {
    let mut row: LockedTool = sample_lock()
        .tools
        .into_iter()
        .find(|tool| return tool.declaration.id == "rust")
        .expect("the sample lock holds the Rust row");
    row.declaration.options.rustup_default = option;
    return row;
}

/// A disposable global rig holding that one Rust row.
fn a_global_rig(option: bool) -> GlobalRig {
    let directory: tempfile::TempDir = crate::test_scratch::scratch();
    let home = directory.path().join("home");
    fs::create_dir_all(&home).expect("make the disposable home");
    let env: EnvMap = EnvMap::from_pairs(&[("HOME", home.to_str().expect("utf-8"))]);
    let scope: Scope = global_scope(&env).expect("a machine-global scope");
    fs::create_dir_all(&scope.root).expect("make the global config folder");
    let row: LockedTool = the_rust_row(option);
    let lock: Lock = Lock {
        tools: vec![row.clone()],
    };
    let mut entry: Value = lock_entry_value(&row);
    if let Value::Object(members) = &mut entry {
        members.remove("version");
        members.remove("artifacts");
    }
    let mut tools: Map<String, Value> = Map::new();
    tools.insert(row.declaration.id.clone(), entry);
    let mut document: Map<String, Value> = Map::new();
    document.insert("schemaVersion".to_string(), Value::from(1));
    document.insert("tools".to_string(), Value::Object(tools));
    fs::write(
        &scope.plan_file,
        format!("{}\n", render_pretty_json(&Value::Object(document))),
    )
    .expect("write the global plan");
    fs::write(&scope.lock_file, render_lock(&lock)).expect("write the global lock");
    return GlobalRig {
        _directory: directory,
        scope,
        env,
        runner: FakeRunner::new(),
        http: FakeHttp::new(),
        host: Host {
            platform: "linux-x64".to_string(),
            family: Some(OsFamily::Linux),
            rustup_host: std::cell::RefCell::new(None),
        },
        lock,
    };
}

impl GlobalRig {
    /// A context borrowing this rig's scope,
    /// fakes and lock.
    fn context(&self) -> Context<'_> {
        return Context {
            scope: &self.scope,
            env: &self.env,
            runner: &self.runner,
            http: &self.http,
            host: &self.host,
            tools: &self.lock.tools,
        };
    }

    /// The questions and commands the run started whose line begins with `prefix`.
    fn lines_starting_with(
        &self,
        prefix: &str,
    ) -> Vec<String> {
        let mut matching: Vec<String> = Vec::new();
        for line in self.runner.lines() {
            if line.starts_with(prefix) {
                matching.push(line);
            }
        }
        return matching;
    }
}

/// The path a real `rustup which` prints for this rig's installed channel.
fn the_installed_rustc_path(rig: &GlobalRig) -> String {
    return format!(
        "{}/.rustup/toolchains/{THE_CHANNEL}-{THE_HOST_TRIPLE}/bin/rustc\n",
        rig.scope.home.display()
    );
}

/// The component listing of a toolchain holding every declared component and target.
fn every_declared_part() -> &'static str {
    return "clippy-x86_64-unknown-linux-gnu\nrust-src\nrust-std-x86_64-unknown-linux-gnu\nrust-std-aarch64-linux-android\n";
}

/// Answers the questions a current toolchain's observation asks.
fn answer_the_installed_toolchain(rig: &GlobalRig) {
    rig.runner.answer(
        &format!("rustup which --toolchain {THE_CHANNEL} rustc"),
        &the_installed_rustc_path(rig),
        0,
    );
    rig.runner.answer(
        &format!("rustup component list --installed --toolchain {THE_CHANNEL}"),
        every_declared_part(),
        0,
    );
}

/// What:
/// A row without the option asks rustup nothing about its default toolchain.
/// Why:
/// A person may have chosen their default themselves,
/// so an install of a row that does not ask must not read it or change it.
#[test]
fn the_option_absent_asks_and_sets_no_default_toolchain() {
    let false_plan: &str = "{\"schemaVersion\": 1, \"tools\": {\"rust\": {\"request\": \"rust@nightly\", \"route\": \"rustup-toolchain\", \"packageId\": \"nightly-2026-10-30\", \"bins\": [\"rustc\"], \"options\": {\"rustupDefault\": false}}}}";
    let parsed_false: Plan = parse_plan(ScopeKind::Global, false_plan, "chromapm.plan.jsonc")
        .expect("the global scope reads the switch written false");
    assert!(
        !parsed_false.tools[0].options.rustup_default,
        "the switch false reads as no request to change a default"
    );
    let rig: GlobalRig = a_global_rig(false);
    install_tool(&rig.context(), &rig.lock.tools[0]).expect("the toolchain installs");
    assert!(
        rig.lines_starting_with("rustup default").is_empty(),
        "the row names no option, so no default question is asked: {:?}",
        rig.runner.lines()
    );
}

/// What:
/// A row whose default is already its toolchain is asked once and never told.
/// Why:
/// Reading rustup's answer is the one question the option adds,
/// and telling rustup what it already says would rewrite the account's setting for nothing.
#[test]
fn the_default_already_right_is_asked_and_not_set() {
    let rig: GlobalRig = a_global_rig(true);
    rig.runner
        .answer("rustup default", &the_rows_default_answer(), 0);
    install_tool(&rig.context(), &rig.lock.tools[0]).expect("the toolchain installs");
    let default_lines: Vec<String> = rig.lines_starting_with("rustup default");
    assert_eq!(
        default_lines,
        vec!["rustup default".to_string()],
        "rustup is asked which toolchain is the default and is not told to set it: {:?}",
        rig.runner.lines()
    );
}

/// What:
/// A row whose default is another toolchain gets `rustup default <channel>` after its components are complete.
/// Why:
/// That is how the toolchain a terminal,
/// an editor and an agent read becomes the one the lock pins,
/// and only after the toolchain and its components are finished.
#[test]
fn install_sets_another_default_after_the_toolchain_and_its_components_are_complete() {
    let rig: GlobalRig = a_global_rig(true);
    rig.runner
        .answer("rustup default nightly-2026-10-30", "", 0);
    rig.runner
        .answer("rustup default", &another_default_answer(), 0);
    install_tool(&rig.context(), &rig.lock.tools[0]).expect("the toolchain installs");
    assert_eq!(
        rig.runner.lines(),
        vec![
            format!("rustup toolchain install --no-self-update {THE_CHANNEL}"),
            format!("rustup component add clippy --toolchain {THE_CHANNEL}"),
            format!("rustup component add rust-src --toolchain {THE_CHANNEL}"),
            format!("rustup target add aarch64-linux-android --toolchain {THE_CHANNEL}"),
            "rustup default".to_string(),
            format!("rustup default {THE_CHANNEL}"),
        ],
        "the default is set only after the toolchain and its parts finished"
    );
}

/// What:
/// A machine with no default toolchain configured has the row's toolchain set as its default.
/// Why:
/// The capture in `doc/the-answers-of-rustup-default-that-the-account-default-option-reads-2026-12-28.txt`
/// shows rustup answering `rustup default` with exit 1 and that error when no default is configured;
/// that is a default that is another one,
/// not a question this command could not read.
#[test]
fn install_sets_the_default_when_rustup_has_none() {
    let rig: GlobalRig = a_global_rig(true);
    rig.runner
        .answer("rustup default nightly-2026-10-30", "", 0);
    rig.runner.fail(
        "rustup default",
        "error: no default toolchain is configured",
    );
    install_tool(&rig.context(), &rig.lock.tools[0]).expect("the toolchain installs");
    assert_eq!(
        rig.lines_starting_with("rustup default"),
        vec![
            "rustup default".to_string(),
            format!("rustup default {THE_CHANNEL}"),
        ],
        "no default counts as another one, and the row's toolchain is set"
    );
}

/// What:
/// A refused `rustup default` is reported as that row's failure and leaves the toolchain installed.
/// Why:
/// The install of the toolchain already finished,
/// so the failure is the row's like a component add's failure,
/// the toolchain is not uninstalled,
/// and the report carries rustup's own words.
#[test]
fn a_refused_default_is_the_rows_failure_and_leaves_the_toolchain_installed() {
    let rig: GlobalRig = a_global_rig(true);
    // What: the shape of the failure is the capture's `error: toolchain '<name>' is not installed` line in
    //  `doc/the-answers-of-rustup-default-that-the-account-default-option-reads-2026-12-28.txt`,
    //  with this control's channel in place of the captured name.
    // Why: the line stands for a real rustup refusal, so its spelling comes from that capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rig.runner.fail('rustup default nightly-2026-10-30', "error: toolchain 'nightly-2026-10-30' is not installed");
    // ```
    rig.runner.fail(
        "rustup default nightly-2026-10-30",
        "error: toolchain 'nightly-2026-10-30' is not installed",
    );
    rig.runner
        .answer("rustup default", &another_default_answer(), 0);
    let report = sync_tools(&rig.context(), None);
    let rust_failures: Vec<(String, String)> = report
        .failed
        .iter()
        .filter(|(id, _)| return id == "rust")
        .cloned()
        .collect();
    assert_eq!(rust_failures.len(), 1, "{:?}", report.failed);
    assert!(
        rust_failures[0].1.contains(
            "rustup default failed for rust: error: toolchain 'nightly-2026-10-30' is not installed"
        ),
        "{}",
        rust_failures[0].1
    );
    assert!(
        rig.runner.lines().iter().any(|line| return line
            == &format!("rustup toolchain install --no-self-update {THE_CHANNEL}")),
        "the toolchain was installed before the default failed: {:?}",
        rig.runner.lines()
    );
    assert!(
        rig.lines_starting_with("rustup toolchain uninstall")
            .is_empty(),
        "the failure leaves the toolchain installed: {:?}",
        rig.runner.lines()
    );
    assert!(
        !report.installed.iter().any(|id| return id == "rust"),
        "a row whose default step failed is not counted installed: {report:?}"
    );
}

/// What:
/// A checkout refuses the option with a sentence saying why.
/// Why:
/// A checkout must not change a setting of the whole account,
/// so both its plan and its lock refuse `rustupDefault` and name the field.
#[test]
fn a_checkout_refuses_the_default_option_and_says_why() {
    let plan_text: &str = "{\"schemaVersion\": 1, \"tools\": {\"rust\": {\"request\": \"rust@nightly\", \"route\": \"rustup-toolchain\", \"packageId\": \"nightly-2026-10-30\", \"bins\": [\"rustc\"], \"options\": {\"rustupDefault\": true}}}}";
    let error: ToolchainError = parse_plan(ScopeKind::Repo, plan_text, "chromapm.plan.jsonc")
        .expect_err("a checkout refuses the option");
    assert_eq!(error.kind, ErrorKind::Config);
    assert!(
        error.text().contains("tools.rust.options.rustupDefault"),
        "the refusal names the field: {}",
        error.text()
    );
    assert!(
        error
            .text()
            .contains("a checkout must not change a setting of the whole account"),
        "the refusal says why: {}",
        error.text()
    );
    let rig: GlobalRig = a_global_rig(true);
    let row: LockedTool = rig.lock.tools[0].clone();
    let repo_env: EnvMap = rig.env.clone();
    let repo_scope: Scope =
        super::scope::repo_scope(&rig.scope.root, &repo_env).expect("a checkout scope");
    let repo_context: Context<'_> = Context {
        scope: &repo_scope,
        env: &repo_env,
        runner: &rig.runner,
        http: &rig.http,
        host: &rig.host,
        tools: &rig.lock.tools,
    };
    let install_error: ToolchainError =
        install_tool(&repo_context, &row).expect_err("a checkout refuses to set the default");
    assert!(
        install_error
            .text()
            .contains("a checkout must not change a setting of the whole account"),
        "the install refusal says why: {}",
        install_error.text()
    );
    assert!(
        rig.runner.calls().is_empty(),
        "a refused checkout starts nothing: {:?}",
        rig.runner.lines()
    );
}

/// What:
/// `list` reads a different default as drift of the row,
/// and the next install repairs it.
/// Why:
/// The status line is what a person reads to learn a terminal runs another toolchain,
/// and the install that follows must set the row's toolchain as the default so the next `list` reads `ok`.
#[test]
fn status_reads_a_different_default_as_drift_and_install_repairs_it() {
    let rig: GlobalRig = a_global_rig(true);
    answer_the_installed_toolchain(&rig);
    rig.runner
        .answer("rustup default", &another_default_answer(), 0);
    rig.runner.answer_after(
        "rustup default nightly-2026-10-30",
        "rustup default",
        &the_rows_default_answer(),
        0,
    );
    let before =
        run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("list prints a report");
    assert!(before.drifted, "{}", before.text);
    assert!(
        before.text.lines().any(|line| {
            return line.starts_with("drift   rust ")
                && line.contains("default toolchain")
                && line.contains("stable");
        }),
        "the drift line names the different default: {}",
        before.text
    );
    assert!(
        rig.lines_starting_with("rustup default nightly-2026-10-30")
            .is_empty(),
        "list never sets the default: {:?}",
        rig.runner.lines()
    );
    let installed: super::sync::SyncReport = sync_tools(&rig.context(), None);
    assert!(installed.failed.is_empty(), "{:?}", installed.failed);
    assert_eq!(
        rig.lines_starting_with("rustup default nightly-2026-10-30"),
        vec![format!("rustup default {THE_CHANNEL}")],
        "the install sets the row's toolchain as the default: {:?}",
        rig.runner.lines()
    );
    let after =
        run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("list prints a report");
    assert!(!after.drifted, "{}", after.text);
    assert!(
        after
            .text
            .contains(&format!("ok      rust  {THE_CHANNEL}\n")),
        "the row reads ok once the default is its toolchain: {}",
        after.text
    );
}

/// What:
/// `list` fails with rustup's own text when the answer of `rustup default` is not understood.
/// Why:
/// An answer this command cannot read must never be reported as the row being fine.
#[test]
fn status_errors_with_rustups_text_when_the_default_answer_is_not_understood() {
    let rig: GlobalRig = a_global_rig(true);
    answer_the_installed_toolchain(&rig);
    rig.runner
        .answer("rustup default", "an answer this command cannot read\n", 0);
    let error: ToolchainError = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host)
        .expect_err("an unreadable answer is an error");
    assert!(
        error.text().contains("an answer this command cannot read"),
        "the error carries rustup's text: {}",
        error.text()
    );
    assert!(
        error.text().contains("rustup default"),
        "the error names the question: {}",
        error.text()
    );
}

/// What:
/// The question adds one `rustup` start for a row with the option and none for a row without it.
/// Why:
/// The cursor speed of an install is what a daily run pays,
/// so the new question is counted beside the installs it sits between.
#[test]
fn the_default_question_adds_one_rustup_start_for_a_row_with_the_option() {
    let without: GlobalRig = a_global_rig(false);
    install_tool(&without.context(), &without.lock.tools[0]).expect("the row installs");
    let starts_without: usize = without
        .runner
        .lines()
        .iter()
        .filter(|line| return line.starts_with("rustup "))
        .count();
    let with: GlobalRig = a_global_rig(true);
    with.runner
        .answer("rustup default", &the_rows_default_answer(), 0);
    install_tool(&with.context(), &with.lock.tools[0]).expect("the row installs");
    let rustup_lines: Vec<String> = with.lines_starting_with("rustup ");
    let starts_with: usize = rustup_lines.len();
    assert_eq!(
        starts_with,
        starts_without + 1,
        "the row with the option starts rustup once more: without {starts_without}, with {rustup_lines:?}"
    );
    assert_eq!(
        with.lines_starting_with("rustup default"),
        vec!["rustup default".to_string()],
        "the one added start is the default question"
    );
}

/// What:
/// The lock carries `rustupDefault` like the row's other options,
/// and a plan and a lock that differ in it are named and projected offline.
/// Why:
/// The lock check and the CI install read the option from the lock,
/// and a lock written before the plan asked for it is repaired without a lookup.
#[test]
fn the_lock_carries_the_option_and_names_a_difference_from_the_plan() {
    let rig: GlobalRig = a_global_rig(true);
    let row: LockedTool = rig.lock.tools[0].clone();
    let lock_text: String = render_lock(&rig.lock);
    assert!(
        lock_text.contains("\"rustupDefault\": true"),
        "the lock records the option: {lock_text}"
    );
    let parsed = parse_lock(ScopeKind::Global, &lock_text, "chromapm.lock.json")
        .expect("the lock decodes in the global scope");
    assert!(
        parsed.lock.tools[0].declaration.options.rustup_default,
        "the option reads back from the lock"
    );
    let plan_text: String = fs::read_to_string(&rig.scope.plan_file).expect("the plan is there");
    let plan: Plan =
        parse_plan(ScopeKind::Global, &plan_text, "chromapm.plan.jsonc").expect("the plan reads");
    let mut without_option: LockedTool = row.clone();
    without_option.declaration.options.rustup_default = false;
    let old_lock: Lock = Lock {
        tools: vec![without_option],
    };
    let old_parsed = parse_lock(
        ScopeKind::Global,
        &render_lock(&old_lock),
        "chromapm.lock.json",
    )
    .expect("the old lock reads");
    let disagreement = compare(&plan, &old_parsed);
    assert_eq!(
        disagreement.projection_edits,
        vec![(
            "rust".to_string(),
            vec!["options.rustupDefault".to_string()]
        )],
        "the difference is named like the row's other options"
    );
    assert!(!disagreement.needs_update(), "{disagreement:?}");
    let projected: Lock =
        project(ScopeKind::Global, &plan, &old_parsed.lock).expect("the edit projects offline");
    let projected_declaration: &Declaration = &projected.tools[0].declaration;
    assert!(
        projected_declaration.options.rustup_default,
        "the offline projection carries the plan's option into the lock"
    );
}
