# compose-support

Kotlin runtime support that Compose screens generated from `.slint` files call.
This package supplies the two non-wrapping box layouts,
the flexbox layout,
the pure layout-info functions for texts,
rectangles,
boxes and flexboxes,
Slint's vertical `ListView` as a keyed Compose `LazyColumn` with a scroll bar,
and Slint's `TouchArea`,
`FocusScope`,
key text and focus order as Compose support.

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

## Touch, keys and focus

All public names live in package `screensonce.runtime`.

### Touch

- `SlintTouchAreaState` holds `enabled`,
  `pressed`,
  `hasHover`,
  `mouseCursor`,
  `mouseX`,
  `mouseY`,
  `pressedX`,
  `pressedY`,
  `absoluteX`,
  `absoluteY`,
  and the callbacks `clicked`,
  `moved`,
  `pointerEvent` and `scrollEvent`.
- `SlintTouchArea(state, modifier, minimumTarget, content)` drives one `TouchArea`.
  Its hit target is at least 48 dp in each bounded direction,
  centered on the authored box,
  while the authored box and any picture beside it keep their Slint size and place.
- `SlintPointerEvent`,
  `SlintPointerEventKind`,
  `SlintPointerEventButton`,
  `SlintPointerScrollEvent` and `SlintEventResult` carry Slint's pointer and wheel events.
- A press sets `pressed` only for the primary button or a finger and updates `pressedX` and `pressedY`;
  a right press reports `pointerEvent` with `Right` and never clicks.
- `clicked` fires before `pointerEvent` `Up` and only when the release is inside the target
  and no parent scroll consumed the movement;
  a drag released inside still clicks as Slint measured;
  a drag that scrolls a list cancels the row click without sending `Cancel`.
- A wheel calls `scrollEvent`;
  `Accept` consumes it so the parent does not scroll,
  and `Reject` lets it through.
  Compose wheel deltas are negated into Slint's sign.
- Hover sets `hasHover` and reports pointer moves;
  touch has no hover.
- `mouseCursor` maps `Pointer`,
  `Grab` and `Grabbing` to Compose's hand pointer icon,
  `Text` to the text icon,
  `Crosshair` to the crosshair icon,
  and the rest to the default icon.
- Disabling a pressed area clears `pressed` and `hasHover` and reports `pointerEvent` with `Cancel`.

Long press is not a `TouchArea` callback in Slint:
`tracks.slint` starts a `Timer` from `pointer-event` and sets its own `suppress` flag.
This package does not implement `Timer` (it belongs to the timers and animation part);
`SlintTouchInputNumericTest` models that wait with a coroutine and checks that a hold opens the menu
and its release plays no row,
while a right press opens the menu at once.

### Keys and focus

- `SlintKey` holds Slint's exact `KeyEvent.text` values for letters,
  digits and named keys,
  copied from the committed slint-viewer capture `fixtures/slint_key_names.json`.
- `slintKeyEventOf(composeKeyEvent)` turns an Android Compose key event into `SlintKeyEvent`
  with text,
  `SlintKeyModifiers` and repeat;
  letters and digits map from their Android key codes,
  and Shift+Tab maps to `SlintKey.Backtab`.
- `SlintFocusScopeState` holds `enabled`,
  `focusOnClick`,
  `focusOnTabNavigation`,
  `hasFocus`,
  `forwardFocus`,
  the capture and normal pressed and released key callbacks,
  `focusChangedEvent`,
  `focusGained`,
  `focusLost`,
  `focus()` and `clearFocus()`.
- `SlintFocusScope(state, modifier, content)` makes one focus target.
  A press claims focus when `focusOnClick` is true and no child consumed the press;
  disabled scopes refuse every focus reason.
- `SlintFocusHost(state, modifier, content)` shares one `SlintFocusHostState` across sibling scopes;
  a screen whose outermost element is a `FocusScope` creates that host itself,
  so the player's root key scope needs no extra wrapper.
- Key delivery follows Slint:
  capture callbacks run from the outer scope down to the focused scope,
  then normal key callbacks bubble from the focused scope up;
  an accepted key stops delivery.
  Tab and Shift+Tab walk declaration order over scopes that are enabled,
  accept Tab focus and have no `forwardFocus`,
  skipping the rest and wrapping.
  Arrow keys never move focus through Compose's own search.
- `focus()` follows a `forwardFocus` chain;
  a scope with `focusOnTabNavigation: false` stays reachable programmatically;
  `clearFocus()` clears focus only when that scope holds it.
- Focus reasons are `Programmatic`,
  `TabNavigation`,
  `PointerClick`,
  `PopupActivation` and `WindowActivation`.
  Compose does not report a window-activation reason,
  so this support never sends `WindowActivation`.

### What the player uses, and what stays out

Counted on `fix/music-player-what-the-review-of-2026-12-31-found` under `package/music-player/desktop-app/ui`:
45 `.slint` files,
52 `TouchArea` elements in 20 files,
and 3 `FocusScope` elements plus 23 `FocusStop` and 12 `PlayerStop` components in 20 files.
The player uses `clicked`,
`pressed`,
`has-hover`,
`moved`,
`pointer-event`,
`scroll-event`,
`mouse-cursor`,
`mouse-x`,
`mouse-y`,
`pressed-y`,
`enabled`,
`visible` and the accessibility properties on `TouchArea`;
on focus scopes it uses `capture-key-pressed`,
`capture-key-released`,
`key-pressed`,
`key-released`,
`focus-gained`,
`focus-lost`,
`has-focus`,
`enabled`,
`focus-on-click`,
`focus-on-tab-navigation`,
`forward-focus`,
`focus()`,
and the D106 key map through shared Rust.

The player does not use `double-clicked` or `KeyBinding` (and `@keys`);
both are left unimplemented and refused.
`pressedX` is provided as the twin of the `pressedY` the scrollbar reads;
`clearFocus()` and `focusChangedEvent` are provided although the player calls neither.
The generator in `package/compose-from-slint/cli` is not changed by this package's part:
it does not yet emit these support calls and keeps refusing focus scopes and the touch properties it does not know.

### Touch, key and focus tests

`fixtures/key_names.slint`,
`fixtures/touch_input.slint` and `fixtures/focus_keys.slint` were drawn by `slint-viewer 1.19.1` inside
`monochromatic-nested-wayland-session --headless`;
their `@testable` values and element bounds are in `fixtures/slint_key_names.json`,
`fixtures/slint_touch_measurements.json` and `fixtures/slint_focus_keys_measurements.json`.
`SlintTouchInputNumericTest` replays the measured clicks,
right click,
hover,
drag,
wheel scrolls,
list swipe and long press;
`SlintFocusKeysNumericTest` replays the measured focus walk,
key capture and bubbling,
forwarding,
click focus,
clear-focus,
key names,
the D106 key mappings,
screen-reader activation,
200 percent text and right to left.
`SlintTouchKeysFocusPerformanceTest` counts compositions and measures for one touch press and one focus move.

[slint-list-offset]: ../../../doc/troubleshooting/slint-listview-random-seek-offset.md
