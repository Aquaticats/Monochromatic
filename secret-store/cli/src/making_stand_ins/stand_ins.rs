//! What:
//! The text of a stand-in and the proof inside of it.
//! Why:
//! It looks like `standin-GH_TOKEN-4711-98765-3f...`:
//! which secret,
//! which program it was made for,
//! when that one started,
//! and a proof that nobody else can make.
//! So the service does not have to remember any,
//! and one stays good when the service stops and starts again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class StandIns { make(name, program): string; find(text): Found[]; }
//! ```

/// What:
/// Import a pair of a start and an end.
/// Why:
/// It says where in a text a stand-in is,
/// so it can be replaced there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Range = { start: number; end: number };
/// ```
use std::ops::Range;

/// What:
/// Import a value that is made at its first use and then kept.
/// Why:
/// Preparing the pattern takes far longer than using it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let pattern: RegExp | undefined; const getPattern = () => (pattern ??= /.../g);
/// ```
use std::sync::LazyLock;

/// What:
/// Import the parts for a proof with a key.
/// `hmac` is the usual library for that in Rust,
/// `Hmac` is the method itself,
/// `KeyInit` starts one with a key and `Mac` feeds text to it.
/// Why:
/// Only whoever has the key can make a proof or check one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHmac } from 'node:crypto';
/// ```
use hmac::{
    Hmac,
    KeyInit,
    Mac,
};

/// What:
/// Import the regex library.
/// `Captures` is one match with the parts in brackets.
/// Why:
/// Stand-ins are found in the middle of other text,
/// such as `Bearer standin-...`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: RegExp and RegExpExecArray.
/// ```
use regex::{
    Captures,
    Regex,
};

/// What:
/// Import the hash that the proof is built on.
/// Its siblings `Sha224`,
/// `Sha384` and `Sha512` only differ in length.
/// Why:
/// It is the common choice,
/// and half of its result is already more than anyone can guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHmac('sha256', key);
/// ```
use sha2::Sha256;

/// What:
/// Import a wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// With the key for proofs,
/// anyone could make stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// The checked name of a secret.
/// Why:
/// It is a part of every stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SecretName } from '../keeping_secrets_in_files/names_of_secrets.ts';
/// ```
use crate::keeping_secrets_in_files::names_of_secrets::SecretName;

/// What:
/// The key of the store.
/// Why:
/// The key for proofs is made out of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TheKey } from '../keeping_secrets_in_files/the_key.ts';
/// ```
use crate::keeping_secrets_in_files::the_key::TheKey;

/// What:
/// A program and when it started.
/// Why:
/// A stand-in belongs to one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningProgram } from './programs_that_are_running.ts';
/// ```
use crate::making_stand_ins::programs_that_are_running::RunningProgram;

/// What:
/// How every stand-in begins.
/// Why:
/// A person who finds one somewhere sees what it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEGINNING = 'standin-';
/// ```
pub const BEGINNING: &str = "standin-";

/// What:
/// How many bytes of the proof are in a stand-in.
/// Why:
/// These are 128 bits,
/// the length at which guessing is considered hopeless.
/// The whole proof would only make a stand-in longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROOF_BYTES = 128 / 8;
/// ```
const PROOF_BYTES: usize = 128 / 8;

/// What:
/// What a stand-in looks like.
/// The parts in brackets are the secret,
/// the program,
/// its start and the proof.
/// Why:
/// A `-` can be in none of the parts,
/// so there is only one way to take a stand-in apart.
/// It also has no sign that means something in an address,
/// a header or JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOKS_LIKE = /standin-([A-Za-z_][A-Za-z0-9_]*)-([0-9]+)-([0-9]+)-([0-9a-f]{32})/g;
/// ```
static LOOKS_LIKE: LazyLock<Regex> = LazyLock::new(what_stand_ins_look_like);

/// What:
/// Prepares the pattern.
/// Why:
/// The length of the proof is written down in one place only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatStandInsLookLike(): RegExp
/// ```
fn what_stand_ins_look_like() -> Regex {
    let proof_digits: usize = PROOF_BYTES * 2;
    // What:
    // `expect` ends the program when there is a failure instead of a value.
    // Why:
    // The pattern never changes,
    // so every test that uses it would notice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new RegExp(...);
    // ```
    return Regex::new(&format!(
        "{BEGINNING}([A-Za-z_][A-Za-z0-9_]*)-([0-9]+)-([0-9]+)-([0-9a-f]{{{proof_digits}}})"
    ))
    .expect("the pattern for stand-ins is a regex");
}

/// What:
/// Makes stand-ins and recognises its own.
/// Why:
/// It holds the key for proofs and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StandIns { #proofKey: Uint8Array }
/// ```
pub struct StandIns {
    /// What the proofs are made with.
    proof_key: Zeroizing<Vec<u8>>,
}

/// What:
/// Whether a stand-in counts.
/// Why:
/// The two ways of not counting need different words:
/// one was good once,
/// and the other never was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Worth = 'counts' | 'program ended' | 'not ours';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Worth {
    /// It was made here,
    /// and its program still runs.
    Counts,
    /// It was made here,
    /// and its program is gone.
    ProgramEnded,
    /// The proof is wrong,
    /// or it was made before the computer was last started.
    NotOurs,
}

/// What:
/// A stand-in somewhere in a text.
/// Why:
/// Whoever replaces it needs to know where it is and for which secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Found = { name: SecretName; place: Range; worth: Worth };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Found {
    /// The secret it stands for.
    pub name: SecretName,
    /// Where in the text it is,
    /// counted in bytes.
    pub place: Range<usize>,
    /// Whether it counts.
    pub worth: Worth,
}

/// What:
/// Making and finding.
/// Why:
/// Both need the same key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StandIns { /* ... */ }
/// ```
impl StandIns {
    /// What:
    /// Prepares the key for proofs.
    /// `this_start` is a text that changes each time the computer starts.
    /// Why:
    /// Numbers of programs begin anew then,
    /// so a stand-in from before could fit a new program by chance.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(key: TheKey, thisStart: string)
    /// ```
    pub fn new(
        key: &TheKey,
        this_start: &str,
    ) -> StandIns {
        return StandIns {
            proof_key: key.make_another(&format!("proofs of stand-ins since start {this_start}")),
        };
    }

    /// What:
    /// Makes the stand-in of one secret for one program.
    /// Why:
    /// The same question always gives the same answer,
    /// so nothing has to be kept.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// make(name: SecretName, program: RunningProgram): string
    /// ```
    pub fn make(
        &self,
        name: &SecretName,
        program: &RunningProgram,
    ) -> String {
        let start: String = text_before_the_proof(name, program);
        let proof: Hmac<Sha256> = self.proof_of(&start);
        let mut whole: String = format!("{start}-");
        for byte in proof.finalize().into_bytes().iter().take(PROOF_BYTES) {
            whole.push_str(&format!("{byte:02x}"));
        }
        return whole;
    }

    /// What:
    /// Finds every stand-in in a text and says what it is worth.
    /// Why:
    /// One that does not count is told as well,
    /// so the service can explain why a site refused a program.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async find(text: string): Promise<Found[]>
    /// ```
    pub fn find(
        &self,
        text: &str,
    ) -> std::io::Result<Vec<Found>> {
        let mut all: Vec<Found> = Vec::new();
        for parts in LOOKS_LIKE.captures_iter(text) {
            if let Some(found) = self.judge(&parts)? {
                all.push(found);
            }
        }
        return Ok(all);
    }

    /// What:
    /// Judges one text that looks like a stand-in.
    /// `None` means that it cannot be one,
    /// because its numbers are longer than any that Linux gives out.
    /// Why:
    /// The proof is checked first.
    /// Only then do the other parts mean anything.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async #judge(parts: RegExpExecArray): Promise<Found | undefined>
    /// ```
    fn judge(
        &self,
        parts: &Captures<'_>,
    ) -> std::io::Result<Option<Found>> {
        // What:
        // `&parts[1]` is the text in the first pair of brackets,
        // and `parse` makes a number out of a text or fails.
        // Why:
        // The pattern already made sure that they are digits,
        // so only the length can be wrong.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [, name, process, started, proof] = parts;
        // ```
        let (Ok(name), Ok(process), Ok(started)) = (
            SecretName::from_text(&parts[1]),
            parts[2].parse::<u32>(),
            parts[3].parse::<u64>(),
        ) else {
            return Ok(None);
        };
        let program: RunningProgram = RunningProgram {
            process,
            started,
        };
        let proof_is_right: bool = self
            .proof_of(&text_before_the_proof(&name, &program))
            .verify_truncated_left(&bytes_of(&parts[4]))
            .is_ok();
        let worth: Worth = if !proof_is_right {
            Worth::NotOurs
        } else if program.still_runs()? {
            Worth::Counts
        } else {
            Worth::ProgramEnded
        };
        let place: Range<usize> = parts.get_match().range();
        return Ok(Some(Found {
            name,
            place,
            worth,
        }));
    }

    /// What:
    /// Starts the proof for a text.
    /// Why:
    /// Making one ends with reading it,
    /// and checking one ends with a comparison that always takes the same time.
    /// A comparison that stops at the first difference would help with guessing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #proofOf(text: string) { return createHmac('sha256', this.#proofKey).update(text); }
    /// ```
    fn proof_of(
        &self,
        text: &str,
    ) -> Hmac<Sha256> {
        let mut proof: Hmac<Sha256> = Hmac::<Sha256>::new_from_slice(&self.proof_key)
            .expect("this method takes keys of any length");
        proof.update(text.as_bytes());
        return proof;
    }
}

/// What:
/// Whether a text holds a stand-in whose program still runs for this person.
/// Why:
/// Podman shows the variables of a container before it starts it,
/// and only a container with a stand-in gets the settings for one.
/// An image from a stranger can carry a stand-in of its own,
/// and one whose program has ended or belongs to somebody else is worth nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aStandInThatCounts(text: string, person: number): boolean
/// ```
pub fn a_stand_in_that_counts(
    text: &str,
    person: u32,
) -> bool {
    for parts in LOOKS_LIKE.captures_iter(text) {
        let (Ok(process), Ok(started)) = (parts[2].parse::<u32>(), parts[3].parse::<u64>()) else {
            continue;
        };
        let program: RunningProgram = RunningProgram {
            process,
            started,
        };
        let runs: bool = program.still_runs().unwrap_or(false);
        if !runs {
            continue;
        }
        let belongs: bool = program.belongs_to(person).unwrap_or(false);
        if belongs {
            return true;
        }
    }
    return false;
}

/// What:
/// The secret and the program that a stand-in was made for,
/// when the whole text is one.
/// Why:
/// Whether it counts is only known to the service,
/// which has the key for the proof.
/// Everyone can see whether its program still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function madeFor(text: string): { name: SecretName; program: RunningProgram } | undefined
/// ```
pub fn made_for(text: &str) -> Option<(SecretName, RunningProgram)> {
    let parts: Captures<'_> = LOOKS_LIKE.captures(text)?;
    if parts.get_match().as_str() != text {
        return None;
    }
    return Some((
        SecretName::from_text(&parts[1]).ok()?,
        RunningProgram {
            process: parts[2].parse::<u32>().ok()?,
            started: parts[3].parse::<u64>().ok()?,
        },
    ));
}

/// What:
/// Everything in a stand-in but the proof.
/// Why:
/// The proof is about this text,
/// so a changed name or number makes it wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const textBeforeTheProof = (name: SecretName, program: RunningProgram) => `standin-${name}-${program.process}-${program.started}`;
/// ```
fn text_before_the_proof(
    name: &SecretName,
    program: &RunningProgram,
) -> String {
    return format!("{BEGINNING}{name}-{}-{}", program.process, program.started);
}

/// What:
/// Turns pairs of digits such as `3f` into bytes.
/// Why:
/// The pattern allows only such digits and an even number of them.
/// If that ever changed,
/// the proof would come out too short and be refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytesOf = (digits: string) => Buffer.from(digits, 'hex');
/// ```
fn bytes_of(digits: &str) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    for start in (0..digits.len()).step_by(2) {
        if let Some(pair) = digits.get(start..start + 2)
            && let Ok(byte) = u8::from_str_radix(pair, 16)
        {
            bytes.push(byte);
        }
    }
    return bytes;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stand_ins.unit.test.ts
/// ```
#[cfg(test)]
#[path = "stand_ins_tests.rs"]
mod tests;
