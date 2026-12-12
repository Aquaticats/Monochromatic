# Music player 0.1.15 logs each Symphonia 0.6.1 Ogg/Opus stream during a cold scan

Diagnosis verified with the installed desktop release on 2026-12-11.
Owner review is open.

## Symptom

Opening a Source Root with uncached Opus tracks can fill the terminal with pairs of `INFO` records
from `symphonia_format_ogg::demuxer`.
Each pair reports successful stream setup.

```text
INFO symphonia_format_ogg::demuxer: starting new physical stream
INFO symphonia_format_ogg::demuxer: selected opus mapper for stream with serial=0x1b45bc37
```

## Root cause

The player publishes durations before it starts the true-peak workers.
`package/music-player/desktop-app/src/measure_peek.rs:76` uses the cached duration when available.
Otherwise it opens a reader through `package/music-player/desktop-app/src/duration_probe.rs:61`
and returns the first audio track's duration.

```rust
// package/music-player/desktop-app/src/duration_probe.rs
    let format = match symphonia::default::get_probe().probe(
        &hint,
        stream,
        FormatOptions::default(),
        MetadataOptions::default(),
    ) {
```

The background sweep also opens a reader for tracks without an exact peak measurement.
`package/music-player/desktop-app/src/measure.rs:631` calls `resolve_full`.
`package/music-player/desktop-app/src/truepeak.rs:413` opens the source before scanning it.

```rust
// package/music-player/desktop-app/src/truepeak.rs
    let mut source = open_adapter(path)?;
    return resolve_full_scan(&default_policy(), &mut source);
```

Symphonia initializes its Ogg reader on both opens.
The stream and mapper messages are `info!` calls in
`symphonia-format-ogg/src/demuxer.rs:316` and `:336`.
The same reader also calls `probe_stream_end`
for seekable input with a known length at `:403`.
[Symphonia 0.6.1 source][demuxer]

```rust
// symphonia-format-ogg/src/demuxer.rs
        info!("starting new physical stream");
```

```rust
// symphonia-format-ogg/src/demuxer.rs
                    info!(
                        "selected {} mapper for stream with serial={:#x}",
                        mapper.name(),
                        header.serial
                    );
```

`package/music-player/desktop-app/src/logging.rs:88` defaults to `info`.
The `try_init` call at `:222` installs the `log` bridge used by Symphonia.

```rust
// package/music-player/desktop-app/src/logging.rs
pub const DEFAULT_LEVEL: &str = "info";
```

```rust
// package/music-player/desktop-app/src/logging.rs
    return subscriber.try_init().is_ok();
```

## Verification

The installed `music-player 0.1.15` matched `target/release/music-player` in the desktop package.
`package/music-player/desktop-app/Cargo.lock` resolves `symphonia-format-ogg` to `0.6.1`.
In an isolated Wayland session with a fresh player cache,
the bundled `tone.opus` produced two pairs.
Adding `offset.opus` produced four pairs with two distinct stream serials.
One pair per file appeared
before the warming sweep started and one per file while it ran.
The `tone.wav` control produced zero Ogg messages.
Both sweeps finished with playback paused.

Run from the repository root.
The following launch uses a disposable player home and stops after the observation window.
The expected `timeout` exit status is `124`.

```bash
# Repository root. Requires the installed music player and nested Wayland session.
mkdir --parents "$HOME/temp/agent"
chmod 700 "$HOME/temp/agent"
ogg_repro=$(mktemp --directory --tmpdir="$HOME/temp/agent" music-player-ogg-XXXXXXXX)
mkdir --parents "$ogg_repro"/{home,config,cache,data,state,audio,tracks}
cp package/music-player/desktop-app/fixture/{tone,offset}.opus "$ogg_repro/tracks/"
env HOME="$ogg_repro/home" XDG_CONFIG_HOME="$ogg_repro/config" \
  XDG_CACHE_HOME="$ogg_repro/cache" XDG_DATA_HOME="$ogg_repro/data" XDG_STATE_HOME="$ogg_repro/state" \
  PIPEWIRE_RUNTIME_DIR="$ogg_repro/audio" SLINT_BACKEND=software NO_COLOR=1 RUST_LOG=info \
  timeout --signal=TERM --kill-after=2s 5s \
  monochromatic-nested-wayland-session --headless --gpu auto --size 640x480 --launcher-log -- \
  "$HOME/.local/bin/music-player" "$ogg_repro/tracks" >"$ogg_repro/player.log" 2>&1
rg 'starting new physical stream|selected opus mapper|warming sweep finished' "$ogg_repro/player.log"
```

A separate file-specific `strace` on a generated 90-second Opus track confirmed two successful `openat` calls.
Both readers sought to the same position near the end of the file and back to the same opening page.
The duration reader received 128,955 bytes in 18 reads.
The scan worker subsequently recorded `measured; upsert queued`.
Reopening with that exact cache entry produced zero opens of the audio file during the observed scans.
Read counts describe bytes delivered to the player,
including cached and repeated reads.
Timing gains remain unmeasured.

## Verified workaround

Launch with `RUST_LOG=info,symphonia_format_ogg::demuxer=warn music-player`.
This hides Ogg demuxer messages below `WARN` and keeps other `INFO` output.
The two-track run logged zero Ogg
messages and still reported sweep completion.
Using `symphonia_format_ogg::demuxer=info` brought back all four pairs.

## What remains open

The log filter changes output only.
The duplicate reader initialization is a candidate for reuse on cold scans.
The duration result would still need to reach the queue before the corresponding peak scan completes.
An experiment can pass initialized readers to the peak workers in bounded batches and compare
first visible durations,
sweep completion,
file descriptors,
and memory against the current scan.
Cache hits already bypass both opens in the observed warm run.

## Upstream filing decision

- Responsibility.
  Symphonia emits successful stream setup at `INFO` and the desktop player chooses to forward it.
- Feasibility.
  A level change is possible,
  and the consumer filter already controls the visible behavior.
- Supported use.
  The input is an ordinary Ogg/Opus file and the reader initialized successfully.
- Contribution policy.
  Unreviewed because the investigation identified a consumer-side logging choice.
- Maintainer interest.
  No matching issue surfaced in the upstream exact-message search.
  Maintainer intent is unknown.
- Prototype.
  The consumer filter was verified.
  An upstream patch and clean-runner workflow were outside the diagnosis.

The upstream tracker search for `"starting new physical stream" OR "selected opus mapper"` returned no issues.
The local filing-scope search found no Symphonia or Ogg entry.
There is no issue draft.

[demuxer]: https://docs.rs/crate/symphonia-format-ogg/0.6.1/source/src/demuxer.rs#:~:text=starting%20new%20physical%20stream
