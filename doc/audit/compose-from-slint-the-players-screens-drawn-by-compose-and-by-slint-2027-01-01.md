# The player's nineteen screens drawn by Compose and Slint, 2027-01-01

Unapproved and non-final.
Written by Pi (model Writer) on 2027-01-01.
Updated by Claude on 2027-01-01 with the hidden-layout and assigned-width mends,
and by Pi (model Writer) on 2027-01-01 with the motion-host mend,
the `TemplateEditor` preview-line and label-patch mends,
the layout-place mend and the opacity group mend;
still unapproved and non-final.
Decided by none;
this is an audit record,
not a change to the player's screens.
The owner has not checked it.

## What was drawn and how

The conformance bench `package/compose-from-slint/cli.conformance`
draws each of the player's nineteen drawable screens from `examples-player/`
in Slint's fork viewer 1.20 and in Compose from the generated Kotlin,
at 411 by 891 logical pixels (dp at density 1),
100 percent text,
light,
left to right.
`TrackListPane` is left out because Android draws that list itself.
The runs were portions of four or five screens on rented Beam machines,
one `mvm run-commit` per portion,
with each portion's report and pictures pulled back before the next.
`AppWindow` ran last.
All numbers below are logical pixels,
which are dp at density 1.
Differences of 1 dp are the two systems rounding text line heights;
they are named where they change a measurement,
not as separate tasks.

Mended on 2027-01-01 by Pi (model Writer):
the bench now waits for each side's animations to end,
draws every screen at 100 and 200 percent text in light and dark,
checks on each side that the variants change the measured text size and the background corner colour,
and allows a side 30 s to draw.
The player's screens were then drawn in all four variants
(76 variants,
4 passed and 72 failed);
the four pictures this mends changed in this record are new pairs from that run.

## What a person meets, worst first

### `AppWindow`: the folded layout and the settled deck both draw now

Observed at 100 percent light,
left to right,
before and after the animation mend of 2027-01-01
(the new picture pair beside the old one).
The hidden-layout mend had already made Compose draw only the folded layout:
the unfolded headers,
rail column and track list are gone from its tree.
Against base `f14b54a9dbe` before this mend,
101 comparison lines failed;
after it 28 failed.
The deck now draws at its settled place:
you see its heading,
seek row,
three transport buttons and both mode rows in both pictures,
and the selected "In order" segment shows its check mark and its label stands at x 281 dp as Slint's does.
The folded list stop is 548 dp high as Slint's is,
ending the 510 dp capture.
Remaining differences are the shared text width and line-height rounding on the list titles and headers,
the screen-reader roles,
names,
descriptions and states (a list has no Compose list role,
rows report click,
descriptions merge into names,
and the slider and radio group have no Compose roles),
the shifted `m-time` at (52, 661) dp against Slint's (193,
684.5) dp,
Compose's extra hidden measure nodes,
the order line,
and the draw time:
Compose took 21855 ms against the bench's 10000 ms limit.
Verdict:
**same** to the eye for the folded list and settled deck;
**worse** to a screen reader for the roles and names,
and the window is still marked as taking too long.
Source:
the hidden layout check in
`package/compose-from-slint/cli/support/LayoutStates.kt`
(`a1832b3e707`),
which returns before drawing a hidden `VerticalLayout`,
`HorizontalLayout` or `FlexboxLayout` (`a1832b3e707`),
the motion-host mend in `SlintMotion.kt` (`1859d4d4874`,
`073d323b3e1`),
and the shared support faults below.
With the bench's 30 second draw limit and the 600 ms settle wait,
Slint drew this window in 2,225 ms.
Opacity now dims a page's own background,
border and shadow together with its content halfway through `page-enter`,
as Slint does;
the settled pair is unchanged.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/app-window-slint-left-compos
-right-after-opacity-group.webp`
(same settled picture as
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/app-window-slint-left-compos
-right-after-motion-host-keeps-init-animations.webp`,
whose before pictures are
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/app-window-slint-left-compos
-right-after-hidden-layouts-hide.webp`
and
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/app-window-slint-left-compos
-right.webp`).

### `SettingsPage`: the Templates heading and first template row stand as Slint places them

Observed at 100 percent light,
left to right.
Compose draws the "Templates" heading at y 64 dp,
44 dp high,
and the two template rows at y 108 and 182 dp,
each 72 dp high,
2 dp apart.
Playback starts at 254 dp,
Appearance at 486,
Memory at 676 and About at 792,
and the body is 936 dp high in Slint's tree.
Before the mend the whole page was scrolled down 108 dp,
so the heading and first row sat above the 827 dp viewport and Compose reported them 0 and 8 dp high;
the cause was Compose focusing the 936 dp tall `list-focus` stop inside the viewport,
whose bottom `SlintFlickableState.bringRectIntoView` scrolled into view.
`FlickableState.kt` now keeps the top edge of a focused rectangle at least as tall as the viewport,
fixed in `f38622592ff`.
The scroll bar now starts under the 64 dp header at y 64 dp and spans the 827 dp list viewport:
the track runs from y 64 to 891 dp,
the thumb from y 64 to 795 dp,
and `zone-touch` stands at (399, 64) dp,
where before the mend both started at y 0 dp.
Verdict:
**same** for the heading,
the first two rows and the scroll bar's places and sizes;
remaining differences are text box widths,
missing `body-flick`,
`volume-path`,
`thumb` and `zone-touch` tags,
and the Permissions row at 55 dp instead of 72 dp.
Source:
`compose-support/.../FlickableState.kt` `bringRectIntoView`,
with the drawn check in `compile-test` `GeneratedSettingsPageTest`.
The three settings shapes were mended in `e47b418a31f` and `0f35e40a47a`:
per-corner radii in `support/Drawing.kt` with missing corners bound from `border-radius`,
conditional implicit-size centering in `writing_kotlin/tree/mod.rs`,
and assigned size on hidden roots and Flickables in `Drawing.kt` and `FlickableView.kt`.
The scroll bar's vertical offset was mended in `5b3b1a8b045`:
a layout cell now reports the logical x and y it gave its child to a state whose bindings read them,
only when the place changed,
`GeneratedSettingsPageTest` checks the scroll bar at y 64 dp and height 827 dp,
and `GeneratedLayoutPlaceReadsTest` checks the place reads in padding,
nested layouts,
a hidden cell,
a hidden layout,
a flexbox row,
a marker placed from a read,
and right to left.
Scrolling:
`GeneratedPlayerPropsPerformanceTest` measures ten one-pixel steps and one swipe;
scrolling evaluates no page binding whose inputs did not change,
and an element's layout info is now kept per input instead of walking the nested tree on every read.
On a rented machine the six-turn median swipe fell from 499 ms to 135 ms (3.61 times faster),
opening fell from 400 ms to 371 ms,
and the whole window's first draw fell from 17.3 s to 1.54 s (11.19 times faster)
with layout info runs falling from 8,609,710 horizontal and 3,000,667 vertical to 482 and 736.
The drawing itself did not change and no new picture pair was drawn in this run.
Screen reader:
`list-focus` has no Compose list role (Compose has none) and offers no click;
the volume slider has no Compose slider role and offers no click,
with its range,
progress action and percentage state description;
switch rows keep their explanations beside their names as the hand-written rows do,
with On or Off as their state;
row descriptions are state descriptions instead of names;
the scroll bar's `thumb` and `zone-touch` are named now;
`body-flick` is missing (Flickable tag),
`volume-path` is missing (Path tag),
and section headings named by label in Slint are untagged in Compose.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/settings-page-slint-left-com
ose-right-after-layout-places.webp`
(before:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/settings-page-slint-left-com
ose-right.webp`).

### `FirstRunPane`: the headline is not drawn at all

Observed at 100 percent light,
left to right.
Compose leaves a blank 50 dp box where Slint draws
"No audio found in the device music library" over two lines in 52 dp.
The content below moves up 1.69 to 2 dp:
the body sentence at y 73 dp instead of 74.69 dp,
the "Open a folder" pill at y 135 instead of 136.69,
and the content is 207 dp high instead of 208.69.
Verdict:
**worse** in Compose;
the main sentence of the first-run screen is missing.
Source:
generator.
A component that inherits `Text`,
here `EvenHeadline`,
gets an empty composable in
`package/compose-from-slint/cli/src/writing_kotlin/component/mod.rs`;
the builtin-root match handles Path,
FocusScope,
TouchArea and layouts
but has no arm for `Text`,
`StyledText` or `Image`.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/first-run-pane-slint-left-co
pose-right.webp`.

### `FeedbackOverlay`: the same picture; only repeated card names are missing

Observed at 100 percent light,
left to right.
Compose now settles in 129 ms and draws the 23 named elements;
Slint draws the 33 named elements.
Both messages stand in the same places and sizes:
the notice pill at (0, 0) dp,
307 by 48 dp,
with its Undo and dismiss controls,
and the error card at (0, 64) dp,
411 by 48 dp,
with its warning glyph,
two wrapped lines,
and its dismiss control.
Three comparison lines fail:
the repeated row root's written `card` id is absent twice,
and the order line follows it,
because the repeated root is named `root` instead of `card`;
that is the written-id task below.
Verdict:
**same** for a person;
**worse** only in the named tree for the repeated `card` id.
Source:
the earlier never-idle was a binding cycle,
not an animation:
support `Items.kt` `intrinsicInfoH` and `intrinsicInfoV` read the element's
own `horizontal-stretch` and `vertical-stretch` while computing its preferred size,
and `FeedbackOverlay`'s `controls.horizontal-stretch` asks `controls-below`,
which asks `controls.preferred-width`,
so the preferred-width read called itself and the Compose frame never reached idle.
Commit `389a4938cf0` leaves stretch out of the intrinsic size reads;
`example/layout_stretch_from_preferred.slint` and `GeneratedLayoutStretchTest`
guard the same shape for any screen,
and `GeneratedFeedbackOverlayTest` checks the drawn message,
no frames at rest,
the hover and focus hold and release,
the action and dismiss clicks,
and the message leaving when the caller drops it.
The bench's wrapper sets `animate-enter: false`,
so the pair draws the settled cards;
with the fade on,
the rows start it before `SlintMotionHost` resets the frame clock
and the card stays at its first frame,
which is the animation capture task below.
Opacity now dims the message card's own container fill,
radius and shadow together with its controls and text halfway through `enter`,
as Slint does;
the settled pair is unchanged.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/feedback-overlay-slint-left-
ompose-right-after-opacity-group.webp`
(same settled picture as
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/feedback-overlay-slint-left-
ompose-right.webp`).

### `TrackMenu`: the card is Slint's height with every row 48 dp high on one line

Observed at 100 percent light,
left to right,
before and after the row-height mend of 2027-01-01
(the new picture pair beside the old one).
Before the mend the card was 301 by 463 dp where Slint's is 298 by 341 dp,
and the rows grew to 65,
85,
85,
74 and 66 dp with their shortcuts shifted down.
After the mend the Compose card is 301 by 341 dp,
3 dp wider and the same height as Slint's,
and its six rows stand at Slint's y places 31,
79,
138,
197,
245 and 293 dp,
each 48 dp high,
with their shortcuts at the row's end on the same line.
The remaining 3 dp of width is the shared text-measure rounding of the label and spacer cells.
The row labels still report cell boxes 50 or 66 dp high inside the 48 dp rows,
the conditional inline value and shortcut still lack their written ids in the named tree,
and every row still folds its shortcut into its spoken name ("Play Enter") and reads its label twice.
Comparison lines fell from 56 to 51;
no other screen changed a line.
Source:
the widthless `preferred-height` lookup now measuring unbounded in
`package/compose-from-slint/cli/src/writing_kotlin/values.rs`,
a box's cross-axis preferred size no longer lifted to its minimum in
`package/compose-from-slint/compose-support/support/src/main/kotlin/screensonce/runtime/SlintBoxSolver.kt`,
and an animated placed node reporting a size inside its parent's bounds in
`package/compose-from-slint/cli/support/AnimationSupport.kt`;
`example/menu_card_children.slint` and
`GeneratedMenuCardChildrenTest` check the drawn card,
one-line rows,
a low window,
200 percent text and a real click.
With the bench's manual test clock and 600 ms settle wait,
the picture is captured after the 120 ms fade,
so the card is drawn;
the card size,
wrapping and screen-reader faults remain.
Opacity now dims the card's own fill,
outline,
drop shadow and children as one group halfway through its fade,
as Slint does;
a settled screen still draws the same pixels.
`support/Opacity.kt` holds the draw-phase layer,
with `example/opacity.slint` and `GeneratedOpacityTest` in `compile-test` checking the drawn pixels,
the group,
a nested opacity,
clipping,
a `Path`,
a `Text`,
a layout,
a `Flickable`,
a `ListView` and a press at opacity 0.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/track-menu-slint-left-compos
-right-after-opacity-group.webp`
(same settled picture as
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/track-menu-slint-left-compos
-right-after-rows-48-dp.webp`,
whose before picture is
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/track-menu-slint-left-compos
-right-after-motion-host-keeps-init-animations.webp`).

### `FileDetailsDialog`: the card is 6 dp short now, and a screen reader hears another grouping

Observed at 100 percent light,
left to right,
before and after the mend of 2027-01-01
(the new picture pair beside the old one).
Before the mend the Compose card was 405 dp high from y 243 to 648 dp;
after the mend it is 351 dp high from y 270 to 621 dp against Slint's 357 dp from y 267 to 624 dp:
3 dp lower at the top and 6 dp shorter overall,
and the 49 dp blank space below the facts and above Close is gone.
The remaining 6 dp is the shared text line-height rounding across the header and fact rows.
The failing comparison lines stayed 25:
the screen-reader grouping and the missing tags are as before,
and the card and footer differences are now these 3 to 6 dp line-height shifts.
The screen-reader facts still differ as before:
the group has no Compose role (Compose has no groupbox role),
so it is a named traversal group with content description "File details"
and state description "Bright Tide.flac" support `Accessibility.kt`.
`short-body` is missing from the Compose named tree because Flickable applies no test id.
Labels named by their spoken text in Slint (File,
Audio,
Codec,
FLAC and FactLine texts)
are drawn in Compose but untagged because they have no written id;
that is a limit of the comparison,
not something a person sees.
Verdict:
**same** to the eye apart from the 3 to 6 dp vertical shift;
**worse** to a screen reader for the grouping and tags.
Source:
the hidden `long-fold` cell was not the cause:
Slint keeps a hidden cell's place and spacing,
and both drawers give that hidden list 0 height for its `min-height: 0`.
The 49 dp came from the visible `short-body` Flickable never recording the width its layout assigned,
so `short-content.width` and `short-body.contentWidth` read 0 and the facts measured too tall;
`FlickableView.kt` and `ListViewElement.kt` now record their assigned width and height through
`slintAssignedSize`
(`a1832b3e707`).
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/file-details-dialog-slint-le
t-compose-right-after-assigned-width.webp`
(before:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/file-details-dialog-slint-le
t-compose-right.webp`).

### `LicensesPage`: the Slint mark is gone; the notice lines keep Slint's height

Observed after the empty-text mend at 100 percent light,
left to right.
Slint draws the 411 by 112 dp attribution band from y 64 to 176 dp
with the "#MadeWithSlint" badge at (12, 76) dp,
387 by 56 dp,
and "Version 1.20.0 / <https://slint.dev/>" at (12, 140) dp,
387 by 24 dp.
Compose draws a blank band of the same 112 dp height,
because `AboutSlint` is the empty placeholder
at `writing_kotlin/tree/views.rs:132-133` and
`writing_kotlin/element/collecting_scope_names.rs:433-434`.
D213 says Android's page goes on without the mark;
the blank gap is what is left in this drawing.
The blank notice line now keeps its place:
Slint's line boxes are 15 dp high and the blank line at y 250 dp keeps its place;
Compose's blank line-box is also at y 250 dp with height 15 dp,
and the following line is at y 265 dp with height 15 dp,
as are the remaining notice lines,
because `support/SlintTextInfo.kt` now measures an empty `Text` as one space's width and ceils the natural line
height,
while an empty `StyledText` stays 0 by 0.
Title,
heading and notice boxes are narrower in Compose but left aligned at the same edge;
this is a separate text-stretching fault.
Verdict:
**worse** in Compose still for the empty band,
for narrower text boxes,
and for the screen-reader and test-id differences below;
the blank line and the 15 dp line heights now match Slint.
Source:
generator for the empty band,
`support/SlintTextInfo.kt` for empty-text width and ceiled line height,
and the separate text-width and accessibility gaps.
Screen reader:
`text-focus` has no Compose groupbox role (Compose has none);
it is a named traversal group and offers no click;
`notice-list` and `flickable` are missing from the named tree
because `support/Accessibility.kt` `slintSemantics` returns without `slintTestTag`;
the repeated `fold-line` id is written as test id `root` by
`writing_kotlin/component/fields_and_bindings.rs:396-415`.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/licenses-page-slint-left-com
ose-right.webp`.

### `DeckAsAButton`: Slint leaves the screen blank while Compose shows the button

Observed at 100 percent light,
left to right.
The Slint picture is one solid colour,
white.
Compose draws a 56 by 56 dp pale blue round face at the lower right,
from (339, 819) to (395, 875) dp.
The wrapped example passes no deck content to `DeckAsAButton`,
so the deck card has height 0:
Slint clips the face away inside that zero-height card,
while Compose still draws it.
With a real deck body the card has height and both should draw it;
that case was not measured.
Verdict:
**better** in Compose for this example,
with that wrapper caveat.
Source:
system clipping difference in support `Drawing.kt` `Rectangle` and `SlintPlace`,
and the example wrapper `deck_as_a_button_bench.slint`.
Screen reader:
`button-stop` stands at the same 56 by 56 dp at (339,
819),
with the name "Playback controls.
Playing:
Lantern Harbour,
Bright Tide.
Play in order."
and the description "Opens the playback controls" as its state description
(support `Accessibility.kt`).
Hidden measurement children (`holder`,
`measure`,
repeated `album-line`,
`track-line`,
`letter-text`,
`mark`) are 0 by 0 dp in Compose and absent from Slint's tree;
Slint's `album-line` and `track-line` in the hidden measure are 0 by 19 dp at
(205.5, 436) dp where Compose reports 0 by 0 dp at (0,
0).
None is visible.
The earlier record's StackOverflow is gone:
the merged preferred-height fix `781a3e70d09` lets the screen draw.
Mended on 2027-01-01:
the example now gives DeckAsAButton a TransportDeck body on both sides,
so the card has height and Slint also draws the 56 by 56 dp round face at (339, 819) dp;
the 79 lines at 100 percent light mostly repeat the deck body's own text and layout differences,
beside the screen-reader difference named above.
Opacity now dims the round face's own background and shadow together with its face content halfway through
`face-opacity`,
as Slint does;
the settled pair is unchanged.
Picture (new pair):
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/deck-as-a-button-slint-left-
ompose-right-after-opacity-group.webp`
(same settled picture as
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/deck-as-a-button-slint-left-
ompose-right.webp`).

### `TransportDeck`: the same picture now, while the screen reader still misses roles

Observed at 100 percent light,
left to right,
before and after the animation mend of 2027-01-01
(the new picture pair beside the old one).
Before the mend the selected "In order" segment showed no check mark and its label stood 13 dp left,
at x 268 dp instead of 281 dp,
because the 150 ms check animation was cleared when the host composed.
After the mend the check mark draws in both pictures and the label stands at x 281 dp as Slint's does;
the two decks match.
Comparison lines fell from 18 to 16:
the missing check mark and the shifted label went,
and the order line changed only because it now lists the drawn check mark.
The elapsed time reads 1:00 in both pictures,
but `seek-stop` says "0:00 of 3:35" in Slint and "1:00 of 3:35" in Compose;
that is **better** in Compose.
Remaining differences are the hidden empty title texts in Compose's measure,
`m-time` at (52, 57) dp against Slint's (193,
80.5) dp,
the `seek-stop` value and description,
`seek-stop` without a Compose slider role (Compose has none),
`mode-control` without a Compose radiogroup role,
segments reporting selected instead of checked with their click,
the folder and title touches folding their descriptions into their names,
and the order line.
Verdict:
**same** to the eye;
**worse** to a screen reader for the missing roles and descriptions.
Source:
the motion-host mend in `SlintMotion.kt` (`1859d4d4874`,
`073d323b3e1`),
with `example/init_fade.slint` and `GeneratedInitFadeTest` in `compile-test`.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/transport-deck-slint-left-co
pose-right-after-motion-host-keeps-init-animations.webp`
(before:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/transport-deck-slint-left-co
pose-right.webp`).

### `PermissionsPage`: the row is 2 dp shorter and the description is merged

Observed at 100 percent light,
left to right.
Compose's notification row is 75 dp high from y 64 dp where Slint's is 77 dp,
and its status line is at y 111 dp instead of 112 dp.
Pictures otherwise match.
Verdict:
**same** to the eye apart from the 2 dp row height;
the screen reader gets the name "Notifications" and the description
"For measuring and problems.
Optional.
Allowed" separately.
Source:
text line-height rounding (16 dp lines in Compose against 17 dp in Slint);
support `Accessibility.kt` puts the description in the state description.
`body-flick` and the conditional `fold-notifications-row` are missing from the named tree
(Flickable without `slintTestTag`,
and generated `root` id).
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/permissions-page-slint-left-
ompose-right.webp`.

### `TextSizePage`: the same picture; the spinbox roles and the reset state differ

Observed at 100 percent light,
left to right.
The two pictures look the same.
Verdict:
**same** to the eye,
the screen reader gets the spinbox roles and separate descriptions.
Each of the four `number-stop` steppers is a value picker with its value and range,
and keeps the click that starts editing;
the reset control keeps "All four are at their default sizes" as its state description,
and Compose still reports the reset disabled while the Slint viewer reports it enabled.
Source:
support `Accessibility.kt` role,
description and enabled mapping.
`body-flick` is missing (Flickable tag) and each conditional `value-text` is missing
(generated `root` id);
label lines are narrower but drawn at the same left edge.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/text-size-page-slint-left-co
pose-right.webp`.

### `FolderPickerPane`: the same picture; the list and item roles and the current-folder description are lost

Observed at 100 percent light,
left to right.
The two pictures look the same.
Verdict:
**same** to the eye;
the screen reader gets the list count,
the item places and the selected state.
`list-stop` has no Compose list role (Compose has none) and carries the list count
without a click;
each `name-touch` is a button with its place in the list and its selection,
and the selected folder's "Current folder" is its state description instead of part of its name;
the rail's `cell-touch` radio buttons report selected or not selected instead of checked
and keep their click.
Source:
support `Accessibility.kt` plus the bench's action table.
`rail` and `names-flick` are Flickables without `slintTestTag`;
`rail-row`,
`name-row` and `selection-bar` are repeated or conditional roots
whose written id the generator replaces with `root`.
`heading-label` and `name-label` boxes are 332 to 341 dp narrower in Compose
because left-aligned text does not stretch across its cell;
the words are drawn at the same left edge,
while the centered rail letters now fill their cells and center as Slint draws them.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/folder-picker-pane-slint-lef
-compose-right.webp`.

### `MemoryPage`: the same picture; the spinbox role is lost

Observed at 100 percent light,
left to right.
The two pictures look the same.
Verdict:
**same** to the eye,
the screen reader gets the value-picker role and the separate reset description.
`number-stop` is a value picker with its value and range and keeps its click;
`reset-stop` keeps "Reset to Automatic" as its state description.
Source:
support `Accessibility.kt`.
`body-flick` is missing (Flickable tag) and conditional `value-text` is missing
(generated `root` id);
title,
label and reset text boxes are narrower but drawn at the same left edge.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/memory-page-slint-left-compo
e-right.webp`.

### `SearchPage`: the header and rows stand as in Slint; the named tree and screen reader still differ

Observed at 100 percent light,
left to right.
Compose's `header-fold` and `header-row` are 411 by 72 dp as Slint draws them,
Back,
the query field and Clear stand at y 12 dp,
the divider is at y 72 dp,
and `body-area` is 818 dp high from y 73 dp.
The three result rows stand at y 73,
145 and 217 dp,
each 72 dp high.
The words and pictures match;
result row text boxes are 1 dp lower and 1 dp shorter in the second and third rows,
the `title-text` segment boxes are 3 to 25 dp narrower at the same left edge,
and `field-area` loses role textinput.
Verdict:
**same** to the eye;
**worse** to a screen reader and to the named tree.
Source:
the first reading blamed `SlintBoxSolver.kt` `boxInfoV` and `boxInfoH` for summing and taking the minimum of their
children's stretch;
measured in Slint 1.19.1,
a box's main-axis stretch is the sum and its cross-axis stretch the minimum of its cells,
as the solver already did.
The fault was that a non-layout element did not merge the layout info of its unplaced children,
so `back-target` and `clear-target` (Rectangles whose Path content caps them at 48 dp) reported an unbounded maximum,
and `header-fold` kept stretch 1 and shared the page's extra room with `body-area`.
The generator and support now merge child layout info into non-layout elements.
`results`,
`flickable`,
`fold-row`,
`row-glyph` and `current-bar` are missing from the named tree
because ListView and Flickable do not apply `slintTestTag`,
repeated root ids become `root`,
and Paths carry no tag.
Screen reader:
`row-touch` loses role listitem and gains a click action and selected false;
the current row folds "Current track,
playing" into its name;
all row descriptions are merged.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/search-page-slint-left-compo
e-right.webp`.

### `TemplateEditor`: preview lines and the label patch now match Slint

Observed at 100 percent light,
left to right,
before and after the mends of 2027-01-01
(the new picture pair beside the old one).
Before the mends Compose cut the two lines under the preview rows off at 300 dp
where Slint draws them to the 411 dp page edge,
and drew the template field's frame through the label "Template"
where Slint lays a canvas-coloured patch behind the word.
After the mends `preview-fold` and `preview-content` are 411 dp wide,
as tall as Slint draws them,
both hairlines reach the page edge,
and the label patch hides the border behind "Template".
The shared branch's text line-height change also removed the earlier 1 to 2 dp vertical drift,
so the notes,
template field and every field row below stand at Slint's places.
Verdict:
**same** to the eye;
28 comparison lines still fail on text boxes narrower than their cells,
the empty `kept-note-text` collapsed to 0 by 0 dp,
`label-layout` 1 dp narrower,
the last field row 1 dp shorter,
and `field-input`'s missing Compose text-input role and offered click.
Source:
the fixed-size read of a `width: parent.width` layout child capped its parent at the first
unbounded width
(the 300 dp preferred width of the whole body),
which `ItemState.widthFillsParent`/`heightFillsParent` and the generator's mark of a
cross-axis fill binding now prevent;
`support/Drawing.kt` now draws a rectangle's border before its children,
so the label patch covers the frame;
`example/cross_fill_line.slint` with `GeneratedCrossFillLineTest` and
`example/label_break_patch.slint` with `GeneratedLabelBreakPatchTest` check the drawn results.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/template-editor-slint-left-c
mpose-right-after-cross-axis-lines-and-label-patch.webp`
(before:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/template-editor-slint-left-c
mpose-right.webp`).

### `CoverTopRow`: the same picture; a path glyph and an expanded state are named differently

Observed at 100 percent light,
left to right.
The two pictures match to the eye.
The three comparison failures are representation and test names:
`open-glyph`,
an 18 by 18 dp drawn Path at (314, 19) dp,
is drawn in both but absent from Compose's named tree because `support/Paths.kt`
does not apply `slintTestTag`;
`trigger-stop` has value `Collapsed` in Compose where Slint reports none
because `support/Accessibility.kt` writes `accessible-expanded` into
the state description and the bench's Slint reader does not read expanded;
the order line follows the missing glyph.
Verdict:
**same** for a person;
the tasks are the missing name and the expanded representation.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/cover-top-row-slint-left-com
ose-right.webp`.

### `UnfoldedFoldersHeader`: the same picture; the open glyph loses its name

Observed at 100 percent light,
left to right.
The two pictures match to the eye.
The bench rejects the screen for the `open-glyph` Path at (287, 19) dp,
18 by 18 dp,
drawn in Compose but absent from its named tree because Paths carry no test id,
and the order line follows it.
The title text box is narrower while its left edge matches.
Verdict:
**same** to a person.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/unfolded-folders-header-slin
-left-compose-right.webp`.

### `UnfoldedTrackHeader`: the same picture

Observed at 100 percent light,
left to right.
The two pictures match to the eye.
The only difference is the title text box width (141 dp against 283 dp),
drawn at the same left edge.
Verdict:
**same**.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/unfolded-track-header-slint-
eft-compose-right.webp`.

### `HeaderActions`: the same by eye and by measurement

Observed at 100 percent light,
left to right.
The bench passed the screen with no failure;
the search and settings glyphs stand at the same places and sizes in both pictures.
Verdict:
**same**.

## What the 200 percent and dark runs showed

Mended on 2027-01-01:
every player example wrapper now sets `Sp.to` from `bench-text-scale`
in its `init` and `changed` handler,
sets `Theme.scheme-override` from `bench-dark` in a `changed` handler,
and leaves the Compose side's `LocalDensity` at the variant's font scale,
where Compose's `sp` table matches Slint's `Sp.of`;
each player case now lists `text-100-light-ltr`,
`text-200-light-ltr`,
`text-100-dark-ltr` and `text-200-dark-ltr`.
The bench checks each side separately that a dark picture's top-left corner colour differs from its light
partner's and that a larger text-scale picture changes a text element's measured size;
`HeaderActions` has no text and `DeckAsAButton` shows no text element with positive size,
so those two skip the text check.
The full run had 4 passing variants and 72 failing,
with `HeaderActions` passing all four of its variants.

## What the review of 2026-12-31 claimed, checked in today's code

- "`AboutSlint` is an empty place on Android":
  still true in the code.
  The generator now lives in folders:
  the empty placeholder is written at
  `package/compose-from-slint/cli/src/writing_kotlin/tree/views.rs:132-133`
  and its state name at
  `package/compose-from-slint/cli/src/writing_kotlin/element/collecting_scope_names.rs:433-434`.
- "`DeckAsAButton` does not draw":
  mended by `781a3e70d09`;
  it drew in Compose in 138 ms in portion A and in `AppWindow`.
- "Drawn Path elements lose their written ids":
  mended in this branch:
  `Path` now applies `slintTestTag`,
  and `ListView`,
  `Flickable`,
  `ScrollView` and the root of an `if` or `for` element carry their written id too.
- "`accessible-expanded` adds a value difference":
  still true at
  `package/compose-from-slint/cli/support/Accessibility.kt:221-226`.
- "The generator refuses `AppWindow` because of the Slint logo":
  no longer true after `e4f3904ed57`;
  the generator wrote and Compose drew the whole `AppWindow` (148 named elements).
  The Slint side needed the `testable` experimental feature added to the
  example's `case.json` on the guest because `song_row.slint:81` uses `@testable`;
  that addition was not committed here.
- The old record's generator paths were long files then;
  the merged tree has them under `writing_kotlin/tree/`,
  `writing_kotlin/element/` and `writing_kotlin/component/`.

## What was run and what it answered

- Portion A,
  `CoverTopRow`,
  `DeckAsAButton`,
  `FileDetailsDialog` and `FirstRunPane`,
  at 100 percent light,
  left to right:
  four screens drew on both sides in 304.658 s of Gradle time;
  four failed comparison with the differences above.
  `FeedbackOverlay` was tried with that portion and failed Compose
  with the 60 second not-idle error.
- Portion B,
  `FolderPickerPane`,
  `HeaderActions`,
  `LicensesPage`,
  `MemoryPage`
  and `PermissionsPage`,
  at 100 percent light,
  left to right:
  all five drew on both sides in 10.310 s of Gradle time;
  `HeaderActions` passed,
  the other four failed.
- Portion C,
  `SearchPage`,
  `SettingsPage`,
  `TemplateEditor` and `TextSizePage`,
  at 100 percent light,
  left to right:
  all four drew on both sides in 92.529 s of Gradle time;
  all four failed.
- Portion D,
  `TrackMenu`,
  `TransportDeck`,
  `UnfoldedFoldersHeader` and
  `UnfoldedTrackHeader`,
  at 100 percent light,
  left to right:
  all four drew on both sides in 97.158 s of Gradle time;
  all four failed.
- `AppWindow` last,
  at 100 percent light,
  left to right:
  Compose drew 148 named elements in 2004 ms;
  Slint drew in 15810 ms,
  over the bench's 10000 ms limit;
  143 lines failed,
  including every difference above.
- Variants:
  `SettingsPage`,
  `FolderPickerPane`,
  `SearchPage`,
  `TransportDeck`
  and `TrackMenu` at `text-200-light-ltr` and `text-100-dark-ltr`;
  all ten drew,
  all ten failed,
  and the two issues above make the numbers invalid.
- Environment failures kept with the run:
  one run lacked the Android SDK because its command did not name `gradlew`;
  one hit an older template's stale duplicate Kotlin class;
  two missed the viewer or its runtime libraries and one needed a rebuilt viewer;
  the first `AppWindow` run missed `testable`.
  They cost time,
  not measurements.
- After the mend:
  `AccessibilitySemanticsTest` passed all its cases
  (six of eight failed at `92fe1bf8ae4`),
  and the neighbour compile-test cases passed too.
- `draw-pairs` over the eighteen drawable screens (all but `FeedbackOverlay`,
  whose Compose frame still never rests) before and after the mend
  gave the same number of differing lines per screen:
  `AppWindow` 143 and 143,
  `CoverTopRow` 3 and 3,
  `DeckAsAButton` 13 and 13,
  `FileDetailsDialog` 25 and 25,
  `FirstRunPane` 9 and 9,
  `FolderPickerPane` 34 and 34,
  `HeaderActions` 0 and 0,
  `LicensesPage` 25 and 25,
  `MemoryPage` 9 and 9,
  `PermissionsPage` 13 and 13,
  `SearchPage` 56 and 56,
  `SettingsPage` 117 and 117,
  `TemplateEditor` 91 and 91,
  `TextSizePage` 17 and 17,
  `TrackMenu` 35 and 35,
  `TransportDeck` 28 and 28,
  `UnfoldedFoldersHeader` 3 and 3 and
  `UnfoldedTrackHeader` 1 and 1.
  The Compose pictures were byte-identical before and after.
- After the hidden-layout and assigned-width mend (`a1832b3e707`):
  `GeneratedHiddenLayoutTest` and `GeneratedFlickableSizedRowTest` failed before it
  (the hidden FlexboxLayout's action was still in the screen-reader tree;
  the Flickable recorded 0 dp assigned width and its content drew 28 dp wide against 200 dp assigned)
  and passed after it,
  as did `FlickableTest`,
  `GeneratedListViewTest`,
  `GeneratedRowsAndConditionsTest`,
  `GeneratedAppDrawnTest`,
  `AccessibilitySemanticsTest`,
  the targeted `compose-support` Flickable/ListView/box tests,
  and all 97 `compose-from-slint` Rust tests.
- `draw-pairs` over the eighteen drawable screens (all but `FeedbackOverlay`,
  whose Compose frame still never rests and hung past a 15 minute bound)
  before `735b025674a` and after the mend gave these differing line counts (before and after):
  `AppWindow` 142 and 109,
  `CoverTopRow` 3 and 3,
  `DeckAsAButton` 13 and 12,
  `FileDetailsDialog` 25 and 25,
  `FirstRunPane` 9 and 9,
  `FolderPickerPane` 34 and 34,
  `HeaderActions` 0 and 0,
  `LicensesPage` 25 and 25,
  `MemoryPage` 9 and 9,
  `PermissionsPage` 13 and 13,
  `SearchPage` 56 and 56,
  `SettingsPage` 117 and 117,
  `TemplateEditor` 91 and 88,
  `TextSizePage` 17 and 17,
  `TrackMenu` 59 and 59,
  `TransportDeck` 28 and 28,
  `UnfoldedFoldersHeader` 3 and 3 and
  `UnfoldedTrackHeader` 1 and 1.
  No screen gained a failing element;
  `DeckAsAButton` and `TemplateEditor` each lost hidden-tree entries
  (`holder`,
  `help-block`,
  `help-description`,
  `help-signature`) that Slint lacks,
  and their order lines moved closer to Slint's.
- For the Settings row mend,
  the same eighteen screens were drawn at `735b025674a` before `f38622592ff` and after it with the shared branch
merged;
  `SettingsPage` fell from 117 differing lines to 52,
  every other screen kept its number of differing lines
  (`AppWindow` 142,
  `CoverTopRow` 3,
  `DeckAsAButton` 13,
  `FileDetailsDialog` 25,
  `FirstRunPane` 9,
  `FolderPickerPane` 34,
  `HeaderActions` 0,
  `LicensesPage` 25,
  `MemoryPage` 9,
  `PermissionsPage` 13,
  `SearchPage` 56,
  `TemplateEditor` 91,
  `TextSizePage` 17,
  `TrackMenu` 59,
  `TransportDeck` 28,
  `UnfoldedFoldersHeader` 3 and `UnfoldedTrackHeader` 1),
  and the new `settings-page-slint-left-compose-right.webp` pair shows the heading and both rows at Slint's places.
  The red unit check `aFocusedChildTallerThanTheViewportKeepsTheTopVisible` measured `content-y` -300 dp before the
fix and 0 after;
  the red drawn check `GeneratedSettingsPageTest` measured heading height 0 dp before the fix and 44 after.
- `draw-pairs` over the eighteen drawable screens at base `860cee0b505` and after our mends at `dea88f0111d`:
  `SettingsPage` fell from 122 to 117 differing lines,
  `TemplateEditor` from 92 to 90,
  `AppWindow` from 143 to 142,
  and every other screen stayed equal except `TrackMenu`,
  which rose from 35 to 59 because the merged shared branch changed `menu.slint` and not this mend;
  `FeedbackOverlay` still never rests,
  so no pair was drawn for it.
- `draw-pairs` over all nineteen screens at base `f14b54a9dbe` before the motion-host mend and after it at
`e7b5dd3c5f3`:
  differing lines before and after were
  `AppWindow` 101 and 28,
  `CoverTopRow` 1 and 1,
  `DeckAsAButton` 13 and 13,
  `FeedbackOverlay` 0 and 0,
  `FileDetailsDialog` 15 and 15,
  `FirstRunPane` 0 and 0,
  `FolderPickerPane` 19 and 19,
  `HeaderActions` 0 and 0,
  `LicensesPage` 25 and 25,
  `MemoryPage` 6 and 6,
  `PermissionsPage` 5 and 5,
  `SearchPage` 8 and 8,
  `SettingsPage` 46 and 46,
  `TemplateEditor` 32 and 32,
  `TextSizePage` 11 and 11,
  `TrackMenu` 57 and 56,
  `TransportDeck` 18 and 16,
  `UnfoldedFoldersHeader` 1 and 1 and
  `UnfoldedTrackHeader` 1 and 1.
  No screen outside those three gained a differing line;
  `AppWindow`'s one extra timing line is Compose's 21855 ms draw warning,
  and its settled deck removed the hidden-deck lines.
- For the layout-place mend,
  the red commit `f85e5b4f647` ran `GeneratedLayoutPlaceReadsTest` and `GeneratedSettingsPageTest`
  against the generator before the mend:
  `col-first-x` was 0 against Slint's 10,
  right-to-left `row-first x` was 0 against 250,
  and `scroll bar y` was 0 against 64.
  The final commit `16716117c9d` passed those tests,
  their layout neighbours,
  `GeneratedLayoutRowsPerformanceTest`,
  `GeneratedAccentAndRailPerformanceTest`,
  and the box and flexbox numeric tests in `compose-support`;
  the generator's 100 Rust tests and Clippy passed too.
  The performance tests kept 0 screen compositions and 0 window measures for one added row
  at ten and at a thousand rows,
  for an accent change,
  and for a rail animation frame;
  the added row allocated 116,192 bytes at ten rows and 826,328 bytes at a thousand rows.
- `draw-pairs` over all nineteen player screens at
  the shared base `f14b54a9dbe` before this mend and at `16716117c9d` after it
  gave these differing lines per screen (before and after):
  `AppWindow` 101 and 101,
  `CoverTopRow` 1 and 1,
  `DeckAsAButton` 13 and 13,
  `FeedbackOverlay` 0 and 0,
  `FileDetailsDialog` 15 and 15,
  `FirstRunPane` 0 and 0,
  `FolderPickerPane` 19 and 19,
  `HeaderActions` 0 and 0,
  `LicensesPage` 25 and 25,
  `MemoryPage` 6 and 6,
  `PermissionsPage` 5 and 5,
  `SearchPage` 8 and 8,
  `SettingsPage` 46 and 44,
  `TemplateEditor` 32 and 32,
  `TextSizePage` 11 and 11,
  `TrackMenu` 57 and 57,
  `TransportDeck` 18 and 18,
  `UnfoldedFoldersHeader` 1 and 1,
  and `UnfoldedTrackHeader` 1 and 1.
  Only `SettingsPage` changed:
  its `thumb` and `zone-touch` lines at y 0 against Slint's 64 disappeared,
  and no screen gained a differing line.

- `draw-pairs` over all nineteen screens at base `b8c31df0ff2` before our mends and after them at `4921ee20a8d`:
  differing lines before and after were
  `AppWindow` 28 and 28,
  `CoverTopRow` 1 and 1,
  `DeckAsAButton` 13 and 13,
  `FeedbackOverlay` 0 and 0,
  `FileDetailsDialog` 15 and 15,
  `FirstRunPane` 0 and 0,
  `FolderPickerPane` 19 and 19,
  `HeaderActions` 0 and 0,
  `LicensesPage` 25 and 25,
  `MemoryPage` 6 and 6,
  `PermissionsPage` 5 and 5,
  `SearchPage` 8 and 8,
  `SettingsPage` 44 and 44,
  `TemplateEditor` 28 and 28,
  `TextSizePage` 11 and 11,
  `TrackMenu` 56 and 51,
  `TransportDeck` 16 and 16,
  `UnfoldedFoldersHeader` 1 and 1 and
  `UnfoldedTrackHeader` 1 and 1.
  No other screen gained or lost a differing line.
- `draw-pairs` over all nineteen screens at base `882ad8f88f0` before the opacity mend
  and at `1e7576ca5de` after it drew 76 variants and gave these differing lines per screen,
  summed across each screen's four variants (before and after):
  `AppWindow` 169 and 169,
  `CoverTopRow` 6 and 6,
  `DeckAsAButton` 24 and 24,
  `FeedbackOverlay` 50 and 50,
  `FileDetailsDialog` 60 and 60,
  `FirstRunPane` 18 and 18,
  `FolderPickerPane` 76 and 76,
  `HeaderActions` 0 and 0,
  `LicensesPage` 106 and 106,
  `MemoryPage` 84 and 84,
  `PermissionsPage` 18 and 18,
  `SearchPage` 76 and 76,
  `SettingsPage` 318 and 318,
  `TemplateEditor` 232 and 232,
  `TextSizePage` 224 and 224,
  `TrackMenu` 140 and 140,
  `TransportDeck` 176 and 176,
  `UnfoldedFoldersHeader` 4 and 4 and
  `UnfoldedTrackHeader` 4 and 4.
  No screen gained or lost a differing line,
  and all 356 drawn pictures are byte-identical before and after.
  The red test commit `b40a24ccc69` failed `GeneratedOpacityTest` at base `d702ca68375`
  with the opacity 0 fill still drawn red,
  and the test passed after the mend in `22356c000d5` with 0 screen compositions on an opacity change.

## Mends in order, one task each

1. **Honor `visible` on layout states**.
   Done in `a1832b3e707`.
   `AppWindow` drew folded and unfolded layouts together;
   `package/compose-from-slint/cli/support/LayoutStates.kt` now returns before drawing a
   `VerticalLayout`,
   `HorizontalLayout` or `FlexboxLayout` whose `visible` is false,
   and `Empty` does the same in `Drawing.kt`.
   A hidden layout inside a layout still keeps its place and spacing as Slint does,
   because its cell still reports its layout info.
   `GeneratedHiddenLayoutTest` in `compile-test` checks the hidden direct layouts draw nothing,
   take no press and no Tab stop,
   and the hidden layout inside a row keeps blue at x 70 dp.
2. **Mended:
   give a non-layout element the layout info of its unplaced children**.
   `SearchPage` now draws `header-fold` and `header-row` at 72 dp and `body-area` at 818 dp from y 73 dp;
   the cause was not `SlintBoxSolver.kt` `boxInfoV` and `boxInfoH`,
   whose box stretch sum on the main axis and minimum on the cross axis match Slint's measured layouts,
   but that a `Rectangle` with children did not merge its unplaced children's layout info,
   so the Path-filled side controls' 48 dp maximum never capped the header.
   The generator and support now merge that child info in `support/Items.kt`,
   `writing_kotlin/element_sizes_and_addresses.rs` and `writing_kotlin/scope_instances/mod.rs`,
   with `LayoutInfo.mergeLayoutInfo`,
   and `example/nested_header_share.slint` with `GeneratedNestedHeaderShareTest` draws it.
3. **Keep a focused rectangle taller than the viewport at its top**.
   Done in `f38622592ff`.
   `SettingsPage` got a heading 0 dp and first row 8 dp high and shifted up 108 dp because
   Compose focused the 936 dp tall `list-focus` stop inside the 827 dp viewport,
   and `SlintFlickableState.bringRectIntoView` scrolled its bottom into view;
   `compose-support/.../FlickableState.kt` now aligns a focused rectangle at least as tall as the viewport
   to its top edge and one at least as wide to its start edge instead.
   `SlintFlickableNumericTest.aFocusedChildTallerThanTheViewportKeepsTheTopVisible` checks it in `compose-support`,
   and `GeneratedSettingsPageTest` draws the Settings heading and rows at Slint's places.
4. **Draw components that inherit `Text`,
   `StyledText` or `Image`**.
   `FirstRunPane` loses its headline;
   place `package/compose-from-slint/cli/src/writing_kotlin/component/mod.rs`,
   where the builtin-root match has no arm for those types.
5. **Stop `FeedbackOverlay` asking for frames when nothing moves**.
   Done in `389a4938cf0`.
   The screen never came to rest because support `Items.kt` `intrinsicInfoH` and `intrinsicInfoV`
   read the element's own stretch while computing its preferred size,
   and the overlay's `controls.horizontal-stretch` asks its own `preferred-width`.
   The intrinsic reads now leave stretch out;
   `example/layout_stretch_from_preferred.slint` and `GeneratedLayoutStretchTest` hold it,
   and `GeneratedFeedbackOverlayTest` checks the message draws,
   settles,
   holds on hover and focus,
   runs its controls and leaves.
   The pair matches Slint;
   only the repeated `card` root id stays missing,
   which is task 10.
6. **Mended:
   give `TrackMenu` Slint's height and one-line 48 dp rows**.
   The widthless preferred-height lookup measures unbounded,
   a box's cross-axis preferred size keeps its cells' preferred sizes instead of its largest minimum,
   and an animated placed node reports a constrained size while overflowing as Slint does;
   the card is 341 dp high and every row 48 dp with its shortcut at the end.
   The labels' 66 dp cell boxes,
   the conditional ids and the doubled screen-reader words stay with tasks 8 and 10.
7. **Make mapped scrollables keep the width their layout assigns**.
   Done in `a1832b3e707`.
   `FileDetailsDialog` gained 49 dp of blank card height before;
   the cause was not the hidden `long-fold` cell
   (Slint keeps hidden layout cells' place and spacing,
   and both drawers give that hidden list 0 height),
   but the visible `short-body` Flickable never recording its assigned width,
   so the facts measured at width 0.
   `FlickableView.kt` and `ListViewElement.kt` now record their assigned width and height;
   `GeneratedFlickableSizedRowTest` in `compile-test` checks the drawn fill width and list row width.
   `FileDetailsDialog`'s card fell from 48 dp too tall to 6 dp shorter from text line-height rounding.
8. **Give screen-reader roles and states as the hand-written app does**.
   Done in `5fa4716f849` and `3d6c5c2343a`.
   `package/compose-from-slint/cli/support/Accessibility.kt` gives `list-item` the button role
   and `spinbox` the value picker role,
   maps a radio button's authored checked flag to `selected` instead of `toggleableState`,
   makes a `groupbox` a named traversal group,
   gives a `list-item` its description as its state ("Current track"),
   as the hand-written app does,
   and lets TalkBack say every other description after the name
   (at `21ad8b43993`,
   where the sections of the screens describe it,
   every description was a state,
   which TalkBack says before the name;
   changed by Claude on 2027-01-01),
   and adds the default click action only for roles that offer one;
   lists,
   list items,
   radio groups and sliders keep their collection,
   range and selection semantics.
   `AccessibilitySemanticsTest` in `compile-test` checks all of it at 200 percent text and right to left;
   `example/accessibility.slint` carries the roles and actions the player uses.
9. **Tag drawn `Path`,
   `Flickable` and `ListView` elements with their written ids** (mended).
   `support/Paths.kt`,
   `support/ListViewElement.kt` and
   `compose-support/.../FlickableView.kt` now apply `slintTestTag`,
   and `GeneratedWrittenIdsTest` finds `mark`,
   `outline`,
   `flick`,
   `view` and `results` in the drawn tree.
10. **Use the written id for repeated and conditional element roots** (mended).
    `writing_kotlin/component/fields_and_bindings.rs` now writes the written id on a nested scope root
    and keeps `root` for the selected window root only;
    `GeneratedWrittenIdsTest` finds `shown` and both `row` roots under their ids and no `root` tag.
11. **Give an empty `Text` its line height**.
    Mended:
    an empty `Text` and `TextInput` keep one space's width and one ceiled natural line height with and without wrap,
    an empty `StyledText` stays 0 by 0,
    and `LicensesPage`'s blank line-box is 15 dp high at y 250 dp with the next line at y 265 dp;
    the fixture and `GeneratedEmptyTextTest` hold the Slint 1.19.1 boxes.
    The `ListView` row root's written `min-height` is still not applied when its content is shorter than the minimum.
12. **Capture Compose animations settled** (mended).
    `TrackMenu` was transparent,
    `TransportDeck`'s check mark was missing and
    `AppWindow`'s deck was hidden at the first frame;
    `SlintMotionRuntime` now counts composed hosts,
    so a state made before its host keeps an animation started in `init`,
    two hosts at once keep each other's animations,
    and the clock clears only when the last host leaves;
    a retained screen registers its unfinished animation again when shown (`1859d4d4874`,
    `073d323b3e1`).
    `example/init_fade.slint` and `GeneratedInitFadeTest` check a state made before and after the host,
    a second host coming and going,
    and a screen removed and shown again,
    by value and drawn pixel;
    the red test failed before the mend and passes after it.
    The bench's Compose test turns the test clock's automatic advance off and advances it three fixed 1,000 ms steps
    after each case;
    `slint.ts` waits 600 ms after the state is applied and gives each session a private
    `XDG_RUNTIME_DIR`;
    `never_rests` shows a screen that never idles no longer blocks the screen after it.
13. **Wire the bench variants** (done 2027-01-01).
    Every wrapper under `package/compose-from-slint/cli.conformance/examples-player/` sets `Sp.to` and applies
    `Theme.scheme-override` in `changed` handlers,
    the Compose wrappers pass `textScale` to `LocalDensity`,
    and
    `variant_check.ts` checks on both sides that dark changes the background corner colour and larger text changes a
    measured text size.
14. **Allow the whole window's draw time** (done 2027-01-01).
    `examples-player/app_window/case.json` already lists the `testable` feature (commit `9256002582d`);
    `DRAW_LIMIT_MS` in `src/draw_and_compare.ts` is 30,000 ms,
    measured against the earlier 15,810 ms Slint draw.
15. **Decide what `AboutSlint` draws for Android**.
    The band keeps 112 dp of blank space;
    place `writing_kotlin/tree/views.rs:132-133` and
    `writing_kotlin/element/collecting_scope_names.rs:433-434`.
16. **Give the `DeckAsAButton` example real deck content** (done 2027-01-01).
    `examples-player/deck_as_a_button/` wraps the button with a `TransportDeck` body on both sides in its own
    generated Kotlin package;
    both draw the closed round face.
17. **Round each rectangle corner on its own,
    center an unplaced text,
    and measure hidden roots and Flickables**.
    Done in `860cee0b505`,
    `e47b418a31f`,
    `0f35e40a47a` and `d18eb64c06b`.
    The volume track's outer ends round and its inner ends stay square,
    "Aa" centers in its icon circle,
    and the scroll bar draws on `SettingsPage` and `TemplateEditor`.
    `support/Drawing.kt` draws four physical corner radii with `AbsoluteRoundedCornerShape` and a per-corner path,
    `writing_kotlin/component/fields_and_bindings.rs` binds a missing corner to `border-radius`,
    implicit-size centering covers conditional and repeated elements in `writing_kotlin/tree/mod.rs`,
    hidden roots record their assigned size in `SlintComponent`,
    and `FlickableView.kt` records a Flickable's assigned size.
    `example/rounded_corners.slint`,
    `example/centered_text.slint` and `example/scrollbar_visibility.slint`
    with `GeneratedSettingsShapesTest` in `compile-test` check the drawn pixels.
18. **Mend `TemplateEditor`'s preview-row lines and the frame behind its label**.
    Done in `4106e21b79f` and `f494d0ec2ae`.
    A layout child written `width: parent.width` or `height: parent.height` was read back
    as its fixed size from the previous assignment,
    so the first unbounded width of the scrolled body (300 dp in the bench) capped the preview rows.
    `support/Items.kt` now marks `widthFillsParent` and `heightFillsParent` from
    `writing_kotlin/component/fields_and_bindings.rs`,
    and `layoutInfoH`/`layoutInfoV` leave that binding out of fixed bounds;
    `preview-fold` and `preview-content` are 411 dp wide like Slint.
    `support/Drawing.kt` draws a rectangle's border before its children,
    so the canvas-coloured `label-patch` hides the frame behind "Template".
    `example/cross_fill_line.slint` with `GeneratedCrossFillLineTest` and
    `example/label_break_patch.slint` with `GeneratedLabelBreakPatchTest` in `compile-test`
    were red before and green after.
    In the final full draw at `311f7227a15`,
    `TemplateEditor` falls from 85 differing lines to 28,
    and no screen gains a differing line.
19. **Give a layout child the place its layout gave it** (mended).
    Done in `5b3b1a8b045` and `7c83804b8b4`.
    `SettingsPage`'s scroll bar starts at y 64 dp under the header and spans 827 dp,
    and nothing reads 64 wrongly:
    before the mend it stood at y 0 dp.
    Slint 1.19.1 measured that a layout child's `x` and `y` are its place relative to the
    immediate layout,
    including that layout's padding,
    in a nested layout relative to the nested layout,
    for a hidden cell,
    and 0,0 inside a hidden layout.
    Slint has no layout direction;
    on a right-to-left device Compose mirrors the place it gives cells and the read follows it.
    `package/compose-from-slint/cli/support/Items.kt` holds one lazily allocated place state only for
    an element whose `x` or `y` is read,
    and writes it only when the place changed.
    `SlintBoxLayout.kt` and `SlintFlexboxLayout.kt` call each cell's `onPlaced` before measuring any child,
    and the generator passes that callback only for an element whose `x` or `y` is read.
    A binding that reads a layout place is placed through `SlintPlaced` so the write stays in
    Compose's layout phase and composes no page again.
    `example/layout_place_reads.slint`,
    `compose-support/fixtures/slint_layout_place_reads_measurements.json` and
    `GeneratedLayoutPlaceReadsTest` hold the measured places left to right and mirrored right to left;
    `GeneratedSettingsPageTest` checks the scroll bar at y 64 dp and height 827 dp.
    `GeneratedLayoutRowsPerformanceTest` still reports 0 screen compositions and 0 window measures
    when one row is added at ten and at a thousand rows,
    and `GeneratedAccentAndRailPerformanceTest` still reports 0 screen compositions and 0 window measures
    for an accent change and a rail animation frame.
20. **Mend scrolling and first-drawing cost**.
    `GeneratedPlayerPropsPerformanceTest` is red at `d58b22dc84e` with 180 row-fold shift evaluations in ten pixel
steps.
    `support/Items.kt` caches an element's layout info per input,
    `support/Props.kt` gives stored properties a fast path,
    `writing_kotlin/animation/mod.rs` stores written constants with `init`,
    `writing_kotlin/bodies/callbacks.rs` stops observing `absolute-position` for a scroll,
    and `support/Drawing.kt` and `support/LayoutStates.kt` record a window place only for elements whose written code
reads it.
    Six old and six new turns on one rented machine gave median ratios 3.61 times for the Settings swipe,
    1.17 times for Settings opening and 11.19 times for the whole window's first drawing;
    first-draw layout-info runs fell from 8,609,710 horizontal and 3,000,667 vertical to 482 and 736.
    The drawing did not change,
    but `draw-pairs all` was not rerun before the wall clock ended,
    so no new picture pair is recorded.
21. **Draw an element's opacity over its own background,
    border and shadow** (mended).
    Slint dims a rectangle's drop shadow,
    fill,
    border and children as one picture,
    including overlapping children and nested opacities,
    clips overflowing children only under `clip: true`,
    keeps a shadow outside its element,
    and still takes a press at opacity 0.
    `Drawing.kt` put `graphicsLayer { alpha }` after the shadow and fill,
    so an element's own background stayed undimmed halfway through every fade
    and a `graphicsLayer` buffer at alpha under 1 cut off a shadow outside the element.
    `support/Opacity.kt` now wraps the whole drawn element in a draw-phase `saveLayer` with no rectangle bounds,
    drawing directly with no layer at 1 and nothing at 0,
    and every drawn element and container uses it,
    including layouts,
    `Flickable`,
    `ScrollView` and `ListView`.
    `example/opacity.slint` and `GeneratedOpacityTest` in `compile-test` check the drawn pixels,
    the group,
    a nested opacity,
    clipping,
    a `Path`,
    a `Text`,
    a layout,
    a `Flickable`,
    a `ListView`,
    a real press at opacity 0 and 0 screen compositions on an opacity change;
    the test failed before the mend and passes after it.

## The generated messages against the old Android messages, 2027-01-01

Unapproved and non-final.
Written by Pi (model Writer) on 2027-01-01.
The twenty conditions were drawn from `76d5811c479` for the generated overlay and from `3a8bb55a6b7`
with only the capture test added for the hand-written overlay:
light and dark,
100 and 200 percent text,
phone (411 dp),
narrow (320 dp),
wide (851 dp),
right to left,
with one and with two messages (Undo and the folder error,
invented name `Track 03.mp3`).
The old pictures were compared with the new ones pair by pair.

Mended:
the generated two-line error card was 3 dp short (53 against 56 dp),
the Undo card was 16.7 dp wide (327.33 against 310.67 dp) and moved the Undo and dismiss controls 8 and 16 dp right,
the narrow Undo message moved `to` to its second line,
a right-to-left card stood 16 dp from the left instead of the right edge,
the 8 dp inset lifted the one-line card to 51 dp,
and the tight control row pulled the warning glyph 12 dp into the text so the wide error wrapped a word late.
The Android wrapper now passes the old hand-written Material geometry to the shared overlay
(8 dp text inset,
no two-and-a-half-line floor,
no gap between the message controls,
12 dp action side padding),
the warning glyph keeps its own 12 dp gap,
and a fixed-width child of a stretching column starts at the inner start edge in right to left.
After the mends the cards match in place and size within 0.33 dp of pixel rounding
(one-line 48 dp,
two-line 56 dp,
Undo 310.67 dp,
narrow line break after `to`,
wide error line break after `it`,
right-to-left card at x 84 dp),
with the two differences left for the owner below.

Left for the owner,
because they come from the shared file's own look:

- The missing shadow,
  in all twenty conditions.
  The old hand-written card drew a 3 dp elevation shadow around and below it;
  the shared card draws none.
  Picture (old left,
  new right):
  `compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/messages-old-left-new-righ
-shadow.webp`.
- More than two lines of text,
  on a narrow phone and at 200 percent text.
  The old hand-written card cut most messages at two lines with an ellipsis;
  the shared card draws every line.
  On the 320 dp narrow phone the error card is 76 dp high over three lines against the old 56 dp over two cut lines,
  and at 200 percent text on the phone it is 128 dp over four lines against the old 90.67 dp over two cut lines,
  moving the Undo card stacked above it up by the same 20 or 37.33 dp.
  Picture (old left,
  new right):
  `compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/messages-old-left-new-righ
-more-than-two-lines.webp`.
- Colors:
  no difference was measured in the twenty conditions in either scheme;
  the pill and error container,
  content and action pixels matched.

Timing from a message's cause until its card stood,
old and new in eight alternating turns on one rented machine,
eight messages per process:
the first message of a process took a median 271.29 ms new against 47.62 ms old (ratio 5.65,
range 4.95 to 6.69),
and later messages took 80.34 ms against 21.73 ms (ratio 3.54,
range 3.35 to 4.15).
The generated overlay's classes load on the first message (`FeedbackOverlayFirstMessageWiringTest`)
and its Compose tree costs more to build on every message;
no timing change was made in this run.

## The generated song menu against the old Android song menu, 2027-01-01

Unapproved and non-final.
Written by Pi (model Writer) on 2027-01-01.
The sixteen conditions were drawn from `f3e75818b39` for the generated `TrackMenu` and from `cc1d837ec8a`
with only the capture test added for the hand-written popup:
light and dark,
100 and 200 percent text,
phone (411 dp),
narrow (320 dp),
wide (851 dp),
right to left,
with and without a hardware keyboard,
and a 320 dp high window where the rows scroll
(invented name `Track 00.mp3`).
The old pictures were compared with the new ones pair by pair.

Mended:
the card was 3 dp short (342 against 345 dp),
its glyphs and labels stood 3 dp too close to the card edges (first glyph ink 24 against 27 dp),
the dividers ran 3 dp past the old end (ink ending 274.67 against 271.67 dp),
the row labels and the details value drew at regular weight against the old Material medium weight
(758 against 984 dark pixels in the Play label),
a low window card stopped 16 dp short (304 against 320 dp) and painted its withheld rows over its own border,
with a hardware keyboard the widest shortcut row squeezed its label onto two lines,
and at 200 percent text on a narrow screen the details value ran off the card edge while its label broke inside the word `details`.
The Android wrapper now passes the old hand-written geometry to the shared menu
(no window edge margin,
3 dp ring room at the row sides and below the last row,
Material label-large's medium weight),
the divider ends measured from the card's own edge,
the card counts its rows' ring room when it asks for their width,
and an inline value wraps below its label when the two do not fit beside each other.
After the mends the 100 percent conditions match within 1 dp of pixel rounding
(card 280 by 345 dp,
divider ink ending at 271.67 dp,
first glyph ink at 27 dp,
984 dark pixels in the Play label in both drawings),
and the low window card fills its 320 dp window in both drawings,
with the differences left for the owner below.

Left for the owner,
because they come from the shared file's own look:

- Shortcut hints with a hardware keyboard,
  which the old popup never drew,
  and the wider card they ask for (310.33 dp at 100 percent text against 280 dp,
  up to the known 360 dp at 200 percent text).
- The song name stays at the top while the rows scroll;
  the old popup scrolled the whole card,
  heading included.
- The missing shadow,
  in every condition.
  The old hand-written card drew a 3 dp elevation shadow;
  the shared card draws a 1 px outline and no shadow.
- The 120 ms fade in;
  the old popup appeared at once.
- The scrollbar in a low window;
  the old popup's scrolling showed no bar.
- The right-to-left order of the File details row:
  the shared flexbox mirrors the value before its label when reading right to left,
  where the old single text kept label,
  then separator,
  then value.
  Picture (old left,
  new right):
  `compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/song-menu-old-left-new-right-rtl-value-order.webp`.
- The wraps at 200 percent text that follow the wider card:
  on the phone the details value now stands on its own second line
  where the old card broke after `not`,
  with no word cut in either drawing.
  Picture (old left,
  new right):
  `compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/song-menu-old-left-new-right-at-200-percent.webp`.
- The heading ink at 200 percent text is 137 dp wide against the old 146.33 dp;
  its optical size follows the generated text scale,
  whose cases sit in the known red of `RobotoFlexTextWiringTest`.
- Colors:
  no difference was measured in the sixteen conditions in either scheme;
  the canvas,
  outline-variant and error pixels matched.



## The generated folder list against the old Android folder list, 2027-01-01

Unapproved and non-final.
Written by Pi (model Writer) on 2027-01-01.
Forty-six conditions were drawn from `278caab17bc` with only the capture test added for the hand-written picker,
and from this branch's base for the generated picker (the old pictures were first drawn before the mends,
then drawn again after them in the same window):
light and dark,
100 and 200 percent text,
phone (411 dp),
narrow (320 dp),
wide (851 dp),
right to left,
with a long folder name,
with a current folder,
with letters of several scripts in the strip,
and scrolled to the middle and the end.
The old pictures were compared with the new ones pair by pair,
and their drawn bounds were compared in dp.

Mended:
the heading letter was 2 dp short (26 against 28 dp at 100 percent text,
and its row lost 2 dp at every later letter,
12 dp by the sixth),
the folder names were 5 dp short (19 against 24 dp),
the names at 200 percent text packed and wrapped by a measurement at one hundred percent,
so a name the old picker kept on one line stood alone on the next,
the names in light stood 1 dp left of the boundary the old picker gave its own layout space,
and in right to left the rail stayed at the left edge while the old picker put it at the right.
The shared heading and name texts now carry the Material line-height factors the Android host already writes,
the rows are measured at the window's text scale as the hand-written list measured them,
and two Android-only properties with the desktop's defaults carry the boundary inset and the rail's end edge.
After the mends the names,
headings and rail letters match the old drawing in place and size within rounding
at 100 percent text in every condition,
and at 200 percent text their places,
lines and grouping match within 2 dp.

Left for the owner,
because they come from the shared file's own look:

- The rail hairline between writing systems,
  in every script condition.
  The old rail drew it across the whole 48 dp cell and gave it its own 1 dp of height,
  so each later section stood 1 dp lower;
  the shared rail draws it over the disc's 32 dp on the cell's top edge and keeps every cell at 48 dp.
  Picture (old left,
  new right):
  `compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/folder-list-old-left-new-right-scripts.webp`.
- The folder names at 200 percent text,
  in every condition at that scale.
  Their glyphs run about 6 percent narrower than the old drawing's (a name's text 116.33 against 123.67 dp),
  because the shared text takes its optical size from the scaled logical size the Android curve gives it,
  where the hand-written text took its optical size in sp.
  Picture (old left,
  new right):
  `compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/folder-list-old-left-new-right-200-percent.webp`.
- The cut of a name that needs more than two lines:
  the old picker filled the second line with part of the next word before its ellipsis,
  the shared card cuts at a word end.
- Colors:
  no difference was measured in either scheme in any condition.

The chosen rail letter's graded bold,
the picker's colours from the holding screen's Material scheme,
and the drawn name label's 48 dp spoken target are carried by the sister branch
`fix/music-player-android-app-the-last-folder-list-tests-pass-on-the-generated-list`
(`cfea4bfec2f`,
`05275faed33`),
which this run leaves to its own agent.

- No screen was checked with TalkBack,
  a keyboard,
  right-to-left text,
  or a real device;
  adb was not used on a phone or tablet.
- `FeedbackOverlay` still never idles in Compose and throws `StackOverflowError`
  instead of drawing;
  after the bench mend it no longer blocks the screens after it.
- `AppWindow` was drawn only in its default folded route at 411 by 891 dp.
  Its Slint side needed a guest-only `testable` feature addition before the bench
  committed that feature to `examples-player/app_window/case.json`.
- The full `all` run at the base commit failed in Compose's test with `InterruptedException`
  after 17m25s because `FeedbackOverlay` never rested;
  no report.json was written,
  so per-screen before counts were not obtained.
  After the mend the full run had 4 passing
  variants and 72 failing;
  `HeaderActions` passed all four variants and the other screens
  still fail on the differences listed above.
- The original audit changed no generator,
  support or example code;
  later mends name their commits and checks under their items.

## The generated template page against the old Android template page, 2027-01-01

Unapproved and non-final.
Written by Pi (model Writer) on 2027-01-01.
Sixteen conditions were drawn:
light and dark,
100 and 200 percent text,
phone (411 dp),
narrow (320 dp),
wide (851 dp),
right to left,
with a mistake in the template,
with help shown,
and with a template of three lines.
The old pictures come from `bf148c7e397` with only the capture test added,
the last commit whose hand-written page compiles.
The new pictures come from this branch's base.
Every pair was compared in dp:
preview and field rows keep their heights at 100 percent text,
field rows keep 65 dp at 100 percent and 100 dp at 200 percent,
colors match in both schemes,
and the text starts at 16 dp in both drawings.

Mended:
a three-line template lost its third line under the field's bottom border,
and at 200 percent text the second line was cut,
because the drawn field used the inherited 24 sp line height while the layout measured the font's natural line height.
The generator now carries Slint's `line-height-factor` on a `TextInput`,
the measurement and the drawing use that one style,
and the factored line height snaps to a quarter unit so a line that multiplies back to 24 sp does not round to 25.
The shared page sets the field to `Theme.body-large-line-factor`
and the notes,
mistake lines and help sentence to `Theme.body-small-line-factor`,
so help lines stand 16 dp apart like the old page instead of 14 dp.
In right to left the floating label stood at the left edge of the field;
the shared page now takes a `right-to-left` input and the patch stands at the reading start edge.
The scrollbar always drew its 12 dp pointer bar on Android;
the host now writes the last-input flag from the window's input kind,
so under touch it is the 4 dp fading bar the shared file draws.

Left for the owner,
because they come from the shared file's own look:
the 64 px header with no divider and its title 26 dp further right,
Reset to default in the header instead of after the field rows,
the preview heading's new words while the typed text does not apply,
the reserved blank line for the kept note and the 64 px room under the field,
the field rows' insert call standing between the two left lines at 200 percent text instead of on the headline,
and preview rows about 7 dp taller each at 200 percent text.
The field box also keeps the shared 8 px padding where the old Material field kept 16 dp,
so a wrapped field stands about 15 dp shorter than the old one at both text scales even though every line now fits.

## The generated headers against the old Android headers, 2027-01-01

Unapproved and non-final.
Written by Pi (model Writer) on 2027-01-01.
The sixty-four conditions were drawn from 2c5ee4e618d for the old hand-written headers
and from 7ee4ddcf8f5 for the generated ones,
at light and dark,
100 and 200 percent text,
phone (411 dp),
narrow (320 dp) and wide (851 dp),
right to left,
with the folder list open and closed,
with a long folder name and without a library.

Measured and mended:
the visible Open pill was 40 dp high and its glyph-only circle 40 dp with an 18 dp glyph,
against the old Material button's 48 dp visible height and circle,
24 dp glyph-only glyph and 54 dp height at 200 percent text,
so Android passes 48 dp disc,
24 dp glyph-only size and 8 dp label padding to the shared pill;
the unfolded right pane title had 8 dp more room before the actions,
against the old 8 dp gap,
so Android passes an 8 dp title-to-actions gap;
the shared headers take Android's 56 dp top bar with no extra vertical room,
its 24 dp and 28 dp Material title lines,
all as properties whose desktop defaults leave the desktop unchanged.
After the mends the pill matches the old drawing at 48 dp and 54 dp,
the glyph-only pair at 48 and 24 dp,
the unfolded right title's cut point at 275 dp cell width and its ink at x 688 dp.

Left for the owner,
because they come from the shared file's own look:
the labelled pill reads Open folder instead of Open,
40 dp wider (130 against 90 dp),
moving Search and the trigger's room 40 dp on the cover,
and hiding the label earlier at 200 percent text without a library;
Tab reaches Open folder before Search where the old order was Search then Open;
the cover folder title is cut at its end with an ellipsis where the old drawing cut the middle,
so both ends stayed readable;
at 200 percent text headings draw narrower,
140 against 149 dp on the unfolded title,
because their optical size follows the drawn size (D218);
and header ink sits 1 dp lower than the old drawing in the 100 percent conditions,
a text-line placement difference inside the generator's shared text.
Pictures (old left,
new right):
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/headers-old-left-new-right-open-folder-wording.webp`
and
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/headers-old-left-new-right-unfolded-200-percent-text.webp`.
The whole Android suite at e4182379f02 ran 2913 tests and 154 failed;
the failures include the known red cases and the pre-existing panetitle test failure,
verified identical at the base 7ee4ddcf8f5.

## The generated round button against the old round button, 2027-01-01

Unapproved and non-final.
Written by Pi (model Writer) on 2027-01-01.
The conditions were drawn from `b08dc106515` for the hand-written button
and from this branch for the generated button,
with only the capture test added to each:
light and dark,
100 and 200 percent text,
phone (411 dp),
narrow (320 dp),
wide (851 dp),
right to left,
resting,
pressed,
focused,
playing and paused,
halfway through the opening,
and opened,
with invented names `Harbour` and `Night Tide`.
The old pictures were compared with the new ones pair by pair.
At 100 percent text the disc stands at the same place and size in every condition
(56 dp,
16 dp from the end edge and the foot,
mirrored in right to left,
in the left pane when two panes show),
the fill and ink colours match in both schemes,
the paused mark is pixel for pixel the same,
and the letters stand within 1 dp of the old places.
Mended:
a keyboard focus on the generated button drew no ring,
where the hand-written button drew its square indication;
the host now gives the shared focus rings the window's input mode,
as the folder picker and Search hosts already did,
and the ring hugs the disc round where the old indication was square
(`DeckButtonWiringTest.aKeyboardFocusShowsTheRoundRingAroundTheButton`,
red in `2a7c705a213`,
green after `5afc09c2171`).
Left for the owner,
because they come from the shared file's own look:
- At 200 percent text the disc grows to 92 dp against the old fixed 56 dp,
  and its letters grow with it (ink 35 dp high against 21 dp),
  because the shared button sizes itself by its letter box;
  an existing test asks for the growth.
  Picture (old left,
  new right):
  `compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/round-button-old-left-new-right-disc-at-200-percent.webp`.
- Halfway through the opening the shared card already stands clamped inside the window at its open place,
  where the old deck travelled rigidly and was cut by its growing circle
  (the visible deck starts at y 162 dp against the card top at y 135 dp in the same frame),
  because the shared file keeps the card inside the window.
  Picture (old left,
  new right):
  `compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/round-button-old-left-new-right-halfway-through-opening.webp`.
- A press tints the disc by the shared state layer
  (the centre fill is darker by 25 in each channel),
  where the old button drew no pressed tint in the capture,
  and the resting shadow is softer and 2 dp wider;
  both are the shared file's state layer and shadow.
The opened card's top edge is the shared 1 dp outlineVariant line in both schemes,
and its height follows the deck inside it,
which the player panel comparison covers;
at phone width the generated deck content stands 24 dp shorter (295 dp against 319 dp),
at narrow width 55 dp taller (374 dp against 319 dp),
and at 200 percent text its mode control stacks in one column
where the old deck kept two rows and cut `Shuffle Harbour` to `Shuffle H...r`.

## Disagreement with the brief

- The brief said the generator still refuses `AppWindow` because of Slint's logo.
  After merging `e4f3904ed57`,
  the generator wrote `AppWindow` without refusal
  and Compose drew it;
  the remaining blockers were the example's missing `testable` feature
  and the bench's 10 second draw limit.
- The brief asked for each portion to be four or five screens.
  `FeedbackOverlay` poisoned every case after it in one Gradle run,
  so it was measured in the first attempt of portion A and left out of the four-screen rerun.
  `AppWindow` ran as its own last portion.
- The brief asked for the same screens at 200 percent and dark.
  The original run did not wire those variants;
  the bench branch then wired them in the wrappers and checked them
  (`package/compose-from-slint/cli.conformance/README.md`,
  mends item 13).

## One sentence a listener would understand

On Compose the whole window draws its folded layout and settled deck,
TrackMenu's card now appears while it grows and wraps,
SearchPage now puts its header and result rows where Slint draws them while its named tree and screen reader still
differ,
SettingsPage keeps its Templates heading and two template rows at Slint's places,
its scroll bar now starts under the header at Slint's place,
while the screen reader now gets the roles,
names and states that the hand-written app gives it,
and CoverTopRow,
HeaderActions,
FolderPickerPane,
MemoryPage,
UnfoldedFoldersHeader and UnfoldedTrackHeader look the same.
