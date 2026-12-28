//! Where a jump lands,
//! against reading from the start.
//! Numbers only.
#![allow(clippy::all, missing_docs)]
use std::io::BufRead;
use std::path::Path;
use symphonia::core::formats::{FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::units::Timestamp;

fn reader(path: &Path) -> Box<dyn FormatReader> {
    let file = std::fs::File::open(path).expect("opens");
    let stream = symphonia::core::io::MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = symphonia::core::formats::probe::Hint::new();
    if let Some(e) = path.extension().and_then(std::ffi::OsStr::to_str) { hint.with_extension(e); }
    symphonia::default::get_probe().probe(&hint, stream, Default::default(), Default::default()).expect("probes")
}
fn packets(format: &mut dyn FormatReader, id: u32) -> Vec<(i64, u64, u64, u64, usize)> {
    let mut all = Vec::new();
    while let Ok(Some(p)) = format.next_packet() {
        if p.track_id == id { all.push((p.pts.get(), p.dur.get(), p.trim_start.get(), p.trim_end.get(), p.data.len())); }
    }
    all
}
fn rest(source: &mut dyn music_player::decode::Source) -> Vec<f32> {
    let mut all = Vec::new();
    loop { let c = source.next_chunk().expect("decodes"); if c.is_empty() { return all; } all.extend_from_slice(&c); }
}
fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("a line"); let path = Path::new(&line);
        let mut one = reader(path);
        let track = one.first_track_known_codec(TrackType::Audio).expect("audio");
        let (id, tb, start, delay) = (track.id, track.time_base, track.start_ts.get(), track.delay);
        let whole = packets(one.as_mut(), id);
        println!("track time base {tb:?} start {start} delay {delay:?} packets {} first {:?} last {:?}", whole.len(), &whole[..3], &whole[whole.len() - 2..]);
        let mut source = music_player::decode::open(path).ok().expect("opens");
        let spec = source.spec(); let ch = usize::from(spec.channels);
        let all = rest(source.as_mut()); let frames = all.len() / ch;
        for part in [4_usize, 2] {
            let at = frames / part; let secs = at as f64 / f64::from(spec.rate);
            let asked = (secs * 1000.0) as i64 - 80;
            let mut two = reader(path);
            let landed = two.seek(SeekMode::Accurate, SeekTo::Timestamp { ts: Timestamp::new(asked), track_id: id });
            let after = packets(two.as_mut(), id);
            let same = whole.iter().position(|p| p == &after[0]);
            let suffix = same.is_some_and(|i| whole[i..] == after[..]);
            println!("  1/{part}: asked {asked} landed {:?} first packets {:?} same packet in whole {same:?} rest equal {suffix}", landed.map(|l| l.actual_ts.get()).ok(), &after[..2]);
            if let Some(i) = same { if !suffix { let k = whole[i..].iter().zip(&after).position(|(a, b)| a != b); println!("     first other packet {k:?} of {} against {}", whole.len() - i, after.len()); } }
            let mut again = music_player::decode::open(path).ok().expect("opens"); again.seek(secs).ok().expect("jumps");
            let tail = rest(again.as_mut()); let tf = tail.len() / ch;
            // Where in the whole song half a second of the tail, a second in, stands.
            let probe = &tail[48_000 * ch..72_000 * ch]; let mut best = (f64::MAX, 0_i64);
            for shift in -3000_i64..3000 {
                let from = ((at as i64 + 48_000 + shift) as usize) * ch;
                let apart: f64 = probe.iter().zip(&all[from..from + probe.len()]).step_by(7).map(|(a, b)| f64::from((a - b) * (a - b))).sum();
                if apart < best.0 { best = (apart, shift); }
            }
            println!("     tail {} frames more than the rest; its sound stands {} frames from the place asked, apart {:.6}", tf as i64 - (frames - at) as i64, best.1, best.0);
        }
    }
}
