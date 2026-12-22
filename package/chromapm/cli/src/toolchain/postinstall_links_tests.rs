//! Unit tests of the retirement of postinstall links the lock no longer declares:
//! a link declared and then dropped,
//! a link renamed or moved,
//! and a path that now holds something a person put there.
//! Each runs against the fake runner inside a disposable scope.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::cargo_installs::{
    current_link,
    version_directory,
};
use super::exposure::make_postinstall_links;
use super::fakes::{
    Rig,
    write_executable,
};
use super::model::{
    LockedTool,
    Postinstall,
    PostinstallLink,
};
use super::postinstall_links::{
    LinkNotices,
    read_record,
    record_file,
    sync_postinstall_links,
};
use super::sync::SyncReport;
use super::sync_report_text::format_sync_report;

/// The sample lock's tool that declares a postinstall link.
const LINKED: &str = "cargo:monochromatic-chromapm";

/// The program the link points at.
const PROGRAM: &str = "chromapm";

/// A rig whose linked tool has its program installed.
fn rig_with_program() -> Rig {
    let rig = Rig::new();
    write_executable(
        &current_link(&rig.scope.toolchain_root, "monochromatic-chromapm")
            .join("bin")
            .join(PROGRAM),
    );
    return rig;
}

/// What:
/// A copy of the sample linked tool with its own id,
/// program and postinstall link,
/// with that program written in the rig's toolchain root.
/// Why:
/// One case needs independent links of two tools,
/// and the sample lock declares only one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLinkedTool(rig: Rig, id: string, bin: string, linkName: string, linkDir: string): LockedTool
/// ```
fn a_linked_tool(
    rig: &Rig,
    id: &str,
    bin: &str,
    link_name: &str,
    link_dir: &str,
) -> LockedTool {
    let mut tool: LockedTool = rig
        .lock
        .tools
        .iter()
        .find(|tool| return tool.declaration.id == LINKED)
        .expect("the sample lock holds the tool")
        .clone();
    tool.declaration.id = id.to_string();
    tool.declaration.package_id = Some(bin.to_string());
    tool.declaration.bins = vec![bin.to_string()];
    tool.declaration.options.postinstall = Some(Postinstall::Link(PostinstallLink {
        source_bin: bin.to_string(),
        link_name: link_name.to_string(),
        link_dir: Some(link_dir.to_string()),
    }));
    write_executable(
        &version_directory(&rig.scope.toolchain_root, bin, &tool.version)
            .join("bin")
            .join(bin),
    );
    return tool;
}

/// The linked tool of the rig's lock.
fn linked_tool(rig: &mut Rig) -> &mut LockedTool {
    return rig
        .lock
        .tools
        .iter_mut()
        .find(|tool| return tool.declaration.id == LINKED)
        .expect("the sample lock holds the tool");
}

/// The link the sample lock declares.
fn declared_link(rig: &mut Rig) -> PostinstallLink {
    let Some(Postinstall::Link(link)) = linked_tool(rig).declaration.options.postinstall.clone()
    else {
        panic!("the sample tool declares a postinstall link");
    };
    return link;
}

/// Where the declared link lives.
fn link_path(
    rig: &Rig,
    link: &PostinstallLink,
) -> PathBuf {
    return rig
        .scope
        .root
        .join(link.link_dir.as_deref().expect("a link directory"))
        .join(&link.link_name);
}

/// Declares `link` on the linked tool instead of what it declared.
fn declare(
    rig: &mut Rig,
    link: Option<PostinstallLink>,
) {
    linked_tool(rig).declaration.options.postinstall = link.map(Postinstall::Link);
    fs::write(&rig.scope.lock_file, super::lock::render_lock(&rig.lock))
        .expect("publish the changed lock before the next install");
}

/// One postinstall pass over every tool of the rig's lock.
fn sync(rig: &Rig) -> LinkNotices {
    let tools: Vec<&LockedTool> = rig.lock.tools.iter().collect();
    return sync_postinstall_links(&rig.context(), &tools).expect("the pass succeeds");
}

/// Whether anything (even a dangling link) exists at `path`.
fn exists_at(path: &Path) -> bool {
    return fs::symlink_metadata(path).is_ok();
}

#[test]
fn a_link_declared_and_then_dropped_is_removed_by_the_next_install() {
    let mut rig = rig_with_program();
    let link = declared_link(&mut rig);
    let path = link_path(&rig, &link);
    assert!(sync(&rig).retired.is_empty());
    assert!(exists_at(&path), "the first pass makes the link");

    declare(&mut rig, None);
    let notices = sync(&rig);
    assert!(!exists_at(&path), "the dropped link is gone");
    assert_eq!(notices.retired.len(), 1, "{notices:?}");
    assert!(
        notices.retired[0].contains(&path.display().to_string()),
        "{notices:?}"
    );
    assert!(notices.warnings.is_empty(), "{notices:?}");
    assert_eq!(
        sync(&rig),
        LinkNotices::default(),
        "a later pass has nothing left to say"
    );
}

#[test]
fn a_renamed_or_moved_link_leaves_no_old_link_behind() {
    let mut rig = rig_with_program();
    let link = declared_link(&mut rig);
    let old_path = link_path(&rig, &link);
    sync(&rig);

    let renamed = PostinstallLink {
        link_name: format!("{}-renamed", link.link_name),
        ..link.clone()
    };
    declare(&mut rig, Some(renamed.clone()));
    let notices = sync(&rig);
    assert!(!exists_at(&old_path), "the old name is retired");
    assert!(
        exists_at(&link_path(&rig, &renamed)),
        "the new name is made"
    );
    assert_eq!(notices.retired.len(), 1, "{notices:?}");

    let moved = PostinstallLink {
        link_dir: Some(format!(
            "{}-moved",
            link.link_dir.as_deref().expect("a directory")
        )),
        ..renamed.clone()
    };
    declare(&mut rig, Some(moved.clone()));
    sync(&rig);
    assert!(
        !exists_at(&link_path(&rig, &renamed)),
        "the old directory's link is retired"
    );
    assert!(
        exists_at(&link_path(&rig, &moved)),
        "the link is made in the new directory"
    );
}

#[test]
fn a_persons_file_at_a_dropped_links_path_is_left_untouched_with_a_notice_once() {
    let mut rig = rig_with_program();
    let link = declared_link(&mut rig);
    let path = link_path(&rig, &link);
    sync(&rig);
    fs::remove_file(&path).expect("remove the link");
    fs::write(&path, "a person's own script").expect("write the person's file");

    declare(&mut rig, None);
    let notices = sync(&rig);
    assert_eq!(
        fs::read_to_string(&path).expect("still there"),
        "a person's own script"
    );
    assert!(notices.retired.is_empty(), "{notices:?}");
    assert_eq!(notices.warnings.len(), 1, "{notices:?}");
    assert!(
        notices.warnings[0].contains(&path.display().to_string())
            && notices.warnings[0].contains("not a symlink"),
        "{notices:?}"
    );
    assert_eq!(
        sync(&rig),
        LinkNotices::default(),
        "the notice appears once"
    );
}

#[test]
fn a_symlink_a_person_pointed_elsewhere_is_left_untouched_with_a_notice() {
    let mut rig = rig_with_program();
    let link = declared_link(&mut rig);
    let path = link_path(&rig, &link);
    sync(&rig);
    let elsewhere = rig.scope.root.join("somewhere-else");
    fs::write(&elsewhere, "x").expect("write the target");
    fs::remove_file(&path).expect("remove the link");
    std::os::unix::fs::symlink(&elsewhere, &path).expect("a person's link");

    declare(&mut rig, None);
    let notices = sync(&rig);
    assert_eq!(fs::read_link(&path).expect("still a link"), elsewhere);
    assert_eq!(notices.warnings.len(), 1, "{notices:?}");
    assert!(
        notices.warnings[0].contains(&elsewhere.display().to_string()),
        "{notices:?}"
    );
}

#[test]
fn a_link_that_was_never_recorded_is_never_removed() {
    let mut rig = rig_with_program();
    let link = declared_link(&mut rig);
    let path = link_path(&rig, &link);
    sync(&rig);
    // A copy of the situation before the record existed: the same link, no memory of having made it.
    fs::remove_file(rig.scope.launcher_dir.join(".postinstall-links.json"))
        .expect("forget the record");

    declare(&mut rig, None);
    assert_eq!(sync(&rig), LinkNotices::default());
    assert!(
        exists_at(&path),
        "a link nothing recorded is not this tool's to remove"
    );
}

#[test]
fn a_pass_over_a_subset_of_tools_keeps_the_links_of_the_others() {
    let mut rig = rig_with_program();
    let link = declared_link(&mut rig);
    let path = link_path(&rig, &link);
    sync(&rig);

    let none: Vec<&LockedTool> = Vec::new();
    let notices = sync_postinstall_links(&rig.context(), &none).expect("the pass succeeds");
    assert_eq!(notices, LinkNotices::default());
    assert!(exists_at(&path), "the lock still declares the link");
    declare(&mut rig, None);
    assert_eq!(
        sync(&rig).retired.len(),
        1,
        "the record still held it, so the later full pass retires it"
    );
}

#[test]
fn the_install_report_prints_each_retired_link() {
    let report = SyncReport {
        retired_links: vec!["retired the postinstall link /x/cargo".to_string()],
        ..SyncReport::default()
    };
    assert!(
        format_sync_report(&report)
            .contains("chromapm install: retired the postinstall link /x/cargo\n")
    );
}

//region Records that describe another checkout:
// a new worktree starts as a copy of the checkout it was made from, `.cache` included,
// so its record names the links of that other checkout.

/// Copies `source` to `destination` the way a snapshot of a checkout does:
/// every entry,
/// with symbolic links kept as links.
fn copy_as_a_snapshot(
    source: &Path,
    destination: &Path,
) {
    let status = std::process::Command::new("cp")
        .arg("--archive")
        .arg(source)
        .arg(destination)
        .status()
        .expect("start cp");
    assert!(
        status.success(),
        "cp copies {} to {}",
        source.display(),
        destination.display()
    );
}

/// The first checkout has made its link;
/// a second checkout is a snapshot of the first one's `.cache`.
fn second_checkout_copied_from(first: &Rig) -> Rig {
    let second = rig_with_program();
    copy_as_a_snapshot(
        &first.scope.root.join(".cache"),
        &second.scope.root.join(".cache"),
    );
    return second;
}

#[test]
fn a_record_copied_from_another_checkout_never_retires_that_checkouts_links() {
    let mut first = rig_with_program();
    let link = declared_link(&mut first);
    let first_path = link_path(&first, &link);
    sync(&first);
    let first_target = fs::read_link(&first_path).expect("the first checkout made its link");

    let mut second = second_checkout_copied_from(&first);
    let second_link = declared_link(&mut second);
    let second_path = link_path(&second, &second_link);
    let notices = sync(&second);

    assert_eq!(
        fs::read_link(&first_path).expect("the first checkout's link is still a link"),
        first_target
    );
    assert!(
        exists_at(&second_path),
        "the second checkout made its own link"
    );
    assert_eq!(
        notices,
        LinkNotices::default(),
        "the second checkout retired or warned about nothing of its own"
    );
}

#[test]
fn a_record_copied_from_another_checkout_is_rewritten_to_name_only_the_new_checkouts_links() {
    let mut first = rig_with_program();
    let first_link = declared_link(&mut first);
    let first_path = link_path(&first, &first_link);
    sync(&first);

    let mut second = second_checkout_copied_from(&first);
    let second_link = declared_link(&mut second);
    let second_path = link_path(&second, &second_link);
    sync(&second);

    let record = fs::read_to_string(second.scope.launcher_dir.join(".postinstall-links.json"))
        .expect("the second record");
    assert!(
        record.contains(&second_path.display().to_string()),
        "{record}"
    );
    assert!(
        !record.contains(&first_path.display().to_string()),
        "{record}"
    );
}

#[test]
fn a_link_of_a_checkout_nested_inside_this_one_is_never_retired() {
    let mut rig = rig_with_program();
    let link = declared_link(&mut rig);
    let nested = rig
        .scope
        .root
        .join(".claude")
        .join("worktrees")
        .join("topic");
    let nested_directory = nested.join(link.link_dir.as_deref().expect("a link directory"));
    fs::create_dir_all(&nested_directory).expect("make the nested checkout");
    fs::write(nested.join(".git"), "gitdir: elsewhere\n").expect("mark it as a checkout");
    let nested_path = nested_directory.join(&link.link_name);
    let target = rig.scope.root.join("launcher");
    fs::write(&target, "x").expect("write the target");
    std::os::unix::fs::symlink(&target, &nested_path).expect("the nested checkout's link");
    let record = format!(
        "{{\"links\": {{\"{}\": \"{}\"}}}}",
        nested_path.display(),
        target.display()
    );
    fs::create_dir_all(&rig.scope.launcher_dir).expect("make the launcher directory");
    fs::write(
        rig.scope.launcher_dir.join(".postinstall-links.json"),
        record,
    )
    .expect("write the record");

    let notices = sync(&rig);
    assert!(
        exists_at(&nested_path),
        "the nested checkout keeps its link"
    );
    assert_eq!(notices, LinkNotices::default());
}

/// A context of the rig's fakes over the global scope and these tools.
fn global_context<'a>(
    rig: &'a Rig,
    global: &'a super::scope::Scope,
    tools: &'a [LockedTool],
) -> super::context::Context<'a> {
    return super::context::Context {
        scope: global,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &rig.host,
        tools,
    };
}

#[test]
fn a_link_the_global_scope_made_in_the_users_bin_directory_is_still_retired() {
    let rig = rig_with_program();
    let global = super::scope::global_scope(&rig.env).expect("a global scope");
    write_executable(
        &current_link(&global.toolchain_root, "monochromatic-chromapm")
            .join("bin")
            .join(PROGRAM),
    );
    let mut tools = rig.lock.tools.clone();
    let tool = tools
        .iter_mut()
        .find(|candidate| return candidate.declaration.id == LINKED)
        .expect("the sample lock holds the tool");
    let Some(Postinstall::Link(link)) = tool.declaration.options.postinstall.clone() else {
        panic!("the sample tool declares a postinstall link");
    };
    tool.declaration.options.postinstall = Some(Postinstall::Link(PostinstallLink {
        link_dir: None,
        ..link.clone()
    }));
    let path = global.link_dir.join(&link.link_name);
    let linked: Vec<&LockedTool> = tools.iter().collect();
    sync_postinstall_links(&global_context(&rig, &global, &tools), &linked)
        .expect("the first pass succeeds");
    assert!(
        exists_at(&path),
        "the global pass links into the user's bin directory"
    );

    tools
        .iter_mut()
        .find(|candidate| return candidate.declaration.id == LINKED)
        .expect("the tool")
        .declaration
        .options
        .postinstall = None;
    let mut published = rig.lock.clone();
    published.tools.clone_from(&tools);
    fs::create_dir_all(
        global
            .lock_file
            .parent()
            .expect("the account lock has a directory"),
    )
    .expect("create the account configuration directory");
    fs::write(&global.lock_file, super::lock::render_lock(&published))
        .expect("publish the account lock without the alias");
    let dropped: Vec<&LockedTool> = tools.iter().collect();
    let notices = sync_postinstall_links(&global_context(&rig, &global, &tools), &dropped)
        .expect("the second pass succeeds");
    assert!(!exists_at(&path), "the dropped global link is gone");
    assert_eq!(notices.retired.len(), 1, "{notices:?}");
}

//endregion

#[test]
fn a_postinstall_link_whose_source_bin_is_missing_is_reported_as_a_warning() {
    let mut rig = Rig::new();
    let link = PostinstallLink {
        source_bin: "missing-source-bin".to_string(),
        link_name: "missing-alias".to_string(),
        link_dir: Some(".cache/missing-bin".to_string()),
    };
    declare(&mut rig, Some(link));
    let notices = sync(&rig);
    assert!(
        notices.warnings.iter().any(|line| {
            return line.contains("missing-alias")
                && line.contains("missing-source-bin")
                && line.contains("postinstall link");
        }),
        "{notices:?}"
    );
    assert!(notices.retired.is_empty(), "{notices:?}");
    assert!(
        !exists_at(&rig.scope.root.join(".cache/missing-bin/missing-alias")),
        "the link was not made"
    );
}

#[test]
fn an_earlier_install_keeps_a_recorded_alias_the_on_disk_lock_still_declares() {
    let mut rig = rig_with_program();
    let link = declared_link(&mut rig);
    let path = link_path(&rig, &link);
    sync(&rig);
    let target = fs::read_link(&path).expect("the later pass created the alias");
    // The old install never saw this declaration. The published lock is unchanged.
    linked_tool(&mut rig).declaration.options.postinstall = None;

    let notices = sync(&rig);
    assert_eq!(fs::read_link(&path).expect("keep the alias"), target);
    assert!(notices.retired.is_empty(), "{notices:?}");
    let record = super::postinstall_links::record_file(&rig.context());
    let read = super::postinstall_links::read_record(&record);
    assert_eq!(read.links.get(&path), Some(&target));
}

#[test]
fn a_directory_at_the_first_postinstall_link_does_not_prevent_the_next() {
    let mut rig = Rig::new();
    let first: LockedTool = a_linked_tool(
        &rig,
        "cargo:first-linked",
        "first-program",
        "first-link",
        ".cache/first-linked-bin",
    );
    let second: LockedTool = a_linked_tool(
        &rig,
        "cargo:second-linked",
        "second-program",
        "second-link",
        ".cache/second-linked-bin",
    );
    rig.lock.tools = vec![first, second];
    fs::write(&rig.scope.lock_file, super::lock::render_lock(&rig.lock))
        .expect("publish the lock of the two linked tools");
    let first_path: PathBuf = rig.scope.root.join(".cache/first-linked-bin/first-link");
    fs::create_dir_all(&first_path).expect("a directory stands where the first link goes");
    fs::write(first_path.join("a-person-file"), "keep\n").expect("write a file in the directory");
    let user_target: PathBuf = rig.scope.root.join("user-target");
    fs::write(&user_target, "person's target\n").expect("write an unrelated user's target");
    let user_link: PathBuf = rig.scope.root.join(".cache/first-linked-bin/a-users-link");
    std::os::unix::fs::symlink(&user_target, &user_link)
        .expect("a user's link stands beside the blocked link");

    let tools: Vec<&LockedTool> = rig.lock.tools.iter().collect();
    let error = sync_postinstall_links(&rig.context(), &tools)
        .expect_err("the directory at the first link fails that link");
    assert!(
        error.text().contains(&first_path.display().to_string()),
        "{error}"
    );
    let second_path: PathBuf = rig.scope.root.join(".cache/second-linked-bin/second-link");
    assert!(
        second_path.is_symlink(),
        "the later independent link is made after the first failed: {error}"
    );
    let second_target: PathBuf = version_directory(
        &rig.scope.toolchain_root,
        "second-program",
        &rig.lock.tools[1].version,
    )
    .join("bin/second-program");
    assert_eq!(
        fs::read_link(&second_path).expect("the second link is a symlink"),
        second_target
    );
    assert_eq!(
        fs::read_to_string(first_path.join("a-person-file")).expect("the directory stays"),
        "keep\n",
        "the directory at the blocked link is untouched"
    );
    assert_eq!(
        fs::read_link(&user_link).expect("the unrelated user link stays"),
        user_target,
        "an unrelated user link in the same folder is untouched"
    );
    let record = read_record(&record_file(&rig.context()));
    assert_eq!(
        record.links.get(&second_path),
        Some(&second_target),
        "the made link is recorded: {record:?}"
    );
    assert!(
        !record.links.contains_key(&first_path),
        "the blocked path is not recorded as a made link: {record:?}"
    );
}

#[test]
fn the_first_of_two_blocked_postinstall_links_is_reported_and_a_later_link_is_still_made() {
    let mut rig = Rig::new();
    let first: LockedTool = a_linked_tool(
        &rig,
        "cargo:first-blocked",
        "first-blocked-program",
        "first-blocked-link",
        ".cache/first-blocked-bin",
    );
    let second: LockedTool = a_linked_tool(
        &rig,
        "cargo:second-blocked",
        "second-blocked-program",
        "second-blocked-link",
        ".cache/second-blocked-bin",
    );
    let third: LockedTool = a_linked_tool(
        &rig,
        "cargo:third-linked",
        "third-linked-program",
        "third-linked-link",
        ".cache/third-linked-bin",
    );
    rig.lock.tools = vec![first, second, third];
    let first_path: PathBuf = rig
        .scope
        .root
        .join(".cache/first-blocked-bin/first-blocked-link");
    let second_path: PathBuf = rig
        .scope
        .root
        .join(".cache/second-blocked-bin/second-blocked-link");
    fs::create_dir_all(&first_path).expect("a directory blocks the first link");
    fs::create_dir_all(&second_path).expect("a directory blocks the second link");
    let tools: Vec<&LockedTool> = rig.lock.tools.iter().collect();
    let outcome = make_postinstall_links(&rig.context(), &tools);
    let error = outcome.error.as_ref().expect("both blocked links fail");
    assert!(
        error.text().contains(&first_path.display().to_string()),
        "the first failure is kept: {error}"
    );
    assert!(
        !error.text().contains(&second_path.display().to_string()),
        "a later failure does not replace the first: {error}"
    );
    assert_eq!(outcome.made.len(), 1, "the third link is made: {outcome:?}");
    assert_eq!(
        outcome.made[0].path,
        rig.scope
            .root
            .join(".cache/third-linked-bin/third-linked-link"),
        "the later independent entry was attempted"
    );
    assert!(
        first_path.is_dir() && second_path.is_dir(),
        "both directories stay"
    );
}

#[test]
fn a_failed_link_keeps_a_declared_target_in_the_record_and_retires_a_stale_link() {
    let mut rig = rig_with_program();
    let stale: LockedTool = a_linked_tool(
        &rig,
        "cargo:stale-linked",
        "stale-linked-program",
        "stale-linked-link",
        ".cache/stale-linked-bin",
    );
    rig.lock.tools.push(stale);
    fs::write(&rig.scope.lock_file, super::lock::render_lock(&rig.lock))
        .expect("publish the lock with both links");
    sync(&rig);
    let link = declared_link(&mut rig);
    let declared_path: PathBuf = link_path(&rig, &link);
    let declared_target: PathBuf =
        fs::read_link(&declared_path).expect("the first pass made the declared link");
    let stale_path: PathBuf = rig
        .scope
        .root
        .join(".cache/stale-linked-bin/stale-linked-link");
    assert!(
        stale_path.is_symlink(),
        "the first pass made the stale link"
    );

    let blocked: LockedTool = a_linked_tool(
        &rig,
        "cargo:blocked-linked",
        "blocked-linked-program",
        "blocked-linked-link",
        ".cache/blocked-linked-bin",
    );
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id != "cargo:stale-linked");
    rig.lock.tools.push(blocked);
    fs::write(&rig.scope.lock_file, super::lock::render_lock(&rig.lock))
        .expect("publish the lock that dropped the stale link");
    let blocked_path: PathBuf = rig
        .scope
        .root
        .join(".cache/blocked-linked-bin/blocked-linked-link");
    fs::create_dir_all(&blocked_path).expect("a directory blocks the new link");
    fs::remove_file(
        current_link(&rig.scope.toolchain_root, "monochromatic-chromapm")
            .join("bin")
            .join(PROGRAM),
    )
    .expect("the declared program is temporarily absent, so its link is not remade");

    let tools: Vec<&LockedTool> = rig.lock.tools.iter().collect();
    let error = sync_postinstall_links(&rig.context(), &tools)
        .expect_err("the blocked link fails the pass");
    assert!(
        error.text().contains(&blocked_path.display().to_string()),
        "{error}"
    );
    assert!(
        blocked_path.is_dir(),
        "the directory that blocked the link stays"
    );
    assert!(
        !exists_at(&stale_path),
        "the stale link is retired even though another link failed"
    );
    assert_eq!(
        fs::read_link(&declared_path).expect("the declared link stays"),
        declared_target
    );
    let record = read_record(&record_file(&rig.context()));
    assert_eq!(
        record.links.get(&declared_path),
        Some(&declared_target),
        "a recorded target the lock still declares is protected: {record:?}"
    );
    assert!(
        !record.links.contains_key(&stale_path),
        "the stale record entry leaves with its link: {record:?}"
    );
    assert!(
        !record.links.contains_key(&blocked_path),
        "the blocked path is not recorded as made: {record:?}"
    );
}

#[test]
fn an_unreadable_lock_leaves_the_alias_and_its_record_for_a_later_install() {
    let mut rig = rig_with_program();
    let link = declared_link(&mut rig);
    let path = link_path(&rig, &link);
    sync(&rig);
    let record = super::postinstall_links::record_file(&rig.context());
    let before = fs::read(&record).expect("the first install recorded the alias");
    linked_tool(&mut rig).declaration.options.postinstall = None;
    fs::remove_file(&rig.scope.lock_file).expect("the lock is temporarily missing");

    let blocked = sync(&rig);
    assert!(
        path.is_symlink(),
        "a missing lock cannot authorize a removal"
    );
    assert_eq!(fs::read(&record).expect("keep the record"), before);
    assert!(blocked.retired.is_empty(), "{blocked:?}");
    assert!(
        blocked
            .warnings
            .iter()
            .any(|line| return line.contains("chromapm.lock.json")),
        "{blocked:?}"
    );

    declare(&mut rig, None);
    let retried = sync(&rig);
    assert_eq!(retried.retired.len(), 1, "{retried:?}");
    assert!(
        !exists_at(&path),
        "a readable lock now confirms the removal"
    );
    assert_eq!(sync(&rig), LinkNotices::default());
}
