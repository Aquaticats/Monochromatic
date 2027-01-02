//! What:
//!  How a run's backend word and environment resolve to a backend record,
//!  and the typed refusal when nothing names one or a word names an unsupported backend.
//! Why:
//!  The TypeScript module `mvm-guest-backend.ts` resolves the run's word first and `MVM_BACKEND` second,
//!  and refuses before any guest step runs.
//!  Keeping resolution apart from the backend table gives each file one
//!  question and leaves resolution testable without building the table.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function resolveGuestBackend({ raw, env }: { raw?: string; env: ProcessEnv }): GuestBackend;
//! ```

/// Import the backend table and kind helpers from the sibling module.
/// What:
///     `git_policy_rented_try::guest_options_backend` owns every backend kind and record
///     (sibling modules build argument lines and reboot lines).
/// Why:
///     Resolution returns the same `GuestBackend` record every guest step reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GUEST_BACKENDS, kindOf, ... } from './mvm-guest-backend.ts';
/// ```
use git_policy_rented_try::guest_options_backend::{
    ALL_GUEST_BACKEND_KINDS,
    BACKEND_FLAG_WORD,
    GUEST_BACKEND_ENV_VAR,
    GuestBackend,
    GuestBackendKind,
    guest_backend_of,
    kind_of,
    kind_word,
};

/// Import the command line scan and flag lookup from the options module.
/// What:
///     `run_arguments` and `flag_word` read the backend word given after a
///     driver's step (sibling functions parse the other shared flags).
/// Why:
///     A driver's `--backend` word is read the same way as its other flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { flagWord, runArguments } from './mvm-guest-options.ts';
/// ```
use crate::guest_options_options::{
    RunArguments,
    flag_word,
    run_arguments,
};

/// What:
///  Why a run's backend word could not be resolved:
///  nothing named one,
///  or a word named a backend this package cannot drive.
///  The enum's two variants are the exact two refusal branches (sibling
///  struct with option fields would allow invalid combinations).
/// Why:
///  A refusal names the chosen word and every kind a driver can drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BackendChoiceFailure = { kind: 'none' } | { kind: 'unknown'; word: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BackendChoiceFailure {
    /// What:
    ///  Neither the run's word nor the environment named a backend.
    /// Why:
    ///  No backend word has to be guessed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error(`no backend named: ...`);
    /// ```
    NoBackendNamed,
    /// What:
    ///  A word named a backend this package cannot drive;
    ///  `String` owns the spelling a person typed (sibling `&str` would borrow from the caller
    ///  for the refusal's lifetime).
    /// Why:
    ///  The refusal names the word the person typed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error(`unknown backend '${word}': ...`);
    /// ```
    UnknownBackend(
        /// The backend word the person typed that names no backend this package can drive.
        String,
    ),
}

/// What:
///  The refusal of backend resolution,
///  with its TypeScript class name and its full sentence;
///  both `String` fields are owned because the refusal
///  outlives the call (sibling `&str` would borrow from a temporary word).
/// Why:
///  Tests and logs compare the class name and message of the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new Error(message); // name is 'Error'
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestBackendChoiceError {
    /// What:
    ///  The class name the TypeScript `Error` carries;
    ///  `String` owns the text so the refusal prints consistently (sibling `&'static str`
    ///  cannot hold a future named error).
    /// Why:
    ///  A log shows `Error: ...` for this refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name = 'Error';
    /// ```
    name: String,
    /// What:
    ///  The full refusal sentence;
    ///  `String` owns it (sibling `&str` would borrow from a temporary message).
    /// Why:
    ///  A person reads the ways of naming a backend and the kinds allowed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// message: string;
    /// ```
    message: String,
}

/// What:
///  The message of a backend refusal from its failure branch and the kinds a driver can drive.
///  `failure: &BackendChoiceFailure` borrows the branch (sibling owned would move it);
///  the result is an owned sentence.
/// Why:
///  `resolveGuestBackend` throws this exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kinds = Object.keys(GUEST_BACKENDS).join(', ');
/// ```
fn backend_choice_message(failure: &BackendChoiceFailure) -> String {
    // What: `.iter().map(|kind| return kind_word(*kind)).collect::<Vec<_>>()`
    // builds the kind words in the table order.
    // Why: The refusal lists every backend a driver can drive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kinds = Object.keys(GUEST_BACKENDS);
    // ```
    let kinds: Vec<&str> = ALL_GUEST_BACKEND_KINDS
        .iter()
        .map(|kind| return kind_word(*kind))
        .collect();
    // What: `.join(", ")` joins the borrowed kind words with comma-space.
    // Why: The sentence lists them the way the TypeScript refusal does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = kinds.join(', ');
    // ```
    let joined: String = kinds.join(", ");
    // What: `match failure` chooses the `no backend named` or `unknown
    // backend '<word>'` sentence.
    // Why: Each failure branch names its own way forward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (none) return `no backend named: a guest driver drives ${joined}, and MVM_BACKEND or --backend must name one of those`;
    // ```
    match failure {
        // What: `BackendChoiceFailure::NoBackendNamed` is the absent-word
        // branch.
        // Why: It tells a person both ways of naming a backend.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`no backend named: ...`);
        // ```
        BackendChoiceFailure::NoBackendNamed => {
            // What: `format!` builds the no-backend refusal with the kinds,
            // environment variable and flag.
            // Why: The refusal names every valid choice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `no backend named: a guest driver drives ${joined}, and ${GUEST_BACKEND_ENV_VAR} or ${BACKEND_FLAG_WORD} must name one of those`;
            // ```
            return format!(
                "no backend named: a guest driver drives {joined}, and {GUEST_BACKEND_ENV_VAR} or {BACKEND_FLAG_WORD} must name one of those"
            );
        }
        // What: `BackendChoiceFailure::UnknownBackend(word)` binds the
        // unknown word.
        // Why: The refusal quotes the word a person typed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`unknown backend '${word}': ...`);
        // ```
        BackendChoiceFailure::UnknownBackend(word) => {
            // What: `format!` builds the unknown-backend refusal with the
            // quoted word and the valid choices.
            // Why: The refusal names what was typed and what is accepted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `unknown backend '${word}': a guest driver drives ${joined}, and ${GUEST_BACKEND_ENV_VAR} or ${BACKEND_FLAG_WORD} must name one of those`;
            // ```
            return format!(
                "unknown backend '{word}': a guest driver drives {joined}, and {GUEST_BACKEND_ENV_VAR} or {BACKEND_FLAG_WORD} must name one of those"
            );
        }
    }
}

/// What:
///  `GuestBackendChoiceError`'s methods expose its class name,
///  sentence and `Display`/`Error` behavior.
///  The refusal owns both strings and prints `name: message` (sibling direct
///  field access would leak a mutable representation).
/// Why:
///  Tests and logs read the refusal the way they read a JavaScript Error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message; String(error);
/// ```
impl GuestBackendChoiceError {
    /// What:
    ///  Build the refusal from one failure branch;
    ///  `failure` is borrowed and the result owns the sentence.
    /// Why:
    ///  One builder turns either branch into the named error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const error = new Error(backendChoiceMessage(failure));
    /// ```
    pub fn of(failure: &BackendChoiceFailure) -> GuestBackendChoiceError {
        // What: `String::from("Error")` allocates the class name.
        // Why: The TypeScript throws a plain `Error` here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // name = 'Error';
        // ```
        let name: String = String::from("Error");
        // What: `backend_choice_message(failure)` builds the sentence.
        // Why: The refusal carries the exact ways of naming a backend.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // message = backendChoiceMessage(failure);
        // ```
        let message: String = backend_choice_message(failure);
        // What: Return the owned refusal record.
        // Why: The caller returns it from resolution.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return error;
        // ```
        return GuestBackendChoiceError {
            name,
            message,
        };
    }

    /// What:
    ///  The refusal's class name;
    ///  `&str` borrows the stored String (sibling `String` would copy).
    /// Why:
    ///  A test compares the class name the TypeScript throws.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &str {
        // What: `&self.name` borrows the held class name read-only.
        // Why: The caller reads it without copying.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.name;
        // ```
        return &self.name;
    }

    /// What:
    ///  The refusal's sentence;
    ///  `&str` borrows the stored String (sibling `String` would copy).
    /// Why:
    ///  A person reads the ways of naming a backend and the allowed kinds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        // What: `&self.message` borrows the held sentence read-only.
        // Why: The caller reads it without copying.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.message;
        // ```
        return &self.message;
    }
}

/// What:
///  Print the refusal as `Error: message`,
///  matching JavaScript Error string conversion;
///  `fmt::Formatter` is the sink and `fmt::Result` the outcome.
/// Why:
///  Tests compare the `String(error)` text the TypeScript throws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error); // 'Error: no backend named: ...'
/// ```
impl std::fmt::Display for GuestBackendChoiceError {
    /// What:
    ///  Write `name: message` into the formatter without allocating a new string;
    ///  `fmt::Formatter<'_>` is the borrowed sink and `fmt::Result` reports a failed write.
    /// Why:
    ///  Logging and asserting use the standard formatting channel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return `${this.name}: ${this.message}`;
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        // What: `write!` copies the stored name, ": " and message into the
        // formatter.
        // Why: The text matches `String(new Error(...))`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // formatter.write(`${self.name}: ${self.message}`);
        // ```
        return write!(formatter, "{}: {}", self.name, self.message);
    }
}

/// What:
///  Mark the backend refusal as a standard error value.
///  The empty impl block gives `std::error::Error` so callers can propagate
///  or box it (sibling custom trait not needed).
/// Why:
///  Resolution returns `Result<_, GuestBackendChoiceError>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error instance.
/// ```
impl std::error::Error for GuestBackendChoiceError {}

/// What:
///  The backend a run's own word and its environment resolve to,
///  or the typed refusal.
///  `raw: Option<&str>` and `env_value: Option<&str>` are borrowed because
///  resolution reads them once and the returned `GuestBackend` owns its words.
/// Why:
///  The precedence is `mvm`'s own:
///  an explicit `--backend` word wins over `MVM_BACKEND`,
///  and an empty word falls through to the variable;
///  a run that names neither refuses here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveGuestBackend({ raw, env }: { raw?: string; env: ProcessEnv }): GuestBackend {
///   const word = raw === undefined || raw === '' ? env[GUEST_BACKEND_ENV_VAR] : raw;
///   ...
/// }
/// ```
pub fn resolve_guest_backend(
    raw: Option<&str>,
    env_value: Option<&str>,
) -> Result<GuestBackend, GuestBackendChoiceError> {
    // What: `match raw` chooses the run's own word or falls through to the
    // environment when it is absent or empty.
    // Why: An empty explicit word behaves like no word, as `mvm` does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const word = raw === undefined || raw === '' ? env[GUEST_BACKEND_ENV_VAR] : raw;
    // ```
    let word: Option<&str> = match raw {
        // What: `Some(word)` is the present run word branch.
        // Why: An explicit non-empty word decides the backend.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (raw !== undefined && raw !== '') return raw;
        // ```
        Some(word) if !word.is_empty() => Some(word),
        // What: `_` covers an absent or empty run word.
        // Why: An empty word falls through to the environment variable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return env[GUEST_BACKEND_ENV_VAR];
        // ```
        _ => env_value,
    };
    // What: `match word` tests for absent or empty word text.
    // Why: A run that names no backend refuses here with both ways of naming
    // one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (word === undefined || word === '') throw new Error(...);
    // ```
    let chosen_word: &str = match word {
        // What: `Some(text) if !text.is_empty()` binds the non-empty word.
        // Why: Only a non-empty word can name a backend.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (word !== undefined && word !== '') return word;
        // ```
        Some(text) if !text.is_empty() => text,
        // What: `_` covers absent or empty text.
        // Why: Neither names a backend.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`no backend named: ...`);
        // ```
        _ => {
            // What: `GuestBackendChoiceError::of` builds the no-backend
            // refusal from the failure branch.
            // Why: The caller receives the same sentence the TypeScript
            // throws.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(backendChoiceMessage({ kind: 'none' }));
            // ```
            let failure: BackendChoiceFailure = BackendChoiceFailure::NoBackendNamed;
            // What: `return Err(...)` wraps the refusal in the failure
            // variant (the Result constructor).
            // Why: Resolution reports a typed failure rather than throwing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(...);
            // ```
            return Err(GuestBackendChoiceError::of(&failure));
        }
    };
    // What: `kind_of(chosen_word)` looks up the closed enum for the word.
    // Why: A word this package cannot drive is a separate refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isGuestBackendKind(word)) throw new Error(...);
    // ```
    let parsed_kind: Option<GuestBackendKind> = kind_of(chosen_word);
    // What: `match parsed_kind` builds the backend record or the
    // unknown-backend refusal.
    // Why: The refusal names the word and every kind a driver can drive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return GUEST_BACKENDS[word];
    // ```
    match parsed_kind {
        // What: `Some(kind)` binds the parsed backend kind.
        // Why: A known kind builds the backend record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return GUEST_BACKENDS[word];
        // ```
        Some(kind) => {
            // What: `guest_backend_of(kind)` builds the owned record.
            // Why: The caller drives every step of the run on it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return GUEST_BACKENDS[word];
            // ```
            let backend: GuestBackend = guest_backend_of(kind);
            // What: `Ok(backend)` is the success variant of `Result`.
            // Why: Resolution succeeded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return backend;
            // ```
            return Ok(backend);
        }
        // What: `None` is the unknown-backend branch.
        // Why: The refusal names the word the person typed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`unknown backend '${word}': ...`);
        // ```
        None => {
            // What: `BackendChoiceFailure::UnknownBackend` owns a copy of the
            // word just typed.
            // Why: The refusal must name the word after the call returns.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`unknown backend '${word}': ...`);
            // ```
            let failure: BackendChoiceFailure =
                BackendChoiceFailure::UnknownBackend(chosen_word.to_owned());
            // What: `return Err(...)` reports the unknown-backend refusal.
            // Why: Resolution failed with a typed refusal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(...);
            // ```
            return Err(GuestBackendChoiceError::of(&failure));
        }
    }
}

/// What:
///  The backend word a driver's own command line gives,
///  empty when it gives none.
///  `argv: &[String]` borrows the command line words and the result is an
///  owned `String` because a flag scan copies its values.
/// Why:
///  `--backend ovh` after the step is the word this process names its backend with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guestBackendWordOf({ argv }: { argv: readonly string[] }): string {
///   return flagWord({ read: runArguments({ argv }), flag: BACKEND_FLAG, fallback: '' });
/// }
/// ```
pub fn guest_backend_word_of(argv: &[String]) -> String {
    // What: `run_arguments(argv)` scans the step, flag values and bare flags.
    // Why: The backend word uses the same first-occurrence rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = runArguments({ argv });
    // ```
    let read: RunArguments = run_arguments(argv);
    // What: `flag_word(&read, BACKEND_FLAG_WORD, "")` borrows the scan and returns
    // the backend word or empty text.
    // Why: A line that names no backend yields empty text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return flagWord({ read, flag: BACKEND_FLAG, fallback: '' });
    // ```
    return flag_word(&read, BACKEND_FLAG_WORD, "");
}
