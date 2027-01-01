# The desktop song list on Android from the generator, 2027-01-01

Unapproved and non-final.
Written by Pi on 2027-01-01;
the owner has not checked it.
Decided by none:
this is an audit record of a trial.
Checked by Pi on the rented Beam machine named by the round's prefix
`mp-android-songlist`,
with the commits and logs named below.
The tree leaves the app's handwritten song list in place.

## The answer

No:
as the generator and the generated `Flickable` list stand,
the desktop's `TrackListPane` cannot take the place of Android's handwritten
`LazyColumn` song list.

It draws the invented rows in light and dark,
at 100 and 200 percent text,
and from right to left,
and it moves to a far row at the exact top,
keeps a saved pixel place,
keeps its top row when the width changes,
and lets TalkBack scroll it by its own forward action.
Four measured gaps keep it from replacing the handwritten list:

- At 100,000 songs the generated list does not draw at all.
  The trial's geometry is 7,260,000 logical pixels tall,
  and Compose throws
  `IllegalArgumentException: Can't represent a width of 0 and height of 7260000 in Constraints`
  while measuring the generated `Flickable`.
  The handwritten `LazyColumn` draws a 100,000-row list,
  reports 100000 by 1 in its collection info,
  jumps to row 90,000 exactly,
  and scrolls a 120 px step in 7.0 to 8.4 ms with 589 to 667 kB allocated.
- TalkBack focus stays on the recycled row slot.
  A row node with virtual id 4431 said `Track 000008`;
  after 12 TalkBack forward actions it was the same node id 4431,
  and it now said `Track 000113`.
  The handwritten list cleared its focused row when that row left the tree
  (focus before `Track 000009`,
  focus after null).
- A row with a supporting line is 66 px high in the handwritten list at 100 percent,
  while the generated list drew it 72 px high;
  a two-line title with a supporting line was 90 px against 78 px.
  At 200 percent the generated rows were 57,
  87 and 120 px,
  against 66,
  100 and 142 px.
  The pane pictures differed on 6.53 percent of pixels in light,
  left to right,
  100 percent,
  and 16.06 percent at 200 percent,
  up to 31.33 percent in dark at 200 percent,
  right to left.
- A scroll step at 1,000 rows allocated 1.12 MB on the generated list
  against 0.32 MB on the handwritten one,
  and the generated pane built a pool of 16 row slots
  against the handwritten list's 10 visible row nodes.
  A single row entry allocated 1.12 MB against 0.24 MB.

The generated row itself,
placed inside Android's own `LazyColumn`,
is the smaller and working way forward.
It gives up the desktop `Flickable`'s 16-slot pool,
its two duplicate scrollable accessibility nodes,
and its host-owned exact pixel offset;
Android's `LazyColumn` takes over the count-based extent,
the jump,
the kept place,
the 100,000-row scale
and TalkBack focus.

## What was built

A trial test in the app's test source set,
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/trial/GeneratedSongListTrialTest.kt`,
with its support
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/trial/GeneratedSongListTrialSupport.kt`.
`generateTrialComposeFromSlintKotlin` in
`package/music-player/android-app/app/build.gradle.kts`
writes the desktop's `TrackListPane` from `app_window.slint`
into `build/generated/compose-from-slint/trial-kotlin`
under package `dev.monochromatic.musicplayer.trialgenerated`,
in the test source set only.
The app's own `composeFromSlintScreens` list still holds only `QuarterMark`.

The trial answers `TrackLayout` from a Kotlin model that measures
each name's one-line width and each text kind's line height through
Compose's `TextMeasurer`,
then applies the desktop Rust's
`row_height_with_lines`,
`row_at_px` and `top_of_px` rules.
Above 2,000 rows it estimates widths from character counts as the desktop
`EXACT_WIDTH_LIMIT` does.
It is not the desktop's Rust compiled into Android:
no shared crate or JNI surface was built.
This is a disagreement with the brief's "fed by the same Rust":
the trial measured the generated screen with a stand-in geometry,
and the report names the exact Rust functions to share under
"What is free of the desktop".

The trial supplied one test-only stand-in,
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/trialgenerated/TrialPalette.kt`,
because the generator writes `Palette.colorScheme` from `theme.slint`
without declaring `Palette`.
It also needed three generator fixes found by the trial's first red compile:

- child elements with inline properties get a generated state subclass
  (`row-touch.suppress`,
  `thumb.thumb-width`);
- layout elements apply their written `x` and `y` through
  `layoutModifier`,
  without which a scrolling generated list went blank
  after the first row left the pool;
- `borderColor` is a `Brush` and `colorWithAlpha` has a `Brush` overload.

The generator's own 79 tests,
Clippy and rustfmt passed after those fixes
(`keep/generator-checks-2.log`).
The trial's 8 tests passed on the rented machine
(`keep/trial-run-9.log`).

## Numbers

All times are Robolectric on the rented Beam machine with 8 vCPUs and 24 GB;
the trial pane is 360 by 640 dp at mdpi,
and timings are comparisons of the two lists in one run,
not a phone's times.

### Rows drawn

The invented rows are
`Paper Harbour` (one line,
no supporting line),
`Moss and Lantern` (one line with a supporting line),
`Paper Harbour and the Long Lantern Across the Water` (two lines,
playing),
a three-line title with a supporting line,
a `Quiet Album` header with `3 tracks`,
and `Alpine Window` with a supporting line.
Both lists drew 5 track-row semantics nodes and the same text labels.

- At 100 percent,
  left to right,
  light:
  generated row heights `[48, 72, 78, 78, 72]`,
  handwritten `[48, 66, 90, 90, 66]`.
  The handwritten long title took 2 lines and was ellipsized on line 2;
  generated model lines were `[1, 1, 2, 2, 1]`.
  Differing pixels:
  15,055 of 230,400 (6.53 percent).
- Light,
  right to left,
  100 percent:
  17,709 differing pixels (7.69 percent).
- Light,
  200 percent:
  generated `[57, 87, 120, 120, 87]`,
  handwritten `[66, 100, 142, 142, 98]`;
  36,994 differing pixels (16.06 percent) left to right,
  38,543 (16.73 percent) right to left.
- Dark,
  100 percent:
  39,811 differing pixels (17.28 percent) left to right,
  42,056 (18.25 percent) right to left.
- Dark,
  200 percent:
  70,620 differing pixels (30.65 percent) left to right,
  72,185 (31.33 percent) right to left.

### Frame and row work at 1,000 rows

The generated geometry measured 2,003 Compose texts
(2,000 one-line widths and 3 line heights),
was exact rather than estimated,
and reported 72,600 logical pixels total.
The generated pane built 16 row slots,
of which 9 had visible bounds;
the handwritten list had 10 visible row nodes.

Twelve alternating 120 px scroll steps:
generated median 15.716 ms with 1,120,776 bytes per step,
handwritten median 10.110 ms with 316,592 bytes.
Across the trial runs the generated median was 12.4 to 15.7 ms
against handwritten 9.4 to 10.3 ms,
and generated bytes about 1.09 to 1.14 MB against 0.30 to 0.32 MB.
One handwritten outlier (165.8 ms) stayed in the per-step log.

- One row entering (a 48 px scroll):
  generated 14.957 ms and 1,124,840 bytes;
  handwritten 6.991 ms and 238,576 bytes.
- A song change (flipping the playing flag on one row):
  generated 6.733 ms and 571,904 bytes;
  handwritten 3.059 ms and 104,664 bytes.
- Narrowing both panes from 360 to 240 dp at row 500:
  both kept row 500;
  the geometry made no new Compose text measurements (2,003 before and after,
  0 on the width change);
  the combined Compose change took 55.862 ms and 10,867,728 bytes.

### 100,000 rows

The geometry estimated all widths and measured only the 3 line heights,
producing 7,260,000 logical pixels in 479.8 to 555.3 ms
and about 100.5 MB allocated.
Then the generated list failed Compose's constraints with the exception quoted
in "The answer";
there is no generated accessibility tree at 100,000 rows.
The handwritten list's collection info was 100000 by 1,
it jumped to row 90,000,
and four 120 px scroll steps took 7.0 to 8.4 ms with 589 to 667 kB each.

### Jump, place, restart, turn and fling

- Jump from row 0 to row 900 of 1,000:
  generated first visible row 900 at top 0.0;
  handwritten first visible row 900.
- Saved offset 36,317 px (row 500 plus 17 px) on a fresh generated state:
  the model restored row 500 with delta 17 px;
  the UI restart test restored first visible row 500
  with `TrackLayout.scrollY` -36,317.
  The handwritten `LazyColumn` in the trial reset to row 0 after reconstruction
  when no song played,
  because `trackListPane`'s page effect opens the page at its start
  (the app's real restart path with a playing row was not measured).
- Narrowing 360 to 240 dp:
  the model kept the old top row at the same row and reported 0 new measurements;
  the UI kept row 500 in both lists.
- Same swipe from the top (y 500 to 100,
  200 ms) on 1,000 rows:
  generated ended at first visible row 5,
  handwritten at row 14,
  both at top 0.0.

### TalkBack

At 1,000 rows:

- Generated:
  77 accessibility nodes;
  the node with content description `Tracks` was `android.view.View`
  with `CollectionInfo` 1000 by 1;
  there were two scrollable nodes with the same bounds
  `Rect(0, 0 - 360, 640)`.
- Handwritten:
  42 nodes;
  `CollectionInfo` 1000 by 1 on a `android.view.View` with no content
  description;
  one scrollable node `Rect(360, 0 - 720, 640)`.
- Neither tree gave a Compose `Role.List` value:
  `AccessibleRole.List` maps to no Compose role and the class is
  `android.view.View` in both.
  The collection count is present in both,
  so TalkBack gets the same 1000-item collection state;
  the generated list alone also carries the label `Tracks`.
- TalkBack's own `ACTION_SCROLL_FORWARD` returned true 12 times,
  moved the generated list from first reported row about 0 to 105
  while 16 rows were built,
  and drew rows 105 to 120.
  The handwritten list also returned true 12 times.
- Focus reuse:
  described in "The answer".
  The generated node id 4431 changed from `Track 000008` to `Track 000113`
  on that same id;
  the handwritten focused row id 4230 became gone (focus and the same node
  read null).

## What is free of the desktop in `src/ui_lists`

Read from
`package/music-player/desktop-app/src/ui_lists/` and
`package/music-player/desktop-app/src/ui_screen_scroll.rs`.

Free of Slint and the window,
and able to be one shared crate:

- `track_lines.rs`:
  `RowTextWidths`,
  `LineStyle`,
  `TEXT_INSET_PX`,
  `text_width_for_pane`,
  `estimate_width`,
  `lines_for_width`,
  `row_lines_from_widths`,
  `estimate_row_widths`.
  They depend only on a plain row with `kind`,
  `title` and `supporting`.
- `ui_screen_scroll.rs` geometry:
  `TrackTextMetrics`,
  `RowLines`,
  `text_height_px`,
  `row_height_with_lines`,
  `row_at_px`,
  `top_of_px`,
  `row_offset_px_from_heights`,
  `scroll_offset_for_heights`,
  `decide_scroll_request` and `next_scroll_request`
  once `ScreenState`/`ScreenView` are reduced to their plain fields.
- `track_layout_state.rs` arithmetic parts:
  `Published` geometry fields,
  `recompute_geometry`,
  `update_widths`,
  `top_row_and_delta` and `row_lines_from_widths` use.
- `track_layout_fold.rs`:
  `FoldLayout`,
  `FoldLayout::text_width` and `row_text_bounds`,
  with the fold band and clearance passed in as numbers;
  the `fold_layout_for` reader of `AppWindow` stays desktop.

Bound to Slint or the desktop window:

- `track_line_measurer.rs` clones Slint's Parley font context
  and shapes with `i_slint_core::textlayout::sharedparley`;
  Android must not copy this,
  and its job is the text measurement handoff.
- `track_layout.rs`,
  `track_layout_geometry.rs`,
  `track_layout_visible.rs`
  and `track_layout_refresh.rs` install Slint callbacks on `TrackLayout`,
  read `AppWindow`,
  use Slint timers and refresh tooltip cut flags with Parley.
- `active_pane_width` reads the window and fold split.

What Android's measuring has to hand the shared crate:

- for each row,
  the one-line title and supporting line widths in logical pixels,
  packed or batched as the shared crates do for many rows;
- the three line heights the Compose text styles measured
  (title,
  supporting,
  header label),
  or the font sizes and line-height factors they came from;
- the pane width,
  the two fold clearances and,
  for a lying fold,
  the band;
- which rows changed,
  so widths are shaped only for changed rows,
  and the first visible row and pixel delta for anchors.

The shared crate then returns row line counts,
heights,
tops,
total height,
`row_at`,
`top_of` and `scroll_offset_for_heights`.
The trial's Kotlin model already had this input and output shape:
2,003 measurements for 1,000 rows and 3 for 100,000 estimated rows,
with 0 on a width change.

## What I would do

Ranking:
generated row inside Android's `LazyColumn` >
the generated `Flickable` list with its `TrackLayout` >
keep the handwritten list.

1. Generated row inside Android's `LazyColumn` (recommended).
   Pros:
   keeps the handwritten list's count-based extent,
   so 100,000 rows work;
   keeps `LazyColumn`'s jump,
   kept place,
   fling and row identity;
   keeps one scrollable accessibility node and removes the recycled-slot
   focus defect;
   keeps TalkBack's collection info and row semantics;
   the shared row file is still the source of the row.
   Cons,
   what it gives up:
   the desktop `Flickable` and its `TrackLayout` places are not used for
   scrolling or heights,
   so the desktop's exact top-of-row and total-height ownership moves into
   Android's list;
   the desktop's always-visible scrollbar and bottom inset must be adapted;
   the row's visual differences (line height,
   padding,
   text sizes)
   still have to be settled between the Slint row and Android's typography.
2. The generated `Flickable` list with `TrackLayout`.
   Pros:
   exactly the desktop file drives the whole pane;
   exact jumps and kept pixel offsets work at 1,000 rows;
   TalkBack can scroll it by its own action.
   Cons,
   what it gives up:
   the huge fixed content height in `Flickable` hits Compose's constraint
   limit at 100,000 rows;
   recycled row slots move TalkBack focus to another song;
   more allocations and time per scroll and entry;
   two scrollable accessibility nodes;
   fling ends at a different row;
   generator fixes for `Palette`,
   child properties and layout `x`/`y`
   were needed even to compile and scroll it.
   It needs a bounded or extent-virtualized scroll implementation,
   stable keys for focus,
   and the row/typography gaps settled before it can
   replace the handwritten list.
3. Keep the handwritten list unchanged.
   Pros:
   all current behavior and tests remain.
   Cons:
   the two apps keep two song-list screens and two sets of row rules.

A decision record would need a sentence saying that
the generated song list stays outside the shipping hand-written list
until a count-based extent removes the Compose constraint limit
and row identity keeps TalkBack focus on the same song,
and that the generated row nested in Android's `LazyColumn`
is the next trial.

## What this did not show

- No phone,
  tablet or emulator:
  Robolectric only.
  TalkBack's actual spoken phrase ("in list,
  100,000 items") was not heard;
  only Android's accessibility tree (`CollectionInfo`,
  class,
  actions) was read.
- No picture files were kept;
  the row comparisons are numbers and pixel-difference counts,
  not saved before and after screenshots.
- No shared Rust crate or JNI surface was built or measured;
  the `TrackLayout` answer was the Kotlin stand-in described above.
- The generated list at 100,000 rows was not drawn,
  so no frame cost,
  jump,
  fling or accessibility tree at 100,000 rows exists for it.
- The desktop row's exact line height factor was not applied to drawn text:
  the generated text drew at Compose's natural line height while the row
  heights came from the trial model's measured line heights,
  which is why row heights differed from the handwritten Material roles.
- The fold strip,
  keyboard arrow ring,
  track menu and song change in the
  100,000-row case were not measured.
- The generated row inside Android's own `LazyColumn` was not built or
  measured;
  that is a proposal,
  not a result.
- The real app's restart with a playing row was not measured;
  the handwritten trial fixture reset to the top without one.
- The generator's `Palette` gap is still open in the generator:
  the trial's `TrialPalette.kt` is a test stand-in,
  not a generated host answer.

## Commits and logs

Commits on
`try/music-player-android-app-the-desktops-own-song-list-written-for-android`:

- `10c747f2a12` test(music-player-android-app):
  trial the desktop song list beside the handwritten one.
- `8548ecbb3da` fix(music-player-android-app):
  pass the trial generated folder as a path.
- `b000dab55ec` fix(compose-from-slint):
  give generated child properties and brushes their state types.
- `c686b1a6511` fix(compose-from-slint):
  place layouts at their written x and y.
- `7dbebff789e` test(music-player-android-app):
  fix the trial's pane split and log generated jump state.
- `9b5f52b207d` test(music-player-android-app):
  log row tags after the trial's scroll and jump.
- `e9042b8e3ed` test(music-player-android-app):
  measure narrowing,
  restarts and 100,000 rows in the trial.
- `788104bc7a3` test(music-player-android-app):
  keep the hand pane fixed while the trial narrows and record the hand restart.
- `1925ec28d80` test(music-player-android-app):
  record the generated list's Compose height limit at 100,000 rows.
- `787c92c8b86` style(compose-from-slint):
  format the new element state check.
- `e49bf5e8f56` test(music-player-android-app):
  compare TalkBack focus reuse and collection count with the handwritten list.

Red before the fixes:
`keep/trial-red-compile-2.log` holds the generator compile failure
(`suppress` and `thumbWidth` unresolved,
`Palette` unresolved,
`borderColor` Color against SolidColor,
`colorWithAlpha` types).
`keep/trial-run-1.log` holds the first Robolectric run with the pane split
and jump failures before the test fixes.
`keep/trial-run-6.log` and `keep/trial-run-7.log` hold the 100,000-row
constraint failure and the trial corrections before the green run.

Green:
`keep/trial-run-9.log` has all 8 trial tests passing;
`keep/generator-checks-2.log` has rustfmt,
Clippy and all 79 generator tests passing.
