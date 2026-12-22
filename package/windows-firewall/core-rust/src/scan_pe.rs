//! Is this file actually a Windows executable?
//!
//! Extension matching alone is not enough,
//! for two reasons:
//!
//! * A `.exe` that is not a PE binary produces a firewall rule that can never
//!   match anything.
//! * More usefully,
//!   a file still being written by an installer usually fails
//!   this check,
//!   so the sniff doubles as a cheap "is it finished" test on the
//!   live-event path.
//!
//! The check is three reads totalling ten bytes — cheap enough to run on every
//! candidate during a full sweep of a large tree.

use std::fs::File;
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
use std::path::Path;

use crate::scan_path::to_verbatim;

/// Offset of `e_lfanew` in the DOS header:
/// the file offset of the PE signature.
const E_LFANEW_OFFSET: u64 = 0x3C;

/// A sane ceiling for `e_lfanew`.
/// The real value is a few hundred bytes in any
/// normal binary;
/// a huge one means a corrupt or hostile header,
/// and seeking to
/// it would be a pointless disk trip.
const MAX_PE_OFFSET: u32 = 0x1000_0000;

/// True when `path` starts with `MZ` and has a `PE\0\0` signature where the DOS
/// header says it should.
///
/// Returns `false` rather than erroring for anything unreadable — a locked file,
/// a permission failure,
/// a truncated header.
/// The caller's question is "should I
/// make a rule for this",
/// and the answer for all of those is no,
/// at least for now.
pub fn is_pe(path: &Path) -> bool {
    return read_pe(path).unwrap_or(false);
}

fn read_pe(path: &Path) -> std::io::Result<bool> {
    // Verbatim so the check works on paths past MAX_PATH; the walker hands us
    // deep paths routinely.
    let mut f = File::open(to_verbatim(path))?;

    let mut mz = [0u8; 2];
    f.read_exact(&mut mz)?;
    if &mz != b"MZ" {
        return Ok(false);
    }

    f.seek(SeekFrom::Start(E_LFANEW_OFFSET))?;
    let mut lfanew = [0u8; 4];
    f.read_exact(&mut lfanew)?;
    let offset = u32::from_le_bytes(lfanew);

    if !(4..=MAX_PE_OFFSET).contains(&offset) {
        return Ok(false);
    }

    f.seek(SeekFrom::Start(u64::from(offset)))?;
    let mut sig = [0u8; 4];
    f.read_exact(&mut sig)?;

    return Ok(&sig == b"PE\0\0");
}

/// Can this file be opened for exclusive access?
///
/// Used to decide whether a writer still holds it.
/// An installer fires a Create
/// event when it begins copying,
/// not when it finishes,
/// so acting on the event
/// alone produces rules for half-written files.
///
/// `false` means "someone else has it open" — or that it vanished,
/// which for the
/// caller's purposes is the same answer:
/// not yet.
#[cfg(windows)]
pub fn is_settled(path: &Path) -> bool {
    use std::os::windows::fs::OpenOptionsExt;

    // dwShareMode = 0: deny all sharing. Succeeds only if nothing else has the
    // file open, which is precisely the question.
    return std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(to_verbatim(path))
        .is_ok();
}

#[cfg(not(windows))]
pub fn is_settled(path: &Path) -> bool {
    path.exists()
}

#[cfg(test)]
#[path = "scan_pe_tests.rs"]
mod tests;
