# The player's nineteen screens drawn by Compose and Slint, 2027-01-01

Unapproved and non-final.
Written by Pi (model Writer) on 2027-01-01.
Updated by Claude on 2027-01-01 with the hidden-layout and assigned-width mends,
and by Pi on 2027-01-01 with the layout-place mend;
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

## What a person meets, worst first

### `AppWindow`: the folded layout draws alone now, and the deck is still gone at the captured frame

Observed at 100 percent light,
left to right,
before and after the mend of 2027-01-01
(the new picture pair beside the old one).
Before the mend Compose drew both layouts at once:
the folded header and both unfolded pane headers overlapped in the top 56 dp,
the folded list and the unfolded folder and track panes all appeared,
and the bottom 287 dp where Slint puts the deck was blank.
Compose had 148 named elements against Slint's 159,
and 142 comparison lines failed.
After the mend Compose draws only the folded layout:
the unfolded headers,
rail column and track list are gone from its tree,
and the comparison lines fell from 142 to 109.
The top 56 dp,
the folded list rows and their wording match Slint.
The deck is still hidden at the captured frame because its `deck-in-place`
follows the 333 ms travel animation,
which is still at 0,
so the bottom 287 dp is blank and the deck button's round face stands instead,
and the folded list stop is still 510 dp high where Slint's is 548 dp.
Everything else that still differs sits beneath that:
the shared text line-height rounding,
the screen-reader roles,
descriptions and states,
and the missing test tags of Paths,
Flickables and lists.
Source:
the hidden layout check now in
`package/compose-from-slint/cli/support/LayoutStates.kt`
(`a1832b3e707`),
which returns before drawing a hidden `VerticalLayout`,
`HorizontalLayout` or `FlexboxLayout`;
the remaining deck capture gap and the shared support faults below.
Slint took 15810 ms to draw this window,
more than the bench's 10000 ms limit,
so the screen is also marked as taking too long.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/app-window-slint-left-compose-right-after-hidden-layouts-hide.webp`
(before:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/app-window-slint-left-compose-right.webp`).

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
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/settings-page-slint-left-compose-right-after-layout-places.webp`
(before:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/settings-page-slint-left-compose-right.webp`).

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
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/first-run-pane-slint-left-compose-right.webp`.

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
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/feedback-overlay-slint-left-compose-right.webp`.

### `TrackMenu`: the card is 111 dp taller and its rows wrap; the captured frame is transparent

Observed at 100 percent light,
left to right.
The Compose picture is one solid colour:
the menu fades in from opacity 0 over 120 ms and this capture is its first frame,
so the pair shows Slint's settled card on the left and an empty frame on the right.
The Compose element bounds still show the layout:
the card is 280 by 452 dp where Slint's is 298 by 341 dp,
18 dp narrower and 111 dp taller.
The six rows grow from 48 dp to 64 or 80 dp:
"Start shuffle from here" and "Show in file manager" take two 32 dp lines.
The inline value and shortcuts (`row-value`,
`row-shortcut`) are absent from
Compose's named tree,
and every row keeps its shortcut as its state description instead of its name;
the card is a named traversal group.
Each label is a readable text node in Compose where Slint draws it inside its row button,
so a screen reader meets the words twice.
Verdict:
**worse** in Compose for card size,
wrapping and doubled reading.
Source:
support `StyledText.kt`,
whose text always word-wraps,
plus the conditional-root test id;
the transparent frame comes from the animation not advancing before capture.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/track-menu-slint-left-compose-right.webp`.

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
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/file-details-dialog-slint-left-compose-right-after-assigned-width.webp`
(before:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/file-details-dialog-slint-left-compose-right.webp`).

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
because `support/SlintTextInfo.kt` now measures an empty `Text` as one space's width and ceils the natural line height,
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
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/licenses-page-slint-left-compose-right.webp`.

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
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/deck-as-a-button-slint-left-compose-right.webp`.

### `TransportDeck`: the same picture except the check mark is at its first frame

Observed at 100 percent light,
left to right.
Compose matches Slint's deck except the selected "In order" segment
shows no check mark and its label stands 13 dp left,
at x 268 dp instead of 281 dp.
The check mark's opacity and the label's offset follow the 150 ms check animation,
still at its first frame in this capture;
the mark is also missing from Compose's named tree because Paths carry no test id.
The elapsed time reads 1:00 in both pictures,
but `seek-stop` says "0:00 of 3:35" in Slint and "1:00 of 3:35" in Compose;
that is **better** in Compose.
`seek-stop` has no Compose slider role (Compose has none),
keeps its range and progress action,
and offers no click;
`mode-control` has no Compose radiogroup role and is a selectable group;
each segment reports selected or not selected instead of checked and keeps its click;
the folder and title touches keep their descriptions as state descriptions,
and `glyph` is missing from the named tree (Path tag).
Mode labels are 1 dp lower and 1 dp shorter (line-height rounding).
Verdict:
**same** to the eye once the animation settles,
**worse** to a screen reader for the missing roles.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/transport-deck-slint-left-compose-right.webp`.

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
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/permissions-page-slint-left-compose-right.webp`.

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
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/text-size-page-slint-left-compose-right.webp`.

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
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/folder-picker-pane-slint-left-compose-right.webp`.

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
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/memory-page-slint-left-compose-right.webp`.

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
the first reading blamed `SlintBoxSolver.kt` `boxInfoV` and `boxInfoH` for summing and taking the minimum of their children's stretch;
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
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/search-page-slint-left-compose-right.webp`.

### `TemplateEditor`: almost the same picture with 1 to 2 dp vertical drift

Observed at 100 percent light,
left to right.
Preview,
template field and fields list look the same by eye.
Compose's body is 827 dp high instead of 844 dp.
The note line is 1 dp shorter and 2 dp lower;
the template field and every field row below it are 1 dp lower;
text boxes are narrower while their left edges match.
Verdict:
**same** to the eye apart from the 1 to 2 dp drift;
the screen reader gets the editable field with its name and value.
Source:
text line-height rounding of the two systems,
text not stretching across its cell,
and support semantics.
`field-input` is an editable text field with no Compose text-input role (Compose has none)
and offers no click;
`flick` is missing (Flickable tag);
the scrollbar `thumb` and `zone-touch` are named now,
with `thumb` 1 dp shorter (809 dp against 810 dp);
`kept-note-text` is collapsed to 0 by 0 dp;
`help-block` appears in Compose where Slint has none.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/template-editor-slint-left-compose-right.webp`.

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
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/cover-top-row-slint-left-compose-right.webp`.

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
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/unfolded-folders-header-slint-left-compose-right.webp`.

### `UnfoldedTrackHeader`: the same picture

Observed at 100 percent light,
left to right.
The two pictures match to the eye.
The only difference is the title text box width (141 dp against 283 dp),
drawn at the same left edge.
Verdict:
**same**.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/unfolded-track-header-slint-left-compose-right.webp`.

### `HeaderActions`: the same by eye and by measurement

Observed at 100 percent light,
left to right.
The bench passed the screen with no failure;
the search and settings glyphs stand at the same places and sizes in both pictures.
Verdict:
**same**.

## What the 200 percent and dark runs showed

The five screens a person meets most,
`SettingsPage`,
`FolderPickerPane`,
`SearchPage`,
`TransportDeck` and `TrackMenu`,
were drawn at `text-200-light-ltr` and `text-100-dark-ltr`.
All ten variants drew on both sides,
but the measurements do not show what their names say:

- Text sizes in the 200 percent pictures are the same as at 100 percent on both sides.
  Every player example declares `bench-text-scale` but never writes the
  `Sp.to` table from it;
  the Compose wrappers also force `LocalDensity(density, 1f)` and never set
  `Sp.to`,
  whose generated default is the identity table.
  So 200 percent text could not be measured.
- In the dark variants Compose draws its dark palette,
  while Slint stays light.
  Each example sets `Theme.scheme-override` in `init` from `root.bench-dark`,
  and the viewer's `--load-data` sets `bench-dark` after `init`,
  so the Slint
  side keeps the light override.
  No dark pair was valid.

Task:
wire the variants in the example wrappers under
`package/compose-from-slint/cli.conformance/examples-player/`,
setting `Sp.to` from `bench-text-scale` on both sides
and applying `bench-dark` to `Theme.scheme-override` in a `changed` handler
or before `init`.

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
  the same eighteen screens were drawn at `735b025674a` before `f38622592ff` and after it with the shared branch merged;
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
  The red unit check `aFocusedChildTallerThanTheViewportKeepsTheTopVisible` measured `content-y` -300 dp before the fix and 0 after;
  the red drawn check `GeneratedSettingsPageTest` measured heading height 0 dp before the fix and 44 after.
- `draw-pairs` over the eighteen drawable screens at base `860cee0b505` and after our mends at `dea88f0111d`:
  `SettingsPage` fell from 122 to 117 differing lines,
  `TemplateEditor` from 92 to 90,
  `AppWindow` from 143 to 142,
  and every other screen stayed equal except `TrackMenu`,
  which rose from 35 to 59 because the merged shared branch changed `menu.slint` and not this mend;
  `FeedbackOverlay` still never rests,
  so no pair was drawn for it.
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
6. **Stop `StyledText` wrapping menu rows and fix the menu card width**.
   `TrackMenu` is 18 dp narrower and 111 dp taller with rows 64 to 80 dp high;
   place support `StyledText.kt` and the conditional root ids.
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
    `LicensesPage` loses its blank notice line and shifts the next line 17 dp;
    place `support/SlintTextInfo.kt` `textInfoV` and
    `RowClearOfLyingFold` min-height handling.
    Mended:
    an empty `Text` and `TextInput` keep one space's width and one ceiled natural line height with and without wrap,
    an empty `StyledText` stays 0 by 0,
    and `LicensesPage`'s blank line-box is 15 dp high at y 250 dp with the next line at y 265 dp;
    the fixture and `GeneratedEmptyTextTest` hold the Slint 1.19.1 boxes.
    The `ListView` row root's written `min-height` is still not applied when its content is shorter than the minimum.
12. **Capture Compose animations settled**.
    `TrackMenu` is transparent,
    `TransportDeck`'s check mark is missing and
    `AppWindow`'s deck is hidden at the first frame;
    place the bench's Compose test wait or support `SlintMotionHost`.
13. **Wire the bench variants in the example wrappers**.
    `bench-text-scale` and `bench-dark` change no drawing today;
    place the wrappers under
    `package/compose-from-slint/cli.conformance/examples-player/`,
    setting `Sp.to` and applying `Theme.scheme-override` after data load.
14. **Add the `testable` feature for `AppWindow` and allow its draw time**.
    The Slint viewer rejects `song_row.slint:81` without it,
    and the full window took 15810 ms against the 10000 ms cap;
    place `examples-player/app_window/case.json` and the bench draw limit.
15. **Decide what `AboutSlint` draws for Android**.
    The band keeps 112 dp of blank space;
    place `writing_kotlin/tree/views.rs:132-133` and
    `writing_kotlin/element/collecting_scope_names.rs:433-434`.
16. **Give the `DeckAsAButton` example real deck content or settle zero-height clipping**.
    Slint clips the face away while Compose draws it;
    place `examples-player/deck_as_a_button/` and support `Drawing.kt`.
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
18. **Give a layout child the place its layout gave it** (mended).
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

## What was not done

- No screen was checked with TalkBack,
  a keyboard,
  right-to-left text,
  or a real device;
  adb was not used on a phone or tablet.
- The 200 percent and dark measurements are not valid because the example wrappers
  do not apply them;
  only the checks above were made.
- `AppWindow` was drawn only in its default folded route at 411 by 891 dp;
  its Slint side needed a guest-only `testable` feature addition and exceeded
  the bench's time limit even though its picture was written.
- The original audit changed no generator,
  support or example code;
  later mends name their commits and checks under their items.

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
  The wrappers do not wire those variants,
  so the record states that gap
  instead of treating the unchanged pictures as measurements.

## One sentence a listener would understand

On Compose the whole window draws its folded and unfolded parts on top of each other
and loses its deck,
SearchPage now puts its header and result rows where Slint draws them while its named tree and screen reader still differ,
SettingsPage keeps its Templates heading and two template rows at Slint's places,
its scroll bar now starts under the header at Slint's place,
FirstRunPane loses its headline and TrackMenu's card grows and wraps,
while the screen reader now gets the roles,
names and states that the hand-written app gives it,
and CoverTopRow,
HeaderActions,
FolderPickerPane,
MemoryPage,
UnfoldedFoldersHeader and UnfoldedTrackHeader look the same.
