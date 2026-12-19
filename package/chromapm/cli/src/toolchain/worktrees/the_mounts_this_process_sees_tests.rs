//! What:
//! Tests of the mount table reader's own parsing:
//! the field it reads a mount point from,
//! the octal escapes both files write,
//! and the lines that name no mount point at all.
//! Why:
//! A mount point this reader misreads is a folder the rule below cannot tell from one a file system is mounted at,
//! and the escaped spelling of a folder whose name holds a space is the boundary a reader written by hand gets wrong.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the mount points a mount table names', () => { it('reads the fifth field of every line', ...); });
//! ```

/// Imports the parser under test.
use super::the_mount_points_named;

/// Imports the borrowed path type the answer is held in.
use std::path::PathBuf;

/// Imports the scratch directories.
use crate::test_scratch::scratch;

/// A line of `/proc/self/mountinfo`,
/// in the shape `proc_pid_mountinfo(5)` gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aLine = (point: string): string => `36 35 98:0 /mnt1 ${point} rw,noatime master:1 - ext3 /dev/root rw,errors=continue`;
/// ```
fn a_line(point: &str) -> String {
    return format!(
        "36 35 98:0 /mnt1 {point} rw,noatime master:1 - ext3 /dev/root rw,errors=continue"
    );
}

#[test]
fn the_mount_point_is_the_fifth_field_of_every_line() {
    // What: the first field is an id and the fourth is the root, so a reader that counted from one end would answer
    //  "36" or "/mnt1" for the mount point.
    // Why: a wrong field is a folder the rule reads as mounted when nothing is there, which is the direction that
    //  removes.
    let root = scratch();
    let home = root.path().join("home");
    let mount_point = home.join("a-folder");
    let text: String = format!(
        "{}\n{}\n",
        a_line("/"),
        a_line(&mount_point.display().to_string())
    );
    let points: std::collections::BTreeSet<PathBuf> = the_mount_points_named(&text);
    assert!(points.contains(&PathBuf::from("/")), "{points:?}");
    assert!(
        points.contains(&mount_point),
        "{points:?}"
    );
    assert!(
        !points.contains(&PathBuf::from("36")),
        "the id is not a mount point: {points:?}"
    );
    assert!(
        !points.contains(&PathBuf::from("/mnt1")),
        "the root is not the mount point: {points:?}"
    );
}

#[test]
fn a_space_in_a_mount_points_name_is_read_back_as_the_space() {
    // What: both files write a space as `\040` and a tab as `\011` (`proc(5)`).
    // Why: a reader that compared the escaped spelling with a path would find no mount point at a folder whose name
    //  holds a space, so a lock below it would read as a lock that is not there.
    let root = scratch();
    let home = root.path().join("home");
    let text: String = format!(
        "{}\n",
        a_line(&format!(
            "{}/a\\040folder\\011with\\040a\\040tab",
            home.display()
        ))
    );
    let points: std::collections::BTreeSet<PathBuf> = the_mount_points_named(&text);
    assert!(
        points.contains(&home.join("a folder\twith a tab")),
        "the escapes are undone: {points:?}"
    );
}

#[test]
fn a_line_that_names_no_mount_point_names_none() {
    // What: a blank line, a line short of the fifth field, and a line whose fifth field is empty.
    // Why: a reader that took the last field of a short line would invent a folder, and one that panicked would end the
    //  command on a table another kernel wrote.
    let text: String = String::from("\n36 35 98:0\n36 35 98:0 /mnt1\n36 35 98:0 /mnt1 \n");
    let points: std::collections::BTreeSet<PathBuf> = the_mount_points_named(&text);
    assert!(
        points.is_empty(),
        "none of those lines names a mount point: {points:?}"
    );
}

#[test]
fn an_escape_that_is_not_three_octal_digits_stays_as_it_was_written() {
    // What: `\04` is short and `\08` is no octal digit, so neither is an escape.
    // Why: undoing a sequence that is not an escape would name a folder that is not the one the table named.
    let root = scratch();
    let home = root.path().join("home");
    let name = "a\\04b\\08c";
    let text: String = format!("{}\n", a_line(&format!("{}/{name}", home.display())));
    let points: std::collections::BTreeSet<PathBuf> = the_mount_points_named(&text);
    assert!(
        points.contains(&home.join(name)),
        "a sequence that is not an escape is left alone: {points:?}"
    );
}
