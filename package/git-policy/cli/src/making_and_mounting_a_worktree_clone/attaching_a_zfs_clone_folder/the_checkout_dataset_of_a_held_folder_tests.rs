//! What:
//!  Check the mount-table boundary before any request for a ZFS dataset's GUID.
//! Why:
//!  A shared device or the right filesystem name alone cannot prove a checkout's identity.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert.equal(sourceOfCheckout(checkoutMount, checkout), checkoutDataset);
//! ```

use super::{refused_mount, source_of_checkout};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
    parse_mount_table,
};
use std::path::Path;

/// A checkout at a named mount point and a dataset named independently of that path.
const CHECKOUT: &str = "/work/checkout";
/// A source as written by the kernel in the mount table.
const DATASET: &str = "pool/home/checkout";

/// What:
///  Read an example mount table with one chosen root and propagation field.
/// Why:
///  Use the production parser so each case reaches the same fields as the running service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mount = checkoutMount("/", "shared:7");
/// ```
fn checkout_mount(
    root: &str,
    propagation: &str,
) -> MountFacts {
    let line = format!("48 31 0:42 {root} {CHECKOUT} rw{propagation} - zfs {DATASET} rw\n");
    return parse_mount_table(line.as_bytes())
        .pop()
        .expect("one checkout mount");
}

/// A whole shared mount supplies evidence only at the canonical checkout itself.
#[test]
fn the_dataset_must_be_mounted_at_the_checkout() {
    let canonical = Path::new(CHECKOUT);
    let mut mount = checkout_mount("/", " shared:7");
    assert_eq!(
        source_of_checkout(&mount, canonical).expect("shared ZFS mount"),
        Some(DATASET)
    );
    assert_eq!(
        source_of_checkout(&mount, &canonical.join("child")).expect("another folder"),
        None
    );
    assert!(source_of_checkout(&checkout_mount("/child", " shared:7"), canonical).is_err());
    mount.filesystem_type = String::from("btrfs");
    assert_eq!(
        source_of_checkout(&mount, canonical).expect("another filesystem"),
        None
    );
}

/// A private,
/// slave or unbindable mount cannot supply a checkout proof.
#[test]
fn only_a_shared_mount_can_supply_a_checkout_guid() {
    for propagation in [
        "",
        " master:7",
        " unbindable",
    ] {
        let mount = checkout_mount("/", propagation);
        assert_eq!(mount.optional_fields.join(" "), propagation.trim());
        let error = source_of_checkout(&mount, Path::new(CHECKOUT))
            .expect_err("a non-shared mount must never supply a checkout proof");
        let said = refused_mount(Path::new(CHECKOUT), &error).message();
        assert_eq!(said.matches(CHECKOUT).count(), 1);
        assert!(said.contains("shared ZFS mount"));
        for field in &mount.optional_fields {
            assert!(said.contains(field), "{said}");
        }
        assert!(!said.contains("ACL"), "{said}");
        assert!(!said.contains(".."), "{said}");
    }
    let both: MountFacts = checkout_mount("/", " shared:9 master:7");
    assert_eq!(
        source_of_checkout(&both, Path::new(CHECKOUT)).expect("shared and slave still counts shared"),
        Some(DATASET)
    );
}
