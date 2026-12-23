//! What:
//!     Keeping the answers a person chose to keep in Windows Firewall,
//!     so a later setup of wfwc knows them again.
//! Why:
//!     The data folder is removed with wfwc,
//!     and one small file under ProgramData remembers exactly the lasting answers until setup adopts them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function keptAnswersPath(): string
//! export function writeKeptAnswers(answers: Rule[]): Result<void, string>
//! export function readKeptAnswers(): Rule[]
//! export function adoptKeptAnswers(): usize
//! ```

/// What:
///     `std::path::PathBuf` owns the kept-answers file path under ProgramData.
/// Why:
///     The file outlives the removed data folder until setup or a later removal reads it.
use std::path::PathBuf;

/// What:
///     `crate::environment::ChangeAnswer` is the service's answer to one change.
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
///     `wfwc_rule_core::{ Rule, Target }` are the stored answer and its target kind.
/// Why:
///     Adoption builds the seen fact each answer needs from its target.
use wfwc_rule_core::{
    Rule,
    Target,
};
/// What:
///     `wfwc_service_messages::{ Request, SeenTarget }` are the changing request and seen fact.
/// Why:
///     Setup sends each kept answer to the service through the same change channel as a person's answer.
use wfwc_service_messages::{
    Request,
    SeenTarget,
};

/// What:
///     `KEPT_FILE_NAME` is the file under ProgramData holding kept answers.
/// Why:
///     It sits beside the removed data folder and is easy to name in the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_FILE_NAME = 'wfwc-kept-answers.json';
/// ```
const KEPT_FILE_NAME: &str = "wfwc-kept-answers.json";
/// What:
///     `KEPT_FILE_VERSION` is the format version of that file.
/// Why:
///     An unknown or damaged file is ignored instead of feeding answers to the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_FILE_VERSION = 1;
/// ```
const KEPT_FILE_VERSION: u32 = 1;

/// What:
///     `KeptAnswersFile` is the versioned JSON shape on disk.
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
///     `kept_answers_path` returns the full path of the kept-answers file.
/// Why:
///     Removal,
///     inventory and setup all name this one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptAnswersPath(): string
/// ```
pub fn kept_answers_path() -> PathBuf {
    let base: PathBuf = match std::env::var_os("ProgramData") {
        Some(value) => PathBuf::from(value),
        None => PathBuf::from(r"C:\ProgramData"),
    };
    return base.join(KEPT_FILE_NAME);
}

/// What:
///     `write_kept_answers` writes the lasting answers for a later setup or removes the file when none.
/// Why:
///     Setting up again reads the exact same answers back,
///     including folder rules and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeKeptAnswers(answers: Rule[]): Result<void, string>
/// ```
pub fn write_kept_answers(answers: &[Rule]) -> Result<(), String> {
    let path: PathBuf = kept_answers_path();
    if answers.is_empty() {
        return crate::win::uninstall_files::remove_kept_answers_file();
    }
    let file: KeptAnswersFile = KeptAnswersFile {
        version: KEPT_FILE_VERSION,
        answers: answers.to_vec(),
    };
    let text: String = serde_json::to_string(&file)
        .map_err(|error| return format!("cannot write the kept decisions: {error}"))?;
    let temporary: PathBuf = path.with_extension("json.new");
    std::fs::write(temporary.as_path(), text.as_bytes())
        .map_err(|error| return format!("cannot write the kept decisions: {error}"))?;
    std::fs::rename(temporary.as_path(), path.as_path())
        .map_err(|error| return format!("cannot save the kept decisions: {error}"))?;
    return Ok(());
}

/// What:
///     `read_kept_answers` reads and checks the kept-answers file.
/// Why:
///     Removal and setup read the exact lasting answers that were kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readKeptAnswers(): Rule[]
/// ```
pub fn read_kept_answers() -> Vec<Rule> {
    let path: PathBuf = kept_answers_path();
    let Ok(text) = std::fs::read_to_string(path.as_path()) else {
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
///     while any answer whose target is gone stays in the file and in Windows.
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
