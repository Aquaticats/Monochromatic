//! Options and account wrapping for one rented machine call.

/// Import the guest backend record whose word is stripped before the call's own words are read.
use crate::guest_options_backend::GuestBackend;
/// Import the rented machine refusal type a bad command line answers with.
use crate::remote_machine_error::RentedMachineError;
/// Import the account name a machine's commands are wrapped to run as.
use crate::remote_machine_layout::RENTED_MACHINE_ACCOUNT;
/// Import the reader that validates a round's prefix word.
use crate::remote_machine_machines_of_a_round::prefix_of_the_round_word;
/// Import the borrowed path type the default log folder is built from.
use std::path::Path;

/// What one command line asks for:
/// an action or destroy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RentedStep {
    /// The wrapper's check action.
    Check,
    /// The Clippy lint action run under the locked toolchain.
    Clippy,
    /// The full nextest test action.
    Test,
    /// The test action limited to one already built test binary.
    TestBinary,
    /// End the round's machines instead of running an action.
    Destroy,
}

/// Reads and prints a step's word and decides whether it takes name filters and which action it runs.
impl RentedStep {
    /// The step's word on the command line.
    pub fn as_str(self) -> &'static str {
        return match self {
            RentedStep::Check => "check",
            RentedStep::Clippy => "clippy",
            RentedStep::Test => "test",
            RentedStep::TestBinary => "test-binary",
            RentedStep::Destroy => "destroy",
        };
    }

    /// Read one accepted step word,
    /// or nothing.
    pub fn parse(word: &str) -> Option<RentedStep> {
        return match word {
            "check" => Some(RentedStep::Check),
            "clippy" => Some(RentedStep::Clippy),
            "test" => Some(RentedStep::Test),
            "test-binary" => Some(RentedStep::TestBinary),
            "destroy" => Some(RentedStep::Destroy),
            _ => None,
        };
    }

    /// Whether this step takes test-name filters after the machine name.
    pub fn takes_filters(self) -> bool {
        return matches!(self, RentedStep::Test | RentedStep::TestBinary);
    }

    /// The action behind this step,
    /// absent for destroy.
    pub fn action(self) -> Option<crate::remote_machine_action_words::RentedAction> {
        return match self {
            RentedStep::Check => Some(crate::remote_machine_action_words::RentedAction::Check),
            RentedStep::Clippy => Some(crate::remote_machine_action_words::RentedAction::Clippy),
            RentedStep::Test => Some(crate::remote_machine_action_words::RentedAction::Test),
            RentedStep::TestBinary => {
                Some(crate::remote_machine_action_words::RentedAction::TestBinary)
            }
            RentedStep::Destroy => None,
        };
    }
}

/// Every step word a round's command line accepts.
pub const RENTED_STEPS: [&str; 5] = ["check", "clippy", "test", "test-binary", "destroy"];

/// Milliseconds one action's own script may take inside the machine.
pub const ACTION_TIMEOUT_MS: i64 = 2_400_000;

/// What one command line asks for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RentedOptions {
    /// Which step the command line asks for.
    pub step: RentedStep,
    /// The machine name the command line names,
    /// empty when destroy takes `--all`.
    pub name: String,
    /// The words after the machine name that filter the tests,
    /// empty for steps that take none.
    pub filter_words: Vec<String>,
    /// Whether destroy takes every machine of the prefix instead of a named one.
    pub all: bool,
    /// The round's prefix,
    /// with its hyphen,
    /// when `--prefix` named one.
    pub prefix: Option<String>,
}

/// The host log folder a call writes to.
pub fn default_log_dir() -> String {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let parent: &Path = manifest.parent().expect("package parent exists");
    return parent
        .join("cli/target/rented-machine-logs")
        .to_string_lossy()
        .into_owned();
}

/// The repository root four folders below the TypeScript bin folder.
pub fn worktree_root() -> String {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root: &Path = manifest
        .ancestors()
        .nth(3)
        .expect("repo root is three parents above the sidecar");
    return root.to_string_lossy().into_owned();
}

/// What:
///  `fn without_the_backend_word` answers the argument words with the `--backend` word and the value after it dropped.
/// Why:
///  the backend word is read separately,
///  so the words handed to the backend's own command must not repeat it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutTheBackendWord(words: string[]): string[] { const at = words.indexOf('--backend'); return at < 0 ? words : [...words.slice(0, at), ...words.slice(at + 2)]; }
/// ```
fn without_the_backend_word(words: &[String]) -> Vec<String> {
    let Some(at) = words.iter().position(|word| return word == "--backend") else {
        return words.to_vec();
    };
    let mut kept: Vec<String> = words[..at].to_vec();
    let after: usize = at.saturating_add(2);
    if after < words.len() {
        kept.extend(words[after..].iter().cloned());
    }
    return kept;
}

/// Take one flag and the value after it from the words.
fn take_flag_value(
    words: &mut Vec<String>,
    flag: &str,
) -> Result<Option<String>, RentedMachineError> {
    let Some(at) = words.iter().position(|word| return word == flag) else {
        return Ok(None);
    };
    let Some(value) = words.get(at.saturating_add(1)).cloned() else {
        return Err(RentedMachineError::new(format!(
            "{flag} needs a value after it"
        )));
    };
    let removed: std::vec::Drain<'_, String> = words.drain(at..at.saturating_add(2));
    drop(removed);
    if words.iter().any(|word| return word == flag) {
        return Err(RentedMachineError::new(format!(
            "{flag} was given twice, and one call names one prefix"
        )));
    }
    return Ok(Some(value));
}

/// Read one command line into the action,
/// machine name and filter words.
pub fn rented_options_of(argv: &[String]) -> Result<RentedOptions, RentedMachineError> {
    let step_word: &str = argv.first().map(String::as_str).unwrap_or("");
    let Some(step) = RentedStep::parse(step_word) else {
        return Err(RentedMachineError::new(format!(
            "'{step_word}' is no action: a rented machine runs check, clippy, test, test-binary or destroy, and the machine's name follows it"
        )));
    };
    let after_step: &[String] = if argv.is_empty() { &[] } else { &argv[1..] };
    let mut positionals: Vec<String> = without_the_backend_word(after_step);
    let mut all: bool = false;
    let mut prefix: Option<String> = None;
    if step == RentedStep::Destroy {
        all = positionals.iter().any(|word| return word == "--all");
        positionals.retain(|word| return word != "--all");
        let given_prefix: Option<String> = take_flag_value(&mut positionals, "--prefix")?;
        if let Some(word) = given_prefix {
            prefix = Some(prefix_of_the_round_word(word.as_str())?);
        }
        if all {
            if !positionals.is_empty() {
                let quoted: Vec<String> = positionals
                    .iter()
                    .map(|word| return format!("'{word}'"))
                    .collect();
                return Err(RentedMachineError::new(format!(
                    "destroy --all takes no machine's name, and this call gave {}",
                    quoted.join(", ")
                )));
            }
            let Some(_named_prefix) = prefix.as_deref() else {
                return Err(RentedMachineError::new(String::from(
                    "destroy --all needs the round's prefix: give '--prefix <the round's two letters>' so it ends every machine of that prefix",
                )));
            };
            return Ok(RentedOptions {
                step,
                name: String::new(),
                filter_words: Vec::new(),
                all,
                prefix,
            });
        }
        if prefix.is_some() {
            return Err(RentedMachineError::new(String::from(
                "destroy with a machine's name reads the round's prefix from that name, so it takes no --prefix: give the machine's name alone, or give --all with --prefix to end every machine of a prefix",
            )));
        }
    }
    let name: String = positionals.first().cloned().unwrap_or_default();
    if name.is_empty() {
        if step == RentedStep::Destroy {
            return Err(RentedMachineError::new(String::from(
                "no machine named: give the machine after destroy, as 'native:rented:destroy -- <machine>' does, or give --all with --prefix to end every machine of a prefix",
            )));
        }
        return Err(RentedMachineError::new(format!(
            "no machine named: give the machine after the action, as 'native:rented:{} -- <machine>' does",
            step.as_str()
        )));
    }
    let after_name: Vec<String> = if positionals.len() > 1 {
        positionals[1..].to_vec()
    } else {
        Vec::new()
    };
    if !step.takes_filters() && !after_name.is_empty() {
        let quoted: Vec<String> = after_name
            .iter()
            .map(|word| return format!("'{word}'"))
            .collect();
        return Err(RentedMachineError::new(format!(
            "{} takes no words after the machine's name, and this call gave {}",
            step.as_str(),
            quoted.join(", ")
        )));
    }
    return Ok(RentedOptions {
        step,
        name,
        filter_words: after_name,
        all,
        prefix,
    });
}

/// Wrap a backend so its commands reach the machine as the account.
pub fn as_the_account(backend: &GuestBackend) -> GuestBackend {
    let mut account_words: Vec<String> = backend.root_words.clone();
    account_words.push(String::from("runuser"));
    account_words.push(String::from("--user"));
    account_words.push(String::from(RENTED_MACHINE_ACCOUNT));
    account_words.push(String::from("--"));
    let mut wrapped: GuestBackend = backend.clone();
    if backend.commands_run_as_root == Some(true) {
        wrapped.action_words = Some(account_words);
        return wrapped;
    }
    wrapped.root_words = account_words;
    return wrapped;
}
