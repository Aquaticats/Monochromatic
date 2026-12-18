//! What:
//!  The reads that tell whether a locked holder runs in a service unit of this account's own user manager,
//!  and so whether the forced removal may stop that unit and go on.
//! Why:
//!  The owner's answer of 2026-11-23 stops such a unit through that manager
//!  (`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`,
//!  "A holder whose copy is locked (V10)"),
//!  and the design says the task's control-group line names that unit
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The locked holder,
//!  and the unit the wrapper may stop").
//!  The act weighs a locked holder by this read,
//!  and the stop names that unit to the manager.
//!  The reads are values,
//!  which is what lets a control show every refusal without a manager and without a lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const unit = theUnitOfTheAccountsManager(cgroupLine, ourUid); // throws NotTheAccountsUnit
//! ```

/// What:
///  The prefix of the one unified control-group line the kernel prints.
/// Why:
///  `/proc/<pid>/cgroup` prints one line per attached hierarchy and the
///  unified one alone names a unit this manager knows,
///  so a line of another hierarchy is not read at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNIFIED_HIERARCHY_PREFIX = '0::';
/// ```
pub const UNIFIED_HIERARCHY_PREFIX: &str = "0::";

/// What:
///  The start of the one segment of that line that names an account's user manager:
///  `user@` followed by the account's number and `.service`.
/// Why:
///  Only a unit inside that segment is one this account's own user manager runs,
///  and a holder of another account or of the system manager is not this case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCOUNT_MANAGER_SEGMENT = 'user@';
/// ```
pub const ACCOUNT_MANAGER_SEGMENT: &str = "user@";

/// What:
///  The suffix a segment must end with to be a service unit.
/// Why:
///  A `session-<n>.scope` is the person's own shell or a group of its processes,
///  and a scope is never stopped,
///  because a scope's stop ends whatever its creator put in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_UNIT_SUFFIX = '.service';
/// ```
pub const SERVICE_UNIT_SUFFIX: &str = ".service";

/// What:
///  Why a locked holder is not a service unit this account's own user manager may stop.
/// Why:
///  Each answer names a different next act for the person:
///  a holder of another manager is left alone,
///  and a scope is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NotTheAccountsUnit = 'not-the-accounts-manager' | 'not-a-service-unit';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NotTheAccountsUnit {
    /// The task's control-group line runs through no `user@<our number>.service`,
    /// so the holder belongs to another account or to the system manager.
    NotTheAccountsManager,
    /// The last segment is not a service unit,
    /// such as a `session-<n>.scope`.
    NotAServiceUnit,
}

impl NotTheAccountsUnit {
    /// What:
    ///  The word a report and the refusal's sentence name this answer by.
    /// Why:
    ///  A reader of a refusal asks which of the two it met,
    ///  and the sentence the person reads is `a_locked_holder`'s.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const word = answer.word(); // 'not-the-accounts-manager' | ...
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            NotTheAccountsUnit::NotTheAccountsManager => "not-the-accounts-manager",
            NotTheAccountsUnit::NotAServiceUnit => "not-a-service-unit",
        };
    }
}

/// What:
///  The service unit one task's control-group line names,
///  when that unit runs in this account's own user manager and is a service.
/// Why:
///  A unit outside the account's own manager cannot be stopped by this removal,
///  and a scope must never be stopped,
///  so the read answers a reason rather than a name it may not act on.
///
/// # Errors
/// The line runs through no `user@<our number>.service`,
/// its last segment is not a `.service` unit,
/// or it holds no unified line at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unit = await theUnitOfTheAccountsManager(cgroupLine, 0); // 'watcher.service'
/// ```
pub fn the_unit_of_the_accounts_manager(
    cgroup_line: &str,
    our_uid: u32,
) -> Result<String, NotTheAccountsUnit> {
    // What: the one unified line, found by its prefix; the others name hierarchies this manager does not run.
    // Why:  a line of another hierarchy would name a path no `user@<n>.service` segment begins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unified = cgroupLine.split('\n').find((line) => line.startsWith(UNIFIED_HIERARCHY_PREFIX));
    // ```
    let mut unified: Option<&str> = None;
    for line in cgroup_line.lines() {
        if line.starts_with(UNIFIED_HIERARCHY_PREFIX) {
            unified = Some(line);
            break;
        }
    }
    let Some(unified_line) = unified else {
        return Err(NotTheAccountsUnit::NotTheAccountsManager);
    };
    // What: the control-group path itself, with the prefix taken off.
    // Why:  only the segments after it name mounts' units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = unified.slice(UNIFIED_HIERARCHY_PREFIX.length);
    // ```
    let path: &str = unified_line
        .strip_prefix(UNIFIED_HIERARCHY_PREFIX)
        .unwrap_or(unified_line);
    // What: the segment this account's own user manager is named by, built from the number the caller read.
    // Why:  a holder of another account runs under another number's manager and is not this removal's to stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ours = `${ACCOUNT_MANAGER_SEGMENT}${ourUid}${SERVICE_UNIT_SUFFIX}`;
    // ```
    let ours: String = format!("{ACCOUNT_MANAGER_SEGMENT}{our_uid}{SERVICE_UNIT_SUFFIX}");
    // What: whether any segment of the path is that manager's own unit.
    // Why:  the design refuses a locked holder of another manager before any signal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!path.split('/').includes(ours)) throw 'not-the-accounts-manager';
    // ```
    let mut names_ours: bool = false;
    for segment in path.split('/') {
        if segment == ours {
            names_ours = true;
            break;
        }
    }
    if !names_ours {
        return Err(NotTheAccountsUnit::NotTheAccountsManager);
    }
    // What: the last segment that holds any text, which is the innermost unit or scope the task lives in.
    // Why:  that is the slice's own name, and only it says whether the task is a service unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const last = path.split('/').filter((s) => s !== '').at(-1);
    // ```
    let mut last: Option<&str> = None;
    for segment in path.split('/').rev() {
        if !segment.is_empty() {
            last = Some(segment);
            break;
        }
    }
    let Some(last_text) = last else {
        return Err(NotTheAccountsUnit::NotTheAccountsManager);
    };
    // What: a scope, a mount unit or a slice answers this, so it is never stopped.
    // Why:  a scope's stop ends whatever its creator put in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!last.endsWith(SERVICE_UNIT_SUFFIX)) throw 'not-a-service-unit';
    // ```
    if !last_text.ends_with(SERVICE_UNIT_SUFFIX) {
        return Err(NotTheAccountsUnit::NotAServiceUnit);
    }
    // What: the unit's own name, as the manager spells it.
    // Why:  the manager is asked for exactly this name, so the two reads cannot disagree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return last;
    // ```
    return Ok(String::from(last_text));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "a_locked_holders_own_unit_tests.rs"]
mod tests;
