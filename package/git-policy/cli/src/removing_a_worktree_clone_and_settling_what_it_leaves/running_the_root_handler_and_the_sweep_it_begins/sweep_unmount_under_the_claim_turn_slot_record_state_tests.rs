//! Controls of the mount table reading that lets a removal go on without an unmount.

use super::{
    the_table_names_the_clone_or_its_slot,
    the_table_proves_the_clone_unmounted,
};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
    parse_mount_table,
};
use std::path::Path;

/// The dataset every control asks about.
const CLONE: &str = "pool/clones/topic";

/// The slot every control asks about.
const SLOT: &str = "/checkout/.claude/worktrees/topic";

/// The rows of a table with the root and the checkout,
/// and one more line when the control names it.
fn rows_with(line: &str) -> Vec<MountFacts> {
    let table: String = format!(
        "28 1 0:26 / / rw,relatime shared:1 - zfs pool/root rw\n63 28 0:51 / /checkout rw,relatime shared:9 - zfs pool/checkout rw\n{line}"
    );
    return parse_mount_table(table.as_bytes());
}

/// Whether a table proves the clone unmounted.
fn proves(rows: &[MountFacts]) -> bool {
    return the_table_proves_the_clone_unmounted(rows, CLONE, Path::new(SLOT));
}

/// A table that lists the checkout and no mount of the clone proves it unmounted.
#[test]
fn a_table_without_the_clone_proves_it_unmounted() {
    let rows: Vec<MountFacts> = rows_with("");
    assert_eq!(rows.len(), 2, "both rows are read");
    assert!(proves(rows.as_slice()));
}

/// The clone at its slot is mounted.
#[test]
fn the_clone_at_its_slot_is_not_unmounted() {
    let rows: Vec<MountFacts> =
        rows_with(format!("91 63 0:77 / {SLOT} rw shared:20 - zfs {CLONE} rw\n").as_str());
    assert_eq!(rows.len(), 3, "the clone's row is read");
    assert!(!proves(rows.as_slice()));
}

/// A clone mounted at another place is still in use,
/// so its removal is not let through.
#[test]
fn the_clone_at_another_place_is_not_unmounted() {
    let rows: Vec<MountFacts> =
        rows_with(format!("91 63 0:77 / /elsewhere rw shared:20 - zfs {CLONE} rw\n").as_str());
    assert!(!proves(rows.as_slice()));
}

/// Another mount at the slot is not the clone's,
/// and it keeps the slot in use.
#[test]
fn another_mount_at_the_slot_is_not_let_through() {
    let rows: Vec<MountFacts> =
        rows_with(format!("91 63 0:77 / {SLOT} rw shared:20 - tmpfs tmpfs rw\n").as_str());
    assert!(!proves(rows.as_slice()));
}

/// A table without rows was not read,
/// and it proves nothing.
#[test]
fn a_table_without_rows_proves_nothing() {
    let rows: Vec<MountFacts> = Vec::new();
    assert!(!the_table_names_the_clone_or_its_slot(
        rows.as_slice(),
        CLONE,
        Path::new(SLOT)
    ));
    assert!(!proves(rows.as_slice()));
}
