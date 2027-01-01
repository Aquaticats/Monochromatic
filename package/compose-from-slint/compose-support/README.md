# compose-support

Kotlin runtime support that Compose screens generated from `.slint` files call.
This package supplies the two non-wrapping box layouts,
the flexbox layout,
the pure layout-info functions for texts,
rectangles,
boxes and flexboxes,
Slint's vertical `ListView` as a keyed Compose `LazyColumn` with a scroll bar,
and a state-based Compose text field matching Slint's `TextInput`.

Unapproved and non-final (rule `SGO`).
Written by Pi on 2026-12-31;
nothing here has been reviewed by another vendor yet.

## License

The package is GPL-3.0-or-later with the output exception of D213
([`LICENSES/GPL-3.0-or-later.txt`](LICENSES/GPL-3.0-or-later.txt)).
The code was written fresh from Slint's measured behaviour and its documented layout and list rules;
no Slint source was copied or translated into it.

## The layout API

All public names live in package `screensonce.runtime`,
the same package the generator copies its
other support files into.

- `LayoutInfo(min, preferred, max, minPercent, maxPercent, stretch)` holds Slint's six layout fields.
- `BoxAlignment` (`Start`,
  `Center`,
  `End`,
  `SpaceBetween`,
  `SpaceAround`,
  `SpaceEvenly`,
  `Stretch`;
  `LayoutAlignment` is an alias) and `CrossAxisAlignment` (`Auto`,
  `Start`,
  `Center`,
  `End`,
  `Stretch`).
- `SlintHorizontalLayout(...)` and `SlintVerticalLayout(...)` take padding,
  spacing,
  main and cross
  alignment,
  `rightToLeft`,
  a modifier and a content lambda.
- `FlexDirection` (`Row`,
  `RowReverse`,
  `Column`,
  `ColumnReverse`),
  `FlexWrap` (`NoWrap`,
  `Wrap`,
  `WrapReverse`) and `FlexLineAlignment` (`Start`,
  `Center`,
  `End`,
  `SpaceBetween`,
  `SpaceAround`,
  `SpaceEvenly`,
  `Stretch`) name the flexbox settings.
- `SlintFlexboxLayout(...)` takes direction,
  wrap,
  padding,
  spacing and both gaps,
  main,
  cross and line alignment,
  `rightToLeft`,
  a modifier and the same `SlintBoxScope` cell content.
- `SlintBoxScope.Cell(...)` declares one cell's `infoH`/`infoV` lambdas (or a `SlintLayoutInfoSource`),
  its `visible` flag,
  `layoutOrder`,
  self cross alignment,
  and optional min/max/preferred/fixed/percent
  sizes and stretches.
- `SlintTextMetrics` (from `rememberSlintTextMetrics()`),
  `SlintText`,
  `SlintRectangle`,
  `SlintBox` and `SlintFlexbox`
  implement `SlintLayoutInfoSource.infoH(ownHeight)` and `infoV(assignedWidth)`.
- `textInfoH`/`textInfoV`,
  `rectangleInfoH`/`rectangleInfoV`,
  `boxInfoH`/`boxInfoV` and `flexboxInfoH`/`flexboxInfoV` are the pure
  functions behind those classes.

## The list API

All public names live in package `screensonce.runtime`.

- `rememberSlintListViewState(initialRowHeight, initialFirstVisibleItemIndex,
  initialFirstVisibleItemScrollOffset)` remembers a `SlintListViewState` around one `LazyListState`.
  Its `contentY` can be read and written as Slint's negative offset in logical pixels;
  `contentHeight` and `contentWidth` are derived state projections,
  and `viewportHeight`,
  `visibleRowCount`,
  `firstVisibleItemIndex` and
  `firstVisibleItemScrollOffset` answer the same units.
- `SlintListView(state, count, modifier, key, contentType, row)` draws the keyed `LazyColumn`.
  It takes a row count,
  never a list of rows,
  and adds the list's `CollectionInfo(rowCount, 1)` semantics.
  A generated screen passes the row key for every row;
  a fixed list may key by index.
- Writing `contentY` resolves to a small `scrollBy` for a line or page step
  and to `scrollToItem` or `animateScrollToItem` against measured row heights for a long jump.
  Row heights come from the list's assigned width through the row's own layout;
  `contentHeight` sums the measured rows and adds a frozen estimate for rows not measured yet.
- `ensureRowVisible(row, SlintScrollBehavior.Instant)` or `Animated` aligns an off-screen or partially visible row
  to the viewport top,
  leaves a fully visible row alone,
  and aligns a row taller than the viewport to its top.
- `SlintScrollbar(state, modifier, minThumb, touch)` draws Slint's track and thumb,
  pages by a click on the track,
  drags to a fraction of the range,
  and reports the fraction as a screen-reader value.
  Its geometry is `computeScrollbarGeometry` and `SlintListViewState.scrollbarGeometry`.

Compose 1.13.1 has no `Role.List` value;
`LazyColumn` exposes the vertical scroll range and this support adds the collection count,
which is the list semantics TalkBack receives.

## What the list does differently from Slint

Where Slint's own behavior is a fault,
the Compose list is right and not equal:

- Slint's large random seek discards the within-row offset
  and its average-height estimate moves `content-y` while rows of other heights come into view.
  This list keeps the first row by its stable key,
  index and offset,
  and it uses one frozen estimate for unmeasured rows,
  so a newly measured row never moves the viewport or rewrites `content-y` for the same top row.
  The Slint fault is described in [the Slint list offset report][slint-list-offset].
- Slint's average estimate grows with every seen row;
  `contentHeight` here is the measured sum plus the frozen estimate for the rows not measured yet,
  so uniform rows report the exact total at once.
- A source that sets `content-height` explicitly is refused by the generator with its file and line,
  as the list design requires;
  this support exposes `contentHeight` as a derived projection,
  not a writable fixed extent.
  No current player list sets it.

## List tests

`SlintListViewNumericTest` draws the design's list cases under Robolectric:
uniform rows and `content-y = -3900`,
wrapped row heights at 288 px,
the page,
Home and End steps,
the three `ensureRowVisible` cases,
rotation and text-size changes keeping row 40,
rows prepended above the top key,
opening at row 5000 of 10000,
a drawn-pixel check,
the two-way scroll bar over a million rows,
and TalkBack's row count,
declaration order,
single row name and focused row.
`SlintListViewPerformanceTest` counts a fling through 10000 rows,
one changed row,
a million-row list's allocations,
and the rows alive for a screen of two-line rows.

On the rented 4-vCPU Beam machine on 2026-12-31,
the green Robolectric run measured:

- a fling through all 10000 rows composed each row once,
  with no row composed twice;
- changing one row composed exactly one row;
- changing the count from 10000 to 1000000 allocated 97 kB to 283 kB on the test thread,
  and jumping to the end allocated 307 kB to 443 kB over three green runs,
  with the last row ending at the viewport bottom;
- a 400 px screen of two-line rows kept 7 rows alive with 7 visible and 7 ever composed.

The compiled claims above rest on that rented Robolectric run;
the Slint fault comparison rests on the design and troubleshooting record.

## Numeric tests and Slint's numbers

`fixtures/*.slint` are the numeric cases.
`fixtures/slint_measurements.json` holds the box cases and `fixtures/slint_flexbox_measurements.json` holds the
flexbox cases and the four player flexbox arrangements with invented words.
Both files were written by drawing each fixture with `slint-viewer 1.19.1` inside
`monochromatic-nested-wayland-session --headless` and reading every named element's
`absolutePosition` and `size` from its MCP element tree.
The Kotlin tests read those files as the expected numbers and compare the bounds Compose draws.
The right-to-left cases mirror Slint's left-to-right row numbers once from the device answer,
and
move a column's cross-axis start to the right inner edge.

Slint 1.19.1's `space-between`,
`space-around` and `space-evenly` divide the whole remaining inner length without adding the
row's `spacing`,
as `alignment_main` and a three-cell probe measured;
the other alignments add `spacing` between cells.

Slint 1.19.1's flexbox counts the `spacing` gap before distributing free room in
`space-between`,
`space-around` and `space-evenly`,
and the same holds for `cross-axis-line-alignment`;
`flex_alignment_main` and `flex_alignment_lines` measure every value.
A flex item's preferred width is not capped by the default max-percent 100;
`flex_shrink` measures a 200 wide basis shrinking inside a 150 wide row.
Its `Rectangle` default layout info has stretch one and `Text` has stretch zero:
an unset `horizontal-stretch` or `vertical-stretch` on a rectangle grows like weight one,
while an explicit `0` refuses growth;
the container-wide equal fallback applies when every cell's stretch is zero.

## Why the flexbox is ours

Compose's `FlexBox` is public and non-experimental in `androidx.compose.foundation:foundation-layout`
1.13.1 (Compose BOM 2026.12.00),
but its measure policy asks each child for `maxIntrinsicHeight` or `maxIntrinsicWidth` to find a flex basis and
can measure an item again for baseline or stretch.
Slint needs one measure per child and no Compose intrinsics,
and its flexbox also has hidden cells keeping their gap,
column overflow re-solving without wrapping,
`layout-order` and reading-direction rules Compose `FlexBox` does not express.
`SlintFlexboxLayout` is therefore written fresh from the rules in the planning page and measured against Slint.

## One changed number in twelve cells

`SlintBoxLayoutPerformanceTest` changes cell 0's width from 20 to 30 in a start-aligned row of twelve cells.
On the rented 4-vCPU machine on 2026-12-31 it measured:
0 cell compositions,
1 child measure (the changed cell;
Compose reused the eleven unchanged placeables),
and 52,768,
52,976 and 53,024 bytes allocated on the test thread in three runs (about 53 kB).
The measure policy asks Compose to measure each child once per frame and reads no Compose intrinsic.

`SlintFlexboxLayoutPerformanceTest` changes cell 0's width from 20 to 30 in a 120 wide wrapping row of
twelve 10 high cells.
On the rented 2-vCPU machine on 2026-12-31 it measured:
0 cell compositions,
1 child measure (the changed cell;
Compose reused the eleven unchanged placeables),
and 31,896 bytes allocated on the test thread.
In the same machine run,
`SlintBoxLayoutPerformanceTest` measured 0 compositions,
1 child measure and 52,656 bytes,
beside the three runs of about 53 kB recorded above.

## Checks

```text
pants --no-pantsd export-codegen //package/compose-from-slint/compose-support:test
pants --no-pantsd export-codegen //package/compose-from-slint/compose-support:lint
```

The module builds with AGP 9.5.3,
Kotlin 2.5.0,
Compose BOM 2026.12.00 and Robolectric 4.18.1,
the versions the music player's Android app uses.

## The popup and the tooltip

`SlintPopupWindow.kt` draws Slint's `PopupWindow` as a Compose `Popup`.
`SlintPopupWindowState` holds Slint's `is-open` output and its `show()` and `close()` functions.
`SlintPopupWindow(...)` takes the authored `x`,
`y`,
`width`,
`height` and `close-policy`,
the window size,
system insets and a fold band that lies across the height or stands upright across the width.
Giving both fold kinds at once is refused.

- Slint 1.19.1's viewer clamps a popup inside its window.
  The measured fixtures are in `fixtures/slint_popup_measurements.json`,
  read from `slint-viewer 1.19.1` screenshots inside
  `monochromatic-nested-wayland-session --headless`.
  A popup at 100 by 80 stays there,
  one at 350 by 250 in a 400 by 300 window is pulled to 220 by 180,
  one at -40 by -30 stops at 0 by 0,
  and one 500 by 400 fills 0 by 0 at 400 by 300.
- Android additionally clamps the popup inside the safe area left by system insets
  and keeps it on the side of a fold band it opened on,
  whether the fold lies across the height or stands upright across the width.
  A popup is no wider than the chosen side of an upright fold,
  and one taller than the screen or the chosen side of a lying fold is capped there and scrolls inside itself.
- A menu that scrolls stays open when the finger lifts.
  The popup closes on a tap only,
  so a scroll,
  a drag away from a row,
  or a tap that only stops a fling leaves it open;
  a tap on a row still runs the row first and closes after it.
  This goes beyond Slint,
  whose popup itself never scrolls.
- The three `close-policy` values follow Slint's builtin documentation and runtime.
  The viewer measured the default `close-on-click` closing after a click inside (the row's click ran first)
  and after a click outside,
  and `no-auto-close` staying open after an outside click.
  `close-on-click` closes on a click inside,
  on a click outside and on Escape.
  `close-on-click-outside` keeps inside clicks open and closes on outside clicks or Escape.
  `no-auto-close` leaves clicks and Escape open until `close()` is called.
  Android's back gesture closes under the same policies as Escape.
- Focus moves to the popup when it opens and returns to the `returnFocus` element when it closes,
  the round trip the Slint viewer measured.
- `SlintTooltip.kt` draws the authored Tip after a hover of 500 ms,
  8 px from the pointer and inside the window.
  With `hasHover = false` it draws no tip and leaves the target's bounds and semantics unchanged.
  The 500 ms delay and 8 px offset are Slint TooltipArea's builtin defaults;
  the viewer showed its tooltip absent after 300 ms and present after 700 ms of hover.

`SlintPopupLayoutNumericTest` holds the four popup fixtures against Slint's numbers.
`SlintPopupBehaviorTest` exercises the close policies,
Escape,
Android's back gesture and focus round trip with real clicks and keys,
and drags,
row taps and fling stops on a tall menu.
`SlintPopupPlayerMenuTest` holds the player song menu at system insets,
a lying fold and an upright fold on either side of the menu's wish,
200 percent text and right to left,
and checks its TalkBack group name and the Tab order inside it.
`SlintPopupPerformanceTest` changes one menu row and counts its composition and measures.
`SlintTooltipTest` checks both the no-hover and hovering device answers.
On the rented 4-vCPU Beam machine on 2027-01-01 the green Robolectric run passed every test in the module.
`SlintPopupPerformanceTest` asserted that changing one menu row composed that row once,
measured it once,
composed no other row and measured no row twice.

[slint-list-offset]: ../../../doc/troubleshooting/slint-listview-random-seek-offset.md

## The text field

All public names live in package `screensonce.runtime`:

- `SlintTextInput(state, modifier)` draws one `SlintTextInputState` with Compose's
  own `BasicTextField` state API,
  or `BasicSecureTextField` for `input-type: password`.
- `SlintTextInputState` holds `text`,
  `preeditText`,
  `cursorPositionByteOffset`,
  `anchorPositionByteOffset`,
  `hasFocus` and `hasSelection`,
  the style and alignment properties,
  the `edited`,
  `accepted`,
  `keyPressed` and `keyReleased` callbacks,
  the `focus()`,
  `clearFocus()`,
  `setSelectionOffsets()`,
  `selectAll()`,
  `clearSelection()`,
  `copy()`,
  `cut()` and `paste()` functions,
  and pure `infoH(metrics)` / `infoV(metrics, assignedWidth)` layout queries.
- `SlintTextInputSource(metrics, state)` is the `SlintLayoutInfoSource` wrapper for a layout cell,
  and `textInputInfoH` / `textInputInfoV` are the pure functions behind it.
- `InputType`,
  `HorizontalAlignment`,
  `VerticalAlignment`,
  `TextWrap`,
  `AccessibleRole`,
  `EventResult`,
  `KeyEvent` and `KeyboardModifiers` are the Slint-facing records and enums.

The field counts UTF-8 byte offsets as Slint does while Compose counts UTF-16 units:
`setSelectionOffsets` and the two offset properties convert at character boundaries,
rounding an offset inside a code point forward to that character's end,
and `text` excludes an input method's composing characters while `preeditText` holds them.
Writing `text` from outside keeps the composing letters (a same-text write is ignored),
clamps the selection offsets as Slint does and does not fire `edited`;
user edits and paste fire `edited` once.

Compose's field provides the text editing,
caret,
selection handles,
undo stack and input connection;
what was switched off or added around it:

- `BasicTextField` keeps its state object;
  its legacy `KeyboardActions`,
  `VisualTransformation` and
  decoration overloads are not used.
- `InputTransformation` rejects text that `input-type: number` or `decimal` forbids
  (`revertAllChanges`),
  and leaves text,
  password and search to Compose.
- `OutputTransformation` styles the selected range with `selection-foreground-color`,
  while `LocalTextSelectionColors` sets the selection background and handle color.
- `TextFieldDecorator` wraps the inner field in a box at the written vertical alignment,
  with the inner field given the full width so horizontal alignment applies.
- `BasicSecureTextField` masks a password with `*` and Compose refuses copy and cut there;
  the field's own `copy()` also refuses for a password.
- A `LocalDensity.fontScale` key recreates the text layout when the system text size changes,
  because the state field keeps its cached layout when only the density changes.
- Screen-reader semantics put the label once under the field's editable node;
  `accessible-role: none` clears the field's semantics so an enclosing wrapper speaks instead.

What the player's three fields use was the guide for the subset:
`number_stepper.slint:378`,
`search.slint:220` and `template_editor.slint:460` use
`text`,
`edited`,
`accepted`,
`has-focus`,
`single-line`,
`wrap: word-wrap`,
`horizontal-alignment`,
`vertical-alignment`,
`selection-background-color`,
`selection-foreground-color`,
`cursor-position-byte-offset`,
`anchor-position-byte-offset`,
`select-all()`,
`set-selection-offsets()`,
`focus()`,
`preferred-width`,
`preferred-height`,
`accessible-role`,
`accessible-label` and `key-pressed`.
The brief also asks for `read-only`,
`input-type`,
`copy`,
`paste` and `preedit-text`,
so those are implemented and tested too.
Left unimplemented (for the generator to refuse by file and line if a screen uses them):
`page-height`,
`text-cursor-width`,
`input-method-hints`,
`font-metrics`,
`cursor-position-changed`,
`undo`,
`redo`,
`font-family`,
`line-height-factor` and a custom password mask character.
A multi-line `no-wrap` field draws with Compose's `MultiLine` line limits,
which wraps long lines,
and `char-wrap` uses Compose's word wrapping;
the player's only multi-line field uses `word-wrap`.

### Text field measurements and tests

`fixtures/text_input.slint` and `fixtures/text_input_behavior.slint` were drawn by
`slint-viewer 1.19.1` inside `monochromatic-nested-wayland-session --headless`,
and `fixtures/slint_text_input_measurements.json` holds every named element's bounds and each
behavior step's probe string (text,
byte offsets,
focus,
preedit,
callback counts and selection).
`SlintTextInputNumericTest` holds those numbers against Compose's drawn bounds and replays the
steps with real clicks,
typing,
hardware keys and state calls;
`SlintTextInputInputMethodTest` drives a fake Android `InputConnection` through composition,
an external text write,
clipboard copy and paste,
byte offsets for `é`,
`花` and `👋`,
read-only,
number and decimal filtering,
password copy refusal and focus;
`SlintTextInputTalkBackTest` walks Android's accessibility nodes;
`SlintTextInputRenderingTest` captures drawn pixels at top,
center and bottom alignment,
200 percent text,
right to left and selection colors;
`SlintTextInputPerformanceTest` counts one typed letter and one caret move.

On the rented 4-vCPU Beam machine on 2027-01-01,
the green Robolectric run measured:

typing one letter:
0 screen compositions,
0 field measures,
230,960 bytes allocated on the test thread;
moving the caret:
0 screen compositions,
0 field measures,
84,704 bytes allocated.

The tests ran with
`../../music-player/android-app/gradlew :support:testDebugUnitTest --tests "screensonce.runtime.SlintTextInput*" --no-daemon --console=plain`
and all passed after the red commit recorded the missing field.

## Path drawings and drop shadows

`SlintPath` draws one Slint `Path` from its SVG `commands` string or its child command list,
using Slint's viewbox `contain` fit,
its fit margin of the stroke width,
and stroke width in logical pixels rather than path units.
It fills with the nonzero or even-odd rule and strokes with butt,
round or square caps and miter,
round or bevel joins.
The geometry and its bounds are remembered once per commands or elements change,
so scaling,
redrawing and changing the fill reuse one built path.
`FillRule`,
`LineCap`,
`LineJoin`,
`PathMoveTo`,
`PathLineTo`,
`PathArcTo`,
`PathCubicTo` and `PathClose` are the public helper types.
`Modifier.slintDropShadow(blur, offsetX, offsetY, color, cornerRadius)` draws a rounded,
offset and Gaussian-blurred shadow behind a rectangle,
with Slint's blur radius becoming sigma = blur / 2.
The generated-state wrappers live in the generator's `support/Paths.kt` and `support/DropShadowModifier.kt`.

`fixtures/path_commands.slint`,
`fixtures/path_stroke.slint`,
`fixtures/path_children.slint` and
`fixtures/drop_shadow_round.slint` are the picture cases.
`fixtures/slint_path_shadow_pictures/` holds the pictures `slint-viewer 1.19.1` drew from them at 1x,
1.5x and 2x inside `monochromatic-nested-wayland-session --headless --gpu software`,
with `SLINT_BACKEND=winit-femtovg` and an MCP `take_screenshot` at each nested output scale.
`SlintPathAndShadowNumericTest` draws the same cases with Compose under Robolectric at the three densities,
in right to left and at 200 percent text,
and compares the painted bounding box,
weighted centre,
painted ink,
a 5 by 5 blurred colour picture,
and the count of edge pixels differing by more than 72 channel values.
On the rented 4-vCPU Beam machine on 2027-01-01 the green run measured:
`path_commands` at 1x differed on 32 of 6144 pixels (0.52 percent),
with a centre shift of 0.12 px and 2.29 percent ink difference,
from Slint's one-pixel antialias feather on curved fills,
and at 2x differed on 45 of 30720 pixels (0.15 percent);
`path_stroke` and `path_children` had zero or at most 21 edge pixels over 72,
centre shifts at most 1.19 px and ink differences under 0.9 percent;
`drop_shadow_round` at 1x,
1.5x and 2x had a painted box edge shift of at most 1 px,
centre shifts of 0.02 px and ink differences under 0.4 percent,
a blurred colour difference of at most 8 channel values,
and zero pixels over 72.
`SlintPathPerformanceTest` counts path compositions and geometry builds while frames pass,
the fill changes,
the sibling changes,
the path scales and its commands change.
On 2027-01-01 it measured one build on the first draw,
one build after two frames and a sibling colour change (with no path recomposition),
one build after the fill colour and box width changed,
and a second build only when the commands changed;
the path composed once initially,
once after the sibling change,
and four times in all after the fill,
width and commands changed.

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01;
the picture comparison and its tolerances are open for review,
and the drop shadow draws the filled rounded shape only,
not a border-only or translucent-background shadow.
## Flickable and ScrollView

`FlickableProperties.kt`,
`FlickableState.kt` and
`FlickableView.kt`
map Slint's `Flickable` and std-widget `ScrollView` to Compose scroll state.
The state classes are `FlickableElementState` and `ScrollViewElementState` over `SlintFlickableState`,
created by `rememberSlintFlickableState()`.
They expose `contentX`,
`contentY`,
`contentWidth`,
`contentHeight`,
`viewportX`,
`viewportY`,
`viewportWidth`,
`viewportHeight`,
`interactive`,
`mouseDragPanEnabled`,
`flicked`,
and,
on ScrollView,
`enabled`,
`verticalScrollbarPolicy`,
`horizontalScrollbarPolicy`,
`visibleWidth`,
`visibleHeight` and `scrolled`.
`SlintFlickableElement` and `SlintScrollViewElement` draw the clipped scrolling content.
Scroll state is Compose `ScrollState`,
so a finger flings with Android's fling.
Wheel scrolling works even when `interactive` is false,
Page Up,
Page Down,
Home and End scroll a focused view,
a focused child scrolls into view,
and TalkBack receives a scroll range and a scroll action.
ScrollView draws Material 3 colored bars and lets a pointer drag and page them.

The fixtures `flickable_vertical.slint`,
`flickable_horizontal.slint`,
`flickable_auto_content.slint` and
`flickable_scroll_view.slint`
were drawn with `slint-viewer 1.19.1` in the nested Wayland session,
and `slint_flickable_measurements.json` holds the numbers.
`SlintFlickableNumericTest` compares the drawn bounds with those numbers,
and checks content writes and clamping,
a finger swipe's fling and `flicked` callback,
wheel scrolling with `interactive: false`,
page keys and focus reveal,
the screen-reader scroll range and action,
ScrollView bar drawing and dragging,
mouse drag panning only while `mouse-drag-pan-enabled` is true,
mouse drag pan disabled leaving touch panning on,
text growth at 200 percent keeping the top place,
clipping and state restoration,
and right-to-left drawing.
`SlintFlickablePerformanceTest` changes content-y by 40 px and measured
0 content compositions,
0 child measures and 51,096 bytes allocated on the test thread
on the rented 4-vCPU Beam machine on 2027-01-01.

The listing run of the merged generator over the player's twenty screens
on the fix branch player tree refuses no `Flickable` or `ScrollView` place.
The `Flickable.scroll-to` function is refused by name and line.
`scroll-event` on `TouchArea` and `animate content-y` stay refused by the
touch-events and animations pieces.

Some behavior differs from Slint on purpose:
ScrollView bars use Material 3 colors and overlay the viewport,
Page Up,
Page Down,
Home and End are handled by the scroll support as well as by authored handlers,
and a mouse drag pans without Slint's fling momentum.

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01.
