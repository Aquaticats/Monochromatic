//! Exercise byte addressing and input rollback without requiring an external decoder.

use super::{
    Codec,
    Reader,
    locations::Index,
};
use std::{
    cell::Cell,
    io::{
        self,
        Cursor,
        ErrorKind,
        Read,
        Seek,
        SeekFrom,
    },
};

const SONG: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone-opus.mp4");

/// A reader can be interrupted after a partial read.
/// The next attempt must
/// reposition from the packet's real offset,
/// not the partially advanced cursor.
pub(super) struct Partial<'a> {
    pub(super) file: Cursor<&'a [u8]>,
    pub(super) interrupt_after: &'a Cell<Option<usize>>,
    pub(super) bytes: &'a Cell<usize>,
}

impl Read for Partial<'_> {
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        let size = match self.interrupt_after.take() {
            Some(0) => return Err(ErrorKind::WouldBlock.into()),
            Some(count) => {
                self.interrupt_after.set(Some(0));
                count.min(buffer.len())
            }
            None => buffer.len(),
        };
        let read = self.file.read(&mut buffer[..size])?;
        self.bytes.set(self.bytes.get() + read);
        return Ok(read);
    }
}

impl Seek for Partial<'_> {
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> io::Result<u64> {
        return self.file.seek(to);
    }
}

#[test]
fn opening_skips_the_song_and_an_interrupted_packet_is_retried_at_the_same_offset() {
    let interrupt_after = Cell::new(None);
    let bytes = Cell::new(0);
    let file = Partial {
        file: Cursor::new(SONG),
        interrupt_after: &interrupt_after,
        bytes: &bytes,
    };
    let mut reader =
        Reader::try_open(file, SONG.len()).unwrap_or_else(|(_, error)| panic!("{error}"));
    // This fixture puts the payload before all timing and location tables.
    let moov = SONG
        .windows(4)
        .position(|field| return field == b"moov")
        .expect("moov");
    let mdat = SONG
        .windows(4)
        .position(|field| return field == b"mdat")
        .expect("mdat");
    let media_size = moov - mdat - size_of::<[u32; 2]>();
    assert!(bytes.get() <= SONG.len() - media_size);
    assert_eq!(reader.description().codec, Codec::Opus);
    assert_eq!(reader.description().channels, 2);
    assert_eq!(reader.description().pre_skip, 312);
    interrupt_after.set(Some(1));
    assert!(matches!(reader.next_packet(),Err(error) if error.kind()==ErrorKind::WouldBlock));
    let first = reader.next_packet().expect("retry").expect("packet");
    assert_eq!(first.number, 0);
    let expected = first.bytes.to_vec();
    assert_eq!(expected, &SONG[mdat + 4..mdat + 4 + expected.len()]);
    let mut largest = expected.len();
    while let Some(packet) = reader.next_packet().expect("read") {
        largest = largest.max(packet.bytes.len());
    }
    assert_eq!(largest, reader.largest_packet_bytes());
    reader.seek_to_frame(0);
    assert_eq!(
        reader.next_packet().expect("back").expect("first").bytes,
        expected
    );
    assert_eq!(reader.into_inner().file.into_inner(), SONG);
}

#[test]
fn rejected_files_restore_the_input_without_following_external_references() {
    for (atom, offset, word) in [
        (b"ftyp", 0, *b"junk"),
        (b"dref", 20, 0_u32.to_be_bytes()),
        (b"stco", 12, 0_u32.to_be_bytes()),
        (b"stsc", 16, 0_u32.to_be_bytes()),
        (b"stsz", 12, u32::MAX.to_be_bytes()),
        (b"stts", 8, u32::MAX.to_be_bytes()),
        (b"dOps", 0, [u8::MAX; 4]),
    ] {
        let mut copy = SONG.to_vec();
        let at = copy
            .windows(atom.len())
            .position(|field| return field == atom)
            .expect("fixture field")
            + offset;
        copy[at..at + word.len()].copy_from_slice(&word);
        let Err((input, _)) = Reader::try_open(Cursor::new(&copy), copy.len()) else {
            panic!("accepted {atom:?}");
        };
        assert_eq!(input.position(), 0);
        assert_eq!(input.into_inner(), &copy);
    }
    for truncated in [&SONG[..1], &SONG[..SONG.len() - 1], SONG] {
        let Err((input, _)) = Reader::try_open(Cursor::new(truncated), 0) else {
            panic!("accepted without metadata");
        };
        assert_eq!(input.position(), 0);
    }
}

/// Make one small table from big-endian words.
/// The size includes size and type.
fn table(
    tag: &[u8; 4],
    words: &[u32],
) -> Vec<u8> {
    let mut bytes = (((words.len() + 2) * size_of::<u32>()) as u32)
        .to_be_bytes()
        .to_vec();
    bytes.extend(tag);
    for n in words {
        bytes.extend(n.to_be_bytes());
    }
    return bytes;
}

#[test]
fn multiple_chunks_switch_packet_counts_and_preserve_wide_offsets() {
    let base = u64::from(u32::MAX) + 1;
    // Two packets in the first chunk, one in the second after a video gap.
    let runs = table(b"stsc", &[0, 2, 1, 2, 1, 2, 1, 1]);
    let positions = table(b"co64", &[0, 2, 1, 0, 1, 100]);
    for sizes in [
        table(b"stsz", &[0, 8, 3]),
        table(b"stsz", &[0, 0, 3, 8, 8, 8]),
    ] {
        let tables = [&runs[..], &positions, &sizes].concat();
        let index = Index::build(&tables, base..base + 108, 3, 8).expect("inside data");
        assert_eq!(index.get(0), (base, 8));
        assert_eq!(index.get(1), (base + 8, 8));
        assert_eq!(index.get(2), (base + 100, 8));
        assert!(Index::build(&tables, base..base + 107, 3, 8).is_err());
        assert!(Index::build(&tables, base..base + 108, 3, 7).is_err());
        assert!(Index::build(&tables, base..base + 108, 4, 8).is_err());
        let overlap = table(b"co64", &[0, 2, 1, 0, 1, 15]);
        let broken = [&runs[..], &overlap, &sizes].concat();
        assert!(Index::build(&broken, base..base + 108, 3, 8).is_err());
    }
}

#[test]
fn chapter_text_keeps_media_timestamps_and_cannot_escape_the_payload() {
    let stsc = table(b"stsc", &[0, 1, 1, 2, 1]);
    let stco = table(b"stco", &[0, 1, 44]);
    let stsz = table(b"stsz", &[0, 0, 2, 19, 20]);
    // FFmpeg n9.1 stores "First" and "Finish" with two bytes of length,
    // twelve bytes of encoding metadata and the 22,050 Hz audio clock.
    let mut tables = [stsc, stco, stsz].concat();
    for runs in [&[0, 1, 1, 11_025], &[0, 1, 3, 11_025]] {
        let broken = [&tables[..], &table(b"stts", runs)].concat();
        assert!(super::text_samples(&broken, 44..83, 2, 20).is_err());
    }
    tables.extend(table(b"stts", &[0, 2, 1, 11_025, 1, 15_435]));
    let chapters = super::text_samples(&tables, 44..83, 2, 20).expect("chapter track");
    assert_eq!(chapters[0].data, 44..63);
    assert_eq!(chapters[1].data, 63..83);
    assert_eq!(chapters[1].tick, 11_025);
    assert!(super::text_samples(&tables, 44..82, 2, 20).is_err());
    assert!(super::text_samples(&tables, 44..83, 1, 20).is_err());
    assert!(super::text_samples(&tables, 44..83, 2, 19).is_err());
}

/// What:
/// A seekable but incomplete file with its leading bytes available.
/// Why:
/// Seeking to the end asks the downloader to move its window to the tail.
/// Even a read straddling the first unavailable packet can block startup.
/// In TypeScript,
/// `read(offset, length) { if (offset + length > held) throw cancelled }`.
pub(super) struct Held<'a>(pub(super) Cursor<&'a [u8]>);

impl Seek for Held<'_> {
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> io::Result<u64> {
        assert!(!matches!(to, SeekFrom::End(_)), "requested the tail");
        return self.0.seek(to);
    }
}

impl Read for Held<'_> {
    fn read(
        &mut self,
        target: &mut [u8],
    ) -> io::Result<usize> {
        if target.len() as u64 + self.0.position() > self.0.get_ref().len() as u64 {
            return Err(ErrorKind::WouldBlock.into());
        }
        return self.0.read(target);
    }
}

/// Reorder the one-chunk Opus fixture as a fast-start file and move its offset.
fn fast_start() -> (Vec<u8>, usize) {
    let find = |tag: &[u8; 4]| {
        return SONG
            .windows(tag.len())
            .position(|part| return part == tag)
            .expect("fixture box")
            - size_of::<u32>();
    };
    let movie = find(b"moov");
    let media = find(b"mdat");
    let head = media + (SONG.len() - movie) + size_of::<[u32; 2]>();
    let mut content = [&SONG[..media], &SONG[movie..], &SONG[media..movie]].concat();
    let first = media + (find(b"stco") - movie) + size_of::<[u32; 4]>();
    content[first..first + size_of::<u32>()].copy_from_slice(&(head as u32).to_be_bytes());
    return (content, head);
}

#[test]
fn held_opens_at_the_head_and_reads_exactly_the_packet_requested() {
    let (bytes, head) = fast_start();
    let mut reference = Reader::try_open(Cursor::new(SONG), SONG.len())
        .unwrap_or_else(|(_, error)| panic!("{error}"));
    let first = reference
        .next_packet()
        .expect("read original")
        .expect("packet");
    let held = Held(Cursor::new(&bytes[..head + first.bytes.len()]));
    let mut reader =
        Reader::try_open_held(held, bytes.len()).unwrap_or_else(|(_, error)| panic!("{error}"));
    assert_eq!(
        reader.next_packet().expect("read").expect("first").bytes,
        first.bytes
    );
    assert!(matches!(reader.next_packet(), Err(error) if error.kind() == ErrorKind::WouldBlock));
    reader.seek_to_frame(0);
    assert_eq!(
        reader.next_packet().expect("read").expect("first").bytes,
        first.bytes
    );

    let incomplete = Held(Cursor::new(&bytes[..head - 1]));
    let Err((original, error)) = Reader::try_open_held(incomplete, bytes.len()) else {
        panic!("missing the end of the media header");
    };
    assert_eq!(error.kind(), ErrorKind::WouldBlock);
    assert_eq!(original.0.position(), 0);
}

/// The test fixture's moov is last.
/// Grow the nested cover art well beyond
/// the allowance without moving a packet,
/// and keep the original timing data.
#[test]
fn artwork_and_padding_do_not_consume_the_table_budget() {
    let cover = include_bytes!("../../../music-player/desktop-app/fixture/tone-cover.m4a");
    let allowance = cover.len();
    let mut expanded = cover.to_vec();
    let mut payload = 0;
    for tag in [b"moov", b"udta", b"meta", b"ilst", b"covr", b"data"] {
        let offset = expanded[payload..]
            .windows(tag.len())
            .position(|part| return part == tag)
            .expect("cover ancestor")
            + payload
            - size_of::<u32>();
        let size = super::boxes::word(&expanded, offset).expect("size") + allowance as u32;
        expanded[offset..offset + size_of::<u32>()].copy_from_slice(&size.to_be_bytes());
        payload = offset + size_of::<[u32; 2]>();
    }
    expanded.splice(payload..payload, std::iter::repeat_n(0, allowance));
    for held in [true, false] {
        let bytes = Cell::new(0);
        let file = Partial {
            file: Cursor::new(&expanded),
            interrupt_after: &Cell::new(None),
            bytes: &bytes,
        };
        let mut actual = Reader::open(file, allowance, allowance, !held)
            .unwrap_or_else(|(_, error)| panic!("{error}"));
        assert!(bytes.get() < allowance);
        let mut reference = Reader::try_open(Cursor::new(cover), allowance)
            .unwrap_or_else(|(_, error)| panic!("{error}"));
        assert_eq!(actual.clock().frames(), reference.clock().frames());
        while let Some(packet) = reference.next_packet().expect("original") {
            assert_eq!(
                actual
                    .next_packet()
                    .expect("expanded")
                    .expect("packet")
                    .bytes,
                packet.bytes
            );
        }
        assert!(actual.next_packet().expect("complete").is_none());
    }
}
