//! What:
//!  The values one configuration listing answers for a key,
//!  as either face of the push settings reads them.
//! Why:
//!  The snapshot face and the in-process listing face need the same last-value and every-value answers,
//!  and keeping them beside the settings that use them keeps both faces saying the same thing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! valuesOf(snapshot, key): string[];
//! lastOf(snapshot, key): string;
//! listedValues(listed, key): string[];
//! lastListedEntry(listed, key): string;
//! listedBool(listed, key): boolean;
//! ```

/// Import the parsed configuration snapshot a key's values are read from.
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::ConfigSnapshot;
/// Import one entry of an in-process configuration listing.
use crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::merged_configuration_listing::ListedEntry;
/// Import Git's own boolean spelling for a configured mirror.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::turning_the_text_of_a_git_settings_file_into_entries::repo_read_config_text::parse_bool;

/// Every value of `key` in the snapshot,
/// in listing order;
/// a key written without `=` reads as an empty value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshot.entries.filter((entry) => entry.key === key).map((entry) => entry.value ?? '')
/// ```
pub(super) fn values_of(
    snapshot: &ConfigSnapshot,
    key: &str,
) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    for entry in snapshot.entries() {
        if entry.key != key {
            continue;
        }
        values.push(match entry.value.as_deref() {
            Some(bytes) => String::from_utf8_lossy(bytes).into_owned(),
            None => String::new(),
        });
    }
    return values;
}

/// The last value of `key`,
/// empty when it is not set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// valuesOf(snapshot, key).at(-1) ?? ''
/// ```
pub(super) fn last_of(
    snapshot: &ConfigSnapshot,
    key: &str,
) -> String {
    return values_of(snapshot, key).pop().unwrap_or_default();
}

/// What:
///  Every value of `key` in an in-process listing,
///  in order.
/// Why:
///   The settings need every value of a multi-valued key,
///  as `values_of` reads them from a snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listedValues(listed, key); // string[]
/// ```
pub(super) fn listed_values(
    listed: &[ListedEntry],
    key: &str,
) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    for item in listed {
        if item.entry.key != key {
            continue;
        }
        values.push(match item.entry.value.as_deref() {
            Some(bytes) => String::from_utf8_lossy(bytes).into_owned(),
            None => String::new(),
        });
    }
    return values;
}

/// What:
///  The last value of `key` in an in-process listing,
///  empty when absent.
/// Why:
///   Git uses the last value of a key,
///  as `last_of` reads it from a snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listedValues(listed, key).at(-1) ?? ''
/// ```
pub(super) fn last_listed_entry(
    listed: &[ListedEntry],
    key: &str,
) -> String {
    return listed_values(listed, key).pop().unwrap_or_default();
}

/// What:
///  Whether the last value of `key` in an in-process listing is true.
/// Why:
///   A mirror remote is read with Git's own boolean spelling,
///  as `bool_value` reads it from a snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseBool(lastValue(listed, key)) === true
/// ```
pub(super) fn listed_bool(
    listed: &[ListedEntry],
    key: &str,
) -> bool {
    let mut found: Option<Option<&[u8]>> = None;
    for item in listed {
        if item.entry.key == key {
            found = Some(item.entry.value.as_deref());
        }
    }
    return matches!(found, Some(value) if parse_bool(value) == Some(true));
}
