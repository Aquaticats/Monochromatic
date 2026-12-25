//! Sidecar tests for the missing-machine words and the two-look helper.

use super::{
    MVM_NO_GOOGLE_CLOUD_MACHINE_WORDS,
    MachineAnswer,
    ask_machine_twice,
    mvm_no_machine_words,
};
use crate::guest_script_refusal::GuestScriptRefusal;
use std::fs;
use std::path::PathBuf;

#[test]
fn the_no_machine_words_match_the_sentence_mvm_writes() {
    let source: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../mvm/cli/src/backend/gcloud/find-machine.ts");
    let text: String = fs::read_to_string(source.as_path()).expect("mvm find-machine source reads");
    let sentence: String = format!("{MVM_NO_GOOGLE_CLOUD_MACHINE_WORDS}${{fullName}}");
    assert!(
        text.contains(sentence.as_str()),
        "mvm's own source no longer writes {sentence:?}"
    );
}

#[test]
fn a_nonzero_answer_with_the_words_is_a_missing_machine() {
    let words: String = String::from(
        "mvm: no Google Cloud machine is named mvm-rk-add-suite-147 in the selected zones (us-central1-a)",
    );
    assert_eq!(
        mvm_no_machine_words(1, words.as_str()),
        Some(words.clone())
    );
    assert_eq!(mvm_no_machine_words(0, words.as_str()), None);
    assert_eq!(mvm_no_machine_words(1, "ssh: connection timed out"), None);
}

#[test]
fn two_missing_looks_answer_gone_and_another_answer_after_the_first_ends_the_check() {
    let mut looks: usize = 0;
    let clock: i64 = 1_700_000_000_000;
    let mut now = || return clock;
    let gone: Result<MachineAnswer<&str>, GuestScriptRefusal> = ask_machine_twice(
        || {
            looks = looks.saturating_add(1);
            return Ok("no Google Cloud machine is named mvm-rk-r1");
        },
        &mut now,
        |answer: &&str| return mvm_no_machine_words(1, answer),
    );
    match gone.expect("the two looks answer") {
        MachineAnswer::Gone {
            since_unix_milliseconds,
            ..
        } => assert_eq!(since_unix_milliseconds, clock),
        other => panic!("expected a gone answer, got {other:?}"),
    }
    assert_eq!(looks, 2);
    let mut looks_again: usize = 0;
    let mut now_again = || return clock;
    let recovered: Result<MachineAnswer<&str>, GuestScriptRefusal> = ask_machine_twice(
        || {
            looks_again = looks_again.saturating_add(1);
            if looks_again == 1 {
                return Ok("no Google Cloud machine is named mvm-rk-r1");
            }
            return Ok("DONE=0");
        },
        &mut now_again,
        |answer: &&str| return mvm_no_machine_words(1, answer),
    );
    match recovered.expect("the second look answers") {
        MachineAnswer::Answered(answer) => assert_eq!(answer, "DONE=0"),
        other => panic!("expected an answer, got {other:?}"),
    }
    assert_eq!(looks_again, 2);
}
