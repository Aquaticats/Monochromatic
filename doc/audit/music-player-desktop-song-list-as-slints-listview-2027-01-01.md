# The desktop song list as Slint's ListView, 2027-01-01

Unapproved and non-final.
Written by Claude on 2027-01-01.
Decided by none:
this is an audit record,
not a change to the player's code.
Checked by Claude with the commands and numbers named in this file.
The tree of the branch leaves `package/music-player/desktop-app/ui/tracks.slint` and
`package/music-player/desktop-app/src/ui_lists/` as they were.

## The answer

Slint's `ListView` in the fork at revision `0a499eeced5befb255fa4129d2a3e7a8a6afca16`
measures a row as it draws it and virtualizes a long list,
so it draws and scrolls a song list and it updates two changed rows without relayout.
It is not at least as good as the hand-built list in four listener-visible things:

- a jump to a far row with mixed row heights does not land on that row's place;
- a saved pixel offset restored into a fresh list lands thousands of rows away;
- the scrollbar thumb moves and changes size as rows of different heights are measured;
- a lying fold cannot be kept clear,
  because a `ListView` row cannot learn its place.

The smallest gap is not in the player.
It is in Slint:
`ListView` has no public way to place a row at the top edge,
to supply an exact content height,
to restore a row and a pixel delta into the layout state,
to ask which rows are built,
or to ask where a row starts.

## The review's claims checked in the code

- Today the song list is a list of its own.
  `package/music-player/desktop-app/ui/tracks.slint` builds
  a `Flickable`,
  a `VerticalLayout` and a `for` over `root.built-count` slots,
  and binds `content-height: TrackLayout.total-height + root.bottom-inset`.
  `package/music-player/desktop-app/src/ui_lists.rs`,
  `package/music-player/desktop-app/src/ui_lists/track_layout.rs` and
  `package/music-player/desktop-app/src/ui_lists/track_layout_state.rs`
  measure widths and line counts with Parley,
  store every row's top and height,
  and install `TrackLayout.row-at` and `TrackLayout.top-of`.
- `ListView` does measure rows as it draws them and estimates the rest.
  In `internal/core/model/repeater.rs` of the fork,
  `update_visible_instances` measures the rows it lays out
  and sets `state.cached_item_height` from their average (line 763),
  then sets `content-height` to that average times the row count (line 771).
- The generator names one refusal place for `TrackListPane` before this attempt:
  `package/music-player/desktop-app/ui/theme.slint:68`,
  `builtin function AccentColor can't be written as Compose yet`.
  A candidate `ListView` markup named the same single place and no more,
  and did not use `GridLayout`.
  The generator still refuses an explicit `content-height` on a `ListView`
  (`package/compose-from-slint/cli/src/checking_what_can_be_written.rs:605`).

## What was tried

1. A temporary interpreter probe compiled a `ListView` with 100,000 rows
   whose heights are 48,
   72 and 96 px,
   as one,
   two and three lines make.
   It used `ensure-row-visible(row, ScrollBehavior.instant)`
   and direct `content-y` writes,
   as the hand-built list does,
   and read the row under a pointer at the top and bottom edges.
   The probe is removed from the branch.
2. A temporary hybrid `TrackListPane` replaced the `Flickable` and `VerticalLayout`
   with a `ListView` and a `for entry[index] in root.rows` delegate.
   The row heights stayed the exact heights Rust had published,
   so the delegate did not also change text measurement;
   this isolated `ListView`'s own layout,
   jumping and scrollbar.
   The candidate binary was built,
   run in a headless nested Wayland session at
   443,
   850 and 1100 px wide,
   light and dark,
   system text size 1 and 2,
   and compared pixel by pixel with the hand-built list.
   The candidate and the screenshots are kept;
   the candidate markup was reverted.
3. The existing baseline window tests of this page and its neighbours ran green:
   93 tests passed,
   0 failed.

## The numbers

### Jump to a far row, 100,000 rows

Heights repeat in blocks of 16 rows at 48,
72 and 96 px;
the true total height is 7,199,616 px and the true top of row 90,000 is 6,480,000 px.

- After the first frame `ListView` reported `content-height` 5,550,000 px,
  an estimate of 55.5 px per row against the true average of 72 px.
- `ensure-row-visible(90000, ScrollBehavior.instant)` reported `content-y`
  -9,382,004 px and `content-height` 10,425,000 px;
  the top row was 89,995 and the bottom row was 90,000.
  Row 90,000 was aligned to the bottom edge, not to the top edge.
- From a far position,
  `ensure-row-visible(10, ScrollBehavior.instant)` aligned
  row 10 to the top edge (top row 10,
  bottom row 18),
  so only a target above the viewport goes to the top edge.
- Writing `content-y = -6,480,000` px,
  the exact top of row 90,000,
  stored `content-y` -8,452,173 px and `content-height` 9,000,000 px;
  the top row was 93,913 and the bottom row was 93,919.
  The jump was 3,913 rows past the target.
- With a cycle of 48,
  72 and 96 px repeating every three rows,
  whose visible average equals its global average,
  writing the same exact `content-y` did land on row 90,000 (top row 90,000,
  bottom row 90,008).
  The exact jump therefore depends on the sample of rows `ListView` happened
  to measure;
  mixed heights in blocks do not support it.
- In the real window with 32 mixed rows and the last song playing,
  the hand-built list's starting reveal moved the list to the end
  and showed rows 08 to 12;
  the `ListView` candidate stayed at row 01 and showed rows 01 to 04.
  Its `reveal` clamped `content-y` against a `content-height` of zero
  before the first `ListView` layout pass.

### Kept place and shape

- A fresh `ListView` given `content-y` -180,000 px of a 3,000-row probe
  at the end of its range showed top row 2,990;
  replacing its model by an equal-length model kept top row 2,990 and
  `content-y` -179,400 px for an alternating 48/72 px pattern whose average
  is exactly 60 px.
  The blocks-pattern restore in the previous section shows the failure when
  the visible average differs from the global average.
- Narrowing the probe from 600 to 300 px changed the measured row heights and
  changed `content-y` from -179,400 to -256,285.7 px
  and `content-height` from 180,000 to 257,142.9 px;
  the top row stayed 2,990 at the clamped end of the list.
  A middle offset was not measured after this first blocker.
- The hand-built list publishes the exact top of every row and keeps
  the top row and its pixel delta across a model change or a width change
  (`package/music-player/desktop-app/src/ui_screen_projection.rs` and
  `package/music-player/desktop-app/src/ui_lists/track_layout_geometry.rs`);
  its breakpoint test `the_track_list_keeps_its_place_when_the_window_narrows_and_widens_again`
  passes on the baseline.

### The scrollbar

A 3,000-row probe with the same 48/72/96 px blocks was stepped 240 px at a time.

- Its `content-height` grew from 184,500 px at step 0
  to 344,250 px at step 13,
  then fell to 240,000 px at step 14,
  and ended at 339,750 px at step 29.
- The thumb size,
  600 divided by `content-height`,
  moved from 0.00325 to
  0.00174 at step 13,
  then to 0.00250 at step 14 and 0.00346 at step 16,
  and back to 0.00177 at step 29.
  That is a change of about 44 percent in one step and about two times across
  the run,
  with `content-y` also jumping when the seek crossed a block.
- The hand-built list's `content-height` is the exact sum of every row height
  (`package/music-player/desktop-app/src/ui_lists/track_layout_state.rs`,
  `recompute_geometry`),
  bound in `package/music-player/desktop-app/ui/tracks.slint`;
  the baseline test `the_thumb_follows_the_list`
  passes.
- At the ordinary text size the candidate's top-of-list screenshots differed
  from today's only in the scrollbar thumb end:
  at 443 px wide,
  light and dark,
  4 by 4 px at x 435..438,
  y 168..171
  (largest channel change 0.314 of full scale);
  at 850 px wide,
  4 by 6 px at x 842..845,
  y 317..322
  (0.314 light,
  0.290 dark).
  The other eight of the twelve pairs were pixel-identical,
  including all three widths at system text size 2 and all widths at 1100 px.
  The moved pixels are the `ListView` estimate of `content-height`,
  not a
  layout improvement.

### A song change touches two rows

`RepeaterTracker::row_changed` in `internal/core/model/repeater.rs:1004`
updates only the instantiated instance for that row and leaves the layout state
clean.
In the probe,
changing one visible model row left `content-y` at -179,400 px
and the top row at 2,990 before and after.
The baseline test `a_song_change_costs_the_same_in_a_list_ten_times_as_long`
passes,
and `package/music-player/desktop-app/src/ui_screen_projection_song_change.rs` rewrites only two rows.
This is the one required behavior that the `ListView` repeater supports
without a gap.

### Keyboard steps and the lying fold

- `ensure-row-visible` aligns a row below the viewport to the bottom edge
  (`internal/core/model/repeater.rs:1097`),
  or to the top edge when it is above the viewport or taller than it
  (`internal/core/model/repeater/scroll.rs:28`).
  It uses the full viewport height and knows no `bottom-inset`,
  so the last row cannot be brought clear of a notice that overlays the list
  (`package/music-player/desktop-app/ui/tracks.slint` `keep-row-visible` uses `flick.height - bottom-inset`).
  The ring and track menu also read `TrackLayout.row_offset_at` and
  `TrackLayout.row_height_at`,
  which `ListView` does not expose.
- `RowClearOfLyingFold` (`package/music-player/desktop-app/ui/row_clear_of_lying_fold.slint`) needs the row's
  text top before any strip and the `strip-taken` state from the row before it.
  A `ListView` delegate has neither:
  the repeater owns the row positions and
  the `ListView` exposes only `content-y`,
  `content-height` and the visible
  sizes,
  not the top of a row.
  Driving a row's padding from `absolute-position` would make its own height
  change its position and the layout loop.
  The hand-built list inserts one strip from the exact `row_text_bounds`
  computed by `package/music-player/desktop-app/src/ui_lists/track_layout_state.rs`;
  the baseline test `a_lying_fold_keeps_the_sideways_split_and_hops_song_rows_clear_of_its_band`
  passes.
- No folded candidate was measured in the nested session because the fold
  adapter is a test hook,
  not a CLI setting;
  the gap is in the missing row
  geometry and the `RowClearOfLyingFold` inputs,
  not in a pixel measurement.

### What was not measured

Time to the first picture,
frame time while scrolling,
and memory at 1,000 and
100,000 songs were not compared.
The jump,
restore and scrollbar failures already keep the hand-built list,
and a useful frame-time comparison needs the candidate to render the real
window at both sizes with the same instrumentation.
The probe did run 100,000 rows through `ListView` in a 1.76 s test including
its other sub-probes,
and the baseline test
`a_hundred_thousand_rows_build_as_few_as_a_thousand` and the scale tests pass;
no alternating timed runs or resident-memory readings were taken.

## What is missing in Slint, and the smallest additions

All line numbers name the fork at revision `0a499eeced5befb255fa4129d2a3e7a8a6afca16`.

1. A top-edge scroll request.
   Add an explicit alignment or an `ensure-row-visible-at-top` form,
   so a jump can put a far row at the top edge instead of the bottom edge.
2. A row jump that does not use the average.
   `Flickable.content-y` setter jumps more than 1.5 screens through
   `row = floor(-content_y / element_height)` (line 660).
   A `scroll-to-row(row, ScrollBehavior, offset)` that seeds the anchor row
   and a pixel delta into `RepeaterLayoutState` fixes both the far jump and
   the saved-offset restore.
3. An exact content height.
   `content-height` is `cached_item_height * row_count` (line 771).
   Let the app supply the exact total or sum measured rows for the scrollbar,
   and let the generator write that property.
4. The built row range as a public property or callback.
   `Repeater::range()` (line 1393) is internal Rust state;
   `TrackLayout.built-rows` and `viewport-changed` need it,
   as does refreshing tooltip cut flags only for rows in view.
5. A row's top and height as a public query,
   or a list-level fold strip.
   This is what the ring,
   the row menu and `RowClearOfLyingFold` need.
   Without it,
   a virtualized row cannot keep clear of a lying fold.

No patched copy of Slint was compiled for this audit;
the additions are named from the source above and are not claimed to build.

## What was not changed

No file of the player changed in the final tree.
The hand-built list stays because the candidate is not at least as good
in the jump,
restore,
scrollbar and fold behaviors.
`package/music-player/desktop-app/README.md` needs no correction because the
list it describes did not change.
A decision record would say that D214's sentence about the song list getting
its heights from Rust remains true until Slint can place a far row at the top,
keep an exact content height,
restore a row with a pixel delta,
and tell a row
where it sits.

## Open questions

- Can the player accept bottom-edge alignment for a row jump when the row is
  below the viewport,
  and keep the top-edge alignment only for an explicit
  reveal?
  The baseline tests expect the playing row at the top edge.
- Is an exact scrollbar height required while rows are estimated,
  or can the
  app keep Rust's total height bound as `content-height` if the generator is
  taught to write that property?
- Is a list-level fold strip acceptable in the Slint component,
  or should
  Slint expose row geometry for a per-row `RowClearOfLyingFold`?
