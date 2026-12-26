# The three long release builds on 16x32 Namespace machines (measured 2026-12-26)

Answered by the release of 0.2.0 on the same day (**Written by Claude**):
nothing moves for now.
In run 51951776237 the Windows x64 job took 39.9 minutes on GitHub,
since the mends of [the second Windows build](music-player-windows-second-build-measured-2026-12-26.md),
and no longer sets the length of a release:
Linux x64 took 49.9 and Linux ARM64 40.5.

Proposal only:
`.github/workflows/music-player-release.yml` is unchanged.
Where a published file is built is the project owner's decision (D186 in `package/music-player/design/decisions.md`).
The record of the grouping and the caches is `doc/decision/music-player-releases.md`.

## What was tried

A temporary workflow on branch `ci/music-player-the-long-release-builds-on-bigger-namespace-machines` ran the three long desktop jobs on 16-processor,
32 GB Namespace machines as a dry run,
with the release's composite actions and inputs:

- `nscloud-windows-2022-amd64-16x32`:
  Windows x64,
  MSVC then MinGW.
- `nscloud-ubuntu-24.04-amd64-16x32-with-features` with `container.privileged=true`:
  Linux x64 glibc then Alpine in containers.
- `nscloud-ubuntu-24.04-arm64-16x32-with-features` with `container.privileged=true`:
  Linux ARM64 glibc then Alpine.

Runs:
`51946474518`,
`51947662021`,
`51949749446`,
`51950515780` (the last two still in progress when this record was written).
Machines came in 10 to 23 seconds after the run started.
Caches missed because the cache key now names the machine's runner label (landed on main in commit `c5a598f52bb` for macOS and extended here for the desktop,
Windows test and Alpine keys;
a Namespace entry never reaches a GitHub runner or the reverse).

## Measured steps beside GitHub's (run 51931393706, 2026-12-26)

Figures are action-step minutes from the job logs.

- Windows x64 (`nscloud-windows-2022-amd64-16x32`,
  run `51947662021`):
  MSVC step 9.08 minutes (test suite 2.44,
  release compile 3.51) against GitHub's 19.73 (suite 8.79,
  release compile 5.40).
  GitHub's MSVC cache was an exact hit;
  Namespace's was cold.
  The MinGW step failed in its suite at 5.71 minutes;
  its release compile was not reached.
  With GitHub's same-day cache hits,
  the job's total of 49.35 minutes would be about 15 to 20 minutes if the MinGW release compile takes what MSVC's did.
- Linux x64 (`nscloud-ubuntu-24.04-amd64-16x32`,
  runs `51947662021`,
  `51949749446`):
  glibc release build 4.16 minutes against GitHub's 4.93 (release compile 4m55s).
  The Alpine step failed before any build:
  see below.
- Linux ARM64 (`nscloud-ubuntu-24.04-arm64-16x32`,
  run `51947662021`):
  glibc release build 12.19 minutes against GitHub's 5.73.
  The ARM64 Namespace machine (AmpereOne) is slower per core for this build,
  so 16 processors did not help;
  the Alpine step failed the same way as on x64.

## What did not work

- Alpine in containers:
  the plain Namespace Ubuntu image has no systemd and no podman;
  a step installed podman,
  crun,
  fuse-overlayfs and passt.
  Without `container.privileged=true` rootless crun could not mount `/proc` (run `51946474518`:
  `mount proc to proc: Operation not permitted`).
  With the privileged label the image built once on Windows-free hardware,
  then podman asked for `slirp4netns`;
  with it,
  slirp4netns could not open `/dev/net/tun` (`Permission denied`,
  runs `51949749446`).
  The last trial run adds a step that makes `/dev/net/tun` writable;
  its result was not in before this record was written.
  The Alpine build image's own actions also pin `BUILD_CPUS=4` and a 400000 quota,
  so even on 16 processors Alpine runs on four CPUs unless that changes.
- Windows Server 2022 instead of 2025:
  `controller_drive_leaving_tests.rs` failed with Access is denied when renaming the fixture folder on Windows Server 2022 (a race with the asynchronous folder unwatch;
  also on main and mended there as `rename_once_it_is_let_go`).
  No `windows-2025` label exists in Namespace (`nsc github base-image describe windows-2025` finds none;
  only `windows-2022`),
  so a Windows job there is Server 2022 Standard.
  What that can change:
  the mended rename retry runs on both,
  tool versions differ (CMake 3.31 vs 4.4,
  GCC 14.2 vs 15.2,
  Visual Studio Build Tools 2022 vs 2026) and no 2025 image is documented.
- ARM64 Ubuntu image had `liboss4-salsa-asound2`,
  which conflicts with `libasound2`;
  a step removing it let the glibc build run.

## What does not get faster with more processors

**Written by Claude:**
- The final crate with fat LTO and link is largely one thread's work:
  on Windows MSVC it was about 30% of the job's release compile on GitHub and still 3.51 minutes of the 9.08 Namespace step.
  16 cores cut the 395 dependency crates and the suite,
  not LTO.
- The suite's tail is set by a few thread-reserving and long tests (the four scale tests and the two picker-cost tests in `.config/nextest.toml`);
  the 16-core suite fell from 8.79 to 2.44 minutes,
  close to the longest single test's own wall time.
  An 8x16 machine should give most of the suite gain;
  16x32 buys little there.
- Alpine containers are capped at 4 CPUs by the workflow's `BUILD_CPUS` and `BUILD_CPU_QUOTA`,
  so a bigger machine changes nothing until those bounds change.
- ARM64 single-core speed was the limit:
  the glibc build went from 5.73 to 12.19 minutes,
  so a larger ARM64 shape is not the lever.

## What one release would take and cost

**Written by Claude:**
A release waits for the longest of three chains,
and they are close together
(GitHub's minutes of run 51931393706,
split by `duration_ms` of the job logs):

- Windows x64,
  49 minutes:
  tests 13.4 and release build 5.4 for MSVC,
  tests 13.4 and release build 13.9 for MinGW.
- Linux ARM64,
  42 minutes:
  release build 5.7,
  Alpine's tests 9.6 and Alpine's release build 19.8,
  which starts without a cache on purpose.
- The release's own tests and the Android build after them:
  19 and 22 minutes at most,
  so 41 (the workflow's own figures beside the job `build-android`).

So Windows x64 on Namespace alone makes a release 7 minutes shorter,
from 49 to 42,
and no more:
Linux ARM64 is next.
Under 41 a release comes only when all three get shorter.
Units:
16x32 is 16 Linux units a minute,
Windows 32;
8x16 is 8 and 16.
Windows at 16x32 for 20 minutes is 640 units;
Linux x64 at 25 to 35 minutes is 400 to 560 units;
ARM64 at 35 to 45 minutes is 560 to 720 units.
The three together are roughly 1,600 to 1,900 units of the plan's 250,000 (under one percent),
beside the Mac's 780.
At 8x16 the same minutes cost half.

## Options

### Option A: only the Windows x64 job on `nscloud-windows-2022-amd64-16x32` (or 8x16)
- Pros:
  the only one of the three measured cleanly faster;
  cuts the slowest job of the release by more than half,
  which makes the release itself 7 minutes shorter;
  no container question;
  cache key already names the machine label;
  cost under 1% of the plan.
- Cons:
  Server 2022,
  not 2025;
  needs the Windows rename retry on main (already landing);
  toolchain differences unaccepted yet for publishing;
  the release workflow changes and the owner must approve.

### Option B: all three on Namespace 16x32 after mending Alpine and ignoring ARM64 speed
- Pros:
  one provider for every desktop job,
  unit cost still small.
- Cons:
  Alpine is not proven (podman networking fails on Namespace machines so far,
  and its 4-CPU bounds cap it);
  Linux ARM64 is twice as slow;
  more workflow changes;
  Windows 2022 differences remain.

### Option C: linux glibc x64 only, beside Windows on 8x16
- Pros:
  the x64 glibc build was 15% faster and suites much faster on more cores.
- Cons:
  its job also runs Alpine,
  which cannot run there yet,
  so the grouping forces Alpine too;
  small gain over GitHub's 6 minutes.

### Option D: stay on GitHub
- Pros:
  no release change;
  measured stable runs;
  2025 image.
- Cons:
  the 49-minute Windows job still sets the release.

Ranking:
**A > C > B > D**.
A beats C because A shortens the job a release waits for,
by 7 minutes,
while Linux x64 (35 minutes) is not waited for today.
C beats B because B carries two unproven/slow targets for a smaller gain.
B beats D only if Alpine's networking is fixed,
while D keeps today's known state and no risk.

## Left

- The lever nobody has tried:
  Alpine's release build on ARM64 (19.8 minutes on 4 processors).
  It decides whether Windows on Namespace is worth more than its 7 minutes.

- The Alpine container path on Namespace (tun device,
  or a network mode that works in a privileged runner) and the last trial run's result.
- A Windows Server 2022 run of the mended MinGW release compile and suite to complete the job time.
- An 8x16 run of the Windows job to confirm the shape choice.
- Owner decision on D186's open question:
  whether published files may come from Namespace machines beyond the Mac.
