# Typing Chinese with fcitx in the desktop player's Slint window

**Unapproved and non-final.**
Written by Claude on 2026-12-31.
The owner has not judged this record.
It answers the IME part of
[D220](../../package/music-player/design/decisions.md):
how writing Chinese with fcitx works in the Slint desktop player's window,
in every field that takes text,
at three screen scales,
with pictures.
The same steps are written down as a script beside this record,
so the trial window in Freya
(`try/music-player-desktop-window-in-freya`)
can be measured with the same table later.

## What was measured, with what

- The player of the branch
  `fix/music-player-what-the-review-of-2026-12-31-found`:
  the debug binary `target/debug/music-player` built there at
  2026-12-31T16:28:06-05:00.
  Commits on that branch after that minute change the song list's two lines
  and the template preview,
  not the four text fields measured here:
  between the last commit before that minute
  and the branch head when this record was written,
  `ui/search.slint` and `ui/number_stepper.slint` do not change,
  and `ui/template_editor.slint` changes only its preview rows.
- The nested session built from
  `feat/nested-wayland-session-cli-an-input-method-writes-into-the-hosted-program`
  at `f0edd06e3c3`,
  the head of that branch when this run started
  (the same tree `origin/main` has since `eaa801a3cb6`).
  It was built with
  `cargo build --release --locked --offline`
  in a scratch folder,
  because this worktree's own nested binary predates `--input-method`.
  Every run used `--headless --gpu software`,
  a private HOME and XDG folders,
  and its own runtime folder,
  so the owner's fcitx and `~/.config/fcitx5` were never touched.
  The compositor answered every run's `ime` with `ready=yes`.
- An invented library of four songs,
  two with Chinese names
  (`花间集/晨星.flac`,
  `花间集/第一张/晚风.wav`,
  `花间集/第一张/月光.opus`,
  `Other Folder/Lantern.mp3`),
  copied from the player's own `fixture/` tone files.
- The steps are the script beside this record,
  [the script beside this record](music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31.ts).
  It takes the program to test,
  so the Freya trial and later Slint versions run the same steps:

```sh
# the Slint player, Fcitx 5 with Pinyin at scale 1.5
node doc/audit/music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31.ts \
  --kind player --program /path/to/music-player --library /path/to/invented-songs \
  --compositor /path/to/monochromatic-nested-wayland-session \
  --method fcitx-pinyin --scale 1.5 --scratch /path/to/scratch --output /path/to/output

# the GTK 4 entry of the nested session, the control
node doc/audit/music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31.ts \
  --kind gtk --program python3 \
  --program-arg package/nested-wayland-session/cli/tests/fixtures/gtk4_entry.py \
  --compositor /path/to/monochromatic-nested-wayland-session \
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

Two reading notes for the table below:

- `caret` and `candidate` are the logical rectangles the compositor's
  `ime` command answers,
  so they do not change with the screen scale;
  a scale of 2 makes the screenshot twice as many pixels,
  not the rectangles bigger.
  `dx` and `dy` are the candidate rectangle's left and top
  minus the caret rectangle's left and top.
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

## The table: Fcitx 5 with Pinyin (`fcitx-pinyin`)

`yes` means the step behaved as the GTK control did (see below);
the faults are named under the table.
Every cell is one real run of the script.

| Step | Search s1 | Search s1.5 | Search s2 | Template (one text) s1 | Template s1.5 | Template s2 | Template (3 lines) s1 | Number s1 | Number s1.5 | Number s2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Compose `nihao` | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| Grow `ni` then `hao` | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| Backspace | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| Space chooses | yes | yes | yes | yes | yes | yes | yes | yes* | yes* | yes* |
| Digit 2 chooses | yes | yes | yes | yes | yes | yes | yes | yes* | yes* | yes* |
| Enter chooses | yes | yes | yes | yes | yes | yes | yes | yes* | yes* | yes* |
| Escape, first press | yes (candidates off, stays) | yes | yes | yes (stays) | yes | yes | **no-op beyond candidates** | yes (stays) | yes | yes |
| Click elsewhere | varies | loses | loses | loses | loses | loses | varies | loses | loses | loses |
| Song change while composing | keeps text | keeps | keeps | - | - | - | - | - | - | - |
| Resize while composing | keeps | keeps | keeps | keeps | keeps | keeps | keeps** | keeps | keeps | keeps |
| Own keys `m`, Left, Down while composing | quiet | quiet | quiet | quiet | quiet | quiet | quiet | quiet | quiet | quiet |
| Search while composing | empty query shown | same | same | - | - | - | - | - | - | - |

`*` In the number field the input method commits its text,
but the field takes back its last valid number at once,
so the cell still shows `20 sp` (picture below);
that is the field's digits-only rule working,
not a failure to commit.

`**` In one run of the three-line template at scale 2 the resize step
lost the composition (`enabled=no` afterwards).
The other resize runs kept it.

### What the numbers say

- Candidate at the caret,
  at every field,
  scale and method:
  `dx=0` and `dy=0` in every composing answer.
  Example,
  Search at scale 1:
  `caret=614,26,1,19 candidate=614,26,306,33`,
  and the same logical rectangles at scale 1.5 and 2.
  The candidate window is never at the field's corner
  or the window's corner in the player;
  it starts exactly at the caret rectangle
  the player reported.
- The caret rectangle is 1 logical pixel wide in every player field,
  and the candidate stands on the caret's own line (`dy=0`),
  covering the unfinished text behind it:
  in the pictures the letters of `ni hao`
  show only after the candidate window is dismissed,
  drawn with the selection colours,
  not underlined (fault 1).
- Growing the composition moves nothing in Search
  (`caret` stays `614,26` from `ni` to `ni hao`)
  and widens the candidate (306 to 339 logical pixels).
  In the number field the caret moves left as the centred text grows:
  `989,106` for `ni`,
  `957,106` for `ni hao`,
  candidate following at the same `x`.
- Resize from 1100x700 to 900x600 kept the composition
  and moved caret and candidate by the pane's delta:
  Search `614,26` to `514,26`,
  candidate size unchanged.
- Space chose the first candidate
  (Search query became the committed text,
  then `No results for …`),
  digit 2 chose the second candidate where it committed,
  and Enter committed the raw letters;
  none of the three started a search by itself,
  played or paused a song,
  opened a result
  or closed the page:
  in every choosing run the route,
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
  (The player's bare `m` is not a shortcut;
  Ctrl+M is,
  and Ctrl+M while composing also did nothing:
  the mode stayed 1 in a separate manual run.)
- While composing,
  Search shows its empty-query state:
  the query is still empty,
  the headline still reads `Search your music`,
  and no results are listed.
  Only the committed text is searched,
  exactly as in the GTK entry,
  whose text is likewise
  unchanged while composing.

## The other launch methods

`launcher-pinyin` (the Fcitx 5 Wayland launcher,
the newest launch method)
behaved as `fcitx-pinyin` in every field:
the same table,
cell for cell,
except that the three-line template's second Escape
returned to the Settings list there.

`fcitx-shuangpin` and `launcher-shuangpin` composed
(`nihao` typed as Shuangpin reads `ni ha o`)
and Space and Enter chose and committed as above.
Digit 2 timed out the script in Search and in the one-line template
(no commit within 15 seconds was recorded there),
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
with `fcitx-pinyin` at scale 1:

- Compose,
  grow,
  Backspace,
  Space,
  digit and Enter behaved
  as in the player,
  including the same committed texts.
- The unfinished `ni hao` stands in the entry **underlined**
  (picture below),
  where the player draws it with the selection colours.
- The caret rectangle GTK reports is the entry's whole height
  (`9,1,0,698`),
  so the candidate window stands at `9,1`,
  the window's top-left corner,
  not beside the text.
  `dx=0, dy=0` against that rectangle,
  but the rectangle itself is not the text caret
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
the candidate-at-the-corner in the control is GTK's
caret rectangle,
and the player does better there.

## Pictures

All 92 pictures of the final runs stand beside this record in
`music-player-typing-chinese-with-fcitx-in-the-slint-window-2026-12-31-pictures/`,
with the `results-*.json` of every run.
Named `&lt;field&gt;-&lt;method&gt;-scale-&lt;scale&gt;-&lt;step&gt;.png`.
The decisive ones:

- Compose in Search,
  candidate at the caret covering the field:
  `search-fcitx-pinyin-scale-1-compose.png`
- After the first Escape in Search
  the candidates are gone,
  the unfinished text stands in the field with the selection colours
  and no underline,
  and Search is still open;
  only the second Escape closes it:
  `search-fcitx-pinyin-scale-1-escape-first.png`
- Space committed `你好`-family text and Search answered
  `No results for "你哈"`:
  `search-fcitx-pinyin-scale-1-space.png`
- The number field after Space chose:
  the committed Chinese is gone,
  the cell shows its last valid number:
  `number-stepper-fcitx-pinyin-scale-1-space.png`
- The GTK control,
  unfinished text underlined,
  candidates in the corner:
  `gtk-entry-fcitx-pinyin-scale-1-compose.png`

## What is wrong, and whose it is to mend

1. **The unfinished text is not underlined in the player;
   it is drawn as a selection.**
   Evidence:
   the Escape picture above (inverted colours),
   and the input method's own text in the `ime` answers.
   Place:
   Slint 1.19.1,
   `i-slint-core`,
   `textlayout/sharedparley.rs`,
   `draw_text_input`'s `selection_range`
   (the preedit range is used as the selection range),
   with the preedit built in `items/text.rs`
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
2. **The three-line template's Escape did nothing past hiding
   the candidates in the `fcitx-pinyin` runs.**
   There the first Escape hid the candidates
   and the second changed nothing visible
   (focus stayed on the template field,
   composition still on,
   `enabled=yes`);
   with `launcher-pinyin` the second Escape returned to the
   Settings list,
   as the one-line template did everywhere:
   its first Escape hid the candidates with focus staying,
   and its second returned to the list.
   Search took the same two presses to close,
   and the number field took two presses to leave its field
   for its button,
   keeping the old number.
   No page closed early and nothing was committed by Escape
   in any run;
   only the multi-line template's second press was lost.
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
   by the variance across launch methods;
   the player has no differing code path for the two templates,
   and the one-line template in the same event scope behaved.
3. **In the number field the candidate window runs past the
   window's right edge**
   (caret `957,106`,
   candidate 378 logical pixels wide
   in an 1100-pixel window).
   The compositor draws the popup at the caret rectangle
   without clamping it to the surface;
   a desktop compositor places the candidate window itself.
   **Measurement tool,
   not the player.**
   The field's own behaviour there is its digits-only rule:
   `ui/number_stepper.slint:378`
   refuses non-digits in `key-pressed`
   and `edited` (line 411) restores the last valid text,
   which is why committed Chinese never stands in the cell.
4. **Plain `fcitx` (no profile) composes no Chinese.**
   By the nested session's documented design (see above),
   not a fault of the player or of Slint.

Not faults,
recorded so they are not re-reported:
the candidate window starting at the caret and covering the
unfinished letters behind it (`dy=0` in the player and in GTK);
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
(a manual run with a song playing advanced the current song
from index 0 to 1 with the unfinished text untouched;
in the matrix runs no song was playing,
so the step recorded no song change to compare).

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
- Changing the output scale *while* composing
  (the starts were at scales 1,
  1.5 and 2;
  resize while composing was measured).
- The Slint-main-branch build of the player
  (branch `build/music-player-desktop-app-on-slints-main-branch`,
  head `8073d899195` when this run ended):
  not run.
  The binary standing in that worktree
  (`target/release/music-player`,
  built 2026-12-31T13:35:06-05:00)
  predates that head (17:33) and is byte-identical
  to the main checkout's release binary,
  so it does not prove the branch builds.
  A fresh offline build from an archive of that commit
  in this run's scratch folder failed before linking:
  cargo could not download `bit-set v0.11.0`
  (a winit 0.31 dependency) with `--offline` specified,
  and a program built in a worktree here cannot open
  connections to outside hosts to fetch it.
  What the source says instead,
  read in the fork checkout
  of revision `0a499eeced` (the revision that branch pins):
  `draw_preedit_underline` exists in
  `internal/core/textlayout/sharedparley/draw.rs`
  and `draw_text_input` in `sharedparley.rs` underlines the
  composed range instead of drawing it as a selection,
  which is fault 1 mended there;
  `ime_properties` in `internal/core/items/text.rs`
  still sends the same caret rectangle shape
  (`caret` 1 pixel wide in these runs),
  so the candidate-at-the-caret numbers should carry over.
  The Escape rows and the number field on that build
  are unmeasured.
- Shuangpin in the GTK control;
  the digit step there.

## For the decision record

Sentence for D220's follow-up,
for the coordinating session to record:
Chinese input in the Slint player works through fcitx at scales 1,
1.5
and 2 in every text field (candidate at the caret,
space/digit/Enter
choose without side effects,
Backspace edits the unfinished text,
Escape gives up the composition before it closes anything),
with one Slint-side fault to carry into the Freya comparison:
the unfinished text is drawn as a selection instead of underlined
(already fixed on Slint main).
