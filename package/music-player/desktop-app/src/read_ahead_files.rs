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
        let room = room_bytes();
        // `take()` moves the value out and leaves `None`.
        let mut known = None;
        if let Some(kept) = self.playing.take() {
            if kept.path == path && fresh(&kept.file, path) {
                known = Some(kept.file);
            } else {
                kept.file.allow(room, false);
            }
        }
        if known.is_none()
            && let Some(kept) = self.next.take()
        {
            if kept.path == path && fresh(&kept.file, path) {
                known = Some(kept.file);
            } else {
                kept.file.allow(room, false);
            }
        }
        // `match` takes the value, or starts one when there is none.
        let file = match known {
            Some(file) => file,
            None => start(path, room),
        };
        file.allow(room, true);
        list(path, &file);
        self.playing = Some(Kept {
            path: path.to_path_buf(),
            file: file.clone(),
        });
        return file;
    }

    /// The held file of the track that follows,
    /// in the room the playing one leaves.
    pub(crate) fn keep_next(
        &mut self,
        path: &Path,
    ) -> HeldFile {
        // On repeat the track that follows is the one that plays: it is held once.
        // A second copy would read the drive again, take memory beside the first and be listed in its place.
        // What is held next stays: it is the track that a press on Next reaches while this one repeats.
        if let Some(playing) = self.playing.as_ref()
            && playing.path == path
            && fresh(&playing.file, path)
        {
            return playing.file.clone();
        }
        // `match` with `if` takes the branch only when the extra test holds too.
        match self.next.as_ref() {
            Some(kept) if kept.path == path && fresh(&kept.file, path) => return kept.file.clone(),
            _ => {}
        }
        let taken = match self.playing.as_ref() {
            Some(kept) => kept.file.held_bytes(),
            None => 0,
        };
        let room = room_bytes().saturating_sub(taken);
        if let Some(old) = self.next.take() {
            old.file.allow(room, false);
        }
        let file = start(path, room);
        list(path, &file);
        self.next = Some(Kept {
            path: path.to_path_buf(),
            file: file.clone(),
        });
        return file;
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
        let file = start(large, PIECE_BYTES * FEWEST_PIECES);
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
        self.playing = None;
        self.next = None;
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
