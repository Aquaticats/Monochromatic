//! What:
//!     The Windows Firewall display name of every Windows rule made for one stored answer.
//! Why:
//!     All Windows rules for one answer share one safe name,
//!     so deleting an answer can delete them by name at once and comparing rules sees which answer owns each rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function windowsRuleName(rule: Rule): string
//! ```

/// What:
///     `crate::rule::{ Action, Limit, PortProtocol, Rule, Target }`
///     are the stored answer and its target and limit pieces.
/// Why:
///     The readable words after the id name the action,
///     target and limit of one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Limit, PortProtocol, Rule, Target } from './rule.ts';
/// ```
use crate::rule::{
    Action,
    Limit,
    PortProtocol,
    Rule,
    Target,
};

/// What:
///     `NAME_PREFIX` starts every Windows rule name wfwc makes.
/// Why:
///     One prefix tells wfwc's rules from other rules by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_PREFIX = "wfwc";
/// ```
const NAME_PREFIX: &str = "wfwc";

/// What:
///     `windows_rule_name` builds the display name every Windows rule for `rule` carries:
///     `wfwc <id>` followed by the action,
///     target and any limit in readable words.
///     Characters not safe in COM names,
///     command arguments and script lines become spaces.
/// Why:
///     All Windows rules of one answer share this name,
///     so deleting them by name removes exactly that answer's rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsRuleName(rule: Rule): string
/// ```
pub fn windows_rule_name(rule: &Rule) -> String {
    // `Vec::new()` starts an empty list of name parts that are joined with spaces.
    let mut parts: Vec<String> = Vec::new();
    // `.to_string()` copies the borrowed prefix into owned text the list stores.
    parts.push(NAME_PREFIX.to_string());
    let id: String = sanitize_name_text(rule.id.as_str());
    if !id.is_empty() {
        parts.push(id);
    }
    // What: `match rule.action` reads the stored action and picks its word;
    //       both arms end in `.to_string()` so each produces owned `String` text.
    // Why: The Windows rule name spells out whether the answer allows or blocks.
    let action: String = match rule.action {
        Action::Allow => "allow".to_string(),
        Action::Block => "block".to_string(),
    };
    parts.push(action);
    // `match &rule.target` borrows the target so its path stays owned by the rule.
    match &rule.target {
        Target::Program {
            path,
            limit,
            ..
        } => {
            // What: `match path.file_name()` picks the last path part when present
            //       and falls back to the whole path when absent.
            // Why: The rule name carries the file name, not the folder path.
            let program: String = match path.file_name() {
                Some(name) => sanitize_name_text(name),
                None => sanitize_name_text(path.as_str()),
            };
            if !program.is_empty() {
                parts.push(program);
            }
            // What: `&mut parts` lends the list so `append_limit_parts` can push limit words;
            //       `.as_ref()` lends `Option<Limit>` as `Option<&Limit>` without moving it.
            // Why: A port or address limit is part of the name so changed rules get a new one.
            append_limit_parts(&mut parts, limit.as_ref());
        }
        Target::Folder {
            path,
        } => {
            let folder: String = match path.file_name() {
                Some(name) => sanitize_name_text(name),
                None => sanitize_name_text(path.as_str()),
            };
            if !folder.is_empty() {
                parts.push(folder);
            }
        }
        Target::Port {
            port,
            protocol,
        } => {
            parts.push("port".to_string());
            // `u16::to_string()` converts the port number into owned text.
            parts.push(port.to_string());
            let protocol_word: String = match protocol {
                PortProtocol::Tcp => "tcp".to_string(),
                PortProtocol::Udp => "udp".to_string(),
            };
            parts.push(protocol_word);
        }
    }
    // `.join(" ")` joins the owned parts with one space between them.
    return parts.join(" ");
}

/// What:
///     `append_limit_parts` adds the readable words for a program rule's port or address limit.
/// Why:
///     A changed limit changes the answer's Windows rule name,
///     so old and new rules can coexist safely while the change is applied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendLimitParts(parts: string[], limit: Limit | undefined): void
/// ```
fn append_limit_parts(
    parts: &mut Vec<String>,
    limit: Option<&Limit>,
) {
    match limit {
        None => {}
        Some(Limit::Port {
            port,
        }) => {
            parts.push("port".to_string());
            parts.push(port.port.to_string());
            let protocol_word: String = match port.protocol {
                PortProtocol::Tcp => "tcp".to_string(),
                PortProtocol::Udp => "udp".to_string(),
            };
            parts.push(protocol_word);
        }
        Some(Limit::Address {
            address,
        }) => {
            parts.push("address".to_string());
            let word: String = sanitize_name_text(address.as_str());
            if !word.is_empty() {
                parts.push(word);
            }
        }
    }
}

/// What:
///     `sanitize_name_text` turns text into characters safe in every place the name is used:
///     letters and digits,
///     spaces,
///     hyphens,
///     underscores,
///     dots,
///     colons and slashes.
///     Every other character becomes a space,
///     and runs of spaces collapse to one.
/// Why:
///     A Windows rule name crosses COM strings,
///     command arguments and netsh script lines,
///     where quotes,
///     backslashes,
///     newlines and other punctuation could change meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sanitizeNameText(text: string): string
/// ```
fn sanitize_name_text(text: &str) -> String {
    // `String::new()` starts empty sanitized text.
    let mut sanitized: String = String::new();
    // `chars()` walks whole Unicode characters so no byte is mistaken for a character.
    for character in text.chars() {
        let safe: bool =
            character.is_alphanumeric() || matches!(character, ' ' | '-' | '_' | '.' | ':' | '/');
        if safe {
            sanitized.push(character);
        } else {
            sanitized.push(' ');
        }
    }
    // `split_whitespace` collapses runs of spaces and trims both ends.
    let words: Vec<&str> = sanitized.split_whitespace().collect();
    return words.join(" ");
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the naming controls in a separate file and out of the shipped library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `answer_name_tests.rs` beside `answer_name.rs`.
/// ```
#[cfg(test)]
#[path = "answer_name_tests.rs"]
mod tests;
