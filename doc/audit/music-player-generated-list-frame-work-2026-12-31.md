# What the generated song list does in a frame of a fling that the handwritten one does not, 2026-12-31

Unapproved and non-final.
Written by Claude on 2026-12-31T16:20:00-05:00.
Decided by none:
this is an audit record and a proposal of rules for the generator.
Checked by Claude with the counters and emulator rounds below.
It reads the trial branch `try/music-player-generated-song-list-as-an-app`
at commit `a3b7cd2fc9c`,
which is never merged,
and the planning page
[at which stage of Slint's compiler the generator reads a `.slint` file][stage-page].
No file of the trial branch was changed.

A later measurement of the same two lists,
splitting each frame into its steps and thread CPU time,
is in [what a frame of a fling costs][frame-costs].

## The answer

On a scroll step that moves the first visible row,
the trial's generated list lays out the text of every built row again:
72 text layout requests against the handwritten list's 2.
The cause is that the list builds 18 row slots from the viewport and
binds slot number `k` to song `first_visible + k`.
When `first_visible` moves by one,
every slot gets another song,
so every row's text width,
wrapped height and tooltip test are worked out again,
and its Kotlin layout solver runs again for every row.

A scratch copy that keeps each built row by its song index
and shifts only the window of built songs drops the text layouts to 4 per step,
the solver calls from 19 to 2,
and the test-thread allocations from a median of 623,320 to 321,464 bytes.
On the emulator the untouched generated p95 median is 37 ms against 33 ms for the fixed list,
while the handwritten control stays at 16 to 17 ms in every round.
The stable-key list is still slower than the handwritten one;
the remaining work is named under "What still differs".

## How the counts were taken

Counted under Robolectric as the trial's own `SideBySideListsWiringTest` does,
on a scratch copy of the trial branch at `a3b7cd2fc9c`,
with API 36,
native graphics and `w400dp-h800dp-mdpi`.
The screen is the trial's `Lists()` made by
`package/music-player/android-app/app/src/screensonce/kotlin/trial/screensonce/PhoneCheck.kt`.
A test drove both lists through the same 72 px upward drag of 200 ms,
waited for idle and one frame,
made six warmup drags,
then recorded ten steps.
Seven of the ten steps moved the first visible row in both lists;
three stayed within one row and are listed separately in the evidence.
The per-step tables are in
[the counts evidence][counts-evidence].

Counters were added only in the scratch copy:

- **compositions**:
  for the generated list,
  one for each generated element body and each repeater body;
  for the handwritten list,
  one for the item lambda,
  the row body and each of its two text wrappers.
- **measures** and **placements**:
  for the generated list,
  one per element layout modifier measure and placement pass;
  for the handwritten list,
  one per counted layout modifier on the item box,
  row box,
  text column and the two texts.
- **text layouts**:
  for the generated list,
  every call to Compose's text measurer made by the support text engine;
  for the handwritten list,
  every `onTextLayout` callback of its two texts.
- **solver calls** and **solver list allocations**:
  the generated Kotlin box-layout solver calls and the two list or array objects counted per call
  (result array and cell list);
  the handwritten list has none.
- **allocated bytes**:
  `ThreadMXBean.getThreadAllocatedBytes` on the test thread around one step,
  which includes Compose,
  Robolectric and test overhead.
  A step that changed no row allocated about 176 to 205 kB on either list,
  so compare steps with steps rather than reading the figure as the cost of one row.

## Counts per content-changing step

The figures are medians over the seven steps that moved a built row,
with the range in parentheses.
The handwritten list is the same on both sides because its code did not change.

- Untouched generated list:
  compositions 11 (9 to 12),
  row compositions 0,
  measures 54 (46 to 61),
  placements 73 (65 to 81),
  text layouts 72,
  solver calls 19,
  solver list allocations 38,
  allocated bytes 623,320 (604,760 to 741,464).
- Handwritten control:
  compositions 4,
  row compositions 1,
  measures 5 (5 to 7),
  placements 6 (6 to 7),
  text layouts 2,
  solver calls 0,
  solver list allocations 0,
  allocated bytes 225,120 (220,032 to 255,256).
- Generated list with stable row keys:
  compositions 19 (19 to 20),
  row compositions 1,
  measures 11 (11 to 12),
  placements 29 (29 to 30),
  text layouts 4,
  solver calls 2,
  solver list allocations 4,
  allocated bytes 321,464 (310,272 to 427,592,
  plus one first-step 787,520).

The untouched 72 text layouts are 18 built rows times four requests per row:
two width requests for the title and its ellipsis,
one wrapped-height request for the title,
and one wrapped-height request for the supporting line.
The count of built rows comes from the pane height divided by the 48 dp minimum row height plus two,
so 18 slots stand for about eight visible rows.
The handwritten `LazyColumn` composes one new row and lays out its two texts when one row enters.

The stable-key copy changes only how a built row is kept and placed:
each row component is kept by its song index,
its text and height bind to that song,
and its place uses its current slot relative to the first visible song.
The text engine,
the layout solver and each element's drawing and placement were not changed;
only how repeated rows are reconciled changed from slots to song keys.
The full table is in
[the stable-key counts evidence][stable-counts-evidence].

## Emulator rounds

A private copy of the Pixel 9 Pro Fold AVD was driven headful on the host GPU,
as its own unit,
with its own adb server and ports.
`adb emu avd path` answered a path in the run's scratch folder before any other adb command.
The attached phone was not touched.

Two APKs were installed side by side:
the untouched trial APK at `a3b7cd2fc9c` under `dev.monochromatic.musicplayer.screensonce`,
and the stable-key build under `dev.monochromatic.musicplayer.screensoncefixed`.
Both carry the same handwritten list,
so that list is the arm that did not change.
Four rounds alternated the order of arms;
every arm restarted the app,
reset `gfxinfo`,
sent the same swipe from y=1800 to y=500 over 150 ms,
waited 3.2 s,
and read `dumpsys gfxinfo`.
One fixed generated arm in round 3 did not fling (10 frames) and was restarted once,
yielding 96 frames;
the round uses the retry.
Earlier rounds with the same fling anomaly were discarded;
their logs stay in the run's scratch `keep/`.
All 16 arms in the kept round have 89 to 96 frames.

Frame times in ms,
in round order:

- Untouched generated:
  p50 26,
  24,
  24,
  26 (median 25);
  p90 32,
  32,
  31,
  32 (median 32);
  p95 34,
  46,
  40,
  34 (median 37).
- Handwritten in the untouched app:
  p50 16,
  16,
  16,
  16;
  p90 16,
  17,
  16,
  17;
  p95 17,
  17,
  16, 17.
- Stable-key generated:
  p50 24,
  23,
  21,
  22 (median 22.5);
  p90 32,
  31,
  27,
  29 (median 30);
  p95 34,
  32,
  32,
  34 (median 33).
- Handwritten in the stable-key app:
  p50 16,
  16,
  16,
  16;
  p90 16,
  17,
  16,
  17;
  p95 16,
  17,
  17, 17.

Generated over handwritten ratios by round:

- Untouched p50 1.625,
  1.5,
  1.5,
  1.625;
  p90 2.0,
  1.882,
  1.938,
  1.882;
  p95 2.0,
  2.706,
  2.5,
  2.0.
- Stable-key p50 1.5,
  1.438,
  1.313,
  1.375;
  p90 2.0,
  1.824,
  1.688,
  1.706;
  p95 2.125,
  1.882,
  1.882,
  2.0.

The stable-key generated list was never slower than the untouched generated list in p50,
p90 or p95,
strictly faster in all four p50 rows and in two p95 rows.
The handwritten control did not move.
The emulator histogram reports whole milliseconds and the rounds are few,
so the size of the improvement is less certain than its direction.

The full round table is in
[the emulator evidence][emulator-evidence]
and the ratios in
[the ratio evidence][ratio-evidence].
The fixed APK's two lists were also opened and switched once on the emulator before measuring.

## The suggestions checked against the code

1. **Rows numbered from the first one in view,
   so every row gets another song when one row leaves
   the top**:
   holds.
   The built rows are slots zero to `built_count` minus one,
   and a slot binds its row to `first_row + slot`
   (`package/music-player/android-app/app/src/screensonce/kotlin/screens/SongList.kt:555`,
   `:655`,
   `:668` on the trial commit).
   The count shows all 72 text layouts on every row-changing step,
   and stable song keys remove 68 of them.
2. **A row's place is read while composing instead of while placing**:
   does not hold in the trial.
   The generated element reads its size inside its layout modifier's measure block
   and its place inside the placement block
   (`package/music-player/android-app/app/src/screensonce/kotlin/screens/support/Render.kt:69-74`),
   and the row's `y` is read there too
   (`SongList.kt:566`).
   The counts agree:
   the row root composes 0 times on a row-changing step
   while measures and placements run.
   No change was made for this claim.
3. **The layout solver runs in Kotlin for every row and allocates lists**:
   holds,
   and is smaller
   than the text work.
   The untouched list made 19 solver calls per row-changing step:
   one for the whole built window and one for each of 18 rows
   (`SongList.kt:669` and the row layout cache in `SongList.kt:399`),
   each call creating a result array and a cell list in the instrumented count.
   Stable song keys drop this to 2 calls (the window and the one new row)
   and 4 counted list or array objects.
   The solver is still called per new row and per window change,
   and the window solver still runs whenever the set of kept rows changes.
4. **The texts are measured again each time**:
   holds.
   A built row calls the text engine's layout query for two widths and two heights,
   and the text engine in turn calls Compose's text measurer for each
   (`package/music-player/android-app/app/src/screensonce/kotlin/screens/support/Text.kt:33-52`).
   With 18 rows that is 72 text layouts per row-changing step,
   against 2 for the handwritten list's new row.
   Even after stable song keys,
   the one new generated row requests four text layouts where the
   handwritten row requests two,
   so this remains a measurable difference.

## Rules the generator has to follow

- **ROWBYKEY**:
  give every row of a repeated list its own identity from the model item,
  never from its slot in the visible window,
  and keep its composition and state with that item while it stays in view.
- **WINDOWSHIFT**:
  when the first visible row advances,
  drop the leaving row from the built window and build only the entering row;
  do not rebind the song,
  text or height of every row still in view.
- **PLACEINPLACEMENT**:
  read row positions and the scroll offset during placement,
  not during composition;
  the trial already does this and the generator must preserve it.
- **MEASUREONCE**:
  measure a text once for its style,
  content and assigned width,
  and cache its preferred width,
  wrapped height and ellipsis width;
  do not ask the same text engine for them in separate layout-info queries on every row frame.
- **WINDOWBYROWHEIGHT**:
  size the built window from the measured or best-known row heights in view,
  not from the minimum touch height multiplied into the pane,
  so a pane builds the visible rows and a small lookahead rather than 18 slots for 8 rows.
- **SOLVEONCELIKEWISE**:
  reuse a row's solved layout while its cells,
  text and width are unchanged,
  and do not allocate a cell list and result array for every row on every window change;
  better,
  emit Compose layouts and a keyed lazy list rather than solving each row in Kotlin.
- **KEEPPLACEMENTLIGHT**:
  keep the per-row element tree small,
  because the generated row adds many empty,
  clip and ring elements around two texts
  and those elements are measured and placed on every frame even when the text is cached.

## What still differs

The follow-up audit that takes each remaining difference away in turn is
[which difference costs how much][diff-cost].

- The fixed generated list is still about twice the handwritten p95 on this emulator
  (33 ms median against 17 ms for the handwritten control) and allocates more per row-changing step
  (321,464 bytes median against 225,120).
- Its window still builds 18 slots because `built_count` divides the pane height by the 48 dp minimum height,
  while the rows are 72 or 96 dp tall;
  the visible rows number about eight.
- Each new generated row still asks for four text layouts against the handwritten row's two,
  and its element tree counts 12 to 13 elements per row against five counted nodes in the handwritten row.
- Draw counts were not available under Robolectric in this run,
  so the share of frame time spent drawing the extra rows and elements is not measured here.
- The list in the new generator's form was written by hand and measured beside the other two:
  it draws the same 16 to 17 ms frames as the handwritten list,
  while the trial generated list stays slower.
  The form,
  the emulator numbers and the baseline profile check are in
  [the new song list form record][new-form].

## What the generator has to do differently, in one sentence for a decision record

A generated list must key each row by its model item and slide only its viewport window,
never renumber built rows from the first visible slot,
and must measure each text once per style,
content and width so a row that stays in view is not measured again.

## What was checked and by whom

Decided:
none.
Written by Claude.
Checked by Claude on 2026-12-31:
the trial code read at `a3b7cd2fc9c`,
Robolectric counts on the untouched and stable-key scratch copies,
the trial's own `SideBySideListsWiringTest` green on the stable-key scratch APK,
and four alternating emulator rounds with the handwritten control.
Not checked:
the owner's phone,
a rendering of draw counts under Robolectric,
and any change to the trial branch or the player's shipping code.

[stage-page]: ../planning/at-which-stage-of-slints-compiler-the-generator-reads-a-slint-file.md
[counts-evidence]: music-player-generated-list-frame-work-2026-12-31-evidence/counts-untouched-trial.csv
[stable-counts-evidence]: music-player-generated-list-frame-work-2026-12-31-evidence/counts-stable-row-keys.csv
[emulator-evidence]: music-player-generated-list-frame-work-2026-12-31-evidence/emulator-fling-rounds.csv
[ratio-evidence]: music-player-generated-list-frame-work-2026-12-31-evidence/emulator-fling-ratios.csv
[new-form]: the-new-song-list-form-is-as-fast-as-the-handwritten-one-2026-12-31.md
[diff-cost]: music-player-generated-list-which-difference-costs-how-much-2026-12-31.md

[frame-costs]: music-player-what-a-frame-of-each-list-costs-2026-12-31.md
