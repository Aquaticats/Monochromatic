# Typing Chinese with fcitx in the desktop player's Slint window

**Unapproved and non-final.**
Written by Claude on 2026-12-31.
The owner has not judged this record.
Amended on 2026-12-31T22:38:03-05:00 by Claude:
this record missed that the Search placeholder was drawn behind unfinished letters;
fault 6 below names it,
with before and after pictures,
and the player-side fix is on
`fix/music-player-desktop-app-search-music-goes-away-as-soon-as-something-is-typed-with-an-input-method`
at `ab034690fc4`.
The owner has not judged this amendment either.
It answers the IME part of
[D220](../../package/music-player/design/decisions.md):
how writing Chinese with fcitx works in the Slint desktop player's window,
in every field that takes text,
at three screen scales,
in light and dark,
with pictures.
The same steps are written down as a script beside this record,
so the trial window in Freya
(`try/music-player-desktop-window-in-freya`)
can be measured with the same table later.

## What was measured, with what

- The player of the branch
  `fix/music-player-what-the-review-of-2026-12-31-found`
  at `83d62be20b0`,
  built as
  `package/music-player/desktop-app/target/debug/music-player`:
  `cargo build --locked --offline` in the worktree
  at 2026-12-31T20:14:22-05:00.
- The nested session after merging
  `fix/nested-wayland-session-cli-the-candidate-list-stands-below-the-line-that-is-typed`
  at `8d4a176c0f1`,
  built as
  `package/nested-wayland-session/cli/target/debug/monochromatic-nested-wayland-session`:
  `cargo build --locked --offline` at 2026-12-31T20:04:22-05:00.
  It now places the candidate window below the caret,
  flips it above when below does not fit,
  moves it left at the right edge,
  and clamps it inside the screen,
  in `package/nested-wayland-session/cli/src/handler/input_method.rs:430`.
- Every run used `--headless --gpu software`,
  a private HOME and XDG folders,
  its own runtime folder and its own fcitx bus and folders,
  so the owner's fcitx and `~/.config/fcitx5` were never touched.
  The compositor answered every run's `ime` with `ready=yes`.
- The matrix is three screen scales (1,
  1.5 and 2),
  two input methods (`fcitx-pinyin` and `fcitx-shuangpin`),
  and two schemes (`light` and `dark`),
  in all four text fields.
  Two more runs used `launcher-pinyin` and `launcher-shuangpin`
  at scale 1 in light,
  and one control run used the GTK 4 entry at scale 1 in light.
  Every cell of the table is one real run of the script.
- An invented library of four songs,
  two with Chinese names
  (`花间集/晨星.flac`,
  `花间集/第一张/晚风.wav`,
  `花间集/第一张/月光.opus`,
  `Other Folder/Lantern.mp3`),
  copied from the player's own `fixture/` tone files.
- The steps are the script beside this record,
  [the script beside this record](music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31.ts).
  It writes paths relative to the folder it runs from,
  takes `--color-scheme light|dark`,
  and takes the program to test,
  so the Freya trial and later Slint versions run the same steps:

```sh
# the Slint player, Fcitx 5 with Pinyin at scale 1.5 in dark
node doc/audit/music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31.ts \
  --kind player --program package/music-player/desktop-app/target/debug/music-player \
  --library /path/to/invented-songs \
  --compositor package/nested-wayland-session/cli/target/debug/monochromatic-nested-wayland-session \
  --method fcitx-pinyin --scale 1.5 --color-scheme dark \
  --scratch /path/to/scratch --output /path/to/output

# the GTK 4 entry of the nested session, the control
node doc/audit/music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31.ts \
  --kind gtk --program python3 \
  --program-arg package/nested-wayland-session/cli/tests/fixtures/gtk4_entry.py \
  --compositor package/nested-wayland-session/cli/target/debug/monochromatic-nested-wayland-session \
  --method fcitx-pinyin --scale 1 --scratch /path/to/scratch --output /path/to/output

# the Freya trial window later: kind freya, --program its binary,
# and its own arguments with --program-arg, one per argument
```

The fields measured are the four `TextInput`s of the player:
Search ([`ui/search.slint`](../../package/music-player/desktop-app/ui/search.slint),
one line),
the template editor's field
([`ui/template_editor.slint`](../../package/music-player/desktop-app/ui/template_editor.slint),
several lines with wrapping;
measured in the wide Settings pane for Track rows,
and again in the same field for Playing track,
whose text holds three lines),
and the number field of the shared `NumberStepper`
([`ui/number_stepper.slint`](../../package/music-player/desktop-app/ui/number_stepper.slint),
measured on the Text size page).
There is no other text field in `ui/`.
The narrow (< 600 px) full-page form of the template editor (route 3)
uses the same `TextInput` component and was not run separately.

Three reading notes for the table and the numbers:

- `caret` and `candidate` are the logical rectangles the compositor's
  `ime` command answers,
  so they do not change with the screen scale;
  a scale of 2 makes the screenshot twice as many pixels,
  not the rectangles bigger.
  `dx` and `dy` are the candidate rectangle's left and top
  minus the caret rectangle's left and top.
  With the placement change the candidate now has `dy=19`,
  the caret rectangle's height,
  in every unclamped composing answer,
  instead of `dy=0`.
- The script clears a field with Ctrl+A and Backspace before the
  choosing steps,
  and those keys reach fcitx while it is composing,
  so the composition the choosing keys met was `ni ha`,
  not `ni hao`,
  in the Search and one-line template runs
  (the committed text there reads `你哈` and `niha`).
  The choosing itself,
  and that nothing else fired,
  is what those rows prove.
  The several-lines and number fields are not cleared that way.
- In the dark scheme every step behaved as in the light scheme
  except for the three-line template's Escape variance noted at the table,
  and gave the same logical rectangles;
  the differences between runs are the fcitx candidate widths
  and the number field's caret when the click placed it at another offset
  (`957,106` or `996,106`).

## The table: Fcitx 5 with Pinyin (`fcitx-pinyin`), light

`yes` means the step behaved as the GTK control did (see below);
the faults are named under the table.
Every cell is one real run of the script.
The dark runs have the same cells and numbers and are in
the `results-*-dark.json` files.

| Step | Search s1 | Search s1.5 | Search s2 | Template (one text) s1 | Template s1.5 | Template s2 | Template (3 lines) s1 | Template s1.5 | Template s2 | Number s1 | Number s1.5 | Number s2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Compose `nihao` | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| Grow `ni` then `hao` | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| Backspace | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| Space chooses | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes* | yes* | yes* |
| Digit 2 chooses | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes* | yes* | yes* |
| Enter chooses | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes* | yes* | yes* |
| Escape, first press | yes (candidates off, stays) | yes | yes | yes (stays) | yes | yes | hides; second closes | hides; second no-op** | hides; second no-op** | yes (stays) | yes | yes |
| Click elsewhere | loses | loses | loses | loses | loses | loses | loses | loses | loses | loses | loses | loses |
| Song change while composing | keeps text | keeps | keeps | - | - | - | - | - | - | - | - | - |
| Resize while composing | keeps | keeps | keeps | keeps | keeps | keeps | keeps | keeps | keeps | keeps | keeps | keeps |
| Own keys `m`, Left, Down while composing | quiet | quiet | quiet | quiet | quiet | quiet | quiet | quiet | quiet | quiet | quiet | quiet |
| Search while composing | empty query shown | same | same | - | - | - | - | - | - | - | - | - |

`*` In the number field the input method commits its text,
but the field takes back its last valid number at once,
so the cell still shows `20 sp` (picture in `number-stepper-fcitx-pinyin-scale-1-space.png`);
that is the field's digits-only rule working,
not a failure to commit.
`**` In the three-line template the second Escape varied:
it closed the field for the Settings list at scale 1
in both light and dark full runs and in a repeated full run,
while a single-field scale 1 repeat stayed on the field;
at scales 1.5 and 2 it mostly left focus on the field
with the composition still on;
one scale 2 light run moved focus to the Settings list
while the composition stayed in the field.
The first run's no-op at scale 1 was not stable with this binary.

### What the numbers say

- The candidate window stands below the caret's line,
  not at the caret's corner,
  in every field and at every scale and method:
  every unclamped composing answer has
  `candidate.x = caret.x` and
  `candidate.y = caret.y + caret.height` (`dy=19`).
  Example,
  Search at scale 1:
  `caret=614,26,1,19 candidate=614,45,306,33`;
  the same logical rectangles at scale 1.5 and 2.
  In the pictures the unfinished `ni hao`,
  drawn with the selection colours,
  stays visible above the candidate list;
  the candidate list hides none of the text being typed.
- The candidate follows the caret rectangle the player reports
  when the caret moves and away from the right edge:
  Search after resize `614,26` to `514,26` moves candidate
  `614,45` to `514,45`;
  the one-line template `432,275` to `359,275` moves candidate
  `432,294` to `359,294`;
  the three-line template `584,331` to `511,331` moves candidate
  `584,350` to `511,350`.
- Growing the composition moves nothing in the reported caret
  in Search (`caret` stays `614,26` from `ni` to `ni hao`)
  and widens the candidate (306 to 339 logical pixels in Pinyin,
  309 to 349 in Shuangpin).
  In the number field the caret moves left as the centred text grows:
  `989,106` for `ni`,
  `957,106` for `ni hao`,
  and the candidate follows it left until the right edge clamps it.
- Near the right edge the candidate moves left and stays inside the screen.
  In the number field at scale 1,
  `caret=996,106,1,19` with candidate `794,125,306,33`
  has its right edge at 1100;
  growing to `ni hao` gives `caret=957,106,1,19`
  and candidate `722,125,378,33`,
  right edge 1100.
  After the resize to 900 by 600:
  number field caret `757,106`,
  candidate `522,125,378,33`,
  right edge 900;
  at scales 1.5 and 2 the three-line template has caret `523,331`
  and candidate `496,350,404,33`,
  right edge 900.
  The old number-field fault of the candidate passing the window's right edge
  no longer happens;
  the nested session's placement clamping mended it.
- Near the lower edge the candidate is clamped too:
  no player field in these runs put it near the bottom
  (the lowest candidate bottom is 383 in the 1100 by 700 runs
  and in the 900 by 600 resize),
  while the tall GTK control's caret rectangle,
  whose height follows the entry (698),
  pushes the candidate to `9,667,339,33`,
  bottom 700,
  and after the resize to `9,567,348,33`,
  bottom 600.
- The caret rectangle is 1 logical pixel wide in every player field,
  and the candidate stands on the line below the caret (`dy=19`).
  The unfinished text is still drawn as a selection in Slint 1.19.1,
  not underlined (fault 1);
  the GTK control draws the same unfinished text underlined
  (`gtk-entry-fcitx-pinyin-scale-1-compose.png`).
- Space chose the first candidate
  (Search query became the committed text,
  then `No results for …`),
  digit 2 chose the second candidate where it committed,
  and Enter committed the raw letters;
  none of the three started a search by itself,
  played or paused a song,
  opened a result
  or closed the page:
  in every choosing run across the matrix and the launcher runs
  the route,
  the playing state
  and the current song are the same before and after,
  and only the field's committed text changed.
- Backspace took one letter from the unfinished text
  (`ni hao` to `ni ha`) in every field,
  never from committed text.
- While composing,
  `m` went into the unfinished text
  (`ni m`),
  Left moved the candidate choice inside fcitx,
  and Down changed neither the Search ring nor anything else;
  the playback mode,
  the playing state and the position
  are unchanged in every `single-keys` run.
- While composing,
  Search shows its empty-query state:
  the query is still empty,
  the headline still reads `Search your music`,
  and no results are listed.
  Only the committed text is searched,
  exactly as in the GTK entry,
  whose text is likewise
  unchanged while composing.
- In the song-change step a song was playing
  (`current_index` 1);
  clicking Next beside Search advanced it to 2
  while the unfinished `ni hao` stayed in the field untouched,
  in every run that took that step.

## The other launch methods

`launcher-pinyin` at scale 1 in light behaved as `fcitx-pinyin`
in Search and the one-line template,
and in the three-line template its second Escape left the composition
on the field,
unlike the first run's report that it returned to the Settings list.
`launcher-shuangpin` at scale 1 in light behaved as `fcitx-shuangpin`.

`fcitx-shuangpin` and `launcher-shuangpin` composed
(`nihao` typed as Shuangpin reads `ni ha o`)
and Space and Enter chose and committed as above.
Digit 2 timed out the script in Search and in the one-line template
(no commit within 15 seconds was recorded there)
at every scale and in both schemes,
while it committed in the three-line template and the number field.
No run played,
closed or opened anything on that key either.

`fcitx` with no profile name composed nothing:
the input method is the keyboard layout,
the typed letters reached the fields as ordinary text,
and every composing step timed out waiting for a preedit.
That is the documented shape of the option:
only the Pinyin and Shuangpin names write the private profile
with `ActiveByDefault=True`.
Use `fcitx-pinyin`,
`launcher-pinyin`,
`fcitx-shuangpin` or `launcher-shuangpin` to measure Chinese.

## The control: a GTK 4 entry

The same script against
`package/nested-wayland-session/cli/tests/fixtures/gtk4_entry.py`
with `fcitx-pinyin` at scale 1 in light:

- Compose,
  grow,
  Backspace,
  Space,
  digit and Enter behaved
  as in the player,
  including the same committed texts.
- The unfinished `ni hao` stands in the entry **underlined**
  (`gtk-entry-fcitx-pinyin-scale-1-compose.png`),
  where the player draws it with the selection colours.
- The caret rectangle GTK reports is the entry's whole height
  (`9,1,0,698`),
  so with the new placement the candidate window stands at the
  bottom of the screen,
  `9,667,339,33`,
  right where the screen clamps it
  (`gtk-entry-fcitx-pinyin-scale-1-compose.png`),
  and after the resize to 900 by 600
  `9,567,348,33`,
  bottom 600
  (`gtk-entry-fcitx-pinyin-scale-1-resize.png`).
  The candidate stays on screen,
  but the tall caret rectangle is not the text caret
  the way the player's 1-pixel rectangle is.
- First Escape hid the candidates and left the unfinished text
  and the entry's focus alone;
  there is no page for it to close.
- Resize kept the composition;
  the caret rectangle's height followed the window (698 to 598).

So the difference that is Slint's,
not fcitx's,
is fault 1
(no underline);
the candidate placement in the control follows GTK's
whole-height caret rectangle
and the session clamps it to the bottom edge,
and the player does better there because its caret rectangle is one line tall.

## Pictures

The decisive pictures stand beside this record in
`music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31-pictures/`,
with the `results-*.json` of every run
(fifteen runs,
including the control and the two launcher runs).
Named `<field>-<method>-scale-<scale>[-dark]-<step>.png`.

- Compose in Search at scale 1,
  candidate below the caret line,
  typed text visible above:
  `search-fcitx-pinyin-scale-1-compose.png`
- Compose in Search at scales 1.5 and 2:
  `search-fcitx-pinyin-scale-1.5-compose.png`,
  `search-fcitx-pinyin-scale-2-compose.png`
- Compose in Search in dark:
  `search-fcitx-pinyin-scale-1-dark-compose.png`
- Compose in Search with Shuangpin:
  `search-fcitx-shuangpin-scale-1-compose.png`
- After the first Escape in Search
  the candidates are gone and Search is still open:
  `search-fcitx-pinyin-scale-1-escape-first.png`
- Space committed `你好`-family text and Search answered
  `No results for "你哈"`:
  `search-fcitx-pinyin-scale-1-space.png`
- Compose in the one-line template:
  `template-one-line-fcitx-pinyin-scale-1-compose.png`
- Compose in the three-line template at scales 1,
  1.5 and 2,
  candidate below the third line and hiding no text:
  `template-several-lines-fcitx-pinyin-scale-1-compose.png`,
  `template-several-lines-fcitx-pinyin-scale-1.5-compose.png`,
  `template-several-lines-fcitx-pinyin-scale-2-compose.png`
- Compose in the three-line template in dark and with Shuangpin:
  `template-several-lines-fcitx-pinyin-scale-1-dark-compose.png`,
  `template-several-lines-fcitx-shuangpin-scale-1-dark-compose.png`
- The number field composing with the candidate clamped left
  at the right edge:
  `number-stepper-fcitx-pinyin-scale-1-compose.png`
- The number field after the resize to 900 by 600,
  candidate right edge at 900:
  `number-stepper-fcitx-pinyin-scale-1-resize.png`
- The number field after Space chose:
  the committed Chinese is gone,
  the cell shows its last valid number:
  `number-stepper-fcitx-pinyin-scale-1-space.png`
- The GTK control,
  unfinished text underlined,
  candidate clamped to the bottom edge before and after the resize:
  `gtk-entry-fcitx-pinyin-scale-1-compose.png`,
  `gtk-entry-fcitx-pinyin-scale-1-resize.png`
- Before and after the Search placeholder fix at scale 1,
  in light and dark,
  in `placeholder-during-composition/`,
  with the placeholder drawn behind `ni hao` before
  and gone after:
  `placeholder-during-composition/before/search-fcitx-pinyin-scale-1-compose.png`,
  `placeholder-during-composition/before/search-fcitx-pinyin-scale-1-dark-compose.png`,
  `placeholder-during-composition/after/search-fcitx-pinyin-scale-1-compose.png`,
  `placeholder-during-composition/after/search-fcitx-pinyin-scale-1-dark-compose.png`

## What is wrong, and whose it is to mend

1. **The unfinished text is not underlined in the player;
   it is drawn as a selection.**
   Evidence:
   the compose pictures (selection colours),
   and the input method's own text in the `ime` answers.
   Place:
   Slint 1.19.1,
   `i-slint-core`,
   `src/textlayout/sharedparley.rs`,
   `draw_text_input`'s `selection_range`
   (lines 477 to 481 take the preedit range as the selection range),
   with the preedit built in `src/items/text.rs`
   (`text_with_preedit`,
   `visual_representation`).
   The player only sets colours and fonts on its `TextInput`s.
   **Only Slint can mend this.**
   Slint's main branch already does:
   commit `f399d9c0ea` (2026-12-28,
   "TextInput:
   Underline the preedit instead of drawing it as a selection")
   adds a preedit underline,
   and the fork revision the Slint-main branch of the player pins
   (`0a499eeced`) contains it.
   Upgrading Slint mends it;
   nothing in the player can.
2. **The reported caret stays at the insertion point before the preedit
   while the unfinished text grows,
   so the candidate list does not follow the end of the text being typed.**
   Evidence:
   Search grow keeps `caret=614,26` from `ni` to `ni hao`
   while the candidate widens 306 to 339 logical pixels,
   and its left edge stays at the start of `ni hao`;
   the same happens in every field and scale
   (the three-line template keeps `caret=491,331`).
   Place:
   Slint 1.19.1,
   `i-slint-core`,
   `src/items/text.rs:2251` and `:2253` in `ime_properties`:
   it takes `self.cursor_position(&text)` (the committed text)
   and `self.cursor_rect(...)` without inserting the preedit,
   while `visual_representation` draws the cursor after the composition
   (`text_with_preedit`,
   `composition.end`).
   The player's `ui/search.slint:233` and
   `ui/template_editor.slint:486` only configure `TextInput`;
   the player makes no caret rectangle of its own.
   **Slint,
   not the player.**
   Slint's main branch was not rebuilt in this run;
   the first run's read of the pinned fork revision
   (`0a499eeced`) found the same caret rectangle shape.
3. **The three-line template's second Escape varies.**
   In some `fcitx-pinyin` runs the first Escape hid the candidates
   and the second changed nothing visible
   (focus stayed on the template field,
   composition still on,
   `enabled=yes`);
   at scales 1.5 and 2 this was the usual result,
   and one scale 2 light run moved focus to the Settings list
   while the composition stayed.
   At scale 1 in both light and dark full runs,
   and in the scale 1 repeat,
   the second Escape closed the field
   for the Settings list;
   with `fcitx-shuangpin` and `launcher-shuangpin` it also closed.
   Search took the same two presses to close,
   the one-line template and the number field took two presses
   to leave their field,
   keeping the old number where the field had one.
   No page closed early and nothing was committed by Escape
   in any run.
   Place:
   the Escape family in
   `src/keymap_bindings_table.rs`
   (`SettingsFocusList`,
   `Escape`,
   `Scope::SettingsField`)
   against the multi-line `TextInput`
   (`ui/template_editor.slint`,
   `single-line: false`).
   **Slint or fcitx**,
   by the variance across runs and launch methods;
   the player has no differing code path for the two templates,
   and the one-line template in the same event scope behaved.
4. **The number field's candidate window no longer runs past the
   window's right edge.**
   The first run's fault is mended by the merged session's placement:
   at scale 1 the number field candidate ends at 1100
   (`794,125,306,33` and `722,125,378,33`)
   and after the resize draws at `522,125,378,33`
   with right edge 900.
   The field's own behaviour is still its digits-only rule:
   `ui/number_stepper.slint:395` and `:411`
   refuse non-digits in `key-pressed` and `edited`
   restore the last valid text,
   which is why committed Chinese never stands in the cell.
5. **Plain `fcitx` (no profile) composes no Chinese.**
   By the nested session's documented design (see above),
   not a fault of the player or of Slint.
6. **The "Search music" placeholder was drawn behind unfinished letters in
   the Search field,
   fixed on this branch on 2026-12-31.**
   Evidence:
   the before compose pictures in
   `placeholder-during-composition/before/`
   show `Search music` behind `ni hao`
   while the `ime` answer has `preedit=ni hao`,
   `committed=` empty and the state has `search_query` empty;
   the after compose pictures in
   `placeholder-during-composition/after/`
   show only the unfinished letters.
   Place:
   `ui/search.slint:520` tested only `field.text == ""`,
   and unfinished letters stand in `TextInput.preedit-text`,
   not `field.text`.
   Slint 1.19.1's own `LineEdit` asks both
   (`i-slint-compiler` 1.19.1,
   `widgets/common/lineedit-base.slint:87`),
   and `TextInput` exposes `preedit-text` as an `out property`
   (`i-slint-compiler` 1.19.1,
   `builtin_elements.rs:2482`).
   **The player's to mend.**
   Fixed at `ab034690fc4`:
   the placeholder now tests
   `field.text == "" && field.preedit-text == ""`.
   A rendered window test in `src/ui_search_restyle_tests.rs`
   hands the field an `UpdateComposition` event like the winit backend's preedit
   (`i-slint-backend-winit` 1.19.1,
   `winitwindowadapter.rs:1672`)
   and counts the placeholder's `on-surface-variant` pixels in both schemes:
   it failed with 146 pixels before the change
   and passed with none after.
   The clear button,
   the status prompt and its live region,
   and the field's `accessible-value` stay keyed on committed `field.text`,
   which is right:
   Search searches only committed text,
   and the field's spoken value is the committed query.

Not faults,
recorded so they are not re-reported:
the candidate window standing below the caret's line
and hiding none of the unfinished text;
its left edge sitting at the insertion point while the preedit grows
(the Slint caret fault above);
Search ignoring the unfinished text (the `edited` callback
fires only on commits,
as GTK's `changed` does);
clicking another control while composing discarding the
unfinished text without committing it
(when the click takes the focus,
the composition is gone
and the committed text is unchanged,
in the player and in GTK alike);
and the song-change step's composition surviving
a Next click beside Search
(a song was playing and changed from index 1 to 2
with the unfinished text untouched).

## What was not measured

- Wrapping onto a second line inside the template field
  while composing,
  and scrolling the template page (its `Flickable`)
  while composing.
  Growing,
  resizing and the three-line template's own
  multi-line text were covered;
  a caret that lands on a wrapped continuation line was not.
- The narrow template page (route 3,
  below 600 px);
  the same `TextInput` component was measured wide.
- Moving the caret to the lower edge of a short player window:
  the scripted fields stayed in the upper part of the window,
  and the lower-edge clamp was seen in the GTK control.
- Changing the output scale *while* composing
  (the starts were at scales 1,
  1.5 and 2;
  resize while composing was measured).
- The Slint-main-branch build of the player
  (branch `build/music-player-desktop-app-on-slints-main-branch`,
  head `8073d899195` when the first run ended):
  not run.
  The first run's read of the fork checkout of revision `0a499eeced`
  (the revision that branch pins) found
  `draw_preedit_underline` in `internal/core/textlayout/sharedparley/draw.rs`
  and an underlined preedit in `draw_text_input`,
  which is fault 1 mended there;
  `ime_properties` in `internal/core/items/text.rs`
  still sends the same caret rectangle shape,
  so fault 2 is expected there too,
  unmeasured in this run.
- Shuangpin in the GTK control;
  the digit step there.

## For the decision record

Sentence for D220's follow-up,
for the coordinating session to record:
Chinese input in the Slint player works through fcitx at scales 1,
1.5
and 2 in every text field,
in light and dark,
with the candidate list below the caret line and clear of the typed text,
clamped inside the right and lower edges of the window;
space/digit/Enter choose without side effects,
Backspace edits the unfinished text,
Escape gives up the composition before it closes anything in one-line fields;
the remaining Slint-side faults to carry into the Freya comparison
are the unfinished text drawn as a selection instead of underlined
(fixed on Slint main)
and the caret rectangle staying at the insertion point before the preedit
instead of its end.
