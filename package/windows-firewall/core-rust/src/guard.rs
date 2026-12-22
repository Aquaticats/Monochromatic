//! Guard rails.
//!
//! A watch pointed at the wrong directory is thousands of rules.
//! Windows documents no hard limit on rule count,
//! but each rule expands into several WFP filters and field reports of degradation start in the low thousands — and
//! more to the point,
//! blocking `svchost.exe` or `lsass.exe` breaks the machine in
//! ways that are awkward to undo *from* the broken machine.
//!
//! Every check here runs against a [`Plan`] before it is applied,
//! never during.

/// What:
///     `use std::path::{ Component, Path, PathBuf, };` imports `Component`,
///     `Path`,
///     `PathBuf` from Rust's standard filesystem path module.
/// Why:
///     This file needs `Component`,
///     `Path`,
///     `PathBuf` for its job:
///     Guard rails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     Guard rails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};
/// What:
///     `use crate::plan::Plan;` imports `Plan` from the sibling module `crate::plan::Plan` inside this crate.
/// Why:
///     This file needs `Plan` for its job:
///     Guard rails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Plan } from './plan';
/// ```
use crate::plan::Plan;

/// Caps,
/// sized so that a real `C:\Program Files` watch fits comfortably.
///
/// Watching Program Files is a first-class use case,
/// not an edge case,
/// and on a normal desktop it is well over a thousand executables.
/// A cap that refused it would just be trained around with `--force`,
/// which is worse than a cap set
/// where it will only fire on a genuine mistake.
pub const MAX_RULES_PER_WATCH: usize = 2000;
/// What:
///     `pub const MAX_RULES_TOTAL: usize = 5000` caps the total number of wfwc rules on the machine;
///     `usize` is the count type used by the callers that compare against it.
/// Why:
///     It guards the firewall against a mis-pointed watch that would otherwise create thousands of WFP filters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_RULES_TOTAL = 5000;
/// ```
pub const MAX_RULES_TOTAL: usize = 5000;

/// Above this many changes in one plan,
/// ask before proceeding.
pub const CONFIRM_THRESHOLD: usize = 50;

/// Directories wfwc refuses to watch without `--force`.
///
/// This is a *short* list on purpose.
/// `C:\Program Files` is deliberately absent:
/// it warns on scale but is not dangerous.
/// What is dangerous is anything that would sweep up the OS's own service binaries.
/// Roots that may not be watched,
/// each with the reason *it* is a bad idea.
///
/// One shared message would be inaccurate for most of them:
/// `C:\Users` does not hold operating-system binaries,
/// it holds people's profiles,
/// and saying otherwise trains users to ignore the warning.
const FORBIDDEN: &[(&str, &str)] = &[
    (
        r"C:\Windows",
        "holds the operating system's own binaries; blocking them can leave the machine \
         unable to boot cleanly or reach the network to be fixed",
    ),
    (
        r"C:\ProgramData",
        "holds application data for every installed program, including wfwc's own \
         configuration",
    ),
    (
        r"C:\Users",
        "covers every user profile on the machine — far more than any one application, \
         and mostly not programs at all",
    ),
    (
        r"C:\$Recycle.Bin",
        "holds deleted files, which come and go constantly and are never executed",
    ),
];

/// Roots that are dangerous to be *inside*,
/// not merely to be.
///
/// Only the operating system's own directory qualifies.
/// Being inside `C:\Users` is where nearly every application a user installs actually lives —
/// warning about it would be noise on the single most common case.
const WARN_IF_INSIDE: &[&str] = &[r"C:\Windows"];

/// Why a path was rejected,
/// or a warning to show if it is accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootVerdict {
    /// Fine,
    /// proceed silently.
    Ok,
    /// Allowed,
    /// but the user should see this first.
    Warn(/** warning text */ String),
    /// Refused unless `--force` was given.
    Forbidden(/** refusal reason */ String),
}

/// Judge a proposed watch root.
///
/// Note this is purely lexical — it does not touch the filesystem,
/// so it can be unit-tested on any host and cannot be defeated by a directory that appears
/// between the check and the walk.
pub fn judge_root(path: &Path) -> RootVerdict {
    let normalised = normalise(path);
    // What the user sees in any message: their casing, tidied up.
    let text = normalised.to_string_lossy().to_string();
    // What every comparison below uses. Windows paths are case-insensitive, so
    // `c:\windows` and `C:\Windows` are the same directory and must reach the
    // same verdict — a check that compared them case-sensitively would let the
    // lowercase spelling straight through the forbidden list.
    let key = fold(&normalised);

    // A drive or volume root: `C:\`, `\\?\C:\`, `\\server\share`. Watching one
    // means watching the entire machine.
    if is_volume_root(&normalised) {
        return RootVerdict::Forbidden(format!(
            "{text} is a drive root — watching it would cover the entire volume, \
             including the operating system"
        ));
    }

    for (refused, why) in FORBIDDEN {
        if key == fold(Path::new(refused)) {
            return RootVerdict::Forbidden(format!("{text} {why}"));
        }
    }

    // `Path::starts_with` compares whole COMPONENTS, which is the reason to keep
    // these as paths rather than folding to strings and using
    // `str::starts_with`. As strings, `C:\Windows Defender` starts with
    // `C:\Windows` and would be wrongly flagged as inside it.
    //
    // Being inside C:\Windows is not forbidden — a user may legitimately want
    // one subdirectory of it — but it warrants a warning, because the blast
    // radius is still system code.
    for inside in WARN_IF_INSIDE {
        if key.starts_with(fold(Path::new(inside))) {
            return RootVerdict::Warn(format!(
                "{text} is inside {inside}, which holds the operating system's own \
                 binaries — be sure you know which executables this covers"
            ));
        }
    }

    // A very shallow path is usually a typo for something deeper.
    let depth = normalised
        .components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .count();
    if depth == 0 {
        return RootVerdict::Forbidden(format!("{text} has no directory component"));
    }

    // Program Files: allowed, but large enough that the user should see the
    // count before committing.
    for pf in [r"C:\Program Files", r"C:\Program Files (x86)"] {
        if key == fold(Path::new(pf)) {
            return RootVerdict::Warn(format!(
                "{text} typically contains over a thousand executables — \
                 review the projected rule count before confirming"
            ));
        }
    }

    return RootVerdict::Ok;
}

/// Case-folded form,
/// for comparison only.
/// Never shown to the user — a message echoing a path back in the wrong case looks like the tool mangled it.
fn fold(path: &Path) -> PathBuf {
    return PathBuf::from(path.to_string_lossy().to_lowercase());
}

/// Directories a junction must never drag a watch into.
///
/// Deliberately **narrower** than [`FORBIDDEN`],
/// which governs what may be watched directly.
/// `C:\Users` and `C:\ProgramData` appear there because
/// watching either wholesale is a mistake — but a link *target* inside them is entirely ordinary.
/// Version-managed toolchains store their installs under `C:\Users\<name>\AppData\Local`,
/// so treating that as hostile would refuse to follow exactly the links that matter most.
///
/// What is genuinely dangerous is a link into the operating system's own binaries:
/// the user asked to watch one directory,
/// and a junction they may not have known about would silently pull `svchost.exe` and friends into their rule set.
const SYSTEM_DIRS: &[&str] = &[r"C:\Windows"];

/// The operating-system directory containing `path`,
/// if any.
///
/// Used by the walker to decide whether following a junction is safe.
/// Asks about containment,
/// not identity:
/// being *inside* `C:\Windows` is what matters.
pub fn system_root_containing(path: &Path) -> Option<&'static str> {
    let key = fold(path);
    return SYSTEM_DIRS
        .iter()
        .copied()
        .find(|f| {
            let folded = fold(Path::new(f));
            return key == folded || key.starts_with(&folded);
        })
        .or_else(|| return is_volume_root(path).then_some("a drive root"));
}

/// What:
///     `mod link_tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `guard.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "guard_link_tests.rs"]
mod link_tests;

/// Lowercase-drive-letter,
/// trailing-separator-stripped form,
/// with any `\\?\` prefix removed.
///
/// The prefix strip matters:
/// a path that reached us from `fs::canonicalize` carries `\\?\`,
/// and without normalising it `\\?\C:\Windows` would not compare
/// equal to `C:\Windows` and the forbidden-root check would silently pass.
fn normalise(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    let stripped = s.strip_prefix(r"\\?\").unwrap_or(&s);
    let trimmed = stripped.trim_end_matches(['\\', '/']);

    // Restore the separator for a bare drive letter: trimming turned `C:\` into
    // `C:`, which means "current directory on C:", an entirely different path.
    let restored = if trimmed.len() == 2 && trimmed.ends_with(':') {
        format!("{trimmed}\\")
    } else {
        trimmed.to_string()
    };

    // Windows paths are case-insensitive, so compare in a single case. Only the
    // drive letter is upcased — lowercasing the whole path would make the
    // message shown to the user look wrong.
    let mut chars: Vec<char> = restored.chars().collect();
    if chars.len() >= 2 && chars[1] == ':' {
        chars[0] = chars[0].to_ascii_uppercase();
    }
    return PathBuf::from(chars.into_iter().collect::<String>());
}

/// What:
///     `fn is_volume_root(path: &Path) -> bool` computes `is volume root` as part of this file.
/// Why:
///     This file needs `is_volume_root` to is volume root as part of its job:
///     Guard rails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function is_volume_root(path: Path): boolean;
/// ```
fn is_volume_root(path: &Path) -> bool {
    let s = path.to_string_lossy();
    // `C:\`
    if s.len() == 3 && s.as_bytes()[1] == b':' && (s.ends_with('\\') || s.ends_with('/')) {
        return true;
    }
    // `\\server\share` with nothing after it.
    if let Some(rest) = s.strip_prefix(r"\\") {
        return rest
            .split(['\\', '/'])
            .filter(|p| return !p.is_empty())
            .count()
            <= 2;
    }
    return false;
}

/// Reject a plan that would create more rules than a single watch may.
pub fn check_watch_cap(
    planned_adds: usize,
    label: &str,
) -> Result<()> {
    if planned_adds > MAX_RULES_PER_WATCH {
        return Err(WfwcError::Invalid(format!(
            "watch {label} would create {planned_adds} rules, over the per-watch cap of \
             {MAX_RULES_PER_WATCH}\n\
             hint: narrow it with --exclude or --max-depth, or raise the cap with \
             --max-rules if this is genuinely intended"
        )));
    }
    return Ok(());
}

/// Reject a plan that would push the machine over the total wfwc rule cap.
pub fn check_total_cap(
    existing: usize,
    plan: &Plan,
) -> Result<()> {
    let after = existing + plan.adds();
    if after > MAX_RULES_TOTAL {
        return Err(WfwcError::Invalid(format!(
            "this would bring wfwc to {after} rules, over the total cap of {MAX_RULES_TOTAL}\n\
             (currently {existing}, this plan adds {})\n\
             hint: Windows expands each rule into several WFP filters; performance \
             degrades in the low thousands",
            plan.adds()
        )));
    }
    return Ok(());
}

/// Whether a plan is large enough to warrant asking first.
pub fn needs_confirmation(plan: &Plan) -> bool {
    return plan.len() > CONFIRM_THRESHOLD;
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `guard.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "guard_tests.rs"]
mod tests;
