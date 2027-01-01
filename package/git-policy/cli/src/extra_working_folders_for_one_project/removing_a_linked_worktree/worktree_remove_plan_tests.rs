//! Controls for the plan of `git worktree remove`:
//! the one accepted shape and every declined one.

use super::*;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::os_arguments;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};

/// What:
///  The accepted unforced forms name exactly one existing directory,
///  whatever force spellings Git counts as zero stands among the words.
/// Why:
///  Git reads `--no-force` and `--no-f` as a reset of the force count,
///  so the plan must serve them as the plain spelling is served,
///  and every question before the destroy then runs for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseRemovePlan(['worktree', 'remove', '--no-force', 'wt'])).toEqual(parseRemovePlan(['worktree', 'remove', 'wt']));
/// ```
#[test]
fn the_plan_names_one_directory_and_no_option() {
    let root: PathBuf = fixture("remove-plan");
    std::fs::create_dir(root.join("wt")).expect("directory");
    let canonical: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical");
    for values in [
        vec!["worktree", "remove", "wt"],
        vec!["worktree", "remove", "--", "wt"],
        vec!["worktree", "remove", "./wt/"],
        vec!["worktree", "remove", "--no-force", "wt"],
        vec!["worktree", "remove", "--no-force", "--", "wt"],
        vec!["worktree", "remove", "--no-f", "wt"],
        vec!["worktree", "remove", "--no", "wt"],
        vec!["worktree", "remove", "--force", "--no-force", "wt"],
        vec!["worktree", "remove", "--end-of-options", "wt"],
    ] {
        let plan = parse_remove_plan(
            os_arguments(values.as_slice()).as_slice(),
            0,
            root.as_path(),
            None,
        );
        assert_eq!(
            plan,
            Some(RemovePlan {
                target: canonical.clone(),
                operand: OsString::from(values[values.len() - 1]),
                force: false
            }),
            "{values:?}"
        );
    }
    for (values, operand) in [
        (vec!["worktree", "remove", "wt", "--no-force"], "wt"),
        (vec!["worktree", "remove", "wt", "-f", "--no-force"], "wt"),
    ] {
        let plan = parse_remove_plan(
            os_arguments(values.as_slice()).as_slice(),
            0,
            root.as_path(),
            None,
        );
        assert_eq!(
            plan,
            Some(RemovePlan {
                target: canonical.clone(),
                operand: OsString::from(operand),
                force: false
            }),
            "{values:?}"
        );
    }
    for values in [
        vec!["worktree", "remove"],
        vec!["worktree", "remove", "wt", "extra"],
        vec!["worktree", "remove", "absent"],
        vec!["worktree", "remove", "-q", "wt"],
        vec!["worktree", "remove", "-fq", "wt"],
        vec!["worktree", "remove", "--quiet", "wt"],
        vec!["worktree", "add", "wt"],
        vec!["worktree", "prune"],
    ] {
        assert_eq!(
            parse_remove_plan(
                os_arguments(values.as_slice()).as_slice(),
                0,
                root.as_path(),
                None
            ),
            None,
            "{values:?}"
        );
    }
    remove(root.as_path());
}

/// What:
///  A `--no-force` removal is planned as the plain spelling is.
/// Why:
///  The plan is what selects the route that asks every question before it destroys;
///  a reset of the force count must not send the command past those questions to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseRemovePlan(['worktree', 'remove', '--no-force', 'wt'])).toEqual(parseRemovePlan(['worktree', 'remove', 'wt']));
/// ```
#[test]
fn a_no_force_removal_is_planned_as_the_plain_one_is() {
    let root: PathBuf = fixture("remove-plan-no-force-same-as-plain");
    std::fs::create_dir(root.join("wt")).expect("directory");
    let plain = parse_remove_plan(
        os_arguments(&["worktree", "remove", "wt"]).as_slice(),
        0,
        root.as_path(),
        None,
    );
    let no_force = parse_remove_plan(
        os_arguments(&["worktree", "remove", "--no-force", "wt"]).as_slice(),
        0,
        root.as_path(),
        None,
    );
    assert!(plain.is_some(), "the plain removal is planned");
    assert_eq!(
        no_force, plain,
        "the --no-force spelling gets the plain plan and so every question it asks"
    );
    remove(root.as_path());
}

/// What:
///  A forced removal names the same directory and is a plan,
///  so the wrapper destroys the worktree's subvolume instead of leaving Git to unlink every entry of it.
/// Why:
///   Git deletes a dirty worktree only with one force (`remove_worktree`,
///  `if (!force) check_clean_worktree(...)`),
///  and the plan reads every force spelling Git counts as one,
///  so `--no-force --force` and a prefix of `force` reach the same route as `--force`.
///  A second force stays Git's own,
///  because Git is what removes a locked worktree with two.
/// How much a worktree of that shape holds was not measured here;
/// the page `doc/planning/cli-git-worktree-removal-cost-and-disk-time.md` is where it is measured.
#[test]
fn a_forced_removal_names_the_directory_and_the_force() {
    let root: PathBuf = fixture("remove-plan-forced");
    std::fs::create_dir(root.join("wt")).expect("directory");
    let canonical: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical");
    for values in [
        vec!["worktree", "remove", "-f", "wt"],
        vec!["worktree", "remove", "--force", "wt"],
        vec!["worktree", "remove", "--force", "--", "wt"],
        vec!["worktree", "remove", "-f", "--", "wt"],
        vec!["worktree", "remove", "--no-force", "--force", "wt"],
        vec!["worktree", "remove", "--forc", "wt"],
        vec!["worktree", "remove", "--f", "wt"],
    ] {
        let plan = parse_remove_plan(
            os_arguments(values.as_slice()).as_slice(),
            0,
            root.as_path(),
            None,
        );
        assert_eq!(
            plan,
            Some(RemovePlan {
                target: canonical.clone(),
                operand: OsString::from("wt"),
                force: true
            }),
            "{values:?}"
        );
    }
    // A second force is Git's: it is what removes a locked worktree, and the plan serves at most one force.
    for values in [
        vec!["worktree", "remove", "-f", "-f", "wt"],
        vec!["worktree", "remove", "-ff", "wt"],
        vec!["worktree", "remove", "--force", "--force", "wt"],
        vec![
            "worktree",
            "remove",
            "--no-force",
            "--force",
            "--force",
            "wt",
        ],
        vec!["worktree", "remove", "-fq", "wt"],
        vec!["worktree", "remove", "-f"],
    ] {
        assert_eq!(
            parse_remove_plan(
                os_arguments(values.as_slice()).as_slice(),
                0,
                root.as_path(),
                None
            ),
            None,
            "{values:?}"
        );
    }
    remove(root.as_path());
}

/// An empty operand names no directory:
/// joined to the start directory it would name the current one,
/// and Git answers that it is not a working tree.
#[test]
fn an_empty_operand_names_no_directory() {
    let root: PathBuf = fixture("remove-plan-empty");
    for values in [
        vec!["worktree", "remove", ""],
        vec!["worktree", "remove", "--", ""],
    ] {
        assert_eq!(
            parse_remove_plan(
                os_arguments(values.as_slice()).as_slice(),
                0,
                root.as_path(),
                None
            ),
            None,
            "{values:?}"
        );
    }
    // The current directory spelled out is a name, and Git removes it.
    let plan = parse_remove_plan(
        os_arguments(&["worktree", "remove", "."]).as_slice(),
        0,
        root.as_path(),
        None,
    );
    assert_eq!(
        plan.map(|found| {
            return found.target;
        }),
        Some(std::fs::canonicalize(root.as_path()).expect("canonical"))
    );
    remove(root.as_path());
}

/// A name that ends one registered worktree path at a directory boundary names that worktree,
/// because Git matches the last path components before it reads the name as a path.
/// The comparison is byte for byte,
/// as Git's own is unless `core.ignorecase` folds the case;
/// a name that differs only by case is therefore Git's own decision and is left to Git.
/// A name two registrations end in is Git's ambiguous case and is left to Git,
/// and so is a name no registration ends in.
#[test]
fn a_name_git_picks_by_its_last_component_names_the_registered_worktree() {
    let root: PathBuf = fixture("remove-plan-suffix");
    let repo: PathBuf = root.join("repo");
    let common: PathBuf = repo.join(".git");
    let topic: PathBuf = root.join("topic");
    std::fs::create_dir_all(common.join("worktrees/topic")).expect("registration");
    std::fs::create_dir_all(topic.as_path()).expect("worktree");
    std::fs::write(
        common.join("worktrees/topic/gitdir"),
        format!("{}/.git\n", topic.display()),
    )
    .expect("gitdir");
    let canonical: PathBuf = std::fs::canonicalize(topic.as_path()).expect("canonical");
    for (arguments, typed) in [
        (vec!["worktree", "remove", "topic"], "topic"),
        (vec!["worktree", "remove", "--", "topic"], "topic"),
    ] {
        let plan = parse_remove_plan(
            os_arguments(arguments.as_slice()).as_slice(),
            0,
            repo.as_path(),
            Some(common.as_path()),
        );
        assert_eq!(
            plan,
            Some(RemovePlan {
                target: canonical.clone(),
                operand: OsString::from(typed),
                force: false
            }),
            "{arguments:?}"
        );
    }
    assert_eq!(
        parse_remove_plan(
            os_arguments(&["worktree", "remove", "TOPIC"]).as_slice(),
            0,
            repo.as_path(),
            Some(common.as_path())
        ),
        None,
        "Git's byte comparison picks no worktree for a name that differs only by case, and no directory stands at it"
    );
    assert_eq!(
        parse_remove_plan(
            os_arguments(&["worktree", "remove", "absent"]).as_slice(),
            0,
            repo.as_path(),
            Some(common.as_path())
        ),
        None,
        "no registration ends in that name and no directory stands at it"
    );
    // The force the person typed reaches a name the registrations picked too, because the plan carries it whichever way it read
    // the directory.
    assert_eq!(
        parse_remove_plan(
            os_arguments(&["worktree", "remove", "-f", "topic"]).as_slice(),
            0,
            repo.as_path(),
            Some(common.as_path())
        ),
        Some(RemovePlan {
            target: canonical.clone(),
            operand: OsString::from("topic"),
            force: true
        }),
        "a forced removal of a worktree the registrations picked"
    );
    let other: PathBuf = root.join("other/topic");
    std::fs::create_dir_all(common.join("worktrees/other")).expect("second registration");
    std::fs::create_dir_all(other.as_path()).expect("second worktree");
    std::fs::write(
        common.join("worktrees/other/gitdir"),
        format!("{}/.git\n", other.display()),
    )
    .expect("gitdir");
    assert_eq!(
        parse_remove_plan(
            os_arguments(&["worktree", "remove", "topic"]).as_slice(),
            0,
            repo.as_path(),
            Some(common.as_path())
        ),
        None,
        "Git's suffix match is unique or nothing, and no directory here stands at the name"
    );
    remove(root.as_path());
}

/// What:
///  Every spelling of `git worktree remove` that names one worktree names it in the refusal's reading too,
///  whatever options stand before the operand.
/// Why:
///  The plan serves only the plain form,
///  and a slot a whole clone is bound to is refused for every spelling:
///  Git's own lock hint steers a person to `-f -f`,
///  and `SPEC.md` exempts none.
#[test]
fn every_spelling_that_names_one_worktree_names_it_for_the_refusal() {
    let root: PathBuf = fixture("removal-target-spellings");
    std::fs::create_dir(root.join("wt")).expect("directory");
    let canonical: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical");
    for values in [
        vec!["worktree", "remove", "wt"],
        vec!["worktree", "remove", "-f", "wt"],
        vec!["worktree", "remove", "-f", "-f", "wt"],
        vec!["worktree", "remove", "-ff", "wt"],
        vec!["worktree", "remove", "--force", "wt"],
        vec!["worktree", "remove", "--force", "--force", "wt"],
        vec!["worktree", "remove", "--force", "-f", "wt"],
        vec!["worktree", "remove", "--forc", "wt"],
        vec!["worktree", "remove", "-f", "-f", "--", "wt"],
    ] {
        assert_eq!(
            parse_removal_target(
                os_arguments(values.as_slice()).as_slice(),
                0,
                Some(root.as_path()),
                None
            ),
            Some(canonical.clone()),
            "{values:?}"
        );
    }
    // A command that names two worktrees, one that names none, one that names no directory, and every other subcommand are Git's
    // own answers, and the refusal reads none of them.
    for values in [
        vec!["worktree", "remove", "wt", "extra"],
        vec!["worktree", "remove"],
        vec!["worktree", "remove", "-f"],
        vec!["worktree", "remove", "absent"],
        vec!["worktree", "remove", ""],
        vec!["worktree", "add", "wt"],
        vec!["worktree", "move", "wt", "../elsewhere"],
        vec!["worktree", "prune"],
    ] {
        assert_eq!(
            parse_removal_target(
                os_arguments(values.as_slice()).as_slice(),
                0,
                Some(root.as_path()),
                None
            ),
            None,
            "{values:?}"
        );
    }
    remove(root.as_path());
}

/// What:
///  A name that ends one registered worktree path names that worktree for the refusal,
///  as it does for the plan.
/// Why:
///  Git matches the typed word against the registered paths before it reads it
///  as a path,
///  so the refusal must name the worktree Git would act on.
#[test]
fn a_registered_last_component_names_the_worktree_for_the_refusal() {
    let root: PathBuf = fixture("removal-target-registered");
    let repo: PathBuf = root.join("repo");
    let common: PathBuf = repo.join(".git");
    let topic: PathBuf = root.join("topic");
    std::fs::create_dir_all(common.join("worktrees/topic")).expect("registration");
    std::fs::create_dir_all(topic.as_path()).expect("worktree");
    std::fs::write(
        common.join("worktrees/topic/gitdir"),
        format!("{}/.git\n", topic.display()),
    )
    .expect("gitdir");
    let canonical: PathBuf = std::fs::canonicalize(topic.as_path()).expect("canonical");
    assert_eq!(
        parse_removal_target(
            os_arguments(&["worktree", "remove", "-f", "-f", "topic"]).as_slice(),
            0,
            Some(repo.as_path()),
            Some(common.as_path())
        ),
        Some(canonical),
        "the double force of a worktree the registrations picked"
    );
    remove(root.as_path());
}

/// What:
///  A registered worktree whose folder is gone is still the worktree `git worktree remove` names,
///  by its last component,
///  by its path,
///  and by a path that reaches it through `..`.
/// Why:
///  Git removes only a worktree its own list holds,
///  and that list holds the registration's path whether or not a folder stands there:
///  a slot whose folder a person moved aside or deleted keeps its registration
///  and its binding record,
///  and a reading that answered nothing for it would leave the whole command to Git,
///  whose removal deletes the registration while the clone and its record stand
///  (`SPEC.md`,
///  "Removal of a ZFS worktree clone").
///  A name no registration holds stays Git's own answer even when no folder stands under it,
///  so a mistyped name and a case variant reach no refusal.
#[test]
fn a_registered_worktree_whose_folder_is_gone_is_still_the_one_the_command_names() {
    let root: PathBuf = fixture("removal-target-gone");
    let repo: PathBuf = root.join("repo");
    let common: PathBuf = repo.join(".git");
    let topic: PathBuf = root.join("topic");
    std::fs::create_dir_all(common.join("worktrees/topic")).expect("registration");
    std::fs::create_dir_all(topic.as_path()).expect("worktree");
    std::fs::write(
        common.join("worktrees/topic/gitdir"),
        format!("{}/.git\n", topic.display()),
    )
    .expect("gitdir");
    // What: The path Git's list holds, resolved as the folder standing there resolved it.
    // Why:  A registration's path is bytes Git wrote, and the reading answers the same path either way.
    let canonical: PathBuf = std::fs::canonicalize(root.as_path())
        .expect("the fixture root resolves")
        .join("topic");
    std::fs::rename(topic.as_path(), root.join("moved-aside"))
        .expect("the slot's folder moves aside");
    // What: A link a person kept pointing at the slot, whose target is now gone.
    // Why:  Git follows the link and reads the registered path it names, so the removal through the link is the slot's.
    let link: PathBuf = root.join("link");
    std::os::unix::fs::symlink(topic.as_path(), link.as_path()).expect("a link to the slot");
    let absolute: String = topic.to_str().expect("a utf-8 fixture path").to_string();
    for values in [
        vec!["worktree", "remove", "topic"],
        vec!["worktree", "remove", "-f", "-f", "topic"],
        vec!["worktree", "remove", absolute.as_str()],
        vec!["worktree", "remove", "--", absolute.as_str()],
        // A path that reaches the registration without ending in it, which Git resolves and its suffix match does not.
        vec!["worktree", "remove", "../topic"],
        // The same through the link, whose target Git resolves although no folder stands there.
        vec!["worktree", "remove", "../link"],
    ] {
        assert_eq!(
            parse_removal_target(
                os_arguments(values.as_slice()).as_slice(),
                0,
                Some(repo.as_path()),
                Some(common.as_path())
            ),
            Some(canonical.clone()),
            "{values:?}"
        );
    }
    // What: A name and a path no registration holds are Git's own answers.
    // Why:  Nothing proves a managed clone stands behind them, and a refusal here would answer a command Git refuses itself.
    for values in [
        vec!["worktree", "remove", "absent"],
        vec!["worktree", "remove", "TOPIC"],
        vec!["worktree", "remove", "../absent"],
    ] {
        assert_eq!(
            parse_removal_target(
                os_arguments(values.as_slice()).as_slice(),
                0,
                Some(repo.as_path()),
                Some(common.as_path())
            ),
            None,
            "{values:?}"
        );
    }
    remove(root.as_path());
}

/// What:
///  Every spelling Git accepts counts the way Git counts it.
/// Why:
///  The measured gradation of Git 2.56.1 on this machine is:
///  `-f`,
///  `--force`,
///  `--forc` and `--f` pass a dirty worktree and leave a locked one refused,
///  while `-f -f`,
///  `-ff` and `--force --force` pass both,
///  and `--no-force` sets the count back to zero
///  (`builtin/worktree.c:1450` and `:1464` at Git `v2.56.1`,
///  and the transcript in this round's report).
///  The fixture is a table of the words and the count Git reads from them.
#[test]
fn every_spelling_of_git_s_force_counts_the_way_git_counts_it() {
    let cases: &[(&[&str], usize)] = &[
        (&[], 0),
        (&["one"], 0),
        (&["-f", "one"], 1),
        (&["--force", "one"], 1),
        (&["--forc", "one"], 1),
        (&["--f", "one"], 1),
        (&["one", "-f"], 1),
        (&["one", "-f", "-f"], 2),
        (&["-ff", "one"], 2),
        (&["--force", "--force", "one"], 2),
        (&["--no-force", "one"], 0),
        (&["--no-force", "--force", "one"], 1),
        (&["--force", "--no-force", "one"], 0),
        (&["--no-force", "--force", "--force", "one"], 2),
        (&["-f", "-f", "--no-f", "one"], 0),
        (&["-f", "--", "-f"], 1),
        // Git reads `--end-of-options` as the end of its options and passes nothing on
        // (`parse-options.c:1119` at Git `v2.56.1`), and `--no` and `--n` are the negated form of
        // any option whose name begins `no-` (`parse-options.c:568` to `:571`), so both spellings
        // reset the count and the two forces after them count two. Measured against Git 2.56.1:
        // it removed a locked worktree with each of the three wordings (the alpha.54 read's L2).
        (&["-f", "-f", "--end-of-options", "one"], 2),
        (&["--no", "-f", "-f", "one"], 2),
        (&["--n", "-f", "-f", "one"], 2),
        (&["-f", "-f", "--end-of-options"], 2),
    ];
    for &(words, wanted) in cases {
        assert_eq!(
            count_of_the_force(os_arguments(words).as_slice()),
            wanted,
            "{words:?}"
        );
    }
}

/// What:
///  A command carrying an option word Git does not accept for this command counts no force at all.
/// Why:
///  Git answers such a word with its usage and no removal at all,
///  and this wrapper answers the spelling before Git would,
///  so no word of a refused command may pass a refusal it would not have passed
///  (`parse-options.c:426` to `:440` at Git `v2.56.1`).
#[test]
fn a_command_carrying_an_option_git_refuses_counts_no_force() {
    for words in [
        vec!["-fq", "one"],
        vec!["-qf", "one"],
        vec!["-f", "-q"],
        vec!["-x", "one"],
    ] {
        assert_eq!(
            count_of_the_force(os_arguments(words.as_slice()).as_slice()),
            0,
            "{words:?}"
        );
    }
}

/// What:
///  A directory that stands at the operand's own spelling but is no worktree of this repository names no worktree,
///  even though the person typed a name that resolves to it.
/// Why:
///  Under `core.ignorecase` Git's suffix match picks a registered worktree whose path differs from
///  the typed name only by case (`fspathcmp` in Git's `dir.c`),
///  while the wrapper compares the bytes
///  (Git `v2.56.1`'s `find_worktree_by_suffix` in `worktree.c`).
///  A plan for the folder of the typed spelling would make the look after Git's removal act on a
///  directory Git never removed,
///  and that directory is somebody else's.
#[test]
fn a_directory_the_repository_does_not_register_names_no_worktree() {
    let root: PathBuf = fixture("remove-plan-unregistered-directory");
    let repo: PathBuf = root.join("repo");
    let common: PathBuf = repo.join(".git");
    let registered: PathBuf = root.join("hotfix");
    std::fs::create_dir_all(common.join("worktrees/topic")).expect("registration");
    std::fs::create_dir_all(registered.as_path()).expect("the registered worktree");
    std::fs::write(
        common.join("worktrees/topic/gitdir"),
        format!("{}/.git\n", registered.display()),
    )
    .expect("gitdir");
    // What: a folder of the typed name's own spelling, which no registration names.
    // Why:  it stands where the operand resolves, which is the start directory this plan is read with,
    //       and Git removes the registered worktree instead.
    let unrelated: PathBuf = repo.join("Hotfix");
    std::fs::create_dir_all(unrelated.as_path()).expect("a person's folder");
    assert_eq!(
        parse_remove_plan(
            os_arguments(&["worktree", "remove", "Hotfix"]).as_slice(),
            0,
            repo.as_path(),
            Some(common.as_path())
        ),
        None,
        "no registration ends in that spelling, and the folder standing there is no worktree"
    );
    remove(root.as_path());
}
