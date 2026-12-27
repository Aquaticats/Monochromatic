# Symphonia 0.6.1 refuses 768 kHz FLAC and decodes 32-bit FLAC wrongly

**Written by Claude** on 2026-12-26.

## Symptom

Two files from the CC0 IETF CELLAR FLAC decoder testbench,
`https://github.com/ietf-wg-cellar/flac-test-files`,
show two failures while reference `flac` 1.4.3 and FFmpeg 6.1.1 both read
them:

- `uncommon/06 - samplerate 768kHz.flac`
  fails during probing with
  `decode error: malformed stream: flac: stream sample rate out of bounds`
  (`Decode(DecodeError("flac: stream sample rate out of bounds"))`).
  FFmpeg decodes 8,049,619 frames at 768,000 Hz.
- `uncommon/05 - 32bps audio.flac`
  opens and reports success,
  515,577 frames at 44.1 kHz stereo,
  but its samples are wrong:
  maximum absolute difference 1.01677 and RMS difference 0.07745 against
  FFmpeg.
  The reference `flac` 1.4.3 decoder and FFmpeg agree bit for bit.
  The first wrong sample is frame 16,384,
  the start of frame 4,
  which is `MID_SIDE` stereo with LPC order 5;
  frames 0 to 3 are `INDEPENDENT` and match the reference.

Both files pass `flac -t -s`.
The FLAC testbench `uncommon/README.txt` lists them as
a 768 kHz sample-rate file and a 32-bit file.

## Root cause

### 768 kHz: a bound of 655,350 Hz on the 20-bit STREAMINFO field

`symphonia-common/src/xiph/audio/flac/mod.rs:147-151` prints a comment claiming
STREAMINFO rates are valid only up to 655350 Hz and rejects anything larger
([source][flac-rate-061]):

```rust
// symphonia-common-0.6.1/src/xiph/audio/flac/mod.rs:147-151
// Read sample rate, valid rates are [1, 655350] Hz.
info.sample_rate = br.read_bits_leq32(20)?;

if info.sample_rate < 1 || info.sample_rate > 655_350 {
    return decode_error("flac: stream sample rate out of bounds");
}
```

RFC 9639 Section 1 says FLAC codes sample rates from 1 to 1048575 Hz
([RFC 9639, section 1][rfc9639-intro]),
and Section 8.2 gives STREAMINFO a `u(20)` sample rate field
([RFC 9639, section 8.2][rfc9639-streaminfo]).
Open issue #595 reported the bound and it is fixed on `main` at
`a0fded45fa47152393f544ce1a65fa56c9b3a46a`;
the maintenance change in `mod.rs:147-153` checks only for zero:

```rust
// symphonia-common on main commit a0fded45, mod.rs:147-153
// Read sample rate, valid rates are [1, 1048575] Hz.
info.sample_rate = br.read_bits_leq32(20)?;

if info.sample_rate == 0 {
    return decode_error("flac: stream sample rate out of bounds");
}
```

The frame header bound at `symphonia-bundle-flac/src/frame.rs:177-178` still
says `655_350`,
which is the most a frame header can code;
a 768 kHz file stores the rate in STREAMINFO and uses frame header code 0,
so main accepts it.

### 32-bit: predictor arithmetic in `i32`

The decoder reads the side subframe with one extra bit at
[`decoder.rs:202`][flac-side],
reconstructs mid-side in 32-bit integers at
[`decoder.rs:38-77`][flac-midside],
and adds each LPC prediction to the sample in `i32`:

```rust
// symphonia-bundle-flac-0.6.1/src/decoder.rs:716-735
fn lpc_predict<const N: usize>(order: usize, coeffs: &[i32; N], coeff_shift: u32, buf: &mut [i32]) {
    ...
    let predicted = coeffs
        .iter()
        .zip(&buf[i - N..i])
        .map(|(&c, &sample)| c as i64 * sample as i64)
        .sum::<i64>();

    buf[i] += (predicted >> coeff_shift) as i32;
}
```

The prediction sum is computed in `i64`,
then narrowed to `i32` and added into `buf[i]` in 32-bit arithmetic.
For 32-bit samples whose prediction step leaves the signed 32-bit range,
that addition wraps.
The same pattern is in `fixed_predict` at
[`decoder.rs:663-714`][flac-fixed].
Frame 4 is the first wrong block and uses `MID_SIDE` stereo with LPC order 5,
so the mid-side restoration and the LPC additions both run at 32 bits.

RFC 9639 Section 9.1.4 defines the frame bit-depth code `0b111` for 32 bits
per sample
([RFC 9639, section 9.1.4][rfc9639-bitdepth]).
Appendix A.1 requires choosing data types large enough not to overflow
([RFC 9639, appendix A.1][rfc9639-numerics]).
The wrong decode is still present on `main` at `a0fded45`.

## Verification

Versions:
Symphonia 0.6.1 from crates.io
(tag `v0.6.1`,
commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`),
Symphonia `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`,
`flac` 1.4.3,
FFmpeg 6.1.1-3ubuntu5,
and the harness described in
[the planning page](../planning/which-files-symphonia-refuses-and-ffmpeg-reads.md)
(`~/temp/agent/which-files-symphonia-refuses-and-ffmpeg-reads-scratch/keep/`).

Working controls from the same testbench:
all 72 files in the `subset` group that both decoders opened,
including the 32-bit and high-rate subset cases that stay inside the subset,
decoded bit-exactly in Symphonia and FFmpeg.
Of the 86 FLAC testbench files,
72 matched exactly,
7 were refused by Symphonia while FFmpeg played,
and 5 failed in both.

Failing results:

```text
# 768 kHz file, Symphonia 0.6.1
decode error: malformed stream: flac: stream sample rate out of bounds
inner: Decode(DecodeError("flac: stream sample rate out of bounds"))
FFmpeg: 8,049,619 frames, exit 0, no stderr
flac -t -s: exit 0
Symphonia main a0fded45: opens, 8,049,619 frames

# 32-bit file, Symphonia 0.6.1 and main a0fded45
Frames: 515,577 both
Maximum absolute difference against FFmpeg: 1.0167706
RMS difference: 0.0774521
Reference flac -d 1.4.3 and FFmpeg PCM: identical
First difference: frame 16,384 (frame 4, MID_SIDE LPC order 5)
flac -a reports frames 0-3 INDEPENDENT, frame 4 MID_SIDE
```

## Verified workarounds

### Decode with the reference FLAC tool or FFmpeg

```sh
# decode either file to WAV with the reference decoder
flac -d -f -s -o out.wav "05 - 32bps audio.flac"
flac -d -f -s -o out.wav "06 - samplerate 768kHz.flac"
# or with FFmpeg
ffmpeg -y -hide_banner -loglevel error -i in.flac -map 0:a:0 out.wav
```

Both workarounds decode the whole file losslessly.
Tradeoffs:
the player brings no FLAC decoder of its own,
so the 768 kHz file needs the installed-FFmpeg fallback already described by
D190,
and the 32-bit file produces no error for a fallback list to key on.
A player check of `bits_per_sample == 32` before decoding would route it,
but that is a player change and is not made in this task.

Re-encoding the 32-bit file to 16 or 24 bits with `flac` shrinks the file
but discards the low bits,
so it is not a lossless workaround.
Remuxing either FLAC file does not change its bit depth or sample rate.

## What does not work

- Giving the probe an extension `Hint` or an empty `Hint`:
  both answers repeat.
- Enabling all Symphonia features:
  `all` is already enabled by the desktop player.
- Relying on `main` for the 32-bit file:
  the same wrong samples appear on `a0fded45`
  (maximum absolute difference 1.01677).
- Relying on `flac -t` alone for the 32-bit file:
  the file is valid and the failure is in decoded arithmetic;
  the player's default `AudioDecoderOptions` also leave checksum
  verification off.

## Upstream filing decision

`.out-of-scope/` has no exemption for Symphonia or FLAC
(checked 2026-12-26 in this worktree).

Duplicate search on 2026-12-26:

- `gh search issues --repo pdeljanov/Symphonia "sample rate 768"` and
  `"768"` found issue #595,
  `FLAC: STREAMINFO sample rates above 655350 Hz are rejected ("stream sample rate out of bounds")`,
  closed on 2026-11-08 and fixed on `main`.
- `gh search issues --repo pdeljanov/Symphonia "32 bit FLAC"` found issue
  #386,
  `32 bit FLAC UnexpectedEof 0.6-dev branch`,
  closed.
  That report was a probe `UnexpectedEof` on another 32-bit file,
  not wrong decoded samples.
- No open issue or pull request was found for wrong 32-bit FLAC decoding.

The six-constraint check stops at constraint 4:
`CONTRIBUTING.md` in the v0.6.1 tree forbids AI-written issue and PR comments
([CONTRIBUTING.md on v0.6.1][contributing]).
This agent files nothing.
**Written by Claude**:
the 768 kHz case is already reported and fixed on main;
the 32-bit wrong decode is a distinct bug worth a human-authored report.

Draft for a person who chooses to report the 32-bit decode,
marked **do not post as-is by an AI**:

```markdown
Title: FLAC: 32-bit samples with MID_SIDE stereo and LPC decode to wrong values

On 0.6.1 and main a0fded45, `uncommon/05 - 32bps audio.flac` from
ietf-wg-cellar/flac-test-files decodes to 515,577 frames at 44.1 kHz stereo
without an error, but the samples differ from the reference `flac` 1.4.3 and
FFmpeg 6.1.1 (max absolute difference 1.01677, RMS 0.07745).
Frames 0-3 are INDEPENDENT and exact; the first difference is frame 16384,
the start of frame 4, which is MID_SIDE with LPC order 5.
`decoder.rs:716-735` narrows the i64 predictor sum to i32 and adds it into
the i32 sample buffer, which wraps for 32-bit samples.
```

[contributing]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/CONTRIBUTING.md?plain=1#L63-L76
[rfc9639-intro]: https://www.rfc-editor.org/rfc/rfc9639.html#section-1
[rfc9639-streaminfo]: https://www.rfc-editor.org/rfc/rfc9639.html#section-8.2
[rfc9639-bitdepth]: https://www.rfc-editor.org/rfc/rfc9639.html#section-9.1.4
[rfc9639-numerics]: https://www.rfc-editor.org/rfc/rfc9639.html#appendix-A.1
[flac-rate-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-common/src/xiph/audio/flac/mod.rs#L147-L151
[flac-side]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-bundle-flac/src/decoder.rs#L202
[flac-midside]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-bundle-flac/src/decoder.rs#L38-L77
[flac-fixed]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-bundle-flac/src/decoder.rs#L663-L714
