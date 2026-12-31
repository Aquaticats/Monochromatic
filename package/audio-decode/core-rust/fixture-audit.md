# Music Player input coverage

## Library and fixture coverage, 2026-12-31T13:31:34-05:00

Codex ran these checks for [D202](../../music-player/design/decisions.md).
The owner said “No need to recheck” during the final device repetitions.
No owner review of the changes is recorded.

### Desktop library

The library reader opened all 4,431 local files in the player's selected folder.
It used read-only handles and recorded aggregate results.
No music or private paths went into the test corpus.
The checks covered first sound,
the midpoint,
rewinding to an identical first block and the File details format,
sample rate and channels.

After the clock and FLAC repairs,
all 4,431 files produced nonempty,
finite,
complete interleaved frames through EOF.
The measured total was 47,649,964,922 frames per channel across the recordings,
or 272.645 hours at their respective sample rates.
The first full run had 38 Opus failures and one FLAC failure.
The final Rice optimization also passed a separate decode of all 1,626 FLAC files,
returning the same 18,236,662,801 frames.
These are decode and alignment checks.
The test did not compare every file sample by sample to an independent player.

- Commit `096bf047c5f` repaired the one initial Matroska rejection.
  The Vorbis track had two consecutive packets at the same timestamp.
  The first window had a timestamp but no declared delay.
  Counting it as audible shifted seeks by 128 to 160 frames.
  The fixed output contained 12,417,088 frames,
  matching the sum of `ffprobe` frame lengths.
  All 488 seek checks matched sequential samples,
  including fresh opens and positions near the end.
  [Synthetic controls](src/matroska_vorbis_clock_tests.rs) exercise gaps and reversed timestamps as well.
- Commit `b88f9515f19` accepts an empty first residual partition when the predictor exactly fills it.
  RFC 9639 section 9.2.7 requires a larger partition.
  The observed frame had 4,608 samples divided into 256 partitions with 18 warm-up samples.
  The reference FLAC tool accepted the file.
  All 6,679,750 interleaved samples matched FFmpeg,
  including the samples around frame 41,472 where the original reader stopped.
- Commit `a880b4a3ef4` keeps Ogg Opus packets in sequence when container times drift.
  RFC 7845 section 4 requires the nonfinal positions to match the sum of the packet durations.
  On 37 affected files the discrepancy was one frame.
  One other stream jumped by 1,254 frames.
  FFmpeg and the previous player agreed on 35 lengths.
  On three files the previous player removed an extra frame when the timestamp corrected itself midstream.
  All 190 complete,
  held and seek comparisons on these 38 files returned the expected remaining frame count from FFmpeg.
  The [clock controls](src/ogg_opus_clock_tests.rs) keep the strict reader separate from player recovery.

### Shared inputs

The [updated comparison](fixture-audit-with-both-films-2026-12-31.tsv) covers 55 fixtures and 161 generated inputs.
All 170 inputs the reference played reached EOF with both complete and held access.
In total 186 played with complete access and 184 with held access.
The current desktop library on M1 and the Windows GNU build under Wine each read all 55 headers.
They both decoded and rewound all 52 recordings with the same rates,
channels and sample counts.

The reference and new counts differ on 30 files.
The differences on shared inputs are unchanged from the original audit.
The old film left the fixture set in `c8032740ef5`.
The smaller `test-pattern-with-sound.webm` and the larger `film-with-uncompressed-picture-and-sound.mkv`
each played 720,000 mono samples.
The previous millisecond trim left 24 extra samples in each.
The larger fixture in `a466192e620` also exercises playback beyond the read-ahead buffer.

## Initial scope comparison, 2026-12-31T11:51:21-05:00

Codex generated and checked this comparison for [D202](../../music-player/design/decisions.md).
The owner has not reviewed this revision.
The [shared reader](src/playback.rs) reached the end of **all 169 inputs** the reference successfully played.
This held for both complete and held access.
A held reader must work without a reliable file length.
This comparison gave both readers the same bytes in memory.
The unit tests exercise actual interruptions and seeks.

## Results

The initial comparison found 39 inputs that played only through the previous path.
That run covered 166 inputs and exposed missing readers or dispatch for
leading tags and padding,
Ogg FLAC,
CAF,
Matroska,
QuickTime and MP4.

Codex repeated the expanded comparison after the [Ogg chain repair](src/ogg_chain.rs) in `96e0b689468`.
Only the complete reads of `chain-tone.ogg` and `chain-tone.opus` changed from the `646640f440d` run.
The [saved comparison](fixture-audit-counts-2026-12-31.tsv) counts files,
including synthetic variants of the same source.

- In the [player fixtures](../../music-player/desktop-app/fixture),
  both shared modes played the 50 previously playable files and `integer-depth.wav`.
  No path produced a complete audio track for `picture-only.mkv`,
  `picture-only.webm` or `nosound.opus`.
- Of 161 generated inputs,
  both modes played all 119 previously playable ones.
  They also returned audio for 13 that the reference did not finish.
  These included AAC in MP4 with leading tags or padding,
  FLAC and G.711 in CAF and 64-bit integer WAVE.
- Only complete access played the PCM and IMA CAF inputs with an unknown audio chunk length.
  Held access lacks the end offset needed to determine that chunk's extent.
- Both modes play the first recording of the concatenated Ogg Vorbis and Opus files.
  Both stop after its 14,400 stereo frames.
  The previous reader required a reset at the boundary.
  Further recordings are outside the player’s single-track behavior.
- The remaining 27 generated inputs produced no complete track in either implementation.
  The report includes unsupported codecs,
  containers and invalid combinations.
  For example,
  neither path played six-channel Opus or AAC inside WAVE.

## What counts as a match

`Some(n)` in the report means `n` interleaved samples followed by end of input.
`None` includes rejected inputs,
empty streams and failures after partial output.
The reference used the benchmark's [pinned fork](../core-rust.bench/Cargo.toml)
with all decoders and containers enabled.
Its decoder feature set comprises AAC,
ADPCM,
ALAC,
FLAC,
MPEG audio layers I through III,
PCM and Vorbis.
The [previous playback control](../core-rust.bench/src/previous_player.rs)
supplies Opus and HE-AAC decoding for this comparison.
The HE-AAC control uses its independent in-process decoder.
This exercise does not compare the former FFmpeg process.

The [desktop picker](../../music-player/desktop-app/src/playback.rs)
and [Android picker][picker] list `flac`,
`wav`,
`wave`,
`mp3`,
`ogg`,
`oga`,
`opus`,
`m4a`,
`m4b`,
`mp4`,
`webm`,
`mkv`,
`mka`,
`aac`,
`aiff`,
`aif` and `aifc`.
The audit includes files outside those lists.
The reference opened each input with its suffix as a hint and again without a hint.
The reference returned the same counts with either hint.
A successful CAF or Layer I probe does not add a picker suffix.

## Where the counts differ

All returned sample counts agreed between the shared modes when both completed.
Compared with the previous path,
counts differed for 11 repository inputs and 18 generated inputs.
The mismatches include Matroska and WebM end trimming,
fragmented AAC in MP4 and native FLAC ending in foreign bytes.
The [Matroska alignment check](matroska-lengths.md) accounts for 26 differences,
including all 11 in the player fixtures.
The delay and padding match the audible packet intervals.

For the [fragmented AAC check](src/mp4_clock.rs),
`ffprobe` reports `start_pts=0` and `duration_ts=15424` at 48 kHz on `mp4-fragmented.m4a`.
Its final packet starts at frame 15,360 and lasts 64 frames.
The reader therefore returns 30,848 interleaved stereo samples.
The old reader and an unrestricted FFmpeg PCM pipe emitted 32,768,
including an extra 960 frames of transform padding.
The control in `f1929a3e7b7` protects that presentation boundary.
The [playback checks](../core-rust.bench/README.md) separately measure speed and compare samples.

The audit counts `UnexpectedEof` after any output from the historical FLAC reference as an end.
It returned 13,824 frames instead of 14,400 on `apeafter-tone.flac`.
The [trailer reproduction][trailer] isolates the missing final packet.
On `chain-tone.flac` the previous timestamps were `0`,
`4608`,
`9216`,
`0` and `13824`.
The previous output had 19,008 frames,
with its first mismatch at 13,824.
Bytewise concatenation restarts the stream clock.
The [boundary test](src/prefix_tag_tests.rs) checks all 14,400 frames
of the first declared stream against `tone.wav`,
including seeks into the final frame.

## Reproduce the comparison

Run from the repository root on a host with the benchmark dependencies already cached.
Codex used Node `26.15.1`,
FFmpeg `n9.1` and FLAC `1.5.0`.
These tools generate disposable files for the test.
The playback library itself opens bytes directly.
The generator omits combinations that FFmpeg rejected during the initial sweep,
including PCM and MP3 in Ogg,
FLAC in MOV and AAC and Opus in CAF.
The CAF AAC control instead uses the committed `tone-aac.caf`.

The command prints the disposable consumer directory under `~/temp/agent`.
Read `keep/counts.tsv` there for every file and each mode.
The command copies the test-only reference,
preserves the benchmark lockfile,
extracts the Rust example in this document and runs it through Nextest.
A missing codec or failed generation stops the run.

```sh
# Run from the repository root to exercise the Rust consumer in fixture-audit.md.
node --input-type=module-typescript --eval '
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs"
import { execFileSync as run } from "node:child_process"
import { resolve, join } from "node:path"
import { homedir } from "node:os"

const root = join(homedir(), "temp/agent")
mkdirSync(root, { recursive:true })
chmodSync(root, 0o700)
const day = new Date().toISOString().split("T")[0]
const scratch = mkdtempSync(join(root, "player-fixture-audit-"+day+"-"))
process.stdout.write(scratch+"\n")
for (const dir of ["keep","generated","src"]) mkdirSync(join(scratch,dir))
const bench = resolve("package/audio-decode/core-rust.bench")
const fixtures = resolve("package/music-player/desktop-app/fixture")
const read = name => readFileSync(join(fixtures,name))
const dest = name => join(scratch,"generated",name)
const write = (name, ...pieces) => writeFileSync(dest(name),Buffer.concat(pieces))
const encode = (name,args,source = ["-i",join(fixtures,"tone.wav")]) =>
    run("ffmpeg",["-nostdin","-v","error",...source,"-map","0:a:0",...args.split(" "),dest(name)])
for (const [mux,suffix,encoders] of [
    ["ogg","oga","flac libvorbis libopus libspeex"],
    ["matroska","mka","flac libvorbis libopus aac mp2 libmp3lame alac pcm_s16le pcm_s16be pcm_u8"],
    ["matroska","mka","pcm_f32le pcm_s24le pcm_mulaw adpcm_ima_wav adpcm_ms ac3 eac3"],
    ["webm","webm","libopus libvorbis"],
    ["mp4","mp4","flac libvorbis libopus aac mp2 libmp3lame alac pcm_s16le pcm_f32le pcm_s24be ac3"],
    ["mov","m4a","libmp3lame aac alac pcm_s16le pcm_s16be pcm_s24le pcm_f32be pcm_mulaw pcm_alaw adpcm_ima_qt"],
    ["aiff","aifc","pcm_s8 pcm_s16be pcm_s16le pcm_s24be pcm_s32be pcm_f32be pcm_f64be"],
    ["aiff","aifc","pcm_alaw pcm_mulaw adpcm_ima_qt"],
    ["wav","wav","pcm_u8 pcm_s16le pcm_s24le pcm_s32le pcm_s64le pcm_f32le pcm_f64le pcm_alaw pcm_mulaw"],
    ["wav","wav","libmp3lame mp2 flac aac adpcm_ima_wav adpcm_ms adpcm_yamaha libvorbis"],
    ["caf","m4a","alac pcm_s16be pcm_s16le pcm_f32be pcm_mulaw pcm_alaw adpcm_ima_qt flac"],
    ["caf","m4a","pcm_s24be pcm_s24le pcm_s32le pcm_f64be pcm_f32le pcm_s8"],
    ["w64","wav","pcm_s16le"],
    ["flac","flac","flac"]
]) for (const codec of encoders.split(" ")) {
    encode(mux+"-"+codec+"."+suffix,"-c:a "+codec+" -strict -2 -f "+mux)
}
const fragmented = " -movflags +frag_keyframe+empty_moov+default_base_moof -f mp4"
for (const [name,opts] of [
    ["wav-rf64.wav","pcm_s16le -rf64 always"],
    ["wav-5.1.wav","pcm_s24le -ac 6"],
    ["flac-5.1.flac","flac -ac 6"],
    ["opus-5.1.ogg","libopus -ac 6 -mapping_family 1 -f ogg"],
    ["ogg-5.1.ogg","libvorbis -ac 6 -f ogg"],
    ["mp4-fragmented.m4a","aac"+fragmented],
    ["mp4-fragmented-alac.m4a","alac"+fragmented],
    ["mp4-faststart-cover.m4a","aac -movflags +faststart -f mp4"],
    ["mkv-live.mka","aac -live 1 -f matroska"]
]) encode(name,"-c:a "+opts)
write("caf-test-aac.m4a",read("tone-aac.caf"))
run("flac",["--silent","--ogg","--padding=0","--serial-number=7",
    "--output-name="+dest("libflac.oga"),join(fixtures,"tone.wav")])
encode("long.oga","-c:a flac -f ogg",["-stream_loop","39","-i",join(fixtures,"tone.wav")])
encode("wide.oga","-af volume=0.1 -ac 6 -c:a flac -f ogg",
    ["-f","lavfi","-i","anoisesrc=color=white:seed=20261231:sample_rate=96000:duration=2"])
const tag = read("tone.mp3").subarray(0,45)
for (const name of ["tone.wav","tone.flac","tone.ogg","tone.opus","tone.aac.m4a",
                    "tone.aac","tone.mp3","tone.mka","tone.webm","slope.mp1","seek.mp2"]) {
    write("id3-"+name,tag,read(name))
    write("pad-"+name,Buffer.alloc(16),read(name))
}
write("id3-ogg-flac.oga",tag,readFileSync(dest("ogg-flac.oga")))
write("id3-pcm.aifc",tag,readFileSync(dest("aiff-pcm_s16be.aifc")))
for (const name of ["tone.ogg","tone.opus","tone.flac","tone.mp3"]) write("chain-"+name,read(name),read(name))
const mp4 = read("tone.aac.m4a")
mp4.write("free",4)
write("quicktime-no-ftyp.m4a",mp4)
const ape = Buffer.alloc(64)
for (const offset of [0,32]) {
    ape.write("APETAGEX",offset)
    ape.writeUInt32LE(2000,offset+8)
    ape.writeUInt32LE(32,offset+12)
    ape.writeUInt32LE(offset ? 0x80000000 : 0xa0000000,offset+20)
}
for (const name of ["tone.flac","tone.ogg","tone-flac.oga","tone.opus","tone.mp3",
                    "tone.aac","tone.wav","tone.aac.m4a","tone.mka","tone-aac.caf"]) {
    write("id3v1after-"+name,read(name),Buffer.from("TAGGenerated title"),Buffer.alloc(110))
    write("apeafter-"+name,read(name),ape)
    write("apebefore-"+name,ape,read(name))
}
for (const name of ["caf-pcm_s16be.m4a","caf-adpcm_ima_qt.m4a"]) {
    const data = readFileSync(dest(name))
    data.writeBigInt64BE(-1n,data.indexOf("data")+4)
    write("stream-"+name,data)
}
const doc = readFileSync("package/audio-decode/core-rust/fixture-audit.md","utf8")
const fence = String.fromCharCode(96).repeat(3)
writeFileSync(join(scratch,"src/lib.rs"),doc.split(fence+"rust\n")[1].split(fence)[0])
for (const name of ["Cargo.lock","src/previous_player.rs"]) {
    copyFileSync(join(bench,name),join(scratch,name))
}
// Omit the timing suite imported by the clock tests.
const clock = readFileSync(join(bench,"src/previous_clock.rs"),"utf8")
writeFileSync(join(scratch,"src/previous_clock.rs"),clock.split("/// Header-only controls")[0])
const manifest = readFileSync(join(bench,"Cargo.toml"),"utf8")
writeFileSync(join(scratch,"Cargo.toml"),manifest.replace(/path = "([^"]+)"/g,
    (_,path) => "path = "+JSON.stringify(resolve(bench,path))))
run("cargo",["nextest","run","--offline","--locked","--lib","--success-output","immediate"],{
    cwd:scratch, stdio:"inherit", env:{...process.env,PLAYER_FIXTURES:fixtures}
})
'
```

## Consumer source

```rust
// src/lib.rs in the disposable consumer
mod previous_clock;
mod previous_player;
use std::{env,fs,io::Cursor,path::PathBuf};
use monochromatic_audio_decode::playback::{Access,Opened};
use symphonia::core::{
    io::MediaSourceStream,
    errors::Error,
    formats::{TrackType,probe::Hint},
    codecs::audio::{AudioDecoderOptions,well_known::{
        CODEC_ID_OPUS,profiles::{CODEC_PROFILE_AAC_HE,CODEC_PROFILE_AAC_HE_V2}
    }},
};

fn previous(bytes: &[u8], extension: Option<&str>) -> Option<usize> {
    let media = MediaSourceStream::new(Box::new(Cursor::new(bytes)),Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = extension { hint.with_extension(ext); }
    let mut reader = symphonia::default::get_probe()
        .probe(&hint,media,Default::default(),Default::default()).ok()?;
    let track = reader.first_track_known_codec(TrackType::Audio)?;
    let id = track.id;
    let params = track.codec_params.as_ref()?.audio()?;
    if params.codec == CODEC_ID_OPUS && params.channels.as_ref()?.count() > 2 { return None; }
    let he = matches!(params.profile,Some(CODEC_PROFILE_AAC_HE | CODEC_PROFILE_AAC_HE_V2));
    if he || params.codec == CODEC_ID_OPUS {
        // The timing control expects complete recordings. Exclude tracks without packets
        // and streams ending in ResetRequired before handing them to that control.
        let mut found = false;
        while let Some(packet) = reader.next_packet().ok()? {
            found |= packet.track_id == id;
        }
        if !found { return None; }
        let n = previous_player::decode(bytes,false).len();
        return (n > 0).then_some(n);
    }
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params,&AudioDecoderOptions::default()).ok()?;
    let mut total = 0;
    loop {
        let packet = match reader.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(_) => return None,
        };
        if packet.track_id != id { continue; }
        let mut samples = Vec::<f32>::new();
        match decoder.decode(&packet) {
            Ok(decoded) => decoded.copy_to_vec_interleaved(&mut samples),
            Err(Error::DecodeError(_)) => continue,
            Err(_) => return None,
        }
        total += samples.len();
    }
    (total > 0).then_some(total)
}

fn current(bytes: &[u8], access: Access) -> Option<usize> {
    let mut source = match Opened::open(Cursor::new(bytes),access).ok()? {
        Opened::Ready(source) => source,
        Opened::Other(file) => { assert_eq!(file.position(),0); return None; }
    };
    let mut total = 0;
    loop {
        let block = source.next_chunk().ok()?;
        if block.is_empty() { return (total > 0).then_some(total); }
        total += block.len();
    }
}

#[test]
fn compare_scope() {
    let player = PathBuf::from(env::var_os("PLAYER_FIXTURES").unwrap());
    let mut report = String::from("scope\tname\tprevious\tcomplete\theld\n");
    let mut gaps = Vec::new();
    for (label,dir) in [("player",player),("generated",PathBuf::from("generated"))] {
        let mut files = fs::read_dir(dir).unwrap().map(|p|p.unwrap().path()).collect::<Vec<_>>();
        files.sort();
        let mut counts = std::collections::BTreeMap::new();
        let mut differences = 0;
        for file in files {
            if !file.is_file() { continue; }
            let name = file.file_name().unwrap().to_str().unwrap();
            let data = fs::read(&file).unwrap();
            assert!(!data.is_empty(),"{name}");
            let old = previous(&data,file.extension().and_then(|s|s.to_str()));
            assert_eq!(old,previous(&data,None),"extension hint for {name}");
            let complete = current(&data,Access::Complete);
            let held = current(&data,Access::Held);
            let status = (old.is_some(),complete.is_some(),held.is_some());
            *counts.entry(status).or_insert(0usize) += 1;
            if old.is_some() && (complete.is_none() || held.is_none()) { gaps.push(name.to_string()); }
            if old.is_some() && old != complete { differences += 1; }
            if complete.is_some() && held.is_some() { assert_eq!(complete,held,"{name}"); }
            report.push_str(&format!("{label}\t{name}\t{old:?}\t{complete:?}\t{held:?}\n"));
        }
        println!("{label}: {counts:?}, different sample counts: {differences}");
    }
    fs::write("keep/counts.tsv",&report).unwrap();
    assert!(report.contains("tone.flac\tSome(") && report.contains("id3-tone.flac\tSome("));
    assert!(report.contains("picture-only.webm\tNone\tNone\tNone"));
    assert!(gaps.is_empty(),"{gaps:?}");
}
```

[picker]: ../../music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AudioExtensions.kt
[trailer]: ../../../doc/troubleshooting/symphonia-flac-frames-joined-after-rewind.md
