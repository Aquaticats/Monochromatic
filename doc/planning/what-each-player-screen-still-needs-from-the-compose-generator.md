# What each player screen still needs from the Compose generator

**Written by Pi** on 2026-12-31T23:55:30-05:00.
Unapproved and non-final:
the numbers come from one run of the generator on the player files as they stand in commit `b179d7a47f7`
of the touch and focus branch
and from the previous run on `fix/music-player-what-the-review-of-2026-12-31-found` at commit `5a0c2072571`.
No screen was compiled or run on a phone for these counts;
what is counted is what the generator refuses.

The full list is beside this page:
[what each screen refuses](what-each-player-screen-still-needs-from-the-compose-generator.csv).

## The question

How far away are the shared screens,
screen by screen,
and which missing piece holds back how many screens?

## How the numbers were made

The generator has `--list-what-is-missing`
(commit `667076b3f31`,
tests in `package/compose-from-slint/cli/tests/writing_a_window.rs`).
It writes nothing and prints every refusal with its file,
line and kind,
once for each place,
including the gaps the checker finds and the ones only the writer finds.

This re-count ran on the current branch:
the generator was built with `cargo build --locked`,
then each of the twenty components of
`package/music-player/desktop-app/ui/app_window.slint`
ran with `--list-what-is-missing`.
Every run ended with status 0 and the listing held 227 refusal lines over 107 distinct places,
with 20 screens.
The previous run on the fix branch had 1,862 refusal lines over 687 distinct places and 27 pieces;
the shared branch has since landed the layout,
handler,
function,
text and list pieces,
and this branch landed the focus and touch pieces.

The focus and touch refusals are gone:
the previous list had 50 `focus` places
(31 file-and-line sites,
115 screen rows)
and 11 `touch-events` places
(36 screen rows).
The new list has no line naming `FocusScope`,
`SetFocusItem`,
`ClearFocusItem`,
`TouchArea`,
`pointer-event`,
`scroll-event`,
`moved`,
`key-pressed`,
`key-released`,
`capture-key-pressed`,
`capture-key-released`,
`focus-gained`,
`focus-lost` or any focus property.
Slint's `double-clicked`,
`KeyBinding` and reading `PointerEvent.modifiers` stay refused by the generator when a file uses them;
the player's twenty screens do not use them.

## Which screens are held back, and by how much

The screens with the fewest missing pieces first,
counted from the CSV,
which lists the missing pieces each screen reaches:

- `FileDetailsDialog`:
  1 piece
- `UnfoldedTrackHeader`:
  1
- `FirstRunPane`:
  2
- `TrackListPane`:
  2
- `TrackMenu`:
  2
- `CoverTopRow`:
  3
- `FeedbackOverlay`:
  3
- `FolderPickerPane`:
  3
- `HeaderActions`:
  3
- `LicensesPage`:
  3
- `MemoryPage`:
  3
- `PermissionsPage`:
  3
- `SearchPage`:
  3
- `SettingsPage`:
  3
- `TemplateEditor`:
  3
- `TextSizePage`:
  3
- `UnfoldedFoldersHeader`:
  3
- `TransportDeck`:
  4
- `DeckAsAButton`:
  5
- `AppWindow`:
  8

`AppWindow` counts most because it reaches every screen and pane at once.
Every screen reaches `system-accent` through `theme.slint`;
`tooltips` reaches 16 screens,
`path` 15,
`font` 4,
`drop-shadow` 2,
`animations` 2,
`popups` 1 and `window-icon` 1.

## The pieces

Places are distinct file,
line,
kind and name sites in the player's `.slint` files;
screens are how many of the twenty components reach the piece.
The numbers in parentheses are in that order.

- `path` (47 places,
  15 screens):
  generator and Kotlin support.
  The `Path` element and its `MoveTo`,
  `LineTo`,
  `ArcTo` and `Close` child commands,
  drawn from the authored `commands` string or child grammar.
- `tooltips` (25,
  16):
  generator and Kotlin support.
  The `Tooltip` element with its `Tip` child,
  mapped to Compose hover or long-press tooltip near the pointer.
- `font` (24,
  4):
  generator and a `.slint` change.
  `font-family` and `default-font-family` name the desktop's bundled `Inter Variable`.
  The plan says the phone keeps its own font,
  so the shared screen should not name a desktop family:
  the `.slint` change drops the named families where the platform font is wanted,
  or names them through a capability answer;
  the generator accepts the property and hands the family to the app.
- `popups` (5,
  1):
  generator and Kotlin support.
  `PopupWindow`,
  `ShowPopupWindow` and `ClosePopupWindow`,
  mapped to a Compose popup.
  Depends on `focus` and element references,
  both now written.
- `drop-shadow` (3,
  2):
  generator and Kotlin support.
  `Rectangle` `drop-shadow-blur`,
  `drop-shadow-offset-y` and `drop-shadow-color`,
  mapped to Compose shadow drawing.
- `system-accent` (1,
  20):
  generator and app capability.
  `AccentColor`,
  which asks the system accent,
  mapped to the shared capability answer;
  a device without an accent reports the baseline.
- `animations` (1,
  2):
  generator and Kotlin support.
  Animated property blocks such as `background`,
  `width`,
  `x` and `opacity`,
  mapped to Compose animation specs and honouring less motion.
- `window-icon` (1,
  1):
  generator and host,
  or a `.slint` change.
  The `Window` `icon` property names the desktop's `icon.svg`.
  Android has no window icon,
  so the property degrades to nothing there,
  or the `.slint` file moves it to the desktop window configuration.

## What kind each piece is, and how many there are

Of the 8 pieces:

- 5 are generator work with Kotlin support code:
  `path`,
  `tooltips`,
  `popups`,
  `drop-shadow` and `animations`.
- 2 need a shared capability or host answer:
  `system-accent` and `window-icon`.
- 1 is better first as a `.slint` change:
  `font`.

The measured runs so far give a sense of the time:
reading the early document and one composable took 80 minutes,
box layouts 66,
flexbox 44,
`if` and `for` 48,
focus and touch keys 120.
No date is given;
the count of pieces and their kind is enough to work a date out
when a few more are done.

## Which screen comes first

`system-accent` reaches all twenty screens through `theme.slint`,
so it is the first shared piece to land;
with it `FileDetailsDialog` and `UnfoldedTrackHeader` become whole.
`tooltips` reaches 16 screens and `path` 15,
so those follow before the pages that also need `font`,
`drop-shadow`,
`animations`,
`popups` or `window-icon`.
`TrackListPane` needs only `system-accent` and `tooltips`,
while `PermissionsPage` needs `system-accent`,
`tooltips` and `path`.
`AppWindow` remains last with 8 pieces.

## What was checked and by whom

Written and checked by Pi on 2026-12-31T23:55:30-05:00.
Checked:
the re-count listing run on the twenty components with the binary built from commit `b179d7a47f7`
(status 0 for every component,
227 refusal lines,
107 distinct places,
20 screens,
and no focus or touch-events refusal line).
Not checked:
compiling or running any generated player screen,
and the full test suite after this documentation edit.


## Fonts, the window icon and the host operating system after the change

Unapproved and non-final (rule `SGO`).
Written by Pi on 2027-01-01.

The earlier count above was over the player tree of
`fix/music-player-what-the-review-of-2026-12-31-found`.
The player's files now taken from
`feat/music-player-what-comes-before-the-next-alpha`
(git archive of `package/music-player/desktop-app/ui`,
`package/music-player/desktop-app/asset` and `package/font/roboto-flex`)
were listed with the same twenty components and the final generator at commit
`f0c6375c23b9106232ebd896c1523e6d546fc5fc`.
That run ended status 0 for every component,
wrote no output folder,
and printed 229 refusal lines over the twenty screens after removing its
compiler progress noise.
The copy of that listing is
`missing-listing-new-player-after.log` in the run's scratch `keep/`.

For this part the before and after counts are:

- `font` before:
  24 places on 4 screens
  (`default-font-family` on `AppWindow`,
  and the 23 `font-family` places on `Text` in `deck.slint`,
  `round_button_face.slint` and `first_run.slint`);
  after:
  0 places on 0 screens,
  now carrying `font-variations`,
  `default-font-family`,
  `default-font-variations` and `font-family`.
- `window-icon` before:
  1 place on 1 screen (`icon` of `Window` in `app_window.slint`);
  after:
  0 places on 0 screens (accepted and left undrawn on Android).
- `platform-os` before:
  1 place on 2 screens (`Platform.os` in `deck.slint`);
  after:
  0 places on 0 screens (read from the host answer).

The total of all pieces on the new player tree is 229 refusal lines over 20 screens,
from the pieces still owned by other parts:
focus,
tooltips,
touch events,
animations,
filters,
system accent and the other pieces the CSV lists.
The listing held no refusal whose message names a font,
the window icon or `Platform.os`.

Files used for this part:

- `package/compose-from-slint/cli/example/font_variations.slint`
- `package/compose-from-slint/cli/example/font_scroll.slint`
- `package/compose-from-slint/cli/example/platform_os.slint`
- `package/compose-from-slint/cli/example/window_icon.slint`
- `package/compose-from-slint/compose-support/fixtures/slint_font_variations.slint`
- `package/compose-from-slint/compose-support/fixtures/slint_font_variations_measurements.json`
