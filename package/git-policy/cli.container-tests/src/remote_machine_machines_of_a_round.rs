//! Prefix checks and printed sentences for one round's machines.

/// Import the rented machine refusal type a name without a round prefix answers with.
use crate::remote_machine_error::RentedMachineError;
/// Import the builder of a person's delete command so a refusal can tell how to remove the machine it names.
use crate::remote_machine_interrupt_notice::delete_request_of;

/// How many lowercase ASCII letters a round's prefix holds,
/// the two letters in front of the hyphen.
const PREFIX_LETTER_COUNT: usize = 2;
/// The hyphen that ends a round's prefix and separates it from the machine's own part.
const PREFIX_END: &str = "-";

/// Whether one character is a lowercase ASCII letter.
pub fn is_a_lower_case_letter(character: &str) -> bool {
    if character.chars().count() != 1 {
        return false;
    }
    let Some(found) = character.chars().next() else {
        return false;
    };
    return found.is_ascii_lowercase();
}

/// The first three characters of a machine's name,
/// as the round's prefix.
pub fn prefix_of_the_machines_name(name: &str) -> Result<String, RentedMachineError> {
    let characters: Vec<char> = name.chars().collect();
    let letters: String = characters.iter().take(PREFIX_LETTER_COUNT).collect();
    let end: String = characters
        .get(PREFIX_LETTER_COUNT)
        .map(|character| return character.to_string())
        .unwrap_or_default();
    let letters_ok: bool = letters.chars().count() == PREFIX_LETTER_COUNT
        && is_a_lower_case_letter(&letters.chars().take(1).collect::<String>())
        && is_a_lower_case_letter(&letters.chars().skip(1).take(1).collect::<String>());
    if !(letters_ok && end == PREFIX_END) {
        return Err(RentedMachineError::new(format!(
            "'{name}' does not begin with two lowercase Latin letters and a hyphen, which is the prefix a round names every machine it rents with, so this call cannot tell which machines are the round's and reached no provider: name the machine with two lowercase Latin letters, the hyphen after them, and the machine's own part, as a round names every machine it rents."
        )));
    }
    return Ok(format!("{letters}{PREFIX_END}"));
}

/// The two lowercase letters and the hyphen of a round's prefix word,
/// accepting the word with or without its hyphen.
pub fn prefix_of_the_round_word(word: &str) -> Result<String, RentedMachineError> {
    let characters: Vec<char> = word.chars().collect();
    let first: Option<&char> = characters.first();
    let second: Option<&char> = characters.get(1);
    let two_letters: bool = characters.len() == 2
        && first.is_some_and(|character| return is_a_lower_case_letter(&character.to_string()))
        && second.is_some_and(|character| return is_a_lower_case_letter(&character.to_string()));
    let two_letters_and_hyphen: bool = characters.len() == 3
        && matches!(characters.get(2), Some('-'))
        && first.is_some_and(|character| return is_a_lower_case_letter(&character.to_string()))
        && second.is_some_and(|character| return is_a_lower_case_letter(&character.to_string()));
    if two_letters || two_letters_and_hyphen {
        let letters: String = characters.iter().take(PREFIX_LETTER_COUNT).collect();
        return Ok(format!("{letters}{PREFIX_END}"));
    }
    return Err(RentedMachineError::new(format!(
        "'{word}' is not two lowercase Latin letters, which is the whole of the prefix every machine of a round begins, with the hyphen after them if the call gives one; a longer word bounds nothing, because every machine of a round is matched by those two letters and the hyphen after them, and a name outside it belongs to another round, so this call reached no provider: give the round's own two letters"
    )));
}

/// Every listed name other than this call's own machine.
pub fn machines_of_the_prefix_other_than(
    names: &[String],
    name: &str,
) -> Vec<String> {
    return names
        .iter()
        .filter(|candidate| return candidate.as_str() != name)
        .cloned()
        .collect();
}

/// What:
///  `fn delete_lines_of` spells one delete command per machine name and joins them with commas.
/// Why:
///  a refusal that names several standing machines tells the person how to delete each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteLinesOf(names: string[], removeWords: string[]): string { return names.map(...).join(', '); }
/// ```
fn delete_lines_of(
    names: &[String],
    remove_words: &[String],
) -> String {
    let lines: Vec<String> = names
        .iter()
        .map(|name| return delete_request_of(name, remove_words))
        .collect();
    return lines.join(", ");
}

/// What:
///  `fn quoted_names_of` wraps each machine name in single quotes and joins them with commas.
/// Why:
///  a refusal sentence names the standing machines as a list the person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotedNamesOf(names: string[]): string { return names.map((name) => `'${name}'`).join(', '); }
/// ```
fn quoted_names_of(names: &[String]) -> String {
    let quoted: Vec<String> = names
        .iter()
        .map(|name| return format!("'{name}'"))
        .collect();
    return quoted.join(", ");
}

/// The refusal when another machine of the same round prefix stands.
pub fn refusal_of_a_machine_of_the_prefix_standing(
    names: &[String],
    prefix: &str,
    _remove_words: &[String],
    backend_kind: &str,
) -> String {
    let standing: String = quoted_names_of(names);
    return format!(
        "the round's prefix '{prefix}' on the {backend_kind} backend already holds {standing}, which belongs to another round that is still running, so this call made no machine: give this round a prefix of its own (two other lowercase Latin letters), then wait for that round to end, and run this call again"
    );
}

/// The line a --all destroy prints before ending every machine of the prefix,
/// naming the machines whose round still answers.
pub fn line_of_ending_every_machine_of_the_prefix(
    prefix: &str,
    names: &[String],
    backend_kind: &str,
) -> String {
    if names.is_empty() {
        return format!(
            "git-policy rented machine: --all ends every machine of the prefix '{prefix}' on the {backend_kind} backend, and the listing names none whose round still answers"
        );
    }
    let standing: String = quoted_names_of(names);
    return format!(
        "git-policy rented machine: --all ends every machine of the prefix '{prefix}' on the {backend_kind} backend whose round still answers: {standing}"
    );
}

/// The line a destroy prints before ending one machine.
pub fn line_of_ending_a_machine(
    name: &str,
    prefix: &str,
    backend_kind: &str,
) -> String {
    return format!(
        "git-policy rented machine: ending '{name}' on the {backend_kind} backend, which the prefix '{prefix}' holds"
    );
}

/// The line a named destroy prints for a machine of its round that the listing does not hold.
pub fn line_of_a_machine_of_the_round_already_gone(
    machine: &str,
    round_name: &str,
    prefix: &str,
    backend_kind: &str,
) -> String {
    return format!(
        "git-policy rented machine: '{machine}' of the round '{round_name}' is not on the listing of the prefix '{prefix}' on the {backend_kind} backend, so it never was or is already gone and counts as done"
    );
}

/// The line a named destroy prints when a step of one machine of the round failed.
pub fn line_of_a_machine_of_the_round_that_failed_to_end(
    name: &str,
    reason: &str,
    backend_kind: &str,
) -> String {
    return format!(
        "git-policy rented machine: ending '{name}' on the {backend_kind} backend failed and said: {reason}; this call goes on to the names of the round after it and ends nonzero, and the listing it reads after them says which machines of the round stand and the command that ends each"
    );
}

/// The line a named destroy prints while machines of its round still stand.
pub fn line_of_machines_of_the_round_still_standing(
    round_name: &str,
    prefix: &str,
    standing: &[String],
    ended: usize,
    remove_words: &[String],
    backend_kind: &str,
) -> String {
    let count: usize = standing.len();
    let standing_word: &str = if count == 1 { "machine" } else { "machines" };
    let pronoun: &str = if count == 1 { "it" } else { "them" };
    return format!(
        "git-policy rented machine: on the {backend_kind} backend the round '{round_name}' of the prefix '{prefix}' still holds {count} {standing_word} after {ended} ended, and each one bills by the second: end {pronoun} with: {}",
        delete_lines_of(standing, remove_words)
    );
}

/// The last line a named destroy prints when none of the round's machines is left.
pub fn line_of_nothing_of_the_round_left(
    round_name: &str,
    prefix: &str,
    ended: usize,
    backend_kind: &str,
) -> String {
    return format!(
        "git-policy rented machine: nothing of the round '{round_name}' of the prefix '{prefix}' is left standing on the {backend_kind} backend: {ended} ended, and the listing read again named none of its machines"
    );
}

/// The last line a named destroy prints when a failed step left none of the round's machines behind.
pub fn line_of_nothing_of_the_round_left_after_a_step_that_failed(
    round_name: &str,
    prefix: &str,
    failed_names: &[String],
    ended: usize,
    backend_kind: &str,
) -> String {
    let names: String = quoted_names_of(failed_names);
    let failed_count: usize = failed_names.len();
    let step_word: &str = if failed_count == 1 { "step" } else { "steps" };
    let gone_words: &str = if failed_count == 1 {
        "so it is gone and that failure is no reason to run this call again"
    } else {
        "so they are gone and those failures are no reason to run this call again"
    };
    return format!(
        "git-policy rented machine: nothing of the round '{round_name}' of the prefix '{prefix}' is left standing on the {backend_kind} backend: the listing read again named none of its machines after {ended} ended, and {failed_count} {step_word} failed for {names}, which the listing no longer names, {gone_words}"
    );
}

/// The line a destroy prints while machines still stand.
pub fn line_of_machines_still_standing(
    prefix: &str,
    standing: &[String],
    ended: usize,
    remove_words: &[String],
    backend_kind: &str,
) -> String {
    let count: usize = standing.len();
    let standing_word: &str = if count == 1 { "machine" } else { "machines" };
    let pronoun: &str = if count == 1 { "it" } else { "them" };
    return format!(
        "git-policy rented machine: on the {backend_kind} backend the round's prefix '{prefix}' still holds {count} {standing_word} after {ended} ended, and each one bills by the second: end {pronoun} with: {}",
        delete_lines_of(standing, remove_words)
    );
}

/// The line a destroy prints when one machine's destroy step failed.
pub fn line_of_a_machine_that_failed_to_end(
    name: &str,
    reason: &str,
    backend_kind: &str,
) -> String {
    return format!(
        "git-policy rented machine: ending '{name}' on the {backend_kind} backend failed and said: {reason}; this call goes on to the names after it and ends nonzero, and the listing it reads after them says which machines of the prefix stand and the command that ends each"
    );
}

/// The last line a destroy prints when the second listing named none.
pub fn line_of_nothing_of_the_prefix_left(
    prefix: &str,
    ended: usize,
    backend_kind: &str,
) -> String {
    return format!(
        "git-policy rented machine: nothing of the prefix '{prefix}' is left standing on the {backend_kind} backend: {ended} ended, and the listing read again named none"
    );
}

/// The last line a destroy prints when a failed step left no machine behind.
pub fn line_of_nothing_left_after_a_step_that_failed(
    prefix: &str,
    failed_names: &[String],
    ended: usize,
    backend_kind: &str,
) -> String {
    let names: String = quoted_names_of(failed_names);
    let failed_count: usize = failed_names.len();
    let step_word: &str = if failed_count == 1 { "step" } else { "steps" };
    let gone_words: &str = if failed_count == 1 {
        "so it is gone and that failure is no reason to run this call again"
    } else {
        "so they are gone and those failures are no reason to run this call again"
    };
    return format!(
        "git-policy rented machine: nothing of the prefix '{prefix}' is left standing on the {backend_kind} backend: the listing read again named none after {ended} ended, and {failed_count} {step_word} failed for {names}, which the listing no longer names, {gone_words}"
    );
}
