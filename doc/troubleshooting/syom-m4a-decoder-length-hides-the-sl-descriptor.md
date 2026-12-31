# `syom` 0.10.3 writes an M4A length that hides the SL descriptor from Symphonia

## Symptom

While [estimating the playback work](../planning/what-it-would-take-to-rewrite-ffmpeg-in-rust.md),
Codex generated a stereo HE-AAC v2 test file with `syom` 0.10.3.
The player's Symphonia fork returned `DecodeError("common (mp4): missing sl config descriptor")`
before it could select a decoder.
FFmpeg 9.1 read the same file.
This concerns the program that generated the test file.
The proposed decoder does not depend on it.

## Root cause

The synchronization layer (SL) descriptor must be visible beside the decoder configuration.
The [writer][writer] counts the SL header and body inside the decoder configuration.
In `src/m4a_write.rs:314-315` the final `2 + 1` counts those bytes.

```rust
// src/m4a_write.rs
let dc_len = 13 + 2 + asc.len() + 2 + 1;
let es_len = 3 + 2 + dc_len;
```

The same [writer][writer] puts the SL bytes after the audio configuration at `src/m4a_write.rs:335-338`.

```rust
// src/m4a_write.rs
out.extend_from_slice(asc);
out.push(0x06);
out.push(1);
out.push(2); // predefined = 2
```

[The reader][reader] looks for SL at the outer level in
`symphonia-common/src/mpeg/formats/mod.rs:195-225`.
The decoder configuration consumes the last bytes and leaves no SL descriptor at that level.

```rust
// symphonia-common/src/mpeg/formats/mod.rs
let Some(sl_config) = sl_config
else {
    return decode_error("common (mp4): missing sl config descriptor");
};
```

[writer]: https://github.com/ekhodzitsky/syom/blob/9a392df8f42fe249a83236ec19f82d02edca2f9f/src/m4a_write.rs#L307-L339
[reader]: https://github.com/Aquaticat/Symphonia/blob/bf59f2eeb47f/symphonia-common/src/mpeg/formats/mod.rs#L191-L225

## Verification

Codex ran this standalone consumer on Linux with `cargo run --offline` on 2026-12-31.
Use a directory containing `syom/` at the [writer revision][writer] and these files.

```toml
# Cargo.toml
[package]
name = "check-m4a"
version = "0.0.0"
edition = "2024"
[dependencies]
syom = { path = "syom" }
```

```rust
// src/main.rs
use syom::{EncodeContainer, EncodeOptions, encode_with};

fn main() {
    let pcm = [vec![0.0_f32; 48000], vec![0.0_f32; 48000]];
    let opts = EncodeOptions::adts().with_container(EncodeContainer::M4a);
    let he = opts.clone().with_he(true).with_bitrate_bps(48000);
    let v2 = opts.clone().with_he_v2(true).with_bitrate_bps(32000);
    let mut mismatches = 0;
    for (name, opt) in [("LC", opts), ("HE", he), ("v2", v2)] {
        let bytes = encode_with(&pcm, 48000, &opt).unwrap();
        let pos = bytes.windows(4).position(|w| w == b"esds").unwrap();
        let len = u32::from_be_bytes(bytes[pos-4..pos].try_into().unwrap()) as usize;
        let es = &bytes[pos+8..pos+len-4];
        assert_eq!(es[0], 3);
        assert_eq!(es[5], 4);
        assert_eq!(&es[es.len()-3..], &[6, 1, 2]);
        let end = 7 + usize::from(es[6]);
        println!("{name} decoder ends at {end}, SL starts at {}", es.len()-3);
        mismatches += usize::from(end != es.len()-3);
    }
    assert_eq!(mismatches, 0);
}
```

- Before the change the decoder ended at 27 for LC and 29 for HE and v2.
  SL started at 24 and 26 respectively.
  The assertion failed with `left: 3` and `right: 0`.
- In a disposable clone the following change gave 24 and 24 for LC,
  26 and 26 for HE and v2.
  The assertion passed.
  The outer length stays the same.

```diff
--- a/src/m4a_write.rs
+++ b/src/m4a_write.rs
@@ -314,2 +314,2 @@
-    let dc_len = 13 + 2 + asc.len() + 2 + 1;
-    let es_len = 3 + 2 + dc_len;
+    let dc_len = 13 + 2 + asc.len();
+    let es_len = 3 + 2 + dc_len + 2 + 1;
```

## Verified workarounds

A separate test used two seconds of stereo at 48 kHz,
460 Hz on the left and 730 Hz on the right,
with `with_he_v2(true)` at 32,000 bits per second.
Changing the decoder length byte from 22 to 19 let the player's reader open the file.
Those offsets and values depend on this fixture.
For a fresh test file the following also worked.

```sh
# scratch directory containing v2.m4a
ffmpeg -hide_banner -v error -nostdin -xerror -i pipe:0 -map 0:a:0 -c:a copy -f ipod v2.rewrapped.m4a < v2.m4a
```

The command keeps the first audio stream and rebuilds the container.
It can change metadata and drops other streams.
The Rust decoder gave byte-identical audio for the length correction and the new container.
FFmpeg gave identical audio for all three files.

## What does not work

Changing the AAC decoder alone left the original file unreadable.
The error occurs while finding the track.

## Upstream filing decision

Local investigation on 2026-12-31.
No external issue,
repository or pull request was created.
The owner asked for an effort estimate and has given no review of this finding.

- The writer controls the overstated length.
  The one-byte control isolates it.
- The writer can count SL at the parent level.
- The [encoder documentation](https://github.com/ekhodzitsky/syom/blob/main/README.md#encode)
  covers HE v2 and M4A.
- The checkout's `CONTRIBUTING.md`,
  `AGENTS.md`,
  `README.md` and `.github/`
  showed no ban on outside or assisted reports,
  issue template or trust list.
  The workflow checks pushes to `main` and pull requests.
- `gh search issues` and `gh search prs` across all states returned no matching report.
  The maintainer responded with fixes on issues 9 and 11 about gapless playback.
  Neither had an assignee.
  `gh pr list --state all` for `write_esds`,
  `SLConfig` and `m4a_write.rs` had no hit.
  The branches were `main` and a fix for issue 9.
  The forks endpoint returned none.
  Recent commits for the writer concerned surround,
  streaming,
  HE encoding and overflow checks.
- The length check passed with the local prototype.
  No clean-runner publication or CI check was part of this estimate.
  No exemption in `.out-of-scope/` matched.
  Filing is the poster's decision and would associate the report with their account.

Local draft only.

~~~md
# M4A decoder configuration covers the following SL descriptor

In syom 0.10.3, a stereo HE-AAC v2 file at 48 kHz fails to open in Symphonia with
`common (mp4): missing sl config descriptor`.
The [writer][w] adds the SL bytes to the length of the decoder configuration.
[Symphonia][r] expects a sibling descriptor.
The length check in the reproduction fails on AAC-LC, HE-AAC and HE-AAC v2.
Moving the final `2 + 1` from the decoder length to the parent length makes all pass.

[w]: https://github.com/ekhodzitsky/syom/blob/9a392df8f42fe249a83236ec19f82d02edca2f9f/src/m4a_write.rs#L307-L339
[r]: https://github.com/Aquaticat/Symphonia/blob/bf59f2eeb47f/symphonia-common/src/mpeg/formats/mod.rs#L191-L225
~~~
