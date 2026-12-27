// Temporary hand-run probe for WebM and Matroska read costs.
// Run with PROBE_OP, PROBE_PATH, PROBE_FOLDER and PROBE_NEXT set.

use crate::decode::Source;
use std::path::PathBuf;
use std::time::{
    Duration,
    Instant,
};

fn rchar() -> u64 {
    let text = std::fs::read_to_string("/proc/self/io").expect("io stats");
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("rchar: ") {
            return rest.trim().parse().expect("rchar number");
        }
    }
    return 0;
}

fn status_kb(key: &str) -> u64 {
    let text = std::fs::read_to_string("/proc/self/status").expect("status");
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            let number = rest.trim().trim_end_matches(" kB").trim();
            return number.parse().expect("status number");
        }
    }
    return 0;
}

fn report(
    label: &str,
    before: u64,
) {
    let after = rchar();
    eprintln!(
        "PROBE {label} rchar_before={before} rchar_after={after} read={} hwm_kb={} rss_kb={}",
        after.saturating_sub(before),
        status_kb("VmHWM:"),
        status_kb("VmRSS:")
    );
}

fn path() -> PathBuf {
    return PathBuf::from(std::env::var("PROBE_PATH").expect("PROBE_PATH"));
}

fn decode_seconds(
    source: &mut Box<dyn Source>,
    seconds: f64,
) {
    let spec = source.spec();
    let channels = usize::from(spec.channels.max(1));
    let target = (seconds * f64::from(spec.rate)) as u64;
    let mut frames: u64 = 0;
    while frames < target {
        match source.next_chunk() {
            Ok(chunk) if chunk.is_empty() => break,
            Ok(chunk) => frames += (chunk.len() / channels) as u64,
            Err(error) => {
                eprintln!("PROBE decode_error={error}");
                break;
            }
        }
    }
}

#[test]
#[ignore = "a measurement, run by hand"]
fn webm_io_probe() {
    let operation = std::env::var("PROBE_OP").expect("PROBE_OP");
    match operation.as_str() {
        "scan" => {
            let folder = PathBuf::from(std::env::var("PROBE_FOLDER").expect("PROBE_FOLDER"));
            let before = rchar();
            let got = crate::playback::expand_paths(vec![folder]);
            report(&format!("scan count={}", got.len()), before);
        }
        "header" => {
            let p = path();
            let before = rchar();
            let header = crate::duration_probe::probe_audio_header(&p);
            report(&format!("header {header:?}"), before);
        }
        "tracks" => {
            let p = path();
            let before = rchar();
            let file = std::fs::File::open(&p).expect("open");
            let stream =
                symphonia::core::io::MediaSourceStream::new(Box::new(file), Default::default());
            let format = symphonia::default::get_probe()
                .probe(
                    &symphonia::core::formats::probe::Hint::new(),
                    stream,
                    Default::default(),
                    Default::default(),
                )
                .expect("probe");
            let mut info = String::new();
            for track in format.tracks() {
                info.push_str(&format!(
                    "[id={} type={:?} params={:?} frames={:?} flags={:?}]",
                    track.id,
                    track.track_type(),
                    track
                        .codec_params
                        .as_ref()
                        .map(|params| match params {
                            symphonia::core::codecs::CodecParameters::Audio(audio) =>
                                format!("audio {:?} ch={:?}", audio.codec, audio.channels),
                            symphonia::core::codecs::CodecParameters::Video(video) =>
                                format!("video {:?}", video.codec),
                            symphonia::core::codecs::CodecParameters::Subtitle(sub) =>
                                format!("subtitle {:?}", sub.codec),
                            _ => "other".to_string(),
                        })
                        .unwrap_or_else(|| "none".to_string()),
                    track.num_frames,
                    track.flags
                ));
            }
            report(&format!("tracks {info}"), before);
        }
        "play_plain" => {
            let p = path();
            let before = rchar();
            let mut source = crate::decode::open(&p).expect("open");
            decode_seconds(&mut source, 10.0);
            report("play_plain", before);
        }
        "seek_plain" => {
            let p = path();
            let before = rchar();
            let mut source = crate::decode::open(&p).expect("open");
            let duration = source.spec().duration_secs;
            decode_seconds(&mut source, 1.0);
            let middle = if duration.is_finite() && duration > 2.0 {
                duration / 2.0
            } else {
                1.0
            };
            source.seek(middle).expect("seek");
            decode_seconds(&mut source, 1.0);
            report(&format!("seek_plain middle={middle}"), before);
        }
        "measure_current" => {
            let p = path();
            let before = rchar();
            let answer = crate::truepeak::resolve_current(&p);
            report(&format!("measure_current {answer:?}"), before);
        }
        "measure_full" => {
            let p = path();
            let before = rchar();
            let answer = crate::truepeak::resolve_full(&p);
            report(&format!("measure_full {answer:?}"), before);
        }
        "play_held" => {
            let p = path();
            let before = rchar();
            let mut player = crate::read_ahead::ReadAhead::default();
            let held = player.play_checked(&p, None).expect("held");
            let mut source = crate::decode::open_heard(&p, held.clone()).expect("open held");
            decode_seconds(&mut source, 10.0);
            report(
                &format!(
                    "play_held immediate whole={} held={}",
                    held.is_whole(),
                    held.held_bytes()
                ),
                before,
            );
            let start = Instant::now();
            let mut last_bytes = held.held_bytes();
            let mut stable = Instant::now();
            while start.elapsed() < Duration::from_secs(120) {
                if held.is_whole() {
                    break;
                }
                let now_bytes = held.held_bytes();
                if now_bytes != last_bytes {
                    last_bytes = now_bytes;
                    stable = Instant::now();
                } else if stable.elapsed() > Duration::from_secs(2) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            report(
                &format!(
                    "play_held settled whole={} held={}",
                    held.is_whole(),
                    held.held_bytes()
                ),
                before,
            );
            let next = std::env::var("PROBE_NEXT").ok().map(PathBuf::from);
            if let Some(next) = next {
                let before_next = rchar();
                player.fetch_next(&next);
                let start = Instant::now();
                let mut last_next = 0_usize;
                let mut stable_next = Instant::now();
                loop {
                    let Some(next_file) = player.held_file_of(&next) else {
                        break;
                    };
                    let now_next = next_file.held_bytes();
                    if now_next != last_next {
                        last_next = now_next;
                        stable_next = Instant::now();
                    } else if stable_next.elapsed() > Duration::from_secs(1) {
                        break;
                    }
                    if next_file.is_whole() || start.elapsed() > Duration::from_secs(30) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                let next_file = player.held_file_of(&next);
                eprintln!(
                    "PROBE next whole={} held={}",
                    next_file
                        .as_ref()
                        .is_some_and(|file| return file.is_whole()),
                    next_file
                        .as_ref()
                        .map_or(0, |file| return file.held_bytes())
                );
                report("next_after_play_held", before_next);
            }
        }
        "play_held_plain" => {
            let p = path();
            let before = rchar();
            let mut player = crate::read_ahead::ReadAhead::default();
            let held = player.play_checked(&p, None).expect("held");
            std::thread::sleep(Duration::from_millis(500));
            report(
                &format!(
                    "play_held_idle whole={} held={}",
                    held.is_whole(),
                    held.held_bytes()
                ),
                before,
            );
        }
        "seek_held" => {
            let p = path();
            let before = rchar();
            let mut player = crate::read_ahead::ReadAhead::default();
            let held = player.play_checked(&p, None).expect("held");
            let mut source = crate::decode::open_heard(&p, held.clone()).expect("open held");
            let duration = source.spec().duration_secs;
            let middle = if duration.is_finite() && duration > 2.0 {
                duration / 2.0
            } else {
                1.0
            };
            source.seek(middle).expect("seek");
            decode_seconds(&mut source, 1.0);
            report(
                &format!(
                    "seek_held middle={middle} whole={} held={}",
                    held.is_whole(),
                    held.held_bytes()
                ),
                before,
            );
        }
        _ => panic!("unknown operation {operation}"),
    }
}
