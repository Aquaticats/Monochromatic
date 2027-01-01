# The Freya window beside the Slint window: screen reader and names, 2026-12-31

Unapproved and non-final.
Written by Claude.
The owner gave no acceptance,
rejection or edits for this record.
No recommendation is made here;
the owner
compares this run with the other three.

## What was run, and on which machine

- Both windows ran in `monochromatic-nested-wayland-session 0.7.1` from
  `package/nested-wayland-session/cli/target/release/` built on 2026-12-27
  from `main` (not the chromapm 0.7.1 release of 2026-12-17, which lacks
  `--screen-reader orca` and the private accessibility bus), `--headless
  --gpu software`, on this CachyOS workstation, with Orca 51.2 and
  `at-spi2-core` 2.62.2 for the Orca runs.
- The Freya trial (`package/music-player/desktop-app-freya-trial`) was built
  from this branch with its mends (`39bfa7b08ab`, `53d21475d0f`,
  `0fbc7404afb`) and its engine from the same tree, on a rented Beam machine
  (`mvm --backend beam run-commit --prefix freya-trial-window-tests --vcpus 7
  --memory 16`, template `freya-trial-9f1a0544`).
- The Slint window was built from
  `fix/music-player-what-the-review-of-2026-12-31-found` at
  `60e822aed5b` on the same rented Beam template,
  as the brief asks.
- Fixtures were invented folders under the run's scratch folder:
  `walk`
  (four folders,
  `Shelf` with 24 songs),
  `one/Shelf` (24 songs),
  and
  `names_final/Shelf` (15 short and 15 long invented names in every script
  asked for).
  The audio in every file is a copy of the committed
  `package/music-player/desktop-app/fixture/seek.flac` (1.2 s).
- Accessibility trees were read with an `Atspi` client over the session's
  private accessibility bus (`GetAttributes`,
  `GetAction`,
  `GetValue`,
  `GetText`,
  states).
  Orca speech was read with the session's recorded
  `speech` control command.
  Screenshots are of the same 1000 logical-pixel
  column at output scale 1 and 2,
  in light and dark schemes,
  in a 3400-pixel
  tall headless screen so all 30 names fit at once.
  Pictures are in the
  folder beside this page.

## What was mended in the trial to keep the comparison fair to Freya

All in `package/music-player/desktop-app-freya-trial`:

- `7aa9037391c` (red tests) then `39bfa7b08ab`,
  `53d21475d0f`,
  `0fbc7404afb` (fixes):
  the track list,
  folder list and Search results had
  no list place,
  no list count and no current-track or current-folder
  description,
  and Search results had no kind word.
  The track,
  folder and
  Search rows now carry `position_in_set`,
  their lists carry `size_of_set`,
  the current row says `Current track` or `Current folder` in its
  description instead of its label,
  the folder list is a list named
  `Folders` and Search results a list named `Results`,
  and result names say
  `Track` or `Folder`.
  These are `src/window.rs` changes around the row,
  folder-pane and SearchResults builders.
- The same fixes call `.scroll_with_arrows(false)` on the track,
  folder and
  Search `ScrollView`s.
  Before this,
  Down on the third song crashed the
  window:
  `Focused ID #8100000002 is not in the node list` in
  `accesskit_consumer-0.39.3/src/tree.rs:91`,
  followed by a `Fatal Error`
  dialog.
  Freya's `ScrollView` defaults `scroll_with_arrows: true`
  (`crates/freya-components/src/scrollviews/scrollview.rs:105`) and its
  `handle_key_event` scrolls by `viewport_size / 5` on Up and Down
  (`crates/freya-components/src/scrollviews/shared.rs:224-227`) while the
  trial's own `on_global_key_down` moved the keyboard ring;
  after two
  presses the row the ring moved to left the built range.
  The same fixes
  make the deck's Play,
  Previous,
  Next and Seek enabled and focusable as
  soon as the page has a song row,
  instead of only after one row is chosen;
  before,
  the trial's tree marked them disabled and Tab skipped them,
  while
  Slint's tree showed them enabled.
- The red window suite (`cargo test --release --test window_tests`) failed
  these four new tests and passed the other nine:
  `the_song_list_keeps_its_ringed_row_under_arrow_keys`,
  `the_deck_is_reachable_before_a_song_is_chosen`,
  `the_lists_say_each_place_and_count_and_the_current_one`,
  `search_result_rows_say_their_kind_and_place`.
- The green suite at `0fbc7404afb` passed 13 window tests and 15 library
  tests and `cargo clippy --release --all-targets -- -D warnings`;
  the
  preceding green run stopped at Clippy on the unused `mut` and the shadowed
  `position`,
  which the later commits fixed.
  Local formatted check passed.
- `605b67dc90b` updates the measured line counts in the trial README and
  marks the line ranges as measured at `02bcf1c60bb`.

## What the screen reader meets, side by side

These are real readings from the mended trial and the review-branch Slint
window on the `walk` fixture,
unless marked source.

### Song list and playing song

- Freya trial:
  list `Songs`;
  a row is a `list item` named
  `Cobalt 03, 0:01 −4.6 dBTP`.
  When playing it has description
  `Current track`,
  states `focusable, focused, selectable, selected`,
  and
  attributes `posinset=3`,
  `setsize=24`.
  Bus action is `click`.
- Slint:
  list box `Tracks`;
  the same row name and `posinset=3`,
  `setsize=24`;
  the current row (after the 1.2 s clip advanced,
  `Dune 04`) has description
  `Current track` and `selected`;
  other rows are not `selected` and not
  `selectable`.
  Bus action is `click`.
  See
  `ui/tracks.slint:323-338` on the review branch.
- Orca,
  focus moves in the song list:
  trial says
  `Songs List with 8 items`,
  `Amber 01, 0:01 −4.6 dBTP`,
  `not selected`;
  Down says `Birch 02, 0:01 −4.6 dBTP`,
  `not selected`.
  Slint,
  entering the
  list says `Tracks List with 10 items`,
  `Amber 01, 0:01 −4.6 dBTP`;
  Down
  says `Birch 02, 0:01 −4.6 dBTP` (no `not selected`).
  Both announced their
  built row count (8 and 10),
  not the page's 24,
  and Orca did not say
  `3 of 24` in either window even though both trees carry `posinset` and
  `setsize`;
  that attribute reading is the measured difference on the bus.
- Orca,
  song start:
  trial says `return`,
  `Playing Birch 02`,
  `Current track`.
  Slint says `return`,
  `Birch 02`,
  `Current track`,
  then announces each next
  row as the 1.2 s clip finishes and the player advances.

### Folder list and its letters

- Freya trial:
  rail is four `button`s named `Letter A`,
  `Letter B`,
  `Letter G`,
  `Letter S`,
  focusable and with bus action `click`.
  The folder
  pane is a `list` named `Folders`;
  `Shelf` is a `list item` with
  description `Current folder`,
  `posinset=4`,
  `setsize=4`,
  `selected`,
  and
  bus action `click`.
- Slint:
  rail is four `radio button`s named `A`,
  `B`,
  `G`,
  `S` with
  `checkable`;
  `S` is `checked`;
  they have no `focusable` state and no bus
  action.
  The folder pane is a `list box` named `Folders`;
  `Shelf` is a
  `list item` with description `Current folder`,
  `posinset=4`,
  `setsize=4`,
  `selected`,
  and bus action `click`.
  The rail's `TouchArea` sets
  `accessible-role: radio-button` and a label but no default action or
  focus (`ui/folders.slint:399-402`).
- Orca:
  trial Tab reached `Letter A button`,
  `Letter B button`,
  `Letter G button`,
  `Letter S button`;
  opening `Shelf` said `Folders List
  with 4 items`,
  `Shelf`,
  `Current folder`.
  Slint Tab skipped the letters
  (they are not focusable) and went from `Open folder button` to
  `Folders List with 4 items`,
  `Tracks List with 1 item`;
  opening `Shelf`
  said `Folders List with 4 items`,
  `Shelf`,
  `Current folder`.

### Seek slider

- Freya trial:
  `slider` named `Seek`,
  enabled and focusable once a page has
  a song,
  numeric Value interface `0..1.2` seconds (for the fixture),
  no
  description,
  bus action `click`.
  Orca on focus in an earlier run said
  `Seek slider 0.6 50 percent.`;
  Right moved the value to 1.2 and Orca said
  `1.2`.
- Slint:
  `slider` named `Track position`,
  description `0:00 of 0:01` at
  rest and `0:01 of 0:01` while playing,
  no numeric Value interface,
  bus
  action `click`.
  Orca on focus says `Track position slider`,
  `0:01 of
  0:01`.
  Its description is withheld while the keyboard rests on the bar
  and a song plays (`ui/deck.slint:503-513`,
  `867`).
- Orca,
  while a song plays:
  the trial sent a new numeric slider value every
  tenth of a second,
  and Orca spoke every value (`0.101… 8 percent.`,
  `0.201…`,
  and so on) even while focus was elsewhere;
  the transcript has
  hundreds of them.
  Slint did not speak the time while the song played.
  The trial's `SeekBar` sets `set_numeric_value(position)` from every
  position update in `src/window.rs`;
  this is a real screen-reader
  difference and was found after the mends,
  so it is recorded here and not
  mended.

### Play and modes

- Freya trial:
  buttons `Previous`,
  `Play`/`Pause`,
  `Next`,
  bus action
  `click`,
  enabled before a row is chosen after the mend.
  Modes are four
  focusable `radio button`s named `Repeat`,
  `In order`,
  `Shuffle folder`,
  `Shuffle all`,
  with `checkable`,
  one `checked`,
  and bus action `click`.
  Orca:
  `Play button`,
  Space says `Playing Amber 01`,
  `Pause`;
  mode focus
  says `Repeat not selected radio button`,
  `In order selected radio button`,
  `Shuffle folder not selected radio button`;
  Space says `selected`.
- Slint:
  buttons `Previous track`,
  `Play`/`Pause`,
  `Next track`,
  busy
  action `click`,
  enabled at rest.
  Modes are one tab stop named by the
  selected mode (`Play in order selected radio button`),
  with `posinset`
  1..4 on the four radio buttons and bus action `click`;
  `Shuffle Shelf`
  and `Shuffle all folders` name the folder.
  Orca spoke `Play in order
  selected radio button`;
  this run did not capture a clean Orca mode-change
  sentence because the driver looked for the unselected `Shuffle` name and
  the radio group exposes only the selected mode's name until an arrow
  changes it.

### Search with results

- Freya trial:
  the field is an `entry` named `Search` at rest;
  after typing
  `Amber` its name is the text `Amber` (Freya's Input node takes the text
  as its name),
  focus stays in the field,
  and the results are a list named
  `Results` with one `list item` `Amber 01, Track, Shelf`,
  `posinset=1`,
  `setsize=1`,
  bus action `click`.
  Orca says `Search entry` and echoes the
  typed letters,
  then only `Amber`;
  it did not speak the result because the
  focused element never moved from the field.
- Slint:
  `Search music` button opens a page with a `Search music` entry,
  `Clear` and `Back` buttons;
  typing `Amber` moves the focused element to
  the result `list item` `Amber 01, Track, Shelf` with description
  `Current track, paused` and `posinset=1`,
  `setsize=1`,
  bus action `click`.
  Orca says `Search music entry`,
  echoes the letters,
  then `Amber 01, Track,
  Shelf`,
  `Current track, paused`.

## Names in every script, side by side

Pictures are side-by-side at 100 and 200 percent in light and dark:

- [Trial light 100 regular](music-player-freya-window-beside-slint-screen-reader-and-names-2026-12-31/trial-light-100-regular.png)
  and [Slint light 100 regular](music-player-freya-window-beside-slint-screen-reader-and-names-2026-12-31/slint-light-100-regular.png)
- [Trial dark 100 regular](music-player-freya-window-beside-slint-screen-reader-and-names-2026-12-31/trial-dark-100-regular.png)
  and [Slint dark 100 regular](music-player-freya-window-beside-slint-screen-reader-and-names-2026-12-31/slint-dark-100-regular.png)
- [Trial light 200 regular](music-player-freya-window-beside-slint-screen-reader-and-names-2026-12-31/trial-light-200-regular.png)
  and [Slint light 200 regular](music-player-freya-window-beside-slint-screen-reader-and-names-2026-12-31/slint-light-200-regular.png)
- [Trial dark 200 regular](music-player-freya-window-beside-slint-screen-reader-and-names-2026-12-31/trial-dark-200-regular.png)
  and [Slint dark 200 regular](music-player-freya-window-beside-slint-screen-reader-and-names-2026-12-31/slint-dark-200-regular.png)
- The `*-bold.png` files in the same folder repeat the same 30 names with each
  row captured while it played.
  Pictures are real `screenshot` captures of
  the headless session,
  not stand-ins.

Measured on those pictures (100 percent,
light,
200 percent checked):

- The trial column is 800 px wide;
  the Slint column is 500 px wide in the
  same 1000 px window,
  and Slint's rows grow to 78 px with a two-line title
  while the trial's rows stay 72 px.
  Both show all 30 rows in the same tall
  window.
- Latin accents (`Café Größe naïve`),
  Cyrillic,
  Greek,
  Chinese,
  Japanese,
  Korean,
  Thai,
  Hindi,
  Arabic,
  Hebrew,
  mixed left-to-right and right-to-left,
  emoji with joined sequences,
  combining marks and short no-space names all
  draw in both:
  the first 15 stay on one line in both windows.
  The trial's
  long Latin,
  Cyrillic,
  Greek,
  Korean,
  Thai,
  Arabic and Hebrew rows fit one
  line at 800 px;
  in Slint's 500 px column they wrap to two lines at word
  boundaries.
  Long Chinese and Japanese wrap to two lines in both (and
  break between characters in both).
  Long Hindi wraps to two lines in both.
- The no-space long name (`30 Supercalifragilistic…`):
  the trial keeps the
  prefix `30` on line one and the long word on line two,
  ending in three
  dots;
  Slint does the same,
  with a shorter visible prefix because its
  column is narrower.
  Both put three dots at the end of the second line
  (`…`),
  and the second line of supporting text remains visible in both.
- No ink is cut at the top or bottom in either:
  at 200 percent the least top
  margin of the 30 playing rows measured 28 px in the trial and 30 px in
  Slint,
  and the least bottom margin 13 px and 7 px respectively.
- Right-to-left names (Arabic and Hebrew) stand at the **left** edge of the
  column in both,
  like the Latin rows,
  and their lines break at the same
  left edge;
  neither puts them at the right edge.
  The mixed `Slow Tide …
  ميناء هادئ` names keep the Latin phrase first and the Arabic run after it
  in both.
- Emoji joined sequences draw as their joined glyphs in both (family and
  rainbow flag);
  the family glyph is monochrome in both on this machine,
  the rainbow flag is coloured in both.
  Combining marks compose on the base
  letters in both.
  No fallback font file was logged by either app;
  what
  font covers a missing glyph is read from the drawn glyphs only,
  not from
  a named font table.
- Bold:
  Freya draws the playing title with Roboto Flex's `GRAD` 150 and
  keeps the regular width;
  Slint draws a bold face whose width can differ.
  The 30-row bold sheets for light and dark at both scales are beside the
  regular pictures.

## What the run could not show

- A clean Orca mode-change sentence in the Slint window:
  the one-tab radio
  group names only the selected mode until an arrow changes it,
  and the
  driver waited for the name `Shuffle`.
- A changed Slint seek description from the arrow keys on the 1.2 s fixture:
  the clip had reached `0:01 of 0:01` before Right was pressed,
  so both
  before and after read the same.
  The trial showed 0.6 to 1.2.
- Orca announcing `3 of 24` from `posinset` and `setsize`:
  both trees carry
  those attributes,
  but Orca's speech in these runs named only the built
  row count (`8 items` and `10 items`).
- A font-name fallback log:
  neither window names the fallback font on the
  bus;
  fallback is shown by the drawn glyphs and pictures only.
- Windows,
  macOS,
  real audio output and a real sound server were not part of
  this run.
- Search results for a folder or for the current playing track were not
  separately captured in the mended trial;
  the one result captured is a
  track (see the Search section).

## Test and commit record

- Red commit `7aa9037391c`:
  window suite 9 passed,
  4 failed (the four new
  tests above).
- Green commit `39bfa7b08ab` with its two follow-ups:
  window suite 13
  passed,
  library suite 15 passed,
  Clippy `-D warnings` clean.
- Earlier green run at `39bfa7b08ab` failed Clippy on `unused-mut` and
  `shadow-unrelated`;
  both fixes are in the commits above.
- `605b67dc90b` README line counts and ranges note.
- No rented machine remains from this run;
  no background process or
  systemd unit of this run remains running.
