//! Unit tests of the record of manager installs,
//! of the retirement that takes a recorded install away when its row leaves the lock,
//! and of the sentences about programs a manager placed that no record names.
//! One test per control:
//! the tool's own install leaves with its row,
//! a same-named package the tool did not install stays,
//! and a removal the manager refuses is reported and tried again by the next run.

use std::fs;

use super::context::{
    Context,
    Host,
};
use super::fakes::Rig;
use super::manager_installs::{
    Entry,
    Manager,
    Record,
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
use super::status_cmd::run_status;

/// What a context with no lock at all looks like:
/// every recorded install is one no row asks for,
/// which is the state a row leaves behind.
fn without_a_lock<'a>(
    rig: &'a Rig,
    host: &'a Host,
) -> Context<'a> {
    return Context {
        scope: &rig.scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host,
        tools: &[],
    };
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
    let mut record: Record = Record::new();
    for entry in entries {
        record.insert(entry.id.clone(), entry.clone());
    }
    write_record(&rig.context(), &record).expect("the record is written");
}

/// The record as it stands on disk.
fn the_record_on_disk(rig: &Rig) -> Record {
    let (record, unreadable): (Record, Option<String>) = read_record(&record_file(&rig.context()));
    assert_eq!(unreadable, None, "the record is readable");
    return record;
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
        ("npm:wrangler", Manager::Pnpm, Route::MpmPnpm),
        ("pipx:slopo", Manager::Uv, Route::MpmUvx),
        ("rust", Manager::Rustup, Route::RustupToolchain),
        ("pnpm", Manager::Bin, Route::BinSourced),
    ] {
        record_an_install(&rig.context(), &rig.tool(id)).expect("recorded");
        let entry = the_record_on_disk(&rig).get(id).cloned().expect(id);
        assert_eq!(entry.manager, manager, "{id}");
        assert_eq!(entry.route, route, "{id}");
    }
    assert_eq!(
        the_record_on_disk(&rig).len(),
        4,
        "an archive or cargo row is not a manager install"
    );
    // An archive row's payload is a directory this tool made, which `prune --toolchain` decides about.
    record_an_install(&rig.context(), &rig.tool("node")).expect("nothing to record");
    assert!(!the_record_on_disk(&rig).contains_key("node"));
}

#[test]
fn the_entry_names_the_package_the_channel_and_the_programs() {
    let rig = Rig::new();
    record_an_install(&rig.context(), &rig.tool("npm:wrangler")).expect("recorded");
    record_an_install(&rig.context(), &rig.tool("rust")).expect("recorded");
    record_an_install(&rig.context(), &rig.tool("pnpm")).expect("recorded");
    let record: Record = the_record_on_disk(&rig);
    let wrangler: &Entry = record.get("npm:wrangler").expect("npm:wrangler");
    assert_eq!(wrangler.package, "wrangler");
    assert_eq!(wrangler.version, "1.2.3");
    assert_eq!(wrangler.programs, vec!["wrangler".to_string()]);
    let rust: &Entry = record.get("rust").expect("rust");
    assert_eq!(rust.package, "nightly-2026-10-30");
    let bin: &Entry = record.get("pnpm").expect("pnpm");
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
    assert_eq!(record.len(), 1);
    assert_eq!(record["npm:wrangler"].version, "1.3.0");
}

#[test]
fn each_route_is_removed_with_its_own_managers_command() {
    let routes: [(&dyn Fn(&Rig) -> Entry, &str); 4] = [
        (&|rig| {
            return an_entry(
                rig,
                "npm:wrangler",
                Route::MpmPnpm,
                Manager::Pnpm,
                "wrangler",
                "1.2.3",
                &["wrangler"],
            );
        }, "remove --global wrangler"),
        (&|rig| {
            return an_entry(
                rig,
                "pipx:slopo",
                Route::MpmUvx,
                Manager::Uv,
                "slopo",
                "1.2.3",
                &["slopo"],
            );
        }, "tool uninstall slopo"),
        (&|rig| {
            return an_entry(
                rig,
                "rust",
                Route::RustupToolchain,
                Manager::Rustup,
                "nightly-2026-10-30",
                "nightly-2026-10-30",
                &["rustc"],
            );
        }, "toolchain uninstall nightly-2026-10-30"),
        (&|rig| {
            return an_entry(
                rig,
                "ripgrep",
                Route::BinSourced,
                Manager::Bin,
                "",
                "14.1.0",
                &["rg"],
            );
        }, "remove rg"),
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
        rig.runner.answer_after("uv tool uninstall", "uv tool list", "", 0);
        rig.runner.answer("uv tool list", "slopo v1.2.3\n- slopo\n", 0);
        rig.runner
            .answer_after("rustup toolchain uninstall", "rustup which", "", 1);
        rig.runner.answer_after("bin remove", "bin list", "", 0);
        rig.runner.answer(
            "bin list",
            "/somewhere/rg  14.1.0  https://example.test  ok\n",
            0,
        );
        rig.runner.answer_after("pnpm remove", "pnpm list --global", "[{\"dependencies\": {}}]", 0);
        rig.runner
            .answer("pnpm list --global", a_pnpm_listing("wrangler", "1.2.3").as_str(), 0);
        let retirement = retire_with(&without_a_lock(&rig, &host), false, &[]).expect("a plan");
        assert_eq!(retirement.failed, Vec::new(), "{}", entry.id);
        assert_eq!(retirement.removed.len(), 1, "{}", entry.id);
        assert!(
            rig.runner.lines().iter().any(|line| return line.contains(command)),
            "{}: {:?}",
            entry.id,
            rig.runner.lines()
        );
        assert!(the_record_on_disk(&rig).is_empty(), "{}", entry.id);
    }
}

#[test]
fn the_removal_sentence_names_what_left_the_version_and_the_row() {
    let rig = Rig::new();
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::MpmPnpm,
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
            Route::MpmPnpm,
            Manager::Pnpm,
            "wrangler",
            "1.2.3",
            &["wrangler"],
        )],
    );
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("wrangler", "2.0.0"), 0);
    let retirement = retire_with(&without_a_lock(&rig, &host), false, &[]).expect("a plan");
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
        !rig
            .runner
            .lines()
            .iter()
            .any(|line| return line.contains("remove --global")),
        "nothing is removed: {:?}",
        rig.runner.lines()
    );
    assert!(
        the_record_on_disk(&rig).is_empty(),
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
            Route::MpmPnpm,
            Manager::Pnpm,
            "wrangler",
            "1.2.3",
            &["wrangler"],
        )],
    );
    rig.runner.answer("pnpm list --global", "[{\"dependencies\": {}}]", 0);
    let retirement = retire_with(&without_a_lock(&rig, &host), false, &[]).expect("a plan");
    assert!(retirement.removed.is_empty() && retirement.left.is_empty());
    assert_eq!(retirement.forgotten.len(), 1);
    assert!(
        retirement.forgotten[0].contains("forgot the record of the pnpm package wrangler 1.2.3"),
        "{}",
        retirement.forgotten[0]
    );
    assert!(the_record_on_disk(&rig).is_empty());
}

#[test]
fn a_removal_the_manager_refuses_is_a_failure_that_keeps_the_entry() {
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::MpmPnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("wrangler", "1.2.3"), 0);
    rig.runner
        .fail("pnpm remove --global", "ERR_PNPM_LOCKED  the store is held open");
    let retirement = retire_with(&without_a_lock(&rig, &host), false, &[]).expect("a plan");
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
            let mut kept: Record = Record::new();
            kept.insert("npm:wrangler".to_string(), entry);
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
            Route::MpmPnpm,
            Manager::Pnpm,
            "wrangler",
            "1.2.3",
            &["wrangler"],
        )],
    );
    // The removal exits 0 and the listing still names the package, which is what a store it cannot write reports.
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("wrangler", "1.2.3"), 0);
    rig.runner.answer("pnpm remove --global", "", 0);
    let retirement = retire_with(&without_a_lock(&rig, &host), false, &[]).expect("a plan");
    assert_eq!(retirement.failed.len(), 1);
    assert!(
        retirement.failed[0].1.contains("still lists it at 1.2.3"),
        "{}",
        retirement.failed[0].1
    );
    assert!(!the_record_on_disk(&rig).is_empty(), "the entry stays");
}

#[test]
fn a_dry_run_names_the_removals_and_touches_nothing() {
    let rig = Rig::new();
    let host = Host::current();
    rig.install_binary("pnpm", "pnpm");
    let entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::MpmPnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, std::slice::from_ref(&entry));
    rig.runner
        .answer("pnpm list --global", &a_pnpm_listing("wrangler", "1.2.3"), 0);
    let retirement = retire_with(&without_a_lock(&rig, &host), true, &[]).expect("a plan");
    assert_eq!(retirement.removed.len(), 1);
    assert!(
        retirement.removed[0].starts_with("would remove the pnpm package wrangler 1.2.3"),
        "{}",
        retirement.removed[0]
    );
    assert!(
        !rig
            .runner
            .lines()
            .iter()
            .any(|line| return line.contains("remove --global")),
        "a dry run starts no removal: {:?}",
        rig.runner.lines()
    );
    assert_eq!(
        the_record_on_disk(&rig),
        {
            let mut kept: Record = Record::new();
            kept.insert("npm:wrangler".to_string(), entry);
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
        Route::MpmPnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, &[entry]);
    let retirement = retire_with(&rig.context(), false, &["npm:wrangler".to_string()])
        .expect("a plan");
    assert!(retirement.removed.is_empty());
    assert_eq!(retirement.left.len(), 1);
    assert!(
        retirement.left[0].contains("this run's install of its row failed"),
        "{}",
        retirement.left[0]
    );
    assert!(rig.runner.lines().is_empty(), "no question is asked");
    assert!(!the_record_on_disk(&rig).is_empty());
}

#[test]
fn an_entry_another_scope_recorded_is_left_out_without_a_word() {
    let rig = Rig::new();
    let mut entry = an_entry(
        &rig,
        "npm:wrangler",
        Route::MpmPnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    // A worktree starts as a snapshot of the checkout it was made from, `.cache` included, so its record can name
    // an install another checkout's lock asked for.
    entry.scope = "/some/other/checkout".to_string();
    plant_a_record(&rig, &[entry]);
    let retirement =
        retire_with(&without_a_lock(&rig, &Host::current()), false, &[]).expect("a plan");
    assert!(retirement.removed.is_empty() && retirement.left.is_empty());
    assert!(rig.runner.lines().is_empty(), "no question is asked");
    assert!(
        the_record_on_disk(&rig).is_empty(),
        "the entry leaves this scope's record and its install stays"
    );
}

#[test]
fn an_unreadable_record_retires_nothing_and_says_so() {
    let rig = Rig::new();
    rig.install_binary("pnpm", "pnpm");
    let file = record_file(&rig.context());
    fs::create_dir_all(file.parent().expect("a parent")).expect("make the launcher directory");
    fs::write(&file, "{ not a record }").expect("write a broken record");
    let error = retire_with(&without_a_lock(&rig, &Host::current()), false, &[])
        .expect_err("an unreadable record is refused");
    assert!(
        error.message.contains("is not a record of manager installs"),
        "{}",
        error.message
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
        Route::MpmPnpm,
        Manager::Pnpm,
        "gone",
        "1.0.0",
        &["gone"],
    );
    let current = an_entry(
        &rig,
        "npm:wrangler",
        Route::MpmPnpm,
        Manager::Pnpm,
        "wrangler",
        "1.2.3",
        &["wrangler"],
    );
    plant_a_record(&rig, &[stale, current]);
    rig.runner.answer("pnpm list --global", "[{\"dependencies\": {}}]", 0);
    let _ = retire_with(&rig.context(), false, &[]).expect("a plan");
    assert_eq!(
        rig.runner.lines(),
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
            Route::MpmPnpm,
            Manager::Pnpm,
            "gone",
            "1.0.0",
            &["gone"],
        )],
    );
    rig.runner.fail("pnpm list --global", "ERR_PNPM_NO_GLOBAL_BIN_DIR");
    let answer = ask_the_manager(
        &without_a_lock(&rig, &Host::current()),
        &an_entry(
            &rig,
            "npm:gone",
            Route::MpmPnpm,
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
    let retirement =
        retire_with(&without_a_lock(&rig, &Host::current()), false, &[]).expect("a plan");
    assert!(retirement.removed.is_empty());
    assert!(
        retirement.left[0].contains("could not be asked what it lists"),
        "{}",
        retirement.left[0]
    );
    assert!(!the_record_on_disk(&rig).is_empty(), "the entry stays");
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
            Route::MpmPnpm,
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
            Route::MpmPnpm,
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
        status.text.contains("leftover  the lock no longer asks for this"),
        "{}",
        status.text
    );
    assert!(
        status.text.contains("would remove the pnpm package gone 1.0.0"),
        "{}",
        status.text
    );
    assert!(
        status
            .text
            .contains("1 install this tool made for rows that have left is still installed"),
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
    rig.runner.answer("uv tool list", "demo-uv v1.0.0\n- demo-uv\n", 0);
    // `rustc` is a name a rustup row declares in the sample lock, so a plan that kept no such row is what this needs.
    let host: Host = Host::current();
    let context = without_a_lock(&rig, &host);
    let sentences: Vec<String> = leftovers_nothing_records(&context);
    assert_eq!(sentences.len(), 4, "{sentences:?}");
    let joined: String = sentences.join("\n");
    assert!(joined.contains("`pnpm list --global` names the package"), "{joined}");
    assert!(joined.contains("`uv tool uninstall demo-uv` removes it"), "{joined}");
    assert!(
        joined.contains("`rustup toolchain uninstall nightly-2026-10-30-x86_64-unknown-linux-gnu` removes that toolchain"),
        "{joined}"
    );
    assert!(joined.contains("`bin remove demo-bin` removes it"), "{joined}");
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
            Route::MpmPnpm,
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
            Route::MpmPnpm,
            Manager::Pnpm,
            "gone",
            "1.0.0",
            &["gone"],
        ),
        an_entry(
            &rig,
            "npm:wrangler",
            Route::MpmPnpm,
            Manager::Pnpm,
            "wrangler",
            "1.2.3",
            &["wrangler"],
        ),
    ];
    plant_a_record(&rig, &entries);
    rig.runner
        .answer("pnpm list --global", a_pnpm_listing("gone", "1.0.0").as_str(), 0);
    let plan = plan_the_retirement(&rig.context(), &the_record_on_disk(&rig), &[]);
    assert_eq!(plan.removals.len(), 1);
    assert!(plan.kept.contains_key("npm:wrangler"));
    assert_eq!(rig.runner.lines().len(), 1, "one question for the one stale entry");
    let preview = leftovers(&rig.context());
    assert!(preview.drifted);
    assert_eq!(
        rig.runner.lines().len(),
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

#[test]
fn a_rustup_channel_answers_through_which_and_not_through_a_version() {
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
    rig.runner
        .answer("rustup which", "/home/.rustup/toolchains/x/bin/rustc\n", 0);
    match ask_the_manager(&without_a_lock(&rig, &Host::current()), &entry) {
        super::manager_installs::ManagerAnswer::Listed {
            version,
        } => assert_eq!(version, "nightly-2026-10-30"),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        rig.runner.lines(),
        vec!["rustup which --toolchain nightly-2026-10-30 rustc".to_string()]
    );
    // A second rig, because the fake answers from the first rule that matches and a later failure would never be read.
    let absent = Rig::new();
    absent
        .runner
        .fail("rustup which", "error: toolchain 'nightly-2026-10-30' is not installed");
    assert_eq!(
        ask_the_manager(&without_a_lock(&absent, &Host::current()), &entry),
        super::manager_installs::ManagerAnswer::Absent,
        "a channel the manager does not resolve is absent"
    );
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
    let retirement = retire_with(&without_a_lock(&rig, &host), false, &[]).expect("a plan");
    assert_eq!(retirement.failed, Vec::new(), "{retirement:?}");
    let removals: Vec<String> = rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return line.contains("remove "))
        .collect();
    assert_eq!(
        removals,
        vec!["bin remove one".to_string(), "bin remove two".to_string()]
    );
}

#[test]
fn a_record_written_by_an_older_release_is_read_as_an_entry_it_names() {
    let rig = Rig::new();
    let file = record_file(&rig.context());
    fs::create_dir_all(file.parent().expect("a parent")).expect("make the launcher directory");
    fs::write(
        &file,
        "{\n  \"installs\": {\n    \"npm:gone\": {\n      \"scope\": \"/x\",\n      \"route\": \"mpm-pnpm\",\n      \"manager\": \"pnpm\",\n      \"package\": \"gone\",\n      \"version\": \"1.0.0\"\n    }\n  }\n}\n",
    )
    .expect("write the record");
    let (record, unreadable): (Record, Option<String>) = read_record(&file);
    assert_eq!(unreadable, None);
    let entry: &Entry = record.get("npm:gone").expect("the entry");
    assert_eq!(entry.programs, Vec::<String>::new(), "a record without programs names none");
    assert_eq!(entry.scope, "/x");
}

#[test]
fn an_entry_the_record_cannot_read_names_nothing() {
    let rig = Rig::new();
    let file = record_file(&rig.context());
    fs::create_dir_all(file.parent().expect("a parent")).expect("make the launcher directory");
    fs::write(
        &file,
        "{\n  \"installs\": {\n    \"npm:gone\": {\n      \"route\": \"mpm-pnpm\",\n      \"manager\": \"pnpm\"\n    }\n  }\n}\n",
    )
    .expect("write the record");
    let (record, unreadable): (Record, Option<String>) = read_record(&file);
    assert_eq!(unreadable, None);
    assert!(
        record.is_empty(),
        "an entry without its scope, route, manager and version names no install"
    );
}
