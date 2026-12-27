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

fn hash_frames(
    source: &mut Box<dyn Source>,
    skip_frames: u64,
    take_frames: u64,
) -> u64 {
    let channels = usize::from(source.spec().channels.max(1));
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut skipped: u64 = 0;
    let mut taken: u64 = 0;
    'chunks: while taken < take_frames {
        let chunk = match source.next_chunk() {
            Ok(chunk) if chunk.is_empty() => break,
            Ok(chunk) => chunk,
            Err(error) => panic!("decode after seek failed: {error}"),
        };
        let frames = (chunk.len() / channels) as u64;
        let mut first_frame = 0_usize;
        if skipped < skip_frames {
            let drop_frames = (skip_frames - skipped).min(frames);
            skipped += drop_frames;
            first_frame = drop_frames as usize;
        }
        if first_frame >= frames as usize {
            continue 'chunks;
        }
        let use_frames = (take_frames - taken).min(frames - first_frame as u64) as usize;
        for sample in &chunk[first_frame * channels..(first_frame + use_frames) * channels] {
            hash ^= u64::from(sample.to_bits());
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        taken += use_frames as u64;
    }
    return hash;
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
        "seek_check" => {
            let p = path();
            let mut first = crate::decode::open(&p).expect("open");
            let duration = first.spec().duration_secs;
            let middle = if duration.is_finite() && duration > 2.0 {
                duration / 2.0
            } else {
                1.0
            };
            let rate = f64::from(first.spec().rate);
            let channels = usize::from(first.spec().channels.max(1));
            let target_frame = (middle * rate) as u64;
            let take = rate as u64;
            let before = rchar();
            first.seek(middle).expect("seek first");
            let hash_a = hash_frames(&mut first, 0, take);
            let mut second = crate::decode::open(&p).expect("open second");
            let (skip_b, label) = match std::env::var("PROBE_REPEAT_SECS") {
                Ok(text) => {
                    let repeat: f64 = text.parse().expect("repeat secs");
                    let within = middle % repeat;
                    (within, format!("repeat within={within}"))
                }
                Err(_) => (middle, "from start".to_owned()),
            };
            let hash_b = hash_frames(&mut second, (skip_b * rate) as u64, take);
            report(
                &format!(
                    "seek_check middle={middle} frames_target={target_frame} channels={channels} {label} landed={} hash_a={hash_a:016x} hash_b={hash_b:016x}",
                    hash_a == hash_b
                ),
                before,
            );
        }
        "seek_tone" => {
            let p = path();
            let before = rchar();
            let mut source = crate::decode::open(&p).expect("open");
            let duration = source.spec().duration_secs;
            let rate = f64::from(source.spec().rate);
            let channels = usize::from(source.spec().channels.max(1));
            let secs: f64 = std::env::var("PROBE_SEEK_SECS")
                .expect("PROBE_SEEK_SECS")
                .parse()
                .expect("seconds");
            source.seek(secs).expect("seek");
            let target_frames = (0.5 * rate) as u64;
            let mut frames = 0_u64;
            let mut crossings = 0_u64;
            let mut previous: Option<f32> = None;
            while frames < target_frames {
                let chunk = match source.next_chunk() {
                    Ok(chunk) if chunk.is_empty() => break,
                    Ok(chunk) => chunk,
                    Err(error) => panic!("decode after seek failed: {error}"),
                };
                for frame in chunk.chunks_exact(channels) {
                    let sample = frame[0];
                    if let Some(last) = previous
                        && (last <= 0.0) != (sample <= 0.0)
                    {
                        crossings += 1;
                    }
                    previous = Some(sample);
                    frames += 1;
                }
            }
            let hz = if frames > 0 {
                crossings as f64 * rate / frames as f64 / 2.0
            } else {
                0.0
            };
            report(
                &format!("seek_tone secs={secs} duration={duration} frames={frames} hz={hz:.1}"),
                before,
            );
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
            report(
                &format!("seek_plain middle={middle} duration={duration}"),
                before,
            );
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
                    "play_held immediate whole={} held={} room={} full_room={}",
                    held.is_whole(),
                    held.held_bytes(),
                    held.room_bytes(),
                    held.full_room_bytes()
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
                    "play_held settled whole={} held={} room={} full_room={}",
                    held.is_whole(),
                    held.held_bytes(),
                    held.room_bytes(),
                    held.full_room_bytes()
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
                    "PROBE next whole={} held={} room={} full_room={}",
                    next_file
                        .as_ref()
                        .is_some_and(|file| return file.is_whole()),
                    next_file
                        .as_ref()
                        .map_or(0, |file| return file.held_bytes()),
                    next_file
                        .as_ref()
                        .map_or(0, |file| return file.room_bytes()),
                    next_file
                        .as_ref()
                        .map_or(0, |file| return file.full_room_bytes())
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
