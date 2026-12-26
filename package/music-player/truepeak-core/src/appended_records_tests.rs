//! Unit tests for the appended-record file module.

use super::encoding::{
    HEADER_LEN,
    MARK,
    MAX_ENCODED_PAYLOAD_BYTES,
    encode_frame,
    encode_header,
};
use super::types::{
    FileKind,
    ListeningState,
    ParsedFileName,
    ReadOutcome,
    ReadStats,
    Record,
    TrackFact,
};
use super::writer::verify_read_back;
use super::{
    MAX_FRAME_BYTES,
    append_records,
    file_name,
    parse_file_name,
    read_records,
    rewrite_is_due,
    rewrite_is_due_for_counts,
    write_new_file,
};
use crate::decision::DecisionKind;
use crate::policy::CacheIdentity;
use std::ffi::OsStr;
// Only the tests with a name that is not UTF-8 build an owned one, and they run on Unix alone.
#[cfg(unix)]
use std::ffi::OsString;
use std::fs::{
    self,
    File,
    OpenOptions,
};
use std::io::{
    self,
    Write,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

static SCRATCH_SEQ: AtomicU64 = AtomicU64::new(0);

// A unique disposable directory under the crate's test scratch root.
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(label: &str) -> ScratchDir {
        let seq = SCRATCH_SEQ.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let dir = crate::test_scratch::scratch_root()
            .join(format!("appended-records-{label}-{pid}-{seq}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("make scratch dir");
        return ScratchDir(dir);
    }

    fn path(&self) -> &Path {
        return &self.0;
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// Open a fresh read-write file at `path`, emptying any previous content.
fn open_rw(path: &Path) -> File {
    return OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .expect("open scratch file");
}

// Open an existing file read-write without changing its bytes.
fn open_existing_rw(path: &Path) -> File {
    return OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .expect("open existing scratch file");
}

// A fact with every optional field present and unusual values.
fn full_fact(
    path: &[u8],
    number: u64,
) -> TrackFact {
    return TrackFact {
        path: path.to_vec(),
        size: number * 7,
        time_nanos: -1_234_567_890_000_i128 - i128::from(number),
        duration_secs: Some(123.456_789_f64),
        gain: Some(0.75_f32),
        measured_peak: Some(-0.5_f32),
        decision_kind: Some(DecisionKind::ProbeEstimate),
        measured_by: Some(CacheIdentity {
            policy_id: 0x1122_3344_5566_7788,
            meter_id: 0x99aa_bbcc_ddee_ff00,
            decoder_stack_id: 0x0102_0304_0506_0708,
            schema_version: 2,
        }),
        content_id: Some(u128::from(number) << 64 | u128::from(number)),
        gone_since_day: Some(20_000 + number as u32),
    };
}

// A fact with no optional fields present.
fn bare_fact(
    path: &[u8],
    number: u64,
) -> TrackFact {
    return TrackFact {
        path: path.to_vec(),
        size: number,
        time_nanos: 42,
        duration_secs: None,
        gain: None,
        measured_peak: None,
        decision_kind: None,
        measured_by: None,
        content_id: None,
        gone_since_day: None,
    };
}

// One listening-state record with distinct values.
fn state(
    path: &[u8],
    number: u64,
) -> ListeningState {
    return ListeningState {
        path: path.to_vec(),
        position_secs: number as f64 / 10.0,
        written_at_nanos: 1_700_000_000_000_000_000_i128 + i128::from(number),
    };
}

// Build the complete bytes and each record's half-open byte range without touching disk.
fn encoded_file(records: &[Record]) -> (Vec<u8>, Vec<(usize, usize)>) {
    let mut bytes: Vec<u8> = encode_header().to_vec();
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for record in records {
        let frame = encode_frame(record).expect("encode test record");
        let start = bytes.len();
        bytes.extend_from_slice(&frame);
        ranges.push((start, bytes.len()));
    }
    return (bytes, ranges);
}

// Read every delivered record and return them with the stats.
fn read_all(file: &File) -> (Vec<Record>, ReadStats) {
    let mut records: Vec<Record> = Vec::new();
    let outcome = read_records(file, |record| {
        records.push(record);
    })
    .expect("read records");
    match outcome {
        ReadOutcome::Records(stats) => return (records, stats),
        other => panic!("expected records, got {other:?}"),
    }
}

// Write raw bytes to a path and open the result read-write.
fn rewrite_bytes(
    path: &Path,
    bytes: &[u8],
) -> File {
    fs::write(path, bytes).expect("write raw bytes");
    return open_existing_rw(path);
}

#[test]
fn file_name_spells_kind_and_both_numbers_in_fixed_lowercase_hex() {
    assert_eq!(
        file_name(FileKind::Facts, 2, 5),
        "facts-0000000000000002-0000000000000005"
    );
    assert_eq!(
        file_name(FileKind::ListeningState, u64::MAX, 0),
        "listening-ffffffffffffffff-0000000000000000"
    );
}

#[test]
fn parse_file_name_accepts_only_the_exact_form_and_returns_fields() {
    let facts = file_name(FileKind::Facts, 0x1234, 9);
    assert_eq!(
        parse_file_name(OsStr::new(&facts)),
        Some(ParsedFileName {
            kind: FileKind::Facts,
            installation_number: 0x1234,
            file_number: 9,
        })
    );
    let state = file_name(FileKind::ListeningState, 0, 1);
    assert_eq!(
        parse_file_name(OsStr::new(&state)),
        Some(ParsedFileName {
            kind: FileKind::ListeningState,
            installation_number: 0,
            file_number: 1,
        })
    );
    let refused = [
        "facts-0000000000000001-0000000000000001 (1)",
        "facts-0000000000000001-0000000000000001.tmp",
        "facts-0000000000000001-0000000000000001.dat",
        "FACTS-0000000000000001-0000000000000001",
        "facts-000000000000001-0000000000000001",
        "facts-00000000000000001-0000000000000001",
        "facts-0000000000000001-000000000000000G",
        "facts-000000000000001-0000000000000001-extra",
        "facts-0x00000000000001-0000000000000001",
        "facts--0000000000000001-0000000000000001",
        "other-0000000000000001-0000000000000001",
        "",
        "facts",
    ];
    for name in refused {
        assert_eq!(parse_file_name(OsStr::new(name)), None, "name {name}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let non_utf8 = OsString::from_vec(vec![b'f', 0xff]);
        assert_eq!(parse_file_name(&non_utf8), None);
    }
}

#[test]
fn roundtrip_writes_reads_and_appends_both_record_kinds_through_one_open_file() {
    let dir = ScratchDir::new("roundtrip");
    let path = dir.path().join("data");
    let file = open_rw(&path);
    let non_utf8_path = vec![b'a', 0xFF, b'b', 0xFE, 0x00, b'/', 0xF0, 0x28];
    let records = [
        Record::Fact(full_fact(&non_utf8_path, 1)),
        Record::Fact(bare_fact(b"plain/song.flac", 2)),
        Record::ListeningState(state(&[0xFE, 0xFF, 0xFE], 3)),
    ];
    write_new_file(&file, &[records[0].clone(), records[1].clone()]).expect("write new file");
    let (first, stats) = read_all(&file);
    assert_eq!(first, records[..2].to_vec());
    assert_eq!(stats.records, 2);
    assert!(verify_read_back(&file, &records[..2]).is_ok());
    append_records(&file, &[records[2].clone()]).expect("append state");
    let (all, all_stats) = read_all(&file);
    assert_eq!(all, records.to_vec());
    assert_eq!(all_stats.records, 3);
    assert!(all_stats.bytes_hashed > 0);
}

#[test]
fn newer_version_is_reported_as_such_and_append_refuses_it() {
    let dir = ScratchDir::new("newer");
    let path = dir.path().join("newer");
    let mut header = encode_header().to_vec();
    header[8..12].copy_from_slice(&2_u32.to_le_bytes());
    let bytes = [header.as_slice(), MARK.as_slice()].concat();
    let file = rewrite_bytes(&path, &bytes);
    let mut called = 0_u32;
    let outcome = read_records(&file, |_| {
        called += 1;
    })
    .expect("read newer");
    assert_eq!(
        outcome,
        ReadOutcome::NewerVersion {
            found: 2,
        }
    );
    assert_eq!(called, 0);
    let error = append_records(&file, &[Record::Fact(bare_fact(b"x", 1))])
        .expect_err("append refuses newer version");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn shorter_foreign_and_old_starts_are_unrecognized() {
    let dir = ScratchDir::new("unrecognized");
    let path = dir.path().join("bad");
    let header = encode_header();
    for len in [0_usize, 1, 7, 8, 11] {
        let file = rewrite_bytes(&path, &header[..len]);
        let outcome = read_records(&file, |_| {}).expect("read short");
        assert_eq!(outcome, ReadOutcome::Unrecognized, "len {len}");
    }
    let mut bad_magic = header;
    bad_magic[0] ^= 0x01;
    let bad_file = rewrite_bytes(&path, &bad_magic);
    assert_eq!(
        read_records(&bad_file, |_| {}).expect("read bad magic"),
        ReadOutcome::Unrecognized
    );
    let mut old = encode_header().to_vec();
    old[8..12].copy_from_slice(&0_u32.to_le_bytes());
    let old_file = rewrite_bytes(&path, &old);
    assert_eq!(
        read_records(&old_file, |_| {}).expect("read old version"),
        ReadOutcome::Unrecognized
    );
}

#[test]
fn every_byte_cut_keeps_earlier_records_and_accepts_more_appended_after_it() {
    let dir = ScratchDir::new("cuts");
    let path = dir.path().join("cuts");
    let records = [
        Record::Fact(full_fact(b"one/\xFF.bin", 1)),
        Record::Fact(bare_fact(b"two.bin", 2)),
        Record::ListeningState(state(b"three", 3)),
    ];
    let (bytes, ranges) = encoded_file(&records);
    let extra = Record::Fact(full_fact(b"appended/\xFE.bin", 4));
    for cut in 0..=bytes.len() {
        let file = rewrite_bytes(&path, &bytes[..cut]);
        let (delivered, _) = if cut < HEADER_LEN {
            let outcome = read_records(&file, |_| {}).expect("read short cut");
            assert_eq!(outcome, ReadOutcome::Unrecognized, "cut {cut}");
            continue;
        } else {
            read_all(&file)
        };
        let mut expected: Vec<Record> = Vec::new();
        for (index, (_, end)) in ranges.iter().enumerate() {
            if *end <= cut {
                expected.push(records[index].clone());
            }
        }
        assert_eq!(delivered, expected, "read at cut {cut}");
        append_records(&file, std::slice::from_ref(&extra)).expect("append after cut");
        let (after, _) = read_all(&file);
        expected.push(extra.clone());
        assert_eq!(after, expected, "append at cut {cut}");
    }
}

#[test]
fn every_bit_flip_after_the_start_loses_only_its_record_and_appended_records_survive() {
    let dir = ScratchDir::new("flips");
    let path = dir.path().join("flips");
    let records = [
        Record::Fact(full_fact(b"first/\xFF.bin", 1)),
        Record::Fact(bare_fact(b"second.bin", 2)),
        Record::ListeningState(state(b"third", 3)),
    ];
    let (bytes, ranges) = encoded_file(&records);
    let extra = Record::ListeningState(state(b"appended", 4));
    for offset in HEADER_LEN..bytes.len() {
        let mut damaged = bytes.clone();
        damaged[offset] ^= 1_u8 << (offset % 8);
        let file = rewrite_bytes(&path, &damaged);
        let (delivered, _) = read_all(&file);
        let damaged_record = ranges
            .iter()
            .position(|(start, end)| return offset >= *start && offset < *end)
            .expect("offset lies in one record");
        let expected: Vec<Record> = records
            .iter()
            .enumerate()
            .filter(|(index, _)| return *index != damaged_record)
            .map(|(_, record)| return record.clone())
            .collect();
        assert_eq!(delivered, expected, "flip at offset {offset}");
        append_records(&file, std::slice::from_ref(&extra)).expect("append after flip");
        let (after, _) = read_all(&file);
        let mut with_extra = expected;
        with_extra.push(extra.clone());
        assert_eq!(after, with_extra, "append after flip at offset {offset}");
    }
}

#[test]
fn a_bit_flip_in_the_header_is_reported_without_losing_the_record_boundary() {
    let dir = ScratchDir::new("header-flip");
    let path = dir.path().join("header");
    let (bytes, _) = encoded_file(&[Record::Fact(bare_fact(b"a", 1))]);
    let mut magic_flip = bytes.clone();
    magic_flip[0] ^= 0x01;
    let magic_file = rewrite_bytes(&path, &magic_flip);
    assert_eq!(
        read_records(&magic_file, |_| {}).expect("read magic flip"),
        ReadOutcome::Unrecognized
    );
    let mut newer_flip = bytes.clone();
    newer_flip[8] ^= 0x02;
    let newer_file = rewrite_bytes(&path, &newer_flip);
    assert_eq!(
        read_records(&newer_file, |_| {}).expect("read newer flip"),
        ReadOutcome::NewerVersion {
            found: 3,
        }
    );
}

#[test]
fn hostile_files_do_more_linear_bytes_read_and_hashed_work() {
    let dir = ScratchDir::new("hostile");
    let path = dir.path().join("hostile");
    let header = encode_header();
    let mut absurd: Vec<u8> = header.to_vec();
    for _ in 0..4096 {
        absurd.extend_from_slice(&MARK);
        absurd.extend_from_slice(&u32::MAX.to_le_bytes());
    }
    let mut max_len: Vec<u8> = header.to_vec();
    for _ in 0..4096 {
        max_len.extend_from_slice(&MARK);
        max_len.extend_from_slice(&(MAX_ENCODED_PAYLOAD_BYTES as u32).to_le_bytes());
        max_len.extend_from_slice(&[0_u8; 32]);
    }
    let mut marks_in_payload: Vec<u8> = header.to_vec();
    for _ in 0..4096 {
        marks_in_payload.extend_from_slice(&MARK);
        marks_in_payload.extend_from_slice(&8_u32.to_le_bytes());
        marks_in_payload.extend_from_slice(&MARK);
    }
    let mut bogus_checksums: Vec<u8> = header.to_vec();
    for _ in 0..8192 {
        bogus_checksums.extend_from_slice(&MARK);
        bogus_checksums.extend_from_slice(&4_u32.to_le_bytes());
        bogus_checksums.extend_from_slice(&[0x55_u8; 4]);
        bogus_checksums.extend_from_slice(&[0_u8; 8]);
    }
    for (label, bytes) in [
        ("absurd", absurd),
        ("max_len", max_len),
        ("marks_in_payload", marks_in_payload),
        ("bogus_checksums", bogus_checksums),
    ] {
        let len = bytes.len() as u64;
        let file = rewrite_bytes(&path, &bytes);
        let (records, stats) = read_all(&file);
        assert!(records.is_empty(), "{label} yielded records");
        assert!(
            stats.bytes_read <= len.saturating_mul(4) + MAX_FRAME_BYTES as u64,
            "{label}: read {} bytes of {len}",
            stats.bytes_read
        );
        assert!(
            stats.bytes_hashed <= len.saturating_mul(4),
            "{label}: hashed {} bytes of {len}",
            stats.bytes_hashed
        );
    }
}

#[test]
fn rewrite_is_due_only_when_more_than_half_the_records_were_replaced() {
    let fact_a = Record::Fact(bare_fact(b"a", 1));
    let fact_b = Record::Fact(bare_fact(b"b", 2));
    let state_one = Record::ListeningState(state(b"a", 1));
    let state_two = Record::ListeningState(state(b"b", 2));
    let state_three = Record::ListeningState(state(b"c", 3));
    assert!(!rewrite_is_due_for_counts(4, 2));
    assert!(rewrite_is_due_for_counts(5, 3));
    assert!(!rewrite_is_due_for_counts(0, 0));
    assert!(rewrite_is_due_for_counts(1, 1));
    assert!(!rewrite_is_due(&[
        fact_a.clone(),
        fact_b.clone(),
        fact_a.clone()
    ]));
    assert!(rewrite_is_due(&[
        fact_a.clone(),
        fact_a.clone(),
        fact_a.clone()
    ]));
    assert!(!rewrite_is_due(&[state_one.clone(), state_two.clone()]));
    assert!(rewrite_is_due(&[
        state_one.clone(),
        state_two.clone(),
        state_three
    ]));
    assert!(!rewrite_is_due(&[fact_a, fact_b]));
}

#[test]
fn verify_read_back_refuses_a_valid_but_different_record() {
    let dir = ScratchDir::new("verify-different");
    let path = dir.path().join("data");
    let file = open_rw(&path);
    let one = Record::Fact(bare_fact(b"one", 1));
    let two = Record::Fact(bare_fact(b"two", 2));
    write_new_file(&file, std::slice::from_ref(&one)).expect("write one");
    let error = verify_read_back(&file, &[two]).expect_err("different record must fail");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(verify_read_back(&file, &[one]).is_ok());
}

#[test]
fn verify_read_back_refuses_a_short_file_against_a_longer_expectation() {
    let dir = ScratchDir::new("verify-short");
    let path = dir.path().join("data");
    let file = open_rw(&path);
    let one = Record::Fact(bare_fact(b"one", 1));
    let two = Record::Fact(bare_fact(b"two", 2));
    write_new_file(&file, std::slice::from_ref(&one)).expect("write one");
    let error = verify_read_back(&file, &[one, two]).expect_err("short file must fail");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}

#[test]
fn overlong_record_is_refused_before_it_is_written() {
    let dir = ScratchDir::new("too-long");
    let path = dir.path().join("data");
    let file = open_rw(&path);
    let long_path = vec![b'x'; super::encoding::MAX_RECORD_PAYLOAD_BYTES];
    let error = write_new_file(&file, &[Record::Fact(bare_fact(&long_path, 1))])
        .expect_err("overlong record must fail");
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}

#[test]
fn reader_refuses_a_payload_above_the_greatest_length_without_hashing_it() {
    let dir = ScratchDir::new("reader-too-long");
    let path = dir.path().join("data");
    let header = encode_header();
    let too_long = MAX_ENCODED_PAYLOAD_BYTES + 1;
    let mut bytes: Vec<u8> = header.to_vec();
    bytes.extend_from_slice(&MARK);
    bytes.extend_from_slice(&(too_long as u32).to_le_bytes());
    bytes.extend_from_slice(&vec![0_u8; too_long]);
    bytes.extend_from_slice(&[0_u8; 8]);
    let file = rewrite_bytes(&path, &bytes);
    let (records, stats) = read_all(&file);
    assert!(records.is_empty());
    assert_eq!(stats.bytes_hashed, 0);
}

#[test]
fn many_records_stream_with_bounded_memory_and_one_linear_read() {
    let dir = ScratchDir::new("many");
    let path = dir.path().join("many");
    let count: u64 = 1_000_000;
    let mut file = open_rw(&path);
    file.write_all(&encode_header()).expect("write header");
    let mut file_len = HEADER_LEN as u64;
    for index in 0..count {
        let label = format!("tracks/album-{:04}/song-{index:07}.flac", index % 100);
        let record = Record::Fact(bare_fact(label.as_bytes(), index));
        let frame = encode_frame(&record).expect("encode many");
        file_len += frame.len() as u64;
        file.write_all(&frame).expect("write frame");
    }
    file.sync_all().expect("sync many");
    let reopened = File::open(&path).expect("reopen many");
    let mut seen: u64 = 0;
    let mut last_len: usize = 0;
    let outcome = read_records(&reopened, |record| match record {
        Record::Fact(fact) => {
            last_len = fact.path.len();
            seen += 1;
        }
        Record::ListeningState(_) => panic!("unexpected state"),
    })
    .expect("read many");
    let ReadOutcome::Records(stats) = outcome else {
        panic!("expected records");
    };
    assert_eq!(stats.records, count);
    assert_eq!(seen, count);
    assert_eq!(last_len, "tracks/album-0099/song-0999999.flac".len());
    assert_eq!(file_len, stats.bytes_read);
    assert_eq!(file_len, fs::metadata(&path).expect("stat many").len());
}

#[cfg(unix)]
#[test]
fn writing_and_reading_work_through_a_descriptor_whose_name_is_gone() {
    let dir = ScratchDir::new("unlinked");
    let path = dir.path().join("gone");
    let file = open_rw(&path);
    fs::remove_file(&path).expect("unlink scratch file");
    let fact = Record::Fact(full_fact(b"unlinked/\xFF.flac", 1));
    let state = Record::ListeningState(state(b"unlinked-state", 2));
    write_new_file(&file, std::slice::from_ref(&fact)).expect("write through unlinked descriptor");
    append_records(&file, std::slice::from_ref(&state))
        .expect("append through unlinked descriptor");
    let (records, stats) = read_all(&file);
    assert_eq!(records, vec![fact, state]);
    assert_eq!(stats.records, 2);
    write_new_file(&file, &[]).expect("rewrite empty through unlinked descriptor");
    let (empty, rewrite_stats) = read_all(&file);
    assert!(empty.is_empty());
    assert_eq!(rewrite_stats.records, 0);
}

#[cfg(unix)]
#[test]
fn non_utf8_filesystem_path_stays_byte_exact() {
    use std::os::unix::ffi::OsStringExt;
    let raw = vec![b'd', b'i', b'r', 0xFF, b'f', 0xFE];
    let os_name = OsString::from_vec(raw.clone());
    let path_bytes = std::path::PathBuf::from(&os_name)
        .into_os_string()
        .into_vec();
    assert_eq!(path_bytes, raw);
    let dir = ScratchDir::new("non-utf8");
    let path = dir.path().join("data");
    let file = open_rw(&path);
    let record = Record::Fact(bare_fact(&path_bytes, 1));
    write_new_file(&file, std::slice::from_ref(&record)).expect("write non-utf8");
    let (records, _) = read_all(&file);
    assert_eq!(records, vec![record]);
}

/// A file held in memory that counts the positioned reads asked of it.
struct CountedReads {
    bytes: Vec<u8>,
    reads: std::cell::Cell<usize>,
}

impl super::RecordFile for CountedReads {
    fn len(&self) -> std::io::Result<u64> {
        return Ok(self.bytes.len() as u64);
    }

    fn read_exact_at(
        &self,
        buffer: &mut [u8],
        offset: u64,
    ) -> std::io::Result<()> {
        self.reads.set(self.reads.get() + 1);
        let start = offset as usize;
        buffer.copy_from_slice(&self.bytes[start..start + buffer.len()]);
        return Ok(());
    }

    fn write_all_at(
        &self,
        _bytes: &[u8],
        _offset: u64,
    ) -> std::io::Result<()> {
        return Err(std::io::ErrorKind::Unsupported.into());
    }

    fn set_len(
        &self,
        _length: u64,
    ) -> std::io::Result<()> {
        return Err(std::io::ErrorKind::Unsupported.into());
    }

    fn sync_all(&self) -> std::io::Result<()> {
        return Err(std::io::ErrorKind::Unsupported.into());
    }
}

/// On Android each positioned read opens a descriptor through the provider,
/// so a file of many megabytes is read in few large pieces.
#[test]
fn a_file_of_many_megabytes_is_read_with_at_most_one_read_a_megabyte() {
    const FILE_BYTES: usize = 8 * 1024 * 1024;
    let mut bytes: Vec<u8> = encode_header().to_vec();
    bytes.resize(FILE_BYTES, 0);
    let file = CountedReads {
        bytes,
        reads: std::cell::Cell::new(0),
    };
    read_records(&file, |_| {}).expect("read");
    let most: usize = FILE_BYTES / (1024 * 1024) + 1;
    assert!(
        file.reads.get() <= most,
        "{} reads of {FILE_BYTES} bytes",
        file.reads.get()
    );
}
