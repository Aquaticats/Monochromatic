//! What:
//!     The one rule a person stores:
//!     allow or block,
//!     for one program file,
//!     a folder or visitors on a port,
//!     with how long it lasts and an optional port or address limit.
//! Why:
//!     The owner merged file and folder rules into one kind of rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Rule = {
//!   action: 'allow' | 'block';
//!   target: Target;
//!   expiry: Expiry;
//!   port?: number;
//!   address?: string;
//! };
//! ```

/// What:
///     `crate::windows_path::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     Both program and folder targets name a Windows path as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `serde::{ Deserialize, Serialize }` are the traits that turn a rule into stored JSON
///     and build it back from JSON.
/// Why:
///     Every stored rule lives in the one versioned JSON file.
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
///     `Action` is what a rule does:
///     allow the traffic or block it.
///     Its sibling is a bool,
///     which would make `true` mean allow without saying so at a call site.
/// Why:
///     Every rule and every exact Windows rule answers with one of these two values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Action = 'allow' | 'block';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// The traffic is allowed.
    Allow,
    /// The traffic is blocked.
    Block,
}

/// What:
///     `Target` names what a rule covers:
///     one program file,
///     a folder with everything in it,
///     or visitors on a port.
///     Its siblings are three separate record types,
///     which would let a stored rule forget which fields belong together.
/// Why:
///     The owner asked for one kind of rule over all three targets,
///     so commands and storage handle them alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Target =
///   | { kind: 'program'; path: WindowsPath; signer?: string }
///   | { kind: 'folder'; path: WindowsPath; exceptions: WindowsPath[] }
///   | { kind: 'port'; port: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Target {
    /// One program file.
    Program {
        /// The exact file path at the time the rule was made.
        path: WindowsPath,
        /// The valid signing company recorded with it,
        /// or `None` when it had no valid signature.
        ///
        /// `String` is owned text so the rule keeps it after the caller returns;
        /// `&str` would borrow from a file scan that is gone.
        signer: Option<String>,
    },
    /// A folder and every file under it.
    Folder {
        /// The folder path.
        path: WindowsPath,
        /// Program paths this folder rule does not cover.
        ///
        /// `Vec<WindowsPath>` is a growable owned list;
        /// `&[WindowsPath]` would borrow from storage and `[WindowsPath; N]` has fixed length.
        exceptions: Vec<WindowsPath>,
    },
    /// Visitors on one local port,
    /// with no program named.
    Port {
        /// The port visitors connect to;
        /// `u16` is the width Windows Firewall uses,
        /// where `u32` and `usize` would need narrowing.
        port: u16,
    },
}

/// What:
///     `Expiry` says how long an answer lasts:
///     until a time,
///     until the PC restarts,
///     or forever.
///     Its sibling is a bare timestamp,
///     which could not say whether a restart ends it.
/// Why:
///     The pop-up offers exactly these three kinds of duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expiry =
///   | { at: number }
///   | 'until_restart'
///   | 'forever';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Expiry {
    /// Lasts while `now` is before this Unix time in seconds.
    At {
        /// The Unix time in seconds when the rule stops applying;
        /// `i64` can name times before 1970 and after 2038,
        /// where `u32` could not.
        unix_seconds: i64,
    },
    /// Lasts until the PC restarts.
    UntilRestart,
    /// Never ends by itself.
    Forever,
}

/// What:
///     `Rule` is the one stored answer:
///     what it does,
///     what it covers,
///     how long it lasts,
///     and an optional port or address restriction.
/// Why:
///     It is the unit every command adds or deletes and the reconciler turns into Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Rule {
///   constructor(
///     readonly action: Action,
///     readonly target: Target,
///     readonly expiry: Expiry,
///     readonly port?: number,
///     readonly address?: string,
///   ) {}
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// Whether matching traffic is allowed or blocked.
    pub action: Action,
    /// What the rule covers.
    pub target: Target,
    /// When the rule stops applying.
    pub expiry: Expiry,
    /// A port the answer is limited to,
    /// or `None` for no port limit.
    ///
    /// `u16` matches the Windows Firewall port width;
    /// `u32` would need a check before writing.
    pub port: Option<u16>,
    /// An address the answer is limited to,
    /// or `None` for any address.
    ///
    /// `String` owns the address text;
    /// `&str` could not outlive the command that read it.
    pub address: Option<String>,
}

/// Building and checking a rule.
impl Rule {
    /// What:
    ///     `Rule::new` builds a rule with no port or address limit.
    /// Why:
    ///     Most answers cover all ports and addresses,
    ///     and the limit is added only when chosen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(action: Action, target: Target, expiry: Expiry): Rule
    /// ```
    pub fn new(
        action: Action,
        target: Target,
        expiry: Expiry,
    ) -> Self {
        // `Self { ... }` builds the record; `None` is the absent variant of `Option`.
        return Self {
            action,
            target,
            expiry,
            port: None,
            address: None,
        };
    }

    /// What:
    ///     `with_port` adds a port limit to a rule being built.
    /// Why:
    ///     The pop-up can limit an answer to the port the program tried.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// withPort(port: number): Rule
    /// ```
    pub fn with_port(
        mut self,
        port: u16,
    ) -> Self {
        // `Some(port)` wraps the value as present; the mutation changes our own moved copy.
        self.port = Some(port);
        return self;
    }

    /// What:
    ///     `with_address` adds an address limit to a rule being built.
    /// Why:
    ///     The pop-up can limit an answer to the other side's address.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// withAddress(address: string): Rule
    /// ```
    pub fn with_address(
        mut self,
        address: &str,
    ) -> Self {
        // `.to_string()` allocates owned text so the rule does not borrow the caller's slice.
        self.address = Some(address.to_string());
        return self;
    }

    /// What:
    ///     `is_active` says whether the rule still applies at `now_unix_seconds`,
    ///     with `pc_restarted` telling whether the PC restarted since it was stored.
    /// Why:
    ///     The time is passed in rather than read inside,
    ///     so tests and callers use one clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isActive(nowUnixSeconds: number, pcRestarted: boolean): boolean
    /// ```
    pub fn is_active(
        &self,
        now_unix_seconds: i64,
        pc_restarted: bool,
    ) -> bool {
        // `match` over `&self.expiry` borrows the enum and picks one arm exhaustively.
        match &self.expiry {
            Expiry::At {
                unix_seconds,
            } => return now_unix_seconds < *unix_seconds,
            Expiry::UntilRestart => return !pc_restarted,
            Expiry::Forever => return true,
        }
    }

    /// What:
    ///     `except_program` records a program path as excluded from a folder rule.
    /// Why:
    ///     The exception is stored with the folder rule,
    ///     so a later check does not block that program again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// exceptProgram(programPath: WindowsPath): boolean
    /// ```
    pub fn except_program(
        &mut self,
        program_path: &WindowsPath,
    ) -> bool {
        // `let ... else` extracts the mutable folder fields or stops for any other target.
        let Target::Folder {
            exceptions,
            ..
        } = &mut self.target
        else {
            return false;
        };
        // `.contains` compares with `PartialEq`, which ignores letter case for a Windows path.
        if exceptions.contains(program_path) {
            return false;
        }
        // `.clone()` duplicates the borrowed path into list-owned text.
        exceptions.push(program_path.clone());
        return true;
    }
}

/// What:
///     `remove_ended` deletes rules that expired at `now_unix_seconds` or ended at a restart.
/// Why:
///     The service removes answers that ended so they stop appearing in `wfwc rules`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeEnded(rules: Rule[], nowUnixSeconds: number, pcRestarted: boolean): void
/// ```
pub fn remove_ended(
    rules: &mut Vec<Rule>,
    now_unix_seconds: i64,
    pc_restarted: bool,
) {
    // Build a fresh list of the rules that still apply, then move it back into the caller's list;
    // no closure is needed, which the repository's closure check asks for.
    let mut kept: Vec<Rule> = Vec::new();
    for rule in rules.drain(..) {
        if rule.is_active(now_unix_seconds, pc_restarted) {
            kept.push(rule);
        }
    }
    *rules = kept;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "rule_tests.rs"]
mod tests;
