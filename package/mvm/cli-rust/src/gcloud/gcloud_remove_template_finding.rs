//! What:
//!     Finds,
//!     in one disks listing,
//!     the disks that belong to the typed name:
//!     the kept template disks carrying it and the disks a run of that name left.
//! Why:
//!     One listing read whole cannot split a disk a saving run labels between two listings,
//!     and its expiry check keeps today's words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{remove-template,run-commit-kept-disk-expiry}.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The kept-disk lifetime override comes from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the borrowed path type of the lock folder.
/// What:
///     `Path` borrows a filesystem path.
///     Its sibling `PathBuf` owns one.
/// Why:
///     The lock check takes the home folder by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's kept-disk lifetime variable is read after JavaScript trimmed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(process.env.MVM_GCLOUD_KEPT_DISK_LIFETIME_MS.trim());
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the machine-name prefix.
/// What:
///     `VM_PREFIX` is the text `mvm-`.
///     Its sibling is today's `VM_PREFIX`.
/// Why:
///     A caller may type either `wt-a` or `mvm-wt-a`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VM_PREFIX } from '../../config.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::VM_PREFIX;

/// Import `is_kept_template` of `gcloud_destroy_answer`.
use crate::gcloud::gcloud_destroy_answer::is_kept_template;
/// Import the disk record type and the kept-template check.
/// What:
///     `GcloudDisk` holds name,
/// zone,
/// labels and creation time;
///     `is_kept_template` filters template disks.
///     Their sibling is today's `GcloudDisk` type and listing filter.
/// Why:
///     The matched disks and the expiry sweep read labels from these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GcloudDisk } from './types.ts';
/// ```
use crate::gcloud::gcloud_disk_reading::GcloudDisk;

/// Import the kept-disk wait constants and label names.
/// What:
///     `RUN_COMMIT_RUN_LABEL` and `RUN_COMMIT_TEMPLATE_LABEL` name the two disk labels.
///     Their sibling is today's `run-commit-disk-owner.ts`.
/// Why:
///     A template removal reads its labels by today's names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_COMMIT_RUN_LABEL, RUN_COMMIT_TEMPLATE_LABEL } from './run-commit-disk-owner.ts';
/// ```
use crate::gcloud::gcloud_destroy_waiting_and_kept_connections::{
    RUN_COMMIT_RUN_LABEL,
    RUN_COMMIT_TEMPLATE_LABEL,
};

/// Import the local run-commit lock reader.
/// What:
///     `lock_is_held` reads the run name's lock link.
///     Its sibling is today's `isRunCommitLockHeld`.
/// Why:
///     A kept disk whose template a live run locks is never swept here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isRunCommitLockHeld } from '../run-commit/run-commit-lock.ts';
/// ```
use crate::gcloud::run_commit_lock::lock_is_held;

/// Milliseconds in one day,
/// copied from `MS_PER_DAY` in `package/mvm/cli/src/backend/gcloud/run-commit-kept-disk-expiry.ts:51`.
pub(crate) const MS_PER_DAY: f64 = 86_400_000.0;

/// Environment variable overriding the kept disk's day lifetime,
/// copied from `RUN_COMMIT_KEPT_DISK_LIFETIME_ENV` in
/// `package/mvm/cli/src/backend/gcloud/run-commit-kept-disk-expiry.ts:67`.
pub(crate) const KEPT_DISK_LIFETIME_ENV: &str = "MVM_GCLOUD_KEPT_DISK_LIFETIME_MS";

/// Build the candidate template label values today's command accepts.
/// What:
///     `fn candidates_of(name) -> Vec<String>` answers the typed name,
///     followed by the name without mvm's prefix when it begins with that prefix.
///     Its sibling is today's `candidateTemplateNames`.
/// Why:
///     A caller may type either `wt-a` or `mvm-wt-a`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidateTemplateNames(name: string): string[] { if (!name.startsWith(VM_PREFIX)) return [name]; return [name, name.slice(VM_PREFIX.length)]; }
/// ```
pub(crate) fn candidates_of(name: &str) -> Vec<String> {
    let mut candidates: Vec<String> = vec![name.to_owned()];
    if let Some(stripped) = name.strip_prefix(VM_PREFIX) {
        candidates.push(stripped.to_owned());
    }
    return candidates;
}

/// Say whether one list of names holds a text.
/// What:
///     `fn includes(names: &[String], value: &str) -> bool` compares `value` with each entry.
///     Its sibling is today's `Array.prototype.includes`.
/// Why:
///     Today's filters and except lists test membership this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const includes = (names: readonly string[], value: string) => names.includes(value);
/// ```
pub(crate) fn includes(
    names: &[String],
    value: &str,
) -> bool {
    return names.iter().any(|entry| return entry == value);
}

/// Read the kept template disk's lifetime in milliseconds.
/// What:
///     `fn kept_disk_lifetime_ms() -> f64` reads `MVM_GCLOUD_KEPT_DISK_LIFETIME_MS`,
///     JavaScript-trimmed and parsed as a number,
///     and answers it when finite and positive,
///     else one day.
///     Its sibling is today's `keptDiskLifetimeMs`.
/// Why:
///     A kept template disk older than this is swept by today's background worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptDiskLifetimeMs(): number { const raw = (process.env.MVM_GCLOUD_KEPT_DISK_LIFETIME_MS ?? '').trim(); const parsed = Number(raw); if (raw !== '' && Number.isFinite(parsed) && parsed > 0) return parsed; return MS_PER_DAY; }
/// ```
pub(crate) fn kept_disk_lifetime_ms(who: &WhoAsked) -> f64 {
    let raw: &str = who
        .environment_text(KEPT_DISK_LIFETIME_ENV)
        .unwrap_or_default();
    let trimmed: &str = trim_javascript(raw);
    if trimmed.is_empty() {
        return MS_PER_DAY;
    }
    let Ok(parsed) = trimmed.parse::<f64>() else {
        return MS_PER_DAY;
    };
    if parsed.is_finite() && parsed > 0.0 {
        return parsed;
    }
    return MS_PER_DAY;
}

/// Say whether one template disk would be swept by today's background worker.
/// What:
///     `fn is_expired_unused_template_disk(disk, now_ms, home) -> bool` requires mvm's ownership label,
///     a readable creation time at least one lifetime ago,
///     no machine using the disk,
///     and no live local lock on its template name.
///     Its sibling is today's `isExpiredUnusedKeptRunCommitDisk`.
/// Why:
///     Today's remove-template starts a detached background sweep for such a disk,
/// which this program hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isExpiredUnusedKeptTemplateDisk(disk, nowMs): Promise<boolean> { ... }
/// ```
pub(crate) fn is_expired_unused_template_disk(
    who: &WhoAsked,
    disk: &GcloudDisk,
    now_ms: i64,
    home: &Path,
) -> bool {
    if !disk.used_by.is_empty() {
        return false;
    }
    let Some(created_at) = disk.created_at_ms else {
        return false;
    };
    if ((now_ms - created_at) as f64) < kept_disk_lifetime_ms(who) {
        return false;
    }
    let template_name: &str = disk
        .labels
        .get(RUN_COMMIT_TEMPLATE_LABEL)
        .map(String::as_str)
        .unwrap_or("");
    return !lock_is_held(home, template_name);
}

/// Find the disks of the typed name in one listing.
/// What:
///     `fn matched_disks(all_disks, candidates)` answers the kept template disks carrying a candidate label,
///     then the disks a run of a candidate name left without that label,
///     each with whether a run left it.
///     Its sibling is today's template and leftover filters in `gcloudRemoveCommitTemplate`.
/// Why:
///     One listing read whole cannot split a disk a saving run labels between two listings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchedDisks(allDisks, candidates) { return [...allDisks.filter(isKeptTemplateOfName), ...allDisks.filter(isLeftByThatName)]; }
/// ```
pub(crate) fn matched_disks<'a>(
    all_disks: &'a [GcloudDisk],
    candidates: &[String],
) -> Vec<(&'a GcloudDisk, bool)> {
    let mut disks: Vec<(&GcloudDisk, bool)> = Vec::new();
    let mut left_disks: Vec<(&GcloudDisk, bool)> = Vec::new();
    for disk in all_disks.iter() {
        let template_label: &str = disk
            .labels
            .get(RUN_COMMIT_TEMPLATE_LABEL)
            .map(String::as_str)
            .unwrap_or("");
        if is_kept_template(disk) && includes(candidates, template_label) {
            disks.push((disk, false));
            continue;
        }
        if disk.labels.get("mvm").map(String::as_str) != Some("true") {
            continue;
        }
        if !template_label.is_empty() {
            continue;
        }
        let run_label: &str = disk
            .labels
            .get(RUN_COMMIT_RUN_LABEL)
            .map(String::as_str)
            .unwrap_or("");
        if includes(candidates, run_label) {
            left_disks.push((disk, true));
        }
    }
    for disk in left_disks {
        disks.push(disk);
    }
    return disks;
}
