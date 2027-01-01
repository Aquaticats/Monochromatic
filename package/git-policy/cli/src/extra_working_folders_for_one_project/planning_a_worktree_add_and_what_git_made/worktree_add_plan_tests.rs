//! Controls for the `git worktree add` plan:
//! the accepted forms,
//! every refusal,
//! and a real Git 2.56.0 run of each accepted form that registers the destination the plan names.

use super::*;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_option_table::ADD_OPTIONS;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::os_arguments;
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::git_version_cache::parse_git_version;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root;
#[cfg(test)]
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::COPIED_GLOBAL_OPTION_TABLE_GIT_RELEASE;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::copy_start_directory;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_plan_copy_destination::parse_copy_destination;
use std::process::Output;

/// The arguments of an invocation as the plan reads them:
/// the global prefix,
/// `worktree`,
/// `add` and the rest.
fn plan_of(
    values: &[&str],
    subcommand_index: usize,
    start: &Path,
) -> Option<AddPlan> {
    return parse_add_plan(os_arguments(values).as_slice(), subcommand_index, start);
}

/// The forms of the table name the destination and the place directly after `add` for the insertion.
#[test]
fn an_accepted_form_names_its_destination_and_the_insertion_point() {
    let root: PathBuf = fixture("add-plan-accepted");
    let canonical: PathBuf = std::fs::canonicalize(root.as_path()).expect("canonical");
    for (values, index, operand, named) in [
        (vec!["worktree", "add", "topic"], 0, "topic", None),
        (
            vec!["worktree", "add", "-b", "feature", "topic"],
            0,
            "topic",
            None,
        ),
        (
            vec!["worktree", "add", "topic", "-b", "feature", "main"],
            0,
            "topic",
            Some("main"),
        ),
        (
            vec!["worktree", "add", "--detach", "--quiet", "topic", "main"],
            0,
            "topic",
            Some("main"),
        ),
        (
            vec![
                "worktree", "add", "-d", "-q", "--lock", "--reason", "why", "topic",
            ],
            0,
            "topic",
            None,
        ),
        (
            vec!["worktree", "add", "--reason=why", "--checkout", "topic"],
            0,
            "topic",
            None,
        ),
        (vec!["worktree", "add", "--", "-odd"], 0, "-odd", None),
        (
            vec!["--no-pager", "worktree", "add", "topic"],
            1,
            "topic",
            None,
        ),
    ] {
        let plan: AddPlan =
            plan_of(values.as_slice(), index, root.as_path()).unwrap_or_else(|| {
                panic!("{values:?} is accepted");
            });
        assert_eq!(plan.destination, canonical.join(operand), "{values:?}");
        assert_eq!(plan.insert_at, index + 2, "{values:?}");
        assert_eq!(
            os_arguments(values.as_slice())[plan.insert_at - 1],
            "add",
            "{values:?}"
        );
        let quiet: bool = values.contains(&"--quiet") || values.contains(&"-q");
        assert_eq!(plan.quiet, quiet, "{values:?}");
        // Git checks a branch out unless the add creates one with `-b` or detaches with `--detach`.
        let creates_or_detaches: bool =
            values.contains(&"-b") || values.contains(&"--detach") || values.contains(&"-d");
        assert_eq!(plan.checks_out_a_branch, !creates_or_detaches, "{values:?}");
        assert_eq!(
            plan.target.as_deref(),
            named.map(std::ffi::OsStr::new),
            "the commit-ish the add names, and only when it names one: {values:?}"
        );
    }
    remove(root.as_path());
}

/// Every form outside the table is a plain Git run:
/// unknown and bundled options,
/// the options that change the checkout,
/// a wrong operand count,
/// and a word other than `add`.
/// Every option `git worktree add -h` lists,
/// in each spelling,
/// with the way an add that carries it goes.
/// `true` is the clone way,
/// `false` is plain Git.
/// Each decision is what `builtin/worktree.c` of Git 2.56.1 does with the option:
/// the files come from the commit-ish unless `add_worktree` is told not to check out,
/// or there is no commit.
const EVERY_OPTION: &[(&str, &[&str], bool)] = &[
    // `--force` only lifts the refusals of `check_candidate_path` and `die_if_checked_out`.
    ("force", &["-f"], true),
    ("force", &["--force"], true),
    ("force", &["--no-force"], true),
    // `-b` and `-B` run `git branch` before `add_worktree`, which creates or moves a ref and no file.
    ("b", &["-b", "topic-branch"], true),
    ("b", &["-btopic-branch"], true),
    ("B", &["-B", "topic-branch"], true),
    ("B", &["-Btopic-branch"], true),
    // `--orphan` points `HEAD` at a branch with no commit (`make_worktree_orphan`): there is no tree to clone.
    ("orphan", &["--orphan"], false),
    ("orphan", &["--orph"], false),
    ("orphan", &["--no-orphan"], true),
    ("orphan", &["--orphan", "--no-orphan"], true),
    // `--detach` writes the commit itself into `HEAD` instead of a branch name.
    ("detach", &["-d"], true),
    ("detach", &["--detach"], true),
    ("detach", &["--det"], true),
    ("detach", &["--no-detach"], true),
    // `--no-checkout` skips `checkout_worktree`; Git keeps the last of the two words.
    ("checkout", &["--checkout"], true),
    ("checkout", &["--no-checkout"], false),
    ("checkout", &["--no-check"], false),
    ("checkout", &["--no-checkout", "--checkout"], true),
    ("checkout", &["--checkout", "--no-checkout"], false),
    // `--lock` and `--reason` only choose what stands in the registration's `locked` file and whether it stays.
    // The ladder's own run of Git writes it; the ZFS route declines these, because it takes a lock of its own
    // (`add_git_words.rs`), and hands the add to the ladder.
    ("lock", &["--lock"], true),
    ("lock", &["--no-lock"], true),
    ("reason", &["--lock", "--reason", "why"], true),
    ("reason", &["--lock", "--reason=why"], true),
    ("reason", &["--no-reason"], true),
    // `--quiet` silences the progress lines.
    ("quiet", &["-q"], true),
    ("quiet", &["--quiet"], true),
    ("quiet", &["--no-quiet"], true),
    ("quiet", &["-dq"], true),
    ("quiet", &["-fq"], true),
    // `--track` is handed to `git branch`: it says what the new branch follows.
    ("track", &["--track"], true),
    ("track", &["--no-track"], true),
    // `--guess-remote` picks which commit a new branch starts at; the rung brings the clone to that commit.
    ("guess-remote", &["--guess-remote"], true),
    ("guess-remote", &["--no-guess-remote"], true),
    // `--relative-paths` chooses how the two files that link the worktree to the repository are written.
    ("relative-paths", &["--relative-paths"], true),
    ("relative-paths", &["--no-relative-paths"], true),
];

#[test]
fn every_option_of_git_s_list_says_which_way_the_add_goes() {
    let root: PathBuf = fixture("add-plan-every-option");
    for option in ADD_OPTIONS {
        let name: String = match option.long {
            Some(long) => String::from(long),
            None => char::from(option.short.expect("an option has a name")).to_string(),
        };
        assert!(
            EVERY_OPTION.iter().any(|row| return row.0 == name),
            "Git's option {name} has no row that says which way it goes"
        );
    }
    for (name, written, cloned) in EVERY_OPTION {
        for at in [0, 1] {
            let mut values: Vec<&str> = vec!["worktree", "add"];
            if at == 0 {
                values.extend_from_slice(written);
                values.push("topic");
            } else {
                values.push("topic");
                values.extend_from_slice(written);
            }
            let plan: Option<AddPlan> = plan_of(values.as_slice(), 0, root.as_path());
            assert_eq!(plan.is_some(), *cloned, "{name}: {values:?}");
        }
    }
    remove(root.as_path());
}

#[test]
fn what_the_words_say_reaches_the_plan() {
    let root: PathBuf = fixture("add-plan-facts");
    for (values, quiet, checks_out_a_branch) in [
        (vec!["-q", "--no-quiet"], false, true),
        (vec!["--no-quiet", "-q"], true, true),
        (vec!["-d", "--no-detach"], false, true),
        (vec!["--det"], false, false),
        (vec!["-B", "other"], false, false),
    ] {
        let mut words: Vec<&str> = vec!["worktree", "add"];
        words.extend_from_slice(values.as_slice());
        words.push("topic");
        let plan: AddPlan = plan_of(words.as_slice(), 0, root.as_path()).expect("cloned");
        assert_eq!(plan.quiet, quiet, "{values:?}");
        assert_eq!(plan.checks_out_a_branch, checks_out_a_branch, "{values:?}");
    }
    remove(root.as_path());
}

#[test]
fn a_form_git_refuses_or_a_rung_cannot_place_is_declined() {
    let root: PathBuf = fixture("add-plan-declined");
    for values in [
        vec!["worktree", "add"],
        vec!["worktree", "add", "a", "b", "c"],
        vec!["worktree", "add", "--nonsense", "topic"],
        vec!["worktree", "add", "--n", "topic"],
        vec!["worktree", "add", "--track=direct", "topic"],
        vec!["worktree", "add", "-b"],
        vec!["worktree", "add", "topic", "-b"],
        vec!["worktree", "add", "-b", "feature"],
        vec!["worktree", "add", "-h"],
        vec!["worktree", "add", "topic", "--help"],
        vec!["worktree", "move", "topic", "other"],
        vec!["worktree", "ad", "topic"],
        vec!["worktree", "--force", "add", "topic"],
        vec!["worktree", "add", "."],
        vec!["worktree", "add", ".."],
        vec!["worktree", "add", "missing-parent/topic"],
        vec!["add", "topic"],
    ] {
        assert_eq!(
            plan_of(values.as_slice(), 0, root.as_path()),
            None,
            "{values:?}"
        );
    }
    remove(root.as_path());
}

#[test]
fn a_plain_add_s_first_line_names_the_cause() {
    let root: PathBuf = fixture("add-plan-why");
    let here: PathBuf = root.join("topic");
    let away: PathBuf = root.join("missing-parent").join("topic");
    for (values, destination, cause) in [
        (
            vec!["worktree", "add", "--no-checkout", "topic"],
            &here,
            "`--no-checkout` asks",
        ),
        (
            vec!["worktree", "add", "--orphan", "topic"],
            &here,
            "`--orphan` starts",
        ),
        (
            vec!["worktree", "add", "topic"],
            &away,
            "does not exist yet",
        ),
        (
            vec!["-c", "a=b", "worktree", "add", "topic"],
            &here,
            "a global option",
        ),
        (vec!["wa", "topic"], &here, "not one the wrapper clones"),
    ] {
        let why: String = why_a_plain_add_by_its_words(
            os_arguments(values.as_slice()).as_slice(),
            Some(destination.as_path()),
        );
        assert!(why.contains(cause), "{values:?}: {why}");
    }
    remove(root.as_path());
}

#[test]
fn the_global_prefix_decides_the_start_directory() {
    let root: PathBuf = fixture("add-plan-prefix");
    std::fs::create_dir(root.join("inner")).expect("inner");
    let canonical: PathBuf = std::fs::canonicalize(root.as_path()).expect("canonical");
    let moved: PathBuf = start_directory(
        os_arguments(&["-C", "inner", "--no-pager"]).as_slice(),
        root.as_path(),
    )
    .expect("moved");
    let plan: AddPlan = parse_add_plan(
        os_arguments(&["worktree", "add", "topic"]).as_slice(),
        0,
        moved.as_path(),
    )
    .expect("plan");
    assert_eq!(plan.destination, canonical.join("inner").join("topic"));
    let chained: PathBuf = start_directory(
        os_arguments(&["-C", "inner", "-C", "."]).as_slice(),
        root.as_path(),
    )
    .expect("chained");
    assert_eq!(chained, root.join("inner").join("."));
    for prefix in [
        vec!["-c", "core.autocrlf=true"],
        vec!["--git-dir", "x"],
        vec!["--work-tree", "x"],
        vec!["--config-env", "a=B"],
        vec!["-C", "inner/../inner"],
        vec!["-C"],
        vec!["--bare"],
    ] {
        assert_eq!(
            start_directory(os_arguments(prefix.as_slice()).as_slice(), root.as_path()),
            None,
            "{prefix:?}"
        );
    }
    assert_eq!(start_directory(&[], root.as_path()), Some(root.clone()));
    remove(root.as_path());
}

/// The destination of a symbolic link parent is the link's target,
/// as Git records it.
#[test]
fn a_symbolic_link_parent_is_resolved_like_git_does() {
    let root: PathBuf = fixture("add-plan-link");
    std::fs::create_dir(root.join("real")).expect("real");
    std::os::unix::fs::symlink(root.join("real"), root.join("link")).expect("link");
    let plan = plan_of(&["worktree", "add", "link/topic"], 0, root.as_path()).expect("plan");
    assert_eq!(
        plan.destination,
        std::fs::canonicalize(root.join("real"))
            .expect("canonical")
            .join("topic")
    );
    remove(root.as_path());
}

/// Positive control of the table against real Git 2.56.0:
/// each accepted form creates a worktree at the planned destination,
/// and `worktree list` records the path the plan computed.
#[test]
fn real_git_registers_the_planned_destination_for_each_accepted_form() {
    let root: PathBuf = fixture("add-plan-real-git");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::create_dir(root.join("space dir")).expect("directory");
    std::os::unix::fs::symlink(root.join("space dir"), root.join("via-link")).expect("link");
    for (position, values) in [
        vec!["worktree", "add", "../one"],
        vec!["worktree", "add", "-b", "feature", "../two", "main"],
        vec!["worktree", "add", "--detach", "--quiet", "../three", "main"],
        vec!["worktree", "add", "../four", "-b", "other"],
        vec![
            "worktree",
            "add",
            "--lock",
            "--reason",
            "plan",
            "../five",
            "-b",
            "locked-one",
        ],
        vec!["worktree", "add", "--", "../six"],
        vec!["worktree", "add", "../via-link/seven", "-b", "seventh"],
    ]
    .into_iter()
    .enumerate()
    {
        let plan: AddPlan = plan_of(values.as_slice(), 0, repo.as_path()).unwrap_or_else(|| {
            panic!("{values:?} is accepted");
        });
        let before: String = String::from_utf8_lossy(
            &git(repo.as_path(), &["worktree", "list", "--porcelain"]).stdout,
        )
        .into_owned();
        assert!(
            !before.contains(plan.destination.to_string_lossy().as_ref()),
            "{position}: {values:?}"
        );
        git(repo.as_path(), values.as_slice());
        let listing: Output = git(repo.as_path(), &["worktree", "list", "--porcelain"]);
        let text: String = String::from_utf8_lossy(&listing.stdout).into_owned();
        assert!(
            text.contains(format!("worktree {}\n", plan.destination.display()).as_str()),
            "{values:?}: {text}"
        );
    }
    remove(root.as_path());
}

/// A destination that already is a symbolic link is declined,
/// because Git records the path the link resolves to while the snapshot rung would swap the link itself;
/// a name that does not exist yet is served.
#[test]
fn a_destination_that_is_a_link_is_declined() {
    let root: PathBuf = fixture("add-plan-final-link");
    std::fs::create_dir(root.join("real")).expect("real");
    std::os::unix::fs::symlink(root.join("real"), root.join("link")).expect("link");
    assert_eq!(
        plan_of(&["worktree", "add", "link"], 0, root.as_path()),
        None
    );
    assert_eq!(
        plan_of(&["worktree", "add", "link/"], 0, root.as_path()),
        None,
        "a trailing slash names the same link"
    );
    assert!(
        plan_of(&["worktree", "add", "fresh"], 0, root.as_path()).is_some(),
        "positive control"
    );
    assert!(
        plan_of(&["worktree", "add", "real"], 0, root.as_path()).is_some(),
        "a real directory is Git's to accept"
    );
    remove(root.as_path());
}

/// The destination of a copy is read from every documented form of `git worktree add`,
/// with its options anywhere before or
/// after the operands,
/// bundled,
/// attached or in the next token.
#[test]
fn the_copy_destination_is_read_from_every_documented_form() {
    let root: PathBuf = fixture("copy-destination-forms");
    let canonical: PathBuf = std::fs::canonicalize(root.as_path()).expect("canonical");
    for (values, index) in [
        (vec!["worktree", "add", "topic"], 0),
        (vec!["worktree", "add", "-f", "topic"], 0),
        (
            vec![
                "worktree",
                "add",
                "--force",
                "--no-checkout",
                "topic",
                "main",
            ],
            0,
        ),
        (vec!["worktree", "add", "-B", "feature", "topic"], 0),
        (vec!["worktree", "add", "-bfeature", "topic"], 0),
        (vec!["worktree", "add", "-fb", "feature", "topic"], 0),
        (vec!["worktree", "add", "-dq", "topic"], 0),
        (
            vec!["worktree", "add", "--orphan", "-b", "feature", "topic"],
            0,
        ),
        (
            vec![
                "worktree",
                "add",
                "--track",
                "--guess-remote",
                "--relative-paths",
                "topic",
            ],
            0,
        ),
        (
            vec![
                "worktree",
                "add",
                "--no-track",
                "--no-guess-remote",
                "topic",
            ],
            0,
        ),
        (vec!["worktree", "add", "--det", "topic"], 0),
        (
            vec!["worktree", "add", "--lock", "--reas", "why", "topic"],
            0,
        ),
        (vec!["worktree", "add", "--lock", "--reas=why", "topic"], 0),
        (vec!["worktree", "add", "--no-che", "--qu", "topic"], 0),
        (vec!["worktree", "add", "--end-of-options", "-odd"], 0),
        (
            vec!["--git-dir=/g", "--work-tree=/w", "worktree", "add", "topic"],
            2,
        ),
        (
            vec![
                "--git-dir",
                "/g",
                "--work-tree",
                "/w",
                "--namespace",
                "n",
                "worktree",
                "add",
                "topic",
            ],
            6,
        ),
        (
            vec!["--bare", "--attr-source=HEAD", "worktree", "add", "topic"],
            2,
        ),
        (
            vec!["worktree", "add", "--lock", "--reason=why", "topic"],
            0,
        ),
        (
            vec![
                "worktree",
                "add",
                "--no-lock",
                "--no-reason",
                "--quiet",
                "--no-quiet",
                "topic",
            ],
            0,
        ),
        (vec!["worktree", "add", "topic", "--detach", "main"], 0),
        (vec!["worktree", "add", "--", "-odd"], 0),
        (vec!["-c", "core.x=y", "worktree", "add", "topic"], 2),
        (
            vec![
                "--no-optional-locks",
                "--config-env",
                "a.b=C",
                "worktree",
                "add",
                "topic",
            ],
            3,
        ),
    ] {
        let found: PathBuf = parse_copy_destination(
            os_arguments(values.as_slice()).as_slice(),
            index,
            canonical.as_path(),
        )
        .unwrap_or_else(|| {
            panic!("{values:?} names a destination");
        });
        let operand: &str = if values.contains(&"-odd") {
            "-odd"
        } else {
            "topic"
        };
        assert_eq!(found, canonical.join(operand), "{values:?}");
    }
    remove(root.as_path());
}

/// A form Git rejects,
/// or the reading does not know,
/// leaves the destination unknown:
/// an ambiguous or unknown option,
/// a value on a flag,
/// a missing value,
/// a wrong operand count,
/// another word,
/// and an option between `worktree` and `add`.
#[test]
fn a_copy_destination_that_is_not_read_stays_unknown() {
    let root: PathBuf = fixture("copy-destination-unknown");
    for (values, index) in [
        (vec!["worktree", "add", "--detac", "--", "-x", "y", "z"], 0),
        (vec!["worktree", "add", "--re", "topic"], 0),
        (vec!["worktree", "add", "--n", "topic"], 0),
        (vec!["worktree", "add", "--no-", "topic"], 0),
        (vec!["worktree", "add", "--no-no-checkout", "topic"], 0),
        (vec!["worktree", "add", "--detach=yes", "topic"], 0),
        (vec!["worktree", "add", "--track=direct", "topic"], 0),
        (vec!["worktree", "add", "--no-reason=x", "topic"], 0),
        (vec!["worktree", "add", "--reason"], 0),
        (vec!["worktree", "add", "-d=x", "topic"], 0),
        (vec!["worktree", "add", "-h"], 0),
        (vec!["worktree", "add", "--help", "topic"], 0),
        (vec!["worktree", "add", "-b"], 0),
        (vec!["worktree", "add", "topic", "-b"], 0),
        (vec!["worktree", "add", "-bx"], 0),
        (vec!["worktree", "add", "-x", "topic"], 0),
        (vec!["worktree", "add"], 0),
        (vec!["worktree", "add", "a", "b", "c"], 0),
        (vec!["worktree", "move", "a", "b"], 0),
        (vec!["worktree", "--verbose", "add", "topic"], 0),
        (vec!["status", "add", "topic"], 0),
    ] {
        assert_eq!(
            parse_copy_destination(
                os_arguments(values.as_slice()).as_slice(),
                index,
                root.as_path()
            ),
            None,
            "{values:?}"
        );
    }
    remove(root.as_path());
}

/// The directory a destination is read against moves with `-C` and with nothing else;
/// `--git-dir` and `--work-tree` leave it
/// where it is,
/// as Git does,
/// and an option the reading does not know leaves it unknown.
#[test]
fn only_dash_c_capital_moves_the_start_of_a_copy_destination() {
    let start: &Path = Path::new("/work");
    assert_eq!(
        copy_start_directory(
            os_arguments(&["-C", "sub", "-C", "deeper"]).as_slice(),
            start
        ),
        Some(PathBuf::from("/work/sub/deeper"))
    );
    assert_eq!(
        copy_start_directory(
            os_arguments(&["-c", "a.b=c", "--no-pager", "-P"]).as_slice(),
            start
        ),
        Some(PathBuf::from("/work"))
    );
    assert_eq!(
        copy_start_directory(os_arguments(&["--config-env=a.b=C"]).as_slice(), start),
        Some(PathBuf::from("/work"))
    );
    assert_eq!(
        copy_start_directory(
            os_arguments(&[
                "--git-dir=/g",
                "--work-tree",
                "/w",
                "--bare",
                "--exec-path=/x"
            ])
            .as_slice(),
            start
        ),
        Some(PathBuf::from("/work"))
    );
    assert_eq!(
        copy_start_directory(os_arguments(&["-C", ""]).as_slice(), start),
        Some(PathBuf::from("/work"))
    );
    for refused in [
        vec!["--unknown"],
        vec!["--git-dir"],
        vec!["-C"],
        vec!["-c"],
        vec!["--exec-path"],
    ] {
        assert_eq!(
            copy_start_directory(os_arguments(refused.as_slice()).as_slice(), start),
            None,
            "{refused:?}"
        );
    }
}

/// Real Git 2.56.0 registers the destination the copy reading names for each form,
/// so the reading and Git agree.
#[test]
fn real_git_registers_the_destination_the_copy_reading_names() {
    let root: PathBuf = fixture("copy-destination-real");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let canonical: PathBuf = std::fs::canonicalize(root.as_path()).expect("canonical");
    for (index, values) in [
        vec!["worktree", "add", "-fb", "one", "../one"],
        vec!["worktree", "add", "-bfeature", "../two"],
        vec!["worktree", "add", "--orphan", "-b", "three", "../three"],
        vec![
            "worktree",
            "add",
            "--detach",
            "--no-checkout",
            "../four",
            "main",
        ],
    ]
    .into_iter()
    .enumerate()
    {
        let start: PathBuf = std::fs::canonicalize(repo.as_path()).expect("canonical repo");
        let named: PathBuf = parse_copy_destination(
            os_arguments(values.as_slice()).as_slice(),
            0,
            start.as_path(),
        )
        .unwrap_or_else(|| {
            panic!("{values:?}");
        });
        git(repo.as_path(), values.as_slice());
        assert!(
            named.join(".git").exists(),
            "{index}: Git made {}",
            named.display()
        );
        assert_eq!(named.parent(), Some(canonical.as_path()));
    }
    remove(root.as_path());
}

/// A value on a flag or on a negated option,
/// and a missing value,
/// are errors in Git and leave the operands unread.
#[test]
fn values_are_taken_as_gits_parser_takes_them() {
    let region = |values: &[&str]| -> Option<usize> {
        return copy_add_operands(os_arguments(values).as_slice()).map(|operands| {
            return operands.len();
        });
    };
    assert_eq!(
        region(&["--reason", "why", "topic"]),
        Some(1),
        "a value in the next token"
    );
    assert_eq!(
        region(&["--no-reason", "topic"]),
        Some(1),
        "a negated option takes none"
    );
    assert_eq!(region(&["--no-reason=x", "topic"]), None);
    assert_eq!(
        region(&["--quiet=1", "topic"]),
        None,
        "a flag takes no value"
    );
    assert_eq!(region(&["-qf", "topic"]), Some(1));
    assert_eq!(
        region(&["-fbname", "topic"]),
        Some(1),
        "the rest of a token is the value"
    );
    assert_eq!(
        region(&["-fb", "name", "topic"]),
        Some(1),
        "the next token is the value"
    );
    assert_eq!(region(&["-fb"]), None);
    assert_eq!(
        region(&["topic", "--detach", "main"]),
        Some(2),
        "options may follow operands"
    );
    assert_eq!(
        region(&["--", "--detach", "x"]),
        Some(2),
        "after -- everything is an operand"
    );
}

/// A destination whose parent directories do not exist yet is the real path of the nearest existing ancestor and the rest as
/// written;
/// a link,
/// a `..` below the missing part and a bare `.` are declined.
#[test]
fn a_destination_below_missing_directories_is_read_without_them() {
    let root: PathBuf = fixture("copy-destination-missing");
    let canonical: PathBuf = std::fs::canonicalize(root.as_path()).expect("canonical");
    let link: PathBuf = root.join("link");
    std::os::unix::fs::symlink(canonical.join("real"), link.as_path()).expect("link");
    std::fs::create_dir(canonical.join("real")).expect("real");
    let read = |operand: &str| -> Option<PathBuf> {
        return creating_destination(root.as_path(), OsStr::new(operand));
    };
    assert_eq!(
        read(".claude/worktrees/topic"),
        Some(canonical.join(".claude/worktrees/topic"))
    );
    assert_eq!(
        read("real/inner/topic"),
        Some(canonical.join("real/inner/topic"))
    );
    assert_eq!(
        read("link/inner/topic"),
        Some(canonical.join("real/inner/topic")),
        "a link in the existing part resolves"
    );
    assert_eq!(
        read("link"),
        None,
        "a destination that is a link is declined"
    );
    assert_eq!(read("missing/../topic"), None);
    assert_eq!(
        read("missing/./topic"),
        Some(canonical.join("missing/topic"))
    );
    assert_eq!(read("."), None);
    assert_eq!(read("a/.."), None);
    remove(root.as_path());
}

/// What:
///  The Git installed here,
///  against the release whose global option table this reading holds.
/// Why:
///   A newer Git may accept a global option the copy does not list,
///  and the reading then cannot tell where that option's value ends,
///  so a relative destination after it is left unread and a bound slot's removal is forwarded to Git.
///  An older Git and the table's own release pass,
///  and a newer one names the constant to move once the tables are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [major, minor] = parseGitVersion(runGit(['--version']).stdout);
/// if ([major, minor] > COPIED_GLOBAL_OPTION_TABLE_GIT_RELEASE) throw new Error('the table is behind this Git');
/// ```
#[test]
fn the_installed_git_is_no_newer_than_the_copied_global_option_table() {
    // What: the `--version` answer of the Git installed here, started with the fixture isolation the other
    //  controls use, and `Output` is the finished child's status and its two streams.
    // Why: the release a person's command reaches is the one the copy is judged against.
    let answer: Output = git(fixture_root().as_path(), &["--version"]);
    // What: `parse_git_version` reads the three numbers from the line Git printed, and `expect` ends this test
    //  with its message when the line names none.
    // Why: the comparison needs the numbers, and a Git that cannot name its release is its own failure.
    let (major, minor, patch) =
        parse_git_version(answer.stdout.as_slice()).expect("the installed Git names its release");
    // What: the release this reading's tables were copied from, taken once so the assertion and its message
    //  agree.
    // Why: the failure message has to name the constant a person moves.
    let copied: (u64, u64) = COPIED_GLOBAL_OPTION_TABLE_GIT_RELEASE;
    // What: `(major, minor) <= copied` compares the two tuples lexicographically, the major number first.
    // Why: a major or minor newer than the table's is the case that can carry a global option the copy lacks.
    assert!(
        (major, minor) <= copied,
        "the Git installed here is {major}.{minor}.{patch}, newer than \
         COPIED_GLOBAL_OPTION_TABLE_GIT_RELEASE = {}.{}: compare the global option tables in \
         `worktree_add_arguments.rs` with that Git's `handle_options` in `git.c`, and update them, before the \
         constant moves",
        copied.0,
        copied.1,
    );
}
