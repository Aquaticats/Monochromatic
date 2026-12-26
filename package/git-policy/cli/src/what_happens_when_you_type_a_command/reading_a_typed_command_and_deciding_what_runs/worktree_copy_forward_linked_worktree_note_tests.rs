use super::{
        Invocation,
        linked_worktree_command_when_main_served,
        linked_worktree_note_when_main_served,
    };
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
    use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
    use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_test_support::{
        fixture,
        git,
        git_status,
    };
    use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::{
        AddRequest,
        read_add_request,
    };
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
    use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
    use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
    use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    use std::path::{
        Path,
        PathBuf,
    };

const FIXED_COMMIT: &str = "0000000000000000000000000000000000000000";

fn invocation_for(
    main: &Path,
    linked: &Path,
    destination: &Path,
    quiet: bool,
) -> Invocation {
    let common_dir: PathBuf = main.join(".git");
    return Invocation {
            identity: WorktreeIdentity::LinkedWorktree {
                common_dir: common_dir.clone(),
                git_dir: common_dir.join("worktrees/here"),
                worktree_root: linked.to_path_buf(),
            },
            effective_cwd: linked.to_path_buf(),
            creates: true,
            destination: Some(destination.to_path_buf()),
            opted_out: false,
            short_circuit: false,
            context: GitContext {
                real_git: PathBuf::from("/bin/false"),
                overlay: Vec::new(),
                global_prefix: Vec::new(),
                common_dir: Some(common_dir),
                step_record: CurrentStepRecord::nothing(),
            },
            add_plan: Some(AddPlan {
                destination: destination.to_path_buf(),
                insert_at: 4,
                quiet,
                target: Some(OsString::from("HEAD")),
                checks_out_a_branch: true,
            }),
            quiet,
            #[cfg(target_os = "linux")]
            repair: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch::default(),
        };
}

fn arguments_for(
    linked: &Path,
    destination_word: &str,
) -> Vec<OsString> {
    return vec![
        OsString::from("-C"),
        linked.as_os_str().to_os_string(),
        OsString::from("worktree"),
        OsString::from("add"),
        OsString::from("-b"),
        OsString::from("topic"),
        OsString::from(destination_word),
        OsString::from(FIXED_COMMIT),
    ];
}

#[test]
fn a_relative_destination_becomes_the_real_destination_in_the_suggested_command() {
    let main: PathBuf = PathBuf::from("/virtual/main checkout");
    let linked: PathBuf = main.join(".claude/worktrees/here");
    let destination: PathBuf = main.join(".claude/worktrees/next");
    let invocation: Invocation = invocation_for(&main, &linked, &destination, false);
    let arguments: Vec<OsString> = arguments_for(&linked, "../../.claude/worktrees/next");
    let rendered: Option<String> =
        linked_worktree_note_when_main_served(&invocation, &arguments, true);
    let line: String = rendered.expect("a served add writes the linked-worktree note");
    let expected: String = format!(
        "git -C {} worktree add -b topic -- {} {FIXED_COMMIT}",
        shell_quote(main.as_os_str().as_encoded_bytes()),
        shell_quote(destination.as_os_str().as_encoded_bytes()),
    );
    assert!(line.contains(expected.as_str()), "{line}");
    assert!(
        !line.contains("../../.claude/worktrees/next"),
        "a relative destination would name another place from the main checkout: {line}"
    );
    assert!(
        line.contains("copies the ignored files of"),
        "the note names the copy: {line}"
    );
}

#[test]
fn a_path_with_a_space_is_quoted_in_the_note_and_its_command() {
    let main: PathBuf = PathBuf::from("/virtual/main checkout");
    let linked: PathBuf = main.join(".claude/worktrees/with space");
    let destination: PathBuf = main.join(".claude/worktrees/next topic");
    let invocation: Invocation = invocation_for(&main, &linked, &destination, false);
    let arguments: Vec<OsString> = arguments_for(&linked, "../next topic");
    let line: String = linked_worktree_note_when_main_served(&invocation, &arguments, true)
        .expect("a served add writes the linked-worktree note");
    assert!(line.contains("'/virtual/main checkout'"), "{line}");
    assert!(
        line.contains("'/virtual/main checkout/.claude/worktrees/next topic'"),
        "{line}"
    );
    assert!(
        line.contains("'/virtual/main checkout/.claude/worktrees/with space'"),
        "{line}"
    );
}

fn repository(label: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(label);
    let main: PathBuf = root.join("main");
    std::fs::create_dir_all(main.as_path()).expect("main folder");
    git(
        main.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(main.join("one.txt"), "one").expect("first file");
    git(main.as_path(), &["add", "one.txt"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message", "one", "--", "one.txt"],
    );
    let first: String = String::from_utf8_lossy(
        git(main.as_path(), &["rev-parse", "HEAD"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_string();
    git(main.as_path(), &["branch", "side-two", first.as_str()]);
    std::fs::write(main.join("two.txt"), "two").expect("second file");
    git(main.as_path(), &["add", "two.txt"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message", "two", "--", "two.txt"],
    );
    let linked: PathBuf = main.join(".claude/worktrees/here");
    let linked_text: String = linked.to_str().expect("path text").to_string();
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "linked-branch",
            linked_text.as_str(),
            "HEAD",
        ],
    );
    std::fs::write(main.join("three.txt"), "three").expect("third file");
    git(main.as_path(), &["add", "three.txt"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message", "three", "--", "three.txt"],
    );
    let destination: PathBuf = main.join(".claude/worktrees/next");
    return (root, main, linked, destination);
}

fn form_invocation(
    main: &Path,
    linked: &Path,
    destination: &Path,
) -> Invocation {
    let common_dir: PathBuf = main.join(".git");
    return Invocation {
            identity: WorktreeIdentity::LinkedWorktree {
                common_dir: common_dir.clone(),
                git_dir: common_dir.join("worktrees/here"),
                worktree_root: linked.to_path_buf(),
            },
            effective_cwd: linked.to_path_buf(),
            creates: true,
            destination: Some(destination.to_path_buf()),
            opted_out: false,
            short_circuit: false,
            context: GitContext {
                real_git: PathBuf::from(REAL_GIT),
                overlay: Vec::new(),
                global_prefix: Vec::new(),
                common_dir: Some(common_dir),
                step_record: CurrentStepRecord::nothing(),
            },
            add_plan: Some(AddPlan {
                destination: destination.to_path_buf(),
                insert_at: 4,
                quiet: false,
                target: None,
                checks_out_a_branch: true,
            }),
            quiet: false,
            #[cfg(target_os = "linux")]
            repair: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch::default(),
        };
}

fn head_state(repository: &Path) -> (String, String) {
    // An orphan branch has no commit,
    // so Git may refuse this question.
    let commit: String = String::from_utf8_lossy(
        git_status(repository, &["rev-parse", "HEAD"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_string();
    let symbolic = git_status(repository, &["symbolic-ref", "--short", "--quiet", "HEAD"]);
    let named: String = if symbolic.status.success() {
        String::from_utf8_lossy(symbolic.stdout.as_slice())
            .trim()
            .to_string()
    } else {
        String::from("detached")
    };
    return (commit, named);
}

#[test]
fn the_suggested_command_makes_the_same_worktree_for_each_form() {
    let mut failures: Vec<String> = Vec::new();
    for (label, words, keep_branch) in [
        ("with-branch", vec!["-b", "topic", "DEST"], false),
        ("plain", vec!["DEST"], false),
        ("head", vec!["DEST", "HEAD"], false),
        ("parent", vec!["DEST", "HEAD~1"], false),
        ("at", vec!["DEST", "@"], false),
        ("branch", vec!["DEST", "side-two"], true),
        ("detach", vec!["--detach", "DEST"], false),
        ("options-after", vec!["DEST", "-b", "topic"], false),
        ("end-of-options", vec!["-b", "topic", "--", "DEST"], false),
        ("branch-of-that-name", vec!["DEST"], true),
        ("orphan", vec!["--orphan", "DEST"], true),
    ] {
        let (root, main, linked, destination) = repository(label);
        let mut invocation: Invocation = form_invocation(&main, &linked, &destination);
        let destination_text: String = destination.to_str().expect("path text").to_string();
        // Git names a branch after the folder,
        // so the second folder has the same last name.
        let second: PathBuf = main.join(".claude/worktrees/again/next");
        if label == "branch-of-that-name" {
            git(main.as_path(), &["branch", "next", "side-two"]);
        }
        let second_text: String = second.to_str().expect("path text").to_string();
        let mut typed_tail: Vec<OsString> = Vec::new();
        for word in &words {
            if *word == "DEST" {
                typed_tail.push(OsString::from(destination_text.as_str()));
            } else {
                typed_tail.push(OsString::from(*word));
            }
        }
        let mut arguments: Vec<OsString> = vec![
            OsString::from("-C"),
            linked.as_os_str().to_os_string(),
            OsString::from("worktree"),
            OsString::from("add"),
        ];
        arguments.extend(typed_tail.iter().cloned());
        let parsed = match read_add_request(typed_tail.as_slice()) {
            Some(AddRequest::Create(parsed)) => parsed,
            _ => panic!("fixture add is a creation"),
        };
        invocation.add_plan = Some(AddPlan {
            destination: destination.clone(),
            insert_at: 4,
            quiet: false,
            target: parsed.operands.get(1).map(|word| return (*word).clone()),
            checks_out_a_branch: parsed.new_branch.is_none() && !parsed.detach,
        });
        let mut typed_args: Vec<&str> = vec!["worktree", "add"];
        for word in &words {
            if *word == "DEST" {
                typed_args.push(destination_text.as_str());
            } else {
                typed_args.push(*word);
            }
        }
        // The note is written before Git runs,
        // so a branch the typed add makes does not exist yet.
        let note: String = linked_worktree_note_when_main_served(&invocation, &arguments, true)
            .expect("the note is written");
        let command: Vec<Vec<u8>> =
            linked_worktree_command_when_main_served(&invocation, &arguments, true)
                .expect("the note is not silent")
                .expect("the note can write a command");
        let typed = git_status(linked.as_path(), typed_args.as_slice());
        if !typed.status.success() {
            failures.push(format!(
                "typed add works for {label}: {}",
                String::from_utf8_lossy(typed.stderr.as_slice())
            ));
            remove(root.as_path());
            continue;
        }
        let typed_state = head_state(destination.as_path());
        let typed_branch: String = typed_state.1.clone();
        let mut command_words: Vec<OsString> =
            command.into_iter().map(OsString::from_vec).collect();
        let command_destination: usize = match read_add_request(command_words.as_slice()) {
            Some(AddRequest::Create(suggested_words_parsed)) => {
                suggested_words_parsed.operand_positions[0]
            }
            _ => panic!("the suggested command is a creation"),
        };
        command_words[command_destination] = OsString::from(second_text.as_str());
        git(
            main.as_path(),
            &["worktree", "remove", "--force", destination_text.as_str()],
        );
        if !keep_branch && typed_branch != "detached" {
            git(main.as_path(), &["branch", "-D", typed_branch.as_str()]);
        }
        let suggested_words: Vec<String> = std::iter::once(String::from("worktree"))
            .chain(std::iter::once(String::from("add")))
            .chain(
                command_words
                    .iter()
                    .map(|word| return word.to_string_lossy().into_owned()),
            )
            .collect();
        let suggested_args: Vec<&str> = suggested_words.iter().map(String::as_str).collect();
        let suggested = git_status(main.as_path(), suggested_args.as_slice());
        if !suggested.status.success() {
            failures.push(format!(
                "suggested command works for {label}: {note}: {}",
                String::from_utf8_lossy(suggested.stderr.as_slice())
            ));
        } else {
            let suggested_state = head_state(second.as_path());
            if suggested_state != typed_state {
                failures.push(format!(
                    "the suggested command makes the same commit and branch for {label}: expected {typed_state:?}, got {suggested_state:?}: {note}"
                ));
            }
        }
        git(
            main.as_path(),
            &["worktree", "remove", "--force", second_text.as_str()],
        );
        remove(root.as_path());
    }
    assert!(
        failures.is_empty(),
        "the suggested commands differ from the typed adds:\n{}",
        failures.join("\n")
    );
}

#[test]
fn a_local_target_that_cannot_be_resolved_leaves_the_command_away() {
    let main: PathBuf = PathBuf::from("/virtual/main checkout");
    let linked: PathBuf = main.join(".claude/worktrees/here");
    let destination: PathBuf = main.join(".claude/worktrees/next");
    let invocation: Invocation = invocation_for(&main, &linked, &destination, false);
    let arguments: Vec<OsString> = vec![
        OsString::from("-C"),
        linked.as_os_str().to_os_string(),
        OsString::from("worktree"),
        OsString::from("add"),
        destination.as_os_str().to_os_string(),
        OsString::from("HEAD"),
    ];
    let line: String = linked_worktree_note_when_main_served(&invocation, &arguments, true)
        .expect("the sentence is still written");
    assert!(line.ends_with("build folders."), "{line}");
    assert!(!line.contains("`git "), "{line}");
}

#[test]
fn the_note_is_silent_without_a_zfs_route() {
    let main: PathBuf = PathBuf::from("/virtual/main checkout");
    let linked: PathBuf = main.join(".claude/worktrees/here");
    let destination: PathBuf = main.join(".claude/worktrees/next");
    let arguments: Vec<OsString> = arguments_for(&linked, "../../.claude/worktrees/next");
    let invocation: Invocation = invocation_for(&main, &linked, &destination, false);
    assert_eq!(
        linked_worktree_note_when_main_served(&invocation, &arguments, false),
        None,
        "no ZFS route on this computer"
    );
}

#[test]
fn the_note_is_silent_for_a_destination_elsewhere() {
    let main: PathBuf = PathBuf::from("/virtual/main checkout");
    let linked: PathBuf = main.join(".claude/worktrees/here");
    let elsewhere: PathBuf = main.join("elsewhere/next");
    let arguments: Vec<OsString> = arguments_for(&linked, "../../elsewhere/next");
    let invocation: Invocation = invocation_for(&main, &linked, &elsewhere, false);
    assert_eq!(
        linked_worktree_note_when_main_served(&invocation, &arguments, true),
        None,
        "a destination elsewhere"
    );
}

#[test]
fn the_note_is_silent_for_a_quiet_add() {
    let main: PathBuf = PathBuf::from("/virtual/main checkout");
    let linked: PathBuf = main.join(".claude/worktrees/here");
    let destination: PathBuf = main.join(".claude/worktrees/next");
    let arguments: Vec<OsString> = arguments_for(&linked, "../../.claude/worktrees/next");
    let invocation: Invocation = invocation_for(&main, &linked, &destination, true);
    assert_eq!(
        linked_worktree_note_when_main_served(&invocation, &arguments, true),
        None,
        "a quiet add"
    );
}
