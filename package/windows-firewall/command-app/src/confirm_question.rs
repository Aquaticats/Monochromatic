//! What:
//!     The hidden `--confirm-popup-question <number>` entry of `wfwc.exe`:
//!     its argument check and the exit code each service answer means.
//! Why:
//!     The service starts `wfwc.exe` with this one hidden word and reads its exit code.

/// What:
///     `crate::environment::ChangeAnswer` is what the changing pipe answered.
/// Why:
///     Only an applied answer exits zero;
///     every other answer fails with code three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer } from './environment.ts';
/// ```
use crate::environment::ChangeAnswer;
/// What:
///     `wfwc_service_messages::{ CONFIRM_POPUP_QUESTION_FLAG, PERMISSION_EXIT_ANSWERED, PERMISSION_EXIT_DECLINED, PERMISSION_EXIT_FAILED }`
///     are the shared hidden word and exit codes.
/// Why:
///     The service and the command agree on these values from one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONFIRM_POPUP_QUESTION_FLAG, PERMISSION_EXIT_ANSWERED, PERMISSION_EXIT_DECLINED, PERMISSION_EXIT_FAILED } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    CONFIRM_POPUP_QUESTION_FLAG,
    PERMISSION_EXIT_ANSWERED,
    PERMISSION_EXIT_DECLINED,
    PERMISSION_EXIT_FAILED,
};

/// What:
///     `hidden_confirm_question_number` recognizes the hidden command-line entry and reads its number.
///     Its sibling `None` means the normal commands should read the arguments.
/// Why:
///     The hidden entry stays out of help and refuses a missing or malformed number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hiddenConfirmQuestionNumber(args: string[]): number | 'invalid' | undefined
/// ```
pub fn hidden_confirm_question_number(args: &[String]) -> Option<Result<u64, ()>> {
    // `args.get(1)` looks at the first word after the program name.
    let word: Option<&String> = args.get(1);
    let Some(found) = word else {
        // `None` says this is not the hidden entry.
        return None;
    };
    if found != CONFIRM_POPUP_QUESTION_FLAG {
        // `None` leaves normal command parsing to clap.
        return None;
    }
    if args.len() != 3 {
        // `Some(Err(()))` says the hidden entry had the wrong number of words.
        return Some(Err(()));
    }
    let Some(text) = args.get(2) else {
        // `Some(Err(()))` says the number word is missing.
        return Some(Err(()));
    };
    let parsed: Result<u64, _> = text.parse();
    // `match` turns the parsed number into the hidden entry's answer.
    match parsed {
        Ok(number) => {
            // `Some(Ok(number))` says the hidden entry carries a valid number.
            return Some(Ok(number));
        }
        Err(_) => {
            // `Some(Err(()))` says the number word was not a whole number.
            return Some(Err(()));
        }
    }
}

/// What:
///     `confirm_question_reply_exit` turns the added copy's service answer into its exit code.
/// Why:
///     The service treats zero as answered and three as a real failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmQuestionReplyExit(answer: ChangeAnswer): number
/// ```
pub fn confirm_question_reply_exit(answer: &ChangeAnswer) -> i32 {
    // `match` checks whether the service applied the answer.
    match answer {
        ChangeAnswer::Changed {
            ..
        } => {
            // `as i32` gives the process exit code in the width `main` returns.
            return PERMISSION_EXIT_ANSWERED as i32;
        }
        _ => {
            // `as i32` gives the failure process exit code in the width `main` returns.
            return PERMISSION_EXIT_FAILED as i32;
        }
    }
}

/// What:
///     `confirm_question_child_exit` keeps an outer launcher's exit code within the three documented values.
/// Why:
///     The service reads only zero,
///     two and three from the process it started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmQuestionChildExit(code: number): number
/// ```
pub fn confirm_question_child_exit(code: u32) -> i32 {
    // `match` keeps answered and declined and turns every other code into failed.
    match code {
        PERMISSION_EXIT_ANSWERED => {
            // `as i32` gives the answered process exit code.
            return PERMISSION_EXIT_ANSWERED as i32;
        }
        PERMISSION_EXIT_DECLINED => {
            // `as i32` gives the declined process exit code.
            return PERMISSION_EXIT_DECLINED as i32;
        }
        _ => {
            // `as i32` gives the failed process exit code.
            return PERMISSION_EXIT_FAILED as i32;
        }
    }
}

/// What:
///     `mod tests` declares the sidecar controls for the hidden entry.
/// Why:
///     The argument check and exit mapping are tested on Linux without Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `confirm_question_tests.rs` beside `confirm_question.rs`.
/// ```
#[cfg(test)]
#[path = "confirm_question_tests.rs"]
mod tests;
