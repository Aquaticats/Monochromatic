# The Freya trial window beside the Slint window on Windows and the Mac

Status:
unapproved and non-final.
Written by Claude.
Owner acceptance,
rejection or edits:
none recorded yet.
The record covers GitHub run `53080999783`
of `.github/workflows/music-player-tests-on-windows-and-mac.yml`
on branch `docs/audit-the-freya-window-beside-the-slint-window-windows-and-the-mac`
at commit `7bf39acc907`
(started with `gh workflow run music-player-tests-on-windows-and-mac.yml --ref docs/audit-the-freya-window-beside-the-slint-window-windows-and-the-mac`).
The branch had merged `origin/fix/music-player-what-the-review-of-2026-12-31-found`
at `9e7fe8171d8`,
so the Slint window in the run is the review-fix branch's window.
No recommendation is made.

In one sentence for a listener:
the Freya window builds and passes its headless window tests on both systems and opens on the Mac with Metal at Retina scale,
while on the Windows Server 2022 runner with Microsoft's Basic Display Adapter it creates its window on the software driver and had not drawn a first frame after 60 seconds.

## What the run answered

The Windows job ran on `nscloud-windows-2022-amd64-8x16`
(Windows Server 2022 Standard,
10.0.20348,
AMD EPYC-v4,
Microsoft Basic Display Adapter,
1024x768)
for 14 minutes 23 seconds.
The macOS job ran on `nscloud-macos-sequoia-arm64-6x14`
(macOS 15.8.5,
build 24H350,
Apple M5 Pro (Virtual),
arm64)
for 7 minutes 28 seconds.
Both jobs had Rust `1.103.0-nightly (528ecff3e 2026-12-30)`,
Cargo `1.103.0-nightly (02e765c49 2026-12-25)`,
cargo-nextest `0.9.155`
and Apple clang 17.0.0 on the Mac,
installed by the shared desktop action.

### Freya trial window

- It builds on both systems:
  `cargo build --locked --target <target> --bin music-player-freya-trial`
  exited 0 on Windows (41.48 s in the job log) and on the Mac (22.34 s).
  The build downloaded Freya's pinned `freya-skia-bindings 0.105.0-beta.6` prebuilt Skia archive for each target.
- Its window tests over the invented library pass on both systems:
  25 run,
  25 passed,
  1 skipped
  (`a_real_folder_s_engine_process_plays_a_song` was left out because the engine is not the question).
  The run list is the same on both systems and includes
  `a_row_click_plays_that_song`,
  `the_deck_controls_answer_the_player`,
  `the_folder_list_has_its_letters_and_opens_a_folder`,
  `search_shows_results_with_marked_matches`,
  `an_input_method_composition_keeps_its_keys`,
  `leaving_search_gives_the_keyboard_back_to_the_window`,
  `the_opened_window_draws_a_picture_with_songs_in_it`,
  `the_system_s_dark_preference_paints_the_dark_palette`
  and `the_playing_title_is_in_grade_150_and_the_row_is_marked`.
- The headless window's picture with songs in it is committed here for both systems:
  [`freya-window-windows.png`](the-freya-window-beside-the-slint-window-on-windows-and-the-mac/freya-window-windows.png)
  and
  [`freya-window-macos.png`](the-freya-window-beside-the-slint-window-on-windows-and-the-mac/freya-window-macos.png);
  the dark-palette pictures are
  [`freya-window-windows-dark.png`](the-freya-window-beside-the-slint-window-on-windows-and-the-mac/freya-window-windows-dark.png)
  and
  [`freya-window-macos-dark.png`](the-freya-window-beside-the-slint-window-on-windows-and-the-mac/freya-window-macos-dark.png).
  They are 1000x720 PNGs drawn by Freya's testing runner over 40 invented songs.
- On the Mac the real window answered
  (`real-window-probe-light.json` and `-dark.json` in the run artifact):
  graphics driver `Metal`,
  title `Music Player (Freya trial)`,
  scale factor `2.0`,
  surface `2000x1350` physical (`1000x675` logical),
  outer size `2000x1406` physical,
  frame difference `56` physical pixels (28 logical,
  the title bar),
  preferred theme `Some(Light)` in both the light and the dark probe.
  The window requested `1000x720` logical;
  macOS clamped the content height to 675 logical.
  The dark preference set by `defaults write` and `killall Dock` did not change the window's reported theme;
  the headless dark test does show the dark palette when the platform reports `PreferredTheme::Dark`.
- On Windows the real window reached
  `window probe: launching the Freya window`,
  `tree created`,
  `runner created`
  and `window created on Software`,
  then the probe watchdog ended it after 60 seconds with
  `window probe timed out before the window drew its first frame`,
  in the default probe,
  the dark probe,
  the `FREYA_RENDERER=software` probe and the accessibility probe.
  So the window was created with Freya's software driver on the Basic Display Adapter,
  but no first frame was observed.
  Freya's software driver waits on `DwmFlush()` on Windows after presenting
  (`crates/freya-winit/src/drivers/software.rs` lines 103 to 113 in the pinned Freya checkout);
  that is the source I would look at first,
  and this run did not prove it.
  Title bar,
  outer size,
  scale and system theme of the real Windows window therefore could not be read.
- Accessibility:
  the headless Freya accessibility tree was exercised on both systems by the 25 passing tests,
  which find named buttons (`Play`,
  `Pause`,
  `Previous`,
  `Next`),
  named radio buttons (`Repeat`,
  `In order`,
  `Shuffle folder`,
  `Shuffle all`),
  the named `Seek` slider,
  named folder rows and letter buttons,
  and the live status region.
  The external Windows UI Automation read did not run because the real window never wrote its first-frame answer.
  No external macOS AX read was made.
  The Freya build compiled `accesskit_xplat` and `accesskit_windows` on Windows,
  and `accesskit_xplat` on the Mac.

### Slint window

- The last successful run of the Slint window on `fix/music-player-what-the-review-of-2026-12-31-found`
  was `53067405502` at commit `dc09a242738`:
  Windows `music-player` ran 2,529 tests (2,529 passed,
  4 skipped) in 183.962 s in a job of about 10 minutes 8 seconds;
  macOS ran 2,546 tests (2,546 passed,
  4 skipped) in 138.573 s in a job of about 7 minutes 31 seconds;
  every package built from the app passed on both systems.
  The later run `53070275146` at `d69dd4b5aeb` failed one Settings-row test that `f256e050b85` fixed before this run.
- In this run the Slint window's tests passed on both systems too:
  Windows 2,530 tests (2,530 passed,
  4 skipped) in 169.904 s,
  and the packages built from the app passed;
  macOS 2,547 tests (2,547 passed,
  4 skipped) in 138.546 s,
  and the packages built from the app passed.
- Setting `MP_GROWTH_PICTURE_DIR` made Slint's own tests write the window pictures on both systems.
  The narrow 200% song-list pictures are committed as
  [`slint-window-windows.png`](the-freya-window-beside-the-slint-window-on-windows-and-the-mac/slint-window-windows.png)
  and
  [`slint-window-macos.png`](the-freya-window-beside-the-slint-window-on-windows-and-the-mac/slint-window-macos.png),
  and the wide ones as
  [`slint-window-wide-windows.png`](the-freya-window-beside-the-slint-window-on-windows-and-the-mac/slint-window-wide-windows.png)
  and
  [`slint-window-wide-macos.png`](the-freya-window-beside-the-slint-window-on-windows-and-the-mac/slint-window-wide-macos.png).
- The Slint build compiles `i-slint-renderer-femtovg` and `i-slint-renderer-software`
  (`package/music-player/desktop-app/Cargo.toml` line 101);
  Slint's winit backend chooses FemtoVG before the software renderer
  (`i-slint-backend-winit-1.19.1/lib.rs` lines 133 to 165).
  The Windows executable in the earlier run's log imports `opengl32.dll` and `uiautomationcore.dll`.
  The job logs did not print which renderer the real Slint window selected.
- The Slint window's title is the playing track's cleaned title while playing and `Music Player` otherwise
  (`package/music-player/desktop-app/ui/app_window.slint` lines 33 to 37).
  Its startup fit clamps the 480x600 preferred logical size to the monitor's free area on Windows and the Mac
  (`package/music-player/desktop-app/src/window_initial_size.rs` and `main_startup_backend.rs`);
  the `window_initial_size::tests` and `ui_theme::tests` / `color_scheme::tests` passed on both systems.
  Its screen-reader window tests also passed on both systems.
  Those runs used Slint's headless testing backend,
  not a real opened Slint window.

## What was changed for the run

- `74cbb88e98d` added the optional `src/window_probe.rs` Freya plugin,
  the two picture/dark window tests,
  and its Cargo dependency `freya-winit`.
  It changes no listener-facing behaviour of the trial.
- `8b3a7481203` added the workflow step program and changed the Windows/Mac workflow to run it after the shared desktop action,
  upload the evidence and set `MP_GROWTH_PICTURE_DIR` for Slint's own picture tests.
- `931d361d070` and `86528aa1799` fixed the workflow's evidence-folder step after the first run failed on macOS
  (`mkdir: illegal option -- -`;
  the run's failed log is `keep/run-53077386785-failed-steps.log`
  and the first Windows run's failed log is `keep/run-53077386785.log`).
- `568a253b2ab` named the picture and probe variables in the trial README.
- `d45bc0b4ceb` asked the real window for its first frame in the plugin;
  `0da36b3df1b` replaced `serde_json::json!` with a typed serialized record after Clippy refused the macro's internal `unwrap`
  (failed log `keep/beam-clippy-freya-json-macro-failure.log`).
- `7bf39acc907` added the probe stage messages and the Windows software-renderer fallback probe.
- Red-before-green test:
  none.
  These commits add observation and picture capture to the thrown-away trial;
  no listener-facing defect was found and mended.

## What could not be shown

- The real Freya window on Windows did not draw within 60 seconds:
  no Windows title,
  outer size,
  scale,
  system theme,
  graphics device name or live UI Automation tree was read from it.
- The real Freya window on the Mac reported `Some(Light)` in both probes;
  changing the system preference with `defaults write` and `killall Dock` did not reach the window in this run.
- No 150% display scale was set on either runner,
  so the scaled-screen observation is the Mac's 2.0 Retina scale and the Mac's clamping to 1000x675 logical,
  not a 150% Windows screen.
- No engine process was built or run on Windows or the Mac;
  the real-folder engine test was left out and the invented library stood in.
- No real opened Slint window was probed outside Slint's headless testing backend.
- The Mac accessibility tree was not read through the platform AX API.
- The first workflow run's Mac failure was in my evidence-folder step,
  not in the player;
  the fixed step passed in the next run.

## Disagreement with the brief

- The brief names `summary.json` field `lastAssistantText`;
  the previous run's summary indeed has that field.
- The rules file says a run does not dispatch a workflow;
  the brief explicitly asks for `gh workflow run` of this branch's `music-player-tests-on-windows-and-mac.yml`,
  and the three runs named above were started that way.
- The brief says to check review findings in code;
  this brief carried no list of findings for this question,
  so there was nothing to mark wrong or already mended.
