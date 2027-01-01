//! What:
//! Controls that a manager retirement reads the folder record for both scopes,
//! reads it again when the records handed to it do not carry it,
//! and still scans the exposure folder when the install record cannot be read.
//! Why:
//! An account install beside a checkout whose lock still names an install must keep it,
//! an unreadable folder record keeps every install the retirement would judge,
//! and a program no record covers is named even when the record cannot be read.

use std::fs;
use std::os::unix::fs::symlink;

use super::context::{
    Context,
    Host,
};
use super::fakes::Rig;
use super::installed_folders::record_folder;
use super::lock::{
    Lock,
    render_lock,
};
use super::manager_installs::{
    Entry,
    Manager,
    Record,
    record_file,
    write_record,
};
use super::model::Route;
use super::scope::{
    Scope,
    global_scope,
};
use super::sync::run_sync;

/// Writes an empty plan and lock into `scope`.
fn write_an_empty_plan_and_lock(scope: &Scope) {
    fs::create_dir_all(&scope.root).expect("make the scope folder");
    fs::write(&scope.plan_file, "{\"schemaVersion\":1,\"tools\":{}}")
        .expect("write the empty plan");
    let lock: Lock = Lock {
        tools: Vec::new(),
    };
    fs::write(&scope.lock_file, render_lock(&lock)).expect("write the empty lock");
}

/// A recorded pnpm install of `wrangler` 1.2.3 whose row has left `scope`'s lock.
fn a_stale_pnpm_entry(scope: &Scope) -> Entry {
    return Entry {
        id: "npm:wrangler".to_string(),
        scope: scope.root.to_string_lossy().to_string(),
        route: Route::Pnpm,
        manager: Manager::Pnpm,
        package: "wrangler".to_string(),
        version: "1.2.3".to_string(),
        programs: vec!["wrangler".to_string()],
    };
}

/// Answers the pnpm listing with `wrangler` 1.2.3 and the listing after a removal with nothing.
fn pnpm_lists_and_removes(rig: &Rig) {
    rig.runner.answer(
        "pnpm list --global",
        "[{\"dependencies\": {\"wrangler\": {\"version\": \"1.2.3\"}}}]",
        0,
    );
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
}

#[test]
fn an_account_install_keeps_a_version_a_checkout_lock_names() {
    let rig = Rig::new();
    let host = Host::current();
    let global = global_scope(&rig.env).expect("a global scope");
    write_an_empty_plan_and_lock(&global);
    let entry = a_stale_pnpm_entry(&global);
    let mut record: Record = Record::default();
    record.installs.insert(entry.id.clone(), entry);
    let context = Context {
        scope: &global,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &host,
        tools: &[],
    };
    write_record(&context, &record).expect("write the account's record");
    let checkout_lock: &str = "{\"schemaVersion\":1,\"tools\":{\"npm:wrangler\":{\"request\":\"npm:wrangler@1.0.0\",\
                              \"version\":\"1.0.0\",\"route\":\"pnpm\",\"bins\":[\"wrangler\"]}}}";
    fs::write(&rig.scope.lock_file, checkout_lock).expect("write the checkout's older lock");
    record_folder(&global.state_dir, &rig.scope.root, Some(checkout_lock))
        .expect("record the checkout");
    pnpm_lists_and_removes(&rig);

    let report = run_sync(&global, &rig.env, &rig.runner, &rig.http, &host)
        .expect("the account install runs");

    assert_eq!(report.failed, Vec::new(), "{report:?}");
    assert!(
        report.removed_manager_installs.is_empty(),
        "the checkout's lock still names wrangler 1.2.3: {report:?}"
    );
    assert!(
        !rig.runner
            .lines()
            .iter()
            .any(|line| return line.starts_with("pnpm remove")),
        "the manager was never asked to remove it: {:?}",
        rig.runner.lines()
    );
    assert!(
        report
            .manager_installs_left
            .join("\n")
            .contains(&rig.scope.lock_file.display().to_string()),
        "the line names the lock that still asks for it: {report:?}"
    );
    assert!(
        !rig.runner
            .lines()
            .iter()
            .any(|line| return line.starts_with("pnpm ")),
        "the lock already answers, so the manager is never asked: {:?}",
        rig.runner.lines()
    );
    let record_after: String =
        fs::read_to_string(record_file(&context)).expect("the account's record stays readable");
    assert!(
        record_after.contains("npm:wrangler") && record_after.contains("1.2.3"),
        "the record keeps the version the checkout's lock names: {record_after}"
    );
}

#[test]
fn an_account_install_that_cannot_read_the_folder_record_removes_nothing() {
    let rig = Rig::new();
    let host = Host::current();
    let global = global_scope(&rig.env).expect("a global scope");
    write_an_empty_plan_and_lock(&global);
    let entry = a_stale_pnpm_entry(&global);
    let mut record: Record = Record::default();
    record.installs.insert(entry.id.clone(), entry);
    let context = Context {
        scope: &global,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &host,
        tools: &[],
    };
    write_record(&context, &record).expect("write the account's record");
    rig.plant_an_unreadable_folder_record_entry();
    pnpm_lists_and_removes(&rig);

    let report = run_sync(&global, &rig.env, &rig.runner, &rig.http, &host)
        .expect("the account install runs");

    assert_eq!(report.failed, Vec::new(), "{report:?}");
    assert!(
        report.removed_manager_installs.is_empty(),
        "a folder record that cannot be read keeps every judged install: {report:?}"
    );
    assert!(
        !rig.runner
            .lines()
            .iter()
            .any(|line| return line.starts_with("pnpm remove")),
        "the manager was never asked to remove it: {:?}",
        rig.runner.lines()
    );
    assert!(
        report
            .manager_installs_left
            .join("\n")
            .contains("is not a folder record entry this release can read"),
        "the line says which record could not be read: {report:?}"
    );
    assert!(
        !rig.runner
            .lines()
            .iter()
            .any(|line| return line.starts_with("pnpm ")),
        "the unreadable record already stops the plan, so the manager is never asked: {:?}",
        rig.runner.lines()
    );
}

#[test]
fn an_install_whose_record_cannot_be_read_still_names_a_program_no_record_covers() {
    let rig = Rig::new();
    let host = Host::current();
    write_an_empty_plan_and_lock(&rig.scope);
    fs::create_dir_all(&rig.scope.exposure_dir).expect("make the exposure folder");
    let target = rig.scope.toolchain_bin_dir.join("rg");
    symlink(&target, rig.scope.exposure_dir.join("rg")).expect("link one program");
    let file = record_file(&rig.context());
    fs::create_dir_all(file.parent().expect("a parent")).expect("make the record folder");
    fs::write(&file, "{ not a record }").expect("write an unreadable record");

    let report = run_sync(&rig.scope, &rig.env, &rig.runner, &rig.http, &host)
        .expect("the install answers a report");

    assert!(
        report
            .manager_installs_left
            .join("\n")
            .contains("left the program rg at"),
        "the scan still names the program no record covers: {report:?}"
    );
    assert!(
        report.failed.iter().any(|(id, text)| {
            return id == "manager installs"
                && text.contains("is not a record of manager installs");
        }),
        "the unreadable record still fails the run: {:?}",
        report.failed
    );
}
