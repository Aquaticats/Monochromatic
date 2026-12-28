# Symphonia 0.6.1 refuses 768 kHz FLAC and decodes 32-bit FLAC wrongly

**Written by Claude** on 2026-12-26.

Note added 2026-12-27 (**Written by Claude**):
since D195 the player takes Symphonia from our fork,
whose `main` reads both files:
it carries the 768 kHz fix and the 32-bit mid-side decode fixes,
so both entries left the proven refusal list and the list is gone (D190);
the makers' version still has both faults.

## Symptom

Two files from the CC0 IETF CELLAR FLAC decoder testbench,
`https://github.com/ietf-wg-cellar/flac-test-files`,
show two failures while reference `flac` 1.4.3 and FFmpeg 6.1.1 both read them:

- `uncommon/06 - samplerate 768kHz.flac` fails during probing with
  `decode error: malformed stream: flac: stream sample rate out of bounds`
  (`Decode(DecodeError("flac: stream sample rate out of bounds"))`).
  FFmpeg decodes 8,049,619 frames at 768,000 Hz.
- `uncommon/05 - 32bps audio.flac` opens and reports success,
  515,577 frames at 44.1 kHz stereo,
  but 303,502 of its 1,031,154 interleaved samples differ from the reference `flac` 1.4.3 decode at `main` commit
  `a0fded45fa47152393f544ce1a65fa56c9b3a46a`.
  The maximum normalized difference is 1.01677 and the RMS difference is 0.07745 against FFmpeg.
  The reference `flac` 1.4.3 decoder and FFmpeg agree bit for bit.
  The first wrong frame is frame 16,384,
  the start of frame 4,
  which is `MID_SIDE` stereo with LPC order 5;
  frames 0 to 3 are `INDEPENDENT` and match the reference.
- The invented companion fixture
  [`symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly-loud-32bit-mid-side.flac`](symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly-loud-32bit-mid-side.flac)
  has 5,292 frames in two `MID_SIDE` frames.
  Symphonia reports success but 6,334 of its 10,584 interleaved samples differ from the reference decode,
  every one by exactly 2^31 in signed 32-bit sample units,
  which is 1.0 normalized.

All three files pass `flac -t -s`.
The FLAC testbench `uncommon/README.txt` lists the first two as a 768 kHz sample-rate file and a 32-bit file.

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
Open issue #595 reported the bound and it is fixed on `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`;
the maintenance change in `mod.rs:147-153` checks only for zero:

```rust
// symphonia-common on main commit a0fded45, mod.rs:147-153
// Read sample rate, valid rates are [1, 1048575] Hz.
info.sample_rate = br.read_bits_leq32(20)?;

if info.sample_rate == 0 {
    return decode_error("flac: stream sample rate out of bounds");
}
```

The frame header bound at `symphonia-bundle-flac/src/frame.rs:177-178` still says `655_350`,
which is the most a frame header can code;
a 768 kHz file stores the rate in STREAMINFO and uses frame header code 0,
so main accepts it.

### 32-bit stereo: mid-side combine and 33-bit side channel in `i32`

An earlier version of this page blamed the LPC and fixed predictor additions in `i32`.
Measurements disproved that reading:
the patch described under "Applied prototype patch" leaves the predictors in `i32` for the mid,
left,
right,
and independent channels,
and the patched decoder is bit-exact on both failing files.
The `i32` predictor wrapping is not the cause while the finished sample fits in an `i32`.

#### Written by Claude

there are two separate faults on `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`.

#### Fault 1: mid-side reconstruction overflows `i32`

`decorrelate_mid_side` computes the reconstruction in 32-bit integers at [`decoder.rs:71-74`][flac-decorrelate-main]:

```rust
// symphonia-bundle-flac on main a0fded45, decoder.rs:71-74
let mid = (*m << 1) | (*s & 1);
let side = *s;
*m = (mid + side) >> 1;
*s = (mid - side) >> 1;
```

For 32-bit stereo,
`mid` fills the full signed 32-bit range,
so `*m << 1` drops the top bit whenever `|mid| >= 2^30`,
and `mid + side` or `mid - side` can reach 2^32 in magnitude.
In release builds the shift and additions wrap;
in a debug build the subtraction at line 74 panics with `attempt to subtract with overflow`.
On the invented fixture this fault alone changes 6,334 of 10,584 samples,
each by exactly 2^31;
on `uncommon/05` it changes 1,331 samples by exactly 2^31.

#### Fault 2: the side subframe is 33 bits wide but decoded into `i32`

The side subframe is read with one extra bit at [`decoder.rs:201-215`][flac-side-main]:

```rust
// symphonia-bundle-flac on main a0fded45, decoder.rs:201-215
read_subframe(&mut bs, bits_per_sample, left)?;
read_subframe(&mut bs, bits_per_sample + 1, side)?;

decorrelate_left_side(left, side);
// ...
read_subframe(&mut bs, bits_per_sample, mid)?;
read_subframe(&mut bs, bits_per_sample + 1, side)?;

decorrelate_mid_side(mid, side);
```

`read_subframe` takes `&mut [i32]` at [`decoder.rs:341-342`][flac-read-subframe-main],
and reads each sample with [`sign_extend_leq32_to_i32(bs.read_bits_leq32(bps)?, bps)`][flac-read-subframe-main].
For a 32-bit stream the side subframe has 33 bits per sample:
RFC 9639 Section 4.2 says "The side channel needs one extra bit of bit
depth" ([RFC 9639, section 4.2][rfc9639-decorrelation]),
and Section 9.2.3 says a side subframe's bit depth is increased by 1
([RFC 9639, section 9.2.3][rfc9639-side-bitdepth]).
`read_bits_leq32` asserts `bit_width <= u32::BITS` in debug builds at [`bit.rs:568-569`][bit-read-bits-main],
so the debug build of `uncommon/05` panics there with `assertion failed: bit_width <= u32::BITS`.
In release builds the 33-bit path overflows the 32-bit shift arithmetic and
truncates the leading bit of side warm-up samples and predictions,
which is why `uncommon/05` still has 303,405 wrong samples after Fault 1 is given a 64-bit combine.

#### Predictor wrapping is not a fault

The decoder's `lpc_predict` and `fixed_predict` add a truncated prediction to an `i32` residual.
Modulo 2^32 this recovers the exact sample whenever the finished sample fits in an `i32`,
and the prototype patch keeps those predictors in `i32` for all non-side channels yet becomes bit-exact.
A loud independent mono 32-bit file of 5,292 samples decoded bit-exactly
before and after the patch,
and its debug run did not panic in the predictors.
The unpatched debug build panicked earlier,
at `decoder.rs:74` on the invented fixture and at `bit.rs:569` on `uncommon/05`.
The patch changes the `i32` LPC addition to `wrapping_add` only to match the
existing fixed predictor and open pull request #587.

### What RFC 9639 says

Section 4.2 defines mid-side,
left-side,
and side-right stereo,
and states:

```text
# RFC 9639, section 4.2
The side channel needs one extra bit of bit depth, as the subtraction
can produce sample values twice as large as the maximum possible in
any given bit depth.
```

Section 9.1.4 defines the frame bit-depth code `0b111` for 32 bits per sample
([RFC 9639, section 9.1.4][rfc9639-bitdepth]).
Appendix A.1 requires choosing data types large enough not to overflow
([RFC 9639, appendix A.1][rfc9639-numerics]).
The wrong 32-bit decode is still present on `main` at `a0fded45`.

## Verification

Versions:
Symphonia 0.6.1 from crates.io
(tag `v0.6.1`,
commit `ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee`),
Symphonia `main` at `a0fded45fa47152393f544ce1a65fa56c9b3a46a`,
`flac` 1.4.3,
FFmpeg 6.1.1-3ubuntu5,
and the harness described in [the planning page](../planning/which-files-symphonia-refuses-and-ffmpeg-reads.md)
(`~/temp/agent/which-files-symphonia-refuses-and-ffmpeg-reads-scratch/keep/`).
The comparisons below used signed 32-bit integer PCM from
`flac -d -f -s --force-raw-format --endian=little --sign=signed`
and from a probe variant that wrote `i32` samples,
so no floating-point conversion stands between the decoders.

Working controls:
all 72 FLAC testbench files that both decoders opened before the patch decoded bit-exactly in Symphonia and FFmpeg.
After the patch,
all 86 FLAC testbench files were run again against an unpatched build:
status,
frame count,
skipped-packet count,
and error answer stayed identical,
and every output hash stayed identical except `uncommon/05`,
which became bit-exact.
`flac -t -s` passes on `uncommon/05`,
`uncommon/06`,
and the invented fixture.

Measurements on `uncommon/05`
(1,031,154 interleaved samples):

- Unpatched `main`:
  303,502 samples differ from the reference,
  97 of them by exactly 2^31,
  and the first different frame is 16,384.
- Patch applying 64-bit arithmetic only to `decorrelate_mid_side`:
  303,405 samples still differ,
  and the unpatched and this intermediate build differ from each other on 1,331 samples,
  every one by exactly 2^31.
- Full patch:
  0 samples differ from the reference;
  output is bit-exact.
- Debug builds:
  unpatched panics at `decoder.rs:74` on the invented fixture and at `bit.rs:569` on `uncommon/05`;
  the patched debug build exits 0 on both.

Measurements on the invented fixture:
5,292 frames,
10,584 interleaved samples,
two `MID_SIDE` frames.

- Unpatched `main`:
  6,334 samples differ,
  every one by exactly 2^31.
- Patch applying 64-bit arithmetic only to `decorrelate_mid_side`:
  bit-exact.
- Full patch:
  bit-exact.
- Shell commands used to make it:
  [`symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly-loud-32bit-mid-side.py`](symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly-loud-32bit-mid-side.py)
  reproduces the fixture byte for byte with `flac` 1.4.3.

Symphonia's own tests and formatting on the patched tree:

```text
# run in the Symphonia main checkout with the patch applied
cargo test --workspace
cargo fmt --all -- --check
```

All tests passed with 0 failed;
`cargo fmt` exited 0.

Decode speed,
alternating unpatched and patched binaries in five rounds of 30 iterations,
with 3 warm-up decodes per process:

- 16-bit `subset/01 - blocksize 4096.flac`
  (308,700 frames):
  unpatched mean 4.1376 ms per decode,
  patched mean 4.0796 ms,
  patched/unpatched mean ratio 0.986,
  round range 0.966 to 1.001.
- 24-bit `subset/28 - high resolution audio, default settings.flac`
  (838,036 frames):
  unpatched mean 12.5859 ms per decode,
  patched mean 12.6998 ms,
  patched/unpatched mean ratio 1.009,
  round range 0.982 to 1.022.

The differences are inside the round-to-round spread;
the patch adds no measurable decode time on 16-bit or 24-bit files.

Failing results from the 0.6.1 run:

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

## Applied prototype patch

The [prototype patch](symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly.patch) applies to Symphonia `main` at
`a0fded45fa47152393f544ce1a65fa56c9b3a46a` and changes only `symphonia-bundle-flac/src/decoder.rs`.
It:

- adds a `FlacSample` trait implemented for `i32` and `i64` and makes the subframe decoders generic over it;
- decodes the side subframe of a 32-bit stream into an `i64` scratch buffer
  with `read_bits_leq64` and `sign_extend_leq64_to_i64`;
- restores left and right from the 33-bit side samples in `i64`,
  including the mid-side `(2*mid | parity) +/- side` combination;
- makes the `i32` LPC addition use `wrapping_add` like the fixed predictor.

Tradeoffs:
the 64-bit side buffer is allocated for each affected frame;
only 32-bit stereo side subframes take the wider path,
and 16-bit and 24-bit decode speed stayed inside run-to-run noise.
The patch is not applied to the player or to a fork in this task;
it is a prototype for upstream issue #585 and pull request #587.

## Verified workarounds

### Decode with the reference FLAC tool or FFmpeg

```sh
# decode either testbench file to WAV with the reference decoder
flac -d -f -s -o out.wav "05 - 32bps audio.flac"
flac -d -f -s -o out.wav "06 - samplerate 768kHz.flac"
# or with FFmpeg
ffmpeg -y -hide_banner -loglevel error -i in.flac -map 0:a:0 out.wav
```

Both workarounds decode the whole file losslessly.
Tradeoffs:
the player brings no FLAC decoder of its own,
so the 768 kHz file needs the installed-FFmpeg fallback already described by D190,
and the planning page lists 32-bit FLAC on the player's list keyed by the
file's own format FLAC and 32 bits per sample,
not by an error answer.
A player check of `bits_per_sample == 32` before decoding is a player change
and is not made in this task.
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
  the same wrong samples appear on `a0fded45`.
- Relying on `flac -t` alone for the 32-bit file:
  the file is valid and the failure is in decoded arithmetic;
  the player's default `AudioDecoderOptions` also leave checksum verification off.
- Patching only `decorrelate_mid_side` to `i64`:
  the invented fixture becomes exact,
  but `uncommon/05` still has 303,405 wrong samples from the 33-bit side channel.
- Blaming the `i32` LPC or fixed predictor additions:
  the patched decoder keeps those predictors in `i32` for non-side channels
  and becomes bit-exact,
  and a loud independent 32-bit file matched the reference before and after.

## Upstream filing decision

`.out-of-scope/` has no exemption for Symphonia or FLAC
(checked 2026-12-26 in this worktree).

Duplicate search on 2026-12-26 and 2026-12-27:

- `gh search issues --repo pdeljanov/Symphonia "sample rate 768"` and `"768"` found issue #595,
  `FLAC: STREAMINFO sample rates above 655350 Hz are rejected ("stream sample rate out of bounds")`,
  closed on 2026-11-08 and fixed on `main`.
- `gh search issues --repo pdeljanov/Symphonia "32 bit FLAC"` found issue #386,
  `32 bit FLAC UnexpectedEof 0.6-dev branch`,
  closed.
  That report was a probe `UnexpectedEof` on another 32-bit file,
  not wrong decoded samples.
- `gh api repos/pdeljanov/Symphonia/issues/585` found open issue #585,
  `flac: 32-bit stereo streams decode incorrectly (33-bit Side channel truncated to i32)`,
  opened 2026-10-13,
  and open pull request #587,
  `flac: Support 33-bit side channels in 32-bit stereo streams`,
  opened 2026-10-13.
  Pull request #587 makes subframe decoders generic over a sample trait,
  decodes the side channel in `i64`,
  and wraps the `i32` LPC predictor.
- `gh search issues --repo pdeljanov/Symphonia "32-bit stereo FLAC"` found open issue #692,
  `flac: 32-bit mid/side stereo decodes to wrong samples`,
  opened 2026-12-22,
  with a 32-bit mid-side sine reproduction and no comments.

The six-constraint check stops at constraint 4:
`CONTRIBUTING.md` in the v0.6.1 tree forbids AI-written issue and PR comments
([CONTRIBUTING.md on v0.6.1][contributing]).
This agent files nothing and makes no new repository.

Written by Claude:
the owner files issues personally.
A 32-bit FLAC issue is worth filing;
open issue #692 already reports the mid/side wrong samples,
and #585 with pull request #587 covers 32-bit stereo side channels,
so the owner can add these facts to #692 or #585 rather than open a duplicate.
The 768 kHz case is already fixed on main and not worth filing.
The ContentEncodings page records lzo1x and the FLAC channel-layout file as
worth an additive comment by the owner on issue #678.
No new repository is made.

Facts for the owner if they add anything to #692 or #585:

- Two independent faults exist on `main` at `a0fded45`:
  the `i32` mid-side combine in `decorrelate_mid_side` at `decoder.rs:71-74`,
  and the 33-bit side channel decoded into `i32` through `read_bits_leq32`.
- `uncommon/05 - 32bps audio.flac` from `ietf-wg-cellar/flac-test-files`
  has 303,502 of 1,031,154 interleaved samples wrong;
  97 differ by exactly 2^31.
  Fixing only the mid-side combine leaves 303,405 wrong samples.
  Fixing the side channel and the combine makes the file bit-exact.
- The fixture named `symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly-loud-32bit-mid-side.flac`
  has 6,334 of 10,584 samples wrong,
  every one by exactly 2^31;
  the mid-side-only patch makes it bit-exact.
- Debug builds panic:
  `decoder.rs:74` on the invented fixture,
  and `bit.rs:569` `assertion failed: bit_width <= u32::BITS` on `uncommon/05`.
- The prototype patch `symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly.patch`
  keeps `i32` predictors for non-side channels and wraps only the `i32` LPC addition;
  it is bit-exact on both files,
  passes `cargo test --workspace` and `cargo fmt --all -- --check`,
  and leaves all 72 other matching FLAC testbench files unchanged.
- 16-bit and 24-bit decode speed ratios against an unpatched control were 0.986 and 1.009 in alternating rounds,
  inside the run-to-run spread.

[contributing]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/CONTRIBUTING.md?plain=1#L63-L76
[rfc9639-intro]: https://www.rfc-editor.org/rfc/rfc9639.html#section-1
[rfc9639-streaminfo]: https://www.rfc-editor.org/rfc/rfc9639.html#section-8.2
[rfc9639-decorrelation]: https://www.rfc-editor.org/rfc/rfc9639.html#section-4.2
[rfc9639-side-bitdepth]: https://www.rfc-editor.org/rfc/rfc9639.html#section-9.2.3
[rfc9639-bitdepth]: https://www.rfc-editor.org/rfc/rfc9639.html#section-9.1.4
[rfc9639-numerics]: https://www.rfc-editor.org/rfc/rfc9639.html#appendix-A.1
[flac-rate-061]: https://github.com/pdeljanov/Symphonia/blob/ee35874b571a35a9a6e15d3bc9a3aaf8f11fbeee/symphonia-common/src/xiph/audio/flac/mod.rs#L147-L151
[flac-decorrelate-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-bundle-flac/src/decoder.rs#L71-L74
[flac-side-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-bundle-flac/src/decoder.rs#L201-L215
[flac-read-subframe-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-bundle-flac/src/decoder.rs#L341-L342
[bit-read-bits-main]: https://github.com/pdeljanov/Symphonia/blob/a0fded45fa47152393f544ce1a65fa56c9b3a46a/symphonia-core/src/io/bit.rs#L566-L589
