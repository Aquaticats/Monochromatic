//! Controls for what a finished member of the pool must be:
//!  a creation's tree is accepted,
//! and every leftover of a use is refused by name.

use super::*;
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::BuildPartClock;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_template::ShadowTemplate;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_the_commit_free_parts::create_shadow_template;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A repository with two commits on `main`,
///  whose shadow the creation can be made from,
///  and whose own Git starts no automatic maintenance.
/// Why:
///  Git starts `maintenance run --auto` behind every commit it makes,
/// detached by default
/// (`prepare_auto_maintenance` in Git's `run-command.c`),
///  and that run holds `objects/maintenance.lock` until it ends,
///  so a run forced while it holds the lock skips every task and exits zero.
///  The controls in this file force that upkeep themselves,
///  so they would race a child of the fixture and pass or fail on timing;
///  `prepare_auto_maintenance` starts no child while `maintenance.auto` is false,
///  and with that key unset it starts none unless `gc.auto` is positive,
///  so the fixture states both in its config before its first commit
///  and never has a child to race.
///  `git maintenance run --auto` itself reads neither key for its `worktree-prune` task
///  (`worktree_prune_condition` in `builtin/gc.c`),
///  so the controls still force the same task.
fn repository_of(root: &Path) -> PathBuf {
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    git(repo.as_path(), &["config", "maintenance.auto", "false"]);
    git(repo.as_path(), &["config", "gc.auto", "0"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    git(repo.as_path(), &["add", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=a"]);
    return repo;
}

/// The facts of a repository's shadow.
fn template_of(repo: &Path) -> ShadowTemplate {
    let context = git_context();
    let layout =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::capture_invocation_layout(&context, repo, false)
            .expect("layout");
    return ShadowTemplate::of(&context, &layout).expect("template");
}

/// A shadow of a fixture,
/// made exactly as a commit makes it,
/// at a path of the control's choosing.
fn creation(
    root: &Path,
    template: &ShadowTemplate,
    name: &str,
) -> PathBuf {
    let shadow: PathBuf = root.join(name);
    let mut clock: BuildPartClock = BuildPartClock::begin("test");
    create_shadow_template(&git_context(), template, shadow.as_path(), &mut clock)
        .expect("creation");
    return shadow;
}

/// What:
///  The names of the entries a common Git directory collects that no commit reads,
///  which the test writes and then takes away.
/// Why:
///  A member holds no link to any of them,
/// so losing one is no reason to refuse it,
///  and a busy repository drops such state by itself
///  (`an_entry_no_commit_reads_that_the_repository_lost_is_no_refusal` names the entries it does this with,
///  `FETCH_HEAD`,
/// its own log generations and a removed worktree among them;
///  `shadow_links.rs`,
///  `is_shared_shadow_entry`).
const UNREAD_ENTRY_NAMES: &[&str] = &[
    "FETCH_HEAD",
    "monochromatic-git-policy-cli-commit-timing.jsonl",
    "lost-found",
    "cli-git-captures",
];

/// What:
///  Writes `UNREAD_ENTRY_NAMES` into the repository's common Git directory,
///  registers a linked worktree in that repository,
///  and answers the common directory.
/// Why:
///  The `worktrees` entry is state no commit reads that the repository loses by itself,
///  so the fixture writes it as a registration Git can read:
///  the automatic maintenance Git starts after every commit it makes
///  (`maintenance run --auto`,
/// detached by default,
///  `prepare_auto_maintenance` in Git's `run-command.c`)
///  runs its `worktree-prune` task,
///  which removes a `worktrees/<id>` that holds no `gitdir` file
///  and then the folder it leaves empty
///  (`should_prune_worktree` in Git's `worktree.c`,
///  `delete_worktrees_dir_if_empty` in `builtin/worktree.c`).
///  A folder written here by hand was gone before the test removed it in a whole gate
///  (issue 6325),
///  and `an_upkeep_of_the_repository_takes_a_folder_that_holds_no_gitdir`
///  forces that upkeep in the foreground,
///  which is the order that took it.
fn write_unread_state(
    root: &Path,
    repo: &Path,
) -> PathBuf {
    let common: PathBuf = repo.join(".git");
    for name in UNREAD_ENTRY_NAMES {
        std::fs::write(common.join(name), b"state").expect("an entry no commit reads");
    }
    let another: PathBuf = root.join("another");
    git(
        repo,
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            another.to_str().expect("fixture"),
        ],
    );
    return common;
}

/// A creation's own tree is what a member must be.
#[test]
fn a_creation_is_what_a_member_must_be() {
    let root: PathBuf = fixture("shadow-pool-member-creation");
    let repo: PathBuf = repository_of(root.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    let shadow: PathBuf = creation(root.as_path(), &template, "created");
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        None,
        "a creation is a member"
    );
    remove(root.as_path());
}

/// A link at a member's name is refused,
/// because a creation makes the directory it made and a claim relies on that directory,
/// never on whichever directory a link there names.
/// Why:
///   Reading the member follows a link,
/// so a link here would be judged as the tree it names,
/// and the commit's own writes would land in that tree:
///  they are gone when the tree's owner claims it,
/// and a commit whose writes fail is a commit real Git would have completed.
#[test]
fn a_member_that_is_a_link_to_another_member_is_refused() {
    let root: PathBuf = fixture("shadow-pool-member-link");
    let repo: PathBuf = repository_of(root.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    let member: PathBuf = creation(root.as_path(), &template, "created");
    assert_eq!(
        refusal(&template, member.as_path()).expect("checked"),
        None,
        "a creation is a member"
    );
    let link: PathBuf = root.join("member-link");
    std::os::unix::fs::symlink(member.as_path(), link.as_path())
        .expect("a link at a member's name");
    assert_eq!(
        refusal(&template, link.as_path()).expect("checked"),
        Some(String::from("it is not the directory a creation makes")),
        "a link to a member is not the directory a creation made"
    );
    remove(root.as_path());
}

/// A link at a name the creation makes itself is refused,
/// because a creation writes a file or makes a directory there and never a link,
/// and a write through a link reaches the file it names,
/// which here is the repository's own `HEAD`.
#[test]
fn a_link_at_a_name_the_creation_makes_is_refused() {
    let root: PathBuf = fixture("shadow-pool-member-own-link");
    let repo: PathBuf = repository_of(root.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    let shadow: PathBuf = creation(root.as_path(), &template, "created");
    std::fs::remove_file(shadow.join("HEAD").as_path()).expect("the HEAD a creation wrote");
    std::os::unix::fs::symlink(
        repo.join(".git").join("HEAD").as_path(),
        shadow.join("HEAD").as_path(),
    )
    .expect("a link where the creation writes HEAD");
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        Some(String::from(
            "it holds HEAD as a link, which this invocation's creation does not make"
        )),
        "a link at HEAD is not the file a creation writes"
    );
    remove(root.as_path());
}

/// A per-worktree configuration that differs from the one a creation would copy is refused,
/// byte for byte:
/// two files whose bytes differ in a way that decodes to the same text are still two configurations,
/// and a commit that took the older one would run the editor,
/// the hook or the command the person has since changed.
/// Why:
///   The copy a creation makes is the bytes of the file,
/// so the comparison over them is the one that answers whether
///  the member is what a creation would have made.
#[test]
fn a_worktree_configuration_is_compared_by_its_bytes() {
    let root: PathBuf = fixture("shadow-pool-member-worktree-configuration");
    let repo: PathBuf = repository_of(root.as_path());
    git(
        repo.as_path(),
        &["config", "extensions.worktreeConfig", "true"],
    );
    // Git reads the per-worktree file as bytes, so an editor path that is not text is a configuration it accepts.
    let first: &[u8] = b"[core]\n\teditor = \x80\n";
    let second: &[u8] = b"[core]\n\teditor = \x81\n";
    std::fs::write(repo.join(".git/config.worktree").as_path(), first)
        .expect("the per-worktree file");
    let template: ShadowTemplate = template_of(repo.as_path());
    let shadow: PathBuf = creation(root.as_path(), &template, "created");
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        None,
        "the copy a creation made is a member"
    );
    std::fs::write(repo.join(".git/config.worktree").as_path(), second)
        .expect("another editor, in bytes");
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        Some(String::from(
            "its copy of the worktree's configuration is not the one a creation would copy"
        )),
        "two configurations that decode to the same text are still two configurations"
    );
    remove(root.as_path());
}

/// A claim asks one question of each entry the creation shares:
/// where its link points.
/// Why:
///   The entry's type comes with the listing of the member,
/// and a link that is missing or is not a link already fails the read of its target,
/// so a second question per entry is a question whose answer the call beside it gives.
/// The claim on this volume is the one a commit waits on,
/// and the disk under it stalls on single questions for seconds
/// (`doc/planning/cli-git-commit-latency-under-many-agents.md`,
/// "The repository scratch sweep and a conclusion's copies,
/// off the commit's path").
#[test]
fn a_claim_asks_one_link_question_of_each_shared_entry() {
    let root: PathBuf = fixture("shadow-pool-member-questions");
    let repo: PathBuf = repository_of(root.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    let (shared, _) = crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_links::shared_entries_of(
        template.common_dir.as_path(),
        template.git_dir.as_path(),
    )
    .expect("shared entries");
    let shadow: PathBuf = creation(root.as_path(), &template, "created");
    reset_link_questions();
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        None,
        "a creation is a member"
    );
    assert_eq!(
        link_questions(),
        shared.len() as u64,
        "a claim asks the target of each of the {} shared entries once, and nothing else of them",
        shared.len()
    );
    remove(root.as_path());
}

/// A leftover of a use is refused,
/// and the refusal names it rather than guessing.
#[test]
fn a_leftover_of_a_use_is_refused() {
    let root: PathBuf = fixture("shadow-pool-member-leftovers");
    let repo: PathBuf = repository_of(root.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    for (name, leftover) in [
        ("state", "MERGE_HEAD"),
        ("index", "index"),
        ("log", "COMMIT_EDITMSG"),
        ("sequencer", "sequencer"),
    ] {
        let shadow: PathBuf = creation(
            root.as_path(),
            &template,
            format!("created-{name}").as_str(),
        );
        std::fs::write(shadow.join(leftover).as_path(), b"x\n").expect("leftover");
        assert_eq!(
            refusal(&template, shadow.as_path()).expect("checked"),
            Some(format!(
                "it holds {leftover}, which this invocation's creation does not make"
            )),
            "{leftover}"
        );
    }
    remove(root.as_path());
}

/// A member that holds a pack or a ref of an earlier commit is refused,
/// because no creation leaves one.
#[test]
fn a_pack_or_a_ref_is_refused() {
    let root: PathBuf = fixture("shadow-pool-member-objects");
    let repo: PathBuf = repository_of(root.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    let packed: PathBuf = creation(root.as_path(), &template, "created-pack");
    // A pack is what a used shadow holds, and the creation leaves its folder to Git, so a use makes it.
    std::fs::create_dir(packed.join("objects").join("pack").as_path())
        .expect("the pack folder a use made");
    std::fs::write(
        packed
            .join("objects")
            .join("pack")
            .join("pack-x.pack")
            .as_path(),
        b"x",
    )
    .expect("pack");
    assert_eq!(
        refusal(&template, packed.as_path()).expect("checked"),
        Some(String::from("it holds a pack, which no creation leaves"))
    );
    let referenced: PathBuf = creation(root.as_path(), &template, "created-ref");
    // A ref is what a used shadow's commit writes, and the creation leaves its folder to Git.
    std::fs::create_dir_all(referenced.join("refs").join("heads").as_path())
        .expect("the ref folder a use made");
    std::fs::write(
        referenced.join("refs").join("heads").join("main").as_path(),
        b"0123456789012345678901234567890123456789\n",
    )
    .expect("ref");
    assert_eq!(
        refusal(&template, referenced.as_path()).expect("checked"),
        Some(String::from("it holds a ref, which no creation leaves"))
    );
    remove(root.as_path());
}

/// What:
///  A rotation of the wrapper's own timing log between the fill and the claim refuses nothing,
///  and the member is still the tree a creation would make.
/// Why:
///   The wrapper rotates every log it appends to into generations beside it
///  (`log_generations_kept_to_a_bound.rs`),
///  so a member filled before a rotation holds no link at the generation's name.
///  A claim that judged a member against every top-level entry of the common directory
///  refused every such member and made a commit that met one build its own shadow,
///  which is the defect of 2026-11-11
///  (`[warn] [shadowPool] refused the pooled shadow member-...: the shared entry
///  monochromatic-git-policy-cli-commit-timing.jsonl.7 is not in the member`).
///  What a commit reads is the named set of shared entries,
///  and the wrapper's own records are not among them:
/// a shadow that linked one would let a commit write into it.
#[test]
fn a_rotation_of_the_wrappers_own_timing_log_between_the_fill_and_the_claim_refuses_nothing() {
    let root: PathBuf = fixture("shadow-pool-member-log-rotation");
    let repo: PathBuf = repository_of(root.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    // The log itself, which a commit of this repository has already written: a member of this moment links it, and
    //  the rotation of the same log is what a later command writes beside it.
    let log: String = String::from(crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_timing::TIMING_FILE);
    std::fs::write(template.common_dir.join(log.as_str()), b"{\"round\":1}\n")
        .expect("the wrapper's own timing log");
    let member: PathBuf = creation(root.as_path(), &template, "created");
    assert_eq!(
        refusal(&template, member.as_path()).expect("checked"),
        None,
        "the creation is a member before the rotation"
    );
    // The generations a rotation of the wrapper's own timing log leaves in the common directory.
    for generation in [".1", ".7"] {
        let name: String = format!("{log}{generation}");
        std::fs::write(template.common_dir.join(name.as_str()), b"{\"round\":1}\n")
            .expect("a generation of the timing log");
    }
    assert_eq!(
        refusal(&template, member.as_path()).expect("checked"),
        None,
        "the wrapper's own log is no entry a commit reads, so its rotation refuses nothing"
    );
    // The positive control: an entry a commit does read that appeared after the fill is still refused. `rr-cache` is a
    //  directory a rerere run makes, and `lfs` is the one shared name the creation always makes and links.
    let rerere: PathBuf = template.common_dir.join("rr-cache");
    std::fs::create_dir_all(rerere.as_path()).expect("the shared rr-cache directory");
    assert_eq!(
        refusal(&template, member.as_path()).expect("checked"),
        Some(String::from(
            "the shared entry rr-cache is not in the member"
        )),
        "an entry a commit reads that the repository gained is still a refusal"
    );
    remove(root.as_path());
}

/// A link that points somewhere other than the repository's own entry is refused,
/// and so is a missing one.
#[test]
fn a_link_of_another_repository_is_refused() {
    let root: PathBuf = fixture("shadow-pool-member-links");
    let repo: PathBuf = repository_of(root.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir(elsewhere.as_path()).expect("elsewhere");
    let moved: PathBuf = creation(root.as_path(), &template, "created-moved");
    let link: PathBuf = moved.join("info");
    std::fs::remove_file(link.as_path()).expect("the real link");
    std::os::unix::fs::symlink(elsewhere.as_path(), link.as_path()).expect("another link");
    assert_eq!(
        refusal(&template, moved.as_path()).expect("checked"),
        Some(String::from(
            "the shared entry info links somewhere other than the repository's own entry"
        ))
    );
    let missing: PathBuf = creation(root.as_path(), &template, "created-missing");
    std::fs::remove_file(missing.join("hooks").as_path()).expect("the real link");
    assert_eq!(
        refusal(&template, missing.as_path()).expect("checked"),
        Some(String::from("the shared entry hooks is not in the member"))
    );
    remove(root.as_path());
}

/// A member whose config names another worktree root,
/// another object directory or another `HEAD` is refused.
#[test]
fn a_config_of_another_invocation_is_refused() {
    let root: PathBuf = fixture("shadow-pool-member-config");
    let repo: PathBuf = repository_of(root.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    let shadow: PathBuf = creation(root.as_path(), &template, "created");
    let mut other: ShadowTemplate = template.clone();
    other.repository_root = root.join("elsewhere");
    assert_eq!(
        refusal(&other, shadow.as_path()).expect("checked"),
        Some(String::from(
            "its config is not the one this invocation would write"
        ))
    );
    let mut other_object_directory: ShadowTemplate = template.clone();
    other_object_directory.object_directory = root.join("objects-elsewhere");
    assert_eq!(
        refusal(&other_object_directory, shadow.as_path()).expect("checked"),
        Some(String::from(
            "its alternates do not name this invocation's object directory"
        ))
    );
    std::fs::write(shadow.join("HEAD").as_path(), b"ref: refs/heads/other\n").expect("head");
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        Some(String::from(
            "its HEAD is not the one a creation leaves before a commit names its branch"
        ))
    );
    remove(root.as_path());
}

/// A linked worktree that keeps its own `info` is never served by the pool.
#[test]
fn a_worktree_that_keeps_its_own_info_is_refused() {
    let root: PathBuf = fixture("shadow-pool-member-sparse");
    let repo: PathBuf = repository_of(root.as_path());
    let linked: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            linked.to_str().expect("fixture"),
        ],
    );
    let git_dir: PathBuf = repo.join(".git").join("worktrees").join("linked");
    std::fs::create_dir_all(git_dir.join("info")).expect("worktree info");
    std::fs::write(git_dir.join("info").join("sparse-checkout"), "/*\n").expect("sparse");
    let template: ShadowTemplate = template_of(linked.as_path());
    let shadow: PathBuf = creation(root.as_path(), &template, "created");
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        Some(String::from(
            "this worktree keeps its own info directory, so its shadows are made where the commit is"
        ))
    );
    remove(root.as_path());
}

/// What:
///  An entry a commit does not read that the repository has since lost is no refusal.
/// Why:
///   The member holds the link a creation made,
/// and a link to a name that is gone resolves to nothing,
///  which is the view a creation of this moment gives:
/// a common directory that collects and drops state all day
///  (`FETCH_HEAD`,
/// its own log generations,
/// a removed worktree)
///  must not refuse a member over it.
#[test]
fn an_entry_no_commit_reads_that_the_repository_lost_is_no_refusal() {
    let root: PathBuf = fixture("shadow-pool-member-unread-state-gone");
    let repo: PathBuf = repository_of(root.as_path());
    let common: PathBuf = write_unread_state(root.as_path(), repo.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    let shadow: PathBuf = creation(root.as_path(), &template, "created");
    for name in UNREAD_ENTRY_NAMES {
        std::fs::remove_file(common.join(name)).expect("gone");
    }
    // The folder goes as a removed worktree leaves it, and its registration is one Git keeps (`write_unread_state`).
    std::fs::remove_dir_all(common.join("worktrees")).expect("gone");
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        None,
        "state no commit reads is no reason to refuse a member"
    );
    remove(root.as_path());
}

/// What:
///  A control of the fixture,
/// not of the shadow code:
///  the upkeep Git runs after a commit it makes takes a folder that is named as a worktree registration
///  and holds no `gitdir` file,
///  with the empty `worktrees` folder behind it.
/// Why:
///  Issue 6325:
///  such a folder is not a registration Git can read,
///  so the first maintenance the repository runs removes it,
///  and a test may not require it to still be there.
///  This control runs that upkeep in the foreground,
///  which is the order under which a whole gate lost the entry,
///  so the cause is measured with no host load and no timing luck.
///  `repository_of` states the config that keeps the fixture's own commits from starting that upkeep,
///  so the run forced here is the only one;
///  the folder going is that run's own effect,
///  so a run that skipped its work fails here instead of passing.
#[test]
fn an_upkeep_of_the_repository_takes_a_folder_that_holds_no_gitdir() {
    let root: PathBuf = fixture("shadow-pool-member-unread-state-upkeep");
    let repo: PathBuf = repository_of(root.as_path());
    let common: PathBuf = repo.join(".git");
    std::fs::create_dir_all(common.join("worktrees").join("another"))
        .expect("a folder named as a registration");
    git(
        repo.as_path(),
        &["maintenance", "run", "--auto", "--no-detach"],
    );
    assert!(
        std::fs::symlink_metadata(common.join("worktrees").as_path()).is_err(),
        "the upkeep takes the folder that holds no gitdir file, and the empty folder behind it"
    );
    remove(root.as_path());
}

/// What:
///  A control of the fixture,
/// not of the shadow code:
///  the upkeep Git runs after a commit it makes leaves every entry the member control writes,
///  the linked worktree's registration among them,
///  and takes a folder named as a registration beside them that holds no `gitdir` file.
/// Why:
///  `an_upkeep_of_the_repository_takes_a_folder_that_holds_no_gitdir` shows what that upkeep takes,
///  so the state the member control depends on must be a registration Git can read,
///  which is what `write_unread_state` makes.
///  A test that wrote a folder by hand instead fails here.
///  The folder with no `gitdir` file must go:
///  that is the evidence that the forced run took a task,
///  without which every entry surviving would also be a run that did nothing.
#[test]
fn the_state_the_member_control_writes_is_state_the_upkeep_keeps() {
    let root: PathBuf = fixture("shadow-pool-member-unread-state-upkeep-registered");
    let repo: PathBuf = repository_of(root.as_path());
    let common: PathBuf = write_unread_state(root.as_path(), repo.as_path());
    let taken: PathBuf = common.join("worktrees").join("an-entry-the-upkeep-takes");
    std::fs::create_dir_all(taken.as_path())
        .expect("a folder named as a registration, holding no gitdir file");
    git(
        repo.as_path(),
        &["maintenance", "run", "--auto", "--no-detach"],
    );
    assert!(
        std::fs::symlink_metadata(taken.as_path()).is_err(),
        "the forced upkeep ran, because it took the folder that holds no gitdir file"
    );
    for name in UNREAD_ENTRY_NAMES {
        assert!(
            std::fs::symlink_metadata(common.join(name).as_path()).is_ok(),
            "the upkeep leaves {name}"
        );
    }
    assert!(
        common.join("worktrees").join("another").is_dir(),
        "the upkeep leaves the registration the fixture writes, because Git can read it"
    );
    remove(root.as_path());
}

/// What:
///  An entry a commit reads that appeared after the member was made is a refusal,
///  named as the entry it would miss.
/// Why:
///   A member made before `info` or `rr-cache` existed would give the commit a view of the
///  repository as it was then,
///   so the member that would miss one is removed rather than trusted.
#[test]
fn an_entry_a_commit_reads_that_appeared_after_the_member_is_a_refusal() {
    let root: PathBuf = fixture("shadow-pool-member-read-state-appeared");
    let repo: PathBuf = repository_of(root.as_path());
    let common: PathBuf = repo.join(".git");
    assert!(
        std::fs::symlink_metadata(common.join("rr-cache").as_path()).is_err(),
        "this repository has no rr-cache"
    );
    let template: ShadowTemplate = template_of(repo.as_path());
    let shadow: PathBuf = creation(root.as_path(), &template, "created");
    std::fs::create_dir(common.join("rr-cache")).expect("rerere records something");
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        Some(String::from(
            "the shared entry rr-cache is not in the member"
        ))
    );
    remove(root.as_path());
}

/// What:
///  A real entry at a shared name the repository still holds is a refusal,
///  named as the link the member is not.
/// Why:
///   The listing of the member answers the type of every entry it holds,
/// so the one question a shared name is asked of the file system is where its link points:
/// a directory or a file where a creation linked the repository's own entry
///  is a leftover of a use,
/// and the next commit would trust what it holds.
#[test]
fn a_real_entry_at_a_shared_name_the_repository_holds_is_a_refusal() {
    let root: PathBuf = fixture("shadow-pool-member-real-entry-held");
    let repo: PathBuf = repository_of(root.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    let shadow: PathBuf = creation(root.as_path(), &template, "created");
    // `hooks` is one entry a creation links from the repository, so a real one here is a use's leftover.
    std::fs::remove_file(shadow.join("hooks").as_path()).expect("the real link");
    std::fs::create_dir(shadow.join("hooks").as_path()).expect("a real entry where a link belongs");
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        Some(String::from(
            "the shared entry hooks is not a link in the member"
        ))
    );
    remove(root.as_path());
}

/// What:
///  A real entry at a shared name the repository no longer holds is a refusal,
///  because only the link a creation made gives the view a creation gives.
/// Why:
///   A directory or a file of the member's own there is what a use of it left,
///  and the next commit would trust bytes this invocation's creation never made.
#[test]
fn a_real_entry_at_a_shared_name_is_a_refusal() {
    let root: PathBuf = fixture("shadow-pool-member-real-entry");
    let repo: PathBuf = repository_of(root.as_path());
    let template: ShadowTemplate = template_of(repo.as_path());
    let shadow: PathBuf = creation(root.as_path(), &template, "created");
    std::fs::create_dir(shadow.join("rr-cache").as_path())
        .expect("a real entry where a link belongs");
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        Some(String::from(
            "the shared entry rr-cache is not a link in the member"
        ))
    );
    remove(root.as_path());
}

/// What:
///  A shared entry the repository has lost since the fill refuses the member,
///  and the refusal names it.
/// Why:
///   The link a fill made points at a directory that is gone,
///  while a creation of this moment makes that directory and links it,
///  so the two trees are not the same view:
/// what writes into the directory a link names fails on one that resolves to nothing
///  (`git-lfs`'s clean filter writes its object into `<git-dir>/lfs`).
///  A member that is not the tree a creation makes is removed,
///  and the commit makes its own creation.
#[test]
fn a_shared_entry_the_repository_lost_is_a_refusal() {
    let root: PathBuf = fixture("shadow-pool-member-shared-entry-gone");
    let repo: PathBuf = repository_of(root.as_path());
    let common: PathBuf = repo.join(".git");
    std::fs::create_dir(common.join("lfs")).expect("git-lfs has run in this repository");
    let template: ShadowTemplate = template_of(repo.as_path());
    let shadow: PathBuf = creation(root.as_path(), &template, "created");
    assert_eq!(
        std::fs::read_link(shadow.join("lfs")).expect("the link a creation makes"),
        common.join("lfs"),
        "the creation links the repository's own lfs"
    );
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        None,
        "a member whose every link resolves is the tree a creation makes"
    );
    std::fs::remove_dir_all(common.join("lfs")).expect("another command removes lfs");
    assert_eq!(
        refusal(&template, shadow.as_path()).expect("checked"),
        Some(String::from(
            "the shared entry lfs points at an entry the repository no longer holds"
        )),
        "a link to nothing is not the tree a creation of this moment makes"
    );
    let fresh: PathBuf = creation(root.as_path(), &template, "created-after");
    assert_eq!(
        std::fs::read_link(fresh.join("lfs")).expect("the link a creation of this moment makes"),
        common.join("lfs"),
        "a creation makes the store the member's link could not reach"
    );
    assert!(
        std::fs::symlink_metadata(common.join("lfs").as_path()).is_ok_and(|metadata| {
            return metadata.is_dir();
        }),
        "and the store it links is there"
    );
    remove(root.as_path());
}
