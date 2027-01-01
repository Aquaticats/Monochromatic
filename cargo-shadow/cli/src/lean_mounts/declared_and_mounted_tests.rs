//! The tests of the reading of the two files that say what is mounted and what a register declares.

use std::path::{
    Path,
    PathBuf,
};

use super::{
    DeclaredMounts,
    declared_mounts,
    mounted_mount_points,
};
use crate::test_scratch::scratch;

/// A register as `/etc/fstab` is written:
/// comments,
/// a blank line,
/// a row with two fields,
/// and a mount point whose name holds a space.
fn register(home: &Path) -> String {
    let build = home.join(".cargo/build");
    return format!(
        "# /etc/fstab: static file system information\n\
         UUID=6f6ba8f2-1a37-4f70-9d4e-0a1f2b3c4d5e /boot vfat defaults 0 2\n\
         /dev/nvme0n1p2 none swap defaults 0 0\n\
         zpcachyos/nosnap/cargo-build {build} zfs defaults 0 0\n\
         tank/scratch /mnt/tank\\040scratch zfs defaults 0 0\n",
        build = build.display()
    );
}

/// Two lines of a mount table,
/// in the form `proc(5)` gives them,
/// with the mount point whose name holds a space escaped the way the kernel writes it.
fn table(home: &Path) -> String {
    let build = home.join(".cargo/build");
    return format!(
        "25 1 0:22 / / rw,noatime shared:1 - zfs zpcachyos/ROOT/cos/home rw,xattr\n\
         96 25 0:48 / {build} rw,relatime shared:44 - zfs zpcachyos/nosnap/cargo-build rw\n",
        build = build.display()
    );
}

/// What:
/// `fn named(found: DeclaredMounts) -> Vec<PathBuf>` is the names a reading answered,
/// and a failure that says a file was read as names is a failure of the reading.
/// Why:
/// Every assertion below is about a set of mount points,
/// so one accessor keeps the assertions about one thing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = (found: DeclaredMounts): string[] => { if (found.kind !== 'names') throw new Error(`not names: ${JSON.stringify(found)}`); return found.names; };
/// ```
fn named(found: DeclaredMounts) -> Vec<PathBuf> {
    return match found {
        DeclaredMounts::Names(names) => names,
        other => panic!("a file that was read answers names, not {other:?}"),
    };
}

#[test]
fn a_register_names_the_mount_point_of_every_row_and_skips_comments_and_blank_lines() {
    let root = scratch();
    let home = root.path().join("home");
    let build = home.join(".cargo/build");
    let found: Vec<PathBuf> = named(declared_mounts(&register(&home)));
    assert_eq!(
        found,
        vec![
            PathBuf::from("/boot"),
            PathBuf::from("none"),
            build,
            PathBuf::from("/mnt/tank scratch"),
        ],
        "every row but the comment and the blank line names its mount point: {found:?}"
    );
}

#[test]
fn a_mount_table_line_names_its_fifth_field_as_the_mount_point() {
    let root = scratch();
    let home = root.path().join("home");
    let build = home.join(".cargo/build");
    let found: Vec<PathBuf> = named(mounted_mount_points(&table(&home)));
    assert_eq!(
        found,
        vec![PathBuf::from("/"), build],
        "the mount point is the fifth field of each line: {found:?}"
    );
}

#[test]
fn a_mount_point_whose_name_holds_a_space_is_read_as_the_name_the_file_system_holds() {
    // What: `\040` is the space the kernel and `fstab(5)` write for a space in a mount point.
    // Why: a reader that compared the escaped spelling with a path would find no mount point at a folder whose name holds a space,
    // and would read an absent path under it as gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(named(declaredMounts('tank/x /mnt/a\\040b zfs defaults 0 0\n'))[0] === '/mnt/a b');
    // ```
    let found: Vec<PathBuf> = named(declared_mounts("tank/x /mnt/a\\040b zfs defaults 0 0\n"));
    assert_eq!(found, vec![PathBuf::from("/mnt/a b")], "{found:?}");
    let table: Vec<PathBuf> = named(mounted_mount_points(
        "1 0 0:1 / /mnt/a\\040b rw - zfs tank/x rw\n",
    ));
    assert_eq!(table, vec![PathBuf::from("/mnt/a b")], "{table:?}");
}

#[test]
fn a_file_with_text_that_names_no_mount_point_answers_an_empty_list() {
    // A control: the same readers over a register that holds only comments and a table that holds nothing.
    assert!(named(declared_mounts("# nothing\n\n")).is_empty());
    assert!(named(mounted_mount_points("")).is_empty());
}
