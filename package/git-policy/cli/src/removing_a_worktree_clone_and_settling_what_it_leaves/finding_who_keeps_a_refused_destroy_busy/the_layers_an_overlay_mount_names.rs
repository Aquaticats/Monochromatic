//! What:
//!  The folders an overlay mount's row in a mount table names as its layers.
//! Why:
//!  A finished container build left an overlay whose lower layer lay inside a worktree,
//!  and the pool refused to destroy that worktree's dataset until the overlay was unmounted
//!  (`doc/troubleshooting/buildah-context-overlay-keeps-a-zfs-worktree-busy.md`).
//!  Such a mount does not name the dataset as its source,
//!  so only these options lead back to the worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const layers = layersOfAnOverlay(row.superOptions); // [{ option: 'lowerdir', folder: '/a' }]
//! ```

/// What:
///  Bring in the decoder of the mount table's `\040` style escapes.
/// Why:
///  The table writes a space,
///  a comma,
///  a tab,
///  a line break and a backslash of a path as three octal digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unmangleOctal } from './mountedDisks';
/// ```
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::unmangle_octal;
/// What:
///  `OsStr` is text as the operating system holds it,
///  which need not be UTF-8 (`str` must be).
///  `OsStrExt` adds the way to make one from raw bytes,
///  and `PathBuf` is an owned path.
/// Why:
///  A layer is a path,
///  and it is compared with the worktree's path part by part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string is the path.
/// ```
use std::ffi::OsStr;
/// What:
///  See `OsStr`:
///  the trait that reads one from bytes.
/// Why:
///  The decoder answers bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in.
/// ```
use std::os::unix::ffi::OsStrExt;
/// What:
///  An owned path.
/// Why:
///  Each layer is kept after the row it came from is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///  One folder an overlay uses,
///  and the option that named it.
/// Why:
///  A person reads which part of the overlay keeps the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Layer = { option: string; folder: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ALayer {
    /// `lowerdir`,
    /// `lowerdir+`,
    /// `datadir+`,
    /// `upperdir` or `workdir`.
    pub option: String,
    /// The folder,
    /// with every escape undone.
    pub folder: PathBuf,
}

/// The option whose value is a list of folders separated by `:`.
const THE_LIST_OF_LOWER_FOLDERS: &str = "lowerdir";

/// The options whose value is one folder.
const ONE_FOLDER_EACH: &[&str] = &["lowerdir+", "datadir+", "upperdir", "workdir"];

/// What:
///  Every layer the super options of one overlay name.
///  `&[String]` is a borrowed list of the row's options,
///  already split at the commas the table really wrote (a comma of a path is written as `\054`).
///  `Vec<ALayer>` is a new growable list.
/// Why:
///  The kernel writes these with `seq_show_option`
///  (`fs/overlayfs/params.c`,
///  `ovl_show_options`,
///  and `include/linux/seq_file.h`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLayersOf(superOptions: string[]): Layer[]
/// ```
pub(super) fn the_layers_of(super_options: &[String]) -> Vec<ALayer> {
    // What: an empty growable list; `mut` lets later lines add to it.
    // Why:  one row can name many folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layers: Layer[] = [];
    // ```
    let mut layers: Vec<ALayer> = Vec::new();
    for option in super_options {
        // What: `split_once` cuts at the first `=` and answers both halves, or nothing where there is none.
        //  `let ... else` leaves the loop's turn when it answers nothing.
        // Why:  an option with no `=`, such as `rw`, names no folder, and so does a row cut before the value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = option.indexOf('='); if (at < 0) continue;
        // ```
        let Some((name, value)) = option.split_once('=') else {
            continue;
        };
        // What: `as_bytes` views the text as bytes, and the decoder answers new bytes with the escapes undone.
        // Why:  the path is what the mounter typed, not what the table prints.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = unmangleOctal(value);
        // ```
        let bytes: Vec<u8> = unmangle_octal(value.as_bytes());
        if name == THE_LIST_OF_LOWER_FOLDERS {
            // What: `as_slice` lends the whole list of bytes.
            // Why:  the list is cut into its folders.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const folder of theFoldersOfAList(bytes)) layers.push({ option: name, folder });
            // ```
            for folder in the_folders_of_a_list(bytes.as_slice()) {
                layers.push(a_layer(name, folder.as_slice()));
            }
        } else if ONE_FOLDER_EACH.contains(&name) {
            // What: `&name` above lends the name to the search in the list of names.
            // Why:  only these name a folder; every other option is a setting.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // layers.push({ option: name, folder: bytes });
            // ```
            layers.push(a_layer(name, bytes.as_slice()));
        }
    }
    return layers;
}

/// What:
///  One `ALayer` made from the option's name and the folder's bytes.
/// Why:
///  Both kinds of option make the same value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aLayer = (option: string, folder: string): Layer => ({ option, folder });
/// ```
fn a_layer(
    option: &str,
    folder: &[u8],
) -> ALayer {
    // What: `String::from` copies the borrowed name, and `PathBuf::from` copies the bytes into an owned path.
    // Why:  the answer outlives the row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { option, folder };
    // ```
    return ALayer {
        option: String::from(option),
        folder: PathBuf::from(OsStr::from_bytes(folder)),
    };
}

/// What:
///  The folders of a `lowerdir` list.
///  `:` separates them,
///  `\:` is a colon of a name and `\\` a backslash of a name,
///  and `::` before a folder marks one that holds only data,
///  which leaves an empty part that is dropped.
///  `&[u8]` is a borrowed run of bytes,
///  and `Vec<Vec<u8>>` a list of owned ones.
/// Why:
///  The kernel keeps the list as the mounter wrote it,
///  so the mounter's own escapes are still in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFoldersOfAList(list: string): string[]
/// ```
fn the_folders_of_a_list(list: &[u8]) -> Vec<Vec<u8>> {
    let mut folders: Vec<Vec<u8>> = Vec::new();
    let mut current: Vec<u8> = Vec::new();
    // What: `false` until a backslash was just read.
    // Why:  the byte after a backslash is part of the name, whatever it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let escaped = false;
    // ```
    let mut escaped: bool = false;
    for byte in list {
        // What: `*byte` reads the number behind the borrowed reference; `b':'` is the byte of a colon.
        // Why:  bytes are compared as numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (escaped) { current.push(byte); escaped = false; } else if (byte === '\\') escaped = true; ...
        // ```
        if escaped {
            current.push(*byte);
            escaped = false;
        } else if *byte == b'\\' {
            escaped = true;
        } else if *byte == b':' {
            // What: `take` moves the bytes out and leaves an empty list behind; `&mut` lends the variable for that.
            // Why:  the next folder starts empty, and two colons in a row add nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (current.length) folders.push(current.splice(0));
            // ```
            if !current.is_empty() {
                folders.push(std::mem::take(&mut current));
            }
        } else {
            current.push(*byte);
        }
    }
    if !current.is_empty() {
        folders.push(current);
    }
    return folders;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_layers_an_overlay_mount_names_tests.rs"]
mod tests;
