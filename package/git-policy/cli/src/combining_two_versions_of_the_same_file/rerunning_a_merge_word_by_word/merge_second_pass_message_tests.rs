//! Controls for the block the word-level pass's lines make in a merge commit's message,
//! for the message that carries it,
//! and for the write of it into the message Git prepared.
//! One control commits through real Git for every adversarial path shape,
//! because the question is what a commit's message holds once Git has cleaned it,
//! which no assertion over a string alone answers.

use super::*;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_conflicts::{
    Conflict,
    Stage,
};
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_words::without_conflicts_hint;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_report::INPUTS_HINT;
use crate::combining_two_versions_of_the_same_file::merging_text_by_line_and_by_word::word_merge::{
    LineSpan,
    MergedPart,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use std::path::{
    Path,
    PathBuf,
};

/// One merged file named `path`,
/// with one part that became `text`,
/// and three stages named `one`,
/// `two` and `three`.
fn merged(
    path: &[u8],
    text: &[u8],
) -> Merged {
    return Merged {
        path: path.to_vec(),
        mode: 0o100_644,
        bytes: Vec::new(),
        parts: vec![MergedPart {
            base: LineSpan {
                first: 1,
                count: 0,
            },
            ours: LineSpan {
                first: 1,
                count: 1,
            },
            theirs: LineSpan {
                first: 1,
                count: 1,
            },
            merged: text.to_vec(),
        }],
        stages: Conflict {
            path: path.to_vec(),
            base: Some(Stage {
                mode: 0o100_644,
                oid: String::from("one"),
            }),
            ours: Some(Stage {
                mode: 0o100_644,
                oid: String::from("two"),
            }),
            theirs: Some(Stage {
                mode: 0o100_644,
                oid: String::from("three"),
            }),
        },
    };
}

/// A path shape the brief names and what Git writes for it,
/// copied from `git ls-tree -r --name-only` of the installed Git 2.56.1 on this host
/// (measured 2026-11-30,
/// `core.quotePath` on).
const QUOTED: &[(&[u8], &str)] = &[
    (b"plain.txt", "plain.txt"),
    (b"#hash-first.txt", "#hash-first.txt"),
    (b"dir\nnewline.txt", "\"dir\\nnewline.txt\""),
    (b"tab\there.txt", "\"tab\\there.txt\""),
    (b"colon: here.txt", "colon: here.txt"),
    (b"quote\"here.txt", "\"quote\\\"here.txt\""),
    (b"back\\slash.txt", "\"back\\\\slash.txt\""),
    (b"-leading-dash.txt", "-leading-dash.txt"),
    (b"trailing space ", "trailing space "),
    (b"not-utf8-\x1b.txt", "\"not-utf8-\\033.txt\""),
    (b"high-\xff.txt", "\"high-\\377.txt\""),
    (
        b"------------------------ >8 ------------------------",
        "------------------------ >8 ------------------------",
    ),
    (
        b"# ------------------------ >8 ------------------------",
        "# ------------------------ >8 ------------------------",
    ),
];

/// The block opens with the blank line that separates it from the message,
/// lists one line per part,
/// names the three inputs,
/// ends with the sentence about the blobs,
/// and is written after the message with one line feed after it.
#[test]
fn the_block_lists_every_part_and_follows_the_message_with_one_blank_line() {
    let block: String =
        part_lines_block(&[merged(b"dir/a.md", b"replacement\n")]).expect("a block");
    assert!(block.starts_with('\n'), "{block:?}");
    let lines: Vec<&str> = block.trim_start_matches('\n').split('\n').collect();
    assert_eq!(lines.len(), 2, "{block:?}");
    assert!(
        lines[0].starts_with(
            "word-level merge: dir/a.md: part 1 of 1: base no line (before line 1), ours line 1"
        ) && lines[0].ends_with("from base blob one, ours blob two, theirs blob three"),
        "{}",
        lines[0]
    );
    assert_eq!(lines[1], INPUTS_HINT, "{block:?}");
    assert!(
        !block.ends_with('\n'),
        "the caller decides the message's last line feed"
    );
    let written: Vec<u8> = message_with_the_block(b"Merge branch 'topic'\n", block.as_str());
    assert_eq!(
        String::from_utf8(written).expect("text"),
        format!("Merge branch 'topic'\n{block}\n")
    );
}

/// Every byte of a message the person gave is kept,
/// whether it ended in a line feed or not,
/// and a merge the pass did not touch makes no block at all.
#[test]
fn a_message_the_person_gave_keeps_every_byte_of_its_own() {
    let block: String = part_lines_block(&[merged(b"a.md", b"x")]).expect("a block");
    let ended: Vec<u8> = message_with_the_block(b"mine\n\nbody\n", block.as_str());
    assert!(
        ended.starts_with(b"mine\n\nbody\n\nword-level merge: a.md: part 1 of 1: "),
        "{}",
        String::from_utf8_lossy(ended.as_slice())
    );
    let unterminated: Vec<u8> = message_with_the_block(b"mine", block.as_str());
    assert!(
        unterminated.starts_with(b"mine\n\nword-level merge: a.md: part 1 of 1: "),
        "{}",
        String::from_utf8_lossy(unterminated.as_slice())
    );
    assert_eq!(
        part_lines_block(&[]),
        None,
        "a merge the pass did not touch makes no block"
    );
}

/// Each of the path shapes the brief names enters the block as the one line Git's own quoting writes,
/// with nothing a message's cleanup takes for commentary,
/// a scissors line or a second line.
#[test]
fn the_path_enters_the_message_the_way_git_writes_a_path() {
    for (path, written) in QUOTED {
        let block: String = part_lines_block(&[merged(path, b"x")]).expect("a block");
        let line: &str = block
            .trim_start_matches('\n')
            .split('\n')
            .next()
            .expect("a first line");
        assert!(
            line.starts_with(format!("word-level merge: {written}: part 1 of 1: ").as_str()),
            "{path:?}: {line}"
        );
        assert!(
            line.is_ascii() && !line.chars().any(|character| return character.is_control()),
            "{path:?}: the line is one printable line: {line:?}"
        );
    }
}

/// One conflicting merge of `path`,
/// left for the pass to settle.
fn a_merge_of_one_path(
    root: &Path,
    path: &[u8],
) -> PathBuf {
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository folder");
    let file: PathBuf = repo.join(os_from_path_bytes(path));
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(file.as_path(), b"one\ntwo\nthree\n").expect("the base text");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    git(repo.as_path(), &["switch", "--quiet", "--create", "topic"]);
    std::fs::write(file.as_path(), b"one\ntwo\nfour\nthree\n").expect("their text");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=theirs"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(file.as_path(), b"one\nTWO\nthree\n").expect("our text");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=ours"],
    );
    // A conflicted merge ends with a status of its own, so its output is read and its status is not required.
    let stopped: std::process::Output = git_output(repo.as_path(), &["merge", "topic"]);
    assert!(!stopped.status.success(), "the merge stops on the conflict");
    std::fs::write(file.as_path(), b"one\nTWO\nfour\nthree\n").expect("the resolution");
    git(repo.as_path(), &["add", "--all"]);
    return repo;
}

/// What a `git commit` that concludes a merge reads:
/// the message Git prepared,
/// the block after it,
/// and the hint cut,
/// with the block's line printed whole by `git show`.
/// One repository is made for each path shape,
/// because the path is the merged file's own name.
#[test]
fn a_commit_of_a_merge_carries_the_line_of_every_path_shape_whole() {
    for (path, _written) in QUOTED {
        // A name that is not UTF-8 is covered by the block control alone: this host's home is on ZFS, whose names must
        //  be UTF-8, and a write of `high-\377.txt` answers EILSEQ (measured 2026-11-30 with this control).
        if !path.is_ascii() {
            continue;
        }
        let root: PathBuf = fixture("word-merge-message-in-a-commit");
        let repo: PathBuf = a_merge_of_one_path(root.as_path(), path);
        let block: String = part_lines_block(&[merged(path, b"x")]).expect("a block of one file");
        // The order the finish writes in: Git's conflict hint goes first, and the block after it.
        let git_dir: PathBuf = repo.join(".git");
        let prepared: Vec<u8> =
            std::fs::read(git_dir.join("MERGE_MSG")).expect("the message Git prepared");
        std::fs::write(
            git_dir.join("MERGE_MSG"),
            without_conflicts_hint(prepared.as_slice()),
        )
        .expect("the hint is cut");
        add_the_block_to_the_message(git_dir.as_path(), block.as_str())
            .expect("the message is written");
        // The words the finish's own commit carries, so Git cleans the message exactly as it does there.
        git(
            repo.as_path(),
            &["commit", "--quiet", "--no-edit", "--cleanup=whitespace"],
        );
        let message: String = git_text(repo.as_path(), &["log", "-1", "--format=%B"]);
        let shown: String = git_text(repo.as_path(), &["show", "--format=%B", "HEAD"]);
        let line: &str = block
            .trim_start_matches('\n')
            .split('\n')
            .next()
            .expect("a first line");
        // The one line of the block, whole: a name a raw line feed would cut leaves this line short of the part it
        //  numbers, so the line that must stand in the message carries the whole of what the pass decided.
        assert!(
            line.starts_with("word-level merge: ")
                && line.contains(": part 1 of 1: ")
                && line.ends_with("theirs blob three"),
            "{path:?}: the block's line is one whole line: {line:?}"
        );
        assert!(
            message.lines().any(|held| return held == line),
            "{path:?}: the commit's message holds the line whole: {message:?}"
        );
        assert!(
            shown.lines().any(|held| return held == line),
            "{path:?}: git show prints the line whole: {shown:?}"
        );
        // Git writes its own conflict hint with the path raw, so a path holding a line feed cuts that hint's line
        //  in two and the finish's reader of the hint finds no shape it knows (`without_conflicts_hint`); the block is
        //  still one whole line, which is what this control is about.
        if !path.contains(&b'\n') {
            assert!(
                !message.contains("Conflicts"),
                "{path:?}: the hint the stop wrote is not in the message: {message:?}"
            );
        }
        remove(root.as_path());
    }
}

/// A person's own message at the commit is kept byte for byte,
/// and the block follows it,
/// as `--signoff` and an editor leave it.
#[test]
fn a_person_s_own_message_keeps_its_bytes_and_the_signoff_follows_the_block() {
    let root: PathBuf = fixture("word-merge-message-kept-together");
    let repo: PathBuf = a_merge_of_one_path(root.as_path(), b"story.txt");
    std::fs::write(
        repo.join(".git/MERGE_MSG"),
        b"my own subject\n\nand my own body\n",
    )
    .expect("the message the person gave");
    let block: String = part_lines_block(&[merged(b"story.txt", b"x")]).expect("a block");
    add_the_block_to_the_message(repo.join(".git").as_path(), block.as_str())
        .expect("the block added");
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--no-edit",
            "--cleanup=whitespace",
            "--signoff",
        ],
    );
    let message: String = git_text(repo.as_path(), &["log", "-1", "--format=%B"]);
    assert!(
        message.starts_with("my own subject\n\nand my own body\n\nword-level merge: story.txt: "),
        "{message:?}"
    );
    let signoff: &str = message.lines().last().expect("a last line of the message");
    assert!(
        signoff.starts_with("Signed-off-by: "),
        "the sign-off stands after the block: {message:?}"
    );
    remove(root.as_path());
}

/// The block is written into the message file Git prepared,
/// after whatever that file already held,
/// and into a file that held nothing at all.
#[test]
fn the_block_is_added_to_the_prepared_message_the_merge_left() {
    let root: PathBuf = fixture("word-merge-message-file");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir(git_dir.as_path()).expect("the Git directory");
    let block: String = part_lines_block(&[merged(b"a.md", b"x")]).expect("a block of one file");
    assert!(
        !a_merge_is_waiting(git_dir.as_path(), b"merge"),
        "no message and no merge head yet"
    );
    add_the_block_to_the_message(git_dir.as_path(), block.as_str())
        .expect("a message file made of the block");
    assert_eq!(
        std::fs::read(git_dir.join(PREPARED_MESSAGE)).expect("the message"),
        format!("{block}\n").as_bytes().to_vec()
    );
    std::fs::write(
        git_dir.join(PREPARED_MESSAGE),
        b"Merge branch 'topic'\n\n# Conflicts:\n#\ta.md\n",
    )
    .expect("the message Git prepared");
    add_the_block_to_the_message(git_dir.as_path(), block.as_str()).expect("the block added");
    assert_eq!(
        std::fs::read(git_dir.join(PREPARED_MESSAGE)).expect("the message"),
        format!("Merge branch 'topic'\n\n# Conflicts:\n#\ta.md\n{block}\n")
            .as_bytes()
            .to_vec()
    );
    remove(root.as_path());
}

/// What:
///  The state one row of the question below plants in the Git directory.
/// Why:
///   The rows are named rather than built by a closure,
///  so a row reads as the state a real run leaves and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plant(gitDir: string, name: string): void {
///   if (name === 'rebase-merge' || name === 'rebase-apply') mkdirSync(join(gitDir, name), { recursive: true });
///   else writeFileSync(join(gitDir, name), 'a name\n');
/// }
/// ```
fn plant(
    git_dir: &Path,
    name: &str,
) {
    let at: PathBuf = git_dir.join(name);
    if name.starts_with("rebase-") {
        std::fs::create_dir_all(at.as_path()).expect("a rebase's directory");
        return;
    }
    std::fs::write(at.as_path(), b"a name\n").expect("a state file");
}

/// What:
///  Take back what `plant` laid down for one row.
/// Why:
///   Every row must start from a directory holding nothing,
///  so a row cannot read the state another row left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clear(gitDir: string, name: string): void {
///   const at = join(gitDir, name);
///   if (!existsSync(at)) return;
///   if (name.startsWith('rebase-')) rmdirSync(at, { recursive: true }); else rmSync(at);
/// }
/// ```
fn clear(
    git_dir: &Path,
    name: &str,
) {
    let at: PathBuf = git_dir.join(name);
    if !at.exists() {
        return;
    }
    if name.starts_with("rebase-") {
        std::fs::remove_dir_all(at.as_path()).expect("the rebase's directory goes");
        return;
    }
    std::fs::remove_file(at.as_path()).expect("the state file goes");
}

/// What:
///  A merge is waiting only for the operations whose commit reads a merge's prepared message,
///  and only while the state that operation leaves stands in the Git directory.
/// Why:
///   Git reads `SQUASH_MSG` before `MERGE_MSG` at any commit (measured 2026-12-01 with Git 2.56.1:
///  a pick beside a `SQUASH_MSG` an earlier squash left was committed with the squash's whole message),
///  and a pick told `--no-commit` leaves no state file of its own at all (measured the same day:
///  `.git` held `MERGE_MSG` and nothing else),
///  so the file alone never says which operation is waiting,
///  and the operation's own word must.
///  One row per word and per state,
///  because a row a later change breaks is the whole question.
#[test]
fn a_merge_is_waiting_only_for_the_operations_a_merge_belongs_to() {
    let root: PathBuf = fixture("word-merge-message-waiting");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir(git_dir.as_path()).expect("the Git directory");
    // What: one `git` a person ran, the state Git leaves behind while it waits, and the answer.
    // Why:  each row is a state a real run leaves, and the answer is the whole of what the pass acts on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = [['merge', [], false], ['merge', ['MERGE_HEAD'], true], ['pull', ['rebase-merge'], false]];
    // ```
    let rows: &[(&[u8], &[&str], bool)] = &[
        (b"merge", &[], false),
        (b"merge", &["MERGE_HEAD"], true),
        // A squashed merge writes no merge head, so its message is the only sign of it.
        (b"merge", &["SQUASH_MSG"], true),
        (b"pull", &["MERGE_HEAD"], true),
        (b"pull", &["SQUASH_MSG"], true),
        // A pull runs either a merge or a rebase, and the rebase's own state says which one stopped.
        (b"pull", &["rebase-merge"], false),
        (b"pull", &["rebase-apply"], false),
        // A pick, a revert and a rebase write their commit's own message, so no merge waits for them,
        //  whatever a squash an earlier run left in this directory says.
        (b"cherry-pick", &["SQUASH_MSG"], false),
        (b"cherry-pick", &["SQUASH_MSG", "CHERRY_PICK_HEAD"], false),
        (b"revert", &["SQUASH_MSG"], false),
        (b"rebase", &["SQUASH_MSG"], false),
        (b"rebase", &["SQUASH_MSG", "rebase-merge"], false),
        // A rebase's merge step leaves a merge head beside its own state, and its commit is still the rebase's.
        (b"rebase", &["MERGE_HEAD", "rebase-merge"], false),
    ];
    for &(word, state, expected) in rows {
        for name in state {
            plant(git_dir.as_path(), *name);
        }
        let answered: bool = a_merge_is_waiting(git_dir.as_path(), word);
        // What: the row as a person reads it, for the message a failing row prints.
        // Why:  a failure names the operation and the state, never a line number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = `${word} beside [${state.join(', ')}]`;
        // ```
        let row: String = format!(
            "{} beside [{}]",
            String::from_utf8_lossy(word),
            state.join(", ")
        );
        assert_eq!(answered, expected, "{row} answers {answered}");
        for name in state {
            clear(git_dir.as_path(), *name);
        }
    }
    remove(root.as_path());
}

/// What:
///  One repository where a squash merge the person then unstages has left its message standing,
///  and a pick of `topic` stops on a conflict of one file.
/// Why:
///   Both controls below need a `SQUASH_MSG` a real squash left with the index clean,
///  and one of them needs a pick that conflicts;
///  the history is made once here so neither control invents its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRepositoryAPickConflictsWith(root: string): string;
/// ```
fn a_repository_a_pick_conflicts_with(root: &Path) -> PathBuf {
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository folder");
    let file: PathBuf = repo.join("notes.md");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(file.as_path(), b"one\ntwo\nthree\n").expect("the base text");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    // The branch the squash takes: a file of its own, which conflicts with nothing.
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "squashed"],
    );
    std::fs::write(repo.join("squashed-only.md"), b"squashed text\n").expect("the squash's file");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=squashed"]);
    // The branch the pick takes: it starts where `main` says something else on that line,
    //  so picking it back onto `main` changes a line `main` changed another way, which conflicts.
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "elsewhere", "main"],
    );
    std::fs::write(file.as_path(), b"one\ntwo\nFOUR\n").expect("the other branch's text");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=elsewhere"],
    );
    git(
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic", "elsewhere"],
    );
    std::fs::write(file.as_path(), b"one\nPICKED\nthree\n").expect("their text");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=picked"],
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    return repo;
}

/// What:
///  The `SQUASH_MSG` a real squash merge leaves,
///  with the index put back,
///  so nothing of the squash is staged and the message alone stands.
/// Why:
///   `git restore --staged --worktree .` is the route a person takes to drop a squash
///  (measured 2026-12-01 with Git 2.56.1,
///  beside `git read-tree --reset -u HEAD`;
///  `git switch -f`,
///  `git checkout -f`,
///  `git stash` and a bare `git reset` remove the file),
///  and the controls must start from a state a person can really make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSquashThePersonDropped(repo: string): void { git(repo, ['merge', '--squash', 'squashed']); git(repo, ['restore', '--staged', '--worktree', '.']); }
/// ```
fn a_squash_the_person_dropped(repo: &Path) {
    git(repo, &["merge", "--squash", "squashed"]);
    git(repo, &["restore", "--staged", "--worktree", "."]);
    let git_dir: PathBuf = repo.join(".git");
    assert!(
        git_dir.join("SQUASH_MSG").exists(),
        "the message the squash left stands after the index is put back"
    );
    assert!(
        !git_dir.join("MERGE_HEAD").exists(),
        "a squashed merge leaves no merge head"
    );
}

/// What:
///  A `SQUASH_MSG` an earlier squash left is no merge waiting for a `cherry-pick --no-commit` that stops,
///  so the person's commit carries none of the pass's lines.
/// Why:
///   The README promises that a pick's commit message keeps the picked commit's without these lines,
///  and a pick told `--no-commit` leaves no state file of its own (measured 2026-12-01 with Git 2.56.1),
///  so only the operation's word can keep the pass from writing a merge's lines into it.
///  The commit here is real Git's,
///  because the question is what the person's commit says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (aMergeIsWaiting(gitDir, 'cherry-pick')) keepThePassLines(gitDir, [merged('notes.md', 'x')]);
/// expect(log1('%B')).toContain('picked'); expect(log1('%B')).not.toContain('word-level merge:'); // Git's own reading of SQUASH_MSG stands first
/// ```
#[test]
fn a_pick_told_no_commit_beside_a_squash_message_gains_no_line() {
    let root: PathBuf = fixture("word-merge-message-stale-squash-no-commit-pick");
    let repo: PathBuf = a_repository_a_pick_conflicts_with(root.as_path());
    let git_dir: PathBuf = repo.join(".git");
    a_squash_the_person_dropped(repo.as_path());
    let stopped: std::process::Output =
        git_output(repo.as_path(), &["cherry-pick", "--no-commit", "topic"]);
    assert!(
        !stopped.status.success(),
        "the pick stops on the conflict: {}",
        String::from_utf8_lossy(stopped.stderr.as_slice())
    );
    // The state a `--no-commit` pick leaves is the prepared message alone, so this row is the one a
    // question about files cannot answer.
    let waits: bool = a_merge_is_waiting(git_dir.as_path(), b"cherry-pick");
    if waits {
        keep_the_pass_lines(git_dir.as_path(), &[merged(b"notes.md", b"x")]).expect("the lines");
    }
    // The pick's own file, staged as resolved, so the person can conclude the pick.
    std::fs::write(repo.join("notes.md"), b"one\nPICKED\nthree\n").expect("the resolution");
    git(repo.as_path(), &["add", "--", "notes.md"]);
    git(repo.as_path(), &["commit", "--quiet", "--no-edit"]);
    let message: String = git_text(repo.as_path(), &["log", "-1", "--format=%B"]);
    // Git itself reads the `SQUASH_MSG` this person left, so the picked commit's subject stands after the
    // squash's whole message rather than first. That is Git's reading of a file the wrapper does not touch;
    // what the pass must not do is add a line of its own.
    assert!(
        message.contains("picked"),
        "the pick's commit keeps the picked commit's message: {message:?}"
    );
    assert!(
        !message.contains("word-level merge:"),
        "the pick's message carries no line of the pass: {message:?}"
    );
    remove(root.as_path());
}

/// What:
///  A squash merge Git stopped before committing is a merge waiting,
///  so its commit gains the pass's line,
///  and real Git reads it though `SQUASH_MSG` stands beside the message file.
/// Why:
///   The stale message above is worth nothing if the fix also silences a squash in progress;
///  the person's own `git commit` after `git merge --squash` is the commit that must carry the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(aMergeIsWaiting(gitDir, 'merge')).toBe(true); keepThePassLines(gitDir, [merged('notes.md', 'x')]);
/// expect(log1('%B')).toContain('word-level merge: notes.md: part 1 of 1: ');
/// ```
#[test]
fn a_squashed_merge_waiting_for_its_commit_still_gains_the_lines() {
    let root: PathBuf = fixture("word-merge-message-squash-waiting");
    let repo: PathBuf = a_repository_a_pick_conflicts_with(root.as_path());
    let git_dir: PathBuf = repo.join(".git");
    a_squash_the_person_dropped(repo.as_path());
    // The person runs the squash again, and this time commits it.
    git(repo.as_path(), &["merge", "--squash", "squashed"]);
    assert!(
        a_merge_is_waiting(git_dir.as_path(), b"merge"),
        "a squashed merge waits for the commit that concludes it"
    );
    keep_the_pass_lines(git_dir.as_path(), &[merged(b"notes.md", b"x")]).expect("the lines");
    git(repo.as_path(), &["commit", "--quiet", "--no-edit"]);
    let message: String = git_text(repo.as_path(), &["log", "-1", "--format=%B"]);
    assert!(
        message
            .lines()
            .any(|held| return held.starts_with("word-level merge: notes.md: part 1 of 1: ")),
        "the squash's commit carries the pass's line: {message:?}"
    );
    remove(root.as_path());
}

/// The pass's lines are written into the message of the merge waiting in a repository,
/// and a run that merged nothing leaves that message exactly as Git wrote it.
#[test]
fn the_pass_lines_are_written_where_the_commit_reads_them() {
    let root: PathBuf = fixture("word-merge-message-kept");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir(git_dir.as_path()).expect("the Git directory");
    let prepared_message: Vec<u8> = b"Merge branch 'topic'\n\n# Conflicts:\n#\ta.md\n".to_vec();
    std::fs::write(git_dir.join(PREPARED_MESSAGE), prepared_message.as_slice())
        .expect("the message Git prepared");
    keep_the_pass_lines(git_dir.as_path(), &[]).expect("nothing to write");
    assert_eq!(
        std::fs::read(git_dir.join(PREPARED_MESSAGE)).expect("the message"),
        prepared_message
    );
    keep_the_pass_lines(git_dir.as_path(), &[merged(b"a.md", b"x")]).expect("the lines");
    let written: String =
        String::from_utf8(std::fs::read(git_dir.join(PREPARED_MESSAGE)).expect("the message"))
            .expect("text");
    assert!(
        written.starts_with(
            "Merge branch 'topic'\n\n# Conflicts:\n#\ta.md\n\nword-level merge: a.md: part 1 of 1: "
        ),
        "{written:?}"
    );
    assert!(
        written.ends_with(&format!("{INPUTS_HINT}\n")),
        "{written:?}"
    );
    remove(root.as_path());
}
