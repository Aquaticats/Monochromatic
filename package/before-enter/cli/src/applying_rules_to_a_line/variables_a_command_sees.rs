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

/// Import the lookup table.
/// What:
/// `HashMap` is the standard table of Rust that finds a value by its key.
/// Unlike a TS `Map` it forgets in which order things were added;
/// its sibling `BTreeMap` keeps the keys sorted.
/// Why:
/// A variable written in the line has a value,
/// which is found by its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const positions = new Map<string, number>();
/// ```
use std::collections::HashMap;

/// Import the set.
/// What:
/// `HashSet` holds each value once and answers whether a value is in it.
/// Unlike a TS `Set` it forgets in which order things were added;
/// its sibling `BTreeSet` keeps them sorted.
/// Why:
/// A variable that was taken away has no value,
/// so only its name is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const seen = new Set<string>();
/// ```
use std::collections::HashSet;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Values are read and written by the quoting rules of the shell the line runs in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '../reading_shell_text/shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// One word of a line and where it stands.
/// Why:
/// `sudo` and `env` are followed word by word,
/// to find where their options end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WordToken } from '../reading_shell_text/words_in_a_line.ts';
/// ```
use crate::reading_shell_text::words_in_a_line::WordToken;

/// What:
/// A function that splits text into shell words.
/// Why:
/// The grammar gives a command as one piece,
/// and here its single words matter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tokenizeWords } from '../reading_shell_text/words_in_a_line.ts';
/// ```
use crate::reading_shell_text::words_in_a_line::tokenize_words;

/// What:
/// A function that writes any value as one word of a shell.
/// Why:
/// A rule can give any value,
/// and it has to come through the shell unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { quoteValue } from '../reading_shell_text/writing_a_quoted_word.ts';
/// ```
use crate::reading_shell_text::writing_a_quoted_word::quote_value;

/// What:
/// A function that reads `NAME=value`.
/// Why:
/// Tells the `NAME=value` words from the command that follows them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseAssignment } from '../reading_shell_text/variable_assignments.ts';
/// ```
use crate::reading_shell_text::variable_assignments::parse_assignment;

/// What:
/// Where one command stands in a line.
/// Why:
/// It says where the command starts and where the variables in front of it do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandOccurrence } from '../reading_shell_text/commands_in_a_line.ts';
/// ```
use crate::reading_shell_text::commands_in_a_line::CommandOccurrence;

/// What:
/// One variable to set or take away,
/// with its final value.
/// Why:
/// These are what a rule asks for,
/// and they are turned into text here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledEnvOp } from '../preparing_rules/rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledEnvOp;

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
    /// Variables that stand in front of the command,
    /// with their values;
    /// they win over exported ones.
    pub written: HashMap<String, String>,
    /// Variables that `env --unset` takes away from the command.
    pub removed: HashSet<String>,
    /// Whether `env --ignore-environment` hides every exported variable from the command.
    pub ignore_exported: bool,
}

/// The questions the rest of the program has about the variables of a command.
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
        // What:
        // `if let Some(value)` runs the block when there is a value.
        // Why:
        // A variable in front of the command is what the command sees,
        // whatever is exported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = this.written.get(name);
        // if (value !== undefined) return value;
        // ```
        if let Some(value) = self.written.get(name) {
            return Some(value.clone());
        }
        // The command will not see it,
        // also when it is exported here.
        if self.removed.contains(name) || self.ignore_exported {
            return None;
        }
        // What:
        // `ok` turns a failure into `None`.
        // Why:
        // A variable that is not set,
        // or is no valid text,
        // cannot match any pattern.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return process.env[name];
        // ```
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
        // What the person typed wins over a rule,
        // also when they took the variable away.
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
    // Nothing is written,
    // removed or hidden until the line says so.
    let mut environment: CommandEnvironment = CommandEnvironment::default();
    let prefix_start: usize = occurrence.raw_start;
    let prefix_end: usize = occurrence.start;
    // Whatever stands between the start of the piece and the name of the command are variables.
    if prefix_start < prefix_end {
        let tokens: Vec<WordToken> = tokenize_words(shell, &line[prefix_start..prefix_end]);
        // A word that is no assignment there is a redirection,
        // which is of no interest.
        for token in tokens {
            if let Some((name, value)) = parse_assignment(shell, &token.raw) {
                environment.written.insert(name, value);
            }
        }
    }
    let command_text: &str = &line[occurrence.start..occurrence.end];
    let tokens: Vec<WordToken> = tokenize_words(shell, command_text);
    // What:
    // `let ... else` takes the first word out when there is one,
    // and runs the block when there is none.
    // Why:
    // A command without a word cannot start another one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = tokens[0];
    // if (first === undefined) return environment;
    // ```
    let Some(first) = tokens.first() else {
        return environment;
    };
    // `sudo` starts with variables of its own,
    // and takes new ones behind its options.
    if first.raw == "sudo" {
        // Options without a command behind them start nothing.
        let Some(options_end) = sudo_options_end(&tokens) else {
            return environment;
        };
        parse_after_sudo(shell, &tokens, options_end, &mut environment);
        return environment;
    }
    // `env` exists to change the variables of the command behind it.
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
    // The first word that is neither `env` nor a variable is the command itself.
    while index < tokens.len() {
        let raw: &str = tokens[index].raw.as_str();
        if raw == "env" {
            parse_env_wrapper(shell, tokens, index + 1, environment);
            return;
        }
        if let Some((name, value)) = parse_assignment(shell, raw) {
            // Setting a variable ends an earlier removal,
            // because the last word counts.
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
        // After `--` nothing is an option any more.
        if !after_double_dash && raw == "--" {
            after_double_dash = true;
            index += 1;
            continue;
        }
        // What:
        // `raw["--unset=".len()..]` lends what stands behind that text.
        // Why:
        // Counting the characters by hand would break when the option is renamed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = raw.slice('--unset='.length);
        // ```
        if !after_double_dash && raw.starts_with("--unset=") {
            let name: &str = &raw["--unset=".len()..];
            environment.written.remove(name);
            environment.removed.insert(name.to_string());
            index += 1;
            continue;
        }
        // The name can also stand in the next word.
        if !after_double_dash && (raw == "--unset" || raw == "-u") {
            if let Some(name_token) = tokens.get(index + 1) {
                environment.written.remove(&name_token.raw);
                environment.removed.insert(name_token.raw.clone());
                index += 2;
                continue;
            }
            return;
        }
        // With this option the command sees only what is written in the line.
        if !after_double_dash && (raw == "-i" || raw == "--ignore-environment") {
            environment.ignore_exported = true;
            index += 1;
            continue;
        }
        // The folder to work in has nothing to do with variables,
        // so it is stepped over.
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
/// `None` means that there is no such place.
pub fn env_insertion_offset(
    shell: Shell,
    line: &str,
    occurrence: &CommandOccurrence,
) -> Option<usize> {
    if !occurrence.takes_variables {
        return None;
    }
    let command_text: &str = &line[occurrence.start..occurrence.end];
    let tokens: Vec<WordToken> = tokenize_words(shell, command_text);
    // Without a word the start of the command is as good as any place.
    let Some(first) = tokens.first() else {
        return Some(occurrence.start);
    };
    // In front of any other command is where a shell looks for variables.
    if first.raw != "sudo" {
        return Some(occurrence.start);
    }
    // `sudo` drops the variables in front of it,
    // so new ones go right before the command it starts.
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
        // Behind `--` comes the command,
        // whatever it looks like.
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
            // With these `sudo` edits files,
            // lists what is allowed or talks about itself,
            // and starts no command that a variable could reach.
            if matches!(
                name,
                "edit" | "list" | "validate" | "version" | "remove-timestamp"
            ) {
                return None;
            }
            // These options are followed by a value,
            // which must not be taken for the command.
            let takes_value: bool = matches!(
                name,
                "auth-type"
                    | "close-from"
                    | "chdir"
                    | "group"
                    | "host"
                    | "login-class"
                    | "prompt"
                    | "chroot"
                    | "command-timeout"
                    | "other-user"
                    | "role"
                    | "type"
                    | "user"
            );
            index += 1;
            // With `=` the value is part of the same word.
            if takes_value && !has_value {
                index += 1;
            }
            continue;
        }
        // Short options can be written together,
        // as in `-Eu root`.
        if raw.starts_with('-') && raw.len() > 1 {
            let cluster: &str = &raw[1..];
            let mut characters = cluster.chars();
            while let Some(character) = characters.next() {
                // The short forms of the options that start no command.
                if matches!(character, 'e' | 'l' | 'v' | 'V' | 'K') {
                    return None;
                }
                // The rest of the word is the value of such a letter,
                // or the next word is when nothing is left.
                if matches!(
                    character,
                    'a' | 'c' | 'C' | 'D' | 'g' | 'h' | 'p' | 'r' | 'R' | 't' | 'T' | 'U' | 'u'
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
/// The name of the variable that an operation sets or removes.
/// Why:
/// Whoever compares two of them only wants to know whether they are about the same variable.
pub fn variable_name(operation: &CompiledEnvOp) -> &str {
    // What:
    // `..` inside the braces leaves out the other fields,
    // and `|` gives both cases the same answer.
    // Why:
    // Both kinds have a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return operation.name;
    // ```
    return match operation {
        CompiledEnvOp::Set {
            name,
            ..
        }
        | CompiledEnvOp::Remove {
            name,
        } => name,
    };
}

/// What:
/// Lists what a rule does to the variables of a command,
/// without those the person wrote in front of it.
/// Why:
/// What was typed for this one command says more than a rule for all of them.
pub fn variables_to_write(
    operations: &[CompiledEnvOp],
    environment: &CommandEnvironment,
) -> Vec<CompiledEnvOp> {
    return operations
        .iter()
        .filter(|operation| return !environment.has_written_or_removed(variable_name(operation)))
        .cloned()
        .collect();
}

/// What:
/// Writes variables the way they stand in front of a command,
/// with a space behind them.
/// Why:
/// No shell can take a variable away in front of a command,
/// so `env` does it,
/// and it has to come last because the command is its argument.
pub fn write_variables(
    shell: Shell,
    operations: &[CompiledEnvOp],
) -> String {
    // PowerShell has no `NAME=value` in front of a command,
    // so the `env` program carries each variable as one quoted word of its own.
    if shell == Shell::Pwsh {
        let mut arguments: String = String::new();
        for operation in operations {
            match operation {
                CompiledEnvOp::Remove {
                    name,
                } => arguments.push_str(&format!("--unset={name} ")),
                CompiledEnvOp::Set {
                    name,
                    value,
                } => {
                    let assignment: String = format!("{name}={value}");
                    arguments.push_str(&quote_value(shell, &assignment));
                    arguments.push(' ');
                }
            }
        }
        return format!("env {arguments}");
    }
    let mut assignments: String = String::new();
    let mut removals: String = String::new();
    for operation in operations {
        match operation {
            CompiledEnvOp::Set {
                name,
                value,
            } => assignments.push_str(&format!("{name}={} ", quote_value(shell, value))),
            CompiledEnvOp::Remove {
                name,
            } => removals.push_str(&format!("--unset={name} ")),
        }
    }
    if removals.is_empty() {
        return assignments;
    }
    return format!("{assignments}env {removals}");
}
