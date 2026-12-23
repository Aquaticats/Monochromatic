//! One guest recipe step started through the injected program runner.

/// Import the guest backend record that spells the recipe step's `mvm` words.
use crate::guest_options_backend::GuestBackend;
/// Import the bound the recipe step runs under,
/// longer than a host command's own bound.
use crate::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;
/// Import the guest driver refusal type a failed or timed-out recipe step answers with.
use crate::guest_options_error::GuestDriverError;
/// Import the recipe request record and the builder of its `mvm` argument words.
use crate::guest_options_recipe_step::{
    GuestRecipeStepRequest, guest_recipe_argument_words,
};
/// Import the failed-step last-lines reader that quotes a refusal's tail.
use crate::guest_script_step_ending::{last_lines, step_text_of, timeout_refusal};
/// Import the existing branch-output mask for machine names, addresses and identifiers.
use crate::remote_branch_mask_text::mask_machine_text;
/// Import the command outcome record the runner answers with.
use crate::release_smoke_running_a_command::CommandOutcome;
/// Import the injectable program runner trait the recipe step runs through.
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;
/// Import the filesystem path type used to find the logs the recipe named.
use std::path::Path;

/// How many letters a project id keeps when it is shortened.
const PROJECT_SHORT_PREFIX_LETTERS: usize = 2;
/// What follows a shortened project id.
const PROJECT_SHORT_SUFFIX: &str = "...";
/// The placeholding word a masked secret becomes.
const MASKED_WORD: &str = "<masked>";
/// How many hyphens a project-id-shaped token carries at least.
const PROJECT_SHAPE_MIN_HYPHENS: usize = 2;
/// How many characters a project-id-shaped token carries at least.
const PROJECT_SHAPE_MIN_LENGTH: usize = 8;
/// How many decimal digits a numeric provider identifier carries at least.
const NUMERIC_IDENTIFIER_MIN_DIGITS: usize = 10;
/// How many hexadecimal digits a long provider identifier carries at least.
const HEX_IDENTIFIER_LENGTH: usize = 32;
/// How many hexadecimal and hyphen characters a hyphenated identifier carries.
const HYPHENATED_IDENTIFIER_LENGTH: usize = 36;
/// How many characters a long opaque provider token carries at least.
const OPAQUE_TOKEN_MIN_LENGTH: usize = 32;
/// The words that introduce a project value in a provider line.
const PROJECT_CONTEXT_WORDS: &[&str] = &["project", "projects", "--project"];
/// The words that introduce an account or login value in a provider line.
const ACCOUNT_CONTEXT_WORDS: &[&str] = &[
    "account",
    "accounts",
    "user",
    "users",
    "login",
    "--account",
    "--user",
    "--login",
];
/// The characters that separate tokens in a provider line.
const TOKEN_SEPARATORS: &[char] = &[
    ' ', '\t', '\n', '\r', '"', '\'', '(', ')', ',', ';', '<', '>', '[', ']', '{', '}',
];

/// Run one recipe step and refuse a nonzero or stopped step.
pub fn run_guest_recipe_step<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    name: &str,
    log_directory: &str,
    step: &str,
    extra_argument_words: &[String],
    backend: &GuestBackend,
) -> Result<(), GuestDriverError> {
    let request: GuestRecipeStepRequest = GuestRecipeStepRequest {
        name: name.to_owned(),
        log_directory: log_directory.to_owned(),
        step: step.to_owned(),
        extra_argument_words: extra_argument_words.to_vec(),
    };
    let args: Vec<String> = guest_recipe_argument_words(&request, backend);
    let outcome: CommandOutcome =
        runner.run_command("node", args.as_slice(), RECIPE_STEP_TIMEOUT_MS);
    let command: String = step_text_of("node", args.as_slice());
    if outcome.timed_out {
        return Err(GuestDriverError::new(refusal_with_tail(
            timeout_refusal(command.as_str(), RECIPE_STEP_TIMEOUT_MS),
            &outcome,
            log_directory,
            name,
        )));
    }
    if outcome.status != 0 {
        return Err(GuestDriverError::new(refusal_with_tail(
            format!("the guest recipe's {step} step exited {}", outcome.status),
            &outcome,
            log_directory,
            name,
        )));
    }
    return Ok(());
}

/// Append the last lines a failed step wrote,
/// preferring the logs the recipe named to the recipe's own stack trace.
fn refusal_with_tail(
    headline: String,
    outcome: &CommandOutcome,
    log_directory: &str,
    name: &str,
) -> String {
    let tail: Vec<String> = failure_tail(outcome, log_directory, name);
    if tail.is_empty() {
        return headline;
    }
    return format!(
        "{headline}, and the last lines it wrote are:\n{}",
        tail.join("\n")
    );
}

/// Collect the masked last lines of the failed command's own output.
fn failure_tail(
    outcome: &CommandOutcome,
    log_directory: &str,
    name: &str,
) -> Vec<String> {
    let combined: String = format!("{}\n{}", outcome.stdout, outcome.stderr);
    let mut masked: Vec<String> = Vec::new();
    for log_name in referenced_log_names(combined.as_str()) {
        let path = Path::new(log_directory).join(log_name.as_str());
        let Ok(written) = std::fs::read_to_string(path) else {
            continue;
        };
        for line in last_lines(written.as_str()) {
            let line_masked: String = mask_step_line(line.as_str(), name);
            if !masked.contains(&line_masked) {
                masked.push(line_masked);
            }
        }
    }
    if !masked.is_empty() {
        return masked;
    }
    let source: &str = if outcome.stderr.trim().is_empty() {
        outcome.stdout.as_str()
    } else {
        outcome.stderr.as_str()
    };
    for line in last_lines(source) {
        masked.push(mask_step_line(line.as_str(), name));
    }
    return masked;
}

/// Find every `see <log>` filename a recipe failure named.
fn referenced_log_names(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut offset: usize = 0;
    while let Some(found) = text[offset..].find("see ") {
        let start: usize = offset + found + "see ".len();
        let mut end: usize = start;
        for character in text[start..].chars() {
            if character.is_whitespace() || ",'\";()[]{}".contains(character) {
                break;
            }
            end += character.len_utf8();
        }
        let candidate: &str = &text[start..end];
        let safe_name: bool = !candidate.is_empty()
            && !candidate.contains('/')
            && !candidate.contains("..")
            && !names.iter().any(|name| return name == candidate);
        if safe_name {
            names.push(candidate.to_owned());
        }
        offset = end.max(offset + found + "see ".len());
    }
    return names;
}

/// Mask one recipe line with the machine's prefix,
/// the provider's sensitive shapes and the step machine's own name.
fn mask_step_line(
    line: &str,
    name: &str,
) -> String {
    let letters: String = name.chars().take(PROJECT_SHORT_PREFIX_LETTERS).collect();
    let without_machine: String = mask_machine_text(line, letters.as_str(), letters.as_str());
    let without_exact_name: String = if name.is_empty() {
        without_machine
    } else {
        without_machine.replace(name, "<machine>")
    };
    return mask_provider_text(without_exact_name.as_str());
}

/// Shorten one project id to its first two letters and an ellipsis.
fn short_project(value: &str) -> String {
    let kept: String = value
        .chars()
        .take(PROJECT_SHORT_PREFIX_LETTERS)
        .collect();
    return format!("{kept}{PROJECT_SHORT_SUFFIX}");
}

/// Mask provider-sensitive words in one line of command output.
fn mask_provider_text(text: &str) -> String {
    let mut output: String = String::new();
    let mut previous_word: String = String::new();
    let mut offset: usize = 0;
    while offset < text.len() {
        let rest: &str = &text[offset..];
        if rest.starts_with("http://") || rest.starts_with("https://") {
            let mut end: usize = offset;
            for character in rest.chars() {
                if TOKEN_SEPARATORS.contains(&character) {
                    break;
                }
                end += character.len_utf8();
            }
            output.push_str(MASKED_WORD);
            offset = end;
            previous_word.clear();
            continue;
        }
        let character: char = rest.chars().next().expect("nonempty rest has a char");
        if TOKEN_SEPARATORS.contains(&character) {
            output.push(character);
            offset += character.len_utf8();
            continue;
        }
        let start: usize = offset;
        while offset < text.len() {
            let next: char = text[offset..].chars().next().expect("offset holds text");
            if TOKEN_SEPARATORS.contains(&next) {
                break;
            }
            offset += next.len_utf8();
        }
        let token: &str = &text[start..offset];
        let masked: String = masked_token(token, previous_word.as_str());
        output.push_str(masked.as_str());
        previous_word = token
            .trim_matches(['.', ',', ';', ':', '!', '?'])
            .to_lowercase();
    }
    return output;
}

/// Mask one separated token according to its shape and the word before it.
fn masked_token(
    token: &str,
    previous_word: &str,
) -> String {
    if let Some((prefix, value)) = token.split_once('=') {
        let lowered: String = prefix.to_lowercase();
        if PROJECT_CONTEXT_WORDS.contains(&lowered.as_str()) {
            return format!("{prefix}={}", short_project(value));
        }
        if ACCOUNT_CONTEXT_WORDS.contains(&lowered.as_str()) {
            return format!("{prefix}={MASKED_WORD}");
        }
    }
    if let Some((prefix, value)) = token.split_once(':')
        && !prefix.is_empty()
        && !prefix
            .chars()
            .any(|character| return character.is_ascii_hexdigit() || character == '.')
    {
        let lowered: String = prefix.to_lowercase();
        if PROJECT_CONTEXT_WORDS.contains(&lowered.as_str()) {
            return format!("{prefix}:{}", short_project(value));
        }
        if ACCOUNT_CONTEXT_WORDS.contains(&lowered.as_str()) {
            return format!("{prefix}:{MASKED_WORD}");
        }
    }
    if PROJECT_CONTEXT_WORDS.contains(&previous_word) {
        return short_project(token.trim_matches(['.', ',', ';', ':', '!', '?']));
    }
    if ACCOUNT_CONTEXT_WORDS.contains(&previous_word) {
        return String::from(MASKED_WORD);
    }
    let trailing: &str = trailing_punctuation(token);
    let core: &str = &token[..token.len() - trailing.len()];
    if core.starts_with("projects/") {
        let rest: &str = &core["projects/".len()..];
        let project_end: usize = rest.find('/').unwrap_or(rest.len());
        let project: &str = &rest[..project_end];
        let remainder: &str = &rest[project_end..];
        return format!(
            "projects/{}{remainder}{trailing}",
            short_project(project)
        );
    }
    if core.starts_with("/home/") || core.starts_with("/Users/") {
        let prefix_length: usize = if core.starts_with("/home/") { 6 } else { 7 };
        let (prefix, rest): (&str, &str) = core.split_at(prefix_length);
        let account_end: usize = rest.find('/').unwrap_or(rest.len());
        let remainder: &str = &rest[account_end..];
        return format!("{prefix}{MASKED_WORD}{remainder}{trailing}");
    }
    if core.contains('@') {
        return String::from(MASKED_WORD);
    }
    if looks_like_ipv4(core) || looks_like_ipv6(core) || looks_like_identifier(core) {
        return format!("{MASKED_WORD}{trailing}");
    }
    if looks_like_project(core) {
        return format!("{}{trailing}", short_project(core));
    }
    return token.to_owned();
}

/// The trailing sentence punctuation of one token.
fn trailing_punctuation(token: &str) -> &str {
    let core_end: usize = token
        .trim_end_matches(['.', ',', ';', ':', '!', '?'])
        .len();
    return &token[core_end..];
}

/// Whether one token has four decimal groups of an IPv4 address.
fn looks_like_ipv4(token: &str) -> bool {
    let groups: Vec<&str> = token.split('.').collect();
    if groups.len() != 4 {
        return false;
    }
    return groups.iter().all(|group| {
        !group.is_empty()
            && group.len() <= 3
            && group
                .chars()
                .all(|character| return character.is_ascii_digit())
    });
}

/// Whether one token looks like an IPv6 address and not a clock time.
fn looks_like_ipv6(token: &str) -> bool {
    if !token.chars().all(|character| {
        return character.is_ascii_hexdigit() || character == ':' || character == '.';
    }) {
        return false;
    }
    let colons: usize = token
        .chars()
        .filter(|character| return *character == ':')
        .count();
    if colons < 2 {
        return false;
    }
    let has_hex_letter: bool = token.chars().any(|character| {
        return character.is_ascii_hexdigit() && !character.is_ascii_digit();
    });
    return token.contains("::") || has_hex_letter || colons >= 3;
}

/// Whether one token looks like a UUID,
/// digest, numeric identifier or long provider token.
fn looks_like_identifier(token: &str) -> bool {
    let length: usize = token.chars().count();
    if length >= HYPHENATED_IDENTIFIER_LENGTH
        && token
            .chars()
            .all(|character| return character.is_ascii_hexdigit() || character == '-')
    {
        return true;
    }
    if length >= HEX_IDENTIFIER_LENGTH
        && token
            .chars()
            .all(|character| return character.is_ascii_hexdigit())
    {
        return true;
    }
    if length >= NUMERIC_IDENTIFIER_MIN_DIGITS
        && token
            .chars()
            .all(|character| return character.is_ascii_digit())
    {
        return true;
    }
    if length >= OPAQUE_TOKEN_MIN_LENGTH
        && token.chars().all(|character| {
            return character.is_ascii_alphanumeric()
                || character == '-'
                || character == '_'
                || character == '.';
        })
    {
        return token.chars().any(|character| return character.is_ascii_alphabetic())
            && token
                .chars()
                .any(|character| return character.is_ascii_digit());
    }
    return false;
}

/// Whether one token looks like a project id such as `blue-example-project`.
fn looks_like_project(token: &str) -> bool {
    let length: usize = token.chars().count();
    if length < PROJECT_SHAPE_MIN_LENGTH || token.starts_with("--") {
        return false;
    }
    if !token.chars().all(|character| {
        return character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || character == '-';
    }) {
        return false;
    }
    let hyphens: usize = token
        .chars()
        .filter(|character| return *character == '-')
        .count();
    return hyphens >= PROJECT_SHAPE_MIN_HYPHENS
        && token.split('-').all(|segment| {
            segment
                .chars()
                .any(|character| return character.is_ascii_lowercase())
        });
}
