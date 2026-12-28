//! What:
//!  Controls proving the control generators reach every way of reading a command,
//!       every control effect and every ending of the lifecycle,
//!  and fixed hard cases.
//! Why:
//!  An invariant that is never reached proves nothing;
//!  these controls count what the generators produce and run the invariants over all short inputs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(readingsReachedBy(controlArguments)).toContain('refused');
//! ```

/// Import the generators and invariants under control,
///  and the tables they draw from.
use super::{
    CLEAN_DELETES,
    FrontierSeen,
    IGNORED_AND_TRACKED,
    INDEX_DIFFERS,
    LINKED_WORKTREE,
    MAX_CONTROL_ARGUMENTS,
    MODE_BYTES,
    Mode,
    OPERATION_WAITS,
    REMOTE_GUESS,
    SEPARATOR_MARK,
    SEQUENCER_WAITS,
    STAGED_WORK,
    STASH_HELD,
    UNTRACKED_AND_TRACKED,
    WORKTREE_DIRTY,
    WORKTREE_WORK,
    check_control_removal,
    check_frontier,
    check_separator,
    control_arguments,
    removed_tokens,
    separated_arguments,
};
use crate::arguments::arguments_from_bytes;
use crate::control_tables::{
    control_tokens,
    wrapper_spellings,
};
use git_policy_cli::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::POLICY_REGISTRY;
use git_policy_cli::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::{
    CONTROL_SPELLINGS,
    control_meaning,
    is_escaped,
};
use git_policy_cli::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::{
    RegionReading,
    StrippedInvocation,
    strip_wrapper_controls,
};
use std::ffi::OsString;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Build owned arguments from text.
fn text(values: &[&str]) -> Vec<OsString> {
    let mut result: Vec<OsString> = Vec::<OsString>::new();
    for value in values {
        result.push(OsString::from(value));
    }
    return result;
}

/// The index of a token in the generator table,
///  as the byte that selects it.
fn byte_of(token: &[u8]) -> u8 {
    for (index, candidate) in control_tokens().iter().enumerate() {
        if candidate.as_slice() == token {
            return u8::try_from(index).expect("the table fits in a byte");
        }
    }
    panic!("{token:?} is not in the generator table");
}

/// Whether a token is one of the wrapper spellings the generator draws from.
fn is_wrapper_spelling(token: &[u8]) -> bool {
    return wrapper_spellings()
        .iter()
        .any(|spelling| return spelling.as_slice() == token);
}

/// The restated spellings are exactly what the subject recognizes,
///  and the generator can produce each.
#[test]
fn restated_spellings_match_the_subject() {
    assert_eq!(wrapper_spellings().len(), CONTROL_SPELLINGS.len() + 1);
    for spelling in CONTROL_SPELLINGS {
        assert!(
            is_wrapper_spelling(spelling.flag.as_bytes()),
            "{}",
            spelling.flag
        );
    }
    for spelling in wrapper_spellings() {
        assert!(
            control_tokens()
                .iter()
                .any(|token| return token.as_slice() == spelling.as_slice()),
            "{spelling:?}"
        );
        assert_eq!(
            control_meaning(spelling).is_some(),
            spelling.as_slice() != b"--no-enforce-only".as_slice(),
            "{spelling:?}"
        );
    }
    assert!(
        control_tokens().len() <= 256,
        "one byte must reach every token"
    );
    assert_eq!(control_arguments(&[]), Vec::<OsString>::new());
    assert_eq!(control_arguments(&[0; 200]).len(), MAX_CONTROL_ARGUMENTS);
}

/// The token difference is exact,
///  and a rewritten or reordered list is not a removal.
#[test]
fn removed_tokens_are_an_exact_difference() {
    let before: Vec<OsString> = text(&["a", "x", "b", "x", "c"]);
    assert_eq!(
        removed_tokens(before.as_slice(), text(&["a", "b", "x", "c"]).as_slice()),
        Some(text(&["x"]))
    );
    assert_eq!(
        removed_tokens(before.as_slice(), before.as_slice()),
        Some(Vec::<OsString>::new())
    );
    assert_eq!(removed_tokens(before.as_slice(), &[]), Some(before.clone()));
    for changed in [
        vec!["a", "b", "x", "d"],
        vec!["b", "a"],
        vec!["a", "x", "b", "x", "c", "c"],
        vec!["z"],
    ] {
        assert_eq!(
            removed_tokens(before.as_slice(), text(changed.as_slice()).as_slice()),
            None,
            "{changed:?}"
        );
    }
}

/// All three-token inputs hold the removal invariants and reach every reading and every effect.
#[test]
fn generated_arguments_reach_every_reading_and_effect() {
    let mut no_command: usize = 0;
    let mut table: usize = 0;
    let mut leading_only: usize = 0;
    let mut refused: usize = 0;
    let mut keep_going: usize = 0;
    let mut skip_copy: usize = 0;
    let mut commit_hatch: usize = 0;
    let mut kept_spelling: usize = 0;
    let mut escaped: Vec<usize> = vec![0; POLICY_REGISTRY.len()];
    let count: u8 = u8::try_from(control_tokens().len()).expect("the table fits in a byte");
    for first in 0..count {
        for second in 0..count {
            for third in 0..count {
                let arguments: Vec<OsString> = control_arguments(&[first, second, third]);
                check_control_removal(arguments.as_slice());
                let stripped: StrippedInvocation = strip_wrapper_controls(arguments.as_slice());
                match stripped.reading {
                    RegionReading::NoCommand => no_command += 1,
                    RegionReading::Table => table += 1,
                    RegionReading::LeadingOnly => leading_only += 1,
                    RegionReading::Refused(_) => refused += 1,
                }
                if stripped.controls.keep_going {
                    keep_going += 1;
                }
                if stripped.controls.skip_worktree_copy {
                    skip_copy += 1;
                }
                if stripped.controls.commit_only_escaped {
                    commit_hatch += 1;
                }
                for (index, descriptor) in POLICY_REGISTRY.iter().enumerate() {
                    if is_escaped(&stripped.controls, descriptor.id) {
                        escaped[index] += 1;
                    }
                }
                // A spelling that survives removal: a value, a path or a command word's argument.
                for token in &stripped.arguments {
                    if is_wrapper_spelling(token.as_encoded_bytes()) {
                        kept_spelling += 1;
                        break;
                    }
                }
            }
        }
    }
    for (name, reached) in [
        ("no command", no_command),
        ("table", table),
        ("leading only", leading_only),
        ("refused", refused),
        ("keep-going", keep_going),
        ("worktree-copy opt-out", skip_copy),
        ("commit hatch", commit_hatch),
        ("a spelling kept as a value or path", kept_spelling),
    ] {
        assert!(reached > 0, "{name} was never reached");
    }
    for (index, descriptor) in POLICY_REGISTRY.iter().enumerate() {
        assert!(escaped[index] > 0, "{} was never escaped", descriptor.name);
    }
}

/// Fixed hard cases:
///  values,
///  paths and near-misses stay;
///  a control in option position goes.
#[test]
fn fixed_cases_hold_the_removal_invariants() {
    for (values, expected) in [
        (
            vec!["commit", "-m", "--no-enforce-only", "--no-enforce-only"],
            vec!["commit", "-m", "--no-enforce-only"],
        ),
        (
            vec![
                "reset",
                "--no-enforce-worktree",
                "--",
                "--no-enforce-worktree",
            ],
            vec!["reset", "--", "--no-enforce-worktree"],
        ),
        (
            vec!["-C", "--cli-git-keep-going", "status"],
            vec!["-C", "--cli-git-keep-going", "status"],
        ),
        (
            vec![
                "--cli-git-keep-going",
                "-C",
                "dir",
                "--no-worktree-copy",
                "status",
            ],
            vec!["-C", "dir", "status"],
        ),
        (
            vec!["status", "--cli-git-keep-going=1", "--cli-git-keep-goin"],
            vec!["status", "--cli-git-keep-going=1", "--cli-git-keep-goin"],
        ),
        (
            vec![
                "worktree",
                "add",
                "--no-worktree-copy",
                "-b",
                "--no-worktree-copy",
                "x",
            ],
            vec!["worktree", "add", "-b", "--no-worktree-copy", "x"],
        ),
        (
            vec!["fetch", "origin", "--cli-git-keep-going"],
            vec!["fetch", "origin", "--cli-git-keep-going"],
        ),
    ] {
        let arguments: Vec<OsString> = text(values.as_slice());
        check_control_removal(arguments.as_slice());
        assert_eq!(
            strip_wrapper_controls(arguments.as_slice()).arguments,
            text(expected.as_slice()),
            "{values:?}"
        );
    }
    // Raw bytes: an argument that only starts like a control, and one that is not UTF-8.
    for data in [
        b"commit\0--no-enforce-only\xff\0-m\0x".as_slice(),
        b"\xff\xfe\0--cli-git-keep-going".as_slice(),
        b"--cli-git-keep-going\0\0".as_slice(),
        b"".as_slice(),
    ] {
        check_control_removal(arguments_from_bytes(data).as_slice());
    }
}

/// Everything from the separator on survives,
///  for every command and every two tokens around it.
#[test]
fn separated_arguments_keep_everything_after_the_separator() {
    assert_eq!(separated_arguments(&[]), None);
    assert_eq!(
        separated_arguments(&[0]),
        Some((text(&["commit", "--"]), 1))
    );
    assert_eq!(
        separated_arguments(&[1, 0, SEPARATOR_MARK, byte_of(b"--no-enforce-worktree")]),
        Some((
            text(&["add", "--cli-git-keep-going", "--", "--no-enforce-worktree"]),
            2
        ))
    );
    let mut with_spelling_after: usize = 0;
    let mut with_removal_before: usize = 0;
    let count: u8 = u8::try_from(control_tokens().len()).expect("the table fits in a byte");
    for command in 0..10_u8 {
        for before in 0..14_u8 {
            for after in 0..count {
                for data in [
                    vec![command, before, SEPARATOR_MARK, after],
                    vec![command, SEPARATOR_MARK, after, before],
                    vec![command, before, before, SEPARATOR_MARK, after, after],
                ] {
                    let (arguments, separator) =
                        separated_arguments(data.as_slice()).expect("non-empty input");
                    assert_eq!(arguments[separator], "--", "{data:?}");
                    check_control_removal(arguments.as_slice());
                    check_separator(arguments.as_slice(), separator);
                    let stripped: StrippedInvocation = strip_wrapper_controls(arguments.as_slice());
                    if stripped.arguments.len() < arguments.len() {
                        with_removal_before += 1;
                    }
                    for token in &arguments[separator..] {
                        if is_wrapper_spelling(token.as_encoded_bytes()) {
                            with_spelling_after += 1;
                            break;
                        }
                    }
                }
            }
        }
    }
    assert!(
        with_spelling_after > 0,
        "no spelling was placed after the separator"
    );
    assert!(
        with_removal_before > 0,
        "no control was removed before the separator"
    );
}

/// All two-token inputs at both locations and with every answer this package models hold the frontier,
///  and every ending is reached.
#[test]
fn generated_arguments_reach_every_frontier_ending() {
    let mut forwarded: usize = 0;
    let mut rejected: usize = 0;
    let mut refused: usize = 0;
    let count: u8 = u8::try_from(control_tokens().len()).expect("the table fits in a byte");
    // The five answers a mode held before the abort forms and the settings every worktree shares arrived.
    let first_answer_bits: u16 =
        LINKED_WORKTREE | INDEX_DIFFERS | SEQUENCER_WAITS | REMOTE_GUESS | WORKTREE_DIRTY;
    // The answers this package gained with them, each walked on its own at the linked worktree,
    //  where every one of them is read; the fuzzer crosses them with the five above.
    let gained_answers: [u16; 6] = [
        IGNORED_AND_TRACKED,
        UNTRACKED_AND_TRACKED,
        OPERATION_WAITS,
        OPERATION_WAITS | WORKTREE_WORK,
        OPERATION_WAITS | STAGED_WORK,
        STASH_HELD | CLEAN_DELETES,
    ];
    let modes = (0..=first_answer_bits).chain(gained_answers.map(|extra: u16| {
        return LINKED_WORKTREE | extra;
    }));
    for mode in modes {
        for first in 0..count {
            for second in 0..count {
                let arguments: Vec<OsString> = control_arguments(&[first, second]);
                match check_frontier(arguments.as_slice(), mode) {
                    FrontierSeen::Forwarded => forwarded += 1,
                    FrontierSeen::Rejected => rejected += 1,
                    FrontierSeen::Refused => refused += 1,
                }
            }
        }
    }
    assert!(forwarded > 0, "nothing was forwarded");
    assert!(rejected > 0, "nothing was rejected");
    assert!(refused > 0, "nothing was refused");
    // Fixed cases on each side of every frontier rule, at the linked worktree (`LINKED_WORKTREE`) and outside (0).
    for (values, mode, seen) in [
        (vec!["commit", "-m", "x"], 0, FrontierSeen::Refused),
        (vec!["commit", "-n", "-m", "x"], 0, FrontierSeen::Refused),
        (
            vec!["commit", "--dry-run", "file"],
            0,
            FrontierSeen::Forwarded,
        ),
        (vec!["commit", "--dry", "file"], 0, FrontierSeen::Forwarded),
        // A status format makes `git commit` a dry run by itself.
        (
            vec!["commit", "--short", "file"],
            0,
            FrontierSeen::Forwarded,
        ),
        (vec!["commit", "-z", "file"], 0, FrontierSeen::Forwarded),
        // Git accepts `--l` for `--long`, the shortest abbreviation of any status format (probed on Git 2.56.0).
        (vec!["commit", "--l", "file"], 0, FrontierSeen::Forwarded),
        (vec!["commit", "--dry-run", "-a"], 0, FrontierSeen::Rejected),
        (vec!["push", "origin"], 0, FrontierSeen::Refused),
        (vec!["push", "-n", "origin"], 0, FrontierSeen::Forwarded),
        (
            vec!["push", "--no-enforce-final-newline", "origin"],
            0,
            FrontierSeen::Forwarded,
        ),
        // A help request prints Git's usage or manual page and publishes nothing, so no manual-push
        //  policy runs and the command is forwarded.
        (vec!["push", "-h"], 0, FrontierSeen::Forwarded),
        (vec!["push", "--help"], 0, FrontierSeen::Forwarded),
        (vec!["push", "--help-all"], 0, FrontierSeen::Forwarded),
        (vec!["push", "-fh"], 0, FrontierSeen::Forwarded),
        // A help spelling used as an option value is a value and still publishes, so the gate refuses it.
        (
            vec!["push", "-o", "-h", "origin"],
            0,
            FrontierSeen::Refused,
        ),
        (vec!["push", "-oh", "origin"], 0, FrontierSeen::Refused),
        (vec!["add", "file"], LINKED_WORKTREE, FrontierSeen::Refused),
        (vec!["add", "file"], 0, FrontierSeen::Forwarded),
        (vec!["add", "."], LINKED_WORKTREE, FrontierSeen::Rejected),
        (
            vec!["add", "--no-enforce-final-newline", "file"],
            LINKED_WORKTREE,
            FrontierSeen::Forwarded,
        ),
        (
            vec!["worktree", "add", "x"],
            LINKED_WORKTREE,
            FrontierSeen::Forwarded,
        ),
        (vec!["worktree", "add", "x"], 0, FrontierSeen::Forwarded),
        (
            vec!["worktree", "add", "--no-worktree-copy", "x"],
            LINKED_WORKTREE,
            FrontierSeen::Forwarded,
        ),
        (
            vec!["worktree", "list"],
            LINKED_WORKTREE,
            FrontierSeen::Forwarded,
        ),
        (vec!["st"], LINKED_WORKTREE, FrontierSeen::Forwarded),
        (vec!["st"], 0, FrontierSeen::Forwarded),
        (vec!["status"], LINKED_WORKTREE, FrontierSeen::Forwarded),
        (vec!["--version"], LINKED_WORKTREE, FrontierSeen::Forwarded),
        // A forced form writes whatever entry stands at the paths its tree names, and the answers here cannot
        //  say whether an index mark hides work there: that listing is asked before the ignored and untracked
        //  questions and no fake can make it, so the command stops as one whose facts are unavailable rather
        //  than being forwarded.
        (
            vec!["checkout", "--force", "tracks"],
            LINKED_WORKTREE,
            FrontierSeen::Refused,
        ),
        // The same where the answers name an ignored file the tree also tracks: the listing still comes first.
        (
            vec!["checkout", "--force", "tracks"],
            LINKED_WORKTREE | IGNORED_AND_TRACKED,
            FrontierSeen::Refused,
        ),
        // A forced `git mv` is stopped for the same listing, at the same place.
        (
            vec!["mv", "--force", "a", "b"],
            LINKED_WORKTREE,
            FrontierSeen::Refused,
        ),
        // Outside a linked worktree the other pre-forward policy refuses the same form outright: a
        //  forced checkout overwrites files with other content, so `linked-worktree-only` requires the
        //  working directory to be inside one, and these facts name none.
        (
            vec!["checkout", "--force", "tracks"],
            0,
            FrontierSeen::Rejected,
        ),
        // A stash drop rejects while the repository holds a stash.
        (
            vec!["stash", "drop"],
            LINKED_WORKTREE | STASH_HELD,
            FrontierSeen::Rejected,
        ),
        (
            vec!["stash", "drop"],
            LINKED_WORKTREE,
            FrontierSeen::Forwarded,
        ),
        // A clean carrying its own exclusion rejects while only that pattern calls a path ignored, because that
        //  path is an untracked file the clean would lose.
        (
            vec!["clean", "-X", "-e", "keep", "."],
            LINKED_WORKTREE | CLEAN_DELETES,
            FrontierSeen::Rejected,
        ),
        // The same clean where the patterns add nothing is forwarded: an ignored file the worktree itself has is no
        //  reason to refuse it.
        (
            vec!["clean", "-X", "-e", "keep", "."],
            LINKED_WORKTREE,
            FrontierSeen::Forwarded,
        ),
        // And a `-X` clean that names no pattern asks nothing at all.
        (
            vec!["clean", "-X", "."],
            LINKED_WORKTREE | CLEAN_DELETES,
            FrontierSeen::Forwarded,
        ),
        // An abort whose own operation waits and holds nothing of the person's runs exactly as Git runs it.
        (
            vec!["merge", "--abort"],
            LINKED_WORKTREE | OPERATION_WAITS,
            FrontierSeen::Forwarded,
        ),
        // No state of this form's own kind waits, so Git refuses the abort itself and discards nothing.
        (
            vec!["merge", "--abort"],
            LINKED_WORKTREE,
            FrontierSeen::Forwarded,
        ),
        // The person's own work stands where the abort's reset writes: the command is refused, naming it.
        (
            vec!["merge", "--abort"],
            LINKED_WORKTREE | OPERATION_WAITS | WORKTREE_WORK,
            FrontierSeen::Rejected,
        ),
        // The same in the index that reset drops.
        (
            vec!["cherry-pick", "--abort"],
            LINKED_WORKTREE | OPERATION_WAITS | STAGED_WORK,
            FrontierSeen::Rejected,
        ),
        // An ignored file at a path the restored tree tracks is the person's environment: refused, naming each path.
        (
            vec!["rebase", "--abort"],
            LINKED_WORKTREE | OPERATION_WAITS | IGNORED_AND_TRACKED,
            FrontierSeen::Rejected,
        ),
        // An untracked file there is what Git's own reset refuses, so the wrapper refuses first and names it.
        (
            vec!["rebase", "--skip"],
            LINKED_WORKTREE | OPERATION_WAITS | UNTRACKED_AND_TRACKED,
            FrontierSeen::Rejected,
        ),
        // A write of the settings every worktree shares is refused in a linked worktree, naming the main checkout,
        //  and left to Git where there is no other checkout to share them with.
        (
            vec!["remote", "set-url", "origin", "url"],
            LINKED_WORKTREE,
            FrontierSeen::Rejected,
        ),
        (
            vec!["remote", "set-url", "origin", "url"],
            0,
            FrontierSeen::Forwarded,
        ),
        (
            vec!["config", "remote.origin.url", "url"],
            LINKED_WORKTREE,
            FrontierSeen::Rejected,
        ),
    ] {
        assert_eq!(
            check_frontier(text(values.as_slice()).as_slice(), mode),
            seen,
            "{values:?} mode {mode}"
        );
    }
}

/// What:
///  Check that every seed of `seed/wrapper_controls/` spells the scenario its name says,
///  and print what each one spells.
/// Why:
///   A seed is a starting point for the fuzzer,
///  so a seed whose bytes no longer spell its command wastes its input and hides the scenario its name claims,
///  which is what happened to every seed when the mode widened from one to two bytes.
///   `src/seeds.rs` holds the answers and the arguments of each seed and the one encoding of them,
///  so a file here must hold exactly `Seed::bytes` of its entry,
///  and the frontier view of the target must read it back as that entry's arguments in both of its views.
///  `pants --no-pantsd export-codegen //package/git-policy/cli.fuzz:seed.write` writes the files from that table,
///  and `Seed::bytes` lays the answers out in the mode's own width,
///  so widening the mode again re-spells every seed instead of leaving a byte count to a person.
///  Run with `--nocapture` to read the list of what each seed spells in both frontier views:
///  the raw bytes as arguments,
///  and the bytes as the tokens the generator maps them to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const seed of SEEDS) {
///   assertEquals(readFile(seed.name), seed.bytes());
///   const { mode, rest } = decode(seed.bytes());
///   assertEquals(mode, seed.mode()); assertEquals(argumentsFromBytes(rest), seed.arguments);
/// }
/// ```
#[test]
fn every_seed_spells_its_scenario() {
    // The directory the seeds live in, taken from the package instead of the working directory a test runs in.
    let directory: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("seed")
        .join("wrapper_controls");
    // Every seed that drifts is named at once, so one run lists the state of the whole corpus.
    let mut drifting: Vec<String> = Vec::<String>::new();
    for seed in crate::seeds::SEEDS {
        // The file as it stands, which is what the campaign copies into its image.
        let path: PathBuf = directory.join(seed.name);
        let bytes: Vec<u8> = match fs::read(path.as_path()) {
            Ok(found) => found,
            Err(error) => {
                drifting.push(format!("{}: unreadable ({error})", seed.name));
                continue;
            }
        };
        // The bytes the table asks for, which is the one encoding of the answers and the arguments.
        let written: Vec<u8> = seed.bytes();
        if bytes != written {
            drifting.push(format!(
                "{}: bytes {bytes:02x?}, expected {written:02x?}",
                seed.name
            ));
        }
        // The frontier view's own reading: the answers' width off the front, then the arguments at NUL.
        let Some((heads, arguments)) = bytes.split_at_checked(MODE_BYTES) else {
            drifting.push(format!(
                "{}: shorter than the {MODE_BYTES} bytes a mode takes",
                seed.name
            ));
            continue;
        };
        let Ok(answers): Result<[u8; MODE_BYTES], _> = heads.try_into() else {
            drifting.push(format!(
                "{}: does not hold the {MODE_BYTES} bytes a mode takes",
                seed.name
            ));
            continue;
        };
        let mode: Mode = Mode::from_le_bytes(answers);
        let spelled: Vec<OsString> = arguments_from_bytes(arguments);
        let raw: Vec<&[u8]> = spelled
            .iter()
            .map(|one| {
                return one.as_encoded_bytes();
            })
            .collect();
        // The generator maps bytes to tokens, so its view of the same bytes is the second reading of the file.
        let generated: Vec<String> = control_arguments(arguments)
            .iter()
            .map(|one| {
                return one.to_string_lossy().into_owned();
            })
            .collect();
        let readable: Vec<String> = raw
            .iter()
            .map(|one| {
                return String::from_utf8_lossy(one).into_owned();
            })
            .collect();
        println!(
            "{}: mode {mode:#06x}, raw {readable:?}, generated {generated:?}",
            seed.name
        );
        if mode != seed.mode() {
            drifting.push(format!(
                "{}: answers {mode:#06x}, expected {:#06x}",
                seed.name,
                seed.mode()
            ));
        }
        if raw.as_slice() != seed.arguments {
            drifting.push(format!(
                "{}: arguments {readable:?}, expected {:?}",
                seed.name, seed.arguments
            ));
        }
    }
    assert!(
        drifting.is_empty(),
        "seeds that do not spell their names: {drifting:#?}"
    );
}
