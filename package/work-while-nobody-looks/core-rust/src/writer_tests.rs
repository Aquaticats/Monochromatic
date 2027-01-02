//! Tests of the writer:
//! streams and order,
//! the bound and skipped middle,
//! close followers,
//! private files and thirty large bounds,
//! a full disk,
//! a killed writer and removal.

/// The frame header the killed-writer test plants after the last whole piece.
use crate::format::{
    ALL_FILES,
    DATA_FILES,
    FRAME_HEADER,
    KIND_OUTPUT,
    STATE_FILE,
    frame_header,
};
/// The public calls under test.
use crate::{
    KeptEnd,
    KeptItem,
    OutputStream,
    create_kept_output,
    latest_position,
    read_kept_output,
    remove_kept_output,
};

/// The test helpers shared by the sidecars.
use crate::test_support::{
    data_file_bytes,
    has_skipped,
    pieces_of,
    test_folder,
};
/// The writing method of an open file.
use std::io::Write;
/// The time span passed to non-waiting readings.
use std::time::Duration;

/// What:
///  Appends standard output,
///  standard error and raw non-UTF-8 bytes,
///  then ends the run and reads everything before and after the end.
/// Why:
///  A reader gets every piece in order with its stream,
///  and the end with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writer.append('stdout', b'out'); writer.append('stderr', [0xff]); writer.finish(3);
/// assert.deepEqual(read(folder, 0).items, expected);
/// ```
#[test]
fn pieces_keep_stream_order_raw_bytes_and_end_status() -> std::io::Result<()> {
    let folder = test_folder("pieces")?;
    let mut writer = create_kept_output(&folder, 4096)?;
    writer.append(OutputStream::StandardOutput, b"out\n")?;
    writer.append(OutputStream::StandardError, &[0xff, 0x00, 0xfe])?;
    writer.append(OutputStream::StandardOutput, b"end")?;
    let before = read_kept_output(&folder, 0, Duration::ZERO)?;
    assert_eq!(
        pieces_of(&before),
        vec![
            (OutputStream::StandardOutput, b"out\n".to_vec()),
            (OutputStream::StandardError, vec![0xff, 0x00, 0xfe]),
            (OutputStream::StandardOutput, b"end".to_vec()),
        ]
    );
    assert_eq!(before.next, 10);
    assert_eq!(before.end, None);
    writer.finish(3)?;
    let after = read_kept_output(&folder, before.next, Duration::ZERO)?;
    assert!(after.items.is_empty());
    assert_eq!(after.next, 10);
    assert_eq!(after.end, Some(KeptEnd::Finished(3)));
    let all = read_kept_output(&folder, 0, Duration::ZERO)?;
    assert_eq!(all.next, 10);
    assert_eq!(all.end, Some(KeptEnd::Finished(3)));
    assert_eq!(pieces_of(&all).len(), 3);
    return Ok(());
}

/// What:
///  Writes more than the bound and reads from the first byte.
/// Why:
///  The beginning and latest part stay,
///  the middle is reported as skipped at its place,
///  and the data files together stay within the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let i = 0; i < 20; i++) writer.append('stdout', piece(i));
/// assert diskBytes <= 300; const reading = read(folder, 0); // head, skipped, tail
/// ```
#[test]
fn bound_keeps_beginning_and_latest_and_reports_skipped() -> std::io::Result<()> {
    let folder = test_folder("bound")?;
    let bound = 300;
    let mut writer = create_kept_output(&folder, bound)?;
    for index in 0..20u8 {
        let piece = [b'a' + index; 20];
        let stream = if index % 2 == 0 {
            OutputStream::StandardOutput
        } else {
            OutputStream::StandardError
        };
        writer.append(stream, &piece)?;
    }
    assert!(data_file_bytes(&folder)? <= bound);
    writer.finish(5)?;
    let reading = read_kept_output(&folder, 0, Duration::ZERO)?;
    assert_eq!(reading.next, 400);
    assert_eq!(reading.end, Some(KeptEnd::Finished(5)));
    assert!(has_skipped(&reading, 280));
    let pieces = pieces_of(&reading);
    assert_eq!(pieces.len(), 6);
    assert_eq!(pieces[0].1, vec![b'a'; 20]);
    assert_eq!(pieces[1].1, vec![b'b'; 20]);
    assert_eq!(pieces[2].1, vec![b'q'; 20]);
    assert_eq!(pieces[5].1, vec![b't'; 20]);
    assert_eq!(pieces[3].0, OutputStream::StandardError);
    return Ok(());
}

/// What:
///  Writes less than the bound and reads everything from the first byte.
/// Why:
///  Within the bound a reader gets every piece and no skipped notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(piecesOf(read(folder, 0)).length, 20);
/// ```
#[test]
fn within_the_bound_a_reader_gets_everything() -> std::io::Result<()> {
    let folder = test_folder("within")?;
    let mut writer = create_kept_output(&folder, 4096)?;
    for index in 0..20u8 {
        writer.append(OutputStream::StandardOutput, &[b'a' + index; 20])?;
    }
    writer.finish(0)?;
    let reading = read_kept_output(&folder, 0, Duration::ZERO)?;
    assert!(
        !reading
            .items
            .iter()
            .any(|item| return matches!(item, KeptItem::Skipped { .. }))
    );
    assert_eq!(pieces_of(&reading).len(), 20);
    assert_eq!(reading.next, 400);
    assert_eq!(reading.end, Some(KeptEnd::Finished(0)));
    return Ok(());
}

/// What:
///  A reader that follows every piece across rotations loses nothing,
///  and a reader asked for the current position gets only what comes after it.
/// Why:
///  A close reader sees no skipped middle,
///  and starting now skips past bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let i = 0; i < 40; i++) { writer.append('stdout', piece(i)); const r = read(folder, next); assert no skipped; next = r.next; }
/// ```
#[test]
fn close_follower_loses_nothing_and_now_reads_only_new_bytes() -> std::io::Result<()> {
    let folder = test_folder("follower")?;
    let mut writer = create_kept_output(&folder, 600)?;
    let mut next: u64 = 0;
    let mut received: Vec<u8> = Vec::new();
    for index in 0..40u8 {
        let piece = vec![b'A' + index % 26; 50];
        writer.append(OutputStream::StandardOutput, &piece)?;
        let reading = read_kept_output(&folder, next, Duration::ZERO)?;
        assert!(!has_skipped(&reading, 1));
        assert!(
            !reading
                .items
                .iter()
                .any(|item| return matches!(item, KeptItem::Skipped { .. }))
        );
        for (_, bytes) in pieces_of(&reading) {
            received.extend_from_slice(&bytes);
        }
        next = reading.next;
    }
    assert_eq!(received.len(), 40 * 50);
    let now = latest_position(&folder)?;
    writer.append(OutputStream::StandardError, b"fresh")?;
    let latest = read_kept_output(&folder, now, Duration::ZERO)?;
    assert_eq!(
        pieces_of(&latest),
        vec![(OutputStream::StandardError, b"fresh".to_vec())]
    );
    writer.finish(0)?;
    let end = read_kept_output(&folder, latest.next, Duration::ZERO)?;
    assert_eq!(end.end, Some(KeptEnd::Finished(0)));
    return Ok(());
}

/// What:
///  A slow reader that never catches up does not hold the writer or another reader.
/// Why:
///  The writer finishes beyond the bound while one reader stays at the start
///  and another reads the latest part at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (many pieces) writer.append(...); writer.finish(1); // no reader holds it
/// const late = read(folder, 0); const fresh = read(folder, latestPosition);
/// ```
#[test]
fn slow_and_dead_readers_do_not_hold_the_writer_or_another_reader() -> std::io::Result<()> {
    let folder = test_folder("slow")?;
    let mut writer = create_kept_output(&folder, 600)?;
    for index in 0..30u8 {
        writer.append(OutputStream::StandardOutput, &[b'a' + index % 26; 60])?;
    }
    writer.finish(1)?;
    let latest = latest_position(&folder)?;
    let fresh = read_kept_output(&folder, latest.saturating_sub(120), Duration::ZERO)?;
    assert_eq!(pieces_of(&fresh).len(), 2);
    let slow = read_kept_output(&folder, 0, Duration::ZERO)?;
    assert!(has_skipped(&slow, 1440));
    assert_eq!(slow.end, Some(KeptEnd::Finished(1)));
    return Ok(());
}

/// What:
///  Fails a frame write as a full disk does and checks the writer is told once,
///  the run goes on,
///  and every reader meets the notice at its place.
/// Why:
///  A full disk must not stop the run and must not hide where pieces went missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// failWrites(1); assert.throws(() => writer.append('lost'), 'ENOSPC'); writer.append('after'); failWrites(1); writer.append('lost2');
/// assert items == [piece, diskFull, piece, diskFull, piece];
/// ```
#[test]
fn full_disk_is_told_once_and_marked_at_its_place_for_readers() -> std::io::Result<()> {
    let folder = test_folder("fulldisk")?;
    let mut writer = create_kept_output(&folder, 4096)?;
    writer.append(OutputStream::StandardOutput, b"before")?;
    writer.inner.fail_writes_with_storage_full(1);
    let error = writer
        .append(OutputStream::StandardOutput, b"lost")
        .expect_err("the first full disk is told");
    assert_eq!(error.kind(), std::io::ErrorKind::StorageFull);
    writer.append(OutputStream::StandardOutput, b"after")?;
    writer.inner.fail_writes_with_storage_full(1);
    writer.append(OutputStream::StandardOutput, b"lost2")?;
    writer.append(OutputStream::StandardOutput, b"last")?;
    writer.finish(0)?;
    let reading = read_kept_output(&folder, 0, Duration::ZERO)?;
    assert_eq!(
        reading.items,
        vec![
            KeptItem::Piece {
                stream: OutputStream::StandardOutput,
                bytes: b"before".to_vec(),
            },
            KeptItem::DiskFull,
            KeptItem::Piece {
                stream: OutputStream::StandardOutput,
                bytes: b"after".to_vec(),
            },
            KeptItem::DiskFull,
            KeptItem::Piece {
                stream: OutputStream::StandardOutput,
                bytes: b"last".to_vec(),
            },
        ]
    );
    assert_eq!(reading.next, 15);
    assert_eq!(reading.end, Some(KeptEnd::Finished(0)));
    return Ok(());
}

/// What:
///  Creates thirty runs each with a one-gigabyte bound and writes a little to each.
/// Why:
///  The bound lives on disk,
///  so thirty gigabyte bounds need no gigabyte of memory
///  and the files are private to the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writers = Array.from({ length: 30 }, () => createKeptOutput(folder, 1 << 30));
/// // each writes 2 pieces; disk stays tiny; mode of every file is 0600 on Unix
/// ```
#[test]
fn thirty_large_bounds_use_private_files_not_memory() -> std::io::Result<()> {
    let folder = test_folder("thirty")?;
    let mut writers = Vec::new();
    for index in 0..30u8 {
        let run_folder = folder.join(format!("run-{index}"));
        let mut writer = create_kept_output(&run_folder, 1 << 30)?;
        writer.append(OutputStream::StandardOutput, &[b'x'; 64])?;
        writer.append(OutputStream::StandardError, &[b'y'; 64])?;
        writers.push((run_folder, writer));
    }
    assert!(std::mem::size_of_val(&writers[0].1) < 1024);
    for (run_folder, _) in &writers {
        let used = data_file_bytes(run_folder)?;
        assert_eq!(used, 2 * (FRAME_HEADER as u64 + 64));
        for name in ALL_FILES {
            let path = run_folder.join(name);
            assert!(path.is_file(), "{path:?}");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = std::fs::metadata(&path)?.permissions().mode() & 0o777;
                assert_eq!(mode, 0o600, "{path:?}");
            }
        }
    }
    let (run_folder, mut last) = writers.pop().expect("thirty writers");
    last.finish(9)?;
    let reading = read_kept_output(&run_folder, 0, Duration::ZERO)?;
    assert_eq!(pieces_of(&reading).len(), 2);
    assert_eq!(reading.end, Some(KeptEnd::Finished(9)));
    return Ok(());
}

/// What:
///  Plants a torn trailing frame after one whole piece and drops the writer without finishing.
/// Why:
///  A killed writer's reader gets the last whole piece and hears the end is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writer.append('stdout', 'whole'); appendTornFrame('begin'); drop(writer);
/// assert read(folder, 0).end == 'missing' && pieces == ['whole'];
/// ```
#[test]
fn killed_writer_stops_at_the_last_whole_piece_and_reports_missing_end() -> std::io::Result<()> {
    let folder = test_folder("killed")?;
    let mut writer = create_kept_output(&folder, 4096)?;
    writer.append(OutputStream::StandardOutput, b"whole")?;
    let mut begin = std::fs::OpenOptions::new()
        .append(true)
        .open(folder.join(DATA_FILES[0]))?;
    begin.write_all(&frame_header(KIND_OUTPUT, 5, 10))?;
    begin.write_all(b"torn")?;
    drop(writer);
    let reading = read_kept_output(&folder, 0, Duration::ZERO)?;
    assert_eq!(
        pieces_of(&reading),
        vec![(OutputStream::StandardOutput, b"whole".to_vec())]
    );
    assert_eq!(reading.next, 5);
    assert_eq!(reading.end, Some(KeptEnd::Missing));
    return Ok(());
}

/// What:
///  Removes the kept output files and leaves the folder and another file in it.
/// Why:
///  Removal is the caller's call and only removes what this library wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeKeptOutput(folder); assert !exists(begin) && !exists(state); assert exists(extra) && exists(folder);
/// ```
#[test]
fn remove_kept_output_removes_only_its_files() -> std::io::Result<()> {
    let folder = test_folder("remove")?;
    let mut writer = create_kept_output(&folder, 4096)?;
    writer.append(OutputStream::StandardOutput, b"bytes")?;
    writer.finish(0)?;
    drop(writer);
    let extra = folder.join("caller-file");
    std::fs::write(&extra, b"keep")?;
    remove_kept_output(&folder)?;
    for name in ALL_FILES {
        assert!(!folder.join(name).exists(), "{name}");
    }
    assert!(extra.is_file());
    assert!(folder.is_dir());
    assert!(folder.join(STATE_FILE).exists() == false);
    remove_kept_output(&folder)?;
    return Ok(());
}
