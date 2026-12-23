//! What:
//!     Keeping the answers a person chose to keep in Windows Firewall,
//!     so a later setup of wfwc knows them again.
//! Why:
//!     The data folder is removed with wfwc,
//!     and one value in the administrator-only registry key remembers exactly the lasting answers until setup adopts them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function writeKeptAnswers(answers: Rule[]): Result<void, string>
//! export function readKeptAnswers(): Rule[]
//! export function adoptKeptAnswers(): usize
//! export function keptAnswersPresent(): boolean
//! ```

/// What:
///     `ChangeAnswer` is the service's answer to one change.
/// Why:
///     A kept answer counts as adopted only when the service changed for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer } from '../environment.ts';
/// ```
use crate::environment::ChangeAnswer;
/// What:
///     `serde::{ Deserialize, Serialize }` store the kept answers as versioned JSON.
/// Why:
///     The stored answer type already serializes and parses cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `Rule` and `Target` are the stored answer and its target kind.
/// Why:
///     Adoption builds the seen fact each answer needs from its target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule, Target } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Rule,
    Target,
};
/// What:
///     `Request` and `SeenTarget` are the changing request and seen fact.
/// Why:
///     Setup sends each kept answer to the service through the same change channel as a person's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Request, SeenTarget } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::{
    Request,
    SeenTarget,
};

/// What:
///     `KEPT_FILE_VERSION` is the format version of the stored JSON text.
/// Why:
///     An unknown or damaged value is ignored instead of feeding answers to the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_FILE_VERSION = 1;
/// ```
const KEPT_FILE_VERSION: u32 = 1;

/// What:
///     `KeptAnswersFile` is the versioned JSON shape stored in the registry value.
/// Why:
///     Version and answers live in one record that parses as a whole or not at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptAnswersFile = { version: number; answers: Rule[] };
/// ```
#[derive(Clone, Debug, Serialize, Deserialize)]
struct KeptAnswersFile {
    /// The format version this build writes.
    version: u32,
    /// The lasting answers left in Windows Firewall.
    answers: Vec<Rule>,
}

/// What:
///     `write_kept_answers` writes the lasting answers into the protected registry key,
///     or removes the value when none remains.
/// Why:
///     Setting up again reads the exact same answers back,
///     including folder rules and limits,
///     and no file is created where ordinary users could own it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeKeptAnswers(answers: Rule[]): Result<void, string>
/// ```
pub fn write_kept_answers(answers: &[Rule]) -> Result<(), String> {
    if answers.is_empty() {
        crate::win::admin_store::delete_value(crate::win::admin_store::KEPT_ANSWERS_VALUE)?;
        return crate::win::admin_store::delete_key_when_empty();
    }
    let file: KeptAnswersFile = KeptAnswersFile {
        version: KEPT_FILE_VERSION,
        answers: answers.to_vec(),
    };
    let text: String = serde_json::to_string(&file)
        .map_err(|error| return format!("cannot write the kept decisions: {error}"))?;
    crate::win::admin_store::write_string_value(
        crate::win::admin_store::KEPT_ANSWERS_VALUE,
        text.as_str(),
    )?;
    return Ok(());
}

/// What:
///     `read_kept_answers` reads and checks the kept-answers value in the protected registry key.
/// Why:
///     Removal and setup read the exact lasting answers that were kept and ignore any file ordinary users wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readKeptAnswers(): Rule[]
/// ```
pub fn read_kept_answers() -> Vec<Rule> {
    let Some(text) =
        crate::win::admin_store::read_string_value(crate::win::admin_store::KEPT_ANSWERS_VALUE)
    else {
        return Vec::new();
    };
    let parsed: Result<KeptAnswersFile, _> = serde_json::from_str(text.as_str());
    let Ok(file) = parsed else {
        return Vec::new();
    };
    if file.version != KEPT_FILE_VERSION {
        return Vec::new();
    }
    return file.answers;
}

/// What:
///     `kept_answers_present` says whether the protected registry key holds kept decisions.
/// Why:
///     Inventory counts them as something removal must clear and never counts files ordinary users wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptAnswersPresent(): boolean
/// ```
pub fn kept_answers_present() -> bool {
    return crate::win::admin_store::value_exists(crate::win::admin_store::KEPT_ANSWERS_VALUE);
}

/// What:
///     `remove_kept_answers` deletes the kept decisions value and the key when nothing else remains.
/// Why:
///     Removing wfwc without keeping decisions leaves nothing of wfwc in the registry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeKeptAnswers(): Result<void, string>
/// ```
pub fn remove_kept_answers() -> Result<(), String> {
    return write_kept_answers(&[]);
}

/// What:
///     `seen_for_answer` builds the seen fact one stored answer needs for the service.
/// Why:
///     The service checks the target exists and matches before taking an answer back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seenForAnswer(answer: Rule): SeenTarget
/// ```
fn seen_for_answer(answer: &Rule) -> SeenTarget {
    // `match` maps each target kind to the seen fact the service expects.
    match &answer.target {
        Target::Program {
            path,
            signer,
            ..
        } => {
            return SeenTarget::Program {
                path: path.clone(),
                signer: signer.clone(),
            };
        }
        Target::Folder {
            path,
        } => {
            return SeenTarget::Folder {
                path: path.clone(),
            };
        }
        Target::Port {
            port,
            protocol,
        } => {
            return SeenTarget::Port {
                port: *port,
                protocol: *protocol,
            };
        }
    }
}

/// What:
///     `adopt_kept_answers` gives the service every kept answer on a later setup.
/// Why:
///     wfwc knows its kept decisions again and manages them as its own,
///     while any answer whose target is gone stays in the registry and in Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function adoptKeptAnswers(): number
/// ```
pub fn adopt_kept_answers() -> usize {
    let answers: Vec<Rule> = read_kept_answers();
    if answers.is_empty() {
        return 0;
    }
    let mut failed: Vec<Rule> = Vec::new();
    let mut adopted: usize = 0;
    for answer in answers {
        let request: Request = Request::PutAnswer {
            seen: seen_for_answer(&answer),
            answer: answer.clone(),
        };
        let result: ChangeAnswer = crate::win::pipe_client::send_change(&request);
        if matches!(result, ChangeAnswer::Changed { .. }) {
            adopted += 1;
        } else {
            failed.push(answer);
        }
    }
    let _ = write_kept_answers(failed.as_slice());
    return adopted;
}
