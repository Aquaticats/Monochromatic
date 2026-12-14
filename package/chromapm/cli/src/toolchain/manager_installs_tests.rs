//! Unit tests of the record of manager installs,
//! of the retirement that takes a recorded install away when its row leaves the lock,
//! and of the sentences about programs a manager placed that no record names.
//! One test per control:
//! the tool's own install leaves with its row,
//! a same-named package the tool did not install stays,
//! and a removal the manager refuses is reported and tried again by the next run.

use std::fs;
use std::path::PathBuf;

use super::context::{
    Context,
    Host,
};
use super::fakes::Rig;
use super::manager_installs::{
    Entry,
    HeldRecord,
    Manager,
    ManagerAnswer,
    Record,
    ThisRun,
    ask_the_manager,
    leftovers,
    leftovers_nothing_records,
    plan_the_retirement,
    read_record,
    record_an_install,
    record_file,
    retire_with,
    the_removal_sentence,
    write_record,
};
use super::model::Route;
use super::scope::ScopeKind;
use super::status_cmd::run_status;

/// What a context with no lock at all looks like:
/// every recorded install is one no row asks for,
/// which is the state a row leaves behind.
/// The scope's lock file is rewritten to hold no row too,
/// because the plan reads the known locks from disk and a file that still named the sample rows would answer that
/// another scope wants every one of them.
fn without_a_lock<'a>(
    rig: &'a Rig,
    host: &'a Host,
) -> Context<'a> {
    write_lock_file(rig, &[]);
    return Context {
        scope: &rig.scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host,
        tools: &[],
    };
}

/// The scope's lock file rewritten to hold only the tools `ids` name.
fn write_lock_file(
    rig: &Rig,
    ids: &[&str],
) {
    let mut tools: Vec<super::model::LockedTool> = Vec::new();
    for id in ids {
        tools.push(rig.tool(id));
    }
    let lock: super::lock::Lock = super::lock::Lock {
        tools,
    };
    std::fs::write(&rig.scope.lock_file, super::lock::render_lock(&lock))
        .expect("the lock file is written");
}

/// What:
/// The manager questions a run asked,
/// in order.
/// Why:
/// Every stale entry also costs one `git worktree list`,
/// which is what the known locks are found by,
/// and a test about managers should count the managers' own calls.
fn questions_asked(rig: &Rig) -> Vec<String> {
    return rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return !line.starts_with("git -C "))
        .collect();
}

/// A recorded install of `id` in this rig's scope.
fn an_entry(
    rig: &Rig,
    id: &str,
    route: Route,
    manager: Manager,
    package: &str,
    version: &str,
    programs: &[&str],
) -> Entry {
    let mut named: Vec<String> = Vec::new();
    for program in programs {
        named.push((*program).to_string());
    }
    return Entry {
        id: id.to_string(),
        scope: rig.scope.root.to_string_lossy().to_string(),
        route,
        manager,
        package: package.to_string(),
        version: version.to_string(),
        programs: named,
    };
}

/// Writes one record holding `entries`,
/// keyed by id.
fn plant_a_record(
    rig: &Rig,
    entries: &[Entry],
) {
    let mut record: Record = Record::default();
    for entry in entries {
        record.installs.insert(entry.id.clone(), entry.clone());
    }
    write_record(&rig.context(), &record).expect("the record is written");
}

/// The record as it stands on disk.
fn the_record_on_disk(rig: &Rig) -> Record {
    let (record, unreadable): (Record, Option<String>) =
        read_record(ScopeKind::Repo, &record_file(&rig.context()));
    assert_eq!(unreadable, None, "the record is readable");
    return record;
}

/// The installs of the record on disk,
/// which most controls are about.
fn installs_on_disk(rig: &Rig) -> std::collections::BTreeMap<String, Entry> {
    return the_record_on_disk(rig).installs;
}

/// The rig's record as the one record file a run reads.
fn the_held_record(rig: &Rig) -> Vec<HeldRecord> {
    return vec![HeldRecord {
        file: record_file(&rig.context()),
        root: rig.scope.root.clone(),
        record: the_record_on_disk(rig),
    }];
}

/// What:
/// The scope's lock file rewritten to hold exactly `tools`.
/// Why:
/// A control about a row that moved needs the lock on disk to ask for the install the row names now,
/// or the known locks would answer for the version it left and the entry would never be judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheLockHolding(rig: Rig, tools: LockedTool[]): void
/// ```
fn write_the_lock_holding(
    rig: &Rig,
    tools: &[super::model::LockedTool],
) {
    let lock: super::lock::Lock = super::lock::Lock {
        tools: tools.to_vec(),
    };
    std::fs::write(&rig.scope.lock_file, super::lock::render_lock(&lock))
        .expect("the lock file is written");
}

/// What:
/// The shape of an install run whose own locks and rows were all removed by the caller's fixture.
/// Why:
/// Most controls here ask what a record that no lock names leaves behind,
/// and none of them is about a row this run installed,
/// so an empty list of installs is what a run that installed nothing passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anInstallRunNobodyFailed(): ThisRun { return { installed: [], failed: [] }; }
/// ```
fn an_install_run_nobody_failed() -> ThisRun<'static> {
    return ThisRun {
        installed: &[],
        failed: &[],
    };
}

/// What:
/// The shape of an install run whose rows `failed` names did not install.
/// Why:
/// The failed list is what keeps an install that its row still asks for,
/// and it travels with the installs the run made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anInstallRunWithFailures(failed: string[]): ThisRun { return { installed: [], failed }; }
/// ```
fn an_install_run_with_failures(failed: &[String]) -> ThisRun<'_> {
    return ThisRun {
        installed: &[],
        failed,
    };
}

/// What `pnpm list --global --depth=0 --json` prints for one package at one version.
fn a_pnpm_listing(
    package: &str,
    version: &str,
) -> String {
    return format!("[{{\"dependencies\": {{\"{package}\": {{\"version\": \"{version}\"}}}}}}]");
}

#[test]
fn every_manager_has_a_name_that_reads_back() {
    for (manager, name) in super::manager_installs::MANAGER_NAMES {
        assert_eq!(Manager::parse(name), Some(manager), "{name}");
        assert_eq!(manager.as_str(), name);
    }
    assert_eq!(Manager::parse("cargo"), None);
}

#[test]
fn only_the_routes_a_manager_installs_are_recorded() {
    let rig = Rig::new();
    // An npm row, a uv row, a rustup row and a bin-sourced row: one entry each.
    for (id, manager, route) in [
        ("npm:wrangler", Manager::Pnpm, Route::Pnpm),
        ("pipx:slopo", Manager::Uv, Route::Uv),
        ("rust", Manager::Rustup, Route::RustupToolchain),
        ("pnpm", Manager::Bin, Route::BinSourced),
    ] {
        record_an_install(&rig.context(), &rig.tool(id)).expect("recorded");
        let entry = installs_on_disk(&rig).get(id).cloned().expect(id);
        assert_eq!(entry.manager, manager, "{id}");
        assert_eq!(entry.route, route, "{id}");
    }
    assert_eq!(
        installs_on_disk(&rig).len(),
        4,
        "an archive or cargo row is not a manager install"
    );
    // An archive row's payload is a directory this tool made, which `store prune` decides about.
    record_an_install(&rig.context(), &rig.tool("node")).expect("nothing to record");
    assert!(!installs_on_disk(&rig).contains_key("node"));
}

#[test]
fn the_entry_names_the_package_the_channel_and_the_programs() {
    let rig = Rig::new();
    record_an_install(&rig.context(), &rig.tool("npm:wrangler")).expect("recorded");
    record_an_install(&rig.context(), &rig.tool("rust")).expect("recorded");
    record_an_install(&rig.context(), &rig.tool("pnpm")).expect("recorded");
    let record: Record = the_record_on_disk(&rig);
    let wrangler: &Entry = record.installs.get("npm:wrangler").expect("npm:wrangler");
    assert_eq!(wrangler.package, "wrangler");
    assert_eq!(wrangler.version, "1.2.3");
    assert_eq!(wrangler.programs, vec!["wrangler".to_string()]);
    let rust: &Entry = record.installs.get("rust").expect("rust");
    assert_eq!(rust.package, "nightly-2026-10-30");
    let bin: &Entry = record.installs.get("pnpm").expect("pnpm");
    assert_eq!(
        bin.programs,
        vec!["pnpm".to_string()],
        "a declared alias is a link in the farm, not a program the bin CLI installed"
    );
}

#[test]
fn a_later_install_of_the_same_row_keeps_one_entry_at_the_new_version() {
    let rig = Rig::new();
    record_an_install(&rig.context(), &rig.tool("npm:wrangler")).expect("recorded");
    let mut tool = rig.tool("npm:wrangler");
    tool.version = "1.3.0".to_string();
    record_an_install(&rig.context(), &tool).expect("recorded");
    let record: Record = the_record_on_disk(&rig);
    assert_eq!(record.installs.len(), 1);
    assert_eq!(record.installs["npm:wrangler"].version, "1.3.0");
}

#[test]
fn each_route_is_removed_with_its_own_managers_command() {
    let routes: [(&dyn Fn(&Rig) -> Entry, &str); 4] = [
        (
            &|rig| {
                return an_entry(
                    rig,
                    "npm:wrangler",
                    Route::Pnpm,
                    Manager::Pnpm,
                    "wrangler",
                    "1.2.3",
                    &["wrangler"],
                );
            },
            "remove --global wrangler",
        ),
        (
            &|rig| {
                return an_entry(
                    rig,
                    "pipx:slopo",
                    Route::Uv,
                    Manager::Uv,
                    "slopo",
                    "1.2.3",
                    &["slopo"],
                );
            },
            "tool uninstall slopo",
        ),
        // A channel that is not a dated nightly: that one's retirement belongs to `cargo-shadow lean`, and the
        // control for it is `a_dated_nightly_is_left_to_cargo_shadow_lean`.
        (
            &|rig| {
                return an_entry(
                    rig,
                    "rust",
                    Route::RustupToolchain,
                    Manager::Rustup,
                    "1.85.0",
                    "1.85.0",
                    &["rustc"],
                );
            },
            "toolchain uninstall 1.85.0",
        ),
        (
            &|rig| {
                return an_entry(
                    rig,
                    "ripgrep",
                    Route::BinSourced,
                    Manager::Bin,
                    "",
                    "14.1.0",
                    &["rg"],
                );
                // The `bin` CLI is given each program by the full path of the file it installed, so this is the
                // argument that must appear: a bare name is refused by `bin`'s own name resolution while the
                // exposure link still stands. See `a_bin_removal_names_each_program_the_row_declared`.
            },
            "/bin/rg",
        ),
    ];
    for (entry_of, command) in routes {
        // What: a rig of its own for each route, because the fake runner answers from the first rule that matches.
        // Why: one rig carrying four routes would let an earlier route's listing answer a later route's read-back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [entryOf, command] of routes) { const rig = Rig.new(); ... }
        // ```
        let rig = Rig::new();
        let host = Host::current();
        rig.install_binary("pnpm", "pnpm");
        rig.install_binary("uv", "uv");
        rig.install_binary("bin", "bin");
        let entry: Entry = entry_of(&rig);
        plant_a_record(&rig, std::slice::from_ref(&entry));
        // The removal is read back afterwards, so every listing answers as the manager would once the install went,
        // and names the install before it does.
        rig.runner
            .answer_after("uv tool uninstall", "uv tool list", "", 0);
        rig.runner
            .answer("uv tool list", "slopo v1.2.3\n- slopo\n", 0);
        rig.runner
            .answer_after("rustup toolchain uninstall", "rustup toolchain list", "", 0);
        rig.runner
            .answer("rustup toolchain list", &a_rustup_listing(&["1.85.0"]), 0);
        rig.runner.answer("rustup show", THE_HOST_TUPLE_PRINTED, 0);
        rig.runner.answer_after("bin remove", "bin list", "", 0);
        rig.runner.answer(
            "bin list",
            "/somewhere/rg  14.1.0  https://example.test  ok\n",
            0,
        );
        rig.runner.answer_after(
            "pnpm remove",
            "pnpm list --global",
            "[{\"dependencies\": {}}]",
            0,
        );
        rig.runner.answer(
            "pnpm list --global",
            a_pnpm_listing("wrangler", "1.2.3").as_str(),
            0,
        );
        let retirement = retire_with(
            &without_a_lock(&rig, &host),
            false,
            Some(an_install_run_nobody_failed()),
            &[],
        )
        .expect("a plan");
        assert_eq!(retirement.failed, Vec::new(), "{}", entry.id);
        assert_eq!(retirement.removed.len(), 1, "{}", entry.id);
        assert!(
            rig.runner
                .lines()
                .iter()
                .any(|line| return line.contains(command)),
            "{}: the route's own command `{command}` is one of ${:?}",
            entry.id,
            rig.runner.lines()
        );
        assert!(installs_on_disk(&rig).is_empty(), "{}", entry.id);
    }
}

#[test]
fn the_removal_sentence_names_what_left_the_version_and_the_row() {
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    assert_eq!(
        the_removal_sentence(&entry, true),
        "removed the pnpm package wrangler 1.2.3 (it was installed for the row npm:wrangler, which no row of the lock declares any more)"
    );
    assert_eq!(
        the_removal_sentence(&entry, false),
        "would remove the pnpm package wrangler 1.2.3 (it was installed for the row npm:wrangler, which no row of the lock declares any more)"
    );
}

#[test]
fn a_package_the_manager_lists_at_another_version_stays() {
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("pnpm", "pnpm");
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:wrangler",
            Route::Pnpm,
            Manager::Pnpm,
            "wrangler",
            "1.2.3",
            &["wrangler"],
        )],
    );
    rig.runner.answer(
        "pnpm list --global",
        &a_pnpm_listing("wrangler", "2.0.0"),
        0,
    );
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert_eq!(retirement.left.len(), 1);
    assert!(
        retirement.left[0].contains("at 2.0.0")
            && retirement.left[0].contains("this tool installed 1.2.3")
            && retirement.left[0].contains("`pnpm remove --global wrangler`"),
        "{}",
        retirement.left[0]
    );
    assert!(
        !rig.runner
            .lines()
            .iter()
            .any(|line| return line.contains("remove --global")),
        "nothing is removed: {:?}",
        rig.runner.lines()
    );
    assert!(
        installs_on_disk(&rig).is_empty(),
        "the entry is no longer this tool's to act on"
    );
}

#[test]
fn a_package_the_manager_no_longer_lists_is_only_forgotten() {
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("pnpm", "pnpm");
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:wrangler",
            Route::Pnpm,
            Manager::Pnpm,
            "wrangler",
            "1.2.3",
            &["wrangler"],
        )],
    );
    rig.runner
        .answer("pnpm list --global", "[{\"dependencies\": {}}]", 0);
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty() && retirement.left.is_empty());
    assert_eq!(retirement.forgotten.len(), 1);
    assert!(
        retirement.forgotten[0].contains("forgot the record of the pnpm package wrangler 1.2.3"),
        "{}",
        retirement.forgotten[0]
    );
    assert!(installs_on_disk(&rig).is_empty());
}

#[test]
fn a_removal_the_manager_refuses_is_a_failure_that_keeps_the_entry() {
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "pnpm list --global",
        &a_pnpm_listing("wrangler", "1.2.3"),
        0,
    );
    rig.runner.fail(
        "pnpm remove --global",
        "ERR_PNPM_LOCKED  the store is held open",
    );
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty());
    assert_eq!(retirement.failed.len(), 1);
    assert_eq!(retirement.failed[0].0, "npm:wrangler");
    assert!(
        retirement.failed[0].1.contains("ERR_PNPM_LOCKED"),
        "the manager's own words: {}",
        retirement.failed[0].1
    );
    assert_eq!(
        the_record_on_disk(&rig),
        {
            let mut kept: Record = Record::default();
            kept.installs.insert("npm:wrangler".to_string(), entry);
            kept
        },
        "a failed removal keeps the entry, so the next run asks again"
    );
}

#[test]
fn a_removal_the_manager_does_not_show_as_done_is_a_failure() {
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("pnpm", "pnpm");
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:wrangler",
            Route::Pnpm,
            Manager::Pnpm,
            "wrangler",
            "1.2.3",
            &["wrangler"],
        )],
    );
    // The removal exits 0 and the listing still names the package, which is what a store it cannot write reports.
    rig.runner.answer(
        "pnpm list --global",
        &a_pnpm_listing("wrangler", "1.2.3"),
        0,
    );
    rig.runner.answer("pnpm remove --global", "", 0);
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(retirement.failed.len(), 1);
    assert!(
        retirement.failed[0].1.contains("still lists it at 1.2.3"),
        "{}",
        retirement.failed[0].1
    );
    assert!(!installs_on_disk(&rig).is_empty(), "the entry stays");
}

#[test]
fn a_dry_run_names_the_removals_and_touches_nothing() {
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "pnpm list --global",
        &a_pnpm_listing("wrangler", "1.2.3"),
        0,
    );
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        true,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(retirement.removed.len(), 1);
    assert!(
        retirement.removed[0].starts_with("would remove the pnpm package wrangler 1.2.3"),
        "{}",
        retirement.removed[0]
    );
    assert!(
        !rig.runner
            .lines()
            .iter()
            .any(|line| return line.contains("remove --global")),
        "a dry run starts no removal: {:?}",
        rig.runner.lines()
    );
    assert_eq!(
        the_record_on_disk(&rig),
        {
            let mut kept: Record = Record::default();
            kept.installs.insert("npm:wrangler".to_string(), entry);
            kept
        },
        "a dry run writes no record"
    );
}

#[test]
fn a_row_whose_install_failed_keeps_its_install() {
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    // The lock still asks for `npm:wrangler`, so only the failure list can hold the install back.
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, &[entry]);
    let failed: [String; 1] = ["npm:wrangler".to_string()];
    let retirement = retire_with(
        &rig.context(),
        false,
        Some(an_install_run_with_failures(&failed)),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty());
    assert_eq!(retirement.left.len(), 1);
    assert!(
        retirement.left[0].contains("this run's install of its row failed"),
        "{}",
        retirement.left[0]
    );
    assert!(questions_asked(&rig).is_empty(), "no manager is asked");
    assert!(!installs_on_disk(&rig).is_empty());
}

#[test]
fn a_row_that_moved_and_whose_install_failed_keeps_the_version_the_record_names() {
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let mut tool = rig.tool("npm:wrangler");
    tool.version = "2.0.0".to_string();
    let context: Context = Context {
        scope: &rig.scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &Host::current(),
        tools: std::slice::from_ref(&tool),
    };
    let failed: [String; 1] = ["npm:wrangler".to_string()];
    let retirement = retire_with(
        &context,
        false,
        Some(an_install_run_with_failures(&failed)),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert_eq!(
        installs_on_disk(&rig)["npm:wrangler"].version,
        "1.2.3",
        "a failed install leaves the record naming what the manager holds, so a later run does not read it as \
         somebody else's"
    );
    assert!(
        retirement.left[0].contains("this run's install of its row failed"),
        "{}",
        retirement.left[0]
    );
}

#[test]
fn an_entry_another_worktree_recorded_is_kept_in_the_copy_that_names_it() {
    let rig = Rig::new();
    let mut entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    // A worktree starts as a snapshot of the checkout it was made from, `.cache` included, so its record names
    // the install that checkout's lock asked for.
    let other: std::path::PathBuf =
        with_another_worktree(&rig, &a_lock_naming_a_pnpm_package("wrangler"));
    entry.scope = other.to_string_lossy().to_string();
    plant_a_record(&rig, &[entry.clone()]);
    let held: Vec<HeldRecord> =
        super::manager_installs::held_records(&without_a_lock(&rig, &Host::current()))
            .expect("the records of this repository");
    let plan = plan_the_retirement(
        &without_a_lock(&rig, &Host::current()),
        &held,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(plan.removals.is_empty(), "{plan:?}");
    assert!(
        questions_asked(&rig).is_empty(),
        "no manager is asked about an entry another checkout's record speaks for: {:?}",
        rig.runner.lines()
    );
    assert_eq!(
        plan.held[0].record.installs.get("npm:wrangler"),
        Some(&entry),
        "the copy keeps the entry, and the checkout whose lock asked for it is the one that judges it"
    );
}

#[test]
fn an_entry_of_a_checkout_no_record_of_this_repository_speaks_for_is_judged_by_the_locks() {
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let mut entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    // A checkout this repository no longer reports: nothing reads that folder's record, so the entry is judged
    // by the locks and the manager here rather than carried along for ever.
    entry.scope = "/some/other/checkout".to_string();
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "pnpm list --global",
        &a_pnpm_listing("wrangler", "1.2.3"),
        0,
    );
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let retirement = retire_with(
        &without_a_lock(&rig, &Host::current()),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(retirement.removed.len(), 1, "{retirement:?}");
    assert!(
        installs_on_disk(&rig).is_empty() && the_record_on_disk(&rig).superseded.is_empty(),
        "the entry leaves the record whose scope is gone"
    );
}

#[test]
fn an_unreadable_record_retires_nothing_and_says_so() {
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let file = record_file(&rig.context());
    fs::create_dir_all(file.parent().expect("a parent")).expect("make the launcher directory");
    fs::write(&file, "{ not a record }").expect("write a broken record");
    let error = retire_with(
        &without_a_lock(&rig, &Host::current()),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect_err("an unreadable record is refused");
    assert!(
        error.text().contains("is not a record of manager installs"),
        "{}",
        error.text()
    );
    assert!(rig.runner.lines().is_empty(), "nothing is removed");
}

#[test]
fn one_question_is_asked_per_stale_entry_and_none_for_a_row_that_is_still_there() {
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let stale = an_entry(
        &rig,
        "npm:gone",
        Route::Pnpm,
        Manager::Pnpm,
        "gone",
        "1.0.0",
        &["gone"],
    );
    let current = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, &[stale, current]);
    rig.runner
        .answer("pnpm list --global", "[{\"dependencies\": {}}]", 0);
    let _ = retire_with(
        &rig.context(),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(
        questions_asked(&rig),
        vec!["pnpm list --global --depth=0 --json".to_string()],
        "the row the lock still asks for costs no question"
    );
}

#[test]
fn the_answer_names_a_listing_that_failed_as_a_question_that_could_not_be_asked() {
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:gone",
            Route::Pnpm,
            Manager::Pnpm,
            "gone",
            "1.0.0",
            &["gone"],
        )],
    );
    rig.runner
        .fail("pnpm list --global", "ERR_PNPM_NO_GLOBAL_BIN_DIR");
    let answer = ask_the_manager(
        &without_a_lock(&rig, &Host::current()),
        &an_entry(
            &rig,
            "npm:gone",
            Route::Pnpm,
            Manager::Pnpm,
            "gone",
            "1.0.0",
            &["gone"],
        ),
    );
    match answer {
        super::manager_installs::ManagerAnswer::CannotAsk {
            why,
        } => assert!(why.contains("ERR_PNPM_NO_GLOBAL_BIN_DIR"), "{why}"),
        other => panic!("a failed listing must not read as absent: {other:?}"),
    }
    let retirement = retire_with(
        &without_a_lock(&rig, &Host::current()),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty());
    assert!(
        retirement.left[0].contains("could not be asked what it lists"),
        "{}",
        retirement.left[0]
    );
    assert!(!installs_on_disk(&rig).is_empty(), "the entry stays");
}

#[test]
fn a_partial_sync_retires_nothing() {
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:gone",
            Route::Pnpm,
            Manager::Pnpm,
            "gone",
            "1.0.0",
            &["gone"],
        )],
    );
    // `update` installs the few tools its lookups need: it decides nothing about the rest.
    let report = super::sync::sync_tools(&rig.context(), Some(&[]));
    assert!(report.removed_manager_installs.is_empty());
    assert!(rig.runner.lines().is_empty(), "{:?}", rig.runner.lines());
}

#[test]
fn list_names_what_the_next_install_would_remove_and_counts_it_as_drift() {
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:gone",
            Route::Pnpm,
            Manager::Pnpm,
            "gone",
            "1.0.0",
            &["gone"],
        )],
    );
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("gone", "1.0.0"), 0);
    let status = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("a report");
    assert!(
        status
            .text
            .contains("leftover  would remove the pnpm package gone 1.0.0"),
        "{}",
        status.text
    );
    assert!(
        status
            .text
            .contains("would remove the pnpm package gone 1.0.0"),
        "{}",
        status.text
    );
    assert!(
        status.text.contains(
            "1 install this tool made for a row that has left or that asks for another install now is still installed"
        ),
        "the summary counts the leftover: {}",
        status.text
    );
    assert!(status.drifted, "a leftover is drift");
}

#[test]
fn a_program_a_manager_placed_with_no_record_is_named_with_the_command_that_removes_it() {
    let rig = Rig::new();
    fs::create_dir_all(&rig.scope.exposure_dir).expect("make the farm");
    let pnpm_program: std::path::PathBuf = super::layout::pnpm_home_dir(&rig.env, &rig.scope.home)
        .join("bin")
        .join("demo-pnpm");
    let uv_program: std::path::PathBuf =
        super::layout::uv_tool_bin_dir(&rig.env, &rig.scope.home).join("demo-uv");
    let rustc: std::path::PathBuf = rig
        .scope
        .home
        .join(".rustup")
        .join("toolchains")
        .join("nightly-2026-10-30-x86_64-unknown-linux-gnu")
        .join("bin")
        .join("rustc");
    let bin_program: std::path::PathBuf = rig.scope.toolchain_bin_dir.join("demo-bin");
    for (name, target) in [
        ("demo-pnpm", &pnpm_program),
        ("demo-uv", &uv_program),
        ("rustc", &rustc),
        ("demo-bin", &bin_program),
    ] {
        std::os::unix::fs::symlink(target, rig.scope.exposure_dir.join(name)).expect("link it");
    }
    rig.install_binary("uv", "uv");
    rig.runner
        .answer("uv tool list", "demo-uv v1.0.0\n- demo-uv\n", 0);
    // `rustc` is a name a rustup row declares in the sample lock, so a plan that kept no such row is what this needs.
    let host: Host = Host::current();
    let context = without_a_lock(&rig, &host);
    let sentences: Vec<String> = leftovers_nothing_records(&context);
    assert_eq!(sentences.len(), 4, "{sentences:?}");
    let joined: String = sentences.join("\n");
    assert!(
        joined.contains("`pnpm list --global` names the package"),
        "{joined}"
    );
    assert!(
        joined.contains("`uv tool uninstall demo-uv` removes it"),
        "{joined}"
    );
    assert!(
        joined.contains("`rustup toolchain uninstall nightly-2026-10-30-x86_64-unknown-linux-gnu` removes that toolchain"),
        "{joined}"
    );
    assert!(
        joined.contains("`bin remove demo-bin` removes it"),
        "{joined}"
    );
    assert!(
        sentences
            .iter()
            .all(|sentence| return sentence.contains("keeps no record of installing it")),
        "{joined}"
    );
}

#[test]
fn the_farm_scan_leaves_a_name_a_record_covers_alone() {
    let rig = Rig::new();
    fs::create_dir_all(&rig.scope.exposure_dir).expect("make the farm");
    let program: std::path::PathBuf = super::layout::pnpm_home_dir(&rig.env, &rig.scope.home)
        .join("bin")
        .join("wrangler");
    std::os::unix::fs::symlink(&program, rig.scope.exposure_dir.join("wrangler")).expect("link it");
    // A row of the sample lock declares `wrangler`, so the name is the plan's to speak for.
    assert!(leftovers_nothing_records(&rig.context()).is_empty());
    // With that row gone, the record of the install still speaks for it.
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:wrangler",
            Route::Pnpm,
            Manager::Pnpm,
            "wrangler",
            "1.2.3",
            &["wrangler"],
        )],
    );
    let host: Host = Host::current();
    assert!(leftovers_nothing_records(&without_a_lock(&rig, &host)).is_empty());
}

#[test]
fn a_plan_with_a_stale_entry_and_nothing_else_asks_once_and_keeps_the_rest() {
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entries: Vec<Entry> = vec![
        an_entry(
            &rig,
            "npm:gone",
            Route::Pnpm,
            Manager::Pnpm,
            "gone",
            "1.0.0",
            &["gone"],
        ),
        an_entry(
            &rig,
            "npm:wrangler",
            Route::Pnpm,
            Manager::Pnpm,
            "wrangler",
            "1.2.3",
            &["wrangler"],
        ),
    ];
    plant_a_record(&rig, &entries);
    rig.runner.answer(
        "pnpm list --global",
        a_pnpm_listing("gone", "1.0.0").as_str(),
        0,
    );
    let plan = plan_the_retirement(
        &rig.context(),
        &the_held_record(&rig),
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(plan.removals.len(), 1);
    assert!(plan.held[0].record.installs.contains_key("npm:wrangler"));
    assert_eq!(
        questions_asked(&rig).len(),
        1,
        "one question for the one stale entry"
    );
    let preview = leftovers(&rig.context()).expect("a preview");
    assert!(preview.drifted);
    assert_eq!(
        questions_asked(&rig).len(),
        2,
        "`list` asks the same one question and nothing else"
    );
}

#[test]
fn a_bin_program_is_read_back_from_the_listing_the_route_uses() {
    let rig = Rig::new();
    rig.install_binary("bin", "bin");
    // `bin list` lays its rows out in columns separated by two spaces, which is what the route reads.
    // A row `bin list` writes: columns separated by two spaces, and nothing indented (an indented row is not one).
    rig.runner.answer(
        "bin list",
        "/somewhere/rg  14.1.0  https://example.test  ok\n",
        0,
    );
    let entry = an_entry(
        &rig,
        "ripgrep",
        Route::BinSourced,
        Manager::Bin,
        "",
        "14.1.0",
        &["rg"],
    );
    match ask_the_manager(&without_a_lock(&rig, &Host::current()), &entry) {
        super::manager_installs::ManagerAnswer::Listed {
            version,
        } => assert_eq!(version, "14.1.0"),
        other => panic!("{other:?}"),
    }
    let call = rig.runner.calls()[0].clone();
    assert_eq!(
        call.env
            .as_ref()
            .and_then(|env| return env.get("BIN_CONFIG"))
            .map(String::as_str),
        Some(rig.scope.bin_config_file.to_string_lossy().as_ref()),
        "the listing is read with this scope's own configuration"
    );
}

/// What `rustup toolchain list` prints for `channels`:
/// each installed name with the host triple,
/// which is what rustup itself prints (`src/cli/rustup_mode.rs`,
/// `list_toolchains`).
fn a_rustup_listing(channels: &[&str]) -> String {
    return a_rustup_listing_of(
        &channels
            .iter()
            .map(|channel| return format!("{channel}-x86_64-unknown-linux-gnu"))
            .collect::<Vec<String>>(),
    );
}

/// What `rustup toolchain list` prints for `names`,
/// each row exactly as the caller spells it,
/// for the rows a real rustup prints without a host triple or under a name another channel shares a prefix with.
fn a_rustup_listing_of(names: &[String]) -> String {
    let mut text: String = String::new();
    for name in names {
        text.push_str(name);
        text.push('\n');
    }
    return text;
}

/// What:
/// The first line `rustup show` prints for a machine whose host tuple is `x86_64-unknown-linux-gnu`,
/// and the rest of its ordinary output.
/// Why:
/// A rustup channel is compared by the directory rustup resolves it to,
/// and a run that cannot read that tuple keeps every rustup entry (F2 of the second-pass read of `0.2.7-alpha.29`),
/// so every fixture that wants the matching compared spells the answer out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HOST_TUPLE_PRINTED = 'Default host: x86_64-unknown-linux-gnu\nrustup home:  /nowhere\n\ninstalled toolchains\n'
/// ```
const THE_HOST_TUPLE_PRINTED: &str =
    "Default host: x86_64-unknown-linux-gnu\nrustup home:  /nowhere\n\ninstalled toolchains\n";

#[test]
fn a_rustup_channel_answers_through_the_toolchain_listing() {
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "rust",
        Route::RustupToolchain,
        Manager::Rustup,
        "nightly-2026-10-30",
        "nightly-2026-10-30",
        &["rustc"],
    );
    rig.runner.answer(
        "rustup toolchain list",
        &a_rustup_listing(&["nightly-2026-10-30"]),
        0,
    );
    // What: the host tuple, so the channel is compared by the directory rustup resolves it to.
    // Why: a run that could not read it keeps every rustup entry (F2 of the second-pass read of `0.2.7-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rig.runner.answer('rustup show', THE_HOST_TUPLE_PRINTED, 0);
    // ```
    rig.runner.answer("rustup show", THE_HOST_TUPLE_PRINTED, 0);
    match ask_the_manager(&without_a_lock(&rig, &Host::current()), &entry) {
        super::manager_installs::ManagerAnswer::Listed {
            version,
        } => assert_eq!(version, "nightly-2026-10-30"),
        other => panic!("{other:?}"),
    }
    // What: the listing first, and then `rustup show` for the host tuple a channel resolves with.
    // Why: `rustup which --toolchain <channel> rustc` is the question this tool must not ask, because it exits 1 both
    //  for a channel that is not installed and for settings rustup cannot read; `rustup show` prints the tuple
    //  `rustup toolchain uninstall` resolves with, and the listing has already shown that rustup answers at all
    //  (the second-pass read of `0.2.7-alpha.27`, M1).
    assert_eq!(
        rig.runner.lines(),
        vec![
            "rustup toolchain list".to_string(),
            "rustup show".to_string()
        ],
        "the questions are the listing and the host tuple, never a query about one channel"
    );
    // A second rig, because the fake answers from the first rule that matches and a later failure would never be read.
    let absent = Rig::new();
    absent
        .runner
        .answer("rustup toolchain list", &a_rustup_listing(&["stable"]), 0);
    absent
        .runner
        .answer("rustup show", THE_HOST_TUPLE_PRINTED, 0);
    assert_eq!(
        ask_the_manager(&without_a_lock(&absent, &Host::current()), &entry),
        super::manager_installs::ManagerAnswer::Absent,
        "a channel the listing does not name is absent"
    );
    let unanswerable = Rig::new();
    unanswerable.runner.fail(
        "rustup toolchain list",
        "error: could not read the rustup settings",
    );
    match ask_the_manager(&without_a_lock(&unanswerable, &Host::current()), &entry) {
        super::manager_installs::ManagerAnswer::CannotAsk {
            why,
        } => assert!(why.contains("could not read the rustup settings"), "{why}"),
        other => panic!("a failed listing must not read as absent: {other:?}"),
    }
}

#[test]
fn a_bin_removal_names_each_program_the_row_declared() {
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("bin", "bin");
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "multi",
            Route::BinSourced,
            Manager::Bin,
            "",
            "1.0.0",
            &["one", "two"],
        )],
    );
    // What: the listing before the removal, and the same listing once a removal started.
    // Why: the removal is proved by reading the manager back,
    //  so the answer has to differ after the removal ran, or the run would report a removal nothing showed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runner.answerAfter('bin remove', 'bin list', '', 0);
    // runner.answer('bin list', '/somewhere/one  1.0.0  https://x.test  ok\n', 0);
    // ```
    rig.runner.answer_after("bin remove", "bin list", "", 0);
    rig.runner.answer(
        "bin list",
        "/somewhere/one  1.0.0  https://example.test  ok\n",
        0,
    );
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(retirement.failed, Vec::new(), "{retirement:?}");
    let bin_dir: String = rig.scope.toolchain_bin_dir.to_string_lossy().to_string();
    let removals: Vec<String> = rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return line.contains(" remove "))
        .collect();
    assert_eq!(
        removals,
        vec![format!("bin remove {bin_dir}/one {bin_dir}/two")],
        "one call takes every program the row declared, each by the path the bin CLI's own configuration holds"
    );
}

#[test]
fn a_record_written_by_an_older_release_is_read_as_an_entry_it_names() {
    let rig = Rig::new();
    let file = record_file(&rig.context());
    fs::create_dir_all(file.parent().expect("a parent")).expect("make the launcher directory");
    fs::write(
        &file,
        "{\n  \"installs\": {\n    \"npm:gone\": {\n      \"scope\": \"/x\",\n      \"route\": \"pnpm\",\n      \"manager\": \"pnpm\",\n      \"package\": \"gone\",\n      \"version\": \"1.0.0\"\n    }\n  }\n}\n",
    )
    .expect("write the record");
    let (record, unreadable): (Record, Option<String>) = read_record(ScopeKind::Repo, &file);
    assert_eq!(unreadable, None);
    let entry: &Entry = record.installs.get("npm:gone").expect("the entry");
    assert_eq!(
        entry.programs,
        Vec::<String>::new(),
        "a record without programs names none"
    );
    assert_eq!(entry.scope, "/x");
}

#[test]
fn an_entry_the_record_cannot_read_names_nothing() {
    let rig = Rig::new();
    let file = record_file(&rig.context());
    fs::create_dir_all(file.parent().expect("a parent")).expect("make the launcher directory");
    fs::write(
        &file,
        "{\n  \"installs\": {\n    \"npm:gone\": {\n      \"route\": \"pnpm\",\n      \"manager\": \"pnpm\"\n    }\n  }\n}\n",
    )
    .expect("write the record");
    let (record, unreadable): (Record, Option<String>) = read_record(ScopeKind::Repo, &file);
    assert_eq!(unreadable, None);
    assert!(
        record.installs.is_empty(),
        "an entry without its scope, route, manager and version names no install"
    );
}

//region A row that moved its version has not left, and an install another lock names stays

/// What:
/// The scope's repository with one more registered worktree,
/// whose lock is `lock`.
/// Why:
/// The known locks are this scope's,
/// the worktrees `git worktree list` reports,
/// and the files named with `--lockfile`;
/// a control about two scopes needs a second worktree git reports and a lock on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withAnotherWorktree(rig: Rig, lock: string): string
/// ```
fn with_another_worktree(
    rig: &Rig,
    lock: &str,
) -> std::path::PathBuf {
    let directory: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("another-worktree");
    fs::create_dir_all(&directory).expect("make the other worktree");
    fs::write(directory.join("chromapm.lock.json"), lock).expect("write the other lock");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\n\nworktree {}\n",
            rig.scope.root.display(),
            directory.display()
        ),
        0,
    );
    return directory;
}

/// A lock naming one uv tool under `package`,
/// as another checkout would have written it.
fn a_lock_naming_a_uv_package(package: &str) -> String {
    return format!(
        "{{\"schemaVersion\":1,\"tools\":{{\"pipx:{package}\":{{\"request\":\"pipx:{package}@2.0.0\",\"version\":\"2.0.0\",\
         \"route\":\"uv\",\"bins\":[\"{package}\"]}}}}}}"
    );
}

/// A lock naming one pnpm package,
/// as another checkout would have written it.
fn a_lock_naming_a_pnpm_package(package: &str) -> String {
    return format!(
        "{{\"schemaVersion\":1,\"tools\":{{\"npm:{package}\":{{\"request\":\"npm:{package}@1.2.3\",\
         \"version\":\"1.2.3\",\"route\":\"pnpm\",\"bins\":[\"{package}\"]}}}}}}"
    );
}

#[test]
fn a_row_whose_version_moved_keeps_its_install_and_the_record_follows_the_row() {
    // What: each manager whose version can move under a row that stays, and the text the record should then hold.
    // Why: a package and a program are upgraded in place by the install that follows, so the row asks for the same
    //  install at another version; a rustup channel is a toolchain of its own, which
    //  `a_rustup_channel_that_moved_leaves_the_older_toolchain_once_the_new_one_is_installed` covers.
    let cases: [(&str, Entry, String, fn(&Rig) -> super::model::LockedTool); 3] = [
        (
            "npm:wrangler",
            an_entry(
                &Rig::new(),
                "npm:wrangler",
                Route::Pnpm,
                Manager::Pnpm,
                "wrangler",
                "1.2.3",
                &["wrangler"],
            ),
            "2.0.0".to_string(),
            |rig| {
                let mut tool = rig.tool("npm:wrangler");
                tool.version = "2.0.0".to_string();
                return tool;
            },
        ),
        (
            "pipx:slopo",
            an_entry(
                &Rig::new(),
                "pipx:slopo",
                Route::Uv,
                Manager::Uv,
                "slopo",
                "1.2.3",
                &["slopo"],
            ),
            "2.0.0".to_string(),
            |rig| {
                let mut tool = rig.tool("pipx:slopo");
                tool.version = "2.0.0".to_string();
                return tool;
            },
        ),
        (
            "pnpm",
            an_entry(
                &Rig::new(),
                "pnpm",
                Route::BinSourced,
                Manager::Bin,
                "",
                "1.2.3",
                &["pnpm"],
            ),
            "2.0.0".to_string(),
            |rig| {
                let mut tool = rig.tool("pnpm");
                tool.version = "2.0.0".to_string();
                return tool;
            },
        ),
    ];
    for (id, entry, moved_to, tool_at) in cases {
        let rig = Rig::new();
        let tool: super::model::LockedTool = tool_at(&rig);
        let context: Context = Context {
            scope: &rig.scope,
            env: &rig.env,
            runner: &rig.runner,
            http: &rig.http,
            host: &Host::current(),
            tools: std::slice::from_ref(&tool),
        };
        let mut recorded: Entry = entry;
        recorded.scope = rig.scope.root.to_string_lossy().to_string();
        plant_a_record(&rig, std::slice::from_ref(&recorded));
        // What: the run that installed this row, which is the only proof a record may be renewed on.
        // Why: a row at a version this run did not install keeps the version the record names, which is
        //  `an_install_run_that_installed_nothing_does_not_renew_the_record`'s case.
        let installed: [String; 1] = [id.to_string()];
        let this_run: ThisRun = ThisRun {
            installed: &installed,
            failed: &[],
        };
        let plan = plan_the_retirement(&context, &the_held_record(&rig), Some(this_run), &[])
            .expect("a plan");
        assert!(plan.removals.is_empty(), "{id}: {:?}", plan.removals);
        assert!(
            rig.runner.lines().is_empty(),
            "{id}: no program is started: {:?}",
            rig.runner.lines()
        );
        let kept: &Entry = plan.held[0].record.installs.get(id).expect(id);
        assert_eq!(kept.version, moved_to, "{id}");
        if recorded.manager == Manager::Rustup {
            assert_eq!(
                kept.package, moved_to,
                "{id}: a rustup entry's package is its channel"
            );
        }
        assert!(
            plan.left
                .iter()
                .any(|line| return line.contains("the record follows it")),
            "{id}: {:?}",
            plan.left
        );
    }
}

#[test]
fn an_install_another_worktrees_lock_still_names_is_left_alone() {
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let other: std::path::PathBuf =
        with_another_worktree(&rig, &a_lock_naming_a_pnpm_package("wrangler"));
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert_eq!(retirement.left.len(), 1, "{retirement:?}");
    assert!(
        retirement.left[0].contains("still names it")
            && retirement.left[0].contains(&other.join("chromapm.lock.json").display().to_string()),
        "the sentence names the lock that still asks for it: {}",
        retirement.left[0]
    );
    assert!(
        !questions_asked(&rig)
            .iter()
            .any(|line| return line.contains("remove")),
        "nothing is removed: {:?}",
        rig.runner.lines()
    );
    assert!(
        installs_on_disk(&rig).contains_key("npm:wrangler"),
        "the entry stays, because the install is still asked for"
    );
}

#[test]
fn an_install_no_known_lock_names_is_removed_as_before() {
    // The positive control of the test above: the same record and the same managers, with a lock that names
    // another package, still ends in the removal.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let _other: std::path::PathBuf =
        with_another_worktree(&rig, &a_lock_naming_a_pnpm_package("something-else"));
    rig.runner.answer(
        "pnpm list --global",
        a_pnpm_listing("wrangler", "1.2.3").as_str(),
        0,
    );
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(retirement.removed.len(), 1, "{retirement:?}");
    assert!(
        rig.runner
            .lines()
            .iter()
            .any(|line| return line.contains("remove --global wrangler")),
        "{:?}",
        rig.runner.lines()
    );
}

#[test]
fn a_named_lock_protects_an_install_the_registered_worktrees_do_not_name() {
    // A clone git does not list is not a known lock, unless it is named with `--lockfile`.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let clone: std::path::PathBuf = rig.scope.root.parent().expect("a parent").join("a-clone");
    fs::create_dir_all(&clone).expect("make the clone's directory");
    let named_lock: std::path::PathBuf = clone.join("chromapm.lock.json");
    fs::write(&named_lock, a_lock_naming_a_pnpm_package("wrangler"))
        .expect("write the clone's lock");
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        std::slice::from_ref(&named_lock),
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        retirement.left[0].contains(&named_lock.display().to_string()),
        "the sentence names the --lockfile file that still asks for it: {}",
        retirement.left[0]
    );
    assert!(
        installs_on_disk(&rig).contains_key("npm:wrangler"),
        "the entry stays, because a named lock still names it"
    );
}

#[test]
fn a_clone_git_does_not_list_is_not_a_known_lock() {
    // The control of the test above: the same file, unnamed, is not read, so the install leaves.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let clone: std::path::PathBuf = rig.scope.root.parent().expect("a parent").join("a-clone");
    fs::create_dir_all(&clone).expect("make the clone's directory");
    fs::write(
        clone.join("chromapm.lock.json"),
        a_lock_naming_a_pnpm_package("wrangler"),
    )
    .expect("write the clone's lock");
    rig.runner.answer(
        "pnpm list --global",
        a_pnpm_listing("wrangler", "1.2.3").as_str(),
        0,
    );
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(
        retirement.removed.len(),
        1,
        "a clone git does not list protects nothing unless it is named: {retirement:?}"
    );
}

/// What:
/// A helper that makes the other worktree of a rig a directory whose `chromapm.lock.json` is a symbolic link to
/// `target`,
/// and answers the worktree list with both.
/// Why:
/// A lock behind a link is the state this round's M1 was found in,
/// and each shape of the link (missing target,
/// a
/// directory,
/// a loop) has to be built the same way for the three controls below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aWorktreeWhoseLockIsALink(rig: Rig, target: string | 'itself'): string
/// ```
fn a_worktree_whose_lock_is_a_link(
    rig: &Rig,
    target: std::path::PathBuf,
) -> std::path::PathBuf {
    let other: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("a-worktree-whose-lock-is-a-link");
    fs::create_dir_all(&other).expect("make the other worktree");
    let link: std::path::PathBuf = other.join("chromapm.lock.json");
    if link.exists() || link.symlink_metadata().is_ok() {
        fs::remove_file(&link).expect("the link from an earlier control is gone");
    }
    std::os::unix::fs::symlink(&target, &link).expect("link the lock");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\n\nworktree {}\n",
            rig.scope.root.display(),
            other.display()
        ),
        0,
    );
    return link;
}

/// What:
/// The account's machine-wide lock file,
/// which a repository scope reads as one of its known locks.
/// Why:
/// The machine-wide lock role is the one this round's F1 is about,
/// and a control about it has to write that file and then make its folder unreachable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMachineWideLock = (rig: Rig): string => rig.scope.otherScopeLock!
/// ```
fn the_machine_wide_lock(rig: &Rig) -> PathBuf {
    return rig
        .scope
        .other_scope_lock
        .clone()
        .expect("a repository scope names the machine-wide lock");
}

/// What:
/// The machine-wide lock written with one pnpm row,
/// which is a lock that names an install a checkout's own lock has dropped.
/// Why:
/// A lock that names nothing proves nothing about whether it was read:
/// the control needs a name whose removal shows the difference between "read" and "not read".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMachineWideLockWritten = (rig: Rig): string => { const lock = theMachineWideLock(rig); mkdirSync(dirname(lock), { recursive: true }); writeFileSync(lock, aLockNamingAPnpmPackage('gone')); return lock; }
/// ```
fn the_machine_wide_lock_written(rig: &Rig) -> PathBuf {
    let lock: PathBuf = the_machine_wide_lock(rig);
    fs::create_dir_all(lock.parent().expect("a folder")).expect("make the machine-wide folder");
    fs::write(&lock, a_lock_naming_a_pnpm_package("gone")).expect("write the machine-wide lock");
    return lock;
}

#[test]
fn a_machine_wide_lock_behind_a_folder_that_is_a_link_to_nothing_keeps_every_install_and_names_why()
{
    // F1 of the second-pass read of 0.2.7-alpha.29: the fix for the lock file itself (M1 of the read of
    // 0.2.7-alpha.28) asked about the lock path, and a folder ABOVE the lock that is a link to nothing answers the same
    // "no such file or directory" for a lock that may name any install.
    // What: the machine-wide lock names `gone`, the record holds a `gone` entry, and the folder above that lock is a
    //  link whose target is not there.
    // Why: the released build read this as a lock that is not there and removed the install only it names, with no
    //  line naming the lock.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:gone",
        Route::Pnpm,
        Manager::Pnpm,
        "gone",
        "1.0.0",
        &["gone"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let lock: PathBuf = the_machine_wide_lock_written(&rig);
    let folder: PathBuf = lock.parent().expect("a folder").to_path_buf();
    let area: PathBuf = folder.parent().expect("a folder above").to_path_buf();
    fs::remove_dir_all(&area).expect("the area the lock lives in is gone");
    std::os::unix::fs::symlink(
        rig._directory.path().join("a-disk-that-is-not-mounted"),
        &area,
    )
    .expect("link the area to nothing");
    // What: a manager that WOULD remove the package, so an unguarded run removes it.
    // Why: a rig that answers no listing reads the entry as one it could not ask about, and the control would pass
    //  with the guard removed.
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("gone", "1.0.0"), 0);
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a lock behind a link to nothing is a line, not a failure");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        !rig.runner
            .lines()
            .iter()
            .any(|line| return line.starts_with("pnpm remove")),
        "the manager was never asked to remove it: {:?}",
        questions_asked(&rig)
    );
    let line: &String = retirement
        .left
        .iter()
        .find(|line| return line.contains(&area.display().to_string()))
        .unwrap_or_else(|| panic!("one line names the folder above the lock: {retirement:?}"));
    assert!(
        line.contains("symbolic link whose target") && line.contains("cannot be read"),
        "the line says which state the folder is in: {line}"
    );
    assert!(
        installs_on_disk(&rig).contains_key("npm:gone"),
        "the entry stays, because a lock behind that folder may name it"
    );
}

#[test]
fn a_machine_wide_lock_whose_folder_is_gone_keeps_what_the_record_says_it_read() {
    // F1: a mount point whose file system is not mounted leaves an empty folder and answers "no such file or directory"
    // for every path below it, which is the answer a lock nobody ever wrote gives too. The record of the locks this
    // tool has read or written is the one witness that tells them apart, and a lock whose own folder was removed is
    // the state in which only that record is left.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:gone",
        Route::Pnpm,
        Manager::Pnpm,
        "gone",
        "1.0.0",
        &["gone"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let lock: PathBuf = the_machine_wide_lock_written(&rig);
    let folder: PathBuf = lock.parent().expect("a folder").to_path_buf();
    // What: the record line written, which is what a run that read this lock writes.
    // Why: no test mounts anything, so the record is how a state that needs a file system away is planted.
    let recorded: Option<String> =
        super::worktrees::record_that_this_run_read_the_machine_wide_lock(
            &rig.scope,
            true,
            "chromapm prune",
        );
    assert_eq!(
        recorded, None,
        "the record of locks read or written is written"
    );
    fs::remove_dir_all(&folder).expect("the folder that held the lock is gone");
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("gone", "1.0.0"), 0);
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    let line: &String = retirement
        .left
        .iter()
        .find(|line| return line.contains("has recorded a lock below"))
        .unwrap_or_else(|| panic!("the line says the record is why: {retirement:?}"));
    assert!(
        line.contains(&lock.display().to_string()),
        "the line names the lock: {line}"
    );
    // The control: the same account with no record is a machine where nobody ever ran `--global`, so the lock names
    // nothing and the install goes. Without this arm the keep above could be a keep for any reason.
    let control = Rig::new();
    control.install_binary("pnpm", "pnpm");
    let other_entry = an_entry(
        &control,
        "npm:gone",
        Route::Pnpm,
        Manager::Pnpm,
        "gone",
        "1.0.0",
        &["gone"],
    );
    plant_a_record(&control, std::slice::from_ref(&other_entry));
    control
        .runner
        .answer("pnpm list --global", &a_pnpm_listing("gone", "1.0.0"), 0);
    control.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let control_retirement = retire_with(
        &without_a_lock(&control, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(
        control_retirement.removed.len(),
        1,
        "a machine with no machine-wide lock and no record of one removes what the checkout dropped: \
         {control_retirement:?}"
    );
}

#[test]
fn a_lock_behind_a_link_whose_target_is_missing_keeps_every_install_and_names_why() {
    // M1 of the second-pass read of 0.2.7-alpha.28: reading through a symbolic link whose target is missing reports
    // "no such file or directory", which the reader took for a lock that is not there; a lock that is there may ask
    // for any install, so it is a lock that could not be read and every entry it would have judged stays.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:gone",
        Route::Pnpm,
        Manager::Pnpm,
        "gone",
        "1.0.0",
        &["gone"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let target: std::path::PathBuf = rig
        ._directory
        .path()
        .join("a-lock-that-was-moved")
        .join("chromapm.lock.json");
    let link: std::path::PathBuf = a_worktree_whose_lock_is_a_link(&rig, target);
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a lock behind a link is a line, not a failure");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert_eq!(retirement.left.len(), 1, "{retirement:?}");
    assert!(
        retirement.left[0].contains(&link.display().to_string())
            && retirement.left[0].contains("symbolic link whose target")
            && retirement.left[0].contains("so nothing it might still ask for is removed"),
        "the line names the file and says why it cannot be read: {}",
        retirement.left[0]
    );
    assert!(
        installs_on_disk(&rig).contains_key("npm:gone"),
        "the entry stays, because a lock that is there may name it"
    );
}

#[test]
fn a_lock_that_cannot_be_read_through_keeps_every_install_whatever_the_shape_of_the_link() {
    // M1: the shapes the read did not build. Each is a lock that is there and cannot be read through, so each keeps
    // what it may name; none of them may be read as a lock that names nothing.
    // What: a link to a directory, a link that points at itself, and a link whose target is a file this account
    //  cannot read.
    // Why: the first two never reach the reader's "not found" branch (they fail with "is a directory" and "too many
    //  levels of symbolic links"), and the third fails with "permission denied"; all three are states a person
    //  repairs, and a deletion on their silence is a deletion a lock never asked for.
    for shape in ["a-directory", "itself", "unreadable"] {
        let rig = Rig::new();
        let entry = an_entry(
            &rig,
            "npm:gone",
            Route::Pnpm,
            Manager::Pnpm,
            "gone",
            "1.0.0",
            &["gone"],
        );
        plant_a_record(&rig, std::slice::from_ref(&entry));
        let target: std::path::PathBuf = match shape {
            "a-directory" => {
                let directory: std::path::PathBuf = rig._directory.path().join("a-directory");
                fs::create_dir_all(&directory).expect("make the directory");
                directory
            }
            "unreadable" => {
                let unreadable: std::path::PathBuf =
                    rig._directory.path().join("an-unreadable-lock.json");
                fs::write(&unreadable, a_lock_naming_a_pnpm_package("gone"))
                    .expect("write the lock");
                let mut permissions = fs::metadata(&unreadable)
                    .expect("the lock's metadata")
                    .permissions();
                std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o000);
                fs::set_permissions(&unreadable, permissions).expect("make the lock unreadable");
                unreadable
            }
            _ => rig._directory.path().join("itself"),
        };
        let link: std::path::PathBuf = if shape == "itself" {
            let other: std::path::PathBuf = rig
                .scope
                .root
                .parent()
                .expect("the scope root has a parent")
                .join("a-worktree-whose-lock-is-a-link");
            fs::create_dir_all(&other).expect("make the other worktree");
            let link: std::path::PathBuf = other.join("chromapm.lock.json");
            std::os::unix::fs::symlink(&link, &link).expect("link the link to itself");
            rig.runner.answer(
                "git -C",
                &format!(
                    "worktree {}\n\nworktree {}\n",
                    rig.scope.root.display(),
                    other.display()
                ),
                0,
            );
            link
        } else {
            a_worktree_whose_lock_is_a_link(&rig, target)
        };
        let host: Host = Host::current();
        let retirement = retire_with(
            &without_a_lock(&rig, &host),
            false,
            Some(an_install_run_nobody_failed()),
            &[],
        )
        .expect("a lock that cannot be read is a line, not a failure");
        assert!(
            retirement.removed.is_empty() && retirement.left.len() == 1,
            "{shape}: {retirement:?}"
        );
        assert!(
            retirement.left[0].contains(&link.display().to_string())
                && retirement.left[0].contains("cannot be read"),
            "{shape}: the line names the file and says it cannot be read: {}",
            retirement.left[0]
        );
        assert!(
            installs_on_disk(&rig).contains_key("npm:gone"),
            "{shape}: the entry stays"
        );
    }
}

#[test]
fn the_remedy_a_locked_slot_prints_is_the_one_git_accepts_in_that_state() {
    // L1 and L2 of the second-pass read of 0.2.7-alpha.28: the line named `git worktree remove <path>` for every
    // locked state, and git refuses it in three of the four. Each state now names the command a fixture run measured
    // with plain `git` (the policy wrapper on this account) and with /usr/bin/git:
    //   a slot holding only the `.git` file:  unlock, then `remove --force`
    //   an empty directory (a mount point):   unlock, then `prune`
    //   a checkout whose commit has no lock:  unlock alone, which ends the keep
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:gone",
        Route::Pnpm,
        Manager::Pnpm,
        "gone",
        "1.0.0",
        &["gone"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let other: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("a-locked-worktree");
    // What: the three shapes of a locked worktree whose lock file is not there, built one after another.
    // Why: one control for each remedy, because the state is the same to git and the commands that clear it are not.
    for (shape, files) in [
        ("slot", &[".git"][..]),
        ("empty", &[][..]),
        ("checkout", &[".git", "README.md", "src"][..]),
    ] {
        if other.exists() {
            fs::remove_dir_all(&other).expect("the previous shape is gone");
        }
        fs::create_dir_all(&other).expect("make the locked worktree");
        for name in files {
            fs::write(other.join(name), ".git: gitdir: /nowhere\n")
                .expect("write the shape's file");
        }
        let locked: bool = true;
        rig.runner.answer(
            "git -C",
            &format!(
                "worktree {}\n\nworktree {}\nHEAD abc\ndetached\nlocked managed clone\n",
                rig.scope.root.display(),
                other.display()
            ),
            0,
        );
        assert!(locked, "every shape here is a locked registration");
        let host: Host = Host::current();
        let retirement = retire_with(
            &without_a_lock(&rig, &host),
            false,
            Some(an_install_run_nobody_failed()),
            &[],
        )
        .expect("a line, not a failure");
        assert!(retirement.removed.is_empty(), "{shape}: {retirement:?}");
        let line: &String = &retirement.left[0];
        let expected: (&str, &str) = match shape {
            "slot" => ("holds only the `.git` file", "`git worktree remove --force"),
            "empty" => ("holds nothing", "`git worktree prune`"),
            _ => ("its files are there", "which ends this keep"),
        };
        assert!(
            line.contains(expected.0) && line.contains(expected.1),
            "{shape}: the line says what the slot holds and names the command git accepts there: {line}"
        );
        assert!(
            line.contains("`git worktree unlock"),
            "{shape}: every one of them starts with the unlock: {line}"
        );
    }
    // What: the fourth state, a slot this run may not list.
    // Why: the released build read an unreadable slot as an empty folder, called the live worktree's directory empty and
    //  printed the remedy that drops its registration (F3 of the second-pass read of `0.2.7-alpha.29`).
    if other.exists() {
        fs::remove_dir_all(&other).expect("the previous shape is gone");
    }
    fs::create_dir_all(&other).expect("make the locked worktree");
    fs::write(other.join("README.md"), "the files of a live checkout\n").expect("write a file");
    let mut mode = fs::metadata(&other)
        .expect("the worktree's metadata")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o000);
    fs::set_permissions(&other, mode).expect("make the slot unreadable");
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a line, not a failure");
    let mut writable = fs::metadata(&other)
        .expect("the worktree's metadata")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut writable, 0o700);
    fs::set_permissions(&other, writable).expect("the test can clean up");
    assert_eq!(retirement.removed.len(), 0, "{retirement:?}");
    let line: &String = retirement
        .left
        .iter()
        .find(|line| return line.contains("cannot list it"))
        .unwrap_or_else(|| panic!("the line says the slot cannot be listed: {retirement:?}"));
    assert!(
        !line.contains("holds nothing"),
        "the line does not call an unreadable slot empty: {line}"
    );
    assert!(
        !line.contains("`git worktree prune`") && !line.contains("`git worktree remove"),
        "the remedy does not drop the registration of a worktree whose files may all be there: {line}"
    );
    assert!(
        line.contains(&other.display().to_string()) && line.contains("may list"),
        "the remedy names the folder and what to check: {line}"
    );
}

#[test]
fn the_host_tuple_is_one_question_for_a_run_that_judges_and_removes_a_rustup_entry() {
    // L5 of the second-pass read of 0.2.7-alpha.28: the README said the tuple costs "one more question" per row, and
    // the call log showed one `rustup show` for the run, one more per entry asked and one per removal's read-back.
    // The answer is now asked once and passed along, so a removing `install` makes one `show` and no more.
    let rig = Rig::new();
    rig.runner.answer(
        "rustup show",
        "Default host: x86_64-unknown-linux-gnu\nrustup home:  /nowhere\n\ninstalled toolchains\n",
        0,
    );
    let entry = an_entry(
        &rig,
        "rust",
        Route::RustupToolchain,
        Manager::Rustup,
        "stable",
        "stable",
        &["rustc"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "rustup toolchain list",
        &a_rustup_listing_of(&["stable-x86_64-unknown-linux-gnu".to_string()]),
        0,
    );
    rig.runner.answer("rustup toolchain uninstall", "", 0);
    rig.runner.answer_after(
        "rustup toolchain uninstall",
        "rustup toolchain list",
        &a_rustup_listing_of(&[]),
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a removal");
    assert_eq!(retirement.removed.len(), 1, "{retirement:?}");
    let shows: usize = rig
        .runner
        .lines()
        .iter()
        .filter(|line| return line.as_str() == "rustup show")
        .count();
    assert_eq!(
        shows,
        1,
        "one question answers the plan and the removal's read-back: {:?}",
        questions_asked(&rig)
    );
}

#[test]
fn a_host_tuple_that_cannot_be_read_keeps_every_rustup_toolchain_and_says_so_first() {
    // L3 of the second-pass read of 0.2.7-alpha.28 and F2 of the read of 0.2.7-alpha.29: with `rustup show` failing,
    // failing after printing or printing no first line, the released build compared rustup entries by their channel
    // text alone, removed a toolchain another lock names under another spelling, and printed the note about the
    // fallback after the removal line.
    // What: each of the three states, with a manager that WOULD remove the toolchain if the plan asked it to.
    // Why: an assertion that only reads words passes with the guard removed, because a manager the run never asks
    //  removes nothing; the listing below holds the toolchain the channel resolves to, so an unguarded run removes it.
    for (name, answer) in [
        ("fails", None),
        (
            "no-first-line",
            Some("rustup home:  /nowhere\n\ninstalled toolchains\n"),
        ),
        (
            "fails-after-printing",
            Some("Default host: x86_64-unknown-linux-gnu\nrustup home:  /nowhere\n"),
        ),
    ] {
        let rig = Rig::new();
        let entry = an_entry(
            &rig,
            "rust",
            Route::RustupToolchain,
            Manager::Rustup,
            "stable",
            "stable",
            &["rustc"],
        );
        plant_a_record(&rig, std::slice::from_ref(&entry));
        // What: the three answers a `rustup show` can give, including one that prints its lines and then fails.
        // Why: the tuple is read from a program that exited 0, so a program that fails after printing answered nothing.
        match (name, answer) {
            ("fails", _) => rig.runner.fail(
                "rustup show",
                "error: standin rustup show cannot read its settings",
            ),
            ("fails-after-printing", Some(stdout)) => rig.runner.answer_streams(
                "rustup show",
                stdout,
                "error: standin rustup show: the active toolchain's manifest cannot be read",
                1,
            ),
            (_, Some(stdout)) => rig.runner.answer("rustup show", stdout, 0),
            (_, None) => rig.runner.fail(
                "rustup show",
                "error: standin rustup show cannot read its settings",
            ),
        }
        rig.runner.answer(
            "rustup toolchain list",
            &a_rustup_listing_of(&["stable-x86_64-unknown-linux-gnu".to_string()]),
            0,
        );
        rig.runner.answer("rustup toolchain uninstall", "", 0);
        rig.runner.answer_after(
            "rustup toolchain uninstall",
            "rustup toolchain list",
            &a_rustup_listing_of(&[]),
            0,
        );
        let host: Host = Host::current();
        let retirement = retire_with(
            &without_a_lock(&rig, &host),
            false,
            Some(an_install_run_nobody_failed()),
            &[],
        )
        .expect("a plan, not a failure");
        assert!(
            retirement.removed.is_empty(),
            "{name}: a toolchain the tuple would have decided about is not removed on a comparison by channel text: \
             {retirement:?}"
        );
        assert!(
            !rig.runner
                .lines()
                .iter()
                .any(|line| return line.starts_with("rustup toolchain uninstall")),
            "{name}: the manager was never asked to remove it: {:?}",
            questions_asked(&rig)
        );
        assert!(
            installs_on_disk(&rig).contains_key("rust"),
            "{name}: the record keeps the install"
        );
        let note: &String = retirement
            .notices
            .iter()
            .find(|line| return line.contains("kept every rustup toolchain"))
            .unwrap_or_else(|| {
                panic!("{name}: one line says the tuple could not be read: {retirement:?}")
            });
        assert!(
            (note.contains("Default host") || note.contains("exited with status")),
            "{name}: the line names what rustup answered: {note}"
        );
        assert_eq!(
            retirement.left.len(),
            1,
            "{name}: the entry keeps its own line: {retirement:?}"
        );
        assert!(
            retirement.left[0]
                .contains("the host tuple that decides which toolchain the channel stable names"),
            "{name}: the line says which question went unanswered: {}",
            retirement.left[0]
        );
    }
}

#[test]
fn the_notice_about_a_question_that_could_not_be_read_comes_before_every_removal_line() {
    // F2 of the second-pass read of 0.2.7-alpha.29: the line about the question that could not be read decides what a
    // run does, so a person reads it before the removals it explains.
    // What: a run that both keeps a rustup toolchain (the tuple is unreadable) and removes a pnpm package.
    // Why: the ordering is visible only when both kinds of line exist; `install` prints the removals before the lines
    //  about what stays, so the notice would otherwise arrive after the removal.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    plant_a_record(
        &rig,
        &[
            an_entry(
                &rig,
                "rust",
                Route::RustupToolchain,
                Manager::Rustup,
                "stable",
                "stable",
                &["rustc"],
            ),
            an_entry(
                &rig,
                "npm:gone",
                Route::Pnpm,
                Manager::Pnpm,
                "gone",
                "1.0.0",
                &["gone"],
            ),
        ],
    );
    rig.runner.fail(
        "rustup show",
        "error: standin rustup show cannot read its settings",
    );
    rig.runner.answer(
        "rustup toolchain list",
        &a_rustup_listing_of(&["stable-x86_64-unknown-linux-gnu".to_string()]),
        0,
    );
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("gone", "1.0.0"), 0);
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(retirement.removed.len(), 1, "{retirement:?}");
    assert_eq!(retirement.notices.len(), 1, "{retirement:?}");
    // What: the report `install` prints from a retirement, which is the order a person reads.
    // Why: the retirement's own lists say nothing about the order of the printed lines, and the report's own function
    //  is where that order is written.
    let report: String = super::sync_report_text::format_sync_report(&super::sync::SyncReport {
        manager_install_notices: retirement.notices.clone(),
        removed_manager_installs: retirement.removed.clone(),
        manager_installs_left: retirement.left.clone(),
        ..Default::default()
    });
    let notice_at: usize = report
        .find("kept every rustup toolchain")
        .unwrap_or_else(|| panic!("the notice is printed: {report}"));
    let removal_at: usize = report
        .find("removed the pnpm package gone")
        .unwrap_or_else(|| panic!("the removal is printed: {report}"));
    assert!(
        notice_at < removal_at,
        "the notice comes before the removal line: {report}"
    );
}

#[test]
fn a_callers_colour_choice_never_reaches_the_rustup_a_run_reads() {
    // L3 of the second-pass read of 0.2.7-alpha.28: rustup reads `RUSTUP_TERM_COLOR` (`src/process.rs`,
    // `color_choice`), and a caller's `always` painted the listing rows and the first line of `show`, which this tool
    // then could not read: both releases forgot every judged rustup record. Every rustup question now carries
    // `RUSTUP_TERM_COLOR=never`, so the caller's setting cannot change an answer.
    let rig = Rig::new();
    let host: Host = Host::current();
    let ctx: Context = without_a_lock(&rig, &host);
    for args in [vec!["show"], vec!["toolchain", "list"]] {
        let request: super::runner::RunRequest = ctx.rustup_query(&args);
        let env = request
            .env
            .as_ref()
            .expect("a rustup question carries its own environment");
        assert_eq!(
            env.get("RUSTUP_TERM_COLOR").map(String::as_str),
            Some("never"),
            "rustup {args:?} carries a colour choice of this tool's own"
        );
        assert_eq!(
            env.get("RUSTUP_AUTO_INSTALL").map(String::as_str),
            Some("0"),
            "rustup {args:?} still cannot install what it is asked about"
        );
    }
}

#[test]
fn a_lock_that_cannot_be_read_keeps_every_install_and_says_so() {
    // F1: a state one worktree is in must not fail a night whose installs all succeeded. The lock cannot be read,
    // so it may ask for the install and nothing proved it unwanted: the entry stays and one line names the file,
    // what is wrong with it and the remedy.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:gone",
        Route::Pnpm,
        Manager::Pnpm,
        "gone",
        "1.0.0",
        &["gone"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    // A directory where the other worktree's lock should be: a path that exists and cannot be read as a lock.
    let other: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("another-worktree");
    fs::create_dir_all(other.join("chromapm.lock.json"))
        .expect("make a directory in the lock's place");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\n\nworktree {}\n",
            rig.scope.root.display(),
            other.display()
        ),
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a lock that cannot be read is a line, not a failure");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert_eq!(retirement.left.len(), 1, "{retirement:?}");
    assert!(
        retirement.left[0].contains("left the pnpm package gone 1.0.0 alone")
            && retirement.left[0].contains(&other.join("chromapm.lock.json").display().to_string())
            && retirement.left[0].contains("cannot be read")
            && retirement.left[0].contains("so nothing it might still ask for is removed"),
        "the line names the install, the file and what the silence means: {}",
        retirement.left[0]
    );
    assert!(
        !questions_asked(&rig)
            .iter()
            .any(|line| return line.contains("remove")),
        "nothing is removed: {:?}",
        rig.runner.lines()
    );
    assert!(
        installs_on_disk(&rig).contains_key("npm:gone"),
        "the entry stays, because nothing proved it unwanted"
    );
}

#[test]
fn a_lock_left_in_the_middle_of_a_merge_keeps_every_install_and_gives_the_remedy() {
    // F1's realistic trigger: the repository merges `origin/main` into branches constantly, and a conflict in
    // `chromapm.lock.json` is an ordinary state of a worktree.
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let other: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("mid-merge");
    fs::create_dir_all(&other).expect("make the other worktree");
    fs::write(
        other.join("chromapm.lock.json"),
        "<<<<<<< HEAD\n{\"schemaVersion\":1,\"tools\":{}}\n=======\n{\"schemaVersion\":1,\"tools\":{}}\n>>>>>>> origin/main\n",
    )
    .expect("write a lock mid-merge");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\n\nworktree {}\n",
            rig.scope.root.display(),
            other.display()
        ),
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a lock mid-merge is a line, not a failure");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        retirement.left[0].contains("is not JSON") && retirement.left[0].contains("merge"),
        "the line names the parse error and the remedy a person can act on: {}",
        retirement.left[0]
    );
    assert!(installs_on_disk(&rig).contains_key("npm:wrangler"));
}

#[test]
fn a_worktree_whose_directory_is_gone_keeps_every_install_and_names_unlock_not_prune() {
    // F1: the words the read found named `git worktree prune`, which does nothing to a locked entry, and `--lockfile`,
    // which `install` does not take.
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\n\nworktree /mnt/offline/tree\nHEAD abc\ndetached\nlocked on a disk that is not mounted\n",
            rig.scope.root.display()
        ),
        0,
    );
    let host: Host = Host::current();
    let retirement =
        retire_with(&without_a_lock(&rig, &host), false, None, &[]).expect("a line, not a failure");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        retirement.left[0].contains("/mnt/offline/tree")
            && retirement.left[0].contains("`git worktree unlock /mnt/offline/tree`")
            && !retirement.left[0].contains("--lockfile"),
        "the remedy works from a shell and for `install`, which takes no --lockfile: {}",
        retirement.left[0]
    );
    assert!(installs_on_disk(&rig).contains_key("npm:wrangler"));
}

#[test]
fn a_checkout_git_cannot_list_keeps_every_install_and_says_which_command_to_run() {
    // F1's last state: a scope root that is no git work tree, which the read staged as exit 1 in all three verbs.
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.fail(
        "git -C",
        "fatal: not a git repository (or any parent up to mount point /)",
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a checkout git cannot list is a line, not a failure");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        retirement.left[0].contains("git can list")
            && retirement.left[0].contains("not a git repository")
            && retirement.left[0].contains("git -C <the checkout> worktree list --porcelain"),
        "the line names git's own words and the command a person runs: {}",
        retirement.left[0]
    );
    assert!(installs_on_disk(&rig).contains_key("npm:wrangler"));
}

#[test]
fn a_lock_that_cannot_be_read_names_the_other_locks_too_when_there_are_more() {
    // A person who repairs one worktree has to know the night will stop there again for the next one.
    let rig = Rig::new();
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:wrangler",
            Route::Pnpm,
            Manager::Pnpm,
            "wrangler",
            "1.2.3",
            &["wrangler"],
        )],
    );
    let first: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("a parent")
        .join("unreadable-one");
    let second: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("a parent")
        .join("unreadable-two");
    for directory in [&first, &second] {
        fs::create_dir_all(directory).expect("make the other worktree");
        fs::write(directory.join("chromapm.lock.json"), "<<<<<<< HEAD\n")
            .expect("write a broken lock");
    }
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\n\nworktree {}\n\nworktree {}\n",
            rig.scope.root.display(),
            first.display(),
            second.display()
        ),
        0,
    );
    let host: Host = Host::current();
    let retirement =
        retire_with(&without_a_lock(&rig, &host), false, None, &[]).expect("a line, not a failure");
    // What: both files, each in a line of its own, and a count that sends a person to those lines.
    // Why: the round that wrote this asked only that a person know the night will stop again at the next one; naming
    //  the second file at all is what the second-pass read of `0.2.7-alpha.26` (L2) found missing, so the count and
    //  the two lines are what this control now holds.
    for directory in [&first, &second] {
        let file: String = directory.join("chromapm.lock.json").display().to_string();
        assert!(
            retirement
                .left
                .iter()
                .any(|line| return line.contains(&file)),
            "{file} is named: {:?}",
            retirement.left
        );
    }
    assert!(
        retirement.left[0].contains("2 known locks could not be read"),
        "{}",
        retirement.left[0]
    );
}

#[test]
fn a_named_lock_that_is_missing_refuses_the_run_instead_of_naming_nothing() {
    let rig = Rig::new();
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:wrangler",
            Route::Pnpm,
            Manager::Pnpm,
            "wrangler",
            "1.2.3",
            &["wrangler"],
        )],
    );
    let missing: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("a parent")
        .join("no-such-lock.json");
    let host: Host = Host::current();
    let error = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        std::slice::from_ref(&missing),
    )
    .expect_err("a named lock that is missing is a refusal");
    assert!(error.text().contains("--lockfile file"), "{}", error.text());
}

#[test]
fn a_text_that_is_not_a_lock_names_nothing_and_is_refused() {
    let file: std::path::PathBuf = std::path::PathBuf::from("/tmp/not-a-lock.json");
    for text in [
        "not json at all",
        "{\"nope\": 1}",
        "{\"schemaVersion\": 1, \"tools\": {\"a\": 1}}",
    ] {
        let error = super::manager_installs::names_in_lock(text, &file, Host::current().family)
            .expect_err("a text that is not a lock is refused");
        // The message reads after the file's own path, which the sentence about it names once.
        assert!(
            !error.text().contains("/tmp/not-a-lock.json"),
            "{text}: the file is named by the sentence, not by the message: {}",
            error.text()
        );
    }
}

#[test]
fn a_dated_nightly_is_left_to_cargo_shadow_lean() {
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "rust",
        Route::RustupToolchain,
        Manager::Rustup,
        "nightly-2026-10-30",
        "nightly-2026-10-30",
        &["rustc"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert_eq!(retirement.forgotten.len(), 1, "{retirement:?}");
    assert!(
        retirement.forgotten[0].contains("`cargo-shadow lean`")
            && retirement.forgotten[0].contains("forgot"),
        "{}",
        retirement.forgotten[0]
    );
    assert!(
        !rig.runner
            .lines()
            .iter()
            .any(|line| return line.starts_with("rustup ")),
        "no rustup is asked at all: {:?}",
        rig.runner.lines()
    );
    assert!(installs_on_disk(&rig).is_empty(), "the entry is forgotten");
}

#[test]
fn a_rustup_toolchain_that_is_not_a_dated_nightly_is_removed_by_this_tool() {
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "rust",
        Route::RustupToolchain,
        Manager::Rustup,
        "1.85.0",
        "1.85.0",
        &["rustc"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner
        .answer("rustup toolchain list", &a_rustup_listing(&["1.85.0"]), 0);
    rig.runner.answer("rustup show", THE_HOST_TUPLE_PRINTED, 0);
    rig.runner
        .answer_after("rustup toolchain uninstall", "rustup toolchain list", "", 0);
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(retirement.removed.len(), 1, "{retirement:?}");
    assert!(
        rig.runner
            .lines()
            .iter()
            .any(|line| return line == "rustup toolchain uninstall 1.85.0"),
        "{:?}",
        rig.runner.lines()
    );
}

#[test]
fn the_raw_lock_reader_names_what_the_decoded_lock_names() {
    // What: every manager row of this repository's own lock, read both ways.
    // Why: the raw reader exists because a foreign worktree's lock may be a format this release refuses to decode,
    //  and it must ask the same question the decoded lock asks, or a removal would judge a name no row ever named.
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(super::scope::LOCK_FILE_NAME);
    let text: String = fs::read_to_string(&path).expect("this repository's lock is readable");
    let parsed = super::lock::parse_lock(ScopeKind::Repo, &text, "chromapm.lock.json")
        .expect("the lock decodes");
    let mut decoded: std::collections::BTreeSet<(String, String)> =
        std::collections::BTreeSet::new();
    for tool in &parsed.lock.tools {
        match tool.declaration.route {
            Route::Pnpm => {
                decoded.insert(("pnpm".to_string(), super::observe::package_name(tool)));
            }
            Route::Uv => {
                decoded.insert(("uv".to_string(), super::observe::package_name(tool)));
            }
            Route::RustupToolchain => {
                decoded.insert(("rustup".to_string(), tool.rustup_channel().to_string()));
            }
            Route::BinSourced => {
                for name in &tool.declaration.bins {
                    decoded.insert(("bin".to_string(), name.clone()));
                }
            }
            _ => {}
        }
    }
    let mut raw: std::collections::BTreeSet<(String, String)> = std::collections::BTreeSet::new();
    for (manager, name) in
        super::manager_installs::names_in_lock(&text, &path, Host::current().family)
            .expect("the raw reader reads it")
            .installs
    {
        raw.insert((manager.as_str().to_string(), name));
    }
    assert_eq!(raw, decoded);
    assert!(
        !decoded.is_empty(),
        "the lock names at least one manager install"
    );
}

//endregion

//region The controls the second-pass read of 0.2.7-alpha.24 found missing

/// What:
/// The rig's record with `entry` superseded by `current`,
/// which is the state a row that moved to another install leaves.
/// Why:
/// The record of a moved row has to keep the install it had,
/// and only the file it wrote can say the tool made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plant_a_moved_row(rig: Rig, superseded: Entry, current: Entry): void
/// ```
fn plant_a_moved_row(
    rig: &Rig,
    superseded: &Entry,
    current: &Entry,
) {
    let mut record: Record = Record::default();
    record.installs.insert(current.id.clone(), current.clone());
    record.superseded.push(superseded.clone());
    write_record(&rig.context(), &record).expect("the record is written");
}

#[test]
fn a_row_that_moved_to_another_route_loses_the_old_install_once_the_new_one_is_made() {
    // H1's third scenario, and M2's: the row `bar` moved from uv to pnpm and pnpm made the install,
    // so the uv tool it had before is the tool's to remove. The record holds both entries, because the chain
    // from `install` to here keeps the old one under `superseded`.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    rig.install_binary("uv", "uv");
    let uv_entry = an_entry(
        &rig,
        "pipx:slopo",
        Route::Uv,
        Manager::Uv,
        "slopo",
        "1.2.3",
        &["slopo"],
    );
    let pnpm_entry = an_entry(
        &rig,
        "pipx:slopo",
        Route::Pnpm,
        Manager::Pnpm,
        "slopo",
        "1.2.3",
        &["slopo"],
    );
    plant_a_moved_row(&rig, &uv_entry, &pnpm_entry);
    rig.runner
        .answer("uv tool list", "slopo v1.2.3\n- slopo\n", 0);
    rig.runner
        .answer_after("uv tool uninstall", "uv tool list", "", 0);
    // The checkout's lock now asks for the pnpm install only, which is the state a route move leaves on disk.
    write_lock_file(&rig, &[]);
    let mut tool = rig.tool("pipx:slopo");
    tool.declaration.route = Route::Pnpm;
    let context: Context = Context {
        scope: &rig.scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &Host::current(),
        tools: std::slice::from_ref(&tool),
    };
    let retirement =
        retire_with(&context, false, Some(an_install_run_nobody_failed()), &[]).expect("a plan");
    assert_eq!(retirement.failed, Vec::new(), "{retirement:?}");
    assert_eq!(retirement.removed.len(), 1, "{retirement:?}");
    assert!(
        retirement.removed[0].contains("removed the uv tool slopo 1.2.3")
            && retirement.removed[0].contains("the row pipx:slopo, which now asks for"),
        "the sentence names the row and what it asks for now: {}",
        retirement.removed[0]
    );
    assert!(
        rig.runner
            .lines()
            .iter()
            .any(|line| return line == "uv tool uninstall slopo"),
        "{:?}",
        rig.runner.lines()
    );
    let after: Record = the_record_on_disk(&rig);
    assert!(
        after.installs.contains_key("pipx:slopo"),
        "the install it asks for now stays"
    );
    assert!(
        after.superseded.is_empty(),
        "the install it replaced is gone from the record"
    );
}

#[test]
fn a_row_that_moved_and_whose_new_install_failed_keeps_the_install_it_had() {
    // H1's route case: the record still names the row's old install, the run that installed the new one failed,
    // so the old install has to stay or the row has nothing.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    rig.install_binary("uv", "uv");
    let uv_entry = an_entry(
        &rig,
        "pipx:slopo",
        Route::Uv,
        Manager::Uv,
        "slopo",
        "1.2.3",
        &["slopo"],
    );
    plant_a_record(&rig, std::slice::from_ref(&uv_entry));
    let mut tool = rig.tool("pipx:slopo");
    tool.declaration.route = Route::Pnpm;
    let context: Context = Context {
        scope: &rig.scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &Host::current(),
        tools: std::slice::from_ref(&tool),
    };
    let failed: [String; 1] = ["pipx:slopo".to_string()];
    let retirement = retire_with(
        &context,
        false,
        Some(an_install_run_with_failures(&failed)),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        rig.runner
            .lines()
            .iter()
            .all(|line| return !line.contains("uninstall")),
        "no removal is started: {:?}",
        rig.runner.lines()
    );
    assert!(
        retirement
            .left
            .iter()
            .any(|line| return line.contains("this run's install of its row failed")),
        "{:?}",
        retirement.left
    );
    assert!(
        installs_on_disk(&rig).contains_key("pipx:slopo"),
        "the install stays"
    );
}

#[test]
fn prune_leaves_a_row_that_now_asks_for_another_install_to_install() {
    // H1's prune scenario: `prune` installs nothing, so it can never know that the new install was made.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    rig.install_binary("uv", "uv");
    let uv_entry = an_entry(
        &rig,
        "pipx:slopo",
        Route::Uv,
        Manager::Uv,
        "slopo",
        "1.2.3",
        &["slopo"],
    );
    plant_a_record(&rig, std::slice::from_ref(&uv_entry));
    let mut tool = rig.tool("pipx:slopo");
    tool.declaration.route = Route::Pnpm;
    let context: Context = Context {
        scope: &rig.scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &Host::current(),
        tools: std::slice::from_ref(&tool),
    };
    let retirement = retire_with(&context, false, None, &[]).expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        retirement.left.iter().any(|line| {
            return line.contains("which now asks for")
                && line.contains("only an `install` that makes that install");
        }),
        "{:?}",
        retirement.left
    );
    assert!(
        questions_asked(&rig).is_empty(),
        "no manager is asked: {:?}",
        rig.runner.lines()
    );
    assert!(installs_on_disk(&rig).contains_key("pipx:slopo"));
}

#[test]
fn a_half_removed_bin_row_whose_second_program_is_still_listed_keeps_its_entry() {
    // M5: one program's removal ran and the other's did not, so the entry is not gone.
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("bin", "bin");
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "multi",
            Route::BinSourced,
            Manager::Bin,
            "",
            "1.0.0",
            &["one", "two"],
        )],
    );
    rig.runner.answer_after(
        "bin remove",
        "bin list",
        "two  1.0.0  https://example.test  ok\n",
        0,
    );
    rig.runner.answer(
        "bin list",
        "one  1.0.0  https://example.test  ok\ntwo  1.0.0  https://example.test  ok\n",
        0,
    );
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.forgotten.is_empty(), "{retirement:?}");
    assert_eq!(retirement.failed.len(), 1, "{retirement:?}");
    assert!(
        retirement.failed[0].1.contains("still lists it at 1.0.0"),
        "{}",
        retirement.failed[0].1
    );
    assert!(
        installs_on_disk(&rig).contains_key("multi"),
        "a program of the row is still installed, so the record keeps the entry"
    );
}

#[test]
fn a_pre_release_of_the_recorded_version_stays() {
    // M7: the version is the identity for a package, a tool and a program, so only an equal one is this tool's.
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("pnpm", "pnpm");
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:foo",
            Route::Pnpm,
            Manager::Pnpm,
            "foo",
            "1.0.0",
            &["foo"],
        )],
    );
    rig.runner.answer(
        "pnpm list --global",
        &a_pnpm_listing("foo", "1.0.0-beta.1"),
        0,
    );
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        retirement.left[0].contains("at 1.0.0-beta.1")
            && retirement.left[0].contains("this tool installed 1.0.0"),
        "{}",
        retirement.left[0]
    );
    assert!(
        !rig.runner
            .lines()
            .iter()
            .any(|line| return line.contains("remove --global")),
        "nothing is removed: {:?}",
        rig.runner.lines()
    );
}

#[test]
fn a_pnpm_listing_that_is_not_json_is_a_question_that_could_not_be_asked() {
    // M4: pnpm exiting 0 with a banner on stdout used to read as an empty listing.
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:gone",
        Route::Pnpm,
        Manager::Pnpm,
        "gone",
        "1.0.0",
        &["gone"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "pnpm list --global",
        "Update available! 11.0.0 -> 12.0.0",
        0,
    );
    match ask_the_manager(&without_a_lock(&rig, &host), &entry) {
        super::manager_installs::ManagerAnswer::CannotAsk {
            why,
        } => assert!(why.contains("cannot read as JSON"), "{why}"),
        other => panic!("a listing this release cannot read must not read as absent: {other:?}"),
    }
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.forgotten.is_empty(), "{retirement:?}");
    assert!(
        installs_on_disk(&rig).contains_key("npm:gone"),
        "the entry stays"
    );
}

#[test]
fn a_uv_listing_that_warns_about_a_broken_tool_is_a_question_that_could_not_be_asked() {
    // M4: `uv tool list` skips a tool whose environment is broken and warns on stderr.
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("uv", "uv");
    let entry = an_entry(
        &rig,
        "pipx:bar",
        Route::Uv,
        Manager::Uv,
        "bar",
        "2.0.0",
        &["bar"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    // `uv tool list` exits 0, prints no row for a tool whose receipt is broken, and says why on stderr.
    rig.runner.answer_streams(
        "uv tool list",
        "",
        "warning: tool 'bar' is missing the receipt, ignoring it\n",
        0,
    );
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.forgotten.is_empty(), "{retirement:?}");
    assert!(
        installs_on_disk(&rig).contains_key("pipx:bar"),
        "the entry stays"
    );
}

#[test]
fn an_entry_whose_package_or_program_starts_with_a_dash_names_no_install() {
    // L1: the tool writes every name it records from a lock, so such a name can only come from an edited file.
    let rig = Rig::new();
    let file = record_file(&rig.context());
    fs::create_dir_all(file.parent().expect("a parent")).expect("make the launcher directory");
    fs::write(
        &file,
        "{\n  \"installs\": {\n    \"npm:gone\": {\n      \"scope\": \"/x\",\n      \"route\": \"pnpm\",\n      \"manager\": \"pnpm\",\n      \"package\": \"--help\",\n      \"version\": \"1.0.0\"\n    },\n    \"ripgrep\": {\n      \"scope\": \"/x\",\n      \"route\": \"bin-sourced\",\n      \"manager\": \"bin\",\n      \"package\": \"\",\n      \"version\": \"1.0.0\",\n      \"programs\": [\"--force\"]\n    }\n  }\n}\n",
    )
    .expect("write the record");
    let (record, unreadable): (Record, Option<String>) = read_record(ScopeKind::Repo, &file);
    assert_eq!(
        unreadable, None,
        "the text is a record, and two entries of it name no install"
    );
    assert!(
        record.installs.is_empty(),
        "a name that would reach a manager's command line as an option names no install"
    );
}

#[test]
fn a_removal_whose_record_cannot_be_written_names_both_the_removal_and_the_failure() {
    // L3: the package went and the file could not be written; both facts are the report's.
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("pnpm", "pnpm");
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:gone",
            Route::Pnpm,
            Manager::Pnpm,
            "gone",
            "1.0.0",
            &["gone"],
        )],
    );
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("gone", "1.0.0"), 0);
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    // A file where the record's temporary sibling has to go: the record cannot be published.
    let launcher: std::path::PathBuf = rig.scope.launcher_dir.clone();
    fs::create_dir_all(&launcher).expect("make the launcher directory");
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    );
    let outcome =
        retirement.expect("a removal that happened is reported even when the write fails");
    assert_eq!(outcome.removed.len(), 1, "{outcome:?}");
    assert!(!installs_on_disk(&rig).contains_key("npm:gone"));
}

#[test]
fn the_same_checkout_through_a_symbolic_link_is_one_scope() {
    // L4: a record written through the link is this scope's record, not another scope's.
    let rig = Rig::new();
    let link: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("the-same-checkout");
    std::os::unix::fs::symlink(&rig.scope.root, &link).expect("link the checkout");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    let mut through_the_link: Entry = entry.clone();
    through_the_link.scope = link.to_string_lossy().to_string();
    plant_a_record(&rig, std::slice::from_ref(&through_the_link));
    let plan = plan_the_retirement(
        &rig.context(),
        &the_held_record(&rig),
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(
        plan.held[0].record.installs.contains_key("npm:wrangler"),
        "the entry the link's spelling wrote is this scope's: {plan:?}"
    );
    assert!(
        plan.left
            .iter()
            .all(|line| return !line.contains("left the pnpm package")),
        "nothing is treated as another scope's: {:?}",
        plan.left
    );
}

#[test]
fn a_machine_wide_lock_names_an_install_a_checkout_dropped() {
    // H2: the account's managers install for the machine-wide scope as well as for every checkout.
    let rig = Rig::new();
    let host: Host = Host::current();
    let entry = an_entry(
        &rig,
        "npm:foo",
        Route::Pnpm,
        Manager::Pnpm,
        "foo",
        "1.0.0",
        &["foo"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let machine_wide: std::path::PathBuf = rig
        .scope
        .other_scope_lock
        .clone()
        .expect("a repository scope names the machine-wide lock");
    fs::create_dir_all(machine_wide.parent().expect("a parent"))
        .expect("make the config directory");
    fs::write(&machine_wide, a_lock_naming_a_pnpm_package("foo"))
        .expect("write the machine-wide lock");
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        retirement.left[0].contains("still names it")
            && retirement.left[0].contains(&machine_wide.display().to_string()),
        "the sentence names the machine-wide lock: {}",
        retirement.left[0]
    );
    assert!(
        installs_on_disk(&rig).contains_key("npm:foo"),
        "the install stays"
    );
}

#[test]
fn an_install_a_worktree_recorded_is_removed_once_no_lock_names_it() {
    // M3: the checkout that keeps the row is the one able to see the worktree's record.
    let rig = Rig::new();
    let host: Host = Host::current();
    rig.install_binary("pnpm", "pnpm");
    let other: std::path::PathBuf =
        with_another_worktree(&rig, "{\"schemaVersion\":1,\"tools\":{}}");
    let mut entry = an_entry(
        &rig,
        "npm:foo",
        Route::Pnpm,
        Manager::Pnpm,
        "foo",
        "1.0.0",
        &["foo"],
    );
    entry.scope = other.to_string_lossy().to_string();
    let mut their_record: Record = Record::default();
    their_record.installs.insert("npm:foo".to_string(), entry);
    super::manager_installs::write_record_at(
        &other
            .join(".cache")
            .join("toolchain-launchers")
            .join(".manager-installs.json"),
        &their_record,
    )
    .expect("write the worktree's record");
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("foo", "1.0.0"), 0);
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(retirement.removed.len(), 1, "{retirement:?}");
    let theirs: Record = super::manager_installs::the_record_after(
        ScopeKind::Repo,
        &other
            .join(".cache")
            .join("toolchain-launchers")
            .join(".manager-installs.json"),
    );
    assert!(
        theirs.installs.is_empty(),
        "the removal is written back to the record the entry lives in"
    );
}

//endregion

#[test]
fn a_record_this_release_cannot_read_is_refused_with_both_ways_out() {
    // M6: `list` and `install` both read the record, so both have to say what a person can do about a broken one.
    let rig = Rig::new();
    let file = record_file(&rig.context());
    fs::create_dir_all(file.parent().expect("a parent")).expect("make the launcher directory");
    fs::write(
        &file,
        "{\n  \"installs\": {\n    \"npm:foo\": {\n      \"scope\": \"x",
    )
    .expect("write a truncated record");
    let error =
        leftovers(&rig.context()).expect_err("a record this release cannot read is refused");
    assert!(
        error.text().contains(&file.display().to_string())
            && error.text().contains("restore it from a copy")
            && error.text().contains("delete it"),
        "the sentence names the file and both ways out: {}",
        error.text()
    );
}

#[test]
fn list_counts_only_the_installs_install_would_remove() {
    // L8: an install another program made since is a line `list` prints, not one it counts as the tool's own.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    plant_a_record(
        &rig,
        &[an_entry(
            &rig,
            "npm:gone",
            Route::Pnpm,
            Manager::Pnpm,
            "gone",
            "1.0.0",
            &["gone"],
        )],
    );
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("gone", "1.1.0"), 0);
    let preview = leftovers(&rig.context()).expect("a preview");
    assert!(preview.removals.is_empty(), "{preview:?}");
    assert_eq!(preview.stays.len(), 1, "{preview:?}");
    assert!(
        preview.stays[0].contains("at 1.1.0"),
        "the line says what the manager holds now: {}",
        preview.stays[0]
    );
    assert!(
        !preview.drifted,
        "a line about someone else's install is not drift"
    );
}

#[test]
fn a_forgotten_rustup_entry_names_its_channel_once() {
    // L5: a rustup entry's package is the channel the toolchain is called, so the sentence must not say it twice.
    let rig = Rig::new();
    let host = Host::current();
    let entry = an_entry(
        &rig,
        "rust",
        Route::RustupToolchain,
        Manager::Rustup,
        "1.85.0",
        "1.85.0",
        &["rustc"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    // What: the host tuple, so the plan compares the channel by the directory rustup resolves it to.
    // Why: a run that could not read it keeps every rustup entry (F2), which is a different state from the one this
    //  control is about: a manager that lists nothing at all.
    rig.runner.answer(
        "rustup show",
        "Default host: x86_64-unknown-linux-gnu\nrustup home:  /nowhere\n",
        0,
    );
    rig.runner.answer("rustup toolchain list", "", 0);
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(retirement.forgotten.len(), 1, "{retirement:?}");
    assert_eq!(
        retirement.forgotten[0],
        "forgot the record of the rustup toolchain 1.85.0 (it was installed for the row rust): rustup no longer lists it"
    );
}

#[test]
fn a_program_in_uvs_link_folder_is_not_called_one_uv_placed() {
    // L5: that folder is also the machine-wide scope's link folder, so a name in it is not uv's by right.
    let rig = Rig::new();
    fs::create_dir_all(&rig.scope.exposure_dir).expect("make the farm");
    let program: std::path::PathBuf =
        super::layout::uv_tool_bin_dir(&rig.env, &rig.scope.home).join("orphan");
    std::os::unix::fs::symlink(&program, rig.scope.exposure_dir.join("orphan")).expect("link it");
    rig.install_binary("uv", "uv");
    rig.runner.answer("uv tool list", "", 0);
    let host: Host = Host::current();
    let sentences: Vec<String> = leftovers_nothing_records(&without_a_lock(&rig, &host));
    assert_eq!(sentences.len(), 1, "{sentences:?}");
    assert!(
        sentences[0].contains("the folder uv links a tool's programs into"),
        "the sentence does not claim uv put it there: {}",
        sentences[0]
    );
}

#[test]
fn prune_names_the_version_a_row_asks_for_without_renewing_the_record() {
    // `prune` installs nothing, so its record keeps the version the manager holds and says so.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let mut tool = rig.tool("npm:wrangler");
    tool.version = "2.0.0".to_string();
    let context: Context = Context {
        scope: &rig.scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &Host::current(),
        tools: std::slice::from_ref(&tool),
    };
    let retirement = retire_with(&context, false, None, &[]).expect("a plan");
    assert!(
        retirement.left.iter().any(|line| {
            return line.contains("which now names 2.0.0") && line.contains("renews this record");
        }),
        "{:?}",
        retirement.left
    );
    assert_eq!(
        installs_on_disk(&rig)["npm:wrangler"].version,
        "1.2.3",
        "the record still names the version the manager holds"
    );
}

//region The controls the second-pass read of 0.2.7-alpha.25 found missing

#[test]
fn an_install_run_that_installed_nothing_does_not_renew_the_record() {
    // F2 (a): the lock moved to 1.1.0 and a person had already installed it, so this run installed nothing.
    // The record keeps naming what this tool put there, and the person's install stops reading as the tool's,
    // which is what removes it with the row otherwise.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let mut tool = rig.tool("npm:wrangler");
    tool.version = "2.0.0".to_string();
    let context: Context = Context {
        scope: &rig.scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &Host::current(),
        tools: std::slice::from_ref(&tool),
    };
    let plan = plan_the_retirement(
        &context,
        &the_held_record(&rig),
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(plan.removals.is_empty(), "{plan:?}");
    assert_eq!(
        installs_on_disk(&rig)["npm:wrangler"].version,
        "1.2.3",
        "the record keeps naming the version this tool installed, because this run installed nothing"
    );
    assert!(
        plan.left
            .iter()
            .any(|line| return line.contains("this tool installed nothing for it")),
        "the line says why the record did not follow the row: {:?}",
        plan.left
    );
    assert!(
        rig.runner.lines().is_empty(),
        "no program is started: {:?}",
        rig.runner.lines()
    );
}

#[test]
fn an_install_a_person_made_at_the_new_version_stays_when_the_row_leaves() {
    // F2's second half, as the repository reaches it: the nightly lock moved, a person had already installed the
    // new version, so the run installed nothing and the record still names the old one. On the night the row
    // leaves, the manager lists the person's version, which is not the version the record names, so the install
    // is left and named with the command that removes it.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    // The person's install of 2.0.0 is what the manager holds, and the record still names 1.2.3.
    rig.runner.answer(
        "pnpm list --global",
        &a_pnpm_listing("wrangler", "2.0.0"),
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        retirement.left[0].contains("at 2.0.0")
            && retirement.left[0].contains("this tool installed 1.2.3")
            && retirement.left[0].contains("`pnpm remove --global wrangler`"),
        "the person's install stays and the line says how to remove it: {}",
        retirement.left[0]
    );
    assert!(
        installs_on_disk(&rig).is_empty(),
        "the record forgets an install it no longer speaks for"
    );
}

#[test]
fn a_rustup_channel_that_moved_leaves_the_older_toolchain_once_the_new_one_is_installed() {
    // F5: `1.80.0` to `1.81.0`, not a dated nightly. The install of the new channel succeeded, so the old one is a
    // row's old install and this tool removes it; before this, the row was read as still asking for its entry and
    // the older toolchain stayed on the machine in no record and with no line.
    let rig = Rig::new();
    rig.install_binary("rust", "rustup");
    let entry = an_entry(
        &rig,
        "rust",
        Route::RustupToolchain,
        Manager::Rustup,
        "1.80.0",
        "1.80.0",
        &["rustc"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let mut tool = rig.tool("rust");
    tool.declaration.package_id = Some("1.81.0".to_string());
    tool.version = "1.81.0".to_string();
    write_the_lock_holding(&rig, std::slice::from_ref(&tool));
    let context: Context = Context {
        scope: &rig.scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &Host::current(),
        tools: std::slice::from_ref(&tool),
    };
    rig.runner.answer(
        "rustup toolchain list",
        &a_rustup_listing(&["1.80.0", "1.81.0"]),
        0,
    );
    rig.runner.answer("rustup show", THE_HOST_TUPLE_PRINTED, 0);
    rig.runner
        .answer_after("rustup toolchain uninstall", "rustup toolchain list", "", 0);
    let installed: [String; 1] = ["rust".to_string()];
    let this_run: ThisRun = ThisRun {
        installed: &installed,
        failed: &[],
    };
    let retirement = retire_with(&context, false, Some(this_run), &[]).expect("a plan");
    assert_eq!(retirement.removed.len(), 1, "{retirement:?}");
    assert!(
        retirement.removed[0].contains("removed the rustup toolchain 1.80.0")
            && retirement.removed[0].contains("now asks for the rustup toolchain 1.81.0"),
        "{}",
        retirement.removed[0]
    );
    assert!(
        rig.runner
            .lines()
            .iter()
            .any(|line| return line == "rustup toolchain uninstall 1.80.0"),
        "{:?}",
        rig.runner.lines()
    );
}

#[test]
fn a_dated_nightly_whose_row_moved_is_left_to_lean_with_the_sentence() {
    // F5 for the channel this repository actually uses: the older nightly is not this tool's to uninstall,
    // and the line says whose it is rather than leaving the toolchain unnamed.
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "rust",
        Route::RustupToolchain,
        Manager::Rustup,
        "nightly-2026-10-30",
        "nightly-2026-10-30",
        &["rustc"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let mut tool = rig.tool("rust");
    tool.declaration.package_id = Some("nightly-2026-10-31".to_string());
    tool.version = "nightly-2026-10-31".to_string();
    write_the_lock_holding(&rig, std::slice::from_ref(&tool));
    let context: Context = Context {
        scope: &rig.scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &Host::current(),
        tools: std::slice::from_ref(&tool),
    };
    let installed: [String; 1] = ["rust".to_string()];
    let this_run: ThisRun = ThisRun {
        installed: &installed,
        failed: &[],
    };
    let retirement = retire_with(&context, false, Some(this_run), &[]).expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert_eq!(retirement.forgotten.len(), 1, "{retirement:?}");
    assert!(
        retirement.forgotten[0].contains("nightly-2026-10-30")
            && retirement.forgotten[0].contains("`cargo-shadow lean`")
            && retirement.forgotten[0].contains("when that command runs"),
        "the line names the toolchain and says when lean retires it: {}",
        retirement.forgotten[0]
    );
    assert!(
        !rig.runner
            .lines()
            .iter()
            .any(|line| return line.starts_with("rustup ")),
        "no rustup is asked at all: {:?}",
        rig.runner.lines()
    );
}

#[test]
fn a_uv_tool_another_lock_spells_with_a_capital_is_named() {
    // F4: uv normalises a tool's name, so `pipx:Bar` in another worktree names the tool `bar` this record holds.
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "pipx:bar",
        Route::Uv,
        Manager::Uv,
        "bar",
        "2.0.0",
        &["bar"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let other: std::path::PathBuf = with_another_worktree(
        &rig,
        r#"{"schemaVersion":1,"tools":{"pipx:Bar":{"request":"pipx:Bar@latest","version":"2.0.0","route":"uv","bins":["bar"]}}}"#,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        retirement.left[0].contains(&other.join("chromapm.lock.json").display().to_string()),
        "the lock that still asks for it is named: {}",
        retirement.left[0]
    );
}

#[test]
fn a_row_whose_os_is_null_names_its_install() {
    // F4's other half, and the one the many-worktree fixture caught: the lock of `e7e3be50ab` writes
    // `"os": null` on every row, and a reader that refused it would make every worktree on an older commit
    // unreadable, which is the state the raw reader exists to read.
    let text: &str = r#"{"schemaVersion":1,"tools":{"npm:foo":{"request":"npm:foo@1.0.0","version":"1.0.0","route":"pnpm","bins":["foo"],"os":null}}}"#;
    let read = super::manager_installs::names_in_lock(
        text,
        &std::path::PathBuf::from("/x/chromapm.lock.json"),
        Host::current().family,
    )
    .expect("a null `os` is the older locks' spelling for every family");
    assert_eq!(
        read.installs,
        vec![(Manager::Pnpm, "foo".to_string())],
        "the install is named"
    );
    // A string where the list belongs is refused rather than read as one family.
    let wrong: &str = r#"{"schemaVersion":1,"tools":{"npm:foo":{"request":"npm:foo@1.0.0","version":"1.0.0","route":"pnpm","os":"linux"}}}"#;
    assert!(
        super::manager_installs::names_in_lock(
            wrong,
            &std::path::PathBuf::from("/x/chromapm.lock.json"),
            Host::current().family
        )
        .is_err(),
        "a text this release cannot read as a family list is refused"
    );
}

#[test]
fn a_row_for_another_operating_system_names_no_install_here() {
    // F4: the decoded lock skips a row whose `os` excludes this machine, so the raw reader has to skip it too;
    // otherwise the install stays for ever on the word of a row that would never be installed here.
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:foo",
        Route::Pnpm,
        Manager::Pnpm,
        "foo",
        "1.0.0",
        &["foo"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let other_family: &str = if Host::current().family == super::model::OsFamily::parse("windows") {
        "linux"
    } else {
        "windows"
    };
    let _other: std::path::PathBuf = with_another_worktree(
        &rig,
        &format!(
            r#"{{"schemaVersion":1,"tools":{{"npm:foo":{{"request":"npm:foo@1.0.0","version":"1.0.0","route":"pnpm","bins":["foo"],"os":["{other_family}"]}}}}}}"#
        ),
    );
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("foo", "1.0.0"), 0);
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(
        retirement.removed.len(),
        1,
        "a row for another family asks for nothing on this machine: {retirement:?}"
    );
}

#[test]
fn list_names_an_install_it_keeps_because_a_known_lock_still_asks() {
    // F3: `list`'s summary is what a person reads first, and it said `tools in sync` alone while two recorded
    // installs for rows that have left were still installed and named above it.
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:gone",
        Route::Pnpm,
        Manager::Pnpm,
        "gone",
        "1.0.0",
        &["gone"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let _other: std::path::PathBuf =
        with_another_worktree(&rig, &a_lock_naming_a_pnpm_package("gone"));
    // The scope's own plan and lock declare no row, so nothing is absent from this machine and the report's
    // summary is the `in sync` arm.
    fs::write(
        &rig.scope.plan_file,
        "{\n  \"schemaVersion\": 1,\n  \"tools\": {}\n}\n",
    )
    .expect("write an empty plan");
    write_the_lock_holding(&rig, &[]);
    let status = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("a report");
    assert!(
        status
            .text
            .contains("1 install this tool made for a row that has left stays because a known lock still names it"),
        "the summary says what install will do with it: {}",
        status.text
    );
    assert!(
        !status.drifted,
        "an install a known lock names is not drift"
    );
}

#[test]
fn list_counts_an_install_a_lock_it_could_not_read_keeps() {
    // F3 and F1 together: an install an unreadable lock keeps is not drift, and the summary says why it stays
    // rather than reading `tools in sync` alone.
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:gone",
        Route::Pnpm,
        Manager::Pnpm,
        "gone",
        "1.0.0",
        &["gone"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let _other: std::path::PathBuf = with_another_worktree(&rig, "<<<<<<< HEAD\n");
    fs::write(
        &rig.scope.plan_file,
        "{\n  \"schemaVersion\": 1,\n  \"tools\": {}\n}\n",
    )
    .expect("write an empty plan");
    write_the_lock_holding(&rig, &[]);
    let status = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("a report");
    assert!(
        status
            .text
            .contains("1 install this tool made for a row that has left stays because a known lock could not be read"),
        "the summary says why the install stays: {}",
        status.text
    );
    assert!(
        !status.drifted,
        "an install no readable lock contradicts is not drift"
    );
}

/// What:
/// The toolchain names `cargo-shadow lean` retires and the ones it leaves alone,
/// as `(name, whether lean retires it)`,
/// read from this crate's copy of the one list both crates' controls read.
/// Why:
/// A name is the whole of what the rule decides,
/// so a list of names is what turns a copy of the rule into something a control can hold to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDatesLeanRetires(): [string, boolean][]
/// ```
fn the_dates_lean_retires() -> Vec<(String, bool)> {
    let text: &str = include_str!("manager_installs/dates_lean_retires.txt");
    let mut names: Vec<(String, bool)> = Vec::new();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // What: the sign that says which arm the name belongs to, and the name itself.
        // Why: one line per name, so a person adding a name does not have to know which of two lists to edit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const verdict = line.at(0); const name = line.slice(1);
        // ```
        let (verdict, name) = match line.split_at_checked(1) {
            Some((sign, rest)) => (sign, rest),
            None => panic!("{line:?} is a line without a sign"),
        };
        match verdict {
            "+" => names.push((name.to_string(), true)),
            "-" => names.push((name.to_string(), false)),
            other => panic!("{other:?} is not a sign this list knows"),
        }
    }
    assert!(!names.is_empty(), "the list names no toolchain");
    return names;
}

#[test]
fn only_the_names_cargo_shadow_retires_are_dated_nightlies() {
    // What: every name of this crate's copy of the list `cargo-shadow` retires by.
    // Why: two commands that uninstalled the same toolchain could not agree about which one to keep, so this
    //  crate's predicate has to answer what lean's does about every name the list holds; a change in either
    //  copy of the rule fails here or in `package/cargo-shadow/cli`'s own control over the same list.
    for (name, lean_retires_it) in the_dates_lean_retires() {
        assert_eq!(
            super::manager_installs::is_a_dated_nightly(&name),
            lean_retires_it,
            "{name}"
        );
    }
}

#[test]
fn the_two_copies_of_the_dates_lean_retires_are_one_file() {
    // F7: the corpus is one list, kept beside each crate because the two are published separately, so a change
    // to one copy alone has to fail here rather than let the two crates answer differently about a name.
    let workspace: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..");
    let here: &str = include_str!("manager_installs/dates_lean_retires.txt");
    let lean: String = fs::read_to_string(
        workspace
            .join("package")
            .join("cargo-shadow")
            .join("cli")
            .join("src")
            .join("dates_lean_retires.txt"),
    )
    .expect("cargo-shadow's copy of the list is readable");
    assert_eq!(
        here, lean,
        "the two copies of the list of names lean retires have to be the same list"
    );
}

//endregion

//region A rustup channel is named by the toolchain it resolves to, and a uv tool by uv's own name rule

#[test]
fn a_rustup_listing_names_a_channel_only_by_the_toolchain_that_channel_resolves_to() {
    // M1 of the second-pass read of 0.2.7-alpha.26: a row whose channel is a bare or numbered name was taken for
    // present by any listing row that began with `<channel>-`, so a dated nightly beside the bare `nightly`, or
    // `1.80.0-beta.1` beside `1.80.0`, left the toolchain removed and every later `install` failing.
    // rustup installs a channel as `<channel>[-<date>]-<host triple>` and prints that name (`src/dist/mod.rs`,
    // `ToolchainDesc`'s `Display`, and its `ParsedToolchainDesc` regex; a real `rustup toolchain list` printed these
    // rows in this round's probe), so only the text after the channel and its date may be a host
    // triple, and `1.80.0-beta.1` is a channel of its own rather than a target of `1.80.0`.
    let cases: [(&str, &[&str], bool); 7] = [
        ("nightly", &["nightly-x86_64-unknown-linux-gnu"], true),
        (
            "nightly",
            &[
                "nightly-x86_64-unknown-linux-gnu",
                "nightly-2026-11-16-x86_64-unknown-linux-gnu",
            ],
            true,
        ),
        (
            "nightly",
            &["nightly-2026-11-16-x86_64-unknown-linux-gnu"],
            false,
        ),
        ("1.80.0", &["1.80.0-x86_64-unknown-linux-gnu"], true),
        (
            "1.80.0",
            &[
                "1.80.0-beta.1-x86_64-unknown-linux-gnu",
                "1.80.0-x86_64-unknown-linux-gnu",
            ],
            true,
        ),
        ("1.80.0", &["1.80.0-beta.1-x86_64-unknown-linux-gnu"], false),
        ("nightly", &["nightly-mytoolchain"], false),
    ];
    for (channel, listing, listed) in cases {
        let rig = Rig::new();
        let entry = an_entry(
            &rig,
            "rust",
            Route::RustupToolchain,
            Manager::Rustup,
            channel,
            channel,
            &["rustc"],
        );
        let names: Vec<String> = listing
            .iter()
            .map(|name| return (*name).to_string())
            .collect();
        rig.runner
            .answer("rustup toolchain list", &a_rustup_listing_of(&names), 0);
        rig.runner.answer("rustup show", THE_HOST_TUPLE_PRINTED, 0);
        let answer: ManagerAnswer =
            ask_the_manager(&without_a_lock(&rig, &Host::current()), &entry);
        assert_eq!(
            answer == ManagerAnswer::Absent,
            !listed,
            "{channel:?} against {listing:?} answered {answer:?}"
        );
    }
}

#[test]
fn a_uv_tool_another_worktree_spells_with_an_underscore_or_a_dot_is_the_tool_the_record_names() {
    // M2: uv folds every run of `-`, `_` and `.` into one hyphen and lower-cases the rest (`crates/uv-normalize`,
    // `normalize`, which a real `uv tool install python_dotenv` confirmed in this round's probe), so `foo_bar`,
    // `foo.bar` and `Foo_Bar` all name
    // the tool `foo-bar` a checkout recorded. Only the lower-case half was applied before, so the checkout's row
    // leaving removed the tool another worktree's lock still names.
    for spelling in ["foo_bar", "foo.bar", "Foo_Bar"] {
        let rig = Rig::new();
        rig.install_binary("uv", "uv");
        // What: the listing uv gives for the recorded tool and for nothing else.
        // Why: a uv that lists nothing for a name it does not hold would make every case below read as "forgotten"
        //  rather than "kept because a lock names it", and the control at the end of this test is the other name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rig.runner.answer('uv tool list', 'foo-bar v2.0.0\n- foo-bar\n', 0);
        // ```
        rig.runner
            .answer("uv tool list", "foo-bar v2.0.0\n- foo-bar\n", 0);
        let entry = an_entry(
            &rig,
            "pipx:foo-bar",
            Route::Uv,
            Manager::Uv,
            "foo-bar",
            "2.0.0",
            &["foo-bar"],
        );
        plant_a_record(&rig, std::slice::from_ref(&entry));
        let other: std::path::PathBuf =
            with_another_worktree(&rig, &a_lock_naming_a_uv_package(spelling));
        let host: Host = Host::current();
        let retirement = retire_with(
            &without_a_lock(&rig, &host),
            false,
            Some(an_install_run_nobody_failed()),
            &[],
        )
        .expect("a plan");
        assert!(
            retirement.removed.is_empty(),
            "{spelling}: the tool another lock names must stay: {retirement:?}"
        );
        assert!(
            retirement.left[0].contains("still names it")
                && retirement.left[0]
                    .contains(&other.join("chromapm.lock.json").display().to_string()),
            "{spelling}: the line names the lock that still asks for it: {}",
            retirement.left[0]
        );
    }
    // The control: a name uv folds to something else is another tool, and the install leaves.
    let rig = Rig::new();
    rig.install_binary("uv", "uv");
    let entry = an_entry(
        &rig,
        "pipx:foo-bar",
        Route::Uv,
        Manager::Uv,
        "foo-bar",
        "2.0.0",
        &["foo-bar"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let _other: std::path::PathBuf =
        with_another_worktree(&rig, &a_lock_naming_a_uv_package("bar"));
    rig.runner
        .answer("uv tool list", "foo-bar v2.0.0\n- foo-bar\n", 0);
    rig.runner
        .answer_after("uv tool uninstall", "uv tool list", "No tools installed", 0);
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(
        retirement.removed.len(),
        1,
        "another uv tool is not the recorded one: {retirement:?}"
    );
}

#[test]
fn a_listed_worktree_whose_directory_holds_no_git_is_a_lock_that_could_not_be_read() {
    // M3: a registered worktree whose directory is an empty mount point (its disk is not mounted) has no lock to
    // read, and the run read that as a lock declaring nothing, so it removed the installs only that worktree's lock
    // names. git still lists the entry and marks it prunable, and the directory holds no `.git` entry, which is the
    // one sign an unmounted disk and a directory a person emptied share.
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:foo",
        Route::Pnpm,
        Manager::Pnpm,
        "foo",
        "1.0.0",
        &["foo"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "pnpm list --global",
        a_pnpm_listing("foo", "1.0.0").as_str(),
        0,
    );
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let mount_point: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("an-unmounted-disk");
    fs::create_dir_all(&mount_point).expect("make the empty mount point");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\nHEAD abc\n\nworktree {}\nHEAD def\ndetached\nprunable gitdir file points to non-existent location\n",
            rig.scope.root.display(),
            mount_point.display()
        ),
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("an empty mount point is a line, not a failure");
    assert!(
        retirement.removed.is_empty(),
        "what the worktree's lock may name stays: {retirement:?}"
    );
    assert!(
        retirement.left.iter().any(|line| {
            return line.contains("marks prunable while its directory is still there")
                && line.contains("git worktree prune");
        }),
        "the line says what the directory is and the remedy that clears the entry: {:?}",
        retirement.left
    );
    assert!(
        !questions_asked(&rig)
            .iter()
            .any(|line| return line.contains("remove")),
        "nothing is removed: {:?}",
        rig.runner.lines()
    );
    // The control: a directory with no `.git` that git does not list is not a worktree of this repository at all,
    // so its absence still names nothing.
    let unlisted: Rig = Rig::new();
    unlisted.install_binary("pnpm", "pnpm");
    plant_a_record(
        &unlisted,
        &[an_entry(
            &unlisted,
            "npm:foo",
            Route::Pnpm,
            Manager::Pnpm,
            "foo",
            "1.0.0",
            &["foo"],
        )],
    );
    let emptied: std::path::PathBuf = unlisted
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("a-directory-a-person-emptied");
    fs::create_dir_all(&emptied).expect("make the emptied directory");
    unlisted.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD abc\n", unlisted.scope.root.display()),
        0,
    );
    unlisted.runner.answer(
        "pnpm list --global",
        a_pnpm_listing("foo", "1.0.0").as_str(),
        0,
    );
    unlisted.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let control = retire_with(
        &without_a_lock(&unlisted, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(
        control.removed.len(),
        1,
        "a path git does not list names nothing: {control:?}"
    );
}

#[test]
fn every_unreadable_lock_is_named_in_a_line_of_its_own() {
    // L2: with several unreadable locks the line for each kept install named the first and said "and N more locks
    // could not be read", so the other files and their own remedies were never named.
    let rig = Rig::new();
    let by_pnpm = an_entry(
        &rig,
        "npm:foo",
        Route::Pnpm,
        Manager::Pnpm,
        "foo",
        "1.0.0",
        &["foo"],
    );
    let by_uv = an_entry(
        &rig,
        "pipx:bar",
        Route::Uv,
        Manager::Uv,
        "bar",
        "2.0.0",
        &["bar"],
    );
    plant_a_record(&rig, &[by_pnpm, by_uv]);
    let parent: &std::path::Path = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent");
    let conflicted: std::path::PathBuf = parent.join("a-worktree-mid-merge");
    let cut: std::path::PathBuf = parent.join("a-worktree-with-a-cut-lock");
    let gone: std::path::PathBuf = parent.join("a-locked-worktree-with-no-directory");
    fs::create_dir_all(&conflicted).expect("make the worktree mid-merge");
    fs::create_dir_all(&cut).expect("make the worktree with the cut lock");
    fs::write(
        conflicted.join("chromapm.lock.json"),
        "{\n<<<<<<< HEAD\n  \"tools\": {}\n=======\n  \"tools\": {}\n>>>>>>> other\n}\n",
    )
    .expect("write the conflicted lock");
    fs::write(
        cut.join("chromapm.lock.json"),
        "{\"tools\":{\"npm:foo\":{\"req",
    )
    .expect("write the cut lock");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\nHEAD abc\n\nworktree {}\nHEAD def\n\nworktree {}\nHEAD ghi\n\nworktree {}\nHEAD jkl\ndetached\nlocked on a disk that is not mounted\n",
            rig.scope.root.display(),
            conflicted.display(),
            cut.display(),
            gone.display()
        ),
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("three unreadable locks are lines, not a failure");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    for directory in [&conflicted, &cut, &gone] {
        let file: String = directory.join("chromapm.lock.json").display().to_string();
        let named: usize = retirement
            .left
            .iter()
            .filter(|line| return line.contains(&file))
            .count();
        assert_eq!(
            named, 1,
            "{file} is named in one line of its own: {:?}",
            retirement.left
        );
    }
    assert!(
        !retirement
            .left
            .iter()
            .any(|line| return line.contains("more lock")),
        "a count of unnamed locks is what L2 named: {:?}",
        retirement.left
    );
}

#[test]
fn a_locked_registration_whose_lock_is_not_there_is_a_lock_that_could_not_be_read() {
    // H1 of the second-pass read of 0.2.7-alpha.27: a managed clone that is not mounted is a registration git
    // holds locked from its first moment (`package/git-policy/cli/SPEC.md`, "the registration is locked from its
    // first moment") over a slot folder that shows only the `.git` file git wrote, because the clone's own
    // `chromapm.lock.json` is inside the clone (`SPEC.md`, "while the clone is unmounted"). git marks a locked
    // entry prunable in no state (a probe of git 2.56.1 in this round's scratch folder), so the run read the
    // missing lock as a lock naming nothing and removed the installs only that clone's lock names.
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:foo",
        Route::Pnpm,
        Manager::Pnpm,
        "foo",
        "1.0.0",
        &["foo"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "pnpm list --global",
        a_pnpm_listing("foo", "1.0.0").as_str(),
        0,
    );
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let slot: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("a-managed-clone-that-is-not-mounted");
    fs::create_dir_all(&slot).expect("make the slot");
    fs::write(
        slot.join(".git"),
        "gitdir: /nowhere/.git/worktrees/a-managed-clone-that-is-not-mounted\n",
    )
    .expect("write the underlay pointer");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\nHEAD abc\nbranch refs/heads/main\n\nworktree {}\nHEAD def\ndetached\nlocked managed clone\n",
            rig.scope.root.display(),
            slot.display()
        ),
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a locked registration is a line, not a failure");
    assert!(
        retirement.removed.is_empty(),
        "what the clone's lock may name stays: {retirement:?}"
    );
    assert!(
        retirement.left.iter().any(|line| {
            return line.contains("is behind the worktree")
                && line.contains("locked")
                && line.contains("`git worktree unlock ");
        }),
        "the line says the registration is locked and gives the remedy for that state: {:?}",
        retirement.left
    );
    assert!(
        !questions_asked(&rig)
            .iter()
            .any(|line| return line.contains("remove")),
        "the manager is not asked to remove anything: {:?}",
        rig.runner.lines()
    );
}

#[test]
fn a_channel_installed_for_another_target_is_not_the_toolchain_the_record_names() {
    // M1 of the second-pass read of 0.2.7-alpha.27: the record names a channel, and `rustup toolchain uninstall
    // <channel>` resolves that name against the host (`src/cli/rustup_mode.rs`, `toolchain_remove`, which resolves
    // with `cfg.default_host_tuple()`), so it takes only the host's directory; a listing row of the same channel
    // for another target is another toolchain. Read as listed, the removal ran, took nothing, and every later
    // `install` ended non-zero on a read-back that still found the sibling (a real rustup 1.29.3 in this round's
    // probe removed only `1.80.0-x86_64-unknown-linux-gnu` and left `1.80.0-x86_64-unknown-linux-musl` listed).
    let host_tuple: &str = "x86_64-unknown-linux-gnu";
    let rig = Rig::new();
    rig.runner.answer(
        "rustup show",
        &format!("Default host: {host_tuple}\nrustup home:  /nowhere\n\ninstalled toolchains\n"),
        0,
    );
    let entry = an_entry(
        &rig,
        "rust",
        Route::RustupToolchain,
        Manager::Rustup,
        "nightly",
        "nightly",
        &["rustc"],
    );
    rig.runner.answer(
        "rustup toolchain list",
        &a_rustup_listing_of(&["nightly-x86_64-unknown-linux-musl".to_string()]),
        0,
    );
    rig.runner.answer("rustup show", THE_HOST_TUPLE_PRINTED, 0);
    let sibling_only: ManagerAnswer =
        ask_the_manager(&without_a_lock(&rig, &Host::current()), &entry);
    assert_eq!(
        sibling_only,
        ManagerAnswer::Absent,
        "another target of the channel is not the toolchain the record names"
    );
    // The control: the host's own toolchain is the entry's, whether or not the sibling is there too.
    for (names, listed) in [
        (vec!["nightly-x86_64-unknown-linux-gnu".to_string()], true),
        (
            vec![
                "nightly-x86_64-unknown-linux-gnu".to_string(),
                "nightly-x86_64-unknown-linux-musl".to_string(),
            ],
            true,
        ),
    ] {
        let control = Rig::new();
        control.runner.answer(
            "rustup show",
            &format!(
                "Default host: {host_tuple}\nrustup home:  /nowhere\n\ninstalled toolchains\n"
            ),
            0,
        );
        control
            .runner
            .answer("rustup toolchain list", &a_rustup_listing_of(&names), 0);
        let answer: ManagerAnswer =
            ask_the_manager(&without_a_lock(&control, &Host::current()), &entry);
        assert_eq!(
            answer == ManagerAnswer::Absent,
            !listed,
            "{names:?} answered {answer:?}"
        );
    }
}

#[test]
fn a_recorded_channel_spelled_with_the_hosts_target_is_the_toolchain_that_row_installed() {
    // L2 of the second-pass read of 0.2.7-alpha.27: a hand-written row that spells the channel with the host's own
    // target (`1.80.0-x86_64-unknown-linux-gnu`) is the toolchain rustup installed for it, because that name
    // resolves to itself (`PartialToolchainDesc::resolve` fills only the parts the name leaves out). Read as no
    // channel, the record was forgotten under the words "rustup no longer lists it" and the toolchain stayed.
    let rig = Rig::new();
    rig.runner.answer(
        "rustup show",
        "Default host: x86_64-unknown-linux-gnu\nrustup home:  /nowhere\n\ninstalled toolchains\n",
        0,
    );
    let spelled: &str = "1.80.0-x86_64-unknown-linux-gnu";
    let entry = an_entry(
        &rig,
        "rust",
        Route::RustupToolchain,
        Manager::Rustup,
        spelled,
        spelled,
        &["rustc"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "rustup toolchain list",
        &a_rustup_listing_of(&[spelled.to_string()]),
        0,
    );
    rig.runner.answer_after(
        "rustup toolchain uninstall",
        "rustup toolchain list",
        "no installed toolchains\n",
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(
        retirement.removed.len(),
        1,
        "the toolchain the row installed leaves with its row: {retirement:?}"
    );
    assert!(
        retirement.forgotten.is_empty(),
        "nothing is forgotten under the words `rustup no longer lists it`: {retirement:?}"
    );
}

#[test]
fn a_prunable_registration_whose_lock_is_there_is_read_and_keeps_what_it_names() {
    // L6 of the second-pass read of 0.2.7-alpha.27: a worktree whose `.git` file is gone but whose
    // `chromapm.lock.json` is there is marked prunable by git, and the run refused the state as a lock that
    // "cannot be read" without opening the file. The file is there and readable, so its names are what decides,
    // and the line says which lock still asks for the install rather than that nobody could read it.
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:foo",
        Route::Pnpm,
        Manager::Pnpm,
        "foo",
        "1.0.0",
        &["foo"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "pnpm list --global",
        a_pnpm_listing("foo", "1.0.0").as_str(),
        0,
    );
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let other: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("another-worktree");
    fs::create_dir_all(&other).expect("make the other worktree");
    fs::write(
        other.join("chromapm.lock.json"),
        a_lock_naming_a_pnpm_package("foo"),
    )
    .expect("write the other lock");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\nHEAD abc\n\nworktree {}\nHEAD def\ndetached\nprunable gitdir file points to non-existent location\n",
            rig.scope.root.display(),
            other.display()
        ),
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a prunable registration whose lock is there is read, not refused");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        retirement
            .left
            .iter()
            .any(|line| return line.contains("still names it")),
        "the lock that is there is the one that keeps the install: {:?}",
        retirement.left
    );
    assert!(
        !retirement
            .left
            .iter()
            .any(|line| return line.contains("cannot be read")),
        "a lock the run did not open is not one it could not read: {:?}",
        retirement.left
    );
}

#[test]
fn the_remedy_for_a_lock_that_is_not_json_works_in_a_mid_merge_worktree_and_outside_a_checkout() {
    // L1 of the second-pass read of 0.2.7-alpha.27: the remedy named `git restore -- chromapm.lock.json`, which
    // git refuses while the path is unmerged (`path 'chromapm.lock.json' is unmerged`, exit 1), and named a
    // checkout for the machine-wide lock, which is in no checkout at all (`not a git repository`, exit 128).
    // `git merge --abort` and `git checkout HEAD -- <path>` both put a readable lock back here (this round's
    // fixture runs), and a lock outside a checkout is put back from the copy its owner keeps.
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:foo",
        Route::Pnpm,
        Manager::Pnpm,
        "foo",
        "1.0.0",
        &["foo"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "pnpm list --global",
        a_pnpm_listing("foo", "1.0.0").as_str(),
        0,
    );
    let conflicted: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("a-worktree-mid-merge");
    fs::create_dir_all(&conflicted).expect("make the worktree");
    fs::write(
        conflicted.join("chromapm.lock.json"),
        "{\n<<<<<<< HEAD\n  \"tools\": {}\n=======\n  \"tools\": {}\n>>>>>>> other\n}\n",
    )
    .expect("write the conflicted lock");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\nHEAD abc\n\nworktree {}\nHEAD def\ndetached\n",
            rig.scope.root.display(),
            conflicted.display()
        ),
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("an unreadable lock is a line, not a failure");
    let line: &String = retirement
        .left
        .iter()
        .find(|line| return line.contains("is not JSON"))
        .expect("the line about the conflicted lock");
    assert!(
        line.contains("`git merge --abort`"),
        "the remedy that works while the path is unmerged is named: {line}"
    );
    assert!(
        line.contains(&format!(
            "`git checkout HEAD -- {}`",
            conflicted.join("chromapm.lock.json").display()
        )),
        "the other command that puts the committed copy back is named, with its path: {line}"
    );
    assert!(
        line.contains("machine-wide"),
        "the state of a lock that is in no checkout is named: {line}"
    );
}

#[test]
fn two_locks_that_spell_one_rustup_toolchain_two_ways_name_the_same_toolchain() {
    // L4 of the second-pass read of 0.2.7-alpha.27, not a regression: rustup resolves `stable`, `stable-gnu` and
    // `stable-x86_64-unknown-linux-gnu` to one directory (`PartialToolchainDesc::resolve`, which fills every part
    // the name leaves out from the host tuple), so a lock that spells the toolchain another way still asks for the
    // one the record names. Compared by exact text, the checkout's row leaving removed the toolchain that other
    // lock still names.
    let rig = Rig::new();
    rig.runner.answer(
        "rustup show",
        "Default host: x86_64-unknown-linux-gnu\nrustup home:  /nowhere\n\ninstalled toolchains\n",
        0,
    );
    let entry = an_entry(
        &rig,
        "rust",
        Route::RustupToolchain,
        Manager::Rustup,
        "stable",
        "stable",
        &["rustc"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner.answer(
        "rustup toolchain list",
        &a_rustup_listing_of(&["stable-x86_64-unknown-linux-gnu".to_string()]),
        0,
    );
    rig.runner.answer("rustup show", THE_HOST_TUPLE_PRINTED, 0);
    let other: std::path::PathBuf = rig
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("another-worktree");
    fs::create_dir_all(&other).expect("make the other worktree");
    fs::write(
        other.join("chromapm.lock.json"),
        "{\"schemaVersion\":1,\"tools\":{\"rust\":{\"request\":\"rust@stable\",\"version\":\"stable-gnu\",\
         \"route\":\"rustup-toolchain\",\"packageId\":\"stable-gnu\",\"bins\":[\"rustc\"]}}}",
    )
    .expect("write the other lock");
    rig.runner.answer(
        "git -C",
        &format!(
            "worktree {}\nHEAD abc\n\nworktree {}\nHEAD def\ndetached\n",
            rig.scope.root.display(),
            other.display()
        ),
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(
        retirement.removed.is_empty(),
        "the toolchain the other lock names stays: {retirement:?}"
    );
    assert!(
        retirement
            .left
            .iter()
            .any(|line| return line.contains("still names it")),
        "the line names the lock that spells it the other way: {:?}",
        retirement.left
    );
    // The control: `1.80` and `1.80.0` are two toolchains, so the other lock does not name this one.
    let different = Rig::new();
    let one_eighty = an_entry(
        &different,
        "rust",
        Route::RustupToolchain,
        Manager::Rustup,
        "1.80.0",
        "1.80.0",
        &["rustc"],
    );
    plant_a_record(&different, std::slice::from_ref(&one_eighty));
    different
        .runner
        .answer("rustup show", "Default host: x86_64-unknown-linux-gnu\n", 0);
    different.runner.answer(
        "rustup toolchain list",
        &a_rustup_listing_of(&["1.80.0-x86_64-unknown-linux-gnu".to_string()]),
        0,
    );
    different.runner.answer_after(
        "rustup toolchain uninstall",
        "rustup toolchain list",
        "no installed toolchains\n",
        0,
    );
    let elsewhere: std::path::PathBuf = different
        .scope
        .root
        .parent()
        .expect("the scope root has a parent")
        .join("another-worktree");
    fs::create_dir_all(&elsewhere).expect("make the other worktree");
    fs::write(
        elsewhere.join("chromapm.lock.json"),
        "{\"schemaVersion\":1,\"tools\":{\"rust\":{\"request\":\"rust@1.80\",\"version\":\"1.80\",\
         \"route\":\"rustup-toolchain\",\"packageId\":\"1.80\",\"bins\":[\"rustc\"]}}}",
    )
    .expect("write the other lock");
    different.runner.answer(
        "git -C",
        &format!(
            "worktree {}\nHEAD abc\n\nworktree {}\nHEAD def\ndetached\n",
            different.scope.root.display(),
            elsewhere.display()
        ),
        0,
    );
    let control = retire_with(
        &without_a_lock(&different, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert_eq!(
        control.removed.len(),
        1,
        "another toolchain is not the recorded one: {control:?}"
    );
}

//endregion

/// The first uninstall gives another checkout time to publish a lock.
/// The second package needs a fresh decision even though both were listed together.
#[test]
fn each_uninstall_sees_a_lock_changed_by_the_previous_uninstall() {
    check_each_uninstall(false);
}

/// A late read failure must not hide a successful removal that already happened.
#[test]
fn a_late_explicit_lock_error_preserves_the_record_and_reports_partial_progress() {
    check_each_uninstall(true);
}

fn check_each_uninstall(lose_explicit_lock: bool) {
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entries = ["first", "wrangler"].map(|name| {
        return an_entry(
            &rig,
            &format!("npm:{name}"),
            Route::Pnpm,
            Manager::Pnpm,
            name,
            "1.2.3",
            &[name],
        );
    });
    plant_a_record(&rig, &entries);
    let checkout = with_another_worktree(&rig, &a_lock_naming_a_pnpm_package("unrelated"));
    rig.runner.answer(
        "pnpm list --global",
        r#"[{"dependencies":{"first":{"version":"1.2.3"},"wrangler":{"version":"1.2.3"}}}]"#,
        0,
    );
    rig.runner.answer_after(
        "pnpm remove --global first",
        "pnpm list --global",
        &a_pnpm_listing("wrangler", "1.2.3"),
        0,
    );
    let extra = checkout.join("chromapm.lock.json");
    rig.runner.on(
        "pnpm remove --global first",
        Box::new(move |_| {
            let changed = checkout.join("chromapm.lock.json");
            if lose_explicit_lock {
                fs::remove_file(changed).expect("the explicit lock disappeared");
            } else {
                fs::write(changed, a_lock_naming_a_pnpm_package("wrangler"))
                    .expect("the other checkout now uses wrangler");
            }
        }),
    );
    let extra_locks = if lose_explicit_lock {
        std::slice::from_ref(&extra)
    } else {
        &[]
    };
    let host = Host::current();
    let result = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        extra_locks,
    )
    .expect("read the records");
    let calls = questions_asked(&rig);
    assert!(
        calls
            .iter()
            .any(|line| return line.starts_with("pnpm remove --global first")),
        "{calls:?}"
    );
    assert!(
        !calls
            .iter()
            .any(|line| return line.starts_with("pnpm remove --global wrangler")),
        "{calls:?}"
    );
    assert_eq!(result.removed.len(), 1, "{result:?}");
    if lose_explicit_lock {
        assert_eq!(result.failed.len(), 1, "{result:?}");
        let (name, line) = &result.failed[0];
        assert_eq!(name, "npm:wrangler");
        assert!(
            line.contains("--lockfile") && line.contains("another-worktree"),
            "{line}"
        );
        assert!(!line.contains("no manager install was removed"), "{line}");
    } else {
        assert!(result.failed.is_empty(), "{result:?}");
        assert!(
            result
                .left
                .iter()
                .any(|line| return line.contains("still names it")
                    && line.contains("another-worktree")),
            "{result:?}"
        );
    }
    let kept = installs_on_disk(&rig);
    assert_eq!(kept.len(), 1);
    assert!(kept.contains_key("npm:wrangler"));
}

/// Give the other checkout a new lock while pnpm answers its first listing.
/// A second call to the manager must not be needed to decide a new lock's claim.
fn check_the_lock_change_during_a_listing(the_lock_it_writes: String) {
    let rig: Rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let entry: Entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::Pnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    let other_worktree: PathBuf =
        with_another_worktree(&rig, &a_lock_naming_a_pnpm_package("something-else"));
    let the_other_lock: PathBuf = other_worktree.join("chromapm.lock.json");

    let the_file_it_writes: PathBuf = the_other_lock.clone();
    rig.runner.on(
        "pnpm list --global",
        Box::new(move |_request| {
            fs::write(&the_file_it_writes, &the_lock_it_writes)
                .expect("the other worktree's lock is written again");
        }),
    );
    rig.runner.answer(
        "pnpm list --global",
        &a_pnpm_listing("wrangler", "1.2.3"),
        0,
    );
    rig.runner.answer_after(
        "pnpm remove",
        "pnpm list --global",
        "[{\"dependencies\": {}}]",
        0,
    );
    let host: Host = Host::current();
    let retirement = retire_with(
        &without_a_lock(&rig, &host),
        false,
        Some(an_install_run_nobody_failed()),
        &[],
    )
    .expect("a plan");
    assert!(
        questions_asked(&rig)
            .iter()
            .any(|line| return line.starts_with("pnpm list --global")),
        "the plan asked the manager, which is the window this control writes in: {:?}",
        rig.runner.lines()
    );
    assert!(retirement.failed.is_empty(), "{retirement:?}");
    assert!(retirement.removed.is_empty(), "{retirement:?}");
    assert!(
        !questions_asked(&rig)
            .iter()
            .any(|line| return line.starts_with("pnpm remove --global")),
        "the removal the first read planned does not run: {:?}",
        rig.runner.lines()
    );
    assert!(
        retirement.left.iter().any(|line| {
            return line.contains(&the_other_lock.display().to_string())
                && line.contains("wrangler");
        }),
        "the line identifies the package and the lock that kept it: {:?}",
        retirement.left
    );
    assert_eq!(
        installs_on_disk(&rig).get("npm:wrangler"),
        Some(&entry),
        "the record keeps the install, so a later run still knows this tool made it"
    );
}

#[test]
fn a_lock_reclaiming_a_package_during_the_listing_keeps_the_install_and_record() {
    check_the_lock_change_during_a_listing(a_lock_naming_a_pnpm_package("wrangler"));
}

#[test]
fn a_lock_damaged_during_the_listing_keeps_the_install_and_record() {
    check_the_lock_change_during_a_listing("{".to_string());
}
