//! A provider can return a pipe instead of a file.
//! The worker polls for
//! audio data and replacement together so an idle provider cannot keep
//! a new load or engine shutdown waiting for its first byte.

use monochromatic_audio_decode::source::MediaSource;
use std::{
    fs::File,
    io::{
        self,
        ErrorKind,
        Read,
        Seek,
        SeekFrom,
    },
    os::{
        fd::AsRawFd,
        unix::net::UnixStream,
    },
};

/// Dropping the other end of this private socket signals cancellation.
/// A fresh pair per stream prevents an old wakeup reaching its replacement.
pub(super) struct Provider {
    input: File,
    cancelled: UnixStream,
}

impl Provider {
    pub(super) fn new(input: File) -> io::Result<(Self, UnixStream)> {
        let (cancelled, handle) = UnixStream::pair()?;
        return Ok((
            Self {
                input,
                cancelled,
            },
            handle,
        ));
    }
}

impl MediaSource for Provider {
    fn is_seekable(&self) -> bool {
        return false;
    }

    fn byte_len(&self) -> Option<u64> {
        return None;
    }
}

impl Seek for Provider {
    fn seek(
        &mut self,
        _: SeekFrom,
    ) -> io::Result<u64> {
        return Err(ErrorKind::Unsupported.into());
    }
}

impl Read for Provider {
    /// What:
    /// Sleep until input is ready,
    /// the provider closes or the owner
    /// replaces this stream.
    /// A cancellation takes precedence over stale data.
    /// Why:
    /// No timer or extra worker is needed to interrupt the pending read.
    /// In TypeScript,
    /// `await Promise.race([readable(input), closed(signal)])`.
    fn read(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        if output.is_empty() {
            return Ok(0);
        }
        let mut events = [self.input.as_raw_fd(), self.cancelled.as_raw_fd()].map(|fd| {
            return libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
        });
        loop {
            // SAFETY: Both descriptors are owned by self for this call. poll
            // receives exactly the writable array length and retains no pointer.
            let ready =
                unsafe { libc::poll(events.as_mut_ptr(), events.len() as libc::nfds_t, -1) };
            if ready < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == ErrorKind::Interrupted {
                    continue;
                }
                return Err(error);
            }
            if events[1].revents != 0 {
                return Err(ErrorKind::WouldBlock.into());
            }
            if events[0].revents != 0 {
                return self.input.read(output);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::Write,
        os::fd::OwnedFd,
    };

    #[test]
    fn closing_the_control_handle_interrupts_an_idle_provider() {
        let (input, mut sender) = UnixStream::pair().expect("provider");
        let file = File::from(OwnedFd::from(input));
        let (mut source, cancel) = Provider::new(file).expect("cancellation");
        assert!(!source.is_seekable());
        assert_eq!(source.byte_len(), None);
        assert!(source.seek(SeekFrom::Start(0)).is_err());
        assert_eq!(source.read(&mut []).expect("empty"), 0);
        let mut bytes = [0; 4];
        sender.write_all(b"RIFF").expect("provider prefix");
        source.read_exact(&mut bytes).expect("header");
        assert_eq!(&bytes, b"RIFF");
        let (result, answer) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            let read = source.read(&mut bytes);
            result.send(read).expect("report read");
        });
        // Bound the negative control using the same worker deadline as engine tests.
        let bound = monochromatic_waiting_in_tests::A_HANG;
        drop(cancel);
        let read = answer.recv_timeout(bound);
        drop(sender);
        worker.join().expect("worker");
        assert_eq!(
            read.expect("interrupted").expect_err("cancel").kind(),
            ErrorKind::WouldBlock
        );
    }
}
