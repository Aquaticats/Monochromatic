//! What:
//!  What a wrapper release requires of the btrfs controls on this host:
//!  the task,
//!  its deadline,
//!  the required control names and the nextest output readers.
//! Why:
//!  The release gate judges a run by the passing status lines it printed,
//!  not by its exit status alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const hostControlTask = '//package/git-policy/cli:native.test.host.btrfs';
//! export function statusNamesOf({ line, tag }) { ... }
//! ```

/// What:
///  Imports the typed control name shared with the gate and runner.
///  The sibling shape is a tuple of two strings,
///  which would hide which text is the binary and which the test.
/// Why:
///  Every reader returns and every required entry uses the same pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostControlName = { readonly suite: string; readonly test: string };
/// ```
use crate::smoke_execution_host_control_records::HostControlName;

/// What:
///  `HOST_CONTROL_TASK` is the Pants target whose run is the release evidence.
///  `&'static str` is baked into the binary and needs no allocation;
///  the sibling `String` would allocate for a constant.
/// Why:
///  The runner invokes it and the gate's waiting line names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const hostControlTask = '//package/git-policy/cli:native.test.host.btrfs';
/// ```
pub const HOST_CONTROL_TASK: &str = "//package/git-policy/cli:native.test.host.btrfs";

/// What:
///  `HOST_CONTROL_LIMIT_SECONDS` is the deadline in seconds for the host run.
///  `u64` is the wide unsigned sibling of `u32` and `i64`,
///  large enough for a run bound and matching `Duration::from_secs`.
/// Why:
///  A run that hangs is stopped and refuses the release instead of holding it open forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const hostControlLimitSeconds = 10_800;
/// ```
pub const HOST_CONTROL_LIMIT_SECONDS: u64 = 10_800;

/// What:
///  `MEASURED_FULL_RUN_SECONDS` is the measured full run the deadline sizes from.
///  `u64` matches the deadline seconds and the sibling `i64` would allow negative run lengths.
/// Why:
///  A deadline refusal quotes the measurement beside the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const measuredFullRunSeconds = 3_286;
/// ```
pub const MEASURED_FULL_RUN_SECONDS: u64 = 3_286;

/// What:
///  `MEASURED_FULL_RUN_DATE` is the ISO date of that measurement.
///  `&'static str` is the borrowed static text the sentence interpolates;
///  the sibling `String` would need allocation.
/// Why:
///  A deadline refusal names when the measured run was taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const measuredFullRunDate = '2026-11-10';
/// ```
pub const MEASURED_FULL_RUN_DATE: &str = "2026-11-10";

/// What:
///  `MILLISECONDS_PER_SECOND` converts a deadline in seconds to milliseconds.
///  `u64` multiplies with the other whole-number bounds without a cast.
/// Why:
///  The constant keeps the conversion named in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const millisecondsPerSecond = 1_000;
/// ```
pub const MILLISECONDS_PER_SECOND: u64 = 1_000;

/// What:
///  `PASSING_TAG` is the word nextest prints before a passing test's status line.
///  `&'static str` avoids allocating on every parsed line;
///  the sibling `String` would allocate a copy for one fixed word.
/// Why:
///  Both the gate and fixture readers ask for passing lines by this tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const passingTag = 'PASS';
/// ```
pub const PASSING_TAG: &str = "PASS";

/// What:
///  `FAILING_TAG` is the word nextest prints before a failing test's status line.
///  `&'static str` matches `PASSING_TAG` and needs no allocation.
/// Why:
///  The gate names failing controls and notices other failures by this tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const failingTag = 'FAIL';
/// ```
pub const FAILING_TAG: &str = "FAIL";

/// What:
///  `OTHER_FILESYSTEM_REASON` is the one not-run reason a btrfs host prints.
///  `&'static str` is the constant substring searched in each line;
///  the sibling `String` would allocate when only a slice is needed.
/// Why:
///  A control that needs another filesystem is a skip rather than a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const otherFilesystemReason = 'needs a filesystem that is not btrfs';
/// ```
const OTHER_FILESYSTEM_REASON: &str = "needs a filesystem that is not btrfs";

/// What:
///  `NOT_RUN_MARKER` is the text a control prints when it found nothing to check.
///  `&'static str` is searched in captured output lines without allocating.
/// Why:
///  Any such line from a control other than the one off-btrfs skip refuses the release,
///  and the rented gate verdict reads the same marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notRunMarker = 'BTRFS CONTROL NOT RUN';
/// ```
pub const NOT_RUN_MARKER: &str = "BTRFS CONTROL NOT RUN";

/// What:
///  `REQUIRED_SOURCE_LINES` holds the status-line pairs a green run must show,
///  one from the ioctls,
///  one from the migration and one binary-level control.
///  Each pair is a tuple of static text because the table is a compile-time constant;
///  the sibling `String` array would allocate on each call.
/// Why:
///  A renamed or missing control refuses the release until this table changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const requiredHostControls: readonly HostControlName[] = [ ... ];
/// ```
const REQUIRED_SOURCE_LINES: [(&str, &str); 3] = [
    (
        "monochromatic-git-policy-cli",
        "linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::tests::btrfs_create_snapshot_and_destroy_each_work_once",
    ),
    (
        "monochromatic-git-policy-cli",
        "linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::subvolume_btrfs_tests::a_real_migration_makes_subvolumes_and_clones_file_data",
    ),
    (
        "monochromatic-git-policy-cli::native_binary",
        "worktree_ladder::a_worktree_added_from_the_main_checkout_is_a_subvolume",
    ),
];

/// What:
///  `required_host_controls` builds the three required pairs as owned records.
///  `Vec` owns the strings the fixtures and comparisons need;
///  the sibling static table would leave callers borrowing a constant.
/// Why:
///  Every caller compares observed names against the same required list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// requiredHostControls
/// ```
pub fn required_host_controls() -> Vec<HostControlName> {
    // `Vec::new` collects the three owned names.
    let mut controls: Vec<HostControlName> = Vec::new();
    for (suite, test) in REQUIRED_SOURCE_LINES {
        // `push` adds one owned pair copied from the static table.
        controls.push(HostControlName {
            // `.to_owned()` allocates the suite text for the record.
            suite: suite.to_owned(),
            // `.to_owned()` allocates the test text for the record.
            test: test.to_owned(),
        });
    }
    // `controls` holds the required list in table order.
    return controls;
}

/// What:
///  `status_names_of` reads one nextest status line for a tag and returns the binary and test name,
///  or no entries when the line is another shape.
///  `line` and `tag` are borrowed because the line is already captured text;
///  the sibling owned `String` parameters would copy each line.
/// Why:
///  The reporter prints `PASS [ 0.176s] (1/1) <binary> <test name>`,
///  and the gate scans the line in one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function statusNamesOf({ line, tag }) {
///   const trimmed = line.trimStart();
///   if (!trimmed.startsWith(`${tag} [`)) return [];
///   const durationEnd = trimmed.indexOf(']');
///   if (durationEnd === -1) return [];
///   const counterEnd = trimmed.indexOf(')', durationEnd);
///   if (counterEnd === -1) return [];
///   const name = trimmed.slice(counterEnd + 1).trim();
///   const boundary = name.indexOf(' ');
///   if (boundary === -1) return [];
///   const suite = name.slice(0, boundary);
///   const test = name.slice(boundary + 1).trim();
///   if (suite === '' || test === '') return [];
///   return [{ suite, test }];
/// }
/// ```
pub fn status_names_of(
    line: &str,
    tag: &str,
) -> Vec<HostControlName> {
    // `trim_start` drops the reporter's leading progress indent.
    let trimmed: &str = line.trim_start();
    // `format!` builds the exact tag-and-space prefix nextest prints.
    let opening: String = format!("{tag} [");
    if !trimmed.starts_with(opening.as_str()) {
        // `Vec::new` is the empty answer for a line with another tag or shape.
        return Vec::new();
    }
    // `find` locates the closing bracket of the duration.
    let duration_end: Option<usize> = trimmed.find(']');
    let Some(duration_index) = duration_end else {
        // `Vec::new` is the empty answer when the duration bracket is missing.
        return Vec::new();
    };
    // `find` from the duration bracket locates the closing counter parenthesis.
    let rest_after_duration: &str = &trimmed[duration_index..];
    let counter_offset: Option<usize> = rest_after_duration.find(')');
    let Some(counter_offset_index) = counter_offset else {
        // `Vec::new` is the empty answer when the counter parenthesis is missing.
        return Vec::new();
    };
    let counter_end: usize = duration_index + counter_offset_index;
    // `trim` removes spaces between the counter and the names and trailing spaces.
    let name: &str = trimmed[counter_end + 1..].trim();
    // `find` separates the binary from the test name at the first space.
    let boundary: Option<usize> = name.find(' ');
    let Some(boundary_index) = boundary else {
        // `Vec::new` is the empty answer when no test name follows the binary.
        return Vec::new();
    };
    let suite: &str = &name[..boundary_index];
    // `trim` removes extra spaces before the test name.
    let test: &str = name[boundary_index + 1..].trim();
    if suite.is_empty() || test.is_empty() {
        // `Vec::new` is the empty answer for a missing binary or test name.
        return Vec::new();
    }
    // `vec!` wraps the one parsed pair in the result list.
    return vec![HostControlName {
        // `.to_owned()` owns the parsed binary text.
        suite: suite.to_owned(),
        // `.to_owned()` owns the parsed test text.
        test: test.to_owned(),
    }];
}

/// What:
///  `names_in` collects every status pair of one tag in the order the output printed them.
///  `output` is borrowed captured text;
///  `Vec` owns the pairs because the caller keeps them after the output borrow ends.
/// Why:
///  Passing and failing lines both appear in nextest output and are read by tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function namesIn({ output, tag }) {
///   return output.split('\n').flatMap(line => statusNamesOf({ line, tag }));
/// }
/// ```
pub fn names_in(
    output: &str,
    tag: &str,
) -> Vec<HostControlName> {
    // `Vec::new` collects every matching pair in line order.
    let mut names: Vec<HostControlName> = Vec::new();
    for line in output.split('\n') {
        // `extend` keeps the line's pair, if any, in order.
        names.extend(status_names_of(line, tag));
    }
    // `names` holds the matches in output order.
    return names;
}

/// What:
///  `not_run_lines` returns the control-written lines that say a control did not run,
///  trimmed and without nextest's summary repeat.
///  `String` owns each trimmed line because the returned list outlives the output borrow;
///  the sibling `&str` list would borrow from one temporary output.
/// Why:
///  A control that did not run is not evidence,
///  while the summary's `not run:` line repeats it without a reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function notRunLines(output) {
///   return output.split('\n')
///     .filter(line => line.includes(notRunMarker))
///     .map(line => line.trim())
///     .filter(line => !line.startsWith('not run: '));
/// }
/// ```
pub fn not_run_lines(output: &str) -> Vec<String> {
    // `Vec::new` collects the trimmed lines in output order.
    let mut lines: Vec<String> = Vec::new();
    for candidate in output.split('\n') {
        if !candidate.contains(NOT_RUN_MARKER) {
            continue;
        }
        // `trim` removes the indent around the control's line.
        let trimmed: &str = candidate.trim();
        if trimmed.starts_with("not run: ") {
            continue;
        }
        // `.to_owned()` owns the trimmed line in the result list.
        lines.push(trimmed.to_owned());
    }
    // `lines` holds only the control's own not-run lines.
    return lines;
}

/// What:
///  `needs_another_filesystem` tells whether a not-run line gives the one off-btrfs reason a btrfs host prints.
///  `line` is borrowed because only a substring test is needed;
///  the sibling `String` parameter would copy it.
/// Why:
///  That skip does not refuse the release,
///  while any other not-run line does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function needsAnotherFilesystem(line) {
///   return line.includes(otherFilesystemReason);
/// }
/// ```
pub fn needs_another_filesystem(line: &str) -> bool {
    // `contains` checks the constant reason inside the borrowed line.
    return line.contains(OTHER_FILESYSTEM_REASON);
}

/// What:
///  `last_lines` returns the last ten non-empty lines of a run's output,
///  each trimmed.
///  `String` owns each trimmed line because the caller may keep it after the output borrow ends;
///  the sibling `&str` list would borrow from one temporary output.
/// Why:
///  A run that failed without naming a test still quotes its last lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function lastLines(output) {
///   return output.split('\n')
///     .filter(line => line.trim() !== '')
///     .slice(-10)
///     .map(line => line.trim());
/// }
/// ```
pub fn last_lines(output: &str) -> Vec<String> {
    // `Vec::new` collects every non-empty trimmed line first.
    let mut non_empty: Vec<String> = Vec::new();
    for candidate in output.split('\n') {
        // `trim` removes spaces around the line before the emptiness test.
        let trimmed: &str = candidate.trim();
        if trimmed.is_empty() {
            continue;
        }
        // `.to_owned()` owns the trimmed line because `slice(-10)` keeps it.
        non_empty.push(trimmed.to_owned());
    }
    // `len` decides how many leading lines to drop for the last ten.
    let line_count: usize = non_empty.len();
    let kept_count: usize = 10;
    if line_count <= kept_count {
        // `non_empty` already holds the last ten or fewer lines.
        return non_empty;
    }
    // `into_iter().skip(...)` keeps the last ten lines in their original order.
    let kept: Vec<String> = non_empty
        .into_iter()
        .skip(line_count - kept_count)
        .collect();
    // `kept` holds the last ten non-empty trimmed lines.
    return kept;
}

/// What:
///  Declares the sibling tests for the captured requirement cases.
/// Why:
///  Constants and every parsing branch are held by that fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './native-release-host-control-requirements.ts';
/// ```
#[cfg(test)]
#[path = "smoke_execution_host_control_requirements_tests.rs"]
mod smoke_execution_host_control_requirements_tests;
