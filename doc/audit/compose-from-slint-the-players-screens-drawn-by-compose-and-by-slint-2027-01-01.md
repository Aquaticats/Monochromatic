# The player's screens drawn by Compose and Slint, 2027-01-01

Unapproved and non-final.
Written by Pi (model Writer) on 2027-01-01.
Decided by none;
this is an audit record,
not a change to the player's screens.
The owner has not checked it.

## What was drawn and how

The conformance bench `package/compose-from-slint/cli.conformance`
draws each screen from `examples-player/` in Slint's fork viewer 1.20
and in Compose from the generated Kotlin,
at 411 by 891 logical pixels (dp at density 1),
100 percent text,
light,
left to right.
The committed checks ran on rented Beam machines from this branch,
in portions of four or five screens,
each portion one `mvm run-commit` with its output pulled back.

Portions that finished are recorded below as they landed.
Each measurement was taken from `report.json` of the portion
and from the two pictures,
looked at enlarged and cropped where a difference was small.

## What a person meets, worst first

### `LicensesPage`: the Slint mark is gone and a blank notice line collapses

Observed at 100 percent light,
left to right.
Slint draws the 411 by 112 dp attribution band from y 64 to 176 dp
with the "#MadeWithSlint" badge at (12, 76) dp,
387 by 56 dp,
and "Version 1.20.0 / https://slint.dev/" at (12, 140) dp,
387 by 24 dp.
Compose draws a blank band of the same 112 dp height,
because `AboutSlint` is the empty placeholder
(`tree/views.rs:132-133`,
`collecting_scope_names.rs:433-434`).
D213 says Android's page goes on without the mark;
the blank gap is what is left in this drawing.
The notice list loses its blank paragraph line:
in Slint every line box is 15 dp high and the blank line at y 250 dp holds its place;
in Compose the blank `notice-line` and its `line-box` have height 0,
so the line after it moves up 17 dp to y 248 dp instead of 265 dp,
and each remaining line is 14 dp high instead of 15 dp.
The title is 83 dp wide in Compose where Slint stretches it to 297 dp;
that is not visible at the left alignment but changes wrapping room.
Verdict:
**worse** in Compose for the missing blank gap and the empty band;
the text line-height rounding is 1 dp per line.
Source:
generator for the empty band,
empty-text measurement in `support/SlintTextInfo.kt` (`textInfoV` returns 0 for empty text),
and line-height rounding of the two systems.
Screen reader:
`text-focus` loses role groupbox and gains a click action;
`notice-list` and `flickable` are missing from the named tree
because `support/Accessibility.kt` `slintSemantics` returns without `slintTestTag`;
the repeated `fold-line` id is written as the test id `root` by
`writing_kotlin/component/fields_and_bindings.rs:396-415`.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/licenses-page-slint-left-compose-right.webp`.

### `FolderPickerPane`: the same picture; the list and item roles and the current-folder description are lost

Observed at 100 percent light,
left to right.
The two pictures look the same.
Verdict:
**same** to the eye,
**worse** to a screen reader.
Compose's list stop `list-stop` has role none where Slint gives role list,
and each `name-touch` has role none where Slint gives role listitem.
The selected folder's description "Current folder" is folded into the name
"Lantern Harbour Current folder" with no separate description,
and each name gains a click action Slint does not list.
The rail's `cell-touch` radio buttons also gain a click action and report
checked false where Slint reports none for the unselected cells.
Source:
support `Accessibility.kt` (`slintRole` has no list or listitem mapping,
and description joins the content description) plus the bench's action table.
The missing named elements `rail` and `names-flick` are Flickables
that do not apply `slintTestTag`;
`rail-row`,
`name-row` and `selection-bar` are repeated or conditional
roots whose written id the generator replaces with `root`.
The `heading-label` and `name-label` boxes are 332 to 341 dp narrower in Compose
because the text does not stretch across its cell;
the words are drawn at the same left edge.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/folder-picker-pane-slint-left-compose-right.webp`.

### `MemoryPage`: the same picture; the spinbox role is lost

Observed at 100 percent light,
left to right.
The two pictures look the same.
Verdict:
**same** to the eye,
**worse** to a screen reader.
`number-stop` has role none in Compose where Slint gives role spinbox,
and a click action that Slint does not list;
`reset-stop` loses its description "Reset to Automatic"
(its name still carries the words).
Source:
support `Accessibility.kt` (`slintRole` has no spinbox mapping and
description is folded into the content description).
The missing elements are `body-flick` (Flickable without `slintTestTag`)
and the conditional `value-text` (ignored root id);
title,
label and reset text boxes are narrower in Compose but drawn at the same left edge.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/memory-page-slint-left-compose-right.webp`.

### `PermissionsPage`: the row is 2 dp shorter and the description is merged

Observed at 100 percent light,
left to right.
The Compose notification row is 75 dp high from y 64 dp where Slint's is 77 dp,
and its status line is at y 111 dp instead of 112 dp.
The pictures otherwise match.
Verdict:
**same** to the eye apart from the 2 dp row height,
**worse** to a screen reader for the merged description.
Source:
text line-height rounding of the two systems
(16 dp lines in Compose against 17 dp in Slint),
and support `Accessibility.kt` merging the description:
Slint gives name "Notifications" and description
"For measuring and problems.
Optional.
Allowed"
while Compose gives one name with both.
`body-flick` and the conditional `fold-notifications-row` are missing from the named tree
(Flickable without `slintTestTag`,
and generated `root` id).
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/permissions-page-slint-left-compose-right.webp`.

### `SettingsPage`: the Templates heading and first template row are missing and the page shifts up 108 dp

Observed at 100 percent light,
left to right.
The Compose page draws no "Templates" heading and no first template row ("Track rows").
The Templates group is 82 dp high instead of 146 dp:
its first row is 8 dp high where Slint's is 72 dp,
its second row ("Playing track") is 72 dp high but stands at y 74 dp instead of 182 dp.
Everything below the group therefore moves up 108 dp:
Playback starts at 146 dp instead of 254 dp,
Appearance at 378 dp instead of 486 dp,
Memory at 568 dp instead of 676 dp,
About at 684 dp instead of 792 dp,
and the body is 827 dp high instead of 936 dp.
The first row's icon,
texts and touch target are 0 by 0 dp.
Verdict:
**worse** in Compose;
most of the Settings page is in the wrong place and one row is absent.
Source:
the generated `SettingsPage.kt` and the layout measurement of
`templatesHeading` and the first `Scope_SettingsPage_templateFoldState`;
their own layout info comes out 0 and 8 dp where the Slint states give 44 and 72 dp.
Screen reader:
`list-focus` loses role list and gains a click action;
`touch` on the volume slider loses role slider and gains a click action;
every switch row folds its explanation into the name and reports checked false
where Slint reports none;
all row descriptions are merged into their names;
`body-flick` is missing (Flickable tag),
`volume-path` is missing (Path tag),
and headings are named by label in Slint but untagged in Compose.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/settings-page-slint-left-compose-right.webp`.

### `SearchPage`: the header takes half the page and the results sit at the foot

Observed at 100 percent light,
left to right.
The Compose `header-fold` and `header-row` are 481 dp high instead of 72 dp,
so Back,
the query field and Clear stand at y 217 dp instead of 12 dp,
the divider is at y 481 dp instead of 72 dp,
and `body-area` is 409 dp high from y 482 dp instead of 818 dp from y 73 dp.
The three result rows are at y 687,
759 and 831 dp instead of 73,
145 and 217 dp.
The third row is 60 dp high instead of 72 dp.
Verdict:
**much worse** in Compose;
the header and results are in the wrong places and most of the page is empty space.
Source:
support layout info.
`page-content` is a VerticalLayout with `body-area` stretched 1 and `header-fold` not written with stretch,
but `SlintBoxSolver.kt` `boxInfoV` gives a layout the sum of its children's default stretch,
so `header-fold` receives half of the 817 dp of extra room.
`results`,
`flickable`,
`fold-row` and `row-glyph` are missing from the named tree
(ListView and Flickable do not apply `slintTestTag`,
repeated root ids become `root`,
and Paths carry no tag).
Screen reader:
`row-touch` loses role listitem and gains click and selected false;
the current row folds "Current track,
playing" into its name;
the field loses role textinput;
all row descriptions are merged.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/search-page-slint-left-compose-right.webp`.

### `TemplateEditor`: almost the same picture with 1 to 2 dp vertical drift

Observed at 100 percent light,
left to right.
The preview,
template field and fields list look the same by eye.
Compose's body is 827 dp high instead of 844 dp.
The note line is 1 dp shorter and 2 dp lower;
the template field and every field row below it are 1 dp lower,
and the text boxes are narrower while their left edges match.
Verdict:
**same** to the eye apart from the 1 to 2 dp drift,
**worse** to a screen reader.
Source:
text line-height rounding of the two systems,
the text not stretching across its cell,
and support semantics.
`field-input` loses role textinput and gains a click action;
`flick` and the scrollbar `thumb` and `zone-touch` are missing from the named tree;
`kept-note-text` is collapsed to 0 by 0 dp;
`help-block` appears in Compose where Slint has none.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/template-editor-slint-left-compose-right.webp`.

### `TextSizePage`: the same picture; the spinbox roles and the reset state differ

Observed at 100 percent light,
left to right.
The two pictures look the same.
Verdict:
**same** to the eye,
**worse** to a screen reader.
Each of the four `number-stop` steppers has role none in Compose where Slint gives role spinbox,
and gains a click action;
the reset control's name absorbs its description
("Reset text sizes All four are at their default sizes" against the name and description separate),
and Compose reports the reset disabled while Slint reports it enabled.
Source:
support `Accessibility.kt` role and description mapping and the enabled state mapping.
`body-flick` is missing (Flickable tag) and each conditional `value-text` is missing (generated `root` id);
the label lines are narrower in Compose but drawn at the same left edge.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/text-size-page-slint-left-compose-right.webp`.

### `HeaderActions`: the same by eye and by measurement

Observed at 100 percent light,
left to right.
The bench passed the screen with no failure;
the two search and settings glyphs sit at the same places and sizes in both pictures.
Verdict:
**same**.

### `TrackMenu`: the card is 111 dp taller and its rows wrap; the captured frame is still transparent

Observed at 100 percent light,
left to right.
The Compose picture is one solid colour:
the menu fades in from opacity 0 over 120 ms and this capture is its first frame,
so the pair shows Slint's settled card on the left and an empty frame on the right.
The Compose elements' bounds still show the layout:
the card is 280 by 452 dp where Slint's is 298 by 341 dp,
18 dp narrower and 111 dp taller.
The six rows grow from 48 dp to 64 or 80 dp:
"Start shuffle from here" and "Show in file manager" take two 32 dp lines.
The inline value and the shortcuts (`row-value`,
`row-shortcut`) are absent from
Compose's named tree,
and every row folds its shortcut into the name as a description.
Each label also becomes a readable text node in Compose where Slint draws it inside
its row button,
so a screen reader meets the words twice.
Verdict:
**worse** in Compose for the card size,
wrapping and doubled reading.
Source:
support `StyledText.kt`,
whose text always word-wraps,
plus the conditional-root test id and `Accessibility.kt` description mapping;
the transparent captured frame comes from the animation not advancing before capture.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/track-menu-slint-left-compose-right.webp`.

### `TransportDeck`: the same picture except the check mark is at its first frame

Observed at 100 percent light,
left to right.
The Compose picture matches Slint's deck except the selected "In order" segment
shows no check mark and its label stands 13 dp left,
at x 268 dp instead of 281 dp.
The check mark's opacity and the label's offset follow the 150 ms check animation,
which is still at its first frame in the capture;
the mark is missing from Compose's named tree as well because Paths carry no test id.
The elapsed time reads 1:00 in both pictures,
but the screen reader gets "0:00 of 3:35" from Slint and "1:00 of 3:35" from Compose
for `seek-stop`;
that is **better** in Compose.
`seek-stop` loses role slider and gains a click action,
`mode-control` loses role radiogroup,
each segment reports checked false where Slint reports none and gains a click action,
the folder and title touches fold their descriptions into their names,
and `glyph` is missing from the named tree (Path tag).
The mode labels are 1 dp lower and 1 dp shorter (line-height rounding).
Verdict:
**same** to the eye once the animation settles,
**worse** to a screen reader for the missing roles.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/transport-deck-slint-left-compose-right.webp`.

### `UnfoldedFoldersHeader`: the same picture; the open glyph loses its name

Observed at 100 percent light,
left to right.
The two pictures match to the eye.
The bench rejects the screen for the `open-glyph` Path at (287, 19) dp,
18 by 18 dp,
which is drawn in Compose but absent from its named tree because Paths carry no test id,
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

### `AppWindow` and the 200 percent and dark runs

Still to be run in this session.

### `FirstRunPane`: the headline is not drawn at all

Observed at 100 percent light,
left to right.
The Compose drawing has a blank 50 dp high box where Slint draws
"No audio found in the device music library" over two lines in 52 dp.
The content below therefore moves up 1.69 to 2 dp:
the body sentence is at y 73 dp instead of 74.69 dp,
the "Open a folder" pill at y 135 dp instead of 136.69 dp,
and the whole content is 207 dp high instead of 208.69 dp.
The verdict is **worse** in Compose:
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

### `FileDetailsDialog`: the card is 48 dp too tall and a screen reader hears another grouping

Observed at 100 percent light,
left to right.
The Compose card is 405 dp high and stands from y 243 dp to 648 dp;
Slint's is 357 dp high from y 267 dp to 624 dp.
The top is 24 dp higher and the bottom 24 dp lower.
Inside the card the rows sit at almost the same places,
but there is about 49 dp of blank space below the facts and above Close,
and the Close button is 24 dp lower.
Verdict:
**worse** in Compose.
Source:
support code.
The hidden `long-fold` cell (its `ListView` has a 50 dp minimum)
is counted by the layout info solver although it is `visible: false`,
so its 50 dp enters the card's intrinsic height;
`SlintBoxSolver.kt` `boxInfoV` and `boxInfoH` sum every cell
without checking `SlintBoxCell.visible`.
The one dp smaller header is the text line-height rounding of the two systems.
The card's screen-reader facts also differ:
Slint gives role groupbox,
name "File details" and description "Bright Tide.flac";
Compose gives no role and folds both into one name "File details Bright Tide.flac"
with no description (support `Accessibility.kt` semantics mapping).
`short-body` is missing from Compose's named tree because
the Flickable view does not attach its written test id.
The labels Slint names by their spoken text (File,
Audio,
Codec,
FLAC and the
FactLine texts) are drawn in Compose but carry no test tag,
because those elements have no written id;
that is a limit of the comparison,
not something a person sees.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/file-details-dialog-slint-left-compose-right.webp`.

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
while Compose still draws the face.
With a real deck body the card has height and both should draw it;
that case was not measured in this run.
Verdict:
**better** in Compose for this example,
with the wrapper caveat.
Source:
system difference in clipping a zero-height ancestor,
in support `Drawing.kt` `Rectangle` and `SlintPlace`,
and the example wrapper `deck_as_a_button_bench.slint`.
Screen reader:
`button-stop` is at the same 56 by 56 dp at (339,
819),
but Compose speaks "Opens the playback controls" as part of the name
instead of as a description,
so Slint has name "Playback controls.
Playing:
Lantern Harbour,
Bright Tide.
Play in order."
with description "Opens the playback controls",
while Compose has one name with both sentences and no description
(support `Accessibility.kt`).
The hidden measurement children `holder`,
`measure`,
two `album-line`,
two `track-line`,
two `letter-text` and two `mark` are 0 by 0 dp in Compose
and absent from Slint's tree;
Slint's two `album-line` and `track-line` in the hidden measure are 0 by 19 dp at (205.5, 436) dp
where Compose reports 0 by 0 dp at (0, 0) dp.
None of those is visible.
The StackOverflow that the earlier record predicted is gone:
the merged preferred-height fix `781a3e70d09` makes the screen compose and draw.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/deck-as-a-button-slint-left-compose-right.webp`.

### `CoverTopRow`: the same picture; a path glyph and an expanded state are named differently

Observed at 100 percent light,
left to right.
The two pictures match to the eye.
The three comparison failures are representation and test names:
`open-glyph`,
an 18 by 18 dp drawn Path at (314, 19) dp,
is drawn in both but absent from Compose's named tree
because `support/Paths.kt` does not apply `slintTestTag`;
`trigger-stop` has value `Collapsed` in Compose where Slint reports none
because `support/Accessibility.kt` writes `accessible-expanded` into
the state description and the bench's Slint reader does not read expanded;
and the order line follows the missing glyph.
Verdict:
**same** for a person;
the only task is the missing name and the expanded representation.
Picture:
`compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/cover-top-row-slint-left-compose-right.webp`.

### `FeedbackOverlay`: Compose never settles, so no pair is drawn

Observed in portion A's first run:
Compose threw `androidx.test.espresso.AppNotIdleException`
after 60 seconds with 7.5 million attempts;
the screen wrote no picture and no elements,
and its never-idle frame loop poisoned the following cases of the same Gradle run.
Slint was not drawn for it in that run.
Verdict:
**worse** in Compose:
the screen does not come to rest.
Source:
support code or generator in its animation/recomposition path;
the generated `FeedbackOverlay.kt` and `support/AnimationSupport.kt`
were kept,
and the failure is recorded in the measurements.
No picture pair exists.

## What the review of 2026-12-31 claimed, checked in today's code

- "`AboutSlint` is an empty place on Android":
  still true in the code.
  The generator now lives in folders:
  the empty placeholder is written at
  `package/compose-from-slint/cli/src/writing_kotlin/tree/views.rs:132-133`
  and its state name at
  `package/compose-from-slint/cli/src/writing_kotlin/element/collecting_scope_names.rs:433-434`.
- "`DeckAsAButton` does not draw":
  mended by `781a3e70d09`.
  It drew in Compose in 138 ms in portion A.
- "Drawn Path elements lose their written ids":
  still true at
  `package/compose-from-slint/cli/support/Paths.kt:160-162`.
- "`accessible-expanded` adds a value difference":
  still true at
  `package/compose-from-slint/cli/support/Accessibility.kt:221-226`.
- "`AppWindow` refuses":
  the base branch now carries
  `e4f3904ed57`,
  whose message says the generator writes all twenty screens;
  `AppWindow` is the last portion and its outcome is recorded when it runs.

## What was run and what it answered

- Portion A,
  screens `CoverTopRow`,
  `DeckAsAButton`,
  `FileDetailsDialog`
  and `FirstRunPane`,
  at 100 percent light,
  left to right,
  on a Beam machine from the branch:
  four screens drew on both sides in 304.658 s of Gradle time;
  four failed comparison with the differences above.
- Portion B,
  screens `FolderPickerPane`,
  `HeaderActions`,
  `LicensesPage`,
  `MemoryPage` and `PermissionsPage`,
  at 100 percent light,
  left to right:
  all five drew on both sides in 10.310 s of Gradle time;
  `HeaderActions` passed,
  the other four failed with the differences above.
- Portion C,
  screens `SearchPage`,
  `SettingsPage`,
  `TemplateEditor`
  and `TextSizePage`,
  at 100 percent light,
  left to right:
  all four drew on both sides in 92.529 s of Gradle time;
  all four failed comparison with the differences above.
- Portion D,
  screens `TrackMenu`,
  `TransportDeck`,
  `UnfoldedFoldersHeader`
  and `UnfoldedTrackHeader`,
  at 100 percent light,
  left to right:
  all four drew on both sides in 97.158 s of Gradle time;
  all four failed comparison with the differences above.
- `FeedbackOverlay` was run with that portion and failed Compose
  with the 60 second not-idle error above.
- Two earlier attempts failed before drawing:
  one lacked the Android SDK because the command did not name `gradlew`,
  and one hit an older template's stale Kotlin class duplicate;
  both are kept with the run's records.

## Mends in order, one task each

1. **Draw components that inherit Text,
   StyledText or Image**.
   `FirstRunPane` lost its headline;
   place `package/compose-from-slint/cli/src/writing_kotlin/component/mod.rs`
   where the builtin-root match has no arm for those types.
2. **Leave invisible layout cells out of layout info**.
   `FileDetailsDialog` gained 49 dp of blank card height from hidden `long-fold`;
   place `package/compose-from-slint/compose-support/support/src/main/kotlin/screensonce/runtime/SlintBoxSolver.kt`
   `boxInfoV` and `boxInfoH` (and its cell list consumers).
3. **Keep accessible description separate and map groupbox**.
   `DeckAsAButton` and `FileDetailsDialog` fold description into the name;
   place `package/compose-from-slint/cli/support/Accessibility.kt`.
4. **Tag drawn Path and Flickable elements with their written ids**.
   `CoverTopRow` loses `open-glyph` and `FileDetailsDialog` loses `short-body`;
   place `package/compose-from-slint/cli/support/Paths.kt` and
   `package/compose-from-slint/cli/support/FlickableView.kt`.
5. **Find why Compose's FeedbackOverlay never becomes idle**.
   Place the generated `FeedbackOverlay.kt` and `support/AnimationSupport.kt`.

## What was not done

The other screens,
the 200 percent text and dark variants,
and the `AppWindow` portion are being run in the same session;
this record is rewritten as each portion lands.

## One sentence a listener would understand

So far the Compose drawing loses the first-run headline,
makes the file details card 48 dp taller with a blank gap above Close,
and leaves the deck button clipped away on Slint's side;
the cover row and the other screens are still being drawn.
