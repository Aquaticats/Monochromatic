//! Exercise the same logical offsets with a header window and an ordinary
//! memory-backed cursor,
//! including an out-of-range position and a short tail.

use super::{
    HEADER_BYTES,
    HeaderInput,
};
use std::io::{
    Cursor,
    Read,
    Seek,
    SeekFrom,
};

/// Small reads can be served within the window in either direction.
/// A jump beyond the window must not reuse bytes from the old position.
#[test]
fn repeated_positions_and_end_offsets_match_an_unbuffered_reader() {
    let data = (0..HEADER_BYTES * 3)
        .map(|index| return index as u8)
        .collect::<Vec<_>>();
    let mut cursor = Cursor::new(&data);
    cursor.set_position(HEADER_BYTES as u64);
    let mut input = HeaderInput::open(cursor).expect("rewind the supplied handle");
    let mut expected = Cursor::new(&data);
    let mut left = [0; 11];
    let mut right = left;
    let last = data.len() as u64;
    for request in [
        SeekFrom::Start(0),
        SeekFrom::Current(-(left.len() as i64)),
        SeekFrom::Start(HEADER_BYTES as u64 - 1),
        SeekFrom::End(-2),
        SeekFrom::End(0),
        SeekFrom::End(-(left.len() as i64)),
        SeekFrom::Start(u64::MAX),
        SeekFrom::Start(0),
        SeekFrom::Start(last + 1),
        SeekFrom::Current(-(last as i64)),
    ] {
        let position = expected.seek(request).expect("reference");
        assert_eq!(input.seek(request).expect("file"), position);
        assert_eq!(input.stream_position().expect("position"), position);
        // A plain read can stop at the buffer edge. Ask for the whole
        // field exactly as the header parsers do and verify its final offset.
        let count = expected.read(&mut right).expect("reference");
        input.read_exact(&mut left[..count]).expect("header bytes");
        assert_eq!(left, right);
        assert_eq!(
            input.stream_position().expect("after read"),
            expected.position()
        );
    }
    assert!(input.seek(SeekFrom::End(-((last + 1) as i64))).is_err());
    input.rewind().expect("reset");
    assert!(input.seek(SeekFrom::Current(-1)).is_err());
}

/// A container can request more than one header at once.
/// The reader
/// can bypass the cache,
/// then resume with an empty or a short read.
#[test]
fn large_reads_and_zero_length_reads_do_not_move_the_reported_position_twice() {
    let data = vec![7; HEADER_BYTES * 2];
    let mut view = HeaderInput::open(Cursor::new(&data)).expect("rewind");
    assert_eq!(view.read(&mut []).expect("empty"), 0);
    assert_eq!(view.stream_position().expect("start"), 0);
    let mut output = vec![0; data.len()];
    view.read_exact(&mut output).expect("bulk");
    assert_eq!(output, data);
    assert_eq!(view.stream_position().expect("position"), data.len() as u64);
    assert_eq!(view.read(&mut output).expect("end"), 0);
}
