//! What:
//!  The controls of the checkout record's line:
//!  a record that stands prints its path and the checkout it names,
//!  a record that is not there is a finding carrying the command that records one,
//!  a file that is not the record is unknown with the reader's reason,
//!  the command prints a mode word this build's own grammar accepts,
//!  and a checkout path a shell would split or expand reaches the command as one word.
//! Why:
//!  the three states are what the line exists for,
//!  and the guest run of 2026-12-04 took the record away and read a section
//!  that had not changed,
//!  so each state is proved on built facts rather than on a run
//!  (`package/git-policy/cli/doc/doctor-s-route-report-on-the-checkout-the-pages-migration-made-2026-12-04.md`,
//!  "the-record-is-taken-away").
//!  No control here reads this machine's `/var/lib` and none opens a pool:
//!  the record travels in as the value the reader answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = reportLine({ check: 'checkout-record', outcome: checkCheckoutRecord(facts) });
//! expect(line).toContain('/var/lib/monochromatic-git-policy-cli/git-worktree-clone-checkout.json');
//! ```

use super::{
    CheckoutRecordFacts,
    TheRecordAtThePath,
    check_checkout_record,
    the_words_to_record,
};
/// The run that asks a real shell what the printed command's words are,
/// and ends it at a ceiling of this control's own.
use crate::captured_child_run_to_its_end::output_of_within_bound;
/// What one check answered,
/// and the line its report prints.
use crate::doctor_zfs_route::check_outcome::{
    Check,
    CheckOutcome,
    CheckReport,
};
/// The names the design's layout fixes,
/// which the healthy record names.
use crate::doctor_zfs_route::route_test_facts::{
    CHECKOUT,
    CHECKOUT_DATASET,
    CONTAINER_DATASET,
    POOL,
    THE_RECORDED_GUID,
};
/// The install path the command is started by,
/// the words this build's grammar answers,
/// and the option a recording run takes.
use crate::worktree_clone_mount_handler::handler_install_paths::{
    CHECKOUT_RECORD_PATH,
    ROOT_MODE_INSTALL_PATH,
    root_modes_name,
};
use crate::worktree_clone_mount_handler::handler_mode_words::{
    CHECKOUT_OPTION,
    MODE_WORDS,
    RECORD_CHECKOUT_WORD,
};
/// The record's own format version,
/// and the record as its reader answers one.
use crate::worktree_clone_mount_handler::record_checkout_mode::{
    RECORD_VERSION,
    RecordedCheckout,
};
use std::path::PathBuf;

/// One record that stands,
/// as the reader answers it for this repository's checkout.
fn a_record_that_stands() -> RecordedCheckout {
    return RecordedCheckout {
        version: RECORD_VERSION,
        checkout: PathBuf::from(CHECKOUT),
        dataset: String::from(CHECKOUT_DATASET),
        guid: String::from(THE_RECORDED_GUID),
        container: String::from(CONTAINER_DATASET),
        pool: String::from(POOL),
    };
}

/// The facts of a machine whose record stands at the root-owned path.
fn the_record_stands() -> CheckoutRecordFacts {
    return CheckoutRecordFacts {
        path: PathBuf::from(CHECKOUT_RECORD_PATH),
        checkout: PathBuf::from(CHECKOUT),
        reading: TheRecordAtThePath::Recorded(a_record_that_stands()),
    };
}

/// What:
///  A record that stands answers a pass naming its path,
///  the checkout it names and each fact it records.
/// Why:
///  a person compares that line with the kernel before a boot relies on it,
///  and the path is what they open when the two disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkCheckoutRecord(theRecordStands())).toEqual(passContaining(CHECKOUT_RECORD_PATH));
/// ```
#[test]
fn a_record_that_stands_passes_and_names_the_checkout_it_records() {
    let outcome: CheckOutcome = check_checkout_record(&the_record_stands());
    let report: CheckReport = CheckReport::new(Check::CheckoutRecord, outcome);
    assert!(report.passed(), "{}", report.line());
    for wanted in [
        CHECKOUT_RECORD_PATH,
        CHECKOUT,
        CHECKOUT_DATASET,
        THE_RECORDED_GUID,
        POOL,
        CONTAINER_DATASET,
    ] {
        assert!(report.line().contains(wanted), "{}", report.line());
    }
    assert!(
        report.line().starts_with("zfs: checkout-record: pass: "),
        "{}",
        report.line()
    );
}

/// What:
///  A record that is not there is a finding at the record's path,
///  and it carries the one command that writes it.
/// Why:
///  the state a person meets on a machine whose setup run never recorded the
///  checkout must send them to a command this build accepts,
///  with the root-owned path choice 6 keeps in place of a short name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = checkCheckoutRecord({ ...theRecordStands(), reading: { kind: 'absent' } });
/// expect(outcome).toEqual(finding(CHECKOUT_RECORD_PATH, containing(theWordsToRecord())));
/// ```
#[test]
fn a_record_that_is_not_there_is_a_finding_carrying_the_command_that_records_one() {
    let facts: CheckoutRecordFacts = CheckoutRecordFacts {
        path: PathBuf::from(CHECKOUT_RECORD_PATH),
        checkout: PathBuf::from(CHECKOUT),
        reading: TheRecordAtThePath::Absent,
    };
    let outcome: CheckOutcome = check_checkout_record(&facts);
    let report: CheckReport = CheckReport::new(Check::CheckoutRecord, outcome);
    assert!(report.found(), "{}", report.line());
    let CheckOutcome::Finding {
        field,
        ..
    } = &report.outcome
    else {
        panic!("the absent record is a finding: {}", report.line());
    };
    assert_eq!(field, CHECKOUT_RECORD_PATH);
    // What:     the command the line prints, spelled the way the release spells it.
    // Why:      The words are the build's own, so this control proves the line carries them rather than a sentence a person has to translate.
    let command: String = format!(
        "{ROOT_MODE_INSTALL_PATH} {} {RECORD_CHECKOUT_WORD} {CHECKOUT_OPTION} {CHECKOUT}",
        root_modes_name()
    );
    assert!(report.line().contains(&command), "{}", report.line());
    assert!(
        report
            .line()
            .contains("no record stands there, so the boot's nested-dataset unit refuses"),
        "{}",
        report.line()
    );
}

/// What:
///  A file that is not the record answers unknown with the reader's reason,
///  and never the words a missing record answers.
/// Why:
///  a file standing at the path is not a record nobody wrote,
///  and a line that said so would send a person to the recording command with the file still in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = checkCheckoutRecord({ ...theRecordStands(), reading: { kind: 'unreadable', why: 'it is not JSON' } });
/// expect(outcome).toEqual(unknown(containing('it is not JSON')));
/// ```
#[test]
fn a_file_that_is_not_the_record_is_unknown_with_its_reason_and_never_missing() {
    let facts: CheckoutRecordFacts = CheckoutRecordFacts {
        path: PathBuf::from(CHECKOUT_RECORD_PATH),
        checkout: PathBuf::from(CHECKOUT),
        reading: TheRecordAtThePath::Unreadable {
            why: String::from("it is not JSON (expected value at line 1 column 1)"),
        },
    };
    let outcome: CheckOutcome = check_checkout_record(&facts);
    let report: CheckReport = CheckReport::new(Check::CheckoutRecord, outcome);
    assert!(report.unknown(), "{}", report.line());
    assert!(
        report.line().contains("it is not JSON"),
        "{}",
        report.line()
    );
    assert!(
        report.line().contains(CHECKOUT_RECORD_PATH),
        "{}",
        report.line()
    );
    assert!(
        !report.line().contains("no record stands there"),
        "{}",
        report.line()
    );
}

/// What:
///  The word the command prints is one this build's grammar accepts.
/// Why:
///  a line that printed a word no parse matches would send a person to a refusal,
///  and the grammar's own list is where that word lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(MODE_WORDS).toContain(RECORD_CHECKOUT_WORD);
/// ```
#[test]
fn the_command_prints_a_mode_word_the_grammar_accepts() {
    assert!(
        MODE_WORDS.contains(&RECORD_CHECKOUT_WORD),
        "the grammar accepts {RECORD_CHECKOUT_WORD}: {MODE_WORDS:?}"
    );
}

/// What:
///  The ceiling the shell of the control below is given.
/// Why:
///   A `printf` of a few bytes answers in milliseconds,
///  and a shell that has not answered in this long is a child the control would otherwise hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS_CEILING = Duration.seconds(20);
/// ```
const WORDS_CEILING: std::time::Duration = std::time::Duration::from_secs(20);

/// What:
///  The words a POSIX shell reads from a printed command's text,
///  each its own list of bytes.
/// Why:
///  The command is one a person pastes,
///  so the words the pasted line hands the program are what settles whether the operand survived.
///  `bash` answers here because it is the shell the crate's own quoting was measured in
///  (`worktree/shell_quote_tests.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsAShellReads = (command: string): Buffer[] => bashOutput(['-c', `printf '%s\\0' ${command}`]).split(NUL);
/// ```
fn words_a_shell_reads(command: &str) -> Vec<Vec<u8>> {
    // What: the script that asks the shell to write each word followed by a NUL byte, so the words need no parsing.
    // Why:  splitting that output at the NUL bytes is exactly what a program would be handed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `printf '%s\\0' ${command}`;
    // ```
    let script: String = format!("printf '%s\\0' {command}");
    // What: a `Command` names the program to start and the words it is given; nothing has run yet.
    // Why:  the words have to come back from a shell rather than from the printer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('bash', ['-c', script]);
    // ```
    let mut shell: std::process::Command = std::process::Command::new("bash");
    // What: `.arg` adds one word to that command and answers the same command again.
    // Why:  `-c` makes the word after it the script the shell runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // shell.arg('-c').arg(script);
    // ```
    shell.arg("-c").arg(script.as_str());
    let output: std::process::Output =
        output_of_within_bound(&mut shell, WORDS_CEILING).expect("bash runs within the ceiling");
    assert!(
        output.status.success(),
        "{command} is no command text bash reads: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    // What: one list of bytes per word, split at the NUL bytes the script wrote between them.
    // Why:  an empty tail follows the last NUL, and a word is never empty in a command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = output.stdout.split(0).filter((word) => word.length > 0);
    // ```
    let mut words: Vec<Vec<u8>> = Vec::new();
    for word in output.stdout.split(|byte: &u8| {
        return *byte == 0;
    }) {
        if word.is_empty() {
            continue;
        }
        words.push(word.to_vec());
    }
    return words;
}

/// What:
///  A checkout path holding a space and a `$` reaches the printed command as one word,
///  and the shell reads that word back as the path itself.
/// Why:
///  `SPEC.md` makes `crate::shell_quote` the one owner of a path inside a printed command,
///  and a path printed bare is split at its space and expands its `$` instead of reaching the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const printed = theWordsToRecord({ ...theRecordStands(), checkout: '/mnt/work space/$bucket/repo' });
/// expect(wordsAShellReads(printed)).toEqual(['/opt/…', 'git-worktree-clone', 'record-checkout', '--checkout', '/mnt/work space/$bucket/repo']);
/// ```
#[test]
fn the_recording_command_quotes_a_checkout_a_shell_would_split_or_expand() {
    // What: a checkout path holding both bytes a bare word is split or expanded at, as a path only root may record can.
    // Why:  the configuration admits any absolute path text, so this is a path the route can serve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const awkward = '/mnt/work space/$bucket/repo';
    // ```
    let awkward: &str = "/mnt/work space/$bucket/repo";
    let facts: CheckoutRecordFacts = CheckoutRecordFacts {
        path: PathBuf::from(CHECKOUT_RECORD_PATH),
        checkout: PathBuf::from(awkward),
        reading: TheRecordAtThePath::Absent,
    };
    // What: the command text exactly as the finding prints it.
    // Why:  the control has to read the words of the text a person copies, not of a builder beside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = theWordsToRecord(facts);
    // ```
    let command: String = the_words_to_record(&facts);
    // What: the five words a shell reads, the last of them the checkout the run records.
    // Why:  a space adds a word and a `$` replaces the path, so any difference here is a run handed another checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = [installPath, programName, 'record-checkout', '--checkout', awkward];
    // ```
    let expected: Vec<Vec<u8>> = vec![
        ROOT_MODE_INSTALL_PATH.as_bytes().to_vec(),
        root_modes_name().as_bytes().to_vec(),
        RECORD_CHECKOUT_WORD.as_bytes().to_vec(),
        CHECKOUT_OPTION.as_bytes().to_vec(),
        awkward.as_bytes().to_vec(),
    ];
    assert_eq!(
        words_a_shell_reads(command.as_str()),
        expected,
        "the shell reads the checkout operand as the one path: {command}"
    );
}
