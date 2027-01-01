//! What only tests ask of the held files.
//! The app never calls these,
//! so they stand apart from the code that chooses what is held.

/// What:
///     `ReadAhead` holds the file that plays and the one that can come next.
///     `HeldSource` is the decoder's view of a held file.
/// Why:
///     This file adds functions to the first and hands out the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HeldSource, ReadAhead } from "./read_ahead";
/// ```
use super::{
    HeldSource,
    ReadAhead,
};
/// What:
///     `FileIdentity` names a file by device,
///     inode,
///     size and time.
/// Why:
///     A test gives its made-up drive the identity of a real open file,
///     so a second open of that file finds the same bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileIdentity } from "./read_ahead_held_file";
/// ```
use crate::read_ahead_held_file::FileIdentity;
/// What:
///     `Drive` is where a held file's bytes come from,
///     and `HeldFile` is the file as far as it is in memory.
/// Why:
///     Tests bring a drive that stops or fails when they say so,
///     and look at the held file afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Drive, HeldFile } from "monochromatic-file-read-ahead";
/// ```
use monochromatic_file_read_ahead::{
    Drive,
    HeldFile,
};

/// Questions and settings for tests.
impl ReadAhead {
    /// Fixes the room for a test,
    /// so that what fits and what does not is the same on every machine.
    pub(crate) fn set_room(
        &mut self,
        room: usize,
    ) {
        self.room = Some(room);
    }

    /// A test's drive carrying the identity of a real open file.
    pub(crate) fn play_drive_with_identity(
        &mut self,
        token: u64,
        drive: Box<dyn Drive>,
        length: Option<u64>,
        identity: Option<FileIdentity>,
    ) -> HeldSource {
        return self.play_held(token, drive, length, identity);
    }

    /// The playing and the next held file,
    /// each with its token,
    /// for tests.
    pub(crate) fn held(&self) -> [Option<(u64, HeldFile)>; 2] {
        return [self.playing.as_ref(), self.next.as_ref()]
            .map(|slot| return slot.map(|kept| return (kept.token, kept.file.clone())));
    }
}
