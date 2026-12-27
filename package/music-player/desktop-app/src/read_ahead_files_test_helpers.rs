//! Test-only drive and held-file helpers for `read_ahead_files.rs`.

/// Import the parent module's held-file names and helpers.
use super::*;

/// Test-only operations on the held files.
impl ReadAhead {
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
