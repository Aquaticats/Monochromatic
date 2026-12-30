# music-player on Windows: first test runs failed on libc, path separators, case folding, notify events and CI plumbing

Date:
2026-10-15.
Scope:
`package/music-player/desktop-app` built for `x86_64-pc-windows-msvc`,
`aarch64-pc-windows-msvc` and `x86_64-pc-windows-gnu`,
run on GitHub-hosted runners (`windows-2025`,
`windows-11-arm`) and under Wine.
Decision record:
[music-player-windows-linkers.md](../decision/music-player-windows-linkers.md).

The Windows test suite had never run before 2026-10-14.
Each section is one cause found by the first runs,
with the evidence and the fix that landed.
Most causes are in this repository's own code or CI,
not in an external tool.
The external-tool findings are the `notify` Windows backend,
GitHub's allowed-actions policy,
GNU tar on Windows,
`turso_sdk_kit`'s build script,
and Wine.

Note 2026-11-09T16:51:23-05:00:
`.github/workflows/music-player-windows.yml` left the tree on 2026-10-22 in `4a0994eb2b`.

## The lib-test build failed everywhere: `libc` is not a Windows dependency

### Symptom

Run 38668416002 (all four jobs) stopped before any test ran,
because `src/refresh_cost_tests.rs` called into `libc`
and the package depends on `libc` only for Linux and macOS targets.

### Root cause

`refresh_cost_tests.rs` measured the CPU time of the process with `libc::getrusage`.
The `libc` dependency sits under
`[target.'cfg(any(target_os = "linux", target_os = "macos"))'.dependencies]` in `Cargo.toml`,
so the symbol did not resolve on Windows.

### Fix

A `#[cfg(windows)] cpu_seconds` that reads `GetProcessTimes` through the `windows` crate (already a Windows dependency),
and `#[cfg(not(windows))]` keeps the `libc` version.

## Eleven tests assumed Unix paths, symlinks and a case-sensitive disk

### Symptom

Run 38669400881 built on all four jobs and ran 1381 tests;
the same eleven failed on every job,
1370 passed.

### Root cause and fix, by group

- A symlink assertion in `src/scan_stream_tests.rs` ran on Windows,
  where an unprivileged process cannot create the symlink:
  it is now `if cfg!(unix)`.
- `src/controller_refresh_flow_tests.rs` and `src/controller_flow_tests.rs` compared or built paths with a literal `/`:
  they now compare `/`-joined components and build paths with `.join("A").join("2.flac")`.
- `src/change_plan_tests.rs` and `src/walk_order_tests.rs` generated random file names that differ only by case.
  On NTFS (case-insensitive) two such names are the same file.
  `src/refresh_test_support.rs` probes once whether the temporary disk folds case (`folder_names_ignore_case`,
  a `OnceLock`) and `pick_stem` avoids a colliding stem.
  The Linux random sequences are unchanged.

## `Modify(Any)` from `notify` on Windows made every refresh request another refresh

### Symptom

Run 38670823208 failed five watch tests and run 38671794537 failed three,
after the first fix.
The failing assertions expected only plain writes to the named files,
and the events that arrived included `Modify(Any)` about the watched parent folder.

### Root cause

The `notify` 8.2.0 Windows backend maps every `FILE_ACTION_MODIFIED` to one unspecific kind
([`src/windows.rs:448-449`](https://github.com/notify-rs/notify/blob/a1d7c2d8f80786679d58ec6d5986a1d4278bc8cf/notify/src/windows.rs#L448-L449)):

```rust
// notify-8.2.0/src/windows.rs:448-449
FILE_ACTION_MODIFIED => {
    let kind = EventKind::Modify(ModifyKind::Any);
```

Linux and macOS report writes as `Modify(Data)` or `Modify(Metadata)`.
`Change::of_event` in `src/change_set.rs` treated every other modify kind as structural,
so each Windows write made the refresh read the whole folder.

A second event came from a probe test added for one CI run on a GitHub Windows runner:
`read_dir` of a watched folder,
with no write at all,
produced `Modify(Any)` for that folder and nothing else.
The watch filter in `notify` 8.2.0 `windows.rs:284-290`
([source](https://github.com/notify-rs/notify/blob/a1d7c2d8f80786679d58ec6d5986a1d4278bc8cf/notify/src/windows.rs#L284-L290)) lists file name,
directory name,
attributes,
size,
last write,
creation and security,
and does not list last access,
so the mechanism that makes a plain read report a modification is not proven;
only the measured event is.
The refresh itself reads folders,
so with this event left in,
each refresh would request the next one
(inferred from the probe,
not observed as a loop).

### Fix

`event_is_a_plain_write` (`src/change_set.rs`) treats `Modify(Any)` as a plain write on Windows only.
`folder_was_only_read_or_touched` drops an unspecific modified event about an existing folder on Windows only;
real changes inside a folder arrive as their own events.
Both have unit tests in `src/change_set_tests.rs`;
`src/watch_tests.rs` prints the event that arrived on failure and accepts the modified parent folder on Windows.
These four files lay under `package/music-player/desktop-app/` when this was written;
on 2026-12-24 they moved to `package/debounced-folder-watch/core-rust/`.

### Tradeoff

Dropping a folder's own `Modify(Any)` means a metadata-only change of a folder (for example an attribute change) does
not request a refresh.
The app reads file names and file contents,
not folder attributes,
so nothing it displays depends on that event.

## A test was flaky: two sweeps of one load decoded a track twice

### Symptom

`measure::...two_sweeps_of_one_load_decode_a_track_only_once` failed once on the MSVC x64 job in run 38672700706
("2 vs 1") and once under Wine.

### Root cause

The non-quiet sweep peeks the cache when it starts and reports hits.
A thread that started late reported the track a second time,
so the count depended on scheduling.

### Fix

The test waits for the first sweep's first progress report before it starts the quiet sweep (commit abd7619406).

## `startup_failure` from a workflow that uses `msys2/setup-msys2`

### Symptom

Run 38668138999 ended in `startup_failure` with no job started.

### Root cause

The repository's GitHub Actions policy is `selected` with `sha_pinning_required: true`.
`msys2/setup-msys2` is neither GitHub-owned,
nor by a verified creator,
nor in the pattern list:

```text
gh api repos/Aquaticats/Monochromatic/actions/permissions/selected-actions
patterns: pnpm/* cargo-bins/* google/* returntocorp/* ossf/* jdx/* changesets/*
```

### Fix

The workflow runs the MSYS2 that the `windows-2025` image already has at `C:\msys64` through
`C:\msys64\usr\bin\bash.exe -lc 'pacman ...'`,
and caches the pacman package downloads with `actions/cache`.
Check the allowed-actions list before adding a third-party action.

## GNU tar on Windows reads `C:` as a remote host

### Symptom

Run 38668190187 failed extracting the cargo-nextest archive with `tar (child): Cannot connect to C: resolve failed`.

### Root cause

`tar` from Git for Windows (GNU tar) treats `NAME:PATH` as `HOST:PATH`,
so `--file C:\...` or `-C C:\...` names a host.

### Fix

The step changes into the target directory and passes relative paths to `tar`.

## `turso_sdk_kit` runs a bare `windres` for every non-MSVC Windows target

### Symptom

The cross build in the Fedora container stopped with "compile Windows version resource:
No such file or directory".

### Root cause

The `turso_sdk_kit` 0.8.2 build script runs `windres` by that bare name for every Windows target that is not MSVC.
Fedora installs the cross tool only as `x86_64-w64-mingw32-windres`;
MSYS2 on Windows has the bare name.

### Fix

`Containerfile.windows-gnu` links `/usr/local/bin/windres` to the prefixed tool.

## A fingerprint test failed on NTFS: file times have 100 ns resolution

### Symptom

After `main` added `peakcache::tests::fingerprint_feeds_path_size_and_mtime_to_the_shared_function`,
run 38685877917 failed that test on all three Windows jobs (`src\\peakcache_tests.rs:124`,
``assertion `left == right` failed``).

### Root cause

The test set a modified time of 1,700,000,000 s plus 123,456,789 ns and expected the key for exactly that value.
NTFS stores file times in 100 ns ticks,
so the file system returned 123,456,700 ns and the wrapper hashed that.
The file-system rounding is inferred from the passing result after the change,
not read from a log of the left and right values.

### Fix

The test uses 123,456,700 ns (a multiple of 100) for both times,
with a comment (commit 11adb30419).

## A committed file whose name holds a colon fails the checkout

Git for Windows reads a colon in a path as a drive separator,
so a job that checks a branch out on Windows fails before it builds anything,
with no job name explaining why.
Dry run 47217363381 of the music player release failed that way on evidence files
whose names carried a timestamp with a colon;
they were renamed in `b608c23bb7`.
Keep every committed file name free of `:`.

## A workflow check compared the binary version with a fixed string

The `--version` step of `.github/workflows/music-player-windows.yml`
(moved into the `test-windows` job of `.github/workflows/music-player-release.yml` on 2026-10-22)
compared the output with `music-player 0.1.0`.
The merge of `main` that carried release 0.1.1 failed that step on every job (run 38684829641,
after the cache saves),
and release 0.1.2 would have again.
The step now reads the version from `Cargo.toml`.

## The default Fedora mirror was about 50 KiB/s

The image build downloads hundreds of megabytes of packages (gcc,
mingw,
Wine).
`podman build --build-arg FEDORA_MIRROR=https://mirrors.kernel.org/fedora` replaces the metalink with that mirror;
package signatures are still checked.
(Since 2026-10-29 `Containerfile.windows-gnu` is CachyOS and has no `FEDORA_MIRROR` argument;
`pacman` takes its mirrors from the image's mirror list.
The Test runner there is `wine`,
because the Arch `wine` package installs no `wine64`.)

## Wine differs from Windows in ways the real runners do not show

These were seen in `mise run //package/music-player/desktop-app:test:windows-gnu`
(cross-built GNU binaries run by `wine64` in `localhost/monochromatic/music-player-windows-gnu`,
Fedora 44,
Wine 11.0).
The same tests pass on the real Windows runners (1383 tests run,
1382 passed,
1 skipped,
on all jobs in the green runs of that time;
after later changes from `main` the Windows jobs run 1422 tests,
all passed,
1 skipped).

Note 2026-12-15T17:56:05-05:00:
nextest counts a skipped test beside the run total and never inside it,
so 1383 run with 1382 passed cannot both be right for the green runs.
No log of those runs was kept to say which figure is wrong.

The last full Wine run (fonts installed) ended with 1383 tests run:
1377 passed (2 flagged leaky),
4 failed,
2 killed,
1 skipped,
in 1855 s.

- Without system fonts in the Wine prefix,
  three `ui_focus_ring_pages_tests` panicked inside Slint
  (`systemfonts.rs:71`) in an earlier run.
  The image now installs the `wine-*-winefonts` packages and they pass.
  (Since 2026-10-29 the CachyOS image installs `noto-fonts` instead:
  Arch's `wine` ships Tahoma but not Arial or Times New Roman,
   and with `wine` alone the same three tests panicked at `systemfonts.rs:71`;
  `ttf-liberation` did not fix them,
  `noto-fonts` did.)
- `controller_flow::tests::removing_the_selected_file_reports_it_and_stops_playback` fails at
  `src/controller_flow_tests.rs:288` (`assert!(!controller.playing)`),
  and `controller_measures::refresh_tests::flow::the_selected_track_follows_its_path_...` fails at
  `src/controller_refresh_flow_tests.rs:104` (`current_path().is_none()`).
  Both remove the file that the decoder holds open and expect the next rescan not to find it.
  Under Wine the rescan still finds it (consistent with a delete-pending file that stays listed while open;
   the listing behavior was not probed).
- `watch::tests::a_file_written_in_place_is_reported_by_its_own_path` fails at `src/watch_tests.rs:222` with
  "a change is reported:
  Timeout".
  Wine's `ReadDirectoryChangesW` is the suspect;
  not proven.
- `refresh_scale_tests::one_replaced_file_in_a_million_tracks_costs_milliseconds_not_a_walk` fails at
  `src/refresh_scale_tests.rs:95` with `Os { code: 2, kind: NotFound, message: "File not found." }` from
  `create_dir_all`.
  The cause was not probed.
- `ui_search_ingest_tests::an_answer_to_an_older_query_is_dropped` and
  `ui_search_ingest_tests::no_match_is_not_claimed_before_the_scan_is_complete` hang until killed (1668 s,
  SIGKILL).
  The sibling tests in the same file pass in under a second.
  At about 1650 s the test process had every thread asleep and its CPU time not growing
  (read from `/proc/<pid>/task/*/stat`),
  so it is blocked,
  not spinning.
  The 20 s `PATIENCE` deadline of `Scan::pump` did not fire,
  so the block is outside that loop.
  The cause was found on 2026-12-25:
  section `The ui_search_ingest tests hung joining the service threads under Wine`.
  Run alone,
  the first test hangs again at once:
  with a 5 s period and `terminate-after = 2` nextest reported `TIMEOUT [10.253s]`,
  so the hang is deterministic under Wine and not a contention effect of the full run.
- The first Wine runs passed `--config profile.default.slow-timeout...` to `cargo nextest run`,
  and the hung tests were never terminated (slow-test lines up to 1620 s,
  killed by hand).
  `cargo nextest run --help` documents `--config <KEY=VALUE>` as "Override a Cargo configuration value":
  it is Cargo's option,
  passed to Cargo,
  so nextest never saw it.
  The timeout now comes from `nextest.windows-gnu.toml` through nextest's `--config-file`,
  and the `TIMEOUT` result in section `Wine differs from Windows in ways the real runners do not show` shows that route ends a hung test.

## Wine's answers that failed five tests on 2026-12-25

Date:
2026-12-25.
Scope:
`package/music-player/desktop-app` built for `x86_64-pc-windows-gnu`
and run under Wine 11.23 in the CachyOS image (`Containerfile.windows-gnu`).

The nightly `test.windows-gnu` job ran 2,324 tests under Wine and five failed;
all five pass on the real Windows 11 runner.
Each cause was reproduced with a small Rust or C program run by the same Wine 11.23 container,
and the million-track failure was a locale,
not a timing bar.

### A file name that is not ASCII needs a UTF-8 locale

- Symptom:
  `refresh_scale_tests::no_change_in_a_million_tracks_holds_the_engines_thread`
  and its release sibling `one_replaced_file_in_a_million_tracks_costs_milliseconds_not_a_walk`
  panicked in `Scale::put` at `src/refresh_scale_tests.rs`
  with `the folder is created: Os { code: 2, kind: NotFound, message: "File not found." }`.
- Probe:
  a C program compiled with `x86_64-w64-mingw32-gcc` and run by Wine 11.23 called `CreateDirectoryW`
  with a Japanese folder name;
  with `LANG` unset it answered `mkdir japanese: 0 err=2`,
  and with `LANG=C.UTF-8` it answered `mkdir japanese: 1 err=0`.
- Root cause:
  Wine converts Windows' 16-bit path to the Unix path's bytes through the process locale's codeset;
  the C locale cannot represent Japanese or Cyrillic characters,
  so creating or looking up the folder fails as file not found.
- Fix:
  `Containerfile.windows-gnu` sets `ENV LANG=C.UTF-8` (the image already has `C.utf8`),
  and with it both scale tests pass under Wine;
  the engine-thread bar was never the cause of this failure.

### Wine's final path keeps the spelling it was asked for

- Symptom:
  `controller::controller_restore::restore_walk::page_plan::tests::a_folder_saved_in_other_letters_is_the_listed_one`
  returned `None`,
  and `controller_rows_of_a_walk::tests::a_restart_with_a_folder_saved_in_other_letter_case_lists_each_song_once`
  listed the saved folder twice and timed out.
- Probe:
  with Wine 11.23,
  `GetFinalPathNameByHandleW` on `...\probe-a` and `...\PROBE-A` answered
  `\\?\Z:\...\probe-a` and `\\?\Z:\...\PROBE-A`;
  Windows returns the on-disk spelling for both.
  `GetFileInformationByHandle` gave both the same volume serial and file index
  (`vol=1509949440 idx=0/2389298`).
- Root cause:
  `is_the_same_folder` on Windows compared canonicalized path text,
  so two spellings of one folder looked different under Wine.
- Fix:
  `package/music-player/desktop-app/src/looking_for_the_saved_drive.rs`
  asks Windows for the folder's volume serial number and file index with `GetFileInformationByHandle`;
  the same pair means the same folder whatever its spelling.

### Wine keeps a deleted open file's name visible

- Symptom:
  `controller_measures::refresh_tests::flow::the_selected_track_follows_its_path_when_files_are_added_before_it_and_a_removed_one_says_so`
  kept the selected track because the rescan still found the removed file,
  and `drive_answer::controller_tests::a_track_that_turned_into_a_silent_link_stays`
  failed creating the self-pointing junction at the removed track's name.
- Probe:
  with Wine 11.23,
  after `DeleteFileW` on a file with an open handle,
  `symlink_metadata` answered `Ok` and the directory listing still held `n.flac`;
  after the handle closed,
  both showed the file gone.
  `cmd /d /c mklink /J` made a self-pointing junction at a name that was free (`GetFileAttributesW` gave `0x410`),
  and answered `Failed to open` with exit 1 when the track's delete-pending name was still there,
  so the junction failure was the lingering name,
  not `mklink`.
- Root cause:
  Wine keeps the directory name of a delete-pending file until the last handle closes;
  Windows removes the name from listings at once.
- Decision:
  the player cannot see a removal Windows hides until the decoder closes,
  and these tests need the removal while the track plays.
  Both tests return early only when ntdll exports `wine_get_version`
  (`src/wine_for_tests.rs`),
  printing one sentence with the reason;
  real Windows keeps running them.

### Launching the release exe under Wine

The cross-built `music-player.exe` (release,
43,460,608 bytes) imports only system DLLs and `msvcrt.dll` (no `libgcc_s`,
`libwinpthread` or `libstdc++`),
and its PE linker version is 2.46 (GNU ld),
read with `x86_64-w64-mingw32-objdump -p`.
`wine64 music-player.exe --version` prints the version from `Cargo.toml`.

- Started directly on a bare Xvfb screen,
  the app scanned the 8-track fixture,
  created its window and then panicked with exit code 101:
  see the section "Slint divides by a refresh rate of 0 under Wine on Xvfb".
- Started inside a Wine virtual desktop (`wine64 explorer /desktop=mp,1280x800 music-player.exe /work/fixture`) the
  app stayed up for the 25 s observed,
  and `xdotool` listed a visible `Music Player` window of 488x634.
  No screenshot was taken,
  so what the window drew is not verified.
- The first start of a fresh Wine prefix took exactly 5 minutes (04:56:25 to 05:01:25) with the default Mono and HTML
  engine handling,
  which showed a `Wine Mono Installer` window,
  and 7 seconds with `WINEDLLOVERRIDES=mscoree,mshtml=d`.
  A round 5 minutes looks like a prompt timeout,
  not work;
  not investigated further.
- The app logged `audio init failed; degrading to silent mode` (`no default output device`) because the container has
  no sound device;
  audio under Wine is not verified.

A Wine failure that the real runners do not reproduce is not a defect of the Windows build.
Treat the real runners as the authority,
and Wine as a cross-compile proof that the binary builds,
starts,
and passes the large majority of the suite.

## Slint divides by a refresh rate of 0 under Wine on Xvfb

### Symptom

The cross-built app,
started on a bare Xvfb screen,
scanned the fixture,
created its window,
and then ended with exit code 101:

```text
thread 'main' (344) panicked at .../i-slint-backend-winit-1.18.1/frame_throttle.rs:58:46:
attempt to divide by zero
```

### Root cause

`i-slint-backend-winit` 1.18.1
([`frame_throttle.rs:51-58`](https://github.com/slint-ui/slint/blob/60e27ac6dae11236f0a6a4df8371725732fd08ad/internal/backends/winit/frame_throttle.rs#L51-L58);
the same lines are in `slint-ui/slint` master at commit 60e27ac6dae1,
read 2026-10-15) treats only a missing refresh rate as unknown:

```rust
let refresh_interval_millihertz = winit_window
    .current_monitor()
    .and_then(|monitor| monitor.refresh_rate_millihertz())
    .unwrap_or(60000) as u64;
...
std::time::Duration::from_millis((1000 * 1000) / refresh_interval_millihertz);
```

`winit` 0.30.13 on Windows returns `Some(mode.dmDisplayFrequency * 1000)`
([`src/platform_impl/windows/monitor.rs:190`](https://github.com/rust-windowing/winit/blob/e9809ef54b18499bb4f2cac945719ecc2a61061b/src/platform_impl/windows/monitor.rs#L190)),
so a display that reports a frequency of 0 gives `Some(0)`,
`unwrap_or` does not replace it,
and the division panics.
Wine's virtual monitor on Xvfb is such a display;
real Windows monitors report a rate.
That Wine reports 0 is inferred from the panic,
not read from Wine's source or a log of the value.
The panic was not seen on the real runners.

### Verification

- Harness:
  `wine-smoke`-style run in the image (Xvfb,
  `XDG_RUNTIME_DIR` set,
  `WINEDLLOVERRIDES=mscoree,mshtml=d`,
  `wine64 music-player.exe /work/fixture` for 25 s,
  debug build).
- Unpatched:
  the app exited early with code 101 and the panic in section `Verification`.
- With the one-line patch to a copy of the 1.18.1 registry source,
  applied as a Cargo `patch.crates-io` path override
  (`--config 'patch.crates-io.i-slint-backend-winit.path="/proto/i-slint-backend-winit"'`):
  the app was still running
  after 25 s and `xdotool` listed a visible `Music Player` window of 480x600.
- Both runs used the same fixture,
  image and script;
  only the patch differed.

### Verified workarounds

- Start the app in a Wine virtual desktop (`wine64 explorer /desktop=mp,1280x800 music-player.exe`),
  where the monitor reports a rate.
  Tradeoff:
  it is a Wine-only launch form and says nothing about the app on Windows.
- The patch,
  applied to the dependency (not to this repository):

```diff
--- a/frame_throttle.rs
+++ b/frame_throttle.rs
@@ -51,6 +51,8 @@
         let refresh_interval_millihertz = winit_window
             .current_monitor()
             .and_then(|monitor| monitor.refresh_rate_millihertz())
+            // A driver can report 0 for "the hardware default" (dmDisplayFrequency 0 or 1 on Windows).
+            .filter(|millihertz| *millihertz > 0)
             .unwrap_or(60000) as u64;
         let window_adapter = self.window_adapter.clone();
         let timer = Rc::downgrade(&self.timer);
```

Tradeoff:
a monitor that truly refreshes below 1 Hz cannot exist,
so no real rate is changed;
60 Hz is only the fallback for an unknown rate,
as it already is for a missing one.

### What does not work

- `SLINT_BACKEND=winit-software` does not avoid it:
  the throttle runs for every winit window.
- Patching Slint inside this repository was not attempted;
  the patch in section `What does not work` stays a dependency-side proof.

## Upstream filing decision

### Slint

- `.out-of-scope/` has no entry for Slint.
- Is it upstream's fault:
  the unguarded division is upstream behavior;
  the trigger is a display that reports 0.
- Can upstream fix it:
  yes,
  with the one-line change in section `Slint`.
- Do they support the use case:
  `winit` and Windows are supported;
  Wine is not stated either way.
- Would the repo welcome a contribution:
  `CONTRIBUTING.md` on master asks for self-contained changes and says AI coding assistants read `AGENTS.md`;
  no ban on AI-assisted filings was found in `CONTRIBUTING.md`.
- Will they likely fix it:
  no signal against;
  the file's last commit is 2026-05-29.
- Prototype:
  done in section `Slint`,
  with before and after.
- Duplicate search on `slint-ui/slint` (issues and pull requests,
  open and closed) for `refresh_rate_millihertz`
  and `frame_throttle divide by zero refresh rate` returned no result on 2026-10-15.
- Result:
  all six constraints hold,
  so the draft in section `Slint` is fileable once a human has re-run the reproduction and corrected its disclosure line.
  It is not filed:
  filing is outside the scope of this task and the default policy is not to file,
  so the maintainer decides.

~~~md
Title: winit backend: frame throttle divides by zero when the monitor reports a 0 Hz refresh rate

Labels: bug, winit

`internal/backends/winit/frame_throttle.rs` `request_throttled_redraw` uses
`monitor.refresh_rate_millihertz().unwrap_or(60000)`, which only replaces a missing rate. winit's Windows backend
returns `Some(dmDisplayFrequency * 1000)`, so a display that reports a frequency of 0 (allowed by the Windows API for
"hardware default") gives `Some(0)`, and `(1000 * 1000) / refresh_interval_millihertz` panics.

Reproduction: a Windows build of a Slint app run under Wine on an Xvfb screen; the window is created, then
`thread 'main' panicked at .../i-slint-backend-winit-1.18.1/frame_throttle.rs:58:46: attempt to divide by zero`.

Suggested fix: `.filter(|millihertz| *millihertz > 0)` before `.unwrap_or(60000)`. With that change the same app stayed
up for the 25 s observed and showed its window.

Disclosure: the investigation and this text were produced with an AI assistant. The reproduction, the source trace and
the before and after runs were run by that assistant; no human has re-run them yet.
~~~

### notify

- `.out-of-scope/` has no entry for `notify` or GitHub Actions policy.
- The read-triggers-modified event and the `nextest --config` finding are not upstream defects:
  the second is documented behavior of nextest.
- Duplicate search:
  `gh search issues --repo notify-rs/notify "FILE_ACTION_MODIFIED ModifyKind::Any windows"` returned
  no result on 2026-10-15.
- The `Modify(Any)` mapping is the backend's coarse design,
  not a defect with a clear fix;
  no minimal fix was prototyped,
  and the read-triggers-modified event lacks a proven mechanism.
  The default policy is not to file,
  so nothing is filed.

## The remaining Wine failures on 2026-12-25

Date:
2026-12-25.
Scope:
`package/music-player/desktop-app` built for `x86_64-pc-windows-gnu`
and run under Wine in the CachyOS image (`Containerfile.windows-gnu`).
Status:
unapproved and non-final;
mended by an agent round,
checked only as far as this section says.

### Deck render tests stopped in Slint's fallback font

- Symptom:
  `ui_deck_mode_tests::heading::deck_names_wrap_before_a_cut_and_leave_equal_ink_gaps`
  and `ui_deck_mode_tests::short_clock_digits_reach_the_mode_control_edges_without_moving_the_slider`
  panicked in `i-slint-renderer-software-1.19.1/fonts/systemfonts.rs:71`
  (`Option::unwrap()` on `None`).
- Cause:
  `DeckGeometryWindow` had no `default-font-family`,
  while the shipped `AppWindow` sets `"Inter Variable"`;
  texts using the window default asked fontique for a generic family.
  The image installed `noto-fonts` only,
  which has no CJK glyphs and no Inter family.
- Fix:
  `ui/deck_geometry_window.slint` now sets `default-font-family: "Inter Variable"`,
  and `Containerfile.windows-gnu` installs `noto-fonts-cjk` and `inter-font` and runs `fc-cache --force`.
- Checks:
  with `noto-fonts-cjk` and `inter-font` installed in the run container,
  both tests passed under Wine (`keep/run-b.log`,
  0.427 s and 0.434 s).
  Both also pass on Linux with the `DeckGeometryWindow` change (`keep/linux-deck-1.log`);
  a before-change Linux run was not made,
  so the identical pixel numbers were not compared.

### A climbing path compared two spellings

- Symptom:
  `named_paths::tests::a_path_that_climbs_is_resolved` returned `Z:\...`
  where the test expected `\\?\Z:\...`.
- Cause:
  `std::path::absolute` resolves `..` on Windows,
  so the look returns the plain drive spelling,
  while `std::fs::canonicalize` returns the verbatim spelling.
  Wine and Windows both do this;
  the test compared spellings.
- Fix:
  the test canonicalizes both the looked root and the looked selection before comparing.
  Passed under Wine (`keep/run-b.log`,
  0.085 s).

### The hidden motion window has no display under Wine

- Symptom:
  `system_motion::of_this_system::tests::what_windows_answers_is_told_at_once_and_at_every_change`
  failed with `the hidden window: Disconnected`.
- Cause:
  the headless Wine container sets no X11 display,
  so `CreateWindowExW` cannot create the window and the listening thread ends.
  Run inside `xvfb-run -a`,
  the same test passed (`keep/diag-3.log`,
  `XVFB_MOTION=0`).
- Fix:
  the test returns early under Wine with one sentence.
  Wrapping the whole Wine test runner in `xvfb-run` was not tried.
  Passed as a skip under Wine (`keep/run-b.log`,
  0.086 s).

### Late answer tests and the delete-pending name

- Tests:
  `controller_folder_questions::tests::a_playing_track_removed_is_told_when_the_late_answer_comes`
  and `refresh_scale_tests::one_added_and_one_deleted_file_in_a_million_tracks_edit_the_list_in_place`.
- Cause:
  both remove a file and expect a later look to see it gone.
  Under Wine a deleted file whose handle is still open keeps its directory name;
  the playing track's decoder holds it in the first test,
  and in the second the file was just measured by the warming sweep.
  Which handle still held the scale test's file in the failing run was not proven;
  that test passed in one run of three.
- Fix:
  both return early under Wine with one sentence,
  as the two earlier delete-pending tests do.

### A rescan test removed a file the warming sweep still held

Checked 2026-12-29T19:34:47-05:00 by Claude on a rented Beam machine.

- Symptom:
  the nightly `test.windows-gnu` job of run 52520269677 failed once with
  `assertion failed: !controller.queue.tracks().contains(&b)` at `src/controller_tests.rs:402` in
  `controller::tests::rescan_reflects_disk_and_preserves_selection_by_path`.
- Cause:
  a rescan that changes the list starts a warming measurement sweep
  (`package/music-player/desktop-app/src/controller_refresh.rs:523`,
  `self.start_queue_measurement();`).
  The sweep measures the fixtures on other threads.
  With a planted 5 s delay after the `b.flac` handle opened in `decode::open`,
  and a 500 ms delay after the sweep was spawned,
  the test failed at the same assertion under Wine while the delay was held.
  Wine keeps a deleted file's directory name listed until its last handle closes,
  as the section "Wine keeps a deleted open file's name visible" records;
  Windows removes the name at once.
  So a person cannot meet this in the program,
  only the Wine test can.
- Fix:
  after the first rescan,
  the test waits for the sweep's terminal `SweepReport::Progress` report for that generation before it removes `b`
  (`package/music-player/desktop-app/src/controller_tests.rs:387`).
  That report is sent after the sweep's workers have ended and closed their
  files (`package/music-player/desktop-app/src/measure.rs:432` to `:442`).
  The same planted-delay run then passed under Wine.
  No fixed pause and no Wine skip was added;
  the test still runs on Windows and on the other systems.

### The ui_search_ingest tests hung joining the service threads under Wine

Three tests hung for 300 s every Wine run:
`an_answer_to_an_older_query_is_dropped`,
`an_applied_answer_writes_a_state_line_with_the_query_and_the_highlighted_result`
and `no_match_is_not_claimed_before_the_scan_is_complete`.

- Cause:
the test bodies finish and their last `Arc<SearchService>` drops on the test thread at exit.
`SearchService::shutdown` sends `Stop` to the worker and the streamer and joins both.
The threads wake from `std::sync::mpsc` receives and return from their closures,
but under Wine Rust's `JoinHandle::join`,
  which is `WaitForSingleObject(handle, INFINITE)`
(`library/std/src/sys/thread/windows.rs:64` of the nightly toolchain),
never returns for a thread that was parked in `std::sync::mpmc`'s thread-local `Context` wait.
The other two tests of the file end before their feed thread drops its clone,
so their process exits without running `shutdown`.
- Proof:
temporary prints with a 10 s watchdog (`keep/diag-trace-3.log`,
  `keep/diag-trace-4.log`) show the whole body ending at `older:test-done`,
then `service:shutdown:before-stop`,
  `worker:stop`,
  `stream:stop`,
`worker:closure-after-work` and `stream:closure-after-loop`,
and the watchdog repeating `last step: service:shutdown:before-join` at handle 0 (`ThreadId(4)`,
  the worker).
A probe thread woken from `std::sync::mpsc::Receiver::recv` also hung at join under Wine (`keep/diag-trace-6.log`),
while a plain thread that slept and exited joined fine (`keep/diag-trace-5.log`).
- Fix:
`Scan::new` in `src/ui_search_ingest_tests.rs` leaks one service handle under Wine only,
so the test process exits without running that join;
Windows and the other systems still drop and join normally.
An early return was not used.
- Checks:
the whole Windows suite under Wine on commit `5ef9512ef37`,
2026-12-25T11:10:00-05:00,
16 processors,
the container image as it was before the fonts were added:
2,377 tests run in 140 s,
2,375 passed,
none ran into its limit.
The two that failed:
`controller_flow::tests::removing_the_selected_file_reports_it_and_stops_playback`,
which removes a file the decoder holds open and returns early under Wine since then,
and `ui_deck_mode_tests::a_cut_shuffle_name_balances_its_drawn_head_and_tail`
(`the drawn head 15 px and tail 29 px are balanced around the ellipsis`),
whose cause is not named;
whether the image with the fonts draws it evenly is for the next run of `test.windows-gnu` to show.
`controller_audio::position_tests::a_paused_player_does_not_start_the_next_format_until_play_resumes`
timed out once in a previous whole-suite run and passed both alone and in the targeted run (`keep/run-b.log`).
