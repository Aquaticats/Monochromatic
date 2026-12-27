//! Temporary measurement probe for the long-line growth investigation.
//! What:
//!  Prints thread processor time,
//! process processor time and wall time per byte
//!  over a row of input sizes for both scanner test shapes.
//! Why:
//!  This tells a cache-size step apart from a scan that grows too fast,
//!  and shows whether the scanner's work runs on other threads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // LongLineGrowthProbe.unit.test.ts
//! ```

#![cfg(unix)]

/// Import the scanner public types.
use forbidden_strings::{
    CacheAccess,
    CandidateScan,
    Scanner,
};
/// Import rustix clocks.
use rustix::time::{
    ClockId,
    Timespec,
    clock_gettime,
};
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import time types.
use std::time::{
    Duration,
    Instant,
};

/// One made-up literal rule.
const MADE_UP_LITERAL: &str = "mq7v-TimeGrowthMadeUp-9k2p";
/// One made-up regex rule.
const MADE_UP_REGEX_RULE: &str = "/qk7v-time-[0-9]{4}-madeup/";
/// The regex match text.
const MADE_UP_REGEX_TEXT: &str = "qk7v-time-1234-madeup";
/// Expected finding count.
const MADE_UP_RULE_COUNT: usize = 2;
/// Opaque identity.
const CANDIDATE_IDENTITY: usize = 0;
/// Logical candidate path.
const CANDIDATE_PATH: &str = "candidate.txt";
/// One short ordinary line.
const ORDINARY_LINE: &str = "an ordinary line of text with no made-up needle in it\n";
/// One ordinary piece.
const ORDINARY_PIECE: &str = "one-long-line-of-ordinary-text-";
/// Long-line piece counts,
/// doubling from roughly one MiB of text.
const LONG_LINE_SIZES: [usize; 7] = [
    32_768,
    65_536,
    131_072,
    262_144,
    524_288,
    1_048_576,
    2_097_152,
];
/// Short-line counts,
/// doubling from roughly one MiB of text.
const SHORT_LINE_SIZES: [usize; 7] = [
    16_384,
    32_768,
    65_536,
    131_072,
    262_144,
    524_288,
    1_048_576,
];
/// Counted scans per size after one warm-up scan.
const SCANS_PER_SIZE: usize = 11;

/// Build the scanner from made-up rules in a disposable folder.
fn scanner_with_made_up_rules(name: &str) -> Scanner {
    let folder: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "forbidden-strings-probe-{}-{name}",
        std::process::id()
    ));
    if folder.exists() {
        std::fs::remove_dir_all(&folder).expect("remove old fixture");
    }
    std::fs::create_dir_all(&folder).expect("create fixture folder");
    let rules_path: PathBuf = folder.join("made-up-rules.txt");
    let rules_text: String = format!("{}\n{}\n", MADE_UP_LITERAL, MADE_UP_REGEX_RULE);
    std::fs::write(&rules_path, &rules_text).expect("write rules");
    let scanner: Scanner =
        Scanner::load_writing_cache(rules_path.as_path(), false, true, CacheAccess::ReadOnly)
            .expect("load rules");
    return scanner;
}

/// Append both made-up matches to the end of the text.
fn append_made_up_tail(text: &mut String) {
    text.push(' ');
    text.push_str(MADE_UP_LITERAL);
    text.push(' ');
    text.push_str(MADE_UP_REGEX_TEXT);
    text.push('\n');
}

/// Build one long line of `pieces` ordinary pieces.
fn one_long_line(pieces: usize) -> String {
    let mut text: String = ORDINARY_PIECE.repeat(pieces);
    append_made_up_tail(&mut text);
    return text;
}

/// Build `lines` short ordinary lines.
fn many_short_lines(lines: usize) -> String {
    let mut text: String = String::new();
    for _line in 0..lines {
        text.push_str(ORDINARY_LINE);
    }
    append_made_up_tail(&mut text);
    return text;
}

/// Read one clock as a Duration.
fn read_clock(clock: ClockId) -> Duration {
    let now: Timespec = clock_gettime(clock);
    let nanoseconds: u32 = u32::try_from(now.tv_nsec).expect("nanoseconds fit u32");
    return Duration::new(now.tv_sec.unsigned_abs(), nanoseconds);
}

/// One measured scan's times.
struct ScanTimes {
    thread: Duration,
    process: Duration,
    wall: Duration,
}

/// Measure one scan of `text`.
fn time_scan(scanner: &Scanner, text: &str) -> ScanTimes {
    let thread_before = read_clock(ClockId::ThreadCPUTime);
    let process_before = read_clock(ClockId::ProcessCPUTime);
    let wall_before = Instant::now();
    let report: CandidateScan = scanner.scan(
        CANDIDATE_IDENTITY,
        Path::new(CANDIDATE_PATH),
        text.as_bytes(),
    );
    assert_eq!(report.findings.len(), MADE_UP_RULE_COUNT);
    std::hint::black_box(report);
    let wall = wall_before.elapsed();
    let process = read_clock(ClockId::ProcessCPUTime).saturating_sub(process_before);
    let thread = read_clock(ClockId::ThreadCPUTime).saturating_sub(thread_before);
    return ScanTimes {
        thread,
        process,
        wall,
    };
}

/// Print the row of per-byte times for one shape.
fn measure_shape(
    shape: &str,
    scanner: &Scanner,
    sizes: &[usize],
    make_input: fn(usize) -> String,
) {
    eprintln!("shape={shape}");
    eprintln!(
        "size_unit\tbytes\tthread_us\tthread_ns_per_byte\tprocess_us\twall_us\tprocess_over_thread"
    );
    let mut quickest_threads: Vec<Duration> = Vec::new();
    let mut bytes_row: Vec<usize> = Vec::new();
    for &size in sizes {
        let text: String = make_input(size);
        let bytes: usize = text.len();
        // Warm this input once before counting.
        time_scan(scanner, &text);
        let mut quickest_thread = Duration::MAX;
        let mut quickest_process = Duration::MAX;
        let mut quickest_wall = Duration::MAX;
        for _round in 0..SCANS_PER_SIZE {
            let times: ScanTimes = time_scan(scanner, &text);
            quickest_thread = quickest_thread.min(times.thread);
            quickest_process = quickest_process.min(times.process);
            quickest_wall = quickest_wall.min(times.wall);
        }
        let thread_ns_per_byte: f64 =
            quickest_thread.as_secs_f64() * 1e9 / bytes as f64;
        let process_over_thread: f64 =
            quickest_process.as_secs_f64() / quickest_thread.as_secs_f64();
        eprintln!(
            "{size}\t{bytes}\t{:.3}\t{:.4}\t{:.3}\t{:.3}\t{:.3}",
            quickest_thread.as_secs_f64() * 1e6,
            thread_ns_per_byte,
            quickest_process.as_secs_f64() * 1e6,
            quickest_wall.as_secs_f64() * 1e6,
            process_over_thread,
        );
        quickest_threads.push(quickest_thread);
        bytes_row.push(bytes);
    }
    eprintln!("growth_ratios_from_quickest_thread_time");
    for index in 1..sizes.len() {
        let ratio_time: f64 = quickest_threads[index].as_secs_f64()
            / quickest_threads[index - 1].as_secs_f64();
        let ratio_bytes: f64 = bytes_row[index] as f64 / bytes_row[index - 1] as f64;
        eprintln!(
            "{}->{}\tbytes_x={:.2}\ttime_x={:.2}\ttime_per_byte_x={:.2}",
            bytes_row[index - 1],
            bytes_row[index],
            ratio_bytes,
            ratio_time,
            ratio_time / ratio_bytes,
        );
    }
}

/// Print machine cache sizes and the two shape rows.
#[test]
#[ignore]
fn probe_long_line_growth() {
    let cache_root: &str = "/sys/devices/system/cpu/cpu0/cache";
    if let Ok(entries) = std::fs::read_dir(cache_root) {
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .collect();
        paths.sort();
        for path in paths {
            let level = std::fs::read_to_string(path.join("level")).unwrap_or_default();
            let kind = std::fs::read_to_string(path.join("type")).unwrap_or_default();
            let size = std::fs::read_to_string(path.join("size")).unwrap_or_default();
            eprintln!(
                "cache level={} type={} size={}",
                level.trim(),
                kind.trim(),
                size.trim()
            );
        }
    }
    let scanner: Scanner = scanner_with_made_up_rules("probe");
    measure_shape(
        "one very long line",
        &scanner,
        &LONG_LINE_SIZES,
        one_long_line,
    );
    measure_shape(
        "many short lines",
        &scanner,
        &SHORT_LINE_SIZES,
        many_short_lines,
    );
}
