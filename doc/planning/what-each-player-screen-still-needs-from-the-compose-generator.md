# What each player screen still needs from the Compose generator

**Written by Claude** on 2027-01-01T00:00:00-05:00.
Unapproved and non-final:
the numbers come from one run of the generator on the player's files as they stand on
`fix/music-player-what-the-review-of-2026-12-31-found`
and from commit `5a0c2072571` of this branch.
No screen was compiled or run on a phone for these counts;
what is counted is what the generator refuses.

The full list is beside this page:
[what each screen refuses](what-each-player-screen-still-needs-from-the-compose-generator.csv).

## The question

How far away are the shared screens,
screen by screen,
and which missing piece holds back how many screens?

## How the numbers were made

The generator now has `--list-what-is-missing`
(commit `667076b3f31`,
tests in `package/compose-from-slint/cli/tests/writing_a_window.rs`).
It writes nothing and prints every refusal with its file,
line and kind,
once for each place,
including the gaps the checker finds and the ones only the writer finds.
The review's sentence that the generator stops at its first refusal was checked in the code:
the checker already collected all its checker-level refusals,
but the writer's refusals were hidden whenever the checker refused anything,
and shared and inherited components were walked more than once;
that is what this option fixes,
not a first-refusal stop that was already there.

The run:

```sh
# once from the repository root, after building the generator
pants --no-pantsd export-codegen //package/compose-from-slint/cli:build

git archive fix/music-player-what-the-review-of-2026-12-31-found \
  package/music-player/desktop-app/ui package/music-player/desktop-app/asset \
  | tar -x -C "$SCRATCH/player-tree"

cd "$SCRATCH/player-tree"
while IFS= read -r screen; do
  echo "###SCREEN $screen"
  "$SCRATCH/compose-from-slint-final" \
    --slint-file package/music-player/desktop-app/ui/app_window.slint \
    --component "$screen" \
    --kotlin-package test.screens \
    --output-folder "$SCRATCH/no-output" \
    --list-what-is-missing
done < "$SCRATCH/screens.txt"
```

`screens.txt` names the twenty components:
`TrackListPane`,
`FolderPickerPane`,
`SearchPage`,
`SettingsPage`,
`TextSizePage`,
`MemoryPage`,
`LicensesPage`,
`PermissionsPage`,
`TemplateEditor`,
`FileDetailsDialog`,
`TransportDeck`,
`CoverTopRow`,
`HeaderActions`,
`UnfoldedFoldersHeader`,
`UnfoldedTrackHeader`,
`DeckAsAButton`,
`FirstRunPane`,
`FeedbackOverlay`,
`TrackMenu` and `AppWindow`.

Each run ended with status 0 and created no output folder.
The run produced 1,862 refusal lines over the twenty components,
at 687 distinct places by kind or name.
This count was made with the generator's default Fluent style;
refusals inside Slint's own Fluent style files (`/fluent/*.slint`) are left out,
as the Material 3 style parts replace those.
`FlexboxLayout` (5 places on 5 screens) and `ListView` (3 places on 4 screens) also appear in the CSV,
marked `not-counted`:
flexbox is finished on
`feat/compose-from-slint-compose-support-the-flexbox-gives-the-same-sizes-as-slint`,
`ListView` is being written,
and box layouts are no longer refused at all.
The sixteen rows for those two elements are therefore not in the totals.
The "first component on the real layouts" is the in-progress OpenPill,
not a missing piece.

## Which screens are held back, and by how much

The screens with the fewest missing pieces first,
counted from the CSV:

- `UnfoldedTrackHeader`:
  4 pieces
- `PermissionsPage`:
  9
- `CoverTopRow`:
  9
- `HeaderActions`:
  9
- `UnfoldedFoldersHeader`:
  9
- `FileDetailsDialog`:
  10
- `FirstRunPane`:
  10
- `FeedbackOverlay`:
  11
- `TrackMenu`:
  12
- `LicensesPage`:
  13
- `MemoryPage`:
  13
- `TextSizePage`:
  13
- `DeckAsAButton`:
  14
- `FolderPickerPane`:
  15
- `SettingsPage`:
  15
- `TemplateEditor`:
  16
- `TrackListPane`:
  16
- `SearchPage`:
  17
- `TransportDeck`:
  17
- `AppWindow`:
  27

`AppWindow` counts most because it reaches every screen and pane at once.

No single piece alone holds back any screen:
every one of the 27 pieces shares its place with at least one other piece on every screen
that has it.
The pieces are layered:
`theme.slint` adds `color-channels` and `system-accent` to all twenty screens;
`focus.slint` adds `focus`,
`handlers` and `user-functions` to nineteen;
`state_layer.slint` adds `animations` to nineteen;
`tip.slint` adds `layout-constraints` to sixteen;
`scrollbar.slint` adds `animations`,
`timers` and `touch-events` to eleven.
A screen is therefore never freed by one generator change;
it is freed when its own file and the shared files it imports are done.

## The pieces

Places are distinct file-and-line sites in the player's `.slint` files;
screens are how many of the twenty components reach the piece.
The numbers in parentheses are in that order.

- `user-functions` (139 places,
  20 screens):
  generator.
  Slint `function` declarations,
  their calls and local variables inside handler and function bodies.
  Depends on `handlers` for statement writing.
- `layout-constraints` (122,
  18):
  generator,
  with the box and flexbox support already finished on its branch.
  `min-width`,
  `max-width`,
  `min-height`,
  `max-height`,
  `preferred-width`,
  `preferred-height`,
  `horizontal-stretch`,
  `vertical-stretch` and `cross-axis-self-alignment` on `Text`,
  `Rectangle`,
  `VerticalLayout` and `HorizontalLayout`.
  The generator must pass the authored constraints into `Cell` and the element's `infoH`/`infoV`.
  D214 keeps these constraints in the `.slint` files;
  this is not a file rewrite.
- `handlers` (48,
  19):
  generator.
  Handler bodies written as statements,
  including `let`,
  loops,
  early returns and blocks used as values.
  Depends on local variables in `user-functions`.
- `path` (47,
  15):
  generator and Kotlin support.
  The `Path` element and its `MoveTo`,
  `LineTo`,
  `ArcTo` and `Close` child commands,
  drawn from the authored `commands` string or child grammar.
  Depends only on the drawing layer.
- `accessibility` (35,
  10):
  generator and Kotlin support.
  `accessible-item-index`,
  `accessible-item-count`,
  `accessible-item-selectable`,
  `accessible-item-selected`,
  `accessible-delegate-focus` and `accessible-live-region`,
  mapped to Compose list and live-region semantics.
  Depends on `flickable` and `focus` for item indices and delegated focus.
- `focus` (31,
  19):
  generator and Kotlin support.
  `FocusScope`,
  `SetFocusItem` and `ClearFocusItem`,
  focus calls on elements,
  and `FocusStop`/`PlayerStop` as focusable controls with their ring.
  Depends on element references and `children-slots`.
- `tooltips` (26,
  16):
  generator and Kotlin support.
  The `Tooltip` element with its `Tip` child,
  mapped to Compose hover or long-press tooltip near the pointer.
  Depends on touch and pointer input.
- `font` (24,
  4):
  generator and a `.slint` change.
  `font-family` and `default-font-family` name the desktop's bundled `Inter Variable`.
  The plan says the phone keeps its own font,
  so the shared screen should not name a desktop family:
  the `.slint` change drops the named families where the platform font is wanted,
  or names them through a capability answer;
  the generator accepts the property and hands the family to the app.
  Depends on the app's font choice only.
- `animations` (23,
  19):
  generator and Kotlin support.
  `animate` blocks on properties such as `background`,
  `width`,
  `x` and `opacity`,
  mapped to Compose animation specs and honouring less motion.
  Depends on animation state in the support layer.
- `array-length` (20,
  8):
  generator.
  The `ArrayLength` builtin,
  which becomes `.length` on a Kotlin list.
  Independent and small.
- `children-slots` (20,
  5):
  generator.
  A component's `@children` slot,
  as in `FocusStop`,
  `DeckAsAButton` and `OpenPill`,
  becoming a content parameter of the generated composable.
  Depends on component emission and is shared by every `FocusStop` user.
- `touch-events` (11,
  12):
  generator and Kotlin support.
  `TouchArea` `pointer-event`,
  `moved` and `scroll-event` callbacks,
  mapped to Compose pointer input.
  Depends on pointer input support.
- `flickable` (11,
  11):
  generator and Kotlin support.
  The `Flickable` element with `content-y`,
  `content-height`,
  `scroll-event`,
  and its two-way `content-y` binding,
  mapped to a Compose scroll container with the same range and offset.
  Depends on layout measurement and `two-way-bindings`.
- `timers` (11,
  11):
  generator and Kotlin support.
  The `Timer` element and `RestartTimer`,
  mapped to a Compose effect that starts and stops with `running`.
  Depends on state changes from `handlers`.
- `two-way-bindings` (9,
  2):
  generator.
  `<=>` bindings between a property and an element property,
  such as `scroll-y <=> results.content-y`,
  written as two bindings on `Prop`.
  Depends on `Prop` support.
- `init-callbacks` (7,
  7):
  generator.
  `init =>` callbacks on elements,
  run at state creation or in a one-frame effect.
  Depends on `handlers` and often on `focus`.
- `global-callbacks` (7,
  4):
  generator.
  Calling callbacks declared in globals such as `DeckLabels` from components.
  Depends on global emission and `user-functions`.
- `max-lines` (7,
  4):
  generator.
  The `Text` `max-lines` property,
  written as Compose `maxLines`.
  Independent of the other pieces.
- `popups` (5,
  1):
  generator and Kotlin support.
  `PopupWindow`,
  `ShowPopupWindow` and `ClosePopupWindow`,
  mapped to a Compose popup.
  Depends on `focus` and element references.
- `text-input` (4,
  5):
  generator and Kotlin support.
  `TextInput`,
  `SetSelectionOffsets` and `TextInputSelectAll`,
  mapped to a Compose text field and its selection.
  Depends on `focus` and text drawing.
- `drop-shadow` (3,
  2):
  generator and Kotlin support.
  `Rectangle` `drop-shadow-blur`,
  `drop-shadow-offset-y` and `drop-shadow-color`,
  mapped to Compose shadow drawing.
  Depends on the drawing layer.
- `styled-text` (2,
  2):
  generator and Kotlin support.
  The `StyledText` element and `ParseMarkdown`,
  mapped to a Compose `AnnotatedString`.
  Depends on text drawing.
- `color-channels` (1,
  20):
  generator.
  `ColorRgbaStruct`,
  the `.red`,
  `.green`,
  `.blue` and `.alpha` reads on a color,
  becoming one small support helper.
  Independent and small;
  it reaches all twenty screens through `theme.slint`.
- `system-accent` (1,
  20):
  generator and app capability.
  `AccentColor`,
  which asks the system accent,
  mapped to the shared capability answer;
  a device without an accent reports the baseline.
  Depends on the capability surface of the shared app connection.
- `element-references` (1,
  2):
  generator.
  An element reference used as a value,
  as in `seek-to` on `deck.slint:451`.
  Depends on expression writing and the element state class.
- `platform-os` (1,
  2):
  `.slint` change and generator.
  `Platform.os` in `deck.slint` and `app_window.slint`
  asks which system runs instead of what the device offers.
  Under D213 the shared file should ask a capability property
  (for example whether the system has notifications),
  and the generator then only writes the property read.
- `window-icon` (1,
  1):
  generator and host,
  or a `.slint` change.
  The `Window` `icon` property names the desktop's `icon.svg`.
  Android has no window icon,
  so the property degrades to nothing there,
  or the `.slint` file moves it to the desktop window configuration.

## What kind each piece is, and how many there are

Of the 27 pieces:

- 10 are generator-only:
  `user-functions`,
  `handlers`,
  `array-length`,
  `children-slots`,
  `two-way-bindings`,
  `init-callbacks`,
  `global-callbacks`,
  `max-lines`,
  `color-channels` and `element-references`.
- 13 are generator work with Kotlin support code:
  `layout-constraints`,
  `path`,
  `accessibility`,
  `focus`,
  `tooltips`,
  `animations`,
  `touch-events`,
  `flickable`,
  `timers`,
  `popups`,
  `text-input`,
  `drop-shadow` and `styled-text`.
- 2 need a shared capability or host answer:
  `system-accent` and `window-icon`.
- 2 are better first as a `.slint` change:
  `font` and `platform-os`.

The measured runs so far give a sense of the time:
reading the early document and one composable took 80 minutes,
box layouts 66,
flexbox 44,
and `if` and `for` 48.
Those are four pieces of about 60 minutes on average,
and the pieces differ widely in size:
`color-channels` and `array-length` are near one-liners,
while `user-functions`,
`handlers`,
`focus` and `children-slots` are the broad ones.
No date is given;
the count of pieces and their kind is enough to work a date out
when a few more are done.

## Which screen comes first

The plan's order starts with the song list (`TrackListPane`).
The numbers speak for another first whole page:
`PermissionsPage`.
`UnfoldedTrackHeader` is smaller still (4 pieces:
the shared `layout-constraints`,
`user-functions`,
`color-channels` and `system-accent`),
and `CoverTopRow`,
`HeaderActions` and `UnfoldedFoldersHeader` need 9 pieces like `PermissionsPage`.
`TrackListPane` needs 16,
`FolderPickerPane` 15 and `SearchPage` 17,
because they add the shared `flickable`,
`timers`,
`touch-events`,
`accessibility`,
`children-slots` and `max-lines` work to the same core.

The order the numbers give:

1. The pieces every screen shares:
   `color-channels`,
   `system-accent`,
   `layout-constraints`,
   `user-functions`,
   `handlers`,
   `focus` and `animations`,
   small to broad.
2. `path` and `tooltips`,
   which reach 15 and 16 of the 20 screens;
   after them `PermissionsPage` is the first whole page and the header controls are complete.
3. The rest,
   each with the first screen that needs it:
   `FeedbackOverlay` and `FileDetailsDialog` come before `TrackListPane` on this count,
   and `AppWindow` (27 pieces) last.

The song list still proves the common core on a real list,
but it is not the cheapest first whole screen.
Doing the common core first lets `PermissionsPage` land as soon as `Path` and `Tooltips` are in.

## What was checked and by whom

Written and checked by Claude on 2027-01-01.
Checked:
the listing run on the twenty components with the final binary of commit `5a0c2072571`
(status 0 for every component,
no output folder created,
1,862 refusal lines,
687 distinct places);
the 13 tests of `package/compose-from-slint/cli` pass,
including the new `--list-what-is-missing` test.
On Beam (machine prefix `compose-missing`):
`cargo fmt --check`,
`cargo clippy --locked --all-targets -- --deny warnings`
and `cargo nextest run --locked --release` all passed.
Not checked:
compiling or running any generated player screen,
and the generator's own `ListView` branch and real-layout branch merged together.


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
