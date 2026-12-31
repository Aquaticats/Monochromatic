//! What:
//!  `bones-extract.ts` runs from the committed tree,
//!  taking its lossy targets from `out/tracks-fine.jsonl` instead of an untracked `analysis/bones-targets.txt`.
//! Why:
//!  the committed driver threw ENOENT on every run because that path list was absent from the repository.

use monochromatic_empty_home as _;

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

use serde::Serialize;

/// MPEG1 Layer III,
///  no CRC,
///  Layer III (the header bits `parseMp3` requires).
const MP3_HEADER_BYTE_ONE: u8 = 0xFB;
/// Bitrate index 9 (128 kbps),
///  sample-rate index 0 (44.1 kHz),
///  no padding.
const MP3_HEADER_BYTE_TWO: u8 = 0x90;
/// Fourth header byte (mono mode) required before a frame begins.
const MP3_HEADER_BYTE_THREE: u8 = 0xC0;
/// Bytes in one 128 kbps 44.1 kHz MPEG1 Layer III frame,
///  `floor(144 * bitrate / rate)` from the parser's own formula.
const MP3_FRAME_BYTES: usize = 417;
/// Frames in the synthetic MP3 fixture.
const MP3_FRAMES: usize = 2;

/// One corpus row carrying just the path the driver needs.
#[derive(Serialize)]
struct CorpusPath<'a> {
    path: &'a str,
}

/// A fresh scratch directory for one script run.
fn scratch(name: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::remove_dir_all(&directory).ok();
    fs::create_dir_all(&directory).expect("make the scratch directory");
    return directory;
}

/// Copy the driver and its parser into `scratch/analysis`.
fn copy_analysis(directory: &Path) {
    let analysis = directory.join("analysis");
    fs::create_dir_all(&analysis).expect("make the analysis folder");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("analysis");
    for name in ["bones-extract.ts", "bones-parsers.ts"] {
        let text = fs::read_to_string(source.join(name))
            .unwrap_or_else(|error| panic!("read {name}: {error}"));
        fs::write(analysis.join(name), text).unwrap_or_else(|error| {
            panic!("write {name}: {error}");
        });
    }
}

/// Build a minimal MP3 fixture whose bytes parse into one profile row.
fn write_mp3_fixture(path: &Path) -> Vec<u8> {
    let mut frame = vec![0u8; MP3_FRAME_BYTES];
    frame[0] = 0xFF;
    frame[1] = MP3_HEADER_BYTE_ONE;
    frame[2] = MP3_HEADER_BYTE_TWO;
    frame[3] = MP3_HEADER_BYTE_THREE;
    let mut bytes = Vec::with_capacity(MP3_FRAME_BYTES * MP3_FRAMES);
    for _ in 0..MP3_FRAMES {
        bytes.extend_from_slice(&frame);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("make the music folder");
    }
    fs::write(path, &bytes).expect("write the MP3 fixture");
    return bytes;
}

/// What:
///  the driver reads the lossy paths from `out/tracks-fine.jsonl`,
///  writes one profile row,
///  and leaves FLAC tracks to the FLAC bones walk.
#[test]
fn bones_extract_reads_its_targets_from_the_corpus() {
    let directory = scratch("bones_extract_targets");
    copy_analysis(&directory);
    let out = directory.join("out");
    fs::create_dir_all(&out).expect("make the out folder");

    let mp3_path = directory.join("music").join("song.mp3");
    let mp3_bytes = write_mp3_fixture(&mp3_path);
    let flac_path = directory.join("music").join("song.flac");
    let mp3_text = mp3_path.to_str().expect("mp3 path is UTF-8");
    let flac_text = flac_path.to_str().expect("flac path is UTF-8");
    let corpus = [
        serde_json::to_string(&CorpusPath {
            path: mp3_text,
        })
        .expect("serialize the MP3 corpus row"),
        serde_json::to_string(&CorpusPath {
            path: flac_text,
        })
        .expect("serialize the FLAC corpus row"),
    ];
    fs::write(out.join("tracks-fine.jsonl"), corpus.join("\n") + "\n")
        .expect("write the corpus fixture");

    let script = directory.join("analysis").join("bones-extract.ts");
    let output = Command::new("node")
        .current_dir(&directory)
        .arg(&script)
        .output()
        .expect("run the bones driver");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "the bones driver failed: {stdout}\n{stderr}"
    );
    assert!(
        stdout.contains("targets: 1"),
        "only the lossy corpus track is a target:\n{stdout}"
    );

    let profiles = fs::read_to_string(out.join("byte-profiles.jsonl"))
        .expect("the driver wrote the byte profiles");
    let lines: Vec<&str> = profiles
        .lines()
        .filter(|line| return !line.is_empty())
        .collect();
    assert_eq!(lines.len(), 1, "one profile row: {profiles}");
    let row: serde_json::Value = serde_json::from_str(lines[0]).expect("a JSON profile row");
    assert_eq!(row["path"], mp3_text);
    let bytes = row["bytes"].as_array().expect("the bytes array");
    let total: u64 = bytes
        .iter()
        .map(|value| return value.as_u64().expect("an integer byte count"))
        .sum();
    assert_eq!(
        total,
        mp3_bytes.len() as u64,
        "the profile accounts for the fixture's frames: {profiles}"
    );
}
