//! The last place is taken by path where the folder's own record names the same track,
//! so a start does not hash the path of every track in the library.

/// The function under test,
/// the two ways a track is known and the types they need.
use super::{
    AwaitedTrack,
    track_of_the_last_place,
};
/// Paths,
/// borrowed and owned.
use std::path::{
    Path,
    PathBuf,
};
/// The record a music folder keeps of what was heard last.
use truepeak_core::appended_records::ListeningState;

/// A record of the folder that names `below`.
fn record_of(below: &str) -> ListeningState {
    return ListeningState {
        path: below.as_bytes().to_vec(),
        position_secs: 3.0,
        written_at_nanos: 1,
    };
}

/// The folder's record names the same track:
/// its path is known,
/// and nothing has to be searched.
#[test]
fn the_same_track_is_taken_by_its_path() {
    let hash = crate::session::hash_of_a_track(b"A/b.flac");
    let track = track_of_the_last_place(Path::new("/music"), &hash, Some(&record_of("A/b.flac")));
    assert!(
        matches!(track, AwaitedTrack::Path(path) if path == PathBuf::from("/music").join("A").join("b.flac"))
    );
}

/// Another track or no record at all leaves the hash to be searched for.
#[test]
fn another_track_or_no_record_leaves_the_hash() {
    let hash = crate::session::hash_of_a_track(b"A/b.flac");
    for record in [Some(record_of("A/c.flac")), None] {
        let track = track_of_the_last_place(Path::new("/music"), &hash, record.as_ref());
        assert!(matches!(track, AwaitedTrack::Hash(kept) if kept == hash));
    }
}
