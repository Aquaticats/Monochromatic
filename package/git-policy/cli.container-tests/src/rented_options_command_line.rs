//! What:
//!  The parser for one rented gate command line and the verdicts on its prefix and machine name.
//! Why:
//!  Every refusal happens before anything reaches a provider,
//!  and the exact sentences are the recorded TypeScript behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateNameVerdict, gatePrefixVerdict, rentedGateOptionsOf } from './native-rented-gate-options.ts';
//! ```

/// What:
///  `RentedMachineError` is the error every option refusal carries.
/// Why:
///  The parser returns one named error type with the exact sentence fixtures record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { RentedMachineError } from './rented_options_rented_machine_error.rs';
/// ```
use crate::rented_options_rented_machine_error::RentedMachineError;

/// What:
///  `RENTED_GATE_STEPS` lists the three step words a rented gate accepts.
/// Why:
///  Any other first word names the default whole-gate step and a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RENTED_GATE_STEPS = ['gate', 'checks', 'destroy'];
/// ```
pub const RENTED_GATE_STEPS: [&str; 3] = ["gate", "checks", "destroy"];
/// What:
///  `DEFAULT_RENTED_GATE_STEP` is the step a line without a step word runs.
/// Why:
///  A line with only a machine name runs the whole gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEFAULT_RENTED_GATE_STEP = 'gate';
/// ```
pub const DEFAULT_RENTED_GATE_STEP: &str = "gate";
/// What:
///  `DEFAULT_CHECKS_DEADLINE_SECONDS` is the deadline when the line names none.
/// Why:
///  The checks compile Rust on a machine that holds no build yet.
///  On a rented machine with four processors `lint.types` took 1,126 seconds beside the tests on 2026-12-22,
///  and the tests were still compiling after 1,434.
///  2,700 seconds leave room above that,
///  and below the hour a whole checks call may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const DEFAULT_CHECKS_DEADLINE_SECONDS = 2700;
/// ```
pub const DEFAULT_CHECKS_DEADLINE_SECONDS: u64 = 2_700;
/// What:
///  `BACKEND_WORD` is the flag whose value is removed without being read.
/// Why:
///  The backend resolver reads `--backend` from the whole command line elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BACKEND_WORD = '--backend';
/// ```
const BACKEND_WORD: &str = "--backend";
/// What:
///  `FLAVOR_WORD` is the flag that names a provider catalogue size.
/// Why:
///  It is removed from the words and carried as an optional flavor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FLAVOR_WORD = '--flavor';
/// ```
const FLAVOR_WORD: &str = "--flavor";
/// What:
///  `PREFIX_WORD` is the flag that names the round's two-letter machine prefix.
/// Why:
///  Every gate call must give it and may give it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREFIX_WORD = '--prefix';
/// ```
const PREFIX_WORD: &str = "--prefix";
/// What:
///  `CHECKS_DEADLINE_WORD` is the flag that gives each check's deadline in seconds.
/// Why:
///  The line may override the default 900 seconds with a positive digit run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKS_DEADLINE_WORD = '--checks-deadline-seconds';
/// ```
const CHECKS_DEADLINE_WORD: &str = "--checks-deadline-seconds";
/// What:
///  `KEEP_MACHINE_WORD` is the bare flag that keeps the call's machine after its work.
/// Why:
///  A caller that will use the machine again at once asks for it with this word,
///  because a rented machine bills until it is destroyed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEEP_MACHINE_WORD = '--keep-machine';
/// ```
const KEEP_MACHINE_WORD: &str = "--keep-machine";
/// What:
///  `ALL_WORD` is the bare flag that selects every machine of the prefix for destroy.
/// Why:
///  A destroy without a name must say so with its own word rather than looking like a forgotten name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALL_WORD = '--all';
/// ```
const ALL_WORD: &str = "--all";

/// What:
///  `RentedGateStep` is one of the three accepted step words.
/// Why:
///  A typed step avoids carrying arbitrary text that a later step match would ignore.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RentedGateStep = 'gate' | 'checks' | 'destroy';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RentedGateStep {
    /// What:
    ///  `Gate` runs the whole gate and its machine.
    /// Why:
    ///  It is the default when no step word is given.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'gate';
    /// ```
    Gate,
    /// What:
    ///  `Checks` runs the checks on a standing machine.
    /// Why:
    ///  It starts no gate and reads none of another run's report.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'checks';
    /// ```
    Checks,
    /// What:
    ///  `Destroy` ends the machines of the round's prefix.
    /// Why:
    ///  It knows the round from the machine's prefix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'destroy';
    /// ```
    Destroy,
}

/// What:
///  `impl RentedGateStep` gives a parsed step word its printed text back.
/// Why:
///  the parser removes a step word from the line and later prints the step it decided on,
///  so both use the same word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RentedGateStep { asString() { ... } }
/// ```
impl RentedGateStep {
    /// What:
    ///  `as_str` returns the step word as printed.
    /// Why:
    ///  Refusal advice and fixture records use the same word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// step;
    /// ```
    pub fn as_str(self) -> &'static str {
        return match self {
            Self::Gate => "gate",
            Self::Checks => "checks",
            Self::Destroy => "destroy",
        };
    }

    /// What:
    ///  `from_word` returns a step for exactly the three accepted words.
    /// Why:
    ///  The parser treats every other word as a machine name for the default step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// RENTED_GATE_STEPS.includes(word);
    /// ```
    fn from_word(word: &str) -> Option<Self> {
        for step in [Self::Gate, Self::Checks, Self::Destroy] {
            if step.as_str() == word {
                return Some(step);
            }
        }
        return None;
    }
}

/// What:
///  `RentedGateOptions` is the parsed step,
///  machine name,
///  optional flavor,
///  checks deadline and whether the machine is kept.
/// Why:
///  Every caller reads one typed record instead of indexing a raw argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RentedGateOptions = { readonly step: RentedGateStep; readonly name: string; readonly flavor?: string; readonly checksDeadlineSeconds: number };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct RentedGateOptions {
    /// What:
    ///  `step` is the step the command line runs.
    /// Why:
    ///  It decides whether the call makes,
    ///  checks or destroys a machine.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly step: RentedGateStep;
    /// ```
    pub step: RentedGateStep,
    /// What:
    ///  `name: String` is the machine name the call names.
    /// Why:
    ///  It must begin with the round's validated prefix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly name: string;
    /// ```
    pub name: String,
    /// What:
    ///  `flavor: Option<String>` is the catalogue size the line named,
    ///  if any.
    /// Why:
    ///  An absent flavor lets the provider default or environment choose the size.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly flavor?: string;
    /// ```
    pub flavor: Option<String>,
    /// What:
    ///  `checks_deadline_seconds: f64` is the parsed deadline in seconds.
    /// Why:
    ///  JavaScript stores the result of `Number(text)` as binary64,
    ///  and the fixtures include values above the safe-integer range.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly checksDeadlineSeconds: number;
    /// ```
    pub checks_deadline_seconds: f64,
    /// What:
    ///  `keep_machine: bool` records whether the line carried `--keep-machine`.
    /// Why:
    ///  A kept machine stays after the call for a caller that will use it again at once,
    ///  while a call without it destroys its machine as soon as its logs are on this machine.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly keepMachine: boolean;
    /// ```
    pub keep_machine: bool,
    /// What:
    ///  `all: bool` records whether destroy carried `--all`.
    /// Why:
    ///  Without a name destroy ends every machine of the prefix only when told so,
    ///  and never by matching a prefix for a named machine.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly all: boolean;
    /// ```
    pub all: bool,
    /// What:
    ///  `prefix: String` is the round's prefix with its hyphen,
    ///  as the call gave it.
    /// Why:
    ///  `destroy --all` ends the machines of this prefix and no named round.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly prefix: string;
    /// ```
    pub prefix: String,
}

/// What:
///  `WordVerdict` is either an allowed word or a refusal sentence.
/// Why:
///  The prefix and name verdicts are returned as data and tests inspect the refused sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WordVerdict = { readonly kind: 'allowed' } | { readonly kind: 'refused'; readonly problem: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WordVerdict {
    /// What:
    ///  `Allowed` marks a word the call may use.
    /// Why:
    ///  The parser continues with the word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'allowed' };
    /// ```
    Allowed,
    /// What:
    ///  `Refused` carries the sentence the refusal prints.
    /// Why:
    ///  The parser throws that sentence in a `RentedMachineError`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'refused'; problem: string };
    /// ```
    Refused {
        /// What:
        ///  `problem: String` is the exact sentence naming the refused word.
        /// Why:
        ///  Tests and the command both print it.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly problem: string;
        /// ```
        problem: String,
    },
}

/// What:
///  `is_lower_case_latin_letter` reports whether one character lies between ASCII `a` and `z`.
/// Why:
///  A round's prefix is exactly two lowercase Latin letters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// character.length === 1 && character >= 'a' && character <= 'z';
/// ```
fn is_lower_case_latin_letter(character: char) -> bool {
    return character.is_ascii_lowercase();
}

/// What:
///  `gate_name_verdict` checks that a machine name begins with the round's prefix.
/// Why:
///  A name outside the prefix belongs to another round and must be refused before a provider is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateNameVerdict({ name, prefix }) {
///   if (name.startsWith(prefix)) return { kind: 'allowed' };
///   return { kind: 'refused', problem: `'${name}' does not begin with this round's prefix '${prefix}', so it is no machine of this round: a standing machine is matched to its round by that prefix, and a name outside it belongs to another round.` };
/// }
/// ```
pub fn gate_name_verdict(
    name: &str,
    prefix: &str,
) -> WordVerdict {
    if name.starts_with(prefix) {
        return WordVerdict::Allowed;
    }
    return WordVerdict::Refused {
        problem: format!(
            "'{name}' does not begin with this round's prefix '{prefix}', so it is no machine of this round: a standing machine is matched to its round by that prefix, and a name outside it belongs to another round."
        ),
    };
}

/// What:
///  `gate_prefix_verdict` checks that a prefix is two lowercase Latin letters with an optional trailing hyphen.
/// Why:
///  A longer word bounds no machine because the destroy ends every machine of the first two letters and hyphen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gatePrefixVerdict({ prefix }) {
///   const letters = prefix.slice(0, 2);
///   const namesA = (prefix.length === 2 || (prefix.length === 3 && prefix.charAt(2) === '-')) && isALowerCaseLetter(letters.charAt(0)) && isALowerCaseLetter(letters.charAt(1));
///   if (namesA) return { kind: 'allowed' };
///   return { kind: 'refused', problem: `'${prefix}' is not two lowercase Latin letters, ...` };
/// }
/// ```
pub fn gate_prefix_verdict(prefix: &str) -> WordVerdict {
    // What: `chars().collect::<Vec<char>>()` copies the prefix's Unicode scalar values for positional checks.
    // Why:  the TypeScript reads characters at positions zero, one and two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const letters = [...prefix];
    // ```
    let characters: Vec<char> = prefix.chars().collect();
    // What: `characters.first()` borrows the first character when the prefix has one.
    // Why:  an empty prefix is refused without indexing outside the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = prefix.charAt(0);
    // ```
    let first: Option<&char> = characters.first();
    // What: `characters.get(1)` borrows the second character when present.
    // Why:  the round's letters occupy the first two positions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = prefix.charAt(1);
    // ```
    let second: Option<&char> = characters.get(1);
    let two_letters: bool = characters.len() == 2
        && first.is_some_and(|character| return is_lower_case_latin_letter(*character))
        && second.is_some_and(|character| return is_lower_case_latin_letter(*character));
    let two_letters_and_hyphen: bool = characters.len() == 3
        && matches!(characters.get(2), Some('-'))
        && first.is_some_and(|character| return is_lower_case_latin_letter(*character))
        && second.is_some_and(|character| return is_lower_case_latin_letter(*character));
    if two_letters || two_letters_and_hyphen {
        return WordVerdict::Allowed;
    }
    return WordVerdict::Refused {
        problem: format!(
            "'{prefix}' is not two lowercase Latin letters, which is the whole of the prefix every machine of a round begins, with the hyphen after them if the call gives one; a longer word bounds nothing, because every machine of a round is matched by those two letters and the hyphen after them, and a name outside it belongs to another round, so this call reached no provider: give the round's own two letters"
        ),
    };
}

/// What:
///  `NamedValue` records whether a flag was present and what value followed it.
/// Why:
///  An absent optional flag is different from a flag given empty text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedValue = { readonly kind: 'named'; readonly value: string } | { readonly kind: 'absent' };
/// ```
enum NamedValue {
    /// What:
    ///  `Named` holds the value that followed the flag.
    /// Why:
    ///  A flavor or deadline has to keep empty text distinct from absence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'named'; value: string };
    /// ```
    Named {
        /// What:
        ///  `value: String` is the word after the flag.
        /// Why:
        ///  the parser may carry empty text as a named value.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly value: string;
        /// ```
        value: String,
    },
    /// What:
    ///  `Absent` marks a flag the line did not give.
    /// Why:
    ///  optional shields defaults apply only when the flag is absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'absent' };
    /// ```
    Absent,
}

/// What:
///  `take_flag_value` removes the first occurrence of a flag and the word after it.
/// Why:
///  The option parser takes flags from anywhere in the line before reading positionals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeFlagValue({ words, flag }) {
///   const at = words.indexOf(flag);
///   if (at === -1) return { kind: 'absent' };
///   const value = words[at + 1];
///   if (value === undefined) throw new RentedMachineError(`${flag} needs a value after it`);
///   words.splice(at, 2);
///   return { kind: 'named', value };
/// }
/// ```
fn take_flag_value(
    words: &mut Vec<String>,
    flag: &str,
) -> Result<NamedValue, RentedMachineError> {
    let mut at: Option<usize> = None;
    for (index, word) in words.iter().enumerate() {
        if word == flag {
            at = Some(index);
            break;
        }
    }
    let Some(flag_at) = at else {
        return Ok(NamedValue::Absent);
    };
    let value_at: usize = flag_at + 1;
    let value: Option<String> = words.get(value_at).cloned();
    let Some(taken) = value else {
        return Err(RentedMachineError::new(format!(
            "{flag} needs a value after it"
        )));
    };
    // What: `words.drain(flag_at..flag_at + 2)` removes the flag and its value together.
    // Why:  the remaining words become step and machine positionals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.splice(at, 2);
    // ```
    let _removed: std::vec::Drain<'_, String> = words.drain(flag_at..flag_at + 2);
    return Ok(NamedValue::Named {
        value: taken,
    });
}

/// What:
///  `is_whole_seconds` checks a positive decimal digit run with no leading zero.
/// Why:
///  A deadline of zero or a word with any non-digit character is refused before the checks start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWholeSeconds(word: string): boolean {
///   const [first] = word;
///   if (first === undefined || first < '1') return false;
///   return [...word].every((c) => c >= '0' && c <= '9');
/// }
/// ```
fn is_whole_seconds(word: &str) -> bool {
    let Some(first) = word.chars().next() else {
        return false;
    };
    if first < '1' {
        return false;
    }
    for character in word.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// What:
///  `quoted_words_of` renders each excess word in single quotes separated by commas.
/// Why:
///  The refusal names every word after the machine name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rest.map((word) => `'${word}'`).join(', ');
/// ```
fn quoted_words_of(words: &[String]) -> String {
    let mut quoted: Vec<String> = Vec::new();
    for word in words {
        quoted.push(format!("'{word}'"));
    }
    return quoted.join(", ");
}

/// What:
///  `rented_gate_options_of` reads one command line into step,
///  name,
///  optional flavor and deadline.
/// Why:
///  Every refusal is decided here before any provider or machine is reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rentedGateOptionsOf({ argv }) { /* take flags, validate prefix, name, deadline */ }
/// ```
pub fn rented_gate_options_of(argv: &[String]) -> Result<RentedGateOptions, RentedMachineError> {
    let mut words: Vec<String> = argv.to_vec();
    // What: `keep_machine` is true when any positional or flag scan word is `--keep-machine`.
    // Why:  the bare flag asks the call to keep its machine and carries no value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keepMachine = words.includes('--keep-machine');
    // ```
    let keep_machine: bool = words.iter().any(|word| return word == KEEP_MACHINE_WORD);
    // What: `all` is true when the line carries `--all`.
    // Why:  the flag replaces the machine's name for destroy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const all = words.includes('--all');
    // ```
    let all: bool = words.iter().any(|word| return word == ALL_WORD);
    // What: `.retain(...)` removes every `--keep-machine` and `--all` word from the list.
    // Why:  the remaining words are the flags with values, step and machine name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words = words.filter((word) => word !== '--keep-machine' && word !== '--all');
    // ```
    words.retain(|word| return word != KEEP_MACHINE_WORD && word != ALL_WORD);
    let prefix: NamedValue = take_flag_value(&mut words, PREFIX_WORD)?;
    let flavor: NamedValue = take_flag_value(&mut words, FLAVOR_WORD)?;
    let deadline: NamedValue = take_flag_value(&mut words, CHECKS_DEADLINE_WORD)?;
    for word in &words {
        if word == PREFIX_WORD {
            return Err(RentedMachineError::new(format!(
                "{PREFIX_WORD} was given twice, and one call names one prefix"
            )));
        }
    }
    let mut backend_at: Option<usize> = None;
    for (index, word) in words.iter().enumerate() {
        if word == BACKEND_WORD {
            backend_at = Some(index);
            break;
        }
    }
    if let Some(flag_at) = backend_at {
        if words.get(flag_at + 1).is_none() {
            return Err(RentedMachineError::new(format!(
                "{BACKEND_WORD} needs a value after it"
            )));
        }
        // What: `words.drain(flag_at..flag_at + 2)` removes the backend flag and its value.
        // Why:  the backend resolver reads them from the whole command line elsewhere.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // words.splice(backendAt, 2);
        // ```
        let _removed: std::vec::Drain<'_, String> = words.drain(flag_at..flag_at + 2);
    }
    let first_word: String = match words.first() {
        Some(word) => word.clone(),
        None => String::new(),
    };
    let step_opt: Option<RentedGateStep> = RentedGateStep::from_word(&first_word);
    let names_a_step: bool = step_opt.is_some();
    let step: RentedGateStep = match step_opt {
        Some(found) => found,
        None => RentedGateStep::Gate,
    };
    let positionals: &[String] = if names_a_step {
        match words.get(1..) {
            Some(rest) => rest,
            None => &[],
        }
    } else {
        &words
    };
    let name: String = match positionals.first() {
        Some(word) => word.clone(),
        None => String::new(),
    };
    let rest: &[String] = if positionals.is_empty() {
        &[]
    } else {
        &positionals[1..]
    };
    let step_words: String = RENTED_GATE_STEPS.join("|");
    let prefix_advice: String = format!(
        "give the round's own prefix with '{PREFIX_WORD} <the round's two letters>', as 'native:rented:gate -- {PREFIX_WORD} <the round's two letters> [{step_words}] <machine>' does, because a standing machine is matched to its round by the two lowercase Latin letters its name begins and the hyphen after them, and a name outside it belongs to another round"
    );
    let NamedValue::Named {
        value: given_prefix,
    } = prefix
    else {
        return Err(RentedMachineError::new(format!(
            "no machine-name prefix given: {prefix_advice}"
        )));
    };
    if given_prefix.is_empty() {
        return Err(RentedMachineError::new(format!(
            "the machine-name prefix this call gave is empty text: {prefix_advice}"
        )));
    }
    let prefix_verdict: WordVerdict = gate_prefix_verdict(&given_prefix);
    if let WordVerdict::Refused {
        problem,
    } = prefix_verdict
    {
        return Err(RentedMachineError::new(problem));
    }
    let prefix_text: String = given_prefix.chars().take(2).collect();
    let normalized_prefix: String = format!("{prefix_text}-");
    if all && step != RentedGateStep::Destroy {
        return Err(RentedMachineError::new(format!(
            "{ALL_WORD} applies only to destroy: it ends every machine of the round's prefix instead of the one machine named"
        )));
    }
    if step == RentedGateStep::Destroy && all {
        if !positionals.is_empty() {
            return Err(RentedMachineError::new(format!(
                "destroy --all takes no machine's name, and this call gave {}",
                quoted_words_of(positionals),
            )));
        }
    } else {
        if name.is_empty() {
            let all_advice: String = if step == RentedGateStep::Destroy {
                format!(", or give {ALL_WORD} to destroy every machine of the prefix")
            } else {
                String::new()
            };
            return Err(RentedMachineError::new(format!(
                "no machine named: give the machine after the step, as 'native:rented:gate -- {PREFIX_WORD} <the round's two letters> [{step_words}] <machine>' does{all_advice}"
            )));
        }
        if !rest.is_empty() {
            return Err(RentedMachineError::new(format!(
                "{} takes one machine and no words after it, and this call gave {}",
                step.as_str(),
                quoted_words_of(rest),
            )));
        }
        let verdict: WordVerdict = gate_name_verdict(&name, &given_prefix);
        if let WordVerdict::Refused {
            problem,
        } = verdict
        {
            return Err(RentedMachineError::new(problem));
        }
    }
    let checks_deadline_seconds: f64 = match deadline {
        NamedValue::Named {
            value,
        } => {
            if !is_whole_seconds(&value) {
                return Err(RentedMachineError::new(format!(
                    "{CHECKS_DEADLINE_WORD} takes a whole number of seconds, and this call gave '{value}'"
                )));
            }
            // What: `value.parse::<f64>()` reads the validated digit run as a JavaScript binary64 number.
            // Why:  the TypeScript returns `Number(deadline.value)` and accepts values beyond safe integers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Number(deadline.value);
            // ```
            match value.parse::<f64>() {
                Ok(number) => number,
                Err(_error) => f64::INFINITY,
            }
        }
        NamedValue::Absent => {
            // What: `DEFAULT_CHECKS_DEADLINE_SECONDS as f64` converts the recorded default into the field's type.
            // Why:  the result field is binary64 like the parsed deadline.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // DEFAULT_CHECKS_DEADLINE_SECONDS;
            // ```
            DEFAULT_CHECKS_DEADLINE_SECONDS as f64
        }
    };
    let flavor_value: Option<String> = match flavor {
        NamedValue::Named {
            value,
        } => Some(value),
        NamedValue::Absent => None,
    };
    return Ok(RentedGateOptions {
        step,
        name: if all { String::new() } else { name },
        flavor: flavor_value,
        checks_deadline_seconds,
        keep_machine,
        all,
        prefix: normalized_prefix,
    });
}

/// What:
///  `impl Display for RentedGateStep` writes the step word through `as_str`.
/// Why:
///  Formatting a step matches TypeScript's `${step}`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${step}`;
/// ```
impl std::fmt::Display for RentedGateStep {
    /// What:
    ///  `fmt` writes the step word.
    /// Why:
    ///  diagnostic and fixture comparisons read formatted steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(step);
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str(self.as_str());
    }
}
