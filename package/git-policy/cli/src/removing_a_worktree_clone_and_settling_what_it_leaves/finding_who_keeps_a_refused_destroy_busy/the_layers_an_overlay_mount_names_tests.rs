//! What:
//!  Controls for the folders read out of an overlay's row,
//!  with lines a hostile path or a cut read would give.
//! Why:
//!  A folder read wrong either hides the overlay that keeps a worktree or names one that does not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theLayersOf(options)).toEqual([...]);
//! ```

use super::{
    ALayer,
    the_layers_of,
};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::parse_mount_table;
use std::path::PathBuf;

/// The layers of the first row of one mount table,
/// read by the same reader the search uses,
/// as `option=folder` words.
fn layers_of_a_row(row: &str) -> Vec<String> {
    let rows = parse_mount_table(row.as_bytes());
    let found: Vec<ALayer> = the_layers_of(rows[0].super_options.as_slice());
    return found
        .iter()
        .map(|layer| return format!("{}={}", layer.option, layer.folder.display()))
        .collect();
}

/// One overlay row of a mount table with these super options.
/// A stand-in built the way `show_mountinfo` of `fs/proc_namespace.c` writes a row.
fn an_overlay_row(options: &str) -> String {
    return format!(
        "610 24 0:61 / /var/tmp/merge rw,relatime shared:3 - overlay overlay {options}\n"
    );
}

#[test]
fn escaped_spaces_commas_and_colons_of_a_path_are_read_back() {
    // The mounter's own `\:` reaches the table as `\134:`, a space as `\040` and a comma as `\054`
    // (`seq_show_option` escapes `, \t\n\\` and leaves a colon).
    let row: String = an_overlay_row(
        "rw,lowerdir=/w/a\\040b/c\\054d\\134:e:/w/second,upperdir=/u/x\\040y,workdir=/u/w",
    );
    assert_eq!(
        layers_of_a_row(row.as_str()),
        vec![
            "lowerdir=/w/a b/c,d:e",
            "lowerdir=/w/second",
            "upperdir=/u/x y",
            "workdir=/u/w"
        ]
    );
}

#[test]
fn several_lower_layers_and_data_only_layers_are_each_read() {
    let row: String = an_overlay_row("ro,lowerdir=/one:/two::/data");
    assert_eq!(
        layers_of_a_row(row.as_str()),
        vec!["lowerdir=/one", "lowerdir=/two", "lowerdir=/data"]
    );
}

#[test]
fn layers_added_one_by_one_keep_a_colon_of_their_name() {
    let row: String = an_overlay_row("ro,lowerdir+=/a:b,lowerdir+=/c,datadir+=/d");
    assert_eq!(
        layers_of_a_row(row.as_str()),
        vec!["lowerdir+=/a:b", "lowerdir+=/c", "datadir+=/d"]
    );
}

#[test]
fn a_line_cut_short_names_nothing_it_does_not_hold() {
    let row: String = an_overlay_row("rw,lowerdir");
    assert_eq!(layers_of_a_row(row.as_str()), Vec::<String>::new());
    let trailing: Vec<ALayer> = the_layers_of(&[String::from("lowerdir=/a:\\")]);
    assert_eq!(
        trailing,
        vec![ALayer {
            option: String::from("lowerdir"),
            folder: PathBuf::from("/a"),
        }]
    );
    assert_eq!(
        the_layers_of(&[String::from("upperdir="), String::from("=x")]).len(),
        1
    );
}
