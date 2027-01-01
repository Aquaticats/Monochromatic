# Typing Chinese with fcitx in the music player's Freya trial window

**Unapproved and non-final.**
Written by Claude on 2026-12-31.
The owner has not judged this record.
It answers the input-method part of
[D220](../../package/music-player/design/decisions.md)
for the Freya trial window
(`package/music-player/desktop-app-freya-trial`)
beside the Slint window,
and lays its numbers beside
[the Slint window's record](music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31.md).
Both records use the same steps,
the same words,
the same scales and the same light and dark schemes,
through
[the script beside both records](music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31.ts).

## What was measured, with what

- **Written by Claude** on the worktree branch
  `docs/audit-the-freya-window-beside-slint-window-typing-chinese`,
  which started from
  `try/music-player-desktop-window-in-freya-its-controls-have-names-and-take-the-keyboard`
  at `02bcf1c60bb`.
  The branch merged
  `docs/audit-typing-chinese-with-fcitx-in-the-player-measured-again`
  at `71ac5b9ba92` in `b57c51e8219`;
  that merge brings the Slint review branch at `83d62be20b0`
  and the nested session's candidate placement at `8d4a176c0f1`.
- The Freya trial window:
  `package/music-player/desktop-app-freya-trial/target/debug/music-player-freya-trial`,
  built with `cargo build --locked --offline` at 2026-12-31T21:53:01-05:00
  from `package/music-player/desktop-app-freya-trial`,
  with Freya pinned to
  `0ee44e37477b1d6198cfeb8ae074bd44dfa9fdf7` (0.6.0-alpha.6).
- The Slint player for the extra steps only:
  `package/music-player/desktop-app/target/debug/music-player`,
  built with `cargo build --locked --offline` at 2026-12-31T21:02:31-05:00
  from the same merged tree;
  its code at `package/music-player/desktop-app` is the code of `83d62be20b0`.
  The Slint window's main table on the other record comes from
  that record's own runs,
  and every number here names the file it rests on.
- The nested Wayland session:
  `package/nested-wayland-session/cli/target/debug/monochromatic-nested-wayland-session`,
  built with `cargo build --locked --offline` at 2026-12-31T21:17:56-05:00
  from `8d4a176c0f1` plus this branch's key-queue fix in `b7cddc76d7c`.
  Every run used `--headless --gpu software`,
  a private `HOME` and XDG folders,
  its own runtime folder and its own fcitx bus and folders,
  so the owner's running fcitx,
  `~/.config/fcitx5` and `kwinrc` were never touched.
  `fcitx5` is 5.1.25 and `fcitx5-wayland-launcher` is installed.
- The machine:
  this repository's workstation,
  with six logical CPUs and Mesa llvmpipe software rendering,
  no host name recorded in this file.
  No rented machine was used:
  the binaries had to drive the local nested compositor and private fcitx.
  Every build and every run ran in its own capped
  `systemd-run --user --scope --slice=agent-work.slice`
  with `MemoryMax=6G`;
  the runs used `CPUQuota=200%`,
  and the final latency runs `CPUQuota=500%`.
- The Freya trial has one text field:
  the Search field in the header.
  It has no template editor and no number stepper;
  those are Slint fields and are on the Slint record.
  The Freya runs started the window with no arguments,
  so it drew its own invented library of forty songs
  (invented folders and invented titles,
  no files on disk).
  The extra Slint runs used the invented folder of four songs
  copied from the desktop player's fixture tones.
- Every ordinary run is one real `node` invocation of the shared script
  with `--kind freya`,
  `--field` left unset,
  and the program and compositor paths named on its command line.
  The extra steps ran with `--extra yes`:
  compose in the middle of a text,
  choose by mouse,
  resize to the right and lower edges,
  and record the time from a key to its letter.
  The latency runs used `--latency-only yes`.
- The pictures and the `results-*.json` of every run named here stand in
  `music-player-typing-chinese-with-fcitx-in-the-freya-window-2026-12-31-pictures/`.

## What was mended to measure Freya fairly

- The trial's window now reads `MUSIC_PLAYER_COLOR_SCHEME=light|dark`
  as the Slint window does
  (`package/music-player/desktop-app/src/color_scheme.rs`),
  in `scheme_from_env` at
  `package/music-player/desktop-app-freya-trial/src/window.rs:544`,
  which passes the override through `WindowOptions` to `active_scheme` at
  `package/music-player/desktop-app-freya-trial/src/window.rs:588`;
  the shared script sets that variable for `--kind freya` too
  (`doc/audit/music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31.ts:432`).
  Without it Freya drew light in the dark runs,
  because `winit-wayland` 0.31.0-beta.5 returns `None` from `system_theme`
  (`src/event_loop/mod.rs:756` of that crate).
  The new test `the_scheme_override_draws_the_dark_canvas`
  failed in `f2915e833ee` before this change
  and passed in `8fc7ecadf45` after it;
  it now passes the scheme in `WindowOptions` instead of writing the process
  environment,
  so it cannot disturb the other window tests.
- The trial's window now writes one `ui_state {...}` line to standard error
  when its view,
  Search focus or focused node changes,
  in `emit_ui_state` at
  `package/music-player/desktop-app-freya-trial/src/window.rs:669`,
  with the field names the Slint player's state line uses
  (`search_query`,
  `current_index`,
  `playing`,
  `focus`,
  `route`).
  The shared script reads that line for both programs,
  so the same checks and the same stored state work for Freya.
- The nested Wayland session now sends keys to the focused window
  while no text field is enabled:
  `send_key` in `package/nested-wayland-session/cli/src/input.rs:289`
  queues keys only when a text field is enabled and fcitx has not yet grabbed
  the keyboard.
  Before this change the `f` shortcut that opens Freya's Search field
  was queued forever,
  because fcitx requests its keyboard grab only after a text field enables
  text input,
  so no key typed before any text field was enabled reached the focused
  program.
  The new test `a_key_before_any_text_field_reaches_the_hosted_program`
  failed in `660f586b4b0` before the change
  and passed in `b7cddc76d7c` after it.
  The package README sentence about keys reaching fcitx first was corrected
  in the same commit.
- No Slint code,
  control layout or text-editing code was changed.
  These three mends are harness and window-backend support only:
  the trial's colour-scheme override,
  its state log line,
  and the nested session's key queue.

## The table: Fcitx 5 with Pinyin, light

`yes` means the step behaved as the Slint record's table says.
Every cell is one real run of the shared script at that scale;
the dark runs of the same method and scale gave the same cells and numbers,
and are in the `results-*-dark.json` files.

| Step | Search s1 | Search s1.5 | Search s2 |
| --- | --- | --- | --- |
| Compose `nihao` | yes | yes | yes |
| Grow `ni` then `hao` | yes | yes | yes |
| Backspace | yes | yes | yes |
| Space chooses | yes | yes | yes |
| Digit 2 chooses | yes* | yes* | yes* |
| Enter chooses | yes | yes | yes |
| Escape, first press | hides candidates, stays | yes | yes |
| Escape, second press | leaves Search and clears query | yes | yes |
| Click elsewhere | loses composition and un-focuses | yes | yes |
| Song change while composing | not run for Freya by the script | same | same |
| Resize to 900 by 600 while composing | keeps preedit and candidate | yes | yes |
| Own keys `m`, Left, Down while composing | quiet | quiet | quiet |
| Search while composing | query empty, rows stay | same | same |

`*` Shuangpin digit 2 timed out in Search at every scale in light and dark
and in the launcher runs,
exactly as on the Slint record;
no run played,
opened or closed anything on that key.
The `song-change` cell is a gap of the script's untested Freya branch:
`freyaFields` sets `songChange: false`,
so the run records `no song control is visible beside this field`;
the trial does have a Next button in its deck.

### What the numbers say

- The unfinished text is drawn **underlined** in the Freya window,
  with the caret line under the letters:
  `search-fcitx-pinyin-scale-1-compose.png`.
  Freya's `Input` applies `TextDecoration::Underline` to the preedit span
  (`crates/freya-components/src/input.rs:953` of the pinned Freya checkout).
  The Slint 1.19.1 window still draws the same unfinished text with its
  selection colours on the Slint record;
  Freya does not share that fault.
- The caret rectangle Freya reports is the whole focused Search field,
  not a one-pixel text caret:
  `caret=363,8,721,40` at 1100 by 700 in every run and at every scale.
  The width 721 is the field's width inside the header's sixteen-pixel right
  padding,
  ending at x=1084;
  the left edge 363 follows the heading and the twelve-pixel gap.
  Freya passes the focused node's `layout_node.visible_area()` to
  `update_ime`
  (`crates/freya-winit/src/window.rs:266` to `:272` of the pinned Freya checkout),
  so no caret position inside the text reaches the compositor.
- The candidate window stands **below the whole Search field**,
  with `candidate.x = caret.x = 363` and
  `candidate.y = caret.y + caret.height = 48`,
  so it covers none of the typed text:
  `search-fcitx-pinyin-scale-1-compose.png`.
  Its width follows fcitx's candidate list:
  Search at scale 1 gave `363,48,306,33` for `ni`,
  `363,48,339,33` for `ni hao`,
  `363,48,336,33` for `ni ha`,
  and `363,48,378,33` after earlier commits in the same run.
  Shuangpin gave `363,48,309,33`,
  `363,48,349,33` and
  `363,48,322,33`.
  Growing the composition changes neither the reported caret
  (`363,8,721,40` from `ni` to `ni hao`) nor the candidate's left edge;
  in the picture the unfinished letters stay visible above the list.
  The Slint record's fault 2 is the candidate staying at the insertion point
  before the preedit;
  Freya's fault is different:
  its candidate does not move to the insertion point or to the end of the
  text at all,
  because the whole field is reported as the caret.
- Near the right edge the candidate moves left and stays on screen.
  At 600 by 600 the Freya candidate became `222,48,378,33`,
  right edge 600
  (`search-fcitx-pinyin-scale-1-edge-right-600.png`).
  At 900 by 600 the candidate stayed `363,48,378,33`,
  right edge 741 inside the 900 screen
  (`search-fcitx-pinyin-scale-1-edge-right-900.png`).
  The reported caret did not change in either resize:
  it stayed `363,8,721,40`,
  including its old 721 width after the screen shrank to 600.
  Freya refreshes the IME rectangle on accessibility updates only;
  a resize did not send a new caret rectangle in these runs.
  The candidate placement still followed the caret's x and y,
  so the old width did not move the popup here.
- Near the lower edge the candidate is clamped inside the screen.
  At 1100 by 70 the candidate became `363,37,378,33`,
  bottom 70
  (`search-fcitx-pinyin-scale-1-edge-lower.png`);
  its top edge overlaps the bottom of the forty-pixel field by eleven pixels
  because the whole field is the caret rectangle.
  The composition survived the resize and the candidate returned to
  `363,48,378,33` when the screen returned to 1100 by 700.
- Space,
  digit 2 and Enter changed only the committed text of the field:
  Search's query became `你哈` for Space,
  `nihal` for digit 2 after the shortened `ni ha`,
  and `niha` for Enter,
  with `route` still `Search`,
  `current_index` still null and `playing` still false before and after
  in every choosing run
  (`results-freya-fcitx-*-scale-*.json`).
  The Freya field showed no separate results page while composing:
  the query stayed empty and the track rows stayed on screen
  (`search-fcitx-pinyin-scale-1-search-while-composing.png`).
- Backspace took one letter from the unfinished text
  (`ni hao` to `ni ha`) in every field and scale;
  it never removed committed text.
- While composing,
  `m` went into the unfinished text (`ni ha m`),
  Left moved the candidate choice inside fcitx,
  and Down changed neither the Search focus ring nor playback:
  `beforeState` and `afterState` kept the same `playing` and `current_index`
  in every `single-keys` run.
- The first Escape hid the candidate list and left the unfinished text
  and `enabled=yes` in the answer
  (`search-fcitx-pinyin-scale-1-escape-first.png`);
  the second Escape left Search,
  set `enabled=no`,
  cleared the preedit and made the state `route=Player`,
  `focus=other`.
  Clicking elsewhere at 100,200 also lost the unfinished text without
  committing it and turned `enabled` to `no`
  (`search-fcitx-pinyin-scale-1-click-elsewhere.png`);
  that point is on a folder name row in the Freya window.
- The dark runs gave the same logical rectangles and the same cells.
  The pictures show the dark canvas and the same candidate placement:
  `search-fcitx-pinyin-scale-1-dark-compose.png`,
  `search-fcitx-shuangpin-scale-1-dark-compose.png`.
  The scales 1.5 and 2 pictures are 1650 by 1050 and 2200 by 1400 pixels
  with the same logical numbers:
  `search-fcitx-pinyin-scale-1.5-compose.png`,
  `search-fcitx-pinyin-scale-2-compose.png`.

## The other launch methods and Shuangpin

- `launcher-pinyin` at scale 1 in light behaved as `fcitx-pinyin`:
  same preedit,
  same `363,48,306,33` first candidate,
  same choosing and same two-Escape ending
  (`results-freya-launcher-pinyin-scale-1.json`,
  `search-launcher-pinyin-scale-1-compose.png`).
- `launcher-shuangpin` at scale 1 in light behaved as `fcitx-shuangpin`:
  `ni ha o` preedit,
  `363,48,349,33` candidate,
  Space and Enter chose and committed,
  and digit 2 timed out with no commit
  (`results-freya-launcher-shuangpin-scale-1.json`).
- Shuangpin in the main matrix composed `ni ha o`,
  narrowed to `ni ha` after the script's Ctrl+A and Backspace before choosing,
  and gave the same `你哈` commit on Space and the same raw letters on Enter
  as Pinyin;
  only digit 2 timed out.

## The extra steps the brief names

These steps ran with `--extra yes` at scale 1 in light with `fcitx-pinyin`,
once for the Freya trial and once for the Slint window with the same script,
and are stored in
`results-freya-extras-fcitx-pinyin-scale-1.json` and
`results-slint-extras-fcitx-pinyin-scale-1.json`.

- **Into the middle of a text.**
  After committing `你好`,
  one Left arrow put the caret between its characters
  in both windows.
  Typing `nihao` then drew the unfinished `ni hao` in the middle:
  the Freya picture shows `你ni hao好` with `ni hao` underlined
  (`search-fcitx-pinyin-scale-1-middle-compose.png`);
  the Slint picture shows the same insertion with its selection-coloured
  preedit (`slint-search-fcitx-pinyin-scale-1-middle-compose.png`).
  Backspace gave `你ni ha好` in both
  (`search-fcitx-pinyin-scale-1-middle-backspace.png`,
  `slint-search-fcitx-pinyin-scale-1-middle-backspace.png`).
  The first Escape hid the candidates and left the unfinished text in both;
  the second Escape left Search in both,
  but Freya cleared the query and returned to the player list,
  where the Slint state kept `search_query` as `你好` while leaving Search.
  Clicking elsewhere in the middle of a word discarded the unfinished `ni`
  without committing it in both;
  Freya's point landed on a folder row and un-focused Search,
  while Slint's landed on its search-back button
  (`search-fcitx-pinyin-scale-1-middle-click-elsewhere.png`,
  `slint-search-fcitx-pinyin-scale-1-middle-click-elsewhere.png`).
- **Choosing by mouse.**
  The script read the candidate rectangle and clicked its first item:
  at 393,65 in Freya and 644,62 in Slint.
  Both committed the first candidate `你好` with preedit emptied,
  the query `你好`,
  and `playing` and `current_index` unchanged
  (`search-fcitx-pinyin-scale-1-mouse-compose.png` and
  `search-fcitx-pinyin-scale-1-mouse-chosen.png`;
  `slint-search-fcitx-pinyin-scale-1-mouse-compose.png` and
  `slint-search-fcitx-pinyin-scale-1-mouse-chosen.png`).
- **The right and lower edges.**
  Freya kept its composition through every resize and clamped the candidate
  to the right edge 600 and the bottom edge 70,
  as the numbers under "What the numbers say" record,
  with the old 721-wide caret rectangle still reported.
  Slint at 900 by 600 moved its text caret and candidate left
  (`caret=514,26,1,19`,
  `candidate=514,45,378,33`)
  and kept the composition
  (`slint-search-fcitx-pinyin-scale-1-edge-right-900.png`).
  At 600 by 600 and at 1100 by 70 the Slint Search field lost focus,
  set `enabled=no` and dropped its candidate while the stale `ime` answer
  still held `preedit=ni hao`
  (`slint-search-fcitx-pinyin-scale-1-edge-right-600.png`,
  `slint-search-fcitx-pinyin-scale-1-edge-lower.png`);
  so the lower-edge clamp could not be compared on Slint's Search field,
  while Freya reached it and clamped.
- **The time from a key to its letter on the screen.**
  Each timed run recorded BMP frames at 60 fps,
  sent one `n` key,
  and looked for the first frame whose field drew the letter `n`;
  a frame write time brackets the capture between the previous and the
  changed frame.
  The recorder achieved 54.6 to 57.2 frames a second at 1100 by 700,
  with no dropped frames in any of the timed runs.
  The file of the first frame carrying the letter was written
  between 37 and 68 ms after the key,
  between 24 and 55 ms,
  and between 48 and 52 ms after the key for Freya;
  for the Slint window the same interval was 13 to 31 ms,
  19 to 35 ms,
  and 27 to 45 ms.
  The run-to-run spread is wider than the difference between the two windows,
  so these numbers show the order of magnitude only,
  and the recorder's write time is an upper bound on the drawn frame.
  The full per-run numbers are in `results-latency-measurements.json`.

## What is wrong, and whose it is to mend

1. **The candidate list is anchored to the whole Search field,
   not the caret.**
   Evidence:
   `caret=363,8,721,40` in every run and
   `candidate=363,48,...` below the field for every composition,
   and the 721 width left over after the screen shrank to 600.
   Place:
   pinned Freya's `crates/freya-winit/src/window.rs` lines 266 to 272 pass
   `layout_node.visible_area()` to `update_ime`;
   the trial only configures Freya's `Input`
   (`SearchField` in `package/music-player/desktop-app-freya-trial/src/window.rs`).
   **Freya,
   not the trial.**
   The trial cannot supply a text caret because Freya's `Input` exposes none.
   The effect on this field is that the candidate stands at the field's left
   edge and below it,
   never on the typed letters;
   at the lower clamp it overlaps the field's bottom by eleven pixels.
2. **The reported caret rectangle is not refreshed on a window resize.**
   Evidence:
   after resizing from 1100 by 700 to 900 by 600 and to 600 by 600,
   the `ime` answer still gave `caret=363,8,721,40`,
   while the picture showed the field narrowed with the window.
   Place:
   pinned Freya's `process_accessibility_update` sends `update_ime`
   only when an accessibility update runs
   (`crates/freya-winit/src/window.rs:267`);
   the trial made no resize request for IME.
   **Freya,
   not the trial.**
   Candidate placement still worked in these runs because its x and y did
   not change,
   but a different layout or a real compositor using the
   rectangle's width would see the stale value.
3. **The unfinished text is underlined,
   not drawn as a selection.**
   Evidence:
   the compose pictures,
   `TextDecoration::Underline` at
   `crates/freya-components/src/input.rs:953`.
   **Not a fault of Freya here;**
   this is better than Slint 1.19.1's selection-coloured preedit on the
   Slint record.
4. **The second Escape clears the query in Freya where Slint keeps it.**
   Evidence:
   `results-freya-extras-fcitx-pinyin-scale-1.json` has
   `secondEscapeState.search_query` empty and `route=Player`;
   `results-slint-extras-fcitx-pinyin-scale-1.json` has `search_query`
   `你好` with `route=Player`.
   Place:
   `handle_window_key` in
   `package/music-player/desktop-app-freya-trial/src/window.rs` clears the
   query on Escape while Search holds the keyboard.
   This matches the trial README's keyboard rule;
   record it as a difference between the windows,
   not as a fault.
5. **Slint's Search field loses focus and its candidate when resized to
   600 by 600 or 1100 by 70 while composing;
   Freya keeps composing.**
   Evidence:
   `slint-search-fcitx-pinyin-scale-1-edge-right-600.png`,
   `slint-search-fcitx-pinyin-scale-1-edge-lower.png`,
   `results-slint-extras-fcitx-pinyin-scale-1.json`.
   **Slint,
   not the trial**;
   its lower-edge clamp was not measurable here because of it.
6. **Shuangpin digit 2 times out in Search in both windows.**
   Same finding as the Slint record;
   the candidate and commit behavior is fcitx's Shuangpin list,
   and no window action happened on the key.
7. **The Freya trial's `song-change` step was not run.**
   The shared script's Freya field spec turns it off;
   this is a gap of the script,
   not a missing deck control.

## Pictures

All pictures and result files stand in
`music-player-typing-chinese-with-fcitx-in-the-freya-window-2026-12-31-pictures/`.
The decisive ones named by this record are:

- Search composing at scale 1,
  with the candidate below the field and the
  unfinished text underlined:
  `search-fcitx-pinyin-scale-1-compose.png`
- Search composing at scales 1.5 and 2:
  `search-fcitx-pinyin-scale-1.5-compose.png`,
  `search-fcitx-pinyin-scale-2-compose.png`
- Search composing in dark and with Shuangpin:
  `search-fcitx-pinyin-scale-1-dark-compose.png`,
  `search-fcitx-shuangpin-scale-1-compose.png`,
  `search-fcitx-shuangpin-scale-1-dark-compose.png`
- First Escape in Search,
  candidates gone and preedit kept:
  `search-fcitx-pinyin-scale-1-escape-first.png`
- Space committed `你哈` and Search answered with no results:
  `search-fcitx-pinyin-scale-1-space.png`
- Backspace,
  click elsewhere,
  resize to 900 by 600,
  the player's own keys
  and Search while composing:
  `search-fcitx-pinyin-scale-1-backspace.png`,
  `search-fcitx-pinyin-scale-1-click-elsewhere.png`,
  `search-fcitx-pinyin-scale-1-resize.png`,
  `search-fcitx-pinyin-scale-1-single-keys.png`,
  `search-fcitx-pinyin-scale-1-search-while-composing.png`
- The launcher-pinyin compose and its candidate:
  `search-launcher-pinyin-scale-1-compose.png`
- Middle-of-text composition,
  Backspace,
  Escape and click elsewhere:
  `search-fcitx-pinyin-scale-1-middle-compose.png`,
  `search-fcitx-pinyin-scale-1-middle-backspace.png`,
  `search-fcitx-pinyin-scale-1-middle-escape.png`,
  `search-fcitx-pinyin-scale-1-middle-click-elsewhere.png`,
  `slint-search-fcitx-pinyin-scale-1-middle-compose.png`,
  `slint-search-fcitx-pinyin-scale-1-middle-backspace.png`,
  `slint-search-fcitx-pinyin-scale-1-middle-escape.png`,
  `slint-search-fcitx-pinyin-scale-1-middle-click-elsewhere.png`
- Choosing by mouse,
  before and after,
  in both windows:
  `search-fcitx-pinyin-scale-1-mouse-compose.png`,
  `search-fcitx-pinyin-scale-1-mouse-chosen.png`,
  `slint-search-fcitx-pinyin-scale-1-mouse-compose.png`,
  `slint-search-fcitx-pinyin-scale-1-mouse-chosen.png`
- The right and lower edges,
  Freya and Slint:
  `search-fcitx-pinyin-scale-1-edge-right-900.png`,
  `search-fcitx-pinyin-scale-1-edge-right-600.png`,
  `search-fcitx-pinyin-scale-1-edge-lower.png`,
  `slint-search-fcitx-pinyin-scale-1-edge-right-900.png`,
  `slint-search-fcitx-pinyin-scale-1-edge-right-600.png`,
  `slint-search-fcitx-pinyin-scale-1-edge-lower.png`
- Every run's numbers are in the `results-*.json` files beside these
  pictures.

## What was not measured

- The Freya trial has no template editor or number stepper;
  their IME behavior exists only in the Slint window.
- The `song-change` step beside Search,
  as named under the faults.
- The narrow template page and wrapped continuation-line carets,
  which belong to Slint's template field and are on the Slint record.
- A real KWin desktop compositor:
  every run used the repository's headless nested Wayland session.
- The lower-edge clamp of Slint's Search field,
  because that window lost focus at the heights where the clamp would occur.
- Changing the output scale while composing;
  the scales were set at start and the resize step changed size only.
- Freya's performance on Windows and macOS,
  and its X11-free build:
  Windows and macOS are out of scope,
  and the pinned Freya still links X11
  as the trial README records.

## For the decision record

Sentence for D220's follow-up,
for the coordinating session to record:
Chinese input in the Freya trial's Search field works through fcitx at scales
1,
1.5 and 2,
in both Pinyin and Shuangpin,
in light and dark,
with the unfinished text underlined,
the candidate list clamped inside the right and lower edges and covering no
typed text,
and Space,
digit,
Enter and mouse choosing changing only the query;
the Freya-side faults are that the candidate is anchored to the whole Search
field instead of the caret and the reported caret rectangle is not refreshed
on resize,
while the nested session needed its pre-text-field key queue fixed and the
trial needed the Slint window's colour scheme override for dark runs.
