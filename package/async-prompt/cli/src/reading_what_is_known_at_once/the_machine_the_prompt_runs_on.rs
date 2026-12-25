//! What:
//! The machine facts that the at-once readers look at:
//! its environment variables and the root of its file tree.
//! Why:
//! A test gives a fake root and a map of variables,
//! so every condition can be checked without changing this process's environment or reading the real machine's files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type MachineThePromptRunsOn = { root: string; environment: Map<string, string> };
//! ```

/// Import the sorted map.
/// What:
/// `BTreeMap` is a map that keeps its keys in sorted order and owns them.
/// Its siblings are `HashMap`,
/// which has no order,
/// and `Vec`,
/// which keeps repeated keys.
/// Why:
/// Environment variables have unique names,
/// and a sorted map makes tests and debugging independent of insertion order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const environment = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the operating system text type.
/// What:
/// `OsString` is an owned string whose bytes the operating system allows,
/// even when they are not UTF-8.
/// Its sibling `String` is always valid UTF-8.
/// Why:
/// Environment values are kept exactly as the operating system gives them,
/// and conversion to UTF-8 is a separate step that can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a string is always UTF-16 in TS.
/// type OsString = string;
/// ```
use std::ffi::OsString;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Its sibling `Path` is the same path lent to a function.
/// Why:
/// The root of the file tree is stored here and joined with relative names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// The root of a Unix file tree,
/// which is also the root of this machine.
const ROOT_OF_THE_FILE_SYSTEM: &str = "/";

/// The variables Starship treats as proof of an SSH session.
/// Taken from Starship v1.28.0 `src/context/mod.rs:503-506`.
const SSH_SESSION_VARIABLE_NAMES: &[&str] = &["SSH_CONNECTION", "SSH_TTY", "SSH_CLIENT"];

/// What:
/// The environment and file-tree root that one prompt reading uses.
/// Why:
/// Every reader takes this value instead of calling the process environment
/// and `/` directly,
/// so tests can supply disposable files and variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MachineThePromptRunsOn = {
///   root: string;
///   environment: Map<string, string>;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MachineThePromptRunsOn {
    /// The folder that stands for `/` when absolute system paths are read.
    pub root: PathBuf,
    /// The variables the shell passed to the program.
    pub environment: BTreeMap<OsString, OsString>,
}

/// What:
/// The methods that read one machine view's variables and file-tree root.
/// Why:
/// The readers call these instead of touching the process environment directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MachineThePromptRunsOn {
///   asItIs(): MachineThePromptRunsOn;
///   variable(name: string): string | undefined;
///   variableText(name: string): string | undefined;
///   isSshSession(): boolean;
///   pathFromRoot(relative: string): string;
/// }
/// ```
impl MachineThePromptRunsOn {
    /// What:
    /// Reads this program's own environment and uses `/` as the file-tree root.
    /// Why:
    /// The real prompt calls this once for each prompt.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function asItIs(): MachineThePromptRunsOn {
    ///   return { root: '/', environment: new Map(Object.entries(process.env)) };
    /// }
    /// ```
    pub fn as_it_is() -> MachineThePromptRunsOn {
        // What:
        // `std::env::vars_os()` yields every variable name and value as
        // `OsString`s, and `.collect()` puts them into the map.
        // Why:
        // Keeping the names and values in `OsString` preserves non-UTF-8 bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = new Map(Object.entries(process.env));
        // ```
        let environment: BTreeMap<OsString, OsString> = std::env::vars_os().collect();
        // `PathBuf::from` builds the owned root path from the constant.
        let root: PathBuf = PathBuf::from(ROOT_OF_THE_FILE_SYSTEM);
        // What:
        // A struct literal builds the value and the tail expression returns it.
        // Why:
        // Both fields are known here and need no later change.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { root, environment };
        // ```
        return MachineThePromptRunsOn {
            root,
            environment,
        };
    }

    /// What:
    /// Looks up one environment variable and lends its value.
    /// Why:
    /// Readers only inspect variables;
    /// they never take ownership of them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function variable(name: string): string | undefined {
    ///   return this.environment.get(name);
    /// }
    /// ```
    pub fn variable(
        &self,
        name: &str,
    ) -> Option<&std::ffi::OsStr> {
        // What:
        // `OsStr::new` turns the borrowed name into the key type the map uses,
        // and `.get` answers `Some` when the variable is set.
        // Why:
        // A missing variable and an empty value must stay different.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = this.environment.get(name);
        // ```
        let found: Option<&OsString> = self.environment.get(std::ffi::OsStr::new(name));
        // What:
        // This `match` extracts the borrowed `OsString` from `Option`.
        // Why:
        // The map stores `OsString`, while callers need the borrowed `OsStr`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return found === undefined ? undefined : found;
        // ```
        return match found {
            // What: `Some` means the variable is present; `.as_os_str()` borrows its text.
            // Why: The value is not moved out of the map.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return found;
            // ```
            Some(value) => Some(value.as_os_str()),
            // What: `None` means the variable is not in the environment.
            // Why: Callers tell "not set" from "set to empty".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            None => None,
        };
    }

    /// What:
    /// Reads one environment variable as UTF-8 text.
    /// Why:
    /// Names,
    /// flags and login variables are text;
    /// a value that is not valid UTF-8 counts as absent,
    /// as Starship does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function variableText(name: string): string | undefined {
    ///   return this.environment.get(name);
    /// }
    /// ```
    pub fn variable_text(
        &self,
        name: &str,
    ) -> Option<&str> {
        // The found variable is borrowed first; `to_str` then checks UTF-8.
        let found: Option<&std::ffi::OsStr> = self.variable(name);
        // `if let` extracts the present variant and returns early when absent.
        if let Some(value) = found {
            // `to_str` answers `None` for bytes that are not valid UTF-8.
            let text: Option<&str> = value.to_str();
            // What: `return` hands the converted text back, or `None`.
            // Why: The caller only handles valid text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return value;
            // ```
            return text;
        }
        // What: `None` is the absent-variable answer.
        // Why: Callers treat an absent variable as unset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }

    /// What:
    /// Says whether any of Starship's SSH variables is present.
    /// Why:
    /// Username and hostname both show themselves during an SSH session.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function isSshSession(): boolean {
    ///   return ['SSH_CONNECTION', 'SSH_TTY', 'SSH_CLIENT'].some((name) => this.environment.has(name));
    /// }
    /// ```
    pub fn is_ssh_session(&self) -> bool {
        // What:
        // `for` walks the fixed list of variable names.
        // Why:
        // Any one of them makes Starship call the session SSH.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const name of ['SSH_CONNECTION', 'SSH_TTY', 'SSH_CLIENT']) {
        // ```
        for variable_name in SSH_SESSION_VARIABLE_NAMES {
            // `.is_some()` tests presence without needing the value.
            if self.variable(variable_name).is_some() {
                // What: `true` means an SSH variable was found.
                // Why: The caller shows SSH-only segments.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return true;
                // ```
                return true;
            }
        }
        // What: `false` means none of the three variables is present.
        // Why: The caller hides SSH-only segments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }

    /// What:
    /// Builds an absolute system path under this machine's root.
    /// Why:
    /// On the real machine the root is `/`;
    /// in a test the root is a disposable folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function pathFromRoot(relative: string): string {
    ///   return join(this.root, relative);
    /// }
    /// ```
    pub fn path_from_root(
        &self,
        relative: &str,
    ) -> PathBuf {
        // `PathBuf::join` adds the separator when needed.
        return self.root.join(relative);
    }
}
