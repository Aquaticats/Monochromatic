# What replacing Symphonia would cost Music Player

## Maintenance and replacement work, 2026-12-31T04:42:37-05:00

The owner asked “What if we want to replace Symphonia too?
The upstream maintainence situation is concerning.”
Codex checked the fork,
both apps,
the shared packages and upstream activity.
This estimates work.
No replacement library was selected and no implementation change was approved.

**Removing all Symphonia code while keeping FFmpeg out of playback would take an estimated 6 to 12 engineer-months**
if existing Rust components cover every required format.
Writing those readers and decoders ourselves would be roughly **3 to 6 engineer-years**.
Control over when we ship a fix is already ours through the fork.

The estimates keep the existing C `libopus` decoder and its Rust bindings.
They include supplying its packets and correct timing without Symphonia.
They also keep the optional `ffprobe` lookup for otherwise unreadable files.
Replacing that lookup or requiring every decoder to be Rust adds separate work.
These are estimates of labour for feature parity at a fixed point.
No end-to-end migration or subsequent maintenance rate has been measured.

## What the maintenance record shows

The maintainer [asked for co-maintainers](https://github.com/pdeljanov/Symphonia/issues/203) in 2023.
[On 2026-11-28](https://github.com/pdeljanov/Symphonia/pull/635#issuecomment-7232487759)
he explained that he reviews changes against the standard and tests good and broken files by hand when possible.
He favoured maintaining new components separately until they mature and made no commitment to HE-AAC.
[The HE-AAC proposal](https://github.com/pdeljanov/Symphonia/pull/473) was open at the check.

I checked GitHub with `gh api` on 2026-12-31 and compared the result with the local Git history.

- The 2026 history through the December 5 tip of `main` had 128 commits.
  Philip Deljanov authored 90.
  I counted the author names in the commits endpoint and in `git log` over the same UTC dates.
- GitHub's `mergedBy` field attributed all 30 pull requests merged into `main` in 2026 to `pdeljanov`.
  The median time from opening to merge was 15.2 days.
  [The Ogg seek fix](https://github.com/pdeljanov/Symphonia/pull/548) took 114.7 days.
  The median excludes everything still open.
- Of 78 open non-draft pull requests targeting `main`,
  11 were at least 90 days old and 69 had no formal GitHub review.
  A review count misses comments,
  private discussions and manual testing.
  Even 22 of the 30 merged requests had no formal review.
  I paginated both states of `repos/pdeljanov/Symphonia/pulls`,
  filtered by base,
  state and dates and queried GraphQL for reviews and merge accounts.
  The counts exclude branches such as `rel-0.5` and `dev-0.6`.
- I also checked the ten most recently updated issues and ten most recently updated pull requests.
  The 2026 comments endpoint showed one owner comment among those issues and none among those requests.
  The visible closures in that sample were by the submitters.
  Seven of those ten requests were closed by the same submitter,
  so that sample is particularly unrepresentative.

This is active development with concentrated merge responsibility.
The [August release](https://github.com/pdeljanov/Symphonia/releases/tag/v0.6.1)
lacks [15 subsequent commits](https://github.com/pdeljanov/Symphonia/compare/v0.6.1...a0fded45fa47).
The player's pinned fork includes them all.

## What the fork buys

The [desktop](../../package/music-player/desktop-app/Cargo.toml) and
[Android](../../package/music-player/android-app/rust/Cargo.toml) manifests pin our fork.
[The comparison](https://github.com/Aquaticat/Symphonia/compare/a0fded45fa47...bf59f2eeb47f)
and `git rev-list --left-right --count a0fded45fa...bf59f2e` give zero upstream-only and 101 fork-only commits.
That includes merges,
formatting and test changes.
[The scheduled workflow][sync] tests and pushes when it finds new commits.
The December 29,
30 and [31](https://github.com/Aquaticat/Symphonia/actions/runs/52900853128) runs skipped both steps
according to each run's jobs endpoint.
They have yet to demonstrate a merge of a new upstream change.

[sync]:
  https://github.com/Aquaticat/Symphonia/blob/bf59f2e/.github/workflows/take-in-the-makers-newest-commits.yml#L28-L47

The fork can ship a local fix even if upstream never takes it.
It still leaves us responsible for unmerged fixes,
reviewing incoming changes and regression testing.
A rewrite brings the same responsibility for every line we replace.
If reliability is the objective,
the first useful investment is portable tests against player behaviour.
Those tests remain useful even if the fork stays.

## What has to move

In the pinned checkout,
Tokei 15 counted 48,002 Rust code lines in the `src/` trees of the 16 Symphonia packages in each app's `Cargo.lock`.
The count includes tests inside those trees,
tables and optional paths.
It excludes separate test trees.
Code size is a measure of scope only.

- The dedicated codec crates and FLAC and MP3 bundles account for 11,802 lines.
  The bundles include some format handling.
- Container readers account for 18,097.
- Core,
  common code,
  metadata and the top-level crate account for 18,103.

I searched tracked Rust files under each package's `src/` for `symphonia::` outside lines starting with `//`.
This found 58 files across the packages,
with 20 in desktop,
16 in Android,
3 in the true-peak package and 19 in File details.
That includes tests and misses callers behind re-exports.

- The [desktop source](../../package/music-player/desktop-app/src/decode.rs) and
  [Android source](../../package/music-player/android-app/rust/src/decode.rs)
  already deliver interleaved samples and accept seeks.
  Keep those interfaces stable while changing the reader.
  The [meter](../../package/music-player/truepeak-core/src/source.rs) can stay.
- Preserve the [desktop opening behaviour](../../package/music-player/desktop-app/src/decode_recognise.rs),
  [Android reads](../../package/music-player/android-app/rust/src/read_ahead_source.rs)
  and [picture limits and timing](../../package/music-player/truepeak-core/src/held_container.rs).
  An input can be arriving slowly or disappear while playing.
- Preserve [File details](../../package/audio-file-facts/core-rust/src/reading.rs),
  including raw tags,
  artwork descriptions and chapters.
  [The peak cache](../../package/music-player/truepeak-core/src/decoder_lock_hash.rs)
  must notice changes to every replacement decoder.
  The [player decisions](../../package/music-player/design/decisions.md) cover these behaviours.
- The [HE-AAC probe](what-it-would-take-to-rewrite-ffmpeg-in-rust.md#what-worked) kept Symphonia's MP4 reader.
  [The decoder itself](https://github.com/StayBlue/aac-decoder/blob/feca20a07ce9/README.md#usage)
  accepts raw packets from another reader.
  The probe established no replacement for finding those packets,
  seeking or trimming them.

## How the estimates were built

For integration with existing Rust libraries I would allocate engineering time as follows.

- 4 to 8 weeks for both apps' input and output interfaces and portable comparison tests.
- 8 to 16 weeks for container selection,
  packet timing,
  gapless trimming,
  seeking and recovery.
- 6 to 12 weeks for codec integration,
  including HE-AAC and keeping Opus working.
- 3 to 6 weeks for File details,
  metadata and peak cache changes.
- 4 to 8 weeks for compatibility tests on real files and all target systems and removing the old paths.

That totals 25 to 50 engineer-weeks.
A missing format,
unsuitable licence or decoder that cannot handle the player's input model could increase this.
I have not run these checks on a full replacement stack.
The [previous FFmpeg experiment](the-player-with-ffmpeg-next-in-place-of-symphonia-size-and-speed.md)
measured a different scope that retains FFmpeg's C implementation.

For an independent implementation I would allocate 12 to 24 engineer-months each to codecs and container readers,
6 to 12 to common interfaces and metadata and 6 to 12 to integration and verification.
The ranges reflect engineering judgement.
They exclude unrelated Symphonia formats,
general public API compatibility and ongoing maintenance.

## The first useful comparison

Start with Matroska and WebM carrying Opus.
Keep the same Opus decoder on both sides to isolate the reader.
Compare playback from the start with playback after a seek,
the first and last samples,
the peak and File details.
Test inputs with missing durations and an index pointing inside a cluster.
A player-level test must be able to expose the old errors before it can establish parity.

The [real-library comparison][audit]
found wrong times after seeking in five of six files.
The fork brought all twelve jumps within one millisecond.
A diff of Rust files between the checked revisions added 110 `#[test]` lines,
including 67 in Matroska and 23 in MP4.
These are test declarations,
not evidence of a fresh run.
Port their expectations to the player boundary where practical.
If the first comparison passes,
repeat for MP4 with HE-AAC to cover the separate decoder and trimming risks.

[audit]: ../audit/music-player-songs-of-a-real-library-decoded-like-ffmpeg-2026-12-28.md#two-faults-this-found
