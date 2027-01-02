//! Tests of the reader:
//! waiting without spending a processor,
//! starting now,
//! and the end.

/// The test helpers shared by the sidecars.
use crate::test_support::{
    pieces_of,
    test_folder,
};
/// The public calls under test.
use crate::{
    KeptEnd,
    OutputStream,
    create_kept_output,
    latest_position,
    read_kept_output,
};
/// The time span of a wait and how long it took.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  How long this thread has run on a processor,
///  from the Linux scheduler's own record.
/// Why:
///  A wait that spins on the processor shows up here while the wall clock cannot tell it apart from sleeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const processorTime = () => parseFloat(fs.readFileSync('/proc/thread-self/schedstat', 'utf8'));
/// ```
fn processor_time_of_this_thread() -> Duration {
    let text: String = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    let nanoseconds: u64 = text
        .split_whitespace()
        .next()
        .and_then(|word| return word.parse().ok())
        .unwrap_or(0);
    return Duration::from_nanos(nanoseconds);
}

/// What:
///  A reader waits for a piece the writer appends later and spends almost no processor while waiting.
/// Why:
///  Waiting must not be a busy loop,
///  and the reader returns as soon as the piece comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waiting = spawn(() => readKeptOutput(folder, 0, 2000)); sleep(30); writer.append('stdout', 'later');
/// assert waiting.pieces == ['later']; assert waiting.cpu < 100ms;
/// ```
#[test]
fn reader_waits_for_bytes_by_sleeping_not_spinning() -> std::io::Result<()> {
    let folder = test_folder("wait")?;
    let mut writer = create_kept_output(&folder, 4096)?;
    let reading_folder = folder.clone();
    let waiting = std::thread::spawn(move || {
        let started = Instant::now();
        let cpu_before = processor_time_of_this_thread();
        let reading = read_kept_output(&reading_folder, 0, Duration::from_secs(2))?;
        let cpu_used = processor_time_of_this_thread().saturating_sub(cpu_before);
        let elapsed = started.elapsed();
        return Ok::<_, std::io::Error>((reading, cpu_used, elapsed));
    });
    std::thread::sleep(Duration::from_millis(30));
    writer.append(OutputStream::StandardOutput, b"later")?;
    let (reading, cpu_used, elapsed) = waiting.join().expect("the waiting thread ran")?;
    assert_eq!(
        pieces_of(&reading),
        vec![(OutputStream::StandardOutput, b"later".to_vec())]
    );
    assert!(elapsed >= Duration::from_millis(20));
    assert!(elapsed < Duration::from_secs(1), "{elapsed:?}");
    assert!(cpu_used < Duration::from_millis(100), "{cpu_used:?}");
    writer.finish(0)?;
    let end = read_kept_output(&folder, reading.next, Duration::ZERO)?;
    assert_eq!(end.end, Some(KeptEnd::Finished(0)));
    return Ok(());
}

/// What:
///  A reader that starts at the position given before the next piece gets only that piece,
///  and a reader after the end gets everything and the status.
/// Why:
///  Starting now skips past what was already written,
///  and the end is fixed once written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writer.append('stdout', 'old'); const now = latestPosition(folder); writer.append('stderr', 'new');
/// assert read(folder, now).pieces == [['stderr', 'new']];
/// ```
#[test]
fn start_from_now_and_read_everything_after_the_end() -> std::io::Result<()> {
    let folder = test_folder("now")?;
    let mut writer = create_kept_output(&folder, 4096)?;
    writer.append(OutputStream::StandardOutput, b"old")?;
    let now = latest_position(&folder)?;
    assert_eq!(now, 3);
    writer.append(OutputStream::StandardError, b"new")?;
    let from_now = read_kept_output(&folder, now, Duration::ZERO)?;
    assert_eq!(
        pieces_of(&from_now),
        vec![(OutputStream::StandardError, b"new".to_vec())]
    );
    assert_eq!(from_now.next, 6);
    assert_eq!(from_now.end, None);
    writer.finish(11)?;
    let all = read_kept_output(&folder, 0, Duration::ZERO)?;
    assert_eq!(
        pieces_of(&all),
        vec![
            (OutputStream::StandardOutput, b"old".to_vec()),
            (OutputStream::StandardError, b"new".to_vec()),
        ]
    );
    assert_eq!(all.next, 6);
    assert_eq!(all.end, Some(KeptEnd::Finished(11)));
    return Ok(());
}
