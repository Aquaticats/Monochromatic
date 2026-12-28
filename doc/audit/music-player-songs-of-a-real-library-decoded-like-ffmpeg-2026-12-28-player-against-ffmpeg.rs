//! Compares how the player decodes a file with how FFmpeg does.
//! Numbers only:
//! no path is printed.
//! Paths come on standard input,
//! one per line.
#![allow(clippy::all, missing_docs)]
use std::io::{BufRead, Read};
use std::path::Path;
use std::process::{Command, Stdio};

fn rest(source: &mut dyn music_player::decode::Source) -> Result<Vec<f32>, String> {
    let mut all = Vec::new();
    loop {
        let chunk = source.next_chunk().map_err(|error| format!("{error:?}").chars().take(60).collect::<String>())?;
        if chunk.is_empty() {
            return Ok(all);
        }
        all.extend_from_slice(&chunk);
    }
}

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("a line");
        let path = Path::new(&line);
        let kind = path.extension().and_then(std::ffi::OsStr::to_str).unwrap_or("").to_lowercase();
        let mut source = match music_player::decode::open(path) {
            Ok(source) => source,
            Err(_) => { println!("{kind}\tnot-opened"); continue; }
        };
        let spec = source.spec();
        let channels = usize::from(spec.channels);
        let ours = match rest(source.as_mut()) {
            Ok(ours) => ours,
            Err(error) => { println!("{kind}\tended-with-error {error}"); continue; }
        };
        let mut child = Command::new("ffmpeg")
            .args(["-v", "error", "-nostdin", "-i"]).arg(path)
            .args(["-map", "0:a:0", "-f", "f32le", "-"])
            .stdout(Stdio::piped()).stderr(Stdio::null()).stdin(Stdio::null()).spawn().expect("ffmpeg starts");
        let mut bytes = Vec::new();
        child.stdout.take().expect("piped").read_to_end(&mut bytes).expect("ffmpeg is read");
        let _ = child.wait();
        let theirs: Vec<f32> = bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        let more = ours.len() as i64 / channels as i64 - theirs.len() as i64 / channels as i64;
        let mut worst = 0.0_f32;
        let mut squares = 0.0_f64;
        for (one, other) in ours.iter().zip(&theirs) {
            let apart = (one - other).abs();
            worst = worst.max(apart);
            squares += f64::from(apart) * f64::from(apart);
        }
        let both = ours.len().min(theirs.len()).max(1);
        let rms = (squares / both as f64).sqrt();
        // A jump to the middle from a fresh source leaves exactly the rest of the song.
        let frames = ours.len() / channels;
        let place = (frames / 2) as f64 / f64::from(spec.rate);
        let jump = music_player::decode::open(path).map_err(|_| "open".to_owned()).and_then(|mut again| {
            again.seek(place).map_err(|_| "seek".to_owned())?;
            let tail = rest(again.as_mut())?;
            Ok(tail.len() as i64 / channels as i64 - (frames - frames / 2) as i64)
        });
        let jump = match jump { Ok(apart) => apart.to_string(), Err(why) => format!("failed-{why}") };
        println!("{kind}\tmore={more}\tworst={worst:.5}\trms={rms:.6}\tjump={jump}\trate={}\tchannels={channels}", spec.rate);
    }
}
