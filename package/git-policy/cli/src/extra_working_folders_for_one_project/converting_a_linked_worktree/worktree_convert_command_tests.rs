//! The command over several worktrees:
//! `--all`,
//! a dry run that lists reasons,
//! exit statuses and the lines printed.

use super::*;
use crate::converting_the_main_checkout::subvolume_test_support_fixtures::{
    backdate,
    checkout_moved_behind_a_link,
    checkout_with_worktree,
};
use crate::converting_the_main_checkout::subvolume_test_support_plain_platform::PlainPlatform;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_arguments::RISK_NOTICE;
use crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_run_awaiting::FAILED_EXIT_CODE;
use crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_run_awaiting::REFUSED_EXIT_CODE;
use std::path::PathBuf;

/// A checkout with two quiet linked worktrees,
/// `wt` and `second`,
/// both inside it.
fn two_worktrees(name: &str) -> (PathBuf, PathBuf) {
    let (parent, root) = checkout_with_worktree(name);
    git(
        root.as_path(),
        &["worktree", "add", "--quiet", "--detach", "second"],
    );
    let exclude: PathBuf = root.join(".git/info/exclude");
    let mut text: String = std::fs::read_to_string(&exclude).unwrap_or_default();
    text.push_str("/second/\n");
    std::fs::write(&exclude, text).expect("exclude");
    for worktree in ["wt", "second"] {
        backdate(root.join(worktree).as_path());
        git(
            root.join(worktree).as_path(),
            &["update-index", "--refresh"],
        );
    }
    return (parent, root);
}

/// Run the command and return its status and lines.
fn run(
    platform: &Arc<dyn Platform + Send + Sync>,
    arguments: &ConvertArguments,
    cwd: &Path,
) -> (i32, Vec<String>) {
    let mut lines: Vec<String> = Vec::new();
    let code: i32 = execute(
        Arc::clone(platform),
        arguments,
        cwd,
        Arc::new(Interrupt::never()),
        &mut |text: &str| {
            lines.push(String::from(text));
        },
    );
    return (code, lines);
}

/// `--all --dry-run` lists every worktree with what it would do or why it is skipped,
/// and changes nothing;
/// the real run
///  then converts both,
/// and a second run reports them as subvolumes.
#[test]
fn all_worktrees_are_listed_then_converted() {
    let (parent, root) = two_worktrees("convert-command-all");
    let platform: Arc<dyn Platform + Send + Sync> = Arc::new(PlainPlatform::new());
    let dry: ConvertArguments = ConvertArguments {
        dry_run: true,
        all: true,
        ..ConvertArguments::default()
    };
    std::fs::write(root.join(".git/worktrees/second/locked"), b"").expect("lock the second");
    let (code, lines) = run(&platform, &dry, root.as_path());
    assert_eq!(code, 0, "{lines:#?}");
    assert!(
        lines.iter().any(|line: &String| {
            return line.trim() == "would convert";
        }),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|line: &String| {
            return line.contains("skipped:") && line.contains("locked");
        }),
        "{lines:#?}"
    );
    // The summary counts what the run listed it would convert, so it never says "0 converted" beside "would convert".
    let would: usize = lines
        .iter()
        .filter(|line: &&String| {
            return line.trim() == "would convert";
        })
        .count();
    let summary: &str = lines.last().expect("a summary line").as_str();
    assert!(
        summary.contains(format!("{would} would convert or complete").as_str()),
        "{would} line(s) said 'would convert': {lines:#?}"
    );
    assert!(
        !platform
            .is_subvolume_root(root.join("wt").as_path())
            .expect("examined"),
        "a dry run converts nothing"
    );
    std::fs::remove_file(root.join(".git/worktrees/second/locked")).expect("unlock");
    let real: ConvertArguments = ConvertArguments {
        all: true,
        ..ConvertArguments::default()
    };
    let (real_code, real_lines) = run(&platform, &real, root.as_path());
    assert_eq!(real_code, 0, "{real_lines:#?}");
    assert!(
        platform
            .is_subvolume_root(root.join("wt").as_path())
            .expect("examined")
    );
    assert!(
        platform
            .is_subvolume_root(root.join("second").as_path())
            .expect("examined")
    );
    let (again_code, again_lines) = run(&platform, &real, root.as_path());
    assert_eq!(again_code, 0);
    assert_eq!(
        again_lines
            .iter()
            .filter(|line: &&String| {
                return line.contains("already a subvolume");
            })
            .count(),
        2,
        "{again_lines:#?}"
    );
    remove(parent.as_path());
}

/// A worktree that is a subvolume already costs nothing and the summary counts it as skipped,
/// because the line beside its name already says it was skipped;
/// a named one still ends with status 0,
/// because nothing stood in the way.
#[test]
fn a_worktree_that_is_a_subvolume_already_is_counted_as_skipped() {
    let (parent, root) = two_worktrees("convert-command-already");
    let platform: Arc<dyn Platform + Send + Sync> = Arc::new(PlainPlatform::new());
    let real: ConvertArguments = ConvertArguments {
        all: true,
        ..ConvertArguments::default()
    };
    let (code, lines) = run(&platform, &real, root.as_path());
    assert_eq!(code, 0, "{lines:#?}");
    let (again_code, again_lines) = run(&platform, &real, root.as_path());
    assert_eq!(again_code, 0, "{again_lines:#?}");
    let already: usize = again_lines
        .iter()
        .filter(|line: &&String| {
            return line.contains("already a subvolume");
        })
        .count();
    assert_eq!(already, 2, "{again_lines:#?}");
    let summary: &str = again_lines.last().expect("a summary line").as_str();
    assert!(
        summary.contains(format!("{already} skipped").as_str()),
        "{already} line(s) said 'already a subvolume, skipped': {again_lines:#?}"
    );
    assert!(
        summary.contains("0 converted or completed"),
        "nothing was converted: {again_lines:#?}"
    );
    // A dry run over the same pair counts them the same way.
    let dry: ConvertArguments = ConvertArguments {
        dry_run: true,
        all: true,
        ..ConvertArguments::default()
    };
    let (dry_code, dry_lines) = run(&platform, &dry, root.as_path());
    assert_eq!(dry_code, 0, "{dry_lines:#?}");
    let dry_summary: &str = dry_lines.last().expect("a summary line").as_str();
    assert!(
        dry_summary.contains(format!("{already} skipped").as_str()),
        "a dry run: {dry_lines:#?}"
    );
    // A named worktree that is a subvolume already is no refusal: status 0, and the summary says it too.
    let named: ConvertArguments = ConvertArguments {
        paths: vec![std::ffi::OsString::from("wt")],
        ..ConvertArguments::default()
    };
    let (named_code, named_lines) = run(&platform, &named, root.as_path());
    assert_eq!(named_code, 0, "nothing stood in the way: {named_lines:#?}");
    assert!(
        named_lines.last().is_some_and(|line: &String| {
            return line.contains("1 skipped");
        }),
        "{named_lines:#?}"
    );
    remove(parent.as_path());
}

/// A run that undoes unfinished conversions counts them in the summary;
/// an undone conversion is not a skip,
/// because the run did what it was asked to.
#[test]
fn the_undone_conversions_are_counted_in_the_summary() {
    let (parent, root) = two_worktrees("convert-command-undone");
    let platform: Arc<dyn Platform + Send + Sync> = Arc::new(PlainPlatform::new());
    for name in ["wt", "second"] {
        let named: ConvertArguments = ConvertArguments {
            paths: vec![std::ffi::OsString::from(name)],
            ..ConvertArguments::default()
        };
        let code: i32 = execute(
            Arc::clone(&platform),
            &named,
            root.as_path(),
            Arc::new(Interrupt::at("verified", 0)),
            &mut |_text: &str| {},
        );
        assert_eq!(
            code, FAILED_EXIT_CODE,
            "{name} was killed after its copy was verified, so its journal stays"
        );
    }
    let abandon: ConvertArguments = ConvertArguments {
        abandon: true,
        all: true,
        ..ConvertArguments::default()
    };
    let (code, lines) = run(&platform, &abandon, root.as_path());
    assert_eq!(code, 0, "{lines:#?}");
    let undone: usize = lines
        .iter()
        .filter(|line: &&String| {
            return line.trim() == "the unfinished conversion was undone";
        })
        .count();
    assert_eq!(undone, 2, "{lines:#?}");
    let summary: &str = lines.last().expect("a summary line").as_str();
    assert!(
        summary.contains(format!("{undone} undone").as_str()),
        "{undone} line(s) said 'undone': {lines:#?}"
    );
    assert!(
        summary.contains("0 skipped"),
        "an undone conversion is not a skip: {lines:#?}"
    );
    remove(parent.as_path());
}

/// A named worktree that is refused ends the command with status 1 and a reason;
/// a path that is no worktree is refused too.
#[test]
fn a_refused_named_worktree_is_status_one_and_a_failure_is_status_two() {
    let (parent, root) = two_worktrees("convert-command-named");
    let platform: Arc<dyn Platform + Send + Sync> = Arc::new(PlainPlatform::new());
    std::fs::write(
        root.join(".git/worktrees/wt/index.lock"),
        whole_index_bytes(),
    )
    .expect("lock");
    let named: ConvertArguments = ConvertArguments {
        paths: vec![std::ffi::OsString::from("wt")],
        ..ConvertArguments::default()
    };
    let (code, lines) = run(&platform, &named, root.as_path());
    assert_eq!(code, REFUSED_EXIT_CODE, "{lines:#?}");
    assert!(
        lines.iter().any(|line: &String| {
            return line.contains("index.lock");
        }),
        "{lines:#?}"
    );
    let missing: ConvertArguments = ConvertArguments {
        paths: vec![std::ffi::OsString::from("nowhere")],
        ..ConvertArguments::default()
    };
    let (missing_code, missing_lines) = run(&platform, &missing, root.as_path());
    assert_eq!(missing_code, REFUSED_EXIT_CODE, "{missing_lines:#?}");
    std::fs::remove_file(root.join(".git/worktrees/wt/index.lock")).expect("unlock");
    let killed: i32 = execute(
        Arc::clone(&platform),
        &named,
        root.as_path(),
        Arc::new(Interrupt::at("created", 0)),
        &mut |_text: &str| {},
    );
    assert_eq!(killed, FAILED_EXIT_CODE);
    let (finished_code, finished_lines) = run(&platform, &named, root.as_path());
    assert_eq!(finished_code, 0, "{finished_lines:#?}");
    remove(parent.as_path());
}

/// Help is status 0 on standard output.
#[test]
fn help_is_printed() {
    let finished: Finished = convert_action(
        &ConvertArguments {
            help: true,
            ..ConvertArguments::default()
        },
        Path::new("."),
        &[],
        None,
    );
    assert!(
        finished.code == 0
            && finished
                .standard_output
                .windows(b"--abandon".len())
                .any(|window| return window == b"--abandon")
    );
}

/// A real run says the risk once,
/// before it touches the first worktree;
/// a dry run,
/// an abandon and an empty list say nothing.
#[test]
fn the_risk_is_said_once_before_anything_is_converted() {
    let (parent, root) = two_worktrees("convert-command-risk");
    let platform: Arc<dyn Platform + Send + Sync> = Arc::new(PlainPlatform::new());
    let real: ConvertArguments = ConvertArguments {
        all: true,
        ..ConvertArguments::default()
    };
    let (code, lines) = run(&platform, &real, root.as_path());
    assert_eq!(code, 0, "{lines:#?}");
    assert_eq!(
        lines
            .iter()
            .filter(|line: &&String| {
                return line.as_str() == RISK_NOTICE;
            })
            .count(),
        1,
        "said once: {lines:#?}"
    );
    assert_eq!(
        lines.first().map(String::as_str),
        Some(RISK_NOTICE),
        "before the first worktree is named"
    );
    let dry: ConvertArguments = ConvertArguments {
        dry_run: true,
        all: true,
        ..ConvertArguments::default()
    };
    let (_dry_code, dry_lines) = run(&platform, &dry, root.as_path());
    assert!(
        !dry_lines.iter().any(|line: &String| {
            return line.as_str() == RISK_NOTICE;
        }),
        "a dry run removes nothing"
    );
    remove(parent.as_path());
}

/// An attribute source chosen on the command line reaches the conversion:
/// it refuses to decide by content.
#[test]
fn a_command_line_attribute_source_stops_the_content_shortcut() {
    let (parent, root) = two_worktrees("convert-command-source");
    let platform: Arc<dyn Platform + Send + Sync> = Arc::new(PlainPlatform::new());
    // A stale stat that only content can vouch for.
    let readme: PathBuf = root.join("wt/README.md");
    let bytes: Vec<u8> = std::fs::read(&readme).expect("read");
    std::fs::write(&readme, bytes).expect("rewrite");
    let named: ConvertArguments = ConvertArguments {
        dry_run: true,
        paths: vec![std::ffi::OsString::from("wt")],
        command_line_attributes: true,
        ..ConvertArguments::default()
    };
    let (_code, lines) = run(&platform, &named, root.as_path());
    assert!(
        lines.iter().any(|line: &String| {
            return line.contains("--attr-source") && line.contains("cannot be ruled out");
        }),
        "{lines:#?}"
    );
    let without: ConvertArguments = ConvertArguments {
        command_line_attributes: false,
        ..named
    };
    let (_plain_code, plain_lines) = run(&platform, &without, root.as_path());
    assert!(
        plain_lines.iter().any(|line: &String| {
            return line.trim() == "would convert";
        }),
        "{plain_lines:#?}"
    );
    remove(parent.as_path());
}

/// `--all` refuses when the registrations cannot be read,
/// instead of looking at none of them and saying nothing.
#[test]
fn all_refuses_when_the_registrations_cannot_be_listed() {
    // SAFETY: `geteuid` takes no arguments and cannot fail.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let (parent, root) = two_worktrees("convert-command-unlistable");
    let platform: Arc<dyn Platform + Send + Sync> = Arc::new(PlainPlatform::new());
    let registrations: PathBuf = root.join(".git/worktrees");
    // A directory that can be searched but not listed.
    std::fs::set_permissions(
        &registrations,
        std::os::unix::fs::PermissionsExt::from_mode(0o311),
    )
    .expect("search without listing");
    let dry: ConvertArguments = ConvertArguments {
        dry_run: true,
        all: true,
        ..ConvertArguments::default()
    };
    let (code, lines) = run(&platform, &dry, root.as_path());
    std::fs::set_permissions(
        &registrations,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("restore");
    assert_eq!(code, REFUSED_EXIT_CODE, "{lines:#?}");
    assert!(
        lines.iter().any(|line: &String| {
            return line.contains("cannot be listed") && line.contains("cannot be known");
        }),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|line: &String| {
            return line.as_str() == "Nothing was changed.";
        }),
        "{lines:#?}"
    );
    remove(parent.as_path());
}

/// `--all` covers a worktree whose registration spells the repository's old name through a link,
/// and says how many registrations it left out and why.
#[test]
fn all_covers_a_link_spelled_registration_and_says_what_it_leaves_out() {
    let (parent, root, worktree) = checkout_moved_behind_a_link("convert-command-link");
    let platform: Arc<dyn Platform + Send + Sync> = Arc::new(PlainPlatform::new());
    git(
        root.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../outside"],
    );
    git(
        root.as_path(),
        &["worktree", "add", "--quiet", "--detach", "gone"],
    );
    std::fs::remove_dir_all(root.join("gone")).expect("the directory Git would prune");
    let dry: ConvertArguments = ConvertArguments {
        dry_run: true,
        all: true,
        ..ConvertArguments::default()
    };
    let (code, lines) = run(&platform, &dry, root.as_path());
    assert_eq!(code, 0, "{lines:#?}");
    let start: usize = lines
        .iter()
        .position(|line: &String| {
            return line == &worktree.display().to_string();
        })
        .unwrap_or_else(|| panic!("the link-spelled worktree is covered: {lines:#?}"));
    assert!(
        lines.get(start + 1).is_some_and(|line: &String| {
            return line.trim() == "would convert";
        }),
        "the link-spelled worktree is covered: {lines:#?}"
    );
    assert!(
        lines.iter().any(|line: &String| {
            return line.contains("left out")
                && line.contains("outside")
                && line.contains("outside the main checkout");
        }),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|line: &String| {
            return line.contains("left out") && line.contains("gone") && line.contains("is gone");
        }),
        "{lines:#?}"
    );
    assert!(
        lines.last().is_some_and(|line: &String| {
            return line.contains("2 registered worktree(s) left out");
        }),
        "{lines:#?}"
    );
    let real: ConvertArguments = ConvertArguments {
        all: true,
        ..ConvertArguments::default()
    };
    let (real_code, real_lines) = run(&platform, &real, root.as_path());
    assert_eq!(real_code, 0, "{real_lines:#?}");
    assert!(
        platform
            .is_subvolume_root(worktree.as_path())
            .expect("examined"),
        "{real_lines:#?}"
    );
    assert!(
        real_lines.last().is_some_and(|line: &String| {
            return line.contains("1 converted or completed")
                && line.contains("2 registered worktree(s) left out");
        }),
        "{real_lines:#?}"
    );
    remove(parent.as_path());
}

fn whole_index_bytes() -> Vec<u8> {
    let mut bytes: Vec<u8> = b"DIRC\0\0\0\x02\0\0\0\0".to_vec();
    let checksum: [u8; 20] =
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1(
            bytes.as_slice(),
        );
    bytes.extend_from_slice(&checksum);
    return bytes;
}
