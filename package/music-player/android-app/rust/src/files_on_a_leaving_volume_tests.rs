//! Tests of closing the files under a folder,
//! with real files,
//! the real list of open files and the real decoder.

/// The function under test and what it asks the system.
use super::{
    close_files_under,
    is_on_volume,
    target_of,
};
/// The decoder that reads a descriptor the app lends.
use crate::decode::open_borrowed_fd;
/// A real WAV file of the given samples,
/// returned open.
use crate::engine_worker::test_output::wav_track;
/// The standard library's reading and writing of files.
use std::io::{
    Read,
    Write,
};
/// The number of an open file.
use std::os::fd::AsRawFd;
/// The owned path type.
use std::path::PathBuf;

/// A new folder under the build folder,
/// standing for one volume.
fn volume(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target/test-scratch")
        .join(format!("{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("the volume's folder is made");
    // The system lists resolved paths.
    return folder.canonicalize().expect("the folder resolves");
}

/// Closes everything under `roots`,
/// waits for the threads and says how many files there were.
fn close_and_wait(roots: &[PathBuf]) -> usize {
    let closing = close_files_under(roots);
    for thread in closing.threads {
        thread.join().expect("a closing thread ends");
    }
    return closing.files;
}

// Every file under the folder is let go of, whoever opened it, and none beside it, even with a name that starts
// the same.
#[test]
fn the_open_files_of_one_volume_are_closed_and_no_other() {
    let card = volume("CARD");
    let other = card.with_file_name(format!(
        "{}-2",
        card.file_name().expect("a name").to_string_lossy()
    ));
    std::fs::create_dir_all(&other).expect("the other volume's folder is made");
    std::fs::write(card.join("track"), b"music").expect("a file on the card");
    std::fs::write(other.join("track"), b"music").expect("a file beside it");
    let mut on_card = std::fs::File::open(card.join("track")).expect("opens");
    let mut written = std::fs::File::create(card.join("record")).expect("creates");
    let mut beside = std::fs::File::open(other.join("track")).expect("opens");

    assert_eq!(close_and_wait(std::slice::from_ref(&card)), 2);

    assert_eq!(
        target_of(on_card.as_raw_fd()),
        Some(PathBuf::from("/dev/null"))
    );
    assert_eq!(
        target_of(written.as_raw_fd()),
        Some(PathBuf::from("/dev/null"))
    );
    let mut bytes = Vec::new();
    assert!(
        on_card.read_to_end(&mut bytes).is_err(),
        "reading must fail and not look like the end"
    );
    assert!(
        written.write_all(b"half a record").is_err(),
        "writing must fail and not be swallowed"
    );
    beside
        .read_to_end(&mut bytes)
        .expect("the other volume's file is read");
    assert_eq!(bytes, b"music");
    std::fs::remove_dir_all(&card).expect("cleared");
    std::fs::remove_dir_all(&other).expect("cleared");
}

// A decoder whose file is taken away answers an error: an end would let a measurement keep a level of half a track.
#[test]
fn a_decoder_whose_file_was_closed_answers_an_error_and_not_the_end() {
    let samples = vec![1000_i16; 2_000_000];
    let track = wav_track(&samples);
    let mut source = open_borrowed_fd(track.as_raw_fd()).expect("the track opens");
    assert!(
        !source
            .next_chunk()
            .expect("the first chunk decodes")
            .is_empty()
    );
    let path = target_of(track.as_raw_fd()).expect("the track is open");
    // The test track's name is already removed, which the system marks behind the path; the folder still matches.
    let folder = path.parent().expect("a folder").to_path_buf();

    assert_eq!(
        close_and_wait(&[folder]),
        2,
        "the lent descriptor and the decoder's own"
    );

    let failed = loop {
        match source.next_chunk() {
            Ok(chunk) if chunk.is_empty() => break false,
            Ok(_) => {}
            Err(_) => break true,
        }
    };
    assert!(
        failed,
        "the decoder took the closed file for the end of the track"
    );
}

// The paths are the two the system listed for one card on an Android 17 emulator, in the volume service's log.
#[test]
fn a_card_is_known_under_each_path_android_shows_it_at() {
    let card = std::path::Path::new("/storage/CEAD-B0B7");
    for target in [
        "/storage/CEAD-B0B7/Music/Slow/old1.flac",
        "/mnt/user/0/CEAD-B0B7/Music/Slow/old1.flac",
    ] {
        assert!(is_on_volume(std::path::Path::new(target), card), "{target}");
    }
    for target in [
        "/storage/CEAD-B0B7-2/a.flac",
        "/mnt/user/0/emulated/0/a.flac",
        "/data/CEAD-B0B7/a.flac",
    ] {
        assert!(
            !is_on_volume(std::path::Path::new(target), card),
            "{target}"
        );
    }
}
