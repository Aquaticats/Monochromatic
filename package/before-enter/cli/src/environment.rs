//! What:
//! What a command's environment is,
//! where an `env` change is written,
//! and how it is quoted.
//! Why:
//! A condition looks at variables written in front of the command before the exported ones,
//! and `sudo` drops a variable written in front of it,
//! so the change goes behind its options.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function commandEnvironment(shell: Shell, line: string, command: CommandOccurrence): CommandEnvironment;
//! function buildEnvPrefix(shell: Shell, ops: EnvOp[], env: CommandEnvironment): string | null;
//! ```

/// Imports a dependency this module uses.
use std::collections::HashMap;
/// Imports a dependency this module uses.
use std::collections::HashSet;

/// Imports a dependency this module uses.
use crate::rule_compile::CompiledEnvOp;
/// Imports a dependency this module uses.
use crate::shell::Shell;
/// Imports a dependency this module uses.
use crate::shell::WordToken;
/// Imports a dependency this module uses.
use crate::shell::parse_assignment;
/// Imports a dependency this module uses.
use crate::shell::quote_value;
/// Imports a dependency this module uses.
use crate::shell::tokenize_words;
/// Imports a dependency this module uses.
use crate::shell_grammar::CommandOccurrence;

/// What:
/// The environment one command sees:
/// variables written for it,
/// explicit removals,
/// and whether exports are ignored.
/// Why:
/// A condition checks written variables first,
/// then exported ones,
/// and an explicit `env --unset` hides an export.
#[derive(Clone, Debug, Default)]
pub struct CommandEnvironment {
    /// What the `written` field holds.
    pub written: HashMap<String, String>,
    /// What the `removed` field holds.
    pub removed: HashSet<String>,
    /// What the `ignore_exported` field holds.
    pub ignore_exported: bool,
}

/// Methods for this type.
impl CommandEnvironment {
    /// What:
    /// Looks up one variable in this command's order.
    /// Why:
    /// A written variable wins over exports;
    /// an explicit removal hides an export;
    /// then the process environment answers.
    pub fn lookup(
        &self,
        name: &str,
    ) -> Option<String> {
        if let Some(value) = self.written.get(name) {
            return Some(value.clone());
        }
        if self.removed.contains(name) || self.ignore_exported {
            return None;
        }
        return std::env::var(name).ok();
    }

    /// What:
    /// Whether this command carries a variable the person already wrote or removed.
    /// Why:
    /// A variable the person typed for that command stays as typed.
    pub fn has_written_or_removed(
        &self,
        name: &str,
    ) -> bool {
        return self.written.contains_key(name) || self.removed.contains(name);
    }
}

/// What:
/// Builds the environment view of one command from the line text.
/// Why:
/// Leading assignments,
/// assignments behind `sudo` options and an `env` wrapper all shape what the command sees.
pub fn command_environment(
    shell: Shell,
    line: &str,
    occurrence: &CommandOccurrence,
) -> CommandEnvironment {
    let mut environment: CommandEnvironment = CommandEnvironment::default();
    let prefix_start: usize = occurrence.raw_start.min(line.len());
    let prefix_end: usize = occurrence.start.min(line.len());
    if prefix_start < prefix_end {
        let tokens: Vec<WordToken> = tokenize_words(shell, &line[prefix_start..prefix_end]);
        for token in tokens {
            if let Some((name, value)) = parse_assignment(shell, &token.raw) {
                environment.written.insert(name, value);
            }
        }
    }
    let command_text: &str =
        &line[occurrence.start.min(line.len())..occurrence.end.min(line.len())];
    let tokens: Vec<WordToken> = tokenize_words(shell, command_text);
    let Some(first) = tokens.first() else {
        return environment;
    };
    if first.raw == "sudo" {
        let Some(options_end) = sudo_options_end(&tokens) else {
            return environment;
        };
        parse_after_sudo(shell, &tokens, options_end, &mut environment);
        return environment;
    }
    if first.raw == "env" {
        parse_env_wrapper(shell, &tokens, 1, &mut environment);
    }
    return environment;
}

/// What:
/// Parses assignments and an optional `env` wrapper behind `sudo` options.
/// Why:
/// `sudo FOO=1 pacman` and `sudo env --unset=FOO pacman` both change what pacman sees.
fn parse_after_sudo(
    shell: Shell,
    tokens: &[WordToken],
    start: usize,
    environment: &mut CommandEnvironment,
) {
    let mut index: usize = start;
    while index < tokens.len() {
        let raw: &str = tokens[index].raw.as_str();
        if raw == "env" {
            parse_env_wrapper(shell, tokens, index + 1, environment);
            return;
        }
        if let Some((name, value)) = parse_assignment(shell, raw) {
            environment.removed.remove(&name);
            environment.written.insert(name, value);
            index += 1;
            continue;
        }
        return;
    }
}

/// What:
/// Reads `env` options,
/// assignments and removals from tokens after the word `env`.
/// Why:
/// A condition and the typed-variable check both need the variables an `env` wrapper passes.
fn parse_env_wrapper(
    shell: Shell,
    tokens: &[WordToken],
    start: usize,
    environment: &mut CommandEnvironment,
) {
    let mut index: usize = start;
    let mut after_double_dash: bool = false;
    while index < tokens.len() {
        let raw: &str = tokens[index].raw.as_str();
        if !after_double_dash && raw == "--" {
            after_double_dash = true;
            index += 1;
            continue;
        }
        if !after_double_dash && raw.starts_with("--unset=") {
            let name: &str = &raw["--unset=".len()..];
            environment.written.remove(name);
            environment.removed.insert(name.to_string());
            index += 1;
            continue;
        }
        if !after_double_dash && (raw == "--unset" || raw == "-u") {
            if let Some(name_token) = tokens.get(index + 1) {
                environment.written.remove(&name_token.raw);
                environment.removed.insert(name_token.raw.clone());
                index += 2;
                continue;
            }
            return;
        }
        if !after_double_dash && (raw == "-i" || raw == "--ignore-environment") {
            environment.ignore_exported = true;
            index += 1;
            continue;
        }
        if !after_double_dash && raw == "-C" {
            index += 2;
            continue;
        }
        if !after_double_dash && raw.starts_with("--chdir=") {
            index += 1;
            continue;
        }
        if let Some((name, value)) = parse_assignment(shell, raw) {
            environment.removed.remove(&name);
            environment.written.insert(name, value);
            index += 1;
            continue;
        }
        return;
    }
}

/// What:
/// Where an `env` prefix for this command is inserted,
/// in line bytes.
/// Why:
/// Before the command,
/// or behind `sudo` and its options;
/// the person's typed assignments stay before it.
pub fn env_insertion_offset(
    shell: Shell,
    line: &str,
    occurrence: &CommandOccurrence,
) -> Option<usize> {
    let command_text: &str =
        &line[occurrence.start.min(line.len())..occurrence.end.min(line.len())];
    let tokens: Vec<WordToken> = tokenize_words(shell, command_text);
    let Some(first) = tokens.first() else {
        return Some(occurrence.start);
    };
    if first.raw != "sudo" {
        return Some(occurrence.start);
    }
    let options_end: usize = sudo_options_end(&tokens)?;
    let target: &WordToken = tokens.get(options_end)?;
    return Some(occurrence.start + target.start);
}

/// What:
/// The index of the first token after `sudo` and its options.
/// Why:
/// `COLUMNS=0` must go after `sudo -E` and before the target command.
fn sudo_options_end(tokens: &[WordToken]) -> Option<usize> {
    let mut index: usize = 1;
    while index < tokens.len() {
        let raw: &str = tokens[index].raw.as_str();
        if raw == "--" {
            index += 1;
            return if index < tokens.len() {
                Some(index)
            } else {
                None
            };
        }
        if raw.starts_with("--") {
            let name: &str = raw[2..]
                .split_once('=')
                .map(|(left, _)| return left)
                .unwrap_or(&raw[2..]);
            let has_value: bool = raw[2..].contains('=');
            let takes_value: bool = matches!(
                name,
                "close-from"
                    | "chdir"
                    | "group"
                    | "host"
                    | "prompt"
                    | "chroot"
                    | "command-timeout"
                    | "other-user"
                    | "user"
            );
            index += 1;
            if takes_value && !has_value {
                index += 1;
            }
            continue;
        }
        if raw.starts_with('-') && raw.len() > 1 {
            let cluster: &str = &raw[1..];
            let mut characters = cluster.chars();
            while let Some(character) = characters.next() {
                if matches!(
                    character,
                    'C' | 'D' | 'g' | 'h' | 'p' | 'R' | 'T' | 'U' | 'u'
                ) {
                    if characters.as_str().is_empty() {
                        index += 1;
                    }
                    break;
                }
            }
            index += 1;
            continue;
        }
        return Some(index);
    }
    return None;
}

/// What:
/// Builds the prefix that sets and removes the variables one rule asks for.
/// Why:
/// Variables the person already typed stay as typed;
/// raised variables carry their value in shell quoting.
pub fn build_env_prefix(
    shell: Shell,
    operations: &[CompiledEnvOp],
    environment: &CommandEnvironment,
) -> Option<String> {
    let mut assignments: Vec<String> = Vec::new();
    let mut unsets: Vec<String> = Vec::new();
    for operation in operations {
        match operation {
            CompiledEnvOp::Set {
                name,
                value,
            } => {
                if environment.has_written_or_removed(name) {
                    continue;
                }
                assignments.push(format!("{}={}", name, quote_value(shell, value)));
            }
            CompiledEnvOp::Remove {
                name,
            } => {
                if environment.has_written_or_removed(name) {
                    continue;
                }
                if !unsets.contains(name) {
                    unsets.push(name.clone());
                }
            }
        }
    }
    if assignments.is_empty() && unsets.is_empty() {
        return None;
    }
    let mut prefix: String = String::new();
    for assignment in assignments {
        prefix.push_str(&assignment);
        prefix.push(' ');
    }
    if !unsets.is_empty() {
        prefix.push_str("env ");
        for name in unsets {
            prefix.push_str("--unset=");
            prefix.push_str(&name);
            prefix.push(' ');
        }
    }
    return Some(prefix);
}
