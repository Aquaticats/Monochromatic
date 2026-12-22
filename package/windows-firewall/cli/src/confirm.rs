//! What:
//! confirmation prompts and recorded rule changes that `undo` can take back.
//! Why:
//! risky changes must ask first and leave a journal entry so they can be reversed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ask(question): boolean; change(firewall, what, removed, added): Rule[];
//! ```

/// What:
/// imports `IsTerminal` and `Write` from `std::io`;
/// `IsTerminal` tests whether stdin is a terminal and `Write` allows flushing a prompt.
/// Why:
/// `ask` refuses to prompt without a terminal and flushes the prompt before reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isatty } from 'node:tty';
/// ```
use std::io::{
    IsTerminal,
    Write,
};

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// every helper here can fail on input or filesystem errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;

/// What:
/// imports `FirewallBackend` and `NewRule`;
/// the first is the firewall trait and the second is a rule ready to add.
/// Why:
/// `change` deletes old rules,
/// adds new ones and lists stored rules through the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FirewallBackend, NewRule } from './backend';
/// ```
use wfwc_core::backend::{
    FirewallBackend,
    NewRule,
};

/// What:
/// imports `Watch`,
/// the folder-rule record stored in configuration.
/// Why:
/// a folder change records the watch list as it was so undo can restore it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Watch } from './config';
/// ```
use wfwc_core::config::Watch;

/// What:
/// imports the `journal` module and its `Change` record.
/// Why:
/// recording a change needs the journal path and one entry shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { record, path, type Change } from './journal';
/// ```
use wfwc_core::journal::{
    self,
    Change,
};

/// What:
/// imports `Rule`,
/// the record describing one Windows firewall rule.
/// Why:
/// confirmation checks look at rule names and whether a rule ships with Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Rule } from './model';
/// ```
use wfwc_core::model::Rule;

/// What:
/// `fn ask` prints a yes-or-no question and returns true only when the terminal answer is yes.
/// Why:
/// risky changes need an explicit answer,
/// and a non-terminal must default to no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ask(question: string): boolean;
/// ```
pub fn ask(question: &str) -> Result<bool> {
    // `std::io::stdin().is_terminal()` returns false when input is a pipe or a script.
    if !std::io::stdin().is_terminal() {
        outln!("{question} Not asking without a terminal; pass --yes to go ahead.");
        // `Ok(false)` is the success variant wrapping the answer no.
        return Ok(false);
    }
    // `anstream::stdout()` creates a colour-aware stdout handle; `write!` writes the prompt without a newline.
    let mut out = anstream::stdout();
    write!(out, "{question} [y/N] ")?;
    // `flush()` pushes the prompt to the terminal before waiting for input; `?` propagates a write failure.
    out.flush()?;
    // `String::new()` creates an empty growable text buffer to receive the typed line.
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    // `.trim().to_lowercase().as_str()` trims whitespace and lowercases for comparison; `matches!` accepts `y` or `yes`.
    return Ok(matches!(line.trim().to_lowercase().as_str(), "y" | "yes"));
}

/// What:
/// `fn allow_builtin_change` counts Windows-shipped rules among `rules` and asks before changing any.
/// Why:
/// editing a Windows built-in rule can break networking features,
/// so it needs a warning and consent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowBuiltinChange(rules: Rule[], yes: boolean): boolean;
/// ```
pub fn allow_builtin_change(
    rules: &[Rule],
    yes: bool,
) -> Result<bool> {
    // `.iter().filter(...).count()` walks borrowed rules and counts those where `is_windows_builtin` is true.
    // The closure `|r| return r.is_windows_builtin()` borrows each rule; `return` inside a block closure is explicit.
    let builtin = rules
        .iter()
        .filter(|r| return r.is_windows_builtin())
        .count();
    // `builtin == 0 || yes` allows the change when none are built in or the user already passed `--yes`.
    if builtin == 0 || yes {
        return Ok(true);
    }
    // What: `format!` builds the question with `{builtin}` interpolated; `Ok(true)` if `ask` accepts.
    // Why: the person must know how many built-in rules will change before answering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ask(`${builtin} of these rules ship with Windows; ... Continue?`);
    // ```
    return ask(&format!(
        "{builtin} of these rules ship with Windows; changing them can stop networking features. Continue?"
    ));
}

/// What:
/// `fn change` deletes `removed`,
/// adds `added`,
/// reads back the stored rules and records the change.
/// Why:
/// every command mutation goes through one path so undo can reverse it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function change(firewall: FirewallBackend, what: string, removed: Rule[], added: NewRule[]): Rule[];
/// ```
pub fn change(
    firewall: &dyn FirewallBackend,
    what: String,
    removed: Vec<Rule>,
    added: Vec<NewRule>,
) -> Result<Vec<Rule>> {
    // `for rule in &removed` borrows each rule for the delete call, leaving the vector available for journaling below.
    for rule in &removed {
        firewall.delete_rule(rule)?;
    }
    // `for rule in &added` borrows each new rule for the add call; `?` returns on the first firewall failure.
    for rule in &added {
        firewall.add_rule(rule)?;
    }
    // Read back what Windows stored, which can differ in spelling from what was asked.
    // `.map(|r| return r.name.as_str()).collect()` borrows each name as `&str` into a vector for membership tests.
    let names: Vec<&str> = added.iter().map(|r| return r.name.as_str()).collect();
    // `.into_iter()` consumes the listed rules; `.filter(...)` keeps names we just added; `.collect()` builds the stored vector.
    let stored: Vec<Rule> = firewall
        .list_rules()?
        .into_iter()
        .filter(|r| return names.contains(&r.name.as_str()))
        .collect();
    // `stored.clone()` passes an owned copy to the journal while `stored` is returned to the caller.
    record(what, removed, stored.clone())?;
    // The tail `Ok(stored)` wraps the stored rules as success; no semicolon means this is the return value.
    return Ok(stored);
}

/// What:
/// `fn record` records a rule change in the journal with no folder snapshot.
/// Why:
/// `undo` reads this entry to reverse a direct rule change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function record(what: string, removed: Rule[], added: Rule[]): void;
/// ```
pub fn record(
    what: String,
    removed: Vec<Rule>,
    added: Vec<Rule>,
) -> Result<()> {
    // `None` is the absent option value; this change has no folder snapshot.
    return append(what, removed, added, None);
}

/// What:
/// `fn record_folders` records a folder-rule change with the previous watch list.
/// Why:
/// folder rules live in configuration,
/// so undo needs the old list rather than rule objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordFolders(what: string, before: Watch[]): void;
/// ```
pub fn record_folders(
    what: String,
    before: Vec<Watch>,
) -> Result<()> {
    // `Vec::new()` creates an empty rule list; `Some(before)` wraps the folder snapshot as present.
    return append(what, Vec::new(), Vec::new(), Some(before));
}

/// What:
/// `fn append` writes one `Change` entry to the journal file.
/// Why:
/// both direct and folder changes share the same journal format and timestamping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function append(what: string, removed: Rule[], added: Rule[], folders: Watch[] | null): void;
/// ```
fn append(
    what: String,
    removed: Vec<Rule>,
    added: Vec<Rule>,
    folders: Option<Vec<Watch>>,
) -> Result<()> {
    // `ensure_data_dir()?` creates the protected data folder if needed and returns early on failure.
    wfwc_core::config_store::ensure_data_dir()?;
    // `journal::record(&journal::path(), &Change { ... })` borrows the path and the new entry; `?` returns its error.
    return journal::record(
        &journal::path(),
        &Change {
            at: jiff::Timestamp::now().to_string(),
            what,
            removed,
            added,
            folders,
        },
    );
}
