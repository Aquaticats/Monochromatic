//! The tests of the reading of a mount table's own fields,
//! and of where a bind mount's line leads.
//! Each state is written as the text `/proc/self/mountinfo` is written,
//! so no control mounts anything.

use std::path::{
    Path,
    PathBuf,
};

use super::{
    WhereTheBindsLead,
    mount_table_lines,
    where_the_binds_lead,
};

/// What:
/// `fn sources(leads: &WhereTheBindsLead, point: &Path) -> Vec<PathBuf>` is the folders a mount point's line leads into,
/// copied so one assertion can name them.
/// Why:
/// Every assertion below is about a list of folders,
/// and a borrowed slice cannot be compared with a list a failure prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sources = (leads: WhereTheBindsLead, point: string): string[] => [...leads.get(point) ?? []]
/// ```
fn sources(
    leads: &WhereTheBindsLead,
    point: &Path,
) -> Vec<PathBuf> {
    return leads.sources_of(point).to_vec();
}

/// What:
/// `fn folder(named: &str) -> PathBuf` is one path of a written mount table,
/// owned so an assertion can hold it.
/// Why:
/// Every expectation below is a list of owned paths,
/// and the reader answers owned paths too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = (named: string): string => named
/// ```
fn folder(named: &str) -> PathBuf {
    return PathBuf::from(named);
}

#[test]
fn a_line_names_its_fourth_field_as_the_folder_inside_its_file_system_and_its_fifth_as_the_mount_point()
 {
    // What: two lines of a table as the kernel writes it, one mounting a whole file system at `/` and one mounting a folder of
    // that file system at `/mnt/b`.
    // Why: the fourth field is what a bind mount's line is read for, and the fifth is what every question about a mount is asked
    // with; a reader that took the opts field, or the source field, would name no folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = mountTableLines(TABLE); assert(lines[1].root === '/data/x/y' && lines[1].point === '/mnt/b' && lines[1].device === '0:32');
    // ```
    let lines: Vec<super::MountLine> = mount_table_lines(
        "36 35 0:32 / / rw,relatime shared:1 - ext4 /dev/root rw\n121 36 0:32 /data/x/y /mnt/b rw,relatime shared:2 - ext4 /dev/root rw\n",
    );
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[0].root, folder("/"));
    assert_eq!(lines[0].point, folder("/"));
    assert_eq!(lines[1].root, folder("/data/x/y"));
    assert_eq!(lines[1].point, folder("/mnt/b"));
    assert_eq!(lines[1].device, "0:32");
}

#[test]
fn a_line_too_short_to_name_a_mount_point_is_skipped() {
    // What: a table whose second line holds only the identifier and the parent.
    // Why: a line that names no device, root or mount point is no line of this format, and reading a word of it that is not there
    // would name a folder the table does not hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(mountTableLines('36 35\n').length === 0); assert(mountTableLines('').length === 0);
    // ```
    assert!(mount_table_lines("36 35\n").is_empty());
    assert!(mount_table_lines("").is_empty());
    assert!(mount_table_lines("36 35 0:32 /  rw\n").is_empty());
}

#[test]
fn a_mount_point_whose_name_holds_a_space_is_read_as_the_name_the_file_system_holds() {
    // What: `\040` is the space the kernel writes for a space in the mount point or in the folder inside the file system.
    // Why: a reader that compared the escaped spelling with a folder would find no mount point at a folder whose name holds a
    // space, and would answer nothing about where the bind leads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = mountTableLines('1 0 0:1 /a\\040b /mnt/c\\040d rw - ext4 /dev/sda1 rw\n'); assert(lines[0].root === '/a b' && lines[0].point === '/mnt/c d');
    // ```
    let lines: Vec<super::MountLine> =
        mount_table_lines("1 0 0:1 /a\\040b /mnt/c\\040d rw - ext4 /dev/sda1 rw\n");
    assert_eq!(lines[0].root, folder("/a b"));
    assert_eq!(lines[0].point, folder("/mnt/c d"));
}

#[test]
fn a_bind_mount_of_a_folder_below_a_mounted_file_system_leads_into_that_file_system_s_own_mount_point()
 {
    // What: the dataset's file system is mounted at `/data`, and the folder `/data/x/y` of it is bound onto `/mnt/b`, so the
    // bind's line says its root is `/x/y`, which is a path inside that file system.
    // Why: this is the shape a bind mount is written in whenever its source's file system is mounted, and the folder the record
    // has to be asked about is `/data/x/y`, which no line names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leads = whereTheBindsLead(mountTableLines(TABLE)); assert(sources(leads, '/mnt/b') === ['/data/x/y']);
    // ```
    let lines: Vec<super::MountLine> = mount_table_lines(
        "36 35 0:32 / / rw - ext4 /dev/root rw\n200 36 8:1 / /data rw - ext4 /dev/loop0 rw\n121 36 8:1 /x/y /mnt/b rw - ext4 /dev/loop0 rw\n",
    );
    let leads: WhereTheBindsLead = where_the_binds_lead(&lines);
    assert_eq!(
        sources(&leads, &folder("/mnt/b")),
        vec![folder("/data/x/y")]
    );
    assert!(
        sources(&leads, &folder("/data")).is_empty(),
        "a mount of a whole file system leads nowhere new"
    );
}

#[test]
fn a_bind_mount_made_while_the_file_system_was_away_leads_into_the_mounted_root_file_system() {
    // What: the dataset is not mounted, so the bind's source is a folder of the root file system, and the bind's line says its
    // root is that folder's whole path and its device is the root file system's.
    // Why: this is the state the rented machine reached: the file system the source belonged to cannot be away while the bind
    // shows it, so the bind a person meets in that state is one made while the file system was away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leads = whereTheBindsLead(mountTableLines(TABLE)); assert(sources(leads, '/mnt/b') === ['/data/x/y']);
    // ```
    let lines: Vec<super::MountLine> = mount_table_lines(
        "36 35 8:1 / / rw - ext4 /dev/sda1 rw\n106 46 8:1 /data/x/y /mnt/b rw - ext4 /dev/sda1 rw\n",
    );
    let leads: WhereTheBindsLead = where_the_binds_lead(&lines);
    assert_eq!(
        sources(&leads, &folder("/mnt/b")),
        vec![folder("/data/x/y")]
    );
}

#[test]
fn a_bind_mount_whose_file_system_stands_at_two_folders_leads_into_both() {
    // What: the same file system is mounted at `/data` and at `/srv`, and a folder of it is bound onto `/mnt/b`.
    // Why: the root field is placed under whichever mount of its file system is found, and answering one of the two would leave
    // the other folder out of the record's question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leads = whereTheBindsLead(mountTableLines(TABLE)); assert(sources(leads, '/mnt/b').sort() === ['/data/x/y', '/srv/x/y']);
    // ```
    let lines: Vec<super::MountLine> = mount_table_lines(
        "1 0 8:1 / /data rw - ext4 /dev/loop0 rw\n2 0 8:1 / /srv rw - ext4 /dev/loop0 rw\n3 0 8:1 /x/y /mnt/b rw - ext4 /dev/loop0 rw\n",
    );
    let leads: WhereTheBindsLead = where_the_binds_lead(&lines);
    let mut found: Vec<PathBuf> = sources(&leads, &folder("/mnt/b"));
    found.sort();
    assert_eq!(found, vec![folder("/data/x/y"), folder("/srv/x/y")]);
}

#[test]
fn a_bind_mount_whose_file_system_has_no_mount_left_in_the_table_leads_nowhere() {
    // What: the dataset's mount is taken away after the bind was made, so the only line of its file system is the bind's, whose
    // root is a path no mount places in this namespace.
    // Why: the bind holds the file system alive and shows its folders, so a workspace that is missing below it is missing; a
    // folder guessed here would keep what the pass may remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leads = whereTheBindsLead(mountTableLines(TABLE)); assert(sources(leads, '/mnt/b') === []);
    // ```
    let lines: Vec<super::MountLine> = mount_table_lines(
        "36 35 8:1 / / rw - ext4 /dev/sda1 rw\n121 36 7:0 /x/y /mnt/b rw - ext4 /dev/loop0 rw\n",
    );
    let leads: WhereTheBindsLead = where_the_binds_lead(&lines);
    assert!(sources(&leads, &folder("/mnt/b")).is_empty());
}

#[test]
fn a_mount_point_a_control_hands_in_answers_the_same_folders_as_the_table_it_was_read_from() {
    // What: two mount points, each of a whole file system, whose lines lead nowhere.
    // Why: the ordinary mount of a whole file system is the state every pass meets most, and the answer for it is no folder to
    // ask the register or the record about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leads = whereTheBindsLead(mountTableLines(TABLE)); assert(leads.get('/') === undefined && leads.get('/proc') === undefined);
    // ```
    let lines: Vec<super::MountLine> = mount_table_lines(
        "1 0 0:22 / / rw - zfs zpcachyos/ROOT rw\n2 0 0:5 / /proc rw - proc proc rw\n",
    );
    let leads: WhereTheBindsLead = where_the_binds_lead(&lines);
    assert!(sources(&leads, &folder("/")).is_empty());
    assert!(sources(&leads, &folder("/proc")).is_empty());
    assert!(
        WhereTheBindsLead::none()
            .sources_of(Path::new("/"))
            .is_empty()
    );
}
