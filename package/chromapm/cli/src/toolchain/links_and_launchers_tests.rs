//! Unit tests of the retirement of a launcher,
//! its launch record and the links that reach it,
//! once the lock no longer declares its tool:
//! the retirement itself,
//! what each proof keeps,
//! the link that could not go,
//! the record that could not be validated,
//! the hidden names a kill leaves,
//! and the lock a run cannot take.
//! Each runs against a disposable scope with the sample lock on disk.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

use super::fakes::Rig;
use super::launcher::{
    LaunchRecord,
    record_path,
    render_record,
};
use super::links_and_launchers::{
    Retirement,
    retire_the_stale_launchers,
};
use super::model::Postinstall;
use super::scope::ScopeKind;

/// The id no row of the sample lock declares.
const GONE: &str = "cargo:a-tool-the-lock-no-longer-declares";

/// The launcher name of that tool.
const GONE_NAME: &str = "gone";

/// The id the sample lock declares.
const DECLARED: &str = "cargo:monochromatic-chromapm";

/// Whether anything (even a dangling link) exists at `path`.
fn exists_at(path: &Path) -> bool {
    return fs::symlink_metadata(path).is_ok();
}

/// What:
/// A launcher and its record for `tool_id`,
/// named `name` in the scope's launcher folder.
/// Why:
/// The record beside a launcher is the marker that the file is this tool's,
/// so every control builds both the way `install` does,
/// and nothing here starts a program.
fn a_launcher(
    rig: &Rig,
    tool_id: &str,
    name: &str,
) -> (PathBuf, PathBuf) {
    fs::create_dir_all(&rig.scope.launcher_dir).expect("make the launcher folder");
    let launcher: PathBuf = rig.scope.launcher_dir.join(name);
    fs::write(&launcher, b"#!/bin/sh\n").expect("write a stand-in launcher");
    let record: LaunchRecord = LaunchRecord {
        tool_id: tool_id.to_string(),
        lock_file: rig.scope.lock_file.clone(),
        real: rig
            .scope
            .toolchain_root
            .join("current")
            .join("bin")
            .join(name),
        scope: ScopeKind::Repo,
        source: None,
        placed: None,
    };
    let record_file: PathBuf = record_path(&launcher);
    fs::write(&record_file, render_record(&record)).expect("write the record");
    return (launcher, record_file);
}

/// A symbolic link named `name` in `directory`,
/// pointing at `target`.
fn a_link(
    directory: &Path,
    name: &str,
    target: &Path,
) -> PathBuf {
    fs::create_dir_all(directory).expect("make the link folder");
    let path: PathBuf = directory.join(name);
    std::os::unix::fs::symlink(target, &path).expect("link to the launcher");
    return path;
}

/// One retirement pass over the rig's scope.
fn retire(rig: &Rig) -> Retirement {
    return retire_the_stale_launchers(&rig.context());
}

/// Every sentence,
/// in one text,
/// for an assertion's message.
fn said(notices: &Retirement) -> String {
    return format!("{notices:?}");
}

#[test]
fn a_launcher_record_and_link_of_a_tool_the_lock_no_longer_declares_are_retired() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    let link = a_link(&rig.scope.link_dir, GONE_NAME, &launcher);
    let notices = retire(&rig);
    assert!(
        !exists_at(&launcher),
        "the launcher is gone: {}",
        said(&notices)
    );
    assert!(
        !exists_at(&record),
        "the record is gone: {}",
        said(&notices)
    );
    assert!(!exists_at(&link), "the link is gone: {}", said(&notices));
    assert_eq!(notices.retired_links.len(), 1, "{}", said(&notices));
    assert_eq!(notices.retired.len(), 2, "{}", said(&notices));
    assert!(notices.warnings.is_empty(), "{}", said(&notices));
    assert_eq!(
        retire(&rig),
        Retirement::default(),
        "a later pass has nothing left to say"
    );
}

#[test]
fn a_launcher_and_link_of_a_tool_the_lock_still_declares_stay() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, DECLARED, "chromapm");
    let notice = retire(&rig);
    assert!(
        exists_at(&launcher),
        "the declared launcher stays: {}",
        said(&notice)
    );
    assert!(exists_at(&record), "its record stays: {}", said(&notice));
    assert_eq!(notice, Retirement::default(), "nothing was retired");
}

#[test]
fn a_launcher_whose_record_names_another_checkouts_lock_stays() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    let other_checkout: LaunchRecord = LaunchRecord {
        tool_id: GONE.to_string(),
        lock_file: rig
            .scope
            .root
            .join("another-checkout")
            .join("chromapm.lock.json"),
        real: rig
            .scope
            .toolchain_root
            .join("current")
            .join("bin")
            .join(GONE_NAME),
        scope: ScopeKind::Repo,
        source: None,
        placed: None,
    };
    fs::write(&record, render_record(&other_checkout)).expect("write the other checkout's record");
    let notice = retire(&rig);
    assert!(
        exists_at(&launcher),
        "another checkout's launcher is not this scope's to retire: {}",
        said(&notice)
    );
    assert!(exists_at(&record), "{}", said(&notice));
    assert_eq!(notice, Retirement::default(), "nothing was retired");
}

#[test]
fn a_record_without_its_launcher_is_retired_too() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    fs::remove_file(&launcher).expect("a kill between the record and the launcher leaves this");
    let notice = retire(&rig);
    assert!(!exists_at(&record), "the record is gone: {}", said(&notice));
    assert_eq!(notice.retired.len(), 1, "{}", said(&notice));
    assert!(notice.warnings.is_empty(), "{}", said(&notice));
}

#[test]
fn a_link_that_cannot_be_removed_keeps_the_launcher_and_its_record() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    let link = a_link(&rig.scope.link_dir, GONE_NAME, &launcher);
    let folder_mode = fs::metadata(&rig.scope.link_dir)
        .expect("the link folder is there")
        .permissions();
    let mut read_only = folder_mode.clone();
    std::os::unix::fs::PermissionsExt::set_mode(&mut read_only, 0o500);
    fs::set_permissions(&rig.scope.link_dir, read_only).expect("make the link folder read-only");
    let failed = retire(&rig);
    fs::set_permissions(&rig.scope.link_dir, folder_mode).expect("let the folder be written again");
    assert!(exists_at(&link), "the link could not go: {}", said(&failed));
    assert!(
        exists_at(&launcher),
        "the launcher stays, because deleting it would leave that link pointing at nothing: {}",
        said(&failed)
    );
    assert!(
        exists_at(&record),
        "its record stays too: {}",
        said(&failed)
    );
    assert_eq!(failed.retired.len(), 0, "{}", said(&failed));
    assert_eq!(
        failed.warnings.len(),
        2,
        "the link that could not go, and the launcher it keeps: {}",
        said(&failed)
    );
    let second = retire(&rig);
    assert!(
        !exists_at(&link),
        "the next pass removes the link: {}",
        said(&second)
    );
    assert!(
        !exists_at(&launcher),
        "and then the launcher: {}",
        said(&second)
    );
    assert!(!exists_at(&record), "and its record: {}", said(&second));
}

#[test]
fn an_entry_of_the_record_that_cannot_be_validated_retires_no_launcher() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    fs::write(
        rig.scope.launcher_dir.join(".postinstall-links.json"),
        b"{\"links\":{\"/somewhere/a-link\":5}}",
    )
    .expect("write a record whose entry is not a link");
    let notice = retire(&rig);
    assert!(
        exists_at(&launcher) && exists_at(&record),
        "an entry this tool cannot read may name the link that reaches the launcher: {}",
        said(&notice)
    );
    assert_eq!(notice.warnings.len(), 1, "{}", said(&notice));
    assert_eq!(notice.retired.len(), 0, "{}", said(&notice));
}

#[test]
fn an_unreadable_lock_on_disk_retires_no_launcher() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    fs::write(&rig.scope.lock_file, b"{ not a lock").expect("write a lock no reader can parse");
    let notice = retire(&rig);
    assert!(
        exists_at(&launcher) && exists_at(&record),
        "a lock this tool cannot read proves nothing about what is declared: {}",
        said(&notice)
    );
    assert!(!notice.warnings.is_empty(), "{}", said(&notice));
}

#[test]
fn a_persons_file_at_a_links_name_keeps_the_stale_launcher_retirable() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    fs::create_dir_all(&rig.scope.link_dir).expect("make the link folder");
    let persons: PathBuf = rig.scope.link_dir.join(GONE_NAME);
    fs::write(&persons, b"#!/bin/sh\n").expect("a person's own file");
    let notice = retire(&rig);
    assert!(
        !exists_at(&launcher),
        "the launcher goes: {}",
        said(&notice)
    );
    assert!(!exists_at(&record), "and its record: {}", said(&notice));
    assert!(
        exists_at(&persons),
        "a person's file is not a link this tool made: {}",
        said(&notice)
    );
}

#[test]
fn a_link_the_lock_declares_keeps_the_launcher_it_reaches() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    let declared_path: PathBuf = {
        let tool = rig
            .lock
            .tools
            .iter()
            .find(|tool| {
                return matches!(
                    &tool.declaration.options.postinstall,
                    Some(Postinstall::Link(_))
                );
            })
            .expect("the sample lock declares a postinstall link");
        let Some(Postinstall::Link(link)) = &tool.declaration.options.postinstall else {
            panic!("the sample lock declares a postinstall link");
        };
        rig.scope
            .root
            .join(link.link_dir.as_deref().expect("a link directory"))
            .join(&link.link_name)
    };
    let declared_link: PathBuf = a_link(
        declared_path.parent().expect("a link has a folder"),
        declared_path
            .file_name()
            .expect("a link has a name")
            .to_str()
            .expect("utf-8"),
        &launcher,
    );
    let notice = retire(&rig);
    assert!(
        exists_at(&declared_link),
        "a link the lock declares stays: {}",
        said(&notice)
    );
    assert!(
        exists_at(&launcher),
        "and the launcher it reaches stays with it: {}",
        said(&notice)
    );
    assert!(exists_at(&record), "{}", said(&notice));
}

#[test]
fn a_hidden_name_a_killed_run_left_beside_a_live_launcher_is_removed() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, DECLARED, "chromapm");
    let hidden: PathBuf = rig.scope.launcher_dir.join(".chromapm.4194303.1.retired");
    fs::hard_link(&launcher, &hidden).expect("a kill between the link and the unlink leaves this");
    let notice = retire(&rig);
    assert!(
        !exists_at(&hidden),
        "the second name is gone: {}",
        said(&notice)
    );
    assert!(
        exists_at(&launcher),
        "the launcher itself stays: {}",
        said(&notice)
    );
    assert!(exists_at(&record), "{}", said(&notice));
    assert_eq!(notice.retired.len(), 1, "{}", said(&notice));
}

#[test]
fn a_hidden_name_holding_the_only_name_of_a_stale_launcher_is_removed() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    let hidden: PathBuf = rig.scope.launcher_dir.join(".gone.4194303.1.retired");
    fs::rename(&launcher, &hidden).expect("a kill between the two unlinks leaves this");
    let notice = retire(&rig);
    assert!(
        !exists_at(&hidden),
        "the leftover is gone: {}",
        said(&notice)
    );
    assert!(
        !exists_at(&record),
        "and the record it proved: {}",
        said(&notice)
    );
    assert!(notice.warnings.is_empty(), "{}", said(&notice));
}

#[test]
fn a_hidden_name_nothing_proves_stays_with_a_notice() {
    let rig = Rig::new();
    fs::create_dir_all(&rig.scope.launcher_dir).expect("make the launcher folder");
    let hidden: PathBuf = rig
        .scope
        .launcher_dir
        .join(".a-persons-file.4194303.1.retired");
    fs::write(&hidden, b"a person's own bytes\n").expect("write a file nothing proves");
    let notice = retire(&rig);
    assert!(
        exists_at(&hidden),
        "a file nothing proves stays: {}",
        said(&notice)
    );
    assert_eq!(notice.warnings.len(), 1, "{}", said(&notice));
    assert_eq!(notice.retired.len(), 0, "{}", said(&notice));
}

#[test]
fn a_hidden_name_a_live_run_made_is_never_touched() {
    let rig = Rig::new();
    fs::create_dir_all(&rig.scope.launcher_dir).expect("make the launcher folder");
    let hidden: PathBuf = rig
        .scope
        .launcher_dir
        .join(format!(".a-launcher.{}.1.retired", std::process::id()));
    fs::write(&hidden, b"#!/bin/sh\n").expect("write what a removal that is happening holds");
    let notice = retire(&rig);
    assert!(
        exists_at(&hidden),
        "a name whose removal is happening belongs to that removal: {}",
        said(&notice)
    );
    assert_eq!(notice, Retirement::default(), "nothing was said about it");
}

#[test]
fn the_phase_says_which_run_holds_the_lock_and_retires_nothing() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    let held = super::an_exclusive_lock::take_the_links_and_launchers(&rig.scope, "a control")
        .expect("the control takes the lock");
    let started = std::time::Instant::now();
    let phase = super::links_and_launchers::across_the_links_and_the_launchers(&rig.context(), &[]);
    let waited: Duration = started.elapsed();
    drop(held);
    assert!(
        waited >= super::an_exclusive_lock::THE_WAIT_FOR_THE_LOCK,
        "the phase waits the shipped ten seconds before it refuses"
    );
    assert_eq!(phase.failed.len(), 1, "{phase:?}");
    assert!(
        phase.failed[0].1.contains("a control"),
        "the refusal names the run that held it: {phase:?}"
    );
    assert!(
        exists_at(&launcher) && exists_at(&record),
        "nothing is retired without the lock: {phase:?}"
    );
}

#[test]
fn a_lock_that_declares_the_name_between_the_judgement_and_the_removal_keeps_the_launcher() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    let mut declared_again = rig.lock.clone();
    let mut tool = rig
        .lock
        .tools
        .iter()
        .find(|tool| {
            return tool.declaration.id == DECLARED;
        })
        .expect("the sample lock holds the tool")
        .clone();
    tool.declaration.id = GONE.to_string();
    tool.declaration.bins = vec![GONE_NAME.to_string()];
    declared_again.tools.push(tool);
    let text: String = super::lock::render_lock(&declared_again);
    let lock_file: PathBuf = rig.scope.lock_file.clone();
    let hold = super::links_and_launchers::a_control_holds_the_instant_before_the_lock_is_asked::holding_the_next_removal(
        Box::new(move |_scope: &super::scope::Scope| {
            fs::write(&lock_file, text.as_bytes()).expect("another run publishes a lock declaring the name");
        }),
    );
    let notice = retire(&rig);
    drop(hold);
    assert!(
        exists_at(&launcher),
        "a lock that declares the name in that instant keeps the launcher: {}",
        said(&notice)
    );
    assert!(exists_at(&record), "and its record: {}", said(&notice));
    assert_eq!(notice.retired.len(), 0, "{}", said(&notice));
    assert_eq!(notice.warnings.len(), 1, "{}", said(&notice));
    assert!(
        notice.warnings[0].contains(GONE),
        "the warning names the tool the lock declares again: {}",
        said(&notice)
    );
}

#[test]
fn a_record_larger_than_the_bound_retires_no_launcher() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    let mut text: Vec<u8> = b"{\"links\":{}}".to_vec();
    text.extend(std::iter::repeat_n(b' ', 70 * 1024));
    fs::write(
        rig.scope.launcher_dir.join(".postinstall-links.json"),
        &text,
    )
    .expect("write a record larger than the bound");
    let notice = retire(&rig);
    assert!(
        exists_at(&launcher) && exists_at(&record),
        "a record this tool will not read without end proves nothing: {}",
        said(&notice)
    );
    assert!(!notice.warnings.is_empty(), "{}", said(&notice));
}

#[test]
fn the_sweep_keeps_the_link_of_a_launcher_added_in_the_on_disk_lock() {
    let mut rig = Rig::new();
    rig.lock.tools.clear();
    let (launcher, record) = a_launcher(&rig, DECLARED, "chromapm");
    let link = a_link(&rig.scope.link_dir, "alias", &launcher);

    let notice = retire(&rig);
    assert_eq!(fs::read_link(&link).expect("keep the alias"), launcher);
    assert!(exists_at(&launcher) && exists_at(&record), "{notice:?}");
    assert!(notice.retired_links.is_empty(), "{notice:?}");
}

#[test]
fn the_sweep_keeps_a_path_the_on_disk_lock_declares_for_a_different_launcher() {
    let mut rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    // Only the alias differs, so even the earlier install looks in this folder.
    let Some(Postinstall::Link(link)) = rig
        .lock
        .tools
        .iter_mut()
        .find_map(|tool| return tool.declaration.options.postinstall.as_mut())
    else {
        panic!("the fixture declares an alias");
    };
    let directory = rig
        .scope
        .root
        .join(link.link_dir.as_ref().expect("a folder"));
    let alias = a_link(&directory, &link.link_name, &launcher);
    link.link_name = "previous-alias".to_string();

    let notice = retire(&rig);
    assert_eq!(
        fs::read_link(&alias).expect("keep the declared path"),
        launcher
    );
    assert!(exists_at(&launcher) && exists_at(&record), "{notice:?}");
    assert!(notice.retired_links.is_empty(), "{notice:?}");
}

#[test]
fn the_sweep_retains_the_link_and_launcher_until_the_lock_can_be_read() {
    let rig = Rig::new();
    let (launcher, record) = a_launcher(&rig, GONE, GONE_NAME);
    let link = a_link(&rig.scope.link_dir, GONE_NAME, &launcher);
    fs::write(&rig.scope.lock_file, b"{").expect("interrupt a lock write");

    let blocked = retire(&rig);
    assert_eq!(fs::read_link(&link).expect("keep the alias"), launcher);
    assert!(exists_at(&launcher) && exists_at(&record), "{blocked:?}");
    assert!(
        blocked.retired_links.is_empty() && blocked.retired.is_empty(),
        "{blocked:?}"
    );
    assert!(!blocked.warnings.is_empty(), "{blocked:?}");

    fs::write(&rig.scope.lock_file, super::lock::render_lock(&rig.lock))
        .expect("complete the lock");
    let retried = retire(&rig);
    assert_eq!(retried.retired_links.len(), 1, "{retried:?}");
    assert_eq!(retried.retired.len(), 2, "{retried:?}");
    assert!(!exists_at(&link) && !exists_at(&launcher) && !exists_at(&record));
}
