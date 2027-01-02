# compose-support

Kotlin runtime support that Compose screens generated from `.slint` files call.
This package supplies the two non-wrapping box layouts,
the flexbox layout,
the pure layout-info functions for texts,
rectangles,
boxes and flexboxes,
Slint's vertical `ListView` as a Compose `LazyColumn` with a scroll bar,
Slint's `TouchArea`,
`FocusScope`,
key text and focus order as Compose support,
a state-based Compose text field matching Slint's `TextInput`,
and the popup and tooltip parts.

## License

The package is GPL-3.0-or-later with the output exception of D213
([`LICENSES/GPL-3.0-or-later.txt`](LICENSES/GPL-3.0-or-later.txt)).
The code was written fresh from Slint's measured behaviour and its documented layout and list rules;
no Slint source was copied or translated into it.

## The layout API

All public names live in package `screensonce.runtime`,
the same package the generator copies its
other support files into.

- `LayoutInfo(min, preferred, max, minPercent, maxPercent, stretch)` holds Slint's six layout fields,
  and `mergeLayoutInfo(first, second)` merges two budgets field by field
  as Slint merges an element with a child it sizes from.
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
  optional min/max/preferred/fixed/percent
  sizes and stretches,
  and an optional `onPlaced` callback.
  Both the box and flexbox layouts call `onPlaced` with each cell's solved logical x and y,
  relative to the layout
  and including its padding,
  before measuring any child;
  a hidden cell still receives its place and a right-to-left
  layout passes its mirrored x.
  Generated cells pass that callback only for an element whose bindings read `x` or `y`,
  so an unread place writes
  nothing.
- Each element state caches its horizontal and vertical layout info in Compose `derivedStateOf` per input,
  so a parent and a scroll bar reading the same preferred size do not walk the nested layout tree again
  until a property the computation read changes.
- `SlintTextMetrics` (from `rememberSlintTextMetrics()`),
  `SlintText`,
  `SlintRectangle`,
  `SlintBox` and `SlintFlexbox`
  implement `SlintLayoutInfoSource.infoH(ownHeight)` and `infoV(assignedWidth)`.
- `textInfoH`/`textInfoV`,
  `rectangleInfoH`/`rectangleInfoV`,
  `boxInfoH`/`boxInfoV` and `flexboxInfoH`/`flexboxInfoV` are the pure
  functions behind those classes.
  `boxInfoH` and `boxInfoV` take a box's cross-axis preferred size from its cells' preferred sizes
  without lifting it to the largest minimum size,
  so a height-for-width cell keeps its one-line preferred height when its minimum height is taller.
  A horizontal flexbox cell's cross-axis minimum and maximum come from its height at its own preferred main width,
  as Slint's `cells_v` entry does,
  and a row flexbox's vertical info solves its cells' main sizes at the width it is given,
  so wrapped text reports the height its line needs and a shorter row keeps its cells inside it.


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
  `viewportY` reads and writes the same offset as `contentY`,
  `visibleHeight` and `visibleWidth` are the viewport's own sizes,
  and `viewportWidth` reads the content width as Slint's deprecated alias does.
- `SlintListView(state, count, modifier, key, contentType, verticalScrollbarPolicy,
  horizontalScrollbarPolicy, row)` draws the `LazyColumn`.
  It takes a row count,
  never a list of rows,
  and adds the list's `CollectionInfo(rowCount, 1)` semantics.
  A generated screen passes no row key,
  as Slint rows have none,
  so a row's state belongs to its place in the model and equal rows draw;
  without a key rows are keyed by index.
  A hand-written screen may pass row keys,
  and they must differ across rows.
  Its own vertical scroll bar is drawn at the end edge when the policy is
  `ScrollBarPolicy.AlwaysOn`,
  or `AsNeeded` while the measured rows overflow;
  `ScrollBarPolicy.AlwaysOff` draws no bar.
- Writing `contentY` resolves to a small `scrollBy` for a line or page step
  and to `scrollToItem` or `animateScrollToItem` against measured row heights for a long jump.
  Row heights come from the list's assigned width through the row's own layout;
  `contentHeight` sums the measured rows and adds a frozen estimate for rows not measured yet.
- `ListViewProperty.linkTwoWay(other)` and `Prop.linkTwoWay(other: ListViewProperty<T>)`
  link a page property to a list's live `contentY` in either direction,
  so `scroll-y <=> list.content-y` stays one value as Slint does.
- `ensureRowVisible(row, SlintScrollBehavior.Instant)`,
  `Animated` or `Smooth` aligns an off-screen or
  partially visible row to the viewport top,
  leaves a fully visible row alone,
  and aligns a row taller than the viewport to its top.
  `scrollTo(top, behavior)` moves the list so a content position sits at its top.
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
  This list keeps the first row by its index and offset,
  or by its stable key when a hand-written screen passes one,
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
rows prepended above the top key of a hand-written keyed list,
equal rows and two different rows whose hashes are equal in a keyless list,
one row inserted above a focused keyless list,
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

On the rented 4-vCPU Beam machine on 2027-01-01,
a keyless list of 100 uniform 20 px rows scrolled to `content-y` -800 with row 40 focused
inserted one row above it and measured:
`content-y` stayed -800 with first visible index 40 and offset 0;
keyboard focus and TalkBack's item index stayed at place 40 while the row there changed from `item-00040` to `item-00039`;
TalkBack read 101 rows;
and the 10 visible rows composed again.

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

The push check `compose-from-slint-kotlin-tests` runs the `test` task of this package beside that of `compile-test`,
in the Android app's job.

The module builds with AGP 9.5.3,
Kotlin 2.5.0,
Compose BOM 2026.12.00 and Robolectric 4.18.1,
the versions the music player's Android app uses.

## Motion, states and timers

`SlintMotion.kt` and `SlintTimerRuntime.kt` run Slint's `animate` blocks,
states and `Timer` elements on
Compose's frame clock.
`SlintMotionHost` runs one `withFrameNanos` loop while an animation needs frames,
and `SlintMotionRuntime`
carries the current frame time as Compose state so a value read in a placement or draw lambda invalidates only
that phase.
An animated value reads the frame clock only while its own track animates or waits for its first frame,
so a value that stays at its target does not follow another animation's frames.
A host counts itself while composed and clears the shared clock only when the last host leaves,
so a screen that made its state before composing its host keeps an animation started in `init`,
and two hosts at once keep each other's animations;
a retained screen registers its unfinished animation again when it is shown after leaving.
`SlintAnimationState` evaluates duration,
delay,
easing,
direction and iteration count at an instant;
`SlintEasing` holds linear,
cubic-bezier,
elastic and bounce curves and `slintInterpolate` handles floats,
lengths,
ints,
colours (rounded in 8-bit channels) and solid brushes.
`SlintStateMachine` remembers the selected and previous state for transition selection.
`SlintTimerEffect` waits on `withFrameNanos`,
so a timer stops when its screen leaves composition and pauses
when the device draws no frames (screen off).
Animation and state spec expressions disable themselves while `SlintMotionRuntime.reducedMotion` is true,
which generated screens fill from `HostAnswers.reducedMotion`;
the player's `.slint` files keep their
`reduced-motion` input as the big-motion switch.
Slint 1.19.1 under its own reduced-motion preference makes every `animate` block jump to its target,
a 1000 ms movement and a 150 ms fade alike;
generated screens match that compiler behaviour,
while the desktop player keeps Slint at no preference and follows D172 by zeroing only its big movement.

`SlintMotionRuntimeTest` compares the runtime's values at Slint's sampled times from
`slint_motion_measurements.json` (written by Slint's testing backend with its mock clock) for linear,
delayed,
graduated,
eased,
alternating,
reversed and colour animations,
state transitions,
reduced motion,
timer intervals and restarts,
and `animation-tick()`.
It also counts a running animation's composable lambdas at zero,
checks that an idle animated value read during composition does not recompose while another animation runs,
and checks that a stopped or disposed timer does not fire.
`GeneratedMotionTest` in `compile-test` drives the generated screens through
`slint_motion_frame_measurements.json` (Slint's values re-measured at the frame-aligned times Compose's test
clock lands on) and clicks the generated timer controls as TalkBack finds them.

## The song list shape and viewport properties

`fixtures/player_song_list.slint` is a list cut down from the player's track pane with invented songs:
a heading row between the tracks,
a playing row with its 4 px bar,
a title that wraps onto two lines,
a second line on every row,
and a tap that plays the song.
`fixtures/slint_song_list_measurements.json` holds the row,
title,
second-line and bar bounds that
`slint-viewer 1.19.1` drew inside the nested headless session.
`SlintSongListNumericTest` draws the same rows with `SlintListView` and `SlintBoxLayout`,
holds each bound against that file,
checks the drawn bar pixel and the playing-row fill,
clicks a row to play it,
reads the list count,
row order,
single row label and `Current track` state for TalkBack,
mirrors the bar on a right-to-left device,
and grows rows at 200 percent text while keeping the top row.
`SlintListViewViewportTest` checks `viewportY`,
`visibleHeight`,
`visibleWidth`,
`viewportWidth`,
`scrollTo` and the three scroll bar policies on a real list.

`SlintListView` now draws its own vertical bar from the policy,
so the list bar follows Slint's default as-needed and the written policies,
and the bar is its own composable so a scroll recomposes only the bar and never the rows.
Existing tests still draw a separate `SlintScrollbar` where they drive the bar directly.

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
  In an unbounded direction,
  such as a lazy list item's height,
  the target keeps its content's height when that is taller than the minimum.
- `SlintPointerEvent`,
  `SlintPointerEventKind`,
  `SlintPointerEventButton`,
  `SlintPointerScrollEvent` and `SlintEventResult` carry Slint's pointer and wheel events.
- A press sets `pressed` only for the primary button or a finger and updates `pressedX` and `pressedY`;
  a right press reports `pointerEvent` with `Right` and never clicks.
- `clicked` fires before `pointerEvent` `Up` and only when the release is inside the target
  and no parent scroll consumed the movement;
  a drag released inside still clicks as Slint measured;
  a drag that scrolls a list cancels the press once,
  clears `pressed` and reports `pointerEvent` with `Cancel`,
  as Slint's `TouchArea` does when its parent takes the pointer,
  with no `Up`,
  click or timer left after it.
- A wheel calls `scrollEvent`;
  `Accept` consumes it so the parent does not scroll,
  and `Reject` lets it through.
  Compose wheel deltas are negated into Slint's sign.
- `SlintScrollContainer(state, content)` provides a scrollable parent to its descendant TouchAreas;
  a rejected wheel scrolls it by the Slint pixel delta instead of Compose's Android scroll factor,
  which had moved the same wheel several times too far.
  `SlintListView` uses it,
  and the touch fixture wraps its list with it.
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
The generated `Timer` comes from the timers piece,
which runs on `SlintTimerRuntime.kt` here;
`SlintTouchInputNumericTest` models that wait with a coroutine and checks that a hold opens the menu
and its release plays no row,
while a right press opens the menu at once.

### Keys and focus

- `SlintKey` holds Slint's exact `KeyEvent.text` values for letters,
  digits,
  named keys and modifier keys,
  copied from the committed slint-viewer capture `fixtures/slint_key_names.json`.
- `slintKeyEventOf(composeKeyEvent)` turns an Android Compose key event into `SlintKeyEvent`
  with text,
  `SlintKeyModifiers` and repeat;
  letters and digits map from their Android key codes,
  Shift+Tab maps to `SlintKey.Backtab`,
  and modifier keys alone map to Slint's private key text so the root key scope receives them.
- `SlintDoubleShift` detects Slint's double Shift sequence for the app's key adapter:
  two clean presses and releases of either Shift key within 400 ms with no other key between them (D106).
  Every keyboard way of one app works in the other,
  so the generated screens need it on Android (D217),
  where the handwritten app still leaves it out until its screen moves.
  The detector counts the key events;
  the route rule that only opens Search on the player page stays with the app's key map.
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
- `SlintFocusScope(state, modifier, orderPath, content)` makes one focus target.
  A press claims focus when `focusOnClick` is true and no child consumed the press;
  disabled scopes refuse every focus reason.
  The optional `orderPath` is the scope's declaration-order path in the file;
  when the generator supplies it the host compares paths,
  so Tab order holds across component calls,
  `if` branches and repeated rows,
  and a null path keeps the composition-order number.
- `SlintFocusHost(state, modifier, content)` shares one `SlintFocusHostState` across sibling scopes;
  a screen whose outermost element is a `FocusScope` creates that host itself,
  so the player's root key scope needs no extra wrapper.
- Key delivery follows Slint:
  capture callbacks run from the outer scope down to the focused scope,
  then normal key callbacks bubble from the focused scope up;
  an accepted key stops delivery.
  Tab and Shift+Tab walk declaration order over scopes that are enabled,
  accept Tab focus and have no `forwardFocus`,
  skipping the rest.
  Tab at the host's last stop and Shift+Tab at its first stop hand on to Compose's own window focus order,
  so Tab enters a host from outside at its first stop and Shift+Tab enters at its last stop.
  An area with no eligible stop is passed over.
  A focusable inside a generated screen that is not a scope,
  such as a text field,
  keeps Tab continuing from the last Slint scope's place in declaration order.
  Whether a generated area is the whole window is decided by the app that places it through `LocalSlintFocusWholeWindow`:
  the default `true` keeps Slint's wrapping inside the host,
  and `false` hands Tab and Shift+Tab on to Compose's own window order at the host's edges.
  Arrow keys never move focus through Compose's own search.
- `focus()` follows a `forwardFocus` chain;
  a scope with `focusOnTabNavigation: false` stays reachable programmatically;
  `clearFocus()` clears focus only when that scope holds it,
  moving Compose focus to the host's hidden zero-size sink so the Android view keeps focus
  and Compose does not restore the first stop;
  the sink is hidden from accessibility services and skipped by Compose's own Tab and Shift+Tab walk.
- A focus request a scope refuses (a disabled scope,
  or Tab on a scope that refuses Tab) takes focus from the
  focused scope with the requested reason and then walks to the next tab-eligible scope with `TabNavigation`,
  as Slint's focus walk does;
  the refused scope itself gains no focus.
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
The generator in `package/compose-from-slint/cli` writes these support calls through
`SlintTouchAndFocusElements.kt` and `SlintFocusOrder.kt`,
which wrap the real states for generated `Prop` fields and pass the declaration-order path down component calls.
`double-clicked` and `KeyBinding` stay refused,
and so does reading `modifiers` of a `PointerEvent`,
which this touch event class does not carry.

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
`SlintModifierKeysTest` presses real Android modifier keys through a focused scope and checks their Slint text
and the double Shift sequences.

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
  or to the previously focused child of the root focus group given through `LocalSlintRootFocus`
  when no requester is given,
  the round trip the Slint viewer measured.
  Under a `SlintFocusHost`,
  opening the popup moves Compose focus to the host's hidden sink
  so Compose does not restore the first stop.
- A host that answers no window size leaves that axis unclamped,
  and an authored `width` or `height` is only capped when the window size is known.
- `SlintTooltip.kt` draws the authored Tip after a hover of 500 ms,
  8 px from the pointer and inside the window.
  With `hasHover = false` or `enabled = false` it draws no tip and leaves the target's bounds and semantics unchanged.
  A host that answers no window size leaves the tip's place unclamped.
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
- `SlintTextInputState` holds `text` as a `TextInputTextProp` whose `linkTwoWay(other: Prop<String>)` shares its value
  with another generated property for `text <=> root.draft-text`;
  `SlintTextInputState` also holds `preeditText`,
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

## Line height

`TextState.lineHeightFactor` is Slint's `line-height-factor`.
The support measures a font's natural line height once at neutral text scale
so Android's non-linear text scaling does not change the ratio,
and scales the row's line height,
both when drawing and in `textInfoV`,
so a wrapped text's height and the layout height it gives its row follow the factor at every system text size.
`fixtures/slint_line_height.slint` and `fixtures/slint_line_height_measurements.json` hold Slint 1.19.1's
bounds for natural,
tall and tight text beside probe rectangles,
and `GeneratedLineHeightTest` holds each drawn bound against them and checks the taller factor at 200 percent text.
`textInfoV` also ceils the natural line height times the laid-out line count,
as Slint ceils its line box,
so a 12 px Roboto Flex notice line is 15 dp high instead of Compose's whole-pixel 14,
and a 16 px Inter line is 20 dp as measured from Slint.
Compose still rounds each drawn line to a whole pixel,
so a wrapped paragraph's drawn height can fall below the ceiled layout height by up to one pixel per line.
Slint gives an empty `Text` and an empty `TextInput` the width of one space,
a wrapped minimum of zero and one line's height,
while an empty `StyledText` is 0 by 0;
the support follows those for `TextState`,
`textInputInfoH`/`textInputInfoV` and `StyledTextState`.
`fixtures/empty_text.slint`,
`fixtures/slint_empty_text_measurements.json` and `GeneratedEmptyTextTest` hold the Slint 1.19.1 boxes,
preferred sizes and following lines for both wrapped and unwrapped empty text.

## Path drawings and drop shadows

`SlintPath` draws one Slint `Path` from its SVG `commands` string or its child command list,
using Slint's viewbox `contain` fit,
its fit margin of the stroke width,
and stroke width in logical pixels rather than path units.
It fills with the nonzero or even-odd rule and strokes with butt,
round or square caps and miter,
round or bevel joins.
Slint's winit femtovg renderer,
the desktop player's default,
infers each contour's winding from the orientation of its segment end points and the fitted viewbox translation,
marks a negative sum a hole and reverses a contour whose flattened signed area disagrees with that choice.
`SlintPath` makes the same choice for every contour,
so contours that run against each other fill as they do in the desktop player,
while even-odd parity is unchanged;
[the contour orientation report](../../../doc/troubleshooting/slint-femtovg-path-contour-orientation.md)
records the split from Slint's software renderer.
The geometry and its bounds are remembered once per change of commands,
elements or viewbox,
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
`fixtures/drop_shadow_round.slint` are the small picture cases;
`path_commands.slint` keeps its two overlapping opposite-wound contours.
`fixtures/player_path_pictures.slint` draws every Path of
`package/music-player/desktop-app/ui` on main in one grid with the sizes,
viewboxes,
fills,
strokes and child commands those files give them,
and `fixtures/player_shadow_pictures.slint` draws the closed button and open card states of the one
drop-shadow rectangle in `deck_as_a_button.slint`.
`fixtures/slint_path_shadow_pictures/` holds the pictures `slint-viewer 1.19.1` drew from them at 1x,
1.5x and 2x inside `monochromatic-nested-wayland-session --headless --gpu software`,
with `SLINT_BACKEND=winit-femtovg` and the session's screenshot at each nested output scale.
`SlintPathAndShadowNumericTest` draws the four small cases with Compose under Robolectric at the three densities,
in right to left and at 200 percent text,
and compares the painted bounding box,
weighted centre,
painted ink,
a 5 by 5 blurred colour picture,
and the count of edge pixels differing by more than 72 channel values.
`SlintPlayerPathPicturesNumericTest` draws every player Path and the two deck shadow states at the three densities,
and compares each cell with the same measures.

The limits come from two Slint pictures of the same fixtures a tenth of a logical pixel apart:
the painted box edge moved at most 1 px,
the weighted centre at most 2.61 px on the thin mode outline at 1.5x,
0.39 percent of cell pixels moved by more than 72 channel values,
and the blurred colour by at most 15 values.
The player test allows 1.5 logical px times scale on the box edge,
2.7 px on the centre,
1 percent raw-mismatched pixels and 32 blurred channel values,
about twice the measured tenth-pixel shifts.
The old synthetic `path_commands` case keeps its wider 96 blurred,
2 percent raw and 8 percent ink bounds
because its high-contrast 48 px fills show that femtovg fringe.
Compose snaps a tenth-pixel shift to the same pixels,
so its own shifted pictures are identical.
The painted ink is printed for the player cells but is not a bound there:
on 16 px marks Skia's and femtovg's antialias coverage differs by up to 13.5 percent of the total weight
while the blurred picture differs by at most 15 values.

On the rented 4-vCPU Beam machine on 2027-01-01 the green run measured:
`path_commands` at 1x,
1.5x and 2x with its overlapping contours:
at 1x differed on 75 of 6144 pixels (1.22 percent),
with a 0.38 px centre shift,
a 4.96 percent ink difference and a blurred colour difference of 79 channel values;
at 1.5x differed on 86 of 13824 pixels (0.62 percent) with a 2.09 percent ink difference and 43 blurred values;
at 2x differed on 108 of 24576 pixels (0.44 percent) with a 1.48 percent ink difference and 42 blurred values.
The difference consists of femtovg's one-pixel outer antialias fringe on the high-contrast 48 px fills:
every
differing pixel is Slint ink where Compose has none,
and the shape has no hole left.

`path_stroke` and `path_children` had zero or at most 21 edge pixels over 72,
centre shifts at most 1.19 px and ink differences under 0.9 percent;
`drop_shadow_round` at 1x,
1.5x and 2x had a painted box edge shift of at most 1 px,
centre shifts of 0.02 px and ink differences under 0.4 percent,
a blurred colour difference of at most 8 channel values,
and zero pixels over 72.
The player pictures had a largest blurred colour difference of 15 channel values at 1x
on `quarter_graphic_eq`,
a largest raw mismatch ratio of 0.59 percent with six pixels over 72 at 1x,
a largest centre shift of 0.43 px and a box edge shift of at most 1.5 logical px at 2x
in the soft open-card shadow tail;
`settings_volume_off` moved from a 9.3 percent ink difference and 86 blurred values
to a 2.2 percent ink difference and 9 blurred values at 1x.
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
The scroll axes stay physically left to right,
as Slint's Flickable does,
while the content inside receives the device's reading direction,
so a generated page's layouts mirror while its offsets stay physical and a direction change reaches them while it stands.
Scroll state is Compose `ScrollState`,
so a finger flings with Android's fling.
Wheel scrolling works even when `interactive` is false,
Page Up,
Page Down,
Home and End scroll a focused view,
a focused child scrolls into view,
a focused child at least as tall as the viewport keeps its top edge visible instead of scrolling its bottom into view,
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
a tall focused child keeping its top edge visible,
the screen-reader scroll range and action,
ScrollView bar drawing and dragging,
mouse drag panning only while `mouse-drag-pan-enabled` is true,
mouse drag pan disabled leaving touch panning on,
text growth at 200 percent keeping the top place,
clipping and state restoration,
right-to-left drawing,
and a reading direction change while the Flickable stands.
`SlintFlickablePerformanceTest` changes content-y by 40 px and measured
0 content compositions,
0 child measures and 51,096 bytes allocated on the test thread
on the rented 4-vCPU Beam machine on 2027-01-01.

The listing run of the merged generator over the player's twenty screens
on the fix branch player tree refuses no `Flickable` or `ScrollView` place.
The `Flickable.scroll-to` function is refused by name and line.
`scroll-event` on `TouchArea` is written by the touch-events piece,
and an animation on a Flickable's live
`content-y` with no written binding is written by the Flickable animation support described at the end.

Some behavior differs from Slint on purpose:
ScrollView bars use Material 3 colors and overlay the viewport,
Page Up,
Page Down,
Home and End are handled by the scroll support as well as by authored handlers,
and a mouse drag pans without Slint's fling momentum.


## Fonts and the host platform answer

`SlintFonts.kt` holds one host request and its family cache:
a generated screen asks `SlintFontHost.familyFor(SlintFontRequest(name, axes))`
for a family by name and resolved axis values,
and `SlintFontFamilyCache` returns the made family while those values stay equal.
`parseSlintFontVariations` reads Slint's CSS-style list (`"'opsz' 16"`,
`"'GRAD' 150"`),
and `rememberSlintFontFamily` resolves `opsz` through Compose's non-linear text scale
before asking the host.
`ProvideSlintFontDefaults` carries a window's default family and variations to its texts.
`SlintTextMetrics.textStyle`,
`textInfoH`,
`textInfoV`,
`SlintText`,
`textInputInfoH` and `textInputInfoV` accept the resolved family,
so measuring uses the same axes as drawing.

`SlintPlatform.kt` holds `OperatingSystemType`,
`SlintPlatform.os`,
the host answer that generated `Platform.os` expressions read,
and `SlintPlatform.systemDark`,
the host's dark appearance that Slint's standard `Palette.color-scheme` reads.
Android defaults to `Android` and light.

The Kotlin tests of this module passed on the merged branch.

The 20-screen `--list-what-is-missing` run over the player tree of
`feat/music-player-what-comes-before-the-next-alpha`
refuses no place of this part:
no `font-variations`,
`font-family`,
`default-font-family`,
`default-font-variations`,
window `icon` or `Platform.os`.

## Animated Flickable offsets

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01;
no reviewer from another vendor has read this section.

`FlickableLiveProperty.animate { spec }` installs an `animate` block on a live offset with no written binding,
which is how the player's `folders.slint` `animate content-y` reaches the support.
An assignment then animates from the shown offset to the new offset through `SlintAnimationState` and
`SlintMotionRuntime`,
with the evaluated duration,
delay,
easing,
iteration count,
direction and reduced-motion switch,
and each frame snaps the Compose `ScrollState` straight to the frame's offset without a coroutine.
A user drag or wheel move clears the binding and stops the animation.
The support keeps no written-binding animation on these fields;
the generator refuses a written binding with `animate`,
a state transition and a `ListView` live-offset animation by name and line.
`compose-support/fixtures/slint_accent_and_rail_measurements.json` holds the measured `-24` final offset and
Slint's frame-aligned ease-out samples used by `compile-test`.

## Reused layout cells for repeated rows

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01.

`SlintBoxCell`'s size and alignment overrides are mutable so a generated repeated-row holder can keep one cell per
row place and refresh its constraints on each layout-info read instead of allocating a cell for every row.
The holder `SlintRepeatedRows.cells` in `cli/support/RepeatedScopeRows.kt` owns that cache and
is copied with the generator's support files.
