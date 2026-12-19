//! Reading and selecting the mounts a private Cargo namespace makes private.
//!
//! Parses Linux `/proc/self/mountinfo` and picks the deepest shared mount holding each target,
//! so mounts made in the new namespace never propagate to the host's shared peers.

/// File-system path operations for canonicalizing mount targets.
use std::fs;
/// Operating-system string type for decoded mount paths.
use std::ffi::OsString;
/// Unix byte-vector conversion for decoded mount paths.
use std::os::unix::ffi::OsStringExt;
/// Borrowed and owned path types for mount points and targets.
use std::path::{Path, PathBuf};

/// What:
/// A record of one mount in `/proc/self/mountinfo`:
/// its mount point,
/// its unique mount id,
/// and whether its propagation word names shared.
/// Why:
/// The private view makes only the mount that holds each of its targets private,
/// through the mount point the kernel gave,
/// so no shared peer elsewhere receives its mounts.
/// A slave mount receives events from its master and sends none back,
/// so it needs no privatization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountRow = { readonly id: number; readonly mountPoint: string; readonly shared: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct MountRow {
    /// The kernel's unique id of this mount.
    pub id: u64,
    /// The mount point as the kernel spells it,
    /// decoded from mountinfo escapes.
    pub mount_point: String,
    /// Whether the mount's optional propagation field named shared.
    pub shared: bool,
}

/// What:
/// `pub(crate) fn decode_mountinfo_path(raw: &str) -> PathBuf` turns one mount-point field of `/proc/self/mountinfo`
/// into the bytes the kernel named.
/// Why:
/// mountinfo writes spaces,
/// tabs,
/// newlines and backslashes in a path as octal escapes;
/// comparing the escaped text against a path would miss the mount that matters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeMountinfoPath(raw: string): string {
///   return raw.replace(/\\([0-7]{3})/g, (_, octal) => String.fromCharCode(parseInt(octal, 8)));
/// }
/// ```
pub(crate) fn decode_mountinfo_path(raw: &str) -> PathBuf {
    // as_bytes lends the field's bytes so a path that is not UTF-8 can still be rebuilt byte for byte.
    let input: &[u8] = raw.as_bytes();
    // Vec<u8> (siblings: &[u8], [u8; N]) is a growable list of bytes that owns the decoded path.
    let mut decoded: Vec<u8> = Vec::with_capacity(input.len());
    let mut index: usize = 0;
    while index < input.len() {
        // b'\\' is the backslash byte that introduces a three-digit octal escape.
        if input[index] == b'\\' && index + 3 < input.len() {
            // The next three bytes are the digits of an octal escape.
            let first: u8 = input[index + 1];
            let second: u8 = input[index + 2];
            let third: u8 = input[index + 3];
            let all_octal: bool = (b'0'..=b'7').contains(&first)
                && (b'0'..=b'7').contains(&second)
                && (b'0'..=b'7').contains(&third);
            if all_octal {
                // u32 (siblings: u8, u16, u64, usize) holds the sum before the range check.
                let value: u32 = u32::from(first - b'0') * 64
                    + u32::from(second - b'0') * 8
                    + u32::from(third - b'0');
                if value <= 255 {
                    // as u8 truncates, and the check above proves the value fits.
                    decoded.push(value as u8);
                    index += 4;
                    continue;
                }
            }
        }
        decoded.push(input[index]);
        index += 1;
    }
    // OsString::from_vec builds the operating-system string from the decoded bytes without a UTF-8 check.
    return PathBuf::from(OsString::from_vec(decoded));
}

/// What:
/// `pub(crate) fn mount_rows(mountinfo: &str) -> Vec<MountRow>` reads each line of mountinfo into a row of mount id,
/// decoded mount point,
/// and whether its optional propagation word names shared.
/// Why:
/// A mount whose propagation is shared or slave carries one optional field after the root and before the separator;
/// the mount id and point are what the private view needs to find and privatize the exact mount that holds a target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountRows(mountinfo: string): MountRow[] {
///   return mountinfo.trim().split('\n').map((line) => {
///     const fields = line.split(' ');
///     const split = fields.indexOf('-');
///     const propagation = split > 6 ? fields[6] : '';
///     return { id: Number(fields[0]), mountPoint: decode(fields[4]), shared: /shared:/.test(propagation) };
///   });
/// }
/// ```
pub(crate) fn mount_rows(mountinfo: &str) -> Vec<MountRow> {
    // Vec<MountRow> is the growable list (sibling: &[MountRow]) of the rows read.
    let mut rows: Vec<MountRow> = Vec::new();
    for line in mountinfo.lines() {
        // split_whitespace yields the space-separated fields of one mount row.
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 5 {
            continue;
        }
        let id: u64 = match fields[0].parse() {
            Ok(value) => value,
            Err(_) => continue,
        };
        let mount_point: String = decode_mountinfo_path(fields[4])
            .to_string_lossy()
            .to_string();
        // The optional fields run from index 6 to the '-' separator; only a propagation word matters here.
        let separator: usize = fields
            .iter()
            .position(|field| return *field == "-")
            .unwrap_or(fields.len());
        let mut shared: bool = false;
        for field in fields.iter().take(separator).skip(6) {
            if field.starts_with("shared:") {
                shared = true;
            }
        }
        rows.push(MountRow {
            id,
            mount_point,
            shared,
        });
    }
    return rows;
}

/// What:
/// `pub(crate) fn mount_points_below(root: &Path, mountinfo: &str) -> Vec<PathBuf>` lists every mount point strictly below
/// `root`,
/// parents before children.
/// Why:
/// An overlay mounted over a folder hides the mounts below it,
/// so the private Cargo view records those child mounts first and puts each one back inside the overlay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointsBelow(root: string, mountinfo: string): string[] {
///   const resolved = realpathSync(root);
///   const prefix = resolved === '/' ? '/' : resolved + '/';
///   return [...new Set(mountRows(mountinfo).map((row) => row.mountPoint).filter((point) => point.startsWith(prefix)))]
///     .sort((a, b) => depth(a) - depth(b) || a.localeCompare(b));
/// }
/// ```
pub(crate) fn mount_points_below(
    root: &Path,
    mountinfo: &str,
) -> Vec<PathBuf> {
    // canonicalize resolves links so mount points compare equal to the kernel's spelling; when it fails the path is used
    // as given.
    let resolved: PathBuf = match fs::canonicalize(root) {
        Ok(found) => found,
        Err(_) => root.to_path_buf(),
    };
    // `to_string_lossy().to_string()` copies the path as owned text the mount rows can be compared through.
    let mut text: String = resolved.to_string_lossy().to_string();
    if !text.ends_with('/') {
        text.push('/');
    }
    // Vec<PathBuf> (sibling: &[PathBuf]) holds the child mount points with no repetition.
    let mut found: Vec<PathBuf> = Vec::new();
    for row in mount_rows(mountinfo) {
        if !row.mount_point.starts_with(&text) {
            continue;
        }
        // PathBuf::from copies the decoded mount point into an owned path.
        let point: PathBuf = PathBuf::from(&row.mount_point);
        if !found.contains(&point) {
            found.push(point);
        }
    }
    // sort_by puts every parent before its children, then orders siblings by their path text.
    found.sort_by(|left, right| {
        let left_depth: usize = left.components().count();
        let right_depth: usize = right.components().count();
        return left_depth
            .cmp(&right_depth)
            .then_with(|| left.cmp(right));
    });
    return found;
}


/// What:
/// `pub(crate) fn mounts_to_make_private(targets: &[&Path], mountinfo: &str) -> Vec<PathBuf>` picks the deepest mount
/// row that is an ancestor of each target and is still shared.
/// Why:
/// The bind,
/// overlay and tmpfs mounts this view makes must not propagate to the host's shared peers;
/// making the exact mount that holds each target private (without -R) leaves every child mount,
/// including worktree clones,
/// with its own propagation so it still follows the host's unmounts (issue 6992).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountsToMakePrivate(targets: string[], mountinfo: string): string[] {
///   const rows = mountRows(mountinfo);
///   const selected = new Set<string>();
///   for (const target of targets) {
///     const holders = rows.filter((row) => target === row.mountPoint || target.startsWith(row.mountPoint + '/'));
///     const deepest = holders.sort((a, b) => b.mountPoint.length - a.mountPoint.length)[0];
///     if (deepest?.shared) selected.add(deepest.mountPoint);
///   }
///   return [...selected];
/// }
/// ```
pub(crate) fn mounts_to_make_private(
    targets: &[&Path],
    mountinfo: &str,
) -> Vec<PathBuf> {
    let rows: Vec<MountRow> = mount_rows(mountinfo);
    // Vec<PathBuf> (sibling: &[PathBuf]) holds the selected mount points with no repetition.
    let mut selected: Vec<PathBuf> = Vec::new();
    for target in targets {
        // canonicalize resolves links so the target compares equal to the kernel's mount point; when it fails the
        // path is used as given.
        let text: String = match fs::canonicalize(target) {
            Ok(found) => found.to_string_lossy().to_string(),
            Err(_) => target.to_string_lossy().to_string(),
        };
        let mut deepest: Option<&MountRow> = None;
        for row in &rows {
            let holds: bool = text == row.mount_point
                || (row.mount_point != "/" && text.starts_with(&format!("{}/", row.mount_point)))
                || (row.mount_point == "/" && text.starts_with('/'));
            if !holds {
                continue;
            }
            let longer: bool = match deepest {
                Some(found) => row.mount_point.len() > found.mount_point.len(),
                None => true,
            };
            if longer {
                deepest = Some(row);
            }
        }
        if let Some(row) = deepest
            && row.shared
        {
            let path: PathBuf = PathBuf::from(&row.mount_point);
            if !selected.contains(&path) {
                selected.push(path);
            }
        }
    }
    return selected;
}
