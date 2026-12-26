# What the MinGW build after MSVC spends its time on (measured 2026-12-26)

The task:
shorten the step "Build with MinGW after MSVC" of the desktop job `Desktop (windows-2025)`
in `.github/workflows/music-player-release.yml`,
without splitting the job.
The binding decisions are
[the release layout](../decision/music-player-releases.md),
"The grouping stays (2026-12-25)",
and [the Windows linkers](../decision/music-player-windows-linkers.md).

All times below are action step durations from the GitHub job logs
(`gh api --allow-escape-sequences repos/Aquaticats/Monochromatic/actions/jobs/<id>/logs`),
read from the `##[start-action]` and `##[end-action ... duration_ms=]` lines.
**Written by Claude**:
the causes marked as judgement are mine;
the measurements are the logs'.

## Before: the split over three runs

Runs measured:

- `51922051945`,
  release dispatch on `main` that failed at the proof job and published nothing,
  2026-12-26,
  version 0.2.0,
  job `Desktop (windows-2025)` success.
- `51723983874`,
  dry run on a branch,
  2026-12-25,
  version 0.1.21,
  job success.
- `50404431969`,
  push release on `main`,
  2026-12-18,
  version 0.1.20,
  job success.

### Run 51922051945 (2026-12-26)

MinGW step,
34.1 minutes of action steps:

- setup:
  0.64 (Rust toolchain 0.21,
  MinGW-w64 install 0.42,
  MSYS2 cache restore 0.01 miss).
- test cache restore:
  0.05 (miss).
- test compile (`cargo nextest --no-run`):
  6.53.
- debug build (`cargo build`):
  0.64.
- linker print (`cargo rustc --print link-args`):
  0.48.
- debug binary checks:
  1.90 (PE inspect 0.02,
  bash version 0.01,
  PowerShell 0.21,
  missing handles 0.70,
  console colors and startup message 0.71,
  launch 0.26).
- suite (`cargo nextest run --no-fail-fast`):
  9.15.
- prune and save test cache,
  MSYS2 save,
  clear target:
  0.36.
- release compile (`cargo rustc --release --print link-args`):
  14.08.
- check linker,
  smoke test,
  package,
  upload,
  clear:
  0.38.

MSVC step,
25.0 minutes of action steps:

- setup:
  0.32.
- test cache restore:
  0.25 (exact hit,
  567 MB,
  0.22 restore).
- test compile:
  1.36 (cache hit).
- debug build:
  0.50.
- linker print:
  0.38.
- debug binary checks:
  1.97 (inspect PE 0.09,
  PowerShell 0.21,
  missing handles 0.70,
  console colors 0.71,
  launch 0.26,
  bash version 0.01).
- suite:
  9.14.
- clear target:
  0.04.
- release cache restore:
  0.01 (miss).
- release compile:
  10.47.
- check linker,
  smoke test,
  package,
  upload,
  clear:
  0.44.
- save desktop cache:
  0.13.

Inside the two release compiles of 51922051945:

- MinGW:
  registry index and 435 crate downloads 12 s (09:18:41 to 09:18:53 UTC);
  395 dependency crates 6 min 44 s (09:18:54 to 09:25:37);
  final crate `music-player` with fat LTO and link 7 min 07 s (09:25:38 to 09:32:45).
- MSVC:
  no registry download (the test cache restored it);
  395 dependency crates 4 min 45 s (08:47:59 to 08:52:44);
  final crate with fat LTO and link 5 min 41 s (08:52:45 to 08:58:25).

### Run 51723983874 (2026-12-25)

MinGW step,
32.7 minutes:
setup 0.71,
test cache 0.06 (miss),
test compile 6.50,
debug build 0.62,
linker print 0.46,
debug checks 1.90,
suite 8.63,
clear 0.04,
release compile 13.64,
after 0.10.

MSVC step,
27.3 minutes:
setup 0.31,
test cache 0.03 (miss),
test compile 5.18,
debug build 0.49,
linker print 0.37,
debug checks 1.96,
suite 8.36,
clear 0.04,
release compile 10.48,
after 0.10.

### Run 50404431969 (2026-12-18)

MinGW step,
20.3 minutes:
setup 0.48,
test cache 0.06 (miss),
test compile 3.80,
debug build 0.24,
linker print 0.25,
debug checks 1.87,
suite 1.47,
cache save 0.35,
clear 0.02,
release compile 11.73,
after 0.08.

MSVC step,
17.3 minutes:
setup 0.23,
test cache 0.02 (miss),
test compile 3.65,
debug build 0.20,
linker print 0.20,
debug checks 1.92,
suite 1.19,
cache save 0.20 +
0.17,
clear 0.02,
release compile 9.58,
after 0.10.

The suite was 1705 tests then and took 1.2 to 1.5 minutes;
on 2026-12-25 and 2026-12-26 it was
2291 and 2433 tests and took 8.4 to 9.2 minutes.
The runner's speed also varies:
a cold test compile took 3.5 to 6.5 minutes with nothing changed.

### Run 51931393706 (2026-12-26, same-day cache hits)

The real release run started at 10:00 UTC,
about an hour after 51922051945 saved its caches on `main`,
so its caches were exact hits with the same pinned nightly.
MinGW step,
28.4 minutes:
setup 0.62 (MSYS2 cache hit 0.03,
MinGW install 0.36),
test cache 0.26 (exact hit),
test compile 1.10,
debug build 0.62,
linker print 0.47,
debug checks 1.90,
suite 9.08,
clear 0.04,
release compile 13.88,
after 0.38.
MSVC step,
19.7 minutes:
setup 0.30,
test cache 0.40 (exact hit),
test compile 1.54,
debug build 0.50,
linker print 0.39,
debug checks 1.97,
suite 8.79,
clear 0.04,
release cache 0.16 (exact hit),
release compile 5.40,
after 0.42.

The same-day hits cut the MinGW test compile from 6.53 to 1.10 minutes and the MSVC release compile
from 10.47 to 5.40,
whose 5m23s `Finished` line follows only the project crates and the final crate
with LTO and link:
the 395 dependency crates were restored.
The MinGW release compile stayed at 13.88 because it restores nothing.
The hits cut the MSVC step from 25.0 to 19.7 minutes and the MinGW step from 34.1 to 28.4.

## Why each large part is as long as it is

### The test compile (6.53 minutes for MinGW, 1.36 for MSVC)

The cache was missed for MinGW and hit for MSVC in 51922051945,
hit only because run 51918166737
of the same day saved the entry at 07:56 UTC before failing in that suite,
and 51922051945 ran at 08:30 UTC.
Every other cargo or target cache restore in the three runs missed.

Reason:
both cache keys carry the pinned toolchain,
`nightly-2026-12-26`,
in key and restore prefix
(`mp-win-v1-<os>-<arch>-<platform>-<target>-<rust>-<lock hash>`).
The repository's toolchain lock is bumped daily (commit `f717968d800` moved
`nightly-2026-12-25` to `nightly-2026-12-26`),
so an entry serves only the day it was saved.
An older entry would not help either:
cargo records the compiler version in every fingerprint,
and `doc/decision/ci-caching.md` says cargo never
prunes artifacts of an older compiler,
so restoring an older `target/` only enlarges the next save.
The registry part is about 1 to 2 seconds to download on a GitHub runner,
as the MinGW release compile shows.
The old entries also occupy the 10 GB budget:
the cache API listed 45 entries of 10.44 GB on 2026-12-26,
and the MSYS2 package cache (97 MB) missed in the three earlier runs,
costing about a 25 s pacman download.
Run 51931393706 hit it the same day and its install took 0.36 against 0.42 minutes.
What a same-day hit is worth is that run:
minus 5.4 minutes of MinGW test compile,
minus 5.1 minutes of MSVC release compile,
and nothing for the MinGW release compile.

The MinGW release compile restores and saves no desktop cache at all
(`music-player-desktop-v1` restore,
report,
trim and save are skipped when the target is
`x86_64-pc-windows-gnu`),
decided on 2026-10-15 for the cache budget
(`doc/decision/music-player-releases.md`,
"Build mechanics").
Even with an entry,
the daily nightly bump would invalidate it on the next day.

### The release compile (14.08 minutes for MinGW, 10.47 for MSVC)

Both are cold full builds of 395 dependency crates and the final crate.
The final crate is compiled with `lto = "fat"`,
`codegen-units = 1` and `strip = "symbols"`,
a product decision recorded in `package/music-player/desktop-app/Cargo.toml`
(44.01 MB against 53.88 MB with thin LTO,
351 s against 145 s on a 28-core host).
Of the 14.08 MinGW minutes,
6.74 are dependency crates compiled by gcc,
7.07 the final crate
with LTO and the link;
the same two phases are 4.75 and 5.68 for MSVC.
The MinGW difference is 2.0 minutes more in the gcc compile of the dependencies and 1.4 minutes
in the final crate and link.
**Written by Claude**:
the linker alone cannot be separated from the LTO codegen in the log
(rustc prints no pass times,
and the final crate is one invocation);
the 1.4 minute difference is an
upper bound on GNU ld's extra cost plus the gcc builds of libopus and the final crate's codegen.
GNU ld through gcc is a recorded decision (`doc/decision/music-player-windows-linkers.md`,
never lld);
BFD ld has no threaded linking option,
the `--threads` option belongs to gold and lld.

The MinGW release compile restores no registry by design:
`buildDesktopBinary` points `CARGO_HOME` at an empty
`RUNNER_TEMP/release-gnu-cargo` for the GNU target,
added in `e216af719ef`
("isolate release registries from test caches on shared runners",
2026-12-17)
so the shipped GNU binary's crates come from the registry fetched by this step,
not from the one
the test steps restored.
It still runs and is pinned by
`music-player-release-workflow-wiring.unit.test.ts`.
Its cost in 51922051945 was 12 seconds (index update 1.6 s,
435 downloads 10 s).
Keeping it costs that much;
dropping it would save at most 12 seconds and give up the separation.

### The suite (9.15 minutes for MinGW, 9.14 for MSVC)

The MinGW suite runs the same 2433 tests as the MSVC suite just ran on the same machine
(same 16 skipped,
all pass in both;
51922051945).
Its wall time is 547 s while the sum of the single-test durations is 1386 s,
an average of 2.5 concurrent tests on 4 vCPUs.
Nextest lists the 1666 library tests first;
the binary's 767 tests start only at t = 234 s.
The 182 s and 80 s picker-cost tests (`test_modules::ui_picker_cost_tests`) therefore start at
t = 365 s and t = 361 s,
and the 182 s one is the last test at t = 547 s.
The four timing tests that reserve every thread
(`refresh_scale_tests`,
`search_scale_tests`,
in `.config/nextest.toml`) add 130 s of serial time.
Scheduling the measured durations longest-first gives 444 s with the same tests and the same durations.
Runs 51723983874 and 51931393706 measured 8.36,
8.79,
9.08 and 8.63 minutes for the same suite.

What can differ between the two suites:
the source and the rustc are the same,
the target triple is not.
**Written by Claude**,
from the source and the build log:

- The C code compiled by gcc instead of MSVC's C compiler:
  only `opusic-sys` (bundled libopus via cmake)
  is compiled from C on this target;
  `skia-bindings` is in the lock file but never compiled on Windows.
  The tests that decode Opus are `decode::*` (about 30 tests) and `error::tests::the_opus_variant...`,
  sum under 5 s in the MSVC log.
- Tests that launch an external program (`Command::new` in about 20 test files) or assert CRT behaviour
  (environment,
  process start,
  console,
  error text):
  the GNU build links the UCRT dynamically and
  libgcc statically,
  the MSVC build links the static CRT.
  The GNU binary checks after the suite
  (PE imports,
  missing handles,
  console colors,
  launch,
  version) cover the shipped executable's own path.
- Measured in 51922051945:
  no test outcome differs;
  per-test durations differ with runner load
  (for example a restore test with waits went from 0.11 s to 1.68 s,
  the 20 largest differences are
  GNU faster except two).

The two debug-binary check sets (1.90 and 1.97 minutes) run the same scripts against each target's
debug executable,
with deliberate waits (0.70 and 0.71 minutes each).
They test the Windows
GUI-subsystem behaviour (console attach,
startup failure box,
console colors) that the two runtimes could
differ on,
so they are not waste.

## Mends

Committed on `perf/music-player-release-the-second-build-on-the-windows-machine-takes-less`:

1. `449f98e87ab`,
   "the Windows release job links its debug binary once and starts the longest tests first":
   - `.github/actions/music-player-windows-tests/action.yml`:
     removed the `cargo build` step.
     The next step,
     `print-linker`,
     already runs `cargo rustc --bin music-player -- --print link-args`,
     which builds and links the same debug crate (22.6 s MSVC,
     28.7 s GNU in 51922051945) and prints the
     linker it ran.
     The step keeps the `build-binary` id the later steps test,
     and is renamed
     "Build the binary and print the linker rustc ran".
     Saves 0.50 minutes MSVC and 0.64 minutes MinGW in 51922051945
     (0.49 / 0.62 in 51723983874,
     0.20 / 0.24 in 50404431969).
   - `package/music-player/desktop-app/.config/nextest.toml`:
     `priority = 100` on the four tests that
     reserve every thread,
     `priority = 90` on the two picker-cost tests (allocation counts,
     no wall-time bar).
     The same measured durations schedule to 444 s instead of 547 s,
     about 1.7 minutes per suite and
     3.4 minutes per job.
     **Written by Claude**:
     this is a schedule simulation over the log's durations,
     not a nextest run.
2. `e11dd32e29d`,
   "a branch run of the release workflow queues apart from main":
   the concurrency group is `music-player-release` on `main` and `music-player-release-<run id>` on any other ref,
   so a branch dry run neither waits behind a release nor holds one up.

Not mended,
with the reason:

- The cache misses:
  an entry older than the pinned nightly is useless to cargo,
  and the pin moves daily
  (shared `chromapm.lock.json`,
  not this task's).
- The MinGW release registry isolation:
  12 s and a pinned provenance guard.
- Fat LTO and GNU ld:
  recorded product and linker decisions.
- The second suite:
  tests are not taken out.
  **Question for the owner**,
  below.

## The dry run: not dispatched

The task allowed at most two dry runs of `.github/workflows/music-player-release.yml` on this branch,
with `platforms=windows-x64,windows-x64-gnu`,
and the owner's instruction of that day said to change the
concurrency group on the branch first and to leave the Mac out of every dry run because GitHub was short of
Mac runners (run 51931393706's Mac leg never started and was dropped after 15 minutes).

**Written by Claude**:
those two conditions cannot both hold on this branch.
`SHARED_INPUTS` in `package/monorepo-task/core-exec/src/music-player-release-selection.ts` lists
`.github/workflows/music-player-release.yml`,
every file under `.github/actions/`,
and everything under
`package/monorepo-task/`.
`decide` selects `EVERY_PLATFORM` when a branch changed any of them.
This branch changes the workflow (the concurrency group the owner asked for) and the Windows test action
(the merged debug build),
and there is no branch-side edit that narrows the selection,
because an edit to
the selection program is itself under `package/monorepo-task/`.
Run 51723983874's detect log shows the same widening for a workflow change:
`##[notice]A shared input changed, and every platform's build reads it`.

So a dispatch naming `platforms=windows-x64,windows-x64-gnu` would build all ten platforms,
a `macos-15`
leg included,
contradicting the Mac instruction,
and would use about eight runners for a measurement wanted
on two.
No run was dispatched,
so the mends' after times on GitHub are not measured.

What is measured instead is the run of the same day,
51931393706:
its exact cache hits cut the MinGW step
to 28.4 minutes and the MSVC step to 19.7,
while the MinGW release compile stayed at 13.88.
With the mends worked in,
the MinGW step's expected figures are about 31.8 minutes on a cache-miss day
(34.1 minus 0.64 for the merged debug build and 1.7 for the suite schedule) and about 26.1 on a same-day
hit (28.4 minus 0.62 and 1.7);
the suite figure is the log-duration simulation above,
not a nextest run.

## Question for the owner: the dry run and the Mac

How should a branch dry run be measured when the branch changes a shared input?
Options:

- Run all ten platforms once when Mac runners are free,
  and read the Windows job from it.
- Teach the selection that a change only to the workflow's concurrency block reaches no platform
  (`music-player-release-selection.ts`),
  which is its own decision record.
- Keep the mends to the desktop app,
  which is not a shared input,
  and lose the action-side mend.

## Question for the owner: the MinGW suite

The MinGW suite is 9.15 minutes of the 34.1-minute step and repeats 2433 tests the MSVC suite ran
minutes before on the same machine;
no outcome differs.
If the owner decides the MinGW run needs only the paths whose code or runtime differs,
the tests to keep
are the Opus decoders (`decode::*`,
`opus` error test,
under 5 s) and the tests that launch or inspect an
external program (about 20 modules).
**Written by Claude**:
by the log's durations those tests sum to
well under a minute of work,
so a MinGW-only subset would take about 1 to 2 minutes wall on 4 vCPUs
instead of 9.15:
about 7 to 8 minutes off the step.
The other option is to keep all 2433 under MinGW;
the suite then stays at about 9 minutes,
or about 7.5 with the new nextest priorities.
