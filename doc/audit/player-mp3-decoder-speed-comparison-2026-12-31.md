# The MP3 decoder's speed after its split, measured in turns

Status:
**unapproved and non-final**.
Written by Claude on 2026-12-31.
No owner acceptance,
rejection or edit is recorded.
The branch is `perf/audio-decode-mp3-as-fast-as-before-it-was-split-and-explained`.

## Question and arms

The owner's speed requirement is D203:
everything must match or beat what the player had before.
On 2026-12-31 the owner clarified that "fast enough is only vs symphonia on the same device".
One program therefore takes turns between three arms on one device:

- Symphonia as the previous player used it,
  probing and decoding with the fork named in
  `package/audio-decode/core-rust.bench/Cargo.toml`.
- The MP3 package as it stood at commit `8595c36979b`,
  with its original source and only the crate name changed.
- The MP3 package at `main`,
  copied from the worktree at build time.

Each arm gets a small `bench_parts.rs` module that calls the package's own private stages
where the stage was a closure or array builder before the split.
The program and the copy of the old package stood beside this record at commit `cc1da3b293ab`,
in `doc/audit/player-mp3-decoder-speed-comparison-2026-12-31/`,
and were taken out again after the runs,
because a second decoder in the tree would be found and read as the one in use.
"How to measure again" fetches them from there.
The old copy was made with:

```sh
# in the repository root
git archive 8595c36979b package/audio-decode/mp3/src | tar -x --strip-components=3 \
  -C doc/audit/player-mp3-decoder-speed-comparison-2026-12-31/old-decoder
printf '\n/// Exposes decoder pieces the speed audit times alone.\npub mod bench_parts;\n' \
  >> doc/audit/player-mp3-decoder-speed-comparison-2026-12-31/old-decoder/src/lib.rs
```

The program runs every case with a warm-up,
then 27 rounds.
In each file case a round takes six turns rotated through round order:
Symphonia,
old,
main,
main,
old,
Symphonia.
Each part case takes four rotated turns:
old,
main,
main,
old.
A turn repeats the operation for about ten milliseconds.
The reported figure is the median turn time of the arm divided by the median turn time of the
control,
over all turns of all rounds.
Values below one mean the first arm is faster.
All samples of old and main matched to the bit in every case,
checked with an FNV hash of
every float's bits;
the output says `same-bits` for every case in every log below.

## Unchanged-code spread first

Two spreads were measured before judging old against main.

- The same compiled old package in both the old and main arms (`--self`):
  every file ratio on ARM was 0.9979 to 1.0004,
  and every part ratio was 0.9997 to 1.0002.
  On x86 every part ratio was 0.996 to 1.004.
- The unchanged old source compiled as two separate crates with different crate names,
  which is what the old and main arms are:
  on ARM the file ratio was 1.0095 to 1.0500 and parts ranged 0.9816 to 1.0718.
  On x86 the file ratio was 0.9951 to 1.0250 and parts ranged 0.9783 to 1.2715.

The second spread shows that a few percent per-stage difference between separately built crates
is ordinary layout and code generation variation,
not necessarily a source change.

## Measured hardware

Three devices were measured.

- x86:
  a rented Beam 4 vCPU,
  8 GiB spot machine (model not recorded).
- ARM:
  a rented Google Cloud `n4a-highcpu-2`,
  2 vCPU,
  4 GiB ARM64 Linux spot machine.
- Android:
  a Samsung Galaxy Tab S4 with a Snapdragon 835 and Android 17,
  measured on 2026-12-31T21:01:38-05:00,
  once held on the four fast cores (`taskset f0`,
  up to 2.36 GHz)
  and once on the four slow ones (`taskset 0f`,
  up to 1.90 GHz).
  The battery stood at 27 percent on its charger and stayed at 33 °C.

No time in milliseconds is a limit.
The program for the phone is built for `aarch64-linux-android` API 26 (Android 8.0) with default
target features,
plain NEON and runtime-checked outline atomics;
disassembly contains no unconditional dot-product,
half-float or LSE atomic instruction.

## Results: main against Symphonia

Every one of the eighteen file cases passed on all three devices.
On the Snapdragon 835 the time of `main` divided by that of Symphonia was 0.0382 to 0.6913 on the fast cores
and 0.0418 to 0.7152 on the slow ones:

- whole playback:
  0.4726 to 0.6913 fast,
  0.5024 to 0.7152 slow.
- first block:
  0.1547 to 0.5735 fast,
  0.1796 to 0.6441 slow.
- seek:
  0.0382 to 0.2918 fast,
  0.0418 to 0.3298 slow.

The file cases are the six fixture files `tone.mp3`,
`seek.mp3`,
`seek-8khz.mp3`,
`tone.mp2`,
`seek.mp2` and `slope.mp1`,
each for whole playback,
first block and seek.
`tone.mp3` carries plain stereo,
joint stereo,
long blocks,
start blocks and short blocks;
the other files cover MPEG-2 and MPEG-2.5 mono and Layers I and II.

- x86 main divided by Symphonia ranged from 0.0865 to 0.5953.
- ARM main divided by Symphonia ranged from 0.0297 to 0.6475 on the first run and stayed in the
  same range on a repeat.
- x86 old divided by Symphonia ranged from 0.0864 to 0.5958.
- ARM old divided by Symphonia ranged from 0.0304 to 0.6557.
- The spread between the two Symphonia halves of each round was at most 1.034 on x86 and 1.002 on
  ARM.

Examples from the x86 log:

- `tone.mp3` whole:
  main 0.4234,
  old 0.4283.
- `tone.mp3` first:
  main 0.2107,
  old 0.2180.
- `tone.mp3` seek:
  main 0.1757,
  old 0.1792.
- `slope.mp1` whole:
  main 0.5221,
  old 0.5224.
- `slope.mp1` first:
  main 0.2888,
  old 0.2890.
- `slope.mp1` seek:
  main 0.0376,
  old 0.0375.

Examples from the ARM log:

- `tone.mp3` whole:
  main 0.4299,
  old 0.4336.
- `tone.mp3` first:
  main 0.2038,
  old 0.2104.
- `tone.mp3` seek:
  main 0.1810,
  old 0.1829.
- `slope.mp1` whole:
  main 0.4225,
  old 0.4327.
- `slope.mp1` first:
  main 0.2623,
  old 0.2686.
- `slope.mp1` seek:
  main 0.0297,
  old 0.0304.

## Results: before against after the split

On ARM every file ratio main divided by old was 0.9641 to 0.9960 on the first run and repeated in
the same range:
main was not slower than the old package on any file operation.
On x86 every MP3 file case was 0.9434 to 1.0010,
every MP2 case was 0.9968 to 1.0055,
and the three MP1 cases were 1.0276 to 1.0302 (main slower by about three percent),
still 0.0386 to 0.5395 of Symphonia time.

On the Snapdragon 835 the ratio was 0.9735 to 1.0118 on the fast cores and 0.9644 to 1.0144 on the slow ones,
within what two builds of unchanged source differ by.

The stage parts measured against the same old package on ARM showed:

- `huffman-long` 1.0292 and `huffman-short` 1.0293.
- `short-runs` 1.0342.
- `requantize-long` 0.9613 and `requantize-coded-long` 0.9621 (main faster).
- `stereo` cases 0.9982 to 0.9984.
- `antialias-long` 1.0045.
- `imdct-long` 0.9774 and `imdct-short` 0.9946.
- `granule-stereo-long` 1.0363 and `granule-stereo-short` 1.0444.
- `granule-mono` 1.0220 and `granule-twins` 1.0138.
- `polyphase-mono` 0.9724 and `polyphase-stereo` 0.9824.
- `layer1-synthesis` 0.9875.

On x86 the stage parts showed `requantize-short` 1.0410,
`stereo` cases 1.0164 to 1.0196,
`granule-stereo` cases 1.0122 to 1.0168,
`imdct` cases 0.9802 to 0.9822,
`huffman-short` 0.9308,
and the remaining parts between 0.9876 and 1.0067.

Those few-percent stage swings are smaller than the spread of the unchanged code between two builds,
they change sign between x86 and ARM,
and no file operation or phone-visible judgement failed against Symphonia.
No decoder source was therefore changed and no speed test was added for a change that was not made.

## The stored-sample conversion finding

The review's finding that a loop written for the closure rule made the conversion of stored samples
many times slower is already mended on `main`.
It was the PCM conversion in `package/audio-decode/core-rust/src/pcm.rs`,
mended by `f4ccab609f1`,
which is an ancestor of `main`.
The gate `uncompressed_pcm_conversion_stays_near_a_result_copy` in
`package/audio-decode/core-rust.bench/src/pcm_speed_tests.rs`
already covers it on `main`.
The MP3 package was left unchanged for that finding,
as `package/audio-decode` is also worked on
by another session.

## How to measure again

Copy the two decoder sources beside a build directory.
The new decoder is the worktree package with the audit's `bench_parts` module appended.

```sh
# run from the repository root; d is a scratch folder of your own
d=$HOME/temp/agent/mp3-speed-comparison
mkdir -p "$d/harness" "$d/new_decoder"
git archive cc1da3b293ab doc/audit/player-mp3-decoder-speed-comparison-2026-12-31 | tar -x --strip-components=3 -C "$d"
cp -r "$d/program/." "$d/harness/"
cp -r "$d/old-decoder" "$d/old_decoder"
cp -r package/audio-decode/mp3/src "$d/new_decoder/src"
cp "$d/harness/new-decoder.toml" "$d/new_decoder/Cargo.toml"
printf '\n/// Exposes decoder pieces the speed audit times alone.\npub mod bench_parts;\n' \
  >> "$d/new_decoder/src/lib.rs"
cp "$d/harness/bench_parts.rs" "$d/new_decoder/src/bench_parts.rs"
cd "$d/harness"
cargo build --release
fixture=<the checkout>/package/music-player/desktop-app/fixture
./target/release/mp3-decoder-speed-compare --self \
  "$fixture/tone.mp3" "$fixture/seek.mp3" "$fixture/seek-8khz.mp3" \
  "$fixture/tone.mp2" "$fixture/seek.mp2" "$fixture/slope.mp1"
./target/release/mp3-decoder-speed-compare \
  "$fixture/tone.mp3" "$fixture/seek.mp3" "$fixture/seek-8khz.mp3" \
  "$fixture/tone.mp2" "$fixture/seek.mp2" "$fixture/slope.mp1"
```

For ARM Linux cross compilation with Zig:

```sh
# Zig cc wrapper: zig cc -target aarch64-linux-gnu "$@"
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=<zig-cc-wrapper> \
  cargo build --release --target aarch64-unknown-linux-gnu
```

For the Android phone bundle:

```sh
ndk=<Android NDK>
CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android26-clang" \
CC_aarch64_linux_android="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android26-clang" \
  cargo build --release --target aarch64-linux-android
```

Put the built `mp3-decoder-speed-compare` binary beside the six fixture files and this one
command line in `run.txt`:

```txt
./mp3-decoder-speed-compare tone.mp3 seek.mp3 seek-8khz.mp3 tone.mp2 seek.mp2 slope.mp1
```
