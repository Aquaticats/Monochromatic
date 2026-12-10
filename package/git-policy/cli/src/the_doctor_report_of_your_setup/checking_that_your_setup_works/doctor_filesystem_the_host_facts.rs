//! What:
//!  The facts the filesystem section is written from:
//!  what the checkout Git named sits on,
//!  whether that is a btrfs subvolume,
//!  the mount that holds it,
//!  the source of the filesystem the kernel command line configures,
//!  and the `rootflags=` words of the running kernel command line.
//! Why:
//!  One value holds every host fact,
//!  so the wording beside this file is a pure function of it
//!  and every case is tested on built facts
//!  without a file system of its own.
//!  A fact that cannot be read becomes the plain answer,
//!  and the wording states less.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = await gatherFacts(mainCheckoutRoot);
//! ```

/// How the checkout the section describes is laid out,
/// which decides the command the advice names.
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::checkout_layout::CheckoutLayout;
/// What one disk is,
/// how one path's file system is read,
/// and whether a directory is a subvolume root.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    FilesystemKind,
    filesystem_kind,
    is_subvolume_root,
};
/// The mount facts of one path,
/// read from the running mount table.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::read_mount_facts;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// The mount option that lets a regular user delete a subvolume in one step.
pub const REMOVAL_OPTION: &str = "user_subvol_rm_allowed";

/// The marker file that systemd creates on an ostree or bootc host.
const OSTREE_BOOTED_PATH: &str = "/run/ostree-booted";

/// Where an ostree or bootc host mounts the filesystem that the kernel command line's `root=` and `rootflags=` name;
/// `/`
///  there is a composefs overlay.
const SYSROOT_PATH: &str = "/sysroot";

/// The kernel command line of the running system.
const CMDLINE_PATH: &str = "/proc/cmdline";

/// What:
///  The mount that holds the checkout,
/// reduced to what the section needs.
/// Why:
///   The remount command names the mount point,
/// and the option check reads both option lists of the mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountSummary = { mountPoint: string; source: string; hasRemovalOption: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MountSummary {
    /// Where the filesystem is mounted.
    pub mount_point: PathBuf,
    /// The device or source the kernel lists for it.
    pub source: String,
    /// Whether `user_subvol_rm_allowed` is among the mount options or the superblock options.
    pub has_removal_option: bool,
}

/// What:
///  Everything the section is written from.
///  `Vec<String>` is an owned list of owned text.
/// Why:
///   One value holds the host facts,
/// so the wording is a pure function of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilesystemFacts = { root: string; kind: FilesystemKind; rootIsSubvolume: boolean; mount?: MountSummary; rootSource?: string; ostreeBooted: boolean; kernelRootflags: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FilesystemFacts {
    /// The checkout the section reports on.
    pub root: PathBuf,
    /// How that checkout is laid out,
    /// which decides the command the advice names.
    pub layout: CheckoutLayout,
    /// The filesystem kind holding it.
    pub kind: FilesystemKind,
    /// Whether the checkout is a subvolume root (inode 256 on btrfs).
    pub root_is_subvolume: bool,
    /// The mount holding it,
    /// when the mount table could be read.
    pub mount: Option<MountSummary>,
    /// The source of the filesystem the kernel command line's `rootflags=` configures:
    /// the mount at `/sysroot` on an
    /// ostree host,
    /// else the mount at `/`.
    pub root_source: Option<String>,
    /// Whether the host is an ostree or bootc deployment (`/run/ostree-booted` exists).
    pub ostree_booted: bool,
    /// The values of every `rootflags=` word on the running kernel command line,
    /// as written there (quotes included).
    pub kernel_rootflags: Vec<String>,
}

/// What:
///  The words of a kernel command line,
/// split as the kernel splits it:
/// at whitespace outside double quotes.
/// Why:
///   A double quote toggles quoting wherever it stands in a word,
/// so `rootflags="subvol=@my root"` is one word;
/// the
///  kernel's `next_arg` (`lib/cmdline.c` and `kernel/params.c`) counts quotes the same way and strips them afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = (cmdline: string) => splitOutsideQuotes(cmdline, /\s/);
/// ```
fn command_line_words(command_line: &str) -> Vec<&str> {
    let mut words: Vec<&str> = Vec::new();
    let mut start: Option<usize> = None;
    let mut in_quote: bool = false;
    for (index, character) in command_line.char_indices() {
        if character.is_whitespace() && !in_quote {
            if let Some(began) = start.take() {
                words.push(&command_line[began..index]);
            }
            continue;
        }
        if start.is_none() {
            start = Some(index);
        }
        if character == '"' {
            in_quote = !in_quote;
        }
    }
    if let Some(began) = start {
        words.push(&command_line[began..]);
    }
    return words;
}

/// What:
///  A kernel argument value without the quote that opens it and the quote that closes it.
/// Why:
///   The kernel strips a leading quote from a value and a trailing one when the value had a leading one;
/// quotes inside a
///  value stay (they only toggled the splitting).
/// The option check reads this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kernelValue = (raw: string) => raw.startsWith('"') ? raw.slice(1).replace(/"$/, '') : raw;
/// ```
pub fn kernel_value(raw: &str) -> String {
    let Some(rest) = raw.strip_prefix('"') else {
        return raw.to_string();
    };
    return rest.strip_suffix('"').unwrap_or(rest).to_string();
}

/// What:
///  The values of the `rootflags=` words of a kernel command line,
/// as written there (a quoted value keeps its quotes).
/// Why:
///   The persistent command on an ostree host replaces that exact value,
/// so it is read from the running system and
///  never guessed.
/// The value is everything after the first `=`,
/// because the value itself contains `=`.
/// A word quoted as
///  a whole (`"rootflags=a b"`) is unwrapped first,
/// as the kernel does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rootflags = (cmdline: string) => words(cmdline).map(unwrap).filter((w) => w.startsWith('rootflags=')).map((w) => w.slice(10));
/// ```
pub fn parse_rootflags(command_line: &str) -> Vec<String> {
    let mut flags: Vec<String> = Vec::new();
    for word in command_line_words(command_line) {
        // A quoted word is read without its quotes, unless nothing would be left of it.
        let unwrapped: &str = match word.strip_prefix('"') {
            Some(inner) => match inner.strip_suffix('"') {
                Some(unquoted) if !unquoted.is_empty() => unquoted,
                _ => word,
            },
            None => word,
        };
        if let Some(flag) = unwrapped.strip_prefix("rootflags=") {
            flags.push(flag.to_string());
        }
    }
    return flags;
}

/// What:
///  Read the facts for a checkout from the running system.
/// Why:
///   A fact that cannot be read becomes the plain answer (`None`,
/// empty list,
/// `false`),
/// and the wording states less.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = await gatherFacts(root);
/// ```
pub fn gather_facts(
    root: &Path,
    layout: CheckoutLayout,
) -> Option<FilesystemFacts> {
    let kind: FilesystemKind = filesystem_kind(root).ok()?;
    let root_is_subvolume: bool =
        kind == FilesystemKind::Btrfs && is_subvolume_root(root).unwrap_or(false);
    let mount: Option<MountSummary> = match read_mount_facts(root).ok().flatten() {
        Some(facts) => Some(MountSummary {
            has_removal_option: facts.has_option(REMOVAL_OPTION),
            source: facts.source.clone(),
            mount_point: facts.mount_point,
        }),
        None => None,
    };
    let ostree_booted: bool = Path::new(OSTREE_BOOTED_PATH).exists();
    let root_source: Option<String> =
        match read_mount_facts(Path::new(if ostree_booted { SYSROOT_PATH } else { "/" }))
            .ok()
            .flatten()
        {
            Some(facts) => Some(facts.source),
            None => None,
        };
    let command_line: String = std::fs::read_to_string(CMDLINE_PATH).unwrap_or_default();
    return Some(FilesystemFacts {
        root: root.to_path_buf(),
        layout,
        kind,
        root_is_subvolume,
        mount,
        root_source,
        ostree_booted,
        kernel_rootflags: parse_rootflags(command_line.as_str()),
    });
}
