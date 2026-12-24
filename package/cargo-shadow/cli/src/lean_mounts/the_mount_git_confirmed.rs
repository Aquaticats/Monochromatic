//! What:
//!  Match a mount observed by Cargo with Git's record of a finished clone removal.
//! Why:
//!  The mount table can say that a filesystem went away.
//!  Only Git can confirm the exact clone was destroyed.
//!  An old mount line stays protected until a person reconciles it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (sameCheckout && noReplacement && receipt === liveObservation) retireOnlyThisPoint()
//! ```

/// Interpret mount roots and filesystem types with the same parser as the absence checks.
use crate::lean_mounts::where_a_bind_mount_leads::{
    MountLine,
    mount_table_lines,
};
/// Both record readers require bounded regular files.
use crate::lean_text::read_unlinked_small_text;
/// Mount lines and their evidence are stored in the same sorted order.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// The observed names are exact filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// The optional line follows the ordinary mount line.
/// Earlier versions ignore comments.
const PREFIX: &str = "git-zfs-v1";
/// The digest in Git's creation marker has two hexadecimal characters per SHA-256 byte.
const DIGITS: usize = 64;
/// The protocol version,
/// boot,
/// checkout,
/// clone,
/// digest and unescaped pathname.
const FIELDS: usize = 6;

/// Facts read in one pass,
/// with the live kernel call supplied independently for the controls.
#[derive(Clone, Copy)]
pub(super) struct Observations<'a> {
    /// The lifetime within which unique mount numbers are never recycled.
    pub(super) boot: &'a str,
    /// Whole filesystems and other mounts visible to this pass.
    pub(super) lines: &'a [MountLine],
    /// A missing declaration list cannot prove that a mount was never configured.
    pub(super) declared: Option<&'a [PathBuf]>,
    /// Read the mount holding a path without triggering an automount.
    pub(super) unique: &'a dyn Fn(&Path) -> Option<u64>,
    /// A rehearsal can observe live mounts but cannot forget one.
    pub(super) dry_run: bool,
}

/// What:
///  Read the Linux mount number that cannot be recycled within one boot.
/// Why:
///  The ordinary mount ID and device number can both be reused.
///  An older kernel may ignore the requested field,
///  so the returned mask is part of the proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unique = statx(path, noAutomount | noFollow, uniqueMountId)
/// return unique.mask.has(uniqueMountId) ? unique.mountId : undefined
/// ```
#[cfg(target_os = "linux")]
pub(super) fn unique_number(path: &Path) -> Option<u64> {
    /// Ask the kernel for the non-recycled mount ID.
    use rustix::fs::{
        AtFlags,
        CWD,
        StatxFlags,
        statx,
    };
    let wanted = StatxFlags::from_bits_retain(libc::STATX_MNT_ID_UNIQUE);
    let found = statx(
        CWD,
        path,
        AtFlags::SYMLINK_NOFOLLOW | AtFlags::NO_AUTOMOUNT,
        wanted,
    )
    .ok()?;
    return StatxFlags::from_bits_retain(found.stx_mask)
        .contains(wanted)
        .then_some(found.stx_mnt_id);
}

/// No platform fallback may substitute a reusable identifier.
#[cfg(not(target_os = "linux"))]
pub(super) fn unique_number(_path: &Path) -> Option<u64> {
    return None;
}

/// The live observation is valid only beside the very mount line it names.
pub(super) fn recorded(text: &str) -> BTreeMap<PathBuf, String> {
    let mut observations = BTreeMap::new();
    let mut previous = None;
    for line in text.lines() {
        if let Some(point) = previous.take()
            && let Some(observation) = line.strip_prefix("# ")
            && observation.starts_with("git-zfs-v1 ")
            && observation.splitn(FIELDS, ' ').nth(FIELDS - 1) == Some(point)
        {
            observations.insert(PathBuf::from(point), observation.to_owned());
        }
        previous = line.strip_prefix(super::MOUNT_LINE_PREFIX);
    }
    return observations;
}

/// A clone has exactly one slot below the checkout's managed worktree directory.
fn checkout_of(point: &Path) -> Option<(&Path, &str)> {
    let slot = point.file_name()?.to_str()?;
    let parent = point.parent()?;
    let root = parent.parent()?.parent()?;
    if !root.is_absolute() || parent != root.join(".claude/worktrees") {
        return None;
    }
    return Some((root, slot));
}

/// The marker and the receipt use the same lowercase digest.
fn digest_is_valid(text: &str) -> bool {
    return text.len() == DIGITS
        && text
            .bytes()
            .all(|byte| return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
}

/// Only a genuine absence counts.
/// A broken link is a replacement.
fn absent(path: &Path) -> bool {
    return matches!(std::fs::symlink_metadata(path), Err(error) if error.kind() == std::io::ErrorKind::NotFound);
}

/// Decide which observations remain tied to the checkout seen by this pass.
impl Observations<'_> {
    /// Require one whole ZFS filesystem at exactly this path,
    /// with no mount stacked over it.
    fn zfs_root(
        &self,
        point: &Path,
    ) -> Option<u64> {
        let mut here = self.lines.iter().filter(|line| return line.point == point);
        let one = here.next()?;
        if here.next().is_some() || one.file_system != "zfs" || one.root != Path::new("/") {
            return None;
        }
        return (self.unique)(point);
    }

    /// Both the directory of slots and Git's records must still be on the checkout we observed.
    fn checkout_number(
        &self,
        point: &Path,
        root: &Path,
    ) -> Option<u64> {
        let id = self.zfs_root(root)?;
        let parent = point.parent()?;
        let common = root.join(".git");
        if self.boot.is_empty()
            || std::fs::canonicalize(parent).ok()? != parent
            || (self.unique)(parent)? != id
            || (self.unique)(&common)? != id
            || std::fs::canonicalize(&common).ok()? != common
        {
            return None;
        }
        return Some(id);
    }

    /// What:
    ///  Observe only a freshly recorded,
    ///  mounted clone when its mount line is first written.
    /// Why:
    ///  Attaching evidence to an older line would let a new occupant retire an older filesystem's protection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (newPoint) remember(observe(checkout, slot))
    /// ```
    pub(super) fn observe(
        &self,
        point: &Path,
    ) -> Option<String> {
        let (root, slot) = checkout_of(point)?;
        let checkout = self.checkout_number(point, root)?;
        let clone = self.zfs_root(point)?;
        if clone == checkout {
            return None;
        }
        let marker = root
            .join(".git/worktrees")
            .join(slot)
            .join("monochromatic-git-policy-cli-worktree-added");
        let prefix = "zfs-clone-v1 ";
        let text = read_unlinked_small_text(&marker, prefix.len() + DIGITS + 1).ok()?;
        let digest = text.strip_prefix(prefix)?.strip_suffix('\n')?;
        if !digest_is_valid(digest) || (self.unique)(point)? != clone {
            return None;
        }
        return Some(format!(
            "{PREFIX} {} {checkout} {clone} {digest} {}",
            self.boot,
            point.to_str()?
        ));
    }

    /// What:
    ///  Compare the private completion receipt with the exact live observation.
    /// Why:
    ///  The same pathname can reappear after a reboot or while a parent filesystem is offline.
    ///  A surviving mount,
    ///  binding,
    ///  registration or directory keeps the protection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return currentBootAndCheckout && absent && receipt === observation
    /// ```
    fn confirmed(
        &self,
        point: &Path,
        observation: &str,
    ) -> bool {
        let Some((root, slot)) = checkout_of(point) else {
            return false;
        };
        let Some(checkout) = self.checkout_number(point, root) else {
            return false;
        };
        let Some(rest) = observation.strip_prefix(&format!("{PREFIX} {} {checkout} ", self.boot))
        else {
            return false;
        };
        let Some((number, digest_and_path)) = rest.split_once(' ') else {
            return false;
        };
        let Some((digest, path)) = digest_and_path.split_once(' ') else {
            return false;
        };
        let common = root.join(".git");
        let home = common.join("monochromatic-git-policy-cli/worktree-clones/v1");
        let receipt = home.join(format!("{slot}.retired"));
        let expected = format!("{observation}\n");
        return matches!(number.parse::<u64>(), Ok(mount) if mount != checkout && mount != 0)
            && digest_is_valid(digest)
            && point.to_str() == Some(path)
            && self.declared.is_some_and(|names| {
                return !names.iter().any(|named| return named.starts_with(point));
            })
            && !self
                .lines
                .iter()
                .any(|line| return line.point.starts_with(point))
            && std::fs::canonicalize(&home).is_ok_and(|found| return found == home)
            && (self.unique)(&home) == Some(checkout)
            && read_unlinked_small_text(&receipt, expected.len())
                .is_ok_and(|text| return text == expected)
            && absent(&common.join("worktrees").join(slot))
            && absent(&home.join(format!("{slot}.binding")))
            && absent(point)
            && self.checkout_number(point, root) == Some(checkout);
    }

    /// What:
    ///  Recognize the brief interval after unmount while Git still has the original binding.
    /// Why:
    ///  A pass can see the empty directory Git is about to remove.
    ///  That directory keeps protection and only its exact old binding can preserve the observation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return sha256(binding) === observedDigest && !receiptExists
    /// ```
    fn original_binding(
        root: &Path,
        slot: &str,
        observation: &str,
    ) -> bool {
        /// Hash only a bounded regular file using the lock verifier's existing digest spelling.
        use sha2::{
            Digest,
            Sha256,
        };
        /// Covers the encoded paths and the Git pointer in a full binding.
        const BINDING_LIMIT: usize = 64 * 1024;
        let home = root.join(".git/monochromatic-git-policy-cli/worktree-clones/v1");
        let binding = home.join(format!("{slot}.binding"));
        let Ok(bytes) = crate::lean_text::read_unlinked_small_bytes(&binding, BINDING_LIMIT) else {
            return false;
        };
        return bytes.len() <= BINDING_LIMIT
            && absent(&home.join(format!("{slot}.retired")))
            && observation
                .splitn(FIELDS, ' ')
                .nth(FIELDS - 2)
                .is_some_and(|digest| {
                    return digest == crate::verify::hex(&Sha256::digest(&bytes));
                });
    }

    /// What:
    ///  Forget a mount only on confirmation.
    ///  A replacement invalidates the remembered evidence.
    /// Why:
    ///  The replacement may go offline before the next pass,
    ///  leaving the old receipt behind.
    ///  Its ordinary mount line must survive both passes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (reused) dropEvidenceOnly()
    /// else if (confirmed) dryRun ? preview() : retire()
    /// ```
    pub(super) fn reconcile(
        &self,
        observations: &mut BTreeMap<PathBuf, String>,
        points: &mut BTreeSet<PathBuf>,
        notes: &mut Vec<String>,
    ) -> Vec<PathBuf> {
        let mut retired = Vec::new();
        observations.retain(|point, observation| {
            // What: only the same checkout mount can identify a replacement.
            // Why: a private mount namespace gives the same checkout a different mount number.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!sameCheckoutMount) return keepEvidence()
            // ```
            let Some((root, slot)) = checkout_of(point) else {
                return false;
            };
            let Some(checkout) = self.zfs_root(root) else {
                return true;
            };
            if !observation.starts_with(&format!("{PREFIX} {} {checkout} ", self.boot)) {
                return true;
            }
            if self.lines.iter().any(|line| return line.point == *point) {
                return self.observe(point).as_ref() == Some(observation);
            }
            if let Ok(found) = std::fs::symlink_metadata(point) {
                return found.is_dir() && Self::original_binding(root, slot, observation);
            }
            if !points.contains(point) || !self.confirmed(point, observation) {
                return true;
            }
            if self.dry_run {
                notes.push(format!(
                    "mount record: would retire {point:?} on a real pass because Git confirmed destruction of this exact clone; this dry run judges as if it were retired"
                ));
            }
            points.remove(point);
            retired.push(point.clone());
            // A dry run keeps the evidence, which the real run has yet to act on.
            return self.dry_run;
        });
        return retired;
    }
}

/// What:
///  Claim just the read,
///  reconciliation and replacement of the one shared mount record.
/// Why:
///  Two atomic renames can still discard a protection the other pass just saved.
///  The record changes inode on each rename,
///  so only a separate,
///  stable file can coordinate its writers.
///  The kernel releases the claim on close,
///  including after a crash and across PID namespaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using writer = tryLock(stableFile)
/// if (!writer) return reportSkippedUpdate()
/// ```
fn claim_writer(directory: &Path) -> Result<std::fs::File, String> {
    /// Never follow a link or wait for a reader on a named pipe.
    use std::os::unix::fs::OpenOptionsExt as _;
    let path = directory.join("lean-mount-points.lock");
    std::fs::create_dir_all(directory)
        .map_err(|error| return format!("{}: {error}", directory.display()))?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)
        .mode(0o600)
        .open(&path)
        .map_err(|error| return format!("{}: {error}", path.display()))?;
    if !file.metadata().is_ok_and(|found| return found.is_file()) {
        return Err(format!("{} is not a regular file", path.display()));
    }
    return match file.try_lock() {
        Ok(()) => Ok(file),
        Err(std::fs::TryLockError::WouldBlock) => {
            Err(String::from("another pass is updating the mount record"))
        }
        Err(error) => Err(format!("{}: {error}", path.display())),
    };
}

/// Read both kinds of mount information from the same kernel table.
/// A register we cannot read keeps every mount protected.
pub(in crate::lean_mounts) fn remember_for_run(
    directory: &Path,
    mounted: &[PathBuf],
    text: &str,
    dry_run: bool,
    computer: &crate::lean_mounts::forgetting_a_mount_point::Computer<'_>,
) -> crate::lean_mounts::the_record_corrected_then_read::Correction {
    let lines = mount_table_lines(text);
    let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap_or_default();
    let declared = crate::lean_mounts::read_declared();
    let names = match &declared {
        crate::lean_mounts::DeclaredMounts::Names(points) => Some(points.as_slice()),
        crate::lean_mounts::DeclaredMounts::NotRead(_) => None,
    };
    let facts = Observations {
        boot: boot.trim(),
        lines: &lines,
        unique: &unique_number,
        declared: names,
        dry_run,
    };
    let _writer = match claim_writer(directory) {
        Ok(file) => file,
        Err(reason) => {
            return crate::lean_mounts::the_record_corrected_then_read::only_notes(vec![format!(
                "mount record: {reason}. Skipped this update, so no mount was retired and any new mount needs another pass while it is online"
            )]);
        }
    };
    return super::remember_in(Some(directory), mounted, Some(&facts), Some(computer));
}
