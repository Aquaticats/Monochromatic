//! The held files of the playing and next track:
//! choosing,
//! keeping and letting them go.

/// Import the parent module's held-file registry,
/// helpers and read-ahead types.
use super::*;

/// One held file and where it is.
struct Kept {
    /// The path it was opened by.
    path: PathBuf,
    /// The bytes.
    file: HeldFile,
}

/// The files the player holds.
/// `Default` gives the empty one.
#[derive(Default)]
pub(crate) struct ReadAhead {
    /// The one that is heard.
    playing: Option<Kept>,
    /// The one that can come next.
    next: Option<Kept>,
}

/// The fewest pieces a new file starts with until its header is read.
fn small_start_room(room: usize) -> usize {
    return room.min(FEWEST_PIECES * PIECE_BYTES);
}

/// Choosing what is held as the player moves on.
impl ReadAhead {
    /// Whether the bytes of `path` are held for playing or for what follows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holds(path: string): boolean
    /// ```
    pub(crate) fn holds(
        &self,
        path: &Path,
    ) -> bool {
        // What:     `[&self.playing, &self.next]` is a list of borrows of the two slots;
        //           `.iter().flatten()` walks only those that are filled.
        // Why:      Either slot will do; a spent file has given its memory back.
        // In TS you'd write (pseudocode):
        // ```ts
        // return [this.playing, this.next].some((kept) => kept?.path === path && !kept.file.isSpent());
        // ```
        for kept in [&self.playing, &self.next].into_iter().flatten() {
            if kept.path == path && !kept.file.is_spent() {
                return true;
            }
        }
        return false;
    }

    /// The held file of the track that is about to be heard.
    /// It gets the whole room,
    /// and what is no longer heard stops reading ahead.
    pub(crate) fn play(
        &mut self,
        path: &Path,
    ) -> HeldFile {
        return self
            .play_checked_with_start(path, None, false)
            .expect("a play without a waiting command cannot be ended");
    }

    /// The held file of the track that is about to be heard,
    /// with a command wait that can end the freshness question to the drive.
    pub(crate) fn play_checked(
        &mut self,
        path: &Path,
        waiter: Option<(&crate::drive_wait::DriveWait, crate::drive_wait::WaitTicket)>,
    ) -> Option<HeldFile> {
        return self.play_checked_with_start(path, waiter, true);
    }

    /// The held file of the track that is about to be heard.
    /// A new file starts with only a few pieces until its header is read,
    /// so its room can follow what it holds.
    fn play_checked_with_start(
        &mut self,
        path: &Path,
        waiter: Option<(&crate::drive_wait::DriveWait, crate::drive_wait::WaitTicket)>,
        start_bounded: bool,
    ) -> Option<HeldFile> {
        let room = room_bytes();
        // Check an already held copy before changing any slot, so an ended wait leaves the slots as they were.
        let mut playing_fresh = false;
        if let Some(kept) = self.playing.as_ref()
            && kept.path == path
        {
            match fresh_for(&kept.file, path, waiter) {
                Freshness::Fresh => playing_fresh = true,
                Freshness::Changed => {}
                Freshness::WaitEnded => return None,
            }
        }
        let mut next_fresh = false;
        if !playing_fresh
            && let Some(kept) = self.next.as_ref()
            && kept.path == path
        {
            match fresh_for(&kept.file, path, waiter) {
                Freshness::Fresh => next_fresh = true,
                Freshness::Changed => {}
                Freshness::WaitEnded => return None,
            }
        }
        // `take()` moves the value out and leaves `None`.
        let mut known = None;
        if let Some(kept) = self.playing.take() {
            if kept.path == path && playing_fresh {
                known = Some(kept.file);
            } else {
                kept.file.allow(room, false);
            }
        }
        if known.is_none()
            && let Some(kept) = self.next.take()
        {
            if kept.path == path && next_fresh {
                known = Some(kept.file);
            } else {
                kept.file.allow(room, false);
                kept.file.interrupt_waiting_readers();
            }
        }
        // `match` takes the value, or starts one when there is none.
        let file = match known {
            Some(file) => file,
            None => {
                let start_room = if start_bounded {
                    small_start_room(room)
                } else {
                    room
                };
                start(path, start_room)
            }
        };
        file.set_full_room_bytes(room);
        file.allow(file.room_bytes(), true);
        list(path, &file);
        self.playing = Some(Kept {
            path: path.to_path_buf(),
            file: file.clone(),
        });
        return Some(file);
    }

    /// The held file of the track that follows,
    /// in the room the playing one leaves.
    pub(crate) fn keep_next(
        &mut self,
        path: &Path,
    ) -> HeldFile {
        return self
            .keep_next_checked(path, None)
            .expect("a keep_next without a waiting command cannot be ended");
    }

    /// The held file of the track that follows,
    /// checking a ready held file against the drive through `waiter`.
    pub(crate) fn keep_next_checked(
        &mut self,
        path: &Path,
        waiter: Option<(&crate::drive_wait::DriveWait, crate::drive_wait::WaitTicket)>,
    ) -> Option<HeldFile> {
        // On repeat the track that follows is the one that plays: it is held once.
        // A second copy would read the drive again, take memory beside the first and be listed in its place.
        // What is held next stays: it is the track that a press on Next reaches while this one repeats.
        if let Some(playing) = self.playing.as_ref()
            && playing.path == path
            && !playing.file.is_spent()
        {
            if playing.file.readiness(2 * PIECE_BYTES)
                != monochromatic_file_read_ahead::Readiness::Ready
            {
                return Some(playing.file.clone());
            }
            match fresh_for(&playing.file, path, waiter) {
                Freshness::Fresh => return Some(playing.file.clone()),
                Freshness::Changed => {}
                Freshness::WaitEnded => return None,
            }
        }
        // `match` with `if` takes the branch only when the extra test holds too.
        if let Some(kept) = self.next.as_ref()
            && kept.path == path
            && !kept.file.is_spent()
        {
            if kept.file.readiness(2 * PIECE_BYTES)
                != monochromatic_file_read_ahead::Readiness::Ready
            {
                return Some(kept.file.clone());
            }
            match fresh_for(&kept.file, path, waiter) {
                Freshness::Fresh => return Some(kept.file.clone()),
                Freshness::Changed => {}
                Freshness::WaitEnded => return None,
            }
        }
        let taken = match self.playing.as_ref() {
            Some(kept) => kept.file.held_bytes(),
            None => 0,
        };
        let room = room_bytes().saturating_sub(taken);
        if let Some(old) = self.next.take() {
            old.file.allow(room, false);
            old.file.interrupt_waiting_readers();
        }
        let file = start(path, small_start_room(room));
        file.set_full_room_bytes(room);
        list(path, &file);
        self.next = Some(Kept {
            path: path.to_path_buf(),
            file: file.clone(),
        });
        let probe_path = path.to_path_buf();
        let probe_held = file.clone();
        if let Err(error) = std::thread::Builder::new()
            .name("next track picture probe".to_owned())
            .spawn(move || {
                crate::decode::limit_picture_room_of_held(&probe_path, &probe_held);
            })
        {
            tracing::warn!(error = %error, "could not start the next track's picture probe");
        }
        return Some(file);
    }

    /// Forgets a slot whose held file was given up,
    /// so it is read anew next time.
    pub(crate) fn forget_if_spent(
        &mut self,
        path: &Path,
    ) {
        for slot in [&mut self.playing, &mut self.next] {
            if let Some(kept) = slot.as_ref()
                && kept.path == path
                && kept.file.is_spent()
            {
                *slot = None;
            }
        }
    }

    /// The stamp of a held file of `path`,
    /// without asking the drive.
    pub(crate) fn stamp_of(
        &self,
        path: &Path,
    ) -> Option<Stamp> {
        for kept in [&self.playing, &self.next].into_iter().flatten() {
            if kept.path == path {
                return kept.file.stamp();
            }
        }
        return None;
    }

    /// The held file of `path`,
    /// without asking the drive.
    pub(crate) fn held_file_of(
        &self,
        path: &Path,
    ) -> Option<HeldFile> {
        for kept in [&self.playing, &self.next].into_iter().flatten() {
            if kept.path == path {
                return Some(kept.file.clone());
            }
        }
        return None;
    }

    /// Fetches `path`,
    /// the track that can come next,
    /// once the playing file is in memory whole.
    /// Cheap to call on every turn of the player's loop.
    pub(crate) fn fetch_next(
        &mut self,
        path: &Path,
    ) {
        let Some(playing) = self.playing.as_ref() else {
            return;
        };
        if playing.path == path {
            return;
        }
        if let Some(next) = self.next.as_ref()
            && next.path == path
        {
            return;
        }
        if !playing.file.is_whole() {
            return;
        }
        if room_bytes().saturating_sub(playing.file.held_bytes()) < FEWEST_PIECES * PIECE_BYTES {
            return;
        }
        // The held file stays in `self.next`; this copy of the pointer is not needed.
        drop(self.keep_next(path));
    }

    /// Lets every held file go.
    /// Put a file that never gets whole in the place of the playing one,
    /// read as a slow drive gives it.
    #[cfg(test)]
    pub(crate) fn play_from_a_slow_drive(
        &mut self,
        path: &Path,
    ) {
        let file = HeldFile::start(
            Box::new(|| {
                return Ok(
                    Box::new(crate::files_on_the_drive::Counted::new(SlowDrive)) as Box<dyn Drive>
                );
            }),
            PIECE_BYTES * FEWEST_PIECES,
            Box::new(raise_the_sign_of_what_is_heard),
        );
        self.playing = Some(Kept {
            path: path.to_path_buf(),
            file,
        });
    }

    /// Keep a real file as the playing one with too little room to ever be whole.
    #[cfg(test)]
    // Its one caller reads the Linux list of open files.
    #[cfg(target_os = "linux")]
    pub(crate) fn play_without_room(
        &mut self,
        path: &Path,
        large: &Path,
    ) {
        let file = start(large, small_start_room(PIECE_BYTES * FEWEST_PIECES));
        self.playing = Some(Kept {
            path: path.to_path_buf(),
            file,
        });
    }

    /// Whether all of `path` is in memory for the playing or the next track.
    pub(crate) fn holds_whole(
        &self,
        path: &Path,
    ) -> bool {
        for kept in [&self.playing, &self.next].into_iter().flatten() {
            if kept.path == path && kept.file.is_whole() {
                return true;
            }
        }
        return false;
    }

    /// Stop reading every file that is not yet whole,
    /// also one another decoder holds,
    /// so that its file on the drive is closed.
    pub(crate) fn let_go_of_unfinished(&mut self) {
        for slot in [&mut self.playing, &mut self.next] {
            // What: `if let ... && let` looks only when the slot holds a file.
            if let Some(kept) = slot.as_ref()
                && !kept.file.is_whole()
            {
                *slot = None;
            }
        }
        let held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
        // What: `(_, weak)` takes the pair apart; `upgrade` gives the file while someone still holds it.
        for (_, weak) in held.iter() {
            if let Some(file) = weak.upgrade()
                && !file.is_whole()
            {
                file.let_go();
            }
        }
    }

    /// Drop both files.
    pub(crate) fn clear(&mut self) {
        if let Some(kept) = self.playing.take() {
            kept.file.interrupt_waiting_readers();
        }
        if let Some(kept) = self.next.take() {
            kept.file.interrupt_waiting_readers();
        }
    }

    /// The playing and the next held file,
    /// for tests.
    #[cfg(test)]
    pub(crate) fn held(&self) -> [Option<(PathBuf, HeldFile)>; 2] {
        // `map` turns `Some(kept)` into `Some(pair)` and leaves `None`.
        return [&self.playing, &self.next].map(|slot| {
            return slot
                .as_ref()
                .map(|kept| return (kept.path.clone(), kept.file.clone()));
        });
    }
}

/// Tests of the held files with the fixtures.
/// A drive that gives a large file slowly.
#[cfg(test)]
struct SlowDrive;

/// Reading it.
#[cfg(test)]
impl monochromatic_file_read_ahead::Drive for SlowDrive {
    /// A file far larger than is ever read in a test.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return Ok(Stamp {
            size: u64::from(u32::MAX),
            modified_nanos: 0,
        });
    }

    /// Some bytes after a while.
    fn read_at(
        &mut self,
        _offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        std::thread::sleep(std::time::Duration::from_millis(20));
        into.fill(0);
        return Ok(into.len());
    }
}
