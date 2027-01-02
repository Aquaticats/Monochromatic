# Settled decisions

## Project context (stated 2026-09-03)

**This is a product with users,
not a personal tool**.
The user:
"this isn't a one-person project.
If it was just for me,
I wouldn't have needed to support 3 desktop platforms."
Read every decision in this file in that light,
the library,
hardware and habits behind them are a design target,
not one person's setup.
Practical consequences that now apply to all future work:

- Audience (stated 2026-09-03):
   "People with big local music libraries."
   Big local libraries is the defining trait,
  not audiophiles,
   not DJs,
   not people who want a media-library app.
- **No "my library" reasoning**.
   ~1,000 folders is a representative scale,
   not the scale.
   Surfaces must hold up at 50 folders and at 20,000;
   a filter (D17) does,
   a list does not.
- **Folder names are not Latin-only**.
   The 27-cell A to Z + # rail assumes they are.
  Japanese,
   Cyrillic and Greek names all bucket into "#" today,
   which is wrong for users whose whole library is in one of them.
   Open question.
- **Single-theme,
   true-black (B1) was chosen for one person's OLED**.
   It may still be right,
   but it is now a product decision affecting people on LCD panels and people
  who need a light theme for contrast reasons.
   Flagged,
   not reopened.
- **Defaults matter more than affordances**.
   D11's three switches were sized for one person who knows what they do;
   each default is now a decision about strangers.
- **Accessibility is not optional**.
   Screen-reader labels,
   focus order and reduced motion have never been designed and are not covered by "MD3 gives it for free."

An entry in this file was decided by the user,
in most cases by choosing between built candidates,
unless a tag says otherwise.
The tag "This is **written by Claude**" marks what Claude decided,
and the tag "This is **written by an agent**" marks what an agent decided where no record says which model it was:
an entry when the tag stands under its heading,
or the part that follows it.
The user can overrule either at any time.
Each has the decision,
why it was chosen,
what was rejected,
and enough implementation detail to rebuild it.
Do not re-open these without being asked.

---

## A. Platform and design system

### A1. Material Design 3 is the shared spec, on both platforms

#### Why

Compose gives MD3 for free on Android,
theme,
motion,
touch targets,
dynamic colour.
Adopting anything else means hand-porting a system to Android as well as to desktop.
MD3 is also a complete system:
every state,
disabled variant and focus ring is already specified,
which an in-house system would have to invent.

#### Rejected

Adobe Spectrum 2 (deliberately supplies platform-specific variants,
the opposite of one identity,
and is Adobe brand identity,
not a neutral system);
Fluent 2;
a "pro audio tool" aesthetic;
a bespoke in-house system.
The user’s own argument killed the in-house option:
every state would have to be designed and maintained by hand.

### A2. MD3 baseline, not MD3 Expressive

#### Why

Expressive’s asymmetric radii,
heavier type and larger controls spend vertical space on personality that a dense track list cannot afford.

#### Note

Both are free in Compose;
the other identities explored were not.

### A3. One visual identity across Android, macOS, Windows and Linux
No per-platform look.
Both platforms follow the **OS accent colour** where one is exposed (Android dynamic colour;
desktop system accent),
the user pointed out that desktops expose an accent too,
so this is not an Android-only feature.

### A4. Desktop toolkit = Slint (settled 2026-09-03)
The hand-porting cost of MD3 components to Slint was accepted explicitly.
Consequence:
every component used on desktop must be portable by hand,
prefer the small set already in use (outlined segmented button,
icon button,
slider,
list row,
snackbar/toast,
menu) over reaching for more of the MD3 catalogue.
A3 (one identity) and C1 (48dp targets on desktop) still hold,
and the desktop build owns its own scrollbar (D22).

---

## B. Theme and colour

### B1. Theme follows the OS; dark is true black: standing rule (revised 2026-09-04)
The app follows the system light/dark setting by default.
The Appearance switch can invert that preference while keeping it live.
**The dark scheme's background is #000
and this is a standing rule,
not a preference**,
the user,
when it was re-offered as a question:
"true black is a standing rule!"
It is never to be re-asked.

**Where the bound MD3 design system conflicts,
MD3 loses**.
MD3's dark `surface` role is neutral6 (#141218) with a five-step container ramp above it;
this project overrides those roles rather than the rule.
Everything else in the dark scheme,
the primary,
secondary-container,
outline and on-surface roles,
comes from MD3 unchanged.
A light scheme is therefore now required,
MD3 supplies one,
but this project has never drawn a single light surface,
so the light side of every component (outlines carrying separation on black do not translate) is unbuilt work.
The original entry,
which was argued from one person's OLED,
follows:

### B1 (superseded). A single theme: MD3 dark, true black

#### Why

OLED.
The user raised true black as a constraint that had not been asked about.
There is **no light theme**:
one theme only.

### B2. True-black surface ladder
MD3’s dark surface levels are remapped so the base is pure black,
and **outlines carry the separation that lightness normally provides**:
```text
surface            #000000
surface container  #0A0A0D   (bars, grouped cards)
                   #121216   (hairline dividers inside groups)
container high     #1A1A1F   (icon buttons, menus)
container highest  #22222A   (inactive slider track)
```

### B3. Palette in use
```text
on-surface              #E6E0E9   primary text
on-surface-variant      #CAC4D0   secondary text, icons
outline                 #938F99   1px outlines (verified; older candidates use #6F6A78)
divider (strong)        #26262E
divider (inside group)  #121216
primary                 #D0BCFF   play button fill, active slider track, accents
on-primary              #381E72   icon inside the play button
secondary-container     #4A4458   selected segment / selected mode
on-secondary-container  #E8DEF8   text on the selected segment (verified; older candidates use #EADDFF)
row selected            #332F3F   superseded by D42: current row uses generated surfaceContainerLow
error                   #F2B8B5   error text/icons (verified; older candidates use #FFB4AB)
error dim               #F2B8B5   error supporting text
error surface           #2A1416   error row/bar background
error surface line      #4E2A2C
muted                   #8E8894   annotations (6.10:1 on black — passes AA)
disabled                #5A5561   track numbers, inert glyphs
```

#### Accuracy caveat

These are MD3 baseline dark values as applied in the candidates.
They resolve in the spec through `md-ref-palette`,
which has not been read directly.
One likely correction:
MD3’s `on-secondary-container` in the baseline dark scheme is **#E8DEF8** (secondary90);
**#EADDFF** is primary90.
Verify against the palette file
before treating these hexes as canonical.
Also note that with dynamic/OS accent colour
(A3) these hexes are only the fallback scheme.

### B4. Contrast rule
Annotation and secondary text must pass AA on pure black.
#8E8894 was chosen for this reason after a contrast failure was flagged;
do not go lighter-dark than it for text.

---

## C. Density, targets and type

### C1. 48dp minimum touch target everywhere, including desktop

#### Why

It is a hard Android constraint,
and parity is the goal.
The user accepted the desktop density cost explicitly.

### C2. Track rows are two-line, 72dp
Per the MD3 list spec (one-line 56,
two-line 72,
three-line 88).
Line one is the track title;
line two is `duration · true-peak` (e.g.
`4:35 · −1.2 dBTP`),
tabular numerals.
Note added 2026-10-06:
line two is now what the supporting-line template yields (D81),
and its default is `$tf(mi(len), m:ss)$ $mi(peak)$`,
which reads `4:35 −1.2 dBTP` without the dot (D93).

#### Rejected

Single-line rows (rows-a) and a columnar table layout (rows-b).

### C3. One spacing scale for both platforms
No separate dense desktop scale.

### C4. Type
Roboto 400/500.
Sizes follow MD3 typescale roles (see md3-tokens.md):
body-large 16px
for row titles,
body-medium 14px,
body-small 12px for the supporting line,
label-large 14px/500 for buttons and segments.
Annotation labels use 11 to 12px with wide letter-spacing in a monospace face,
but note that in the candidates,
monospace is used only for **demo annotations**,
not for product UI.

---

## D. Components and behaviour

### D1. Mode control = adaptive outlined segmented button (revised 2026-09-08)
Keep every option as a connected Material-style radio segment with an outlined container,
48dp minimum target,
selected fill,
checkmark,
radio role,
and state behavior.
Use the fewest connected rows whose complete labels fit:
one horizontal row first,
a connected 2×2 block second,
then four connected vertical rows.
One-row cells use variable intrinsic widths because Compose `SegmentedButton` forces equal weights;
the 2×2
and vertical fallbacks retain real `SegmentedButton` elements.
Only outside corners round in multi-row arrangements;
internal edges remain shared.
Never add horizontal scrolling
or replace the control with plain radio rows or a single chip.

Visible labels are `Repeat`,
`In order`,
`Shuffle <currentSubDir>`,
and `Shuffle all`.
Replace `<currentSubDir>` with the active subdirectory name;
the current prototype therefore says `Shuffle Camellia`.
Cap one-row subdirectory content at the rendered width of `Camellia`,
which now decides only whether one row fits:
once a row is chosen the Shuffle segment takes the width the other three leave
(D136).
In the 2×2 block and the one-per-row arrangement the folder name uses the cell's whole label width
(D135).
A name wider than the room its segment has uses a middle ellipsis in the name only;
the `Shuffle` prefix remains complete.
D135 and D136 amend that cap (2026-12-02):
in the 2×2 and one-per-row arrangements the name may use the cell's whole label width,
and in a one-row control that has a row of its own the label takes the width the other three segments leave,
while one row is still chosen only when that label holds the `Camellia` width.
The shared transport line keeps the cap as written here.
Accessibility descriptions retain the full subdirectory name and expand only where that adds meaning:
`Repeat track`,
`Play in order`,
`Shuffle Camellia`,
and `Shuffle all folders`.

#### Why

The user explicitly replaced the fixed one-row-to-four-row transition with one-to-two-to-four adaptive wrapping,
required the current subdirectory in the Shuffle label,
and accepted the final strict-12dp scale review on 2026-09-08.
The D1 connected-group note is history.
The archive source is `components/segmented-buttons/` under the user-supplied `m3.material.io` archive;
this multi-row arrangement is an explicit product decision rather than baseline Material wrapping behavior.

#### Verified

Installed Android Settings exposes 85%,
100%,
115%,
130%,
150%,
180%,
and 200%.
Native captures use one content-sized row at 85%,
2×2 at 100%,
115%,
and 130%,
then four rows at 150%,
180%,
and 200%.
Every segment keeps at least 12dp horizontal content padding;
the control adds rows instead of crossing that floor.
All targets retain a 48dp minimum.
A long-name probe renders `Shuffle Extr…ory` for
`ExtraordinarilyLongDirectory` while exposing the unshortened name in semantics.

### D1 (superseded). Mode control = connected button group (candidate mode-d)
Four options:
**Repeat / In order / Shuffle folder / Shuffle all**.

#### Why this component

M3 marks the segmented button as no longer recommended and directs you to the connected button group.
Verified token values:
```text
container-height        56px   (medium size)
between-space            2px
container shape          corner-full  (pill outer ends)
inner-corner             8px   (corner-small)
selected inner-corner    50%
pressed inner-corner     4px   (corner-extra-small)
```
It **wraps to a grid on narrow screens**,
and when it wraps only the four outer corners round,
the block keeps flush sides.
This wrapping behaviour was specified by the user
via uploads/segmented buttons.png.

#### Rejected

Detached pills (mode-a/mode-b:
read as four unrelated buttons);
the outlined segmented button (mode-c),
kept as the fallback if the connected group proves impractical,
and it is the one that matches the user’s reference image exactly.

### D2. The mode control also defines end-of-folder behaviour
**In order** = play to the end of the folder and stop.
**Shuffle all** = cross folder boundaries.
**Repeat** = repeat.
There is no separate end-of-folder setting and no "continue into the next folder?"
prompt.
Candidates o6-a and o6-b explored this as a separate question and are moot.

### D3. Folder picker = A to Z jump strip over a flat name-sorted grid
~1,000 artist folders,
flat (no nesting in the picker),
sorted by name.
A 27-cell strip (A to Z plus #) jumps within it.
Cells and folder rows are **wrapped 48dp targets**,
not a single narrow column.

#### Rejected

A thin iOS-style fast-scroller (too small for the 48dp rule);
letter section headers alone (picker-a);
a persistent sidebar (picker-c).
Note the Android fast-scroller drag-bubble idiom was discussed as a possible addition,
a large bubble showing the current letter while dragging,
but was not settled.

### D4. Open shares the Folders app-bar line (revised 2026-09-04)
`Open` changes the directory.
It is a visible Material text-button action with the folder-open icon on the left pane's `Folders` app bar.
There is no separate current-folder control on the left.
The right-pane `Camellia` app-bar title and the selected folder target already communicate current-folder identity.

#### Why

Session restore makes Open a mid-session action,
so it does not need a separate high-emphasis row.
Removing the duplicate current-folder control gives the picker more vertical space while Open remains one tap away.

#### Rejected

Open in the overflow menu next to Settings (o1-b);
a lone current-folder chip;
a second `Camellia` button above the picker.

### D5. Subfolders are headers inside one flat list: not a layer (confirmed on desc-d, 2026-09-03)
A folder containing subfolders shows **one flat list**:
its own tracks first,
then each subfolder as a **header row** (name + count) followed by that subfolder's tracks.
Subfolders "don't create another layer of interaction" (user's words),
nothing to enter or leave,
no breadcrumb,
no Up.
Candidate desc-d shows it.

#### Rejected

Drill-in navigation with breadcrumb and Up (sub-b,
desc-a);
subfolders
as tappable rows above the tracks (sub-a as first read,
desc-b,
desc-c).

### D6. In order plays the parent's tracks first, then subfolders in name order
Confirmed 2026-09-03 ("Tracks first",
not interleaved by name).
Because of D5 the "does the list follow?"
question dissolves:
playback walks down the flat list and the highlight follows.
Deck subtitle counts across the whole folder ("6 of 10").

### D7. Track context menu = candidate ctx-b
Seven items in three groups,
headed by the track name:
```text
Play
Start shuffle from here
—
File details            (with the dB value shown inline, e.g. −0.8 dBTP)
Re-analyse true peak
—
Show in file manager
Copy filename
Move to trash           (destructive, error colour)
```

#### Rejected

A four-item minimal menu (ctx-a).

### D8. Move to trash = delete immediately, offer Undo (revised 2026-09-03)
No confirmation dialog.
Undo is a **compact toast,
not a full-width snackbar**,
the Todoist model:
a small dark pill floating over the list near the bottom edge,
content width,
"Moved to trash · Undo",
auto-dismissing after a few seconds.
It does not span the window and does not push anything.
Collision with the error bar is now settled by D29.

Amended 2026-12-04 by the owner's answer of 2026-12-04T05:04:11-05:00
("Inverse colours (Recommended)"):
the Undo and notice pill takes the theme's inverse surface colour,
which is what Material 3's own snackbar uses:
a dark pill in light mode and a light pill in dark mode,
so it stands out against the list in both.
Its text takes the inverse on-surface colour and its Undo action the inverse primary colour,
the roles Material 3's snackbar pairs with that container
(this record's reading of "what Material 3's own snackbar uses").
Until then no record named the pill's colour,
and both apps drew it in the raised surface colour:
`#E8E7EE` on the white list in light mode (contrast 1.23:1) and `#1E1F25` on the black list in dark mode (1.28:1),
so its edge barely showed.
The options put beside it were a pill dark in both modes,
which would have left dark mode as faint as before,
and keeping the raised surface colour.
The two-line error message keeps its error container colours (D83);
the question covered the Undo and notice pill only.

Amended 2026-12-04 by the owner's answer of 2026-12-04T12:13:14-05:00
("Pause while in use (Recommended)"):
the Undo and notice pill's visible time stops while keyboard focus is inside the pill or the pointer is over it,
and starts again when focus and the pointer have both left;
on Android the visible time also follows the system accessibility timeout when the user has set a longer one,
the timeout Material 3's snackbar host asks the platform for (`AccessibilityManager.getRecommendedTimeoutMillis`).
This record reads "starts again" as the whole visible time starting over once focus and the pointer have both left,
so a user who leaves near the end still has the whole time to read the pill.
Until then both apps hid the pill after its own time whatever the user was doing,
so a keyboard user who tabbed to `Undo` could lose it while reaching for it:
the Android app after a fixed 4 seconds,
and the desktop app after a time its message's length sets (`visible_time_ms` in `desktop-app/src/ui_overlays_model.rs`),
8 to 15 seconds for an Undo message and 4 to 15 seconds for a notice.
Corrected 2026-12-04T14:34:29-05:00:
this sentence first said both apps used a fixed 4 seconds,
which held for the Android app only;
the round that built this amendment found it,
and the option "keeping the fixed 4 seconds" stays quoted as it was put to the owner.
The options put beside it were keeping a message with an action until it is dismissed,
which is Material 3's own default and drops the auto-dismiss this record asks for,
and keeping the fixed 4 seconds.
The two-line error message keeps its own timing (D83);
the question covered the Undo and notice pill only.

### D9. Missing files and renamed folders = candidate err-b

The layout-reserving error-bar presentation is superseded by D83.
Vanished-row removal,
count-collapsed failures and renamed-folder behavior remain applicable.
Historical accepted treatment:

The list stays clean:
a file that has vanished **drops out of the list**,
and a dismissible bar explains what happened.
When several files fail at once the bar **collapses to a count** rather than stacking one bar per file.
A folder renamed while playing changes nothing visible,
the open file keeps playing and the folder list refreshes on the next read.

#### Rejected

Errors in place (err-a),
where the dead row kept its position,
turned error-coloured and explained itself,
and the folder chip carried its own failure state.

### D10. Empty state = candidate empty-a
When nothing is open,
the screen explains the **first-run analysis up front**:
an hour at high CPU,
once,
pausable,
playback works throughout,
alongside a primary "Open a folder" button and Settings.

#### Why

There is room here and nothing to interrupt;
explaining it later means explaining it during.

#### Rejected

A bare empty state with one line in the bottom bar and detail behind a "Why?"
chip (empty-b).

### D11. Settings = candidate settings-a
Three flat switch rows,
and the pane says out loud that it is short:
```text
Strip common prefixes from filenames      ON
Resume where I left off                   ON
Analyse true peak in the background       OFF in the mock
```
"Strip common prefixes" shows `Another Xronixle` instead of
`かめりあ(Camellia) - Another Xronixle.flac` and is **on by default**.
"Resume where I left off" restores folder,
track and position,
**paused**.
"Analyse in the background" off means each track is measured just before it plays.

#### Rejected

Grouped cards with section headers and an analysis-status row
(settings-b).

D84 (2026-10-05) removes the third row:
analysis is automatic and non-optional,
so Settings has no analysis switch.
D85 removes the closing sentence that says the pane is short.
D86 (2026-10-05) removes the two remaining rows:
both behaviours are always on and are not settings.
Nothing of settings-a's content is left.

### D12. Analysis status lives nowhere after the first run
The user chose this explicitly:
once analysis is done it never needs to be seen again.
Consequence:
the "10,412 of 10,412 analysed" row from settings-b is gone,
and **Re-analyse on the track context menu is the only remaining entry point** (removed by D113,
2026-10-12).

### D13. The scan indicator is not permanent
It appears while analysing and leaves afterwards.
Final visual form unsettled
(scan-b and scan-d each show half of the intended behaviour).
One known defect worth remembering:
in scan-a the Pause button appears and disappears,
so that variant is not reflow-free;
scan-b was the only one that never changes size.

---

### D16. Unfolded screen: picker + transport left, tracks right (candidate unf-g → unf-h)
Chosen over transport-right (unf-f).
unf-h is the assembled version with D1 applied.

### D17. Folder picker = filter, never a list (candidate unf-f/unf-g)
The picker is one scrolling list of all folders now,
and a tap on a letter scrolls to its names;
see D125.
D206 replaced "scrolls on its own".

One-column letter rail (27 × 48dp,
scrolls on its own,
user asked for one column).
The rule the picker must obey:
cope with 1k folders,
never list 1k rows
(review-notes 5b).

Two hard NOs inside this,
both stated by the user and both violated since,
read them
before touching the picker:
1. **No sub-letter segmentation,
    in any form**.
    The CA / CH / CL to CO split is dead,
   "we don't really need this as tabs" killed the **segmentation**,
    not just its presentation as tabs.
    A rail accordion (pk-d) is the same idea wearing a different hat and is equally out.
2. No chip styling on the names:
   but the wrapped,
    several-per-line layout is fine and in fact required.
    "Chips are out,
    but only the chip-like styling.
    You can just … not style them like chips."
    So:
    no pill fill,
    no radius,
    no outline around a name;
    names are plain text at their natural width,
    several per line.
3. One item per row is out:
   in one column (pk-a,
    pk-c),
    in two (pk-b) or in three
   (pk-e,
    pk-f).
    It has been rejected at least four times:
    a letter holding 70 to 100 names makes the scroll absurdly long,
    which is the original failure
   (review-notes 5b).
    Several names per line is what keeps the extent short.

Settled presentation:
**D31**.

The navigation precedent the design weighed:
[MusicBee's library navigation elements](https://musicbee.fandom.com/wiki/Library_Navigation_Elements),
[Roon's folder browsing](https://blog.roonlabs.net/folder-browsing/) and
[foobar2000's Facets](https://www.foobar2000.org/components/view/foo_facets).

### D18. Transport block layout (revised 2026-09-04; volume row removed by D20)
Centred on the half's axis:
title and subtitle centred;
seek is a full-width Material slider row with elapsed and duration anchors;
previous,
pause,
and next are centred Material icon buttons with the recommended 8dp target spacing.
The one-row mode control hugs its content instead of stretching edge to edge.
D136 amends that (2026-12-02):
where the mode control has a row of its own,
the control spans the seek row and its outer edges line up with the elapsed and total time labels,
and only its Shuffle segment takes the width left.
The control keeps hugging its content where it shares a line with the transport buttons,
because the edge alignment cannot hold on a line that also holds those buttons.
For changes of playback mode,
prevent large movements or many elements moving together.
A small shift inside a button whose selection changed is welcome to keep its visible contents centered.
The D135 and D136 amendment records how this applies to the mode control.
The earlier left-hugging version was called "un-balanced."
The earlier 24dp button gaps and full-width segmented control
were replaced by the supplied Material component and target-spacing guidance.

### D14. Cover screen = full player (candidate cover-c); volume kept until D43 removed it
Chip + Open on top,
track list,
deck at the bottom for thumb reach,
volume inline,
mode group wrapped 2×2.

#### Rejected

Controls-only with the list behind a row
(cover-d).

### D15. The A to Z jump strip must NOT be a grid of boxed keys
The 9×3 grid of rounded cells (unf-a/unf-b/unf-c) "looks like a keyboard,
which doesn't fly."
The historical rail-with-bubble (`unf-d`) versus borderless-index (`unf-e`) comparison is not open:
D17 rejects their one-folder-per-row list model and selects the filtering picker,
with D31's wrapped plain names.
Retain these files as historical rejection evidence,
not candidate instructions for a new fast-scroller round.

## E. Foldable

### E1. Target device: Pixel 9 Pro Fold
See device-metrics.md for real dimensions.
The hinge is **vertical** in portrait.

### E2. Keep information off the fold connector (clarified 2026-09-23)
The user corrected their initial 10mm estimate to a **visible crease width of about 7.5mm for this design**.
At the panel's approximately 141.08mm active width,
this is about **110 physical px** of the 2076px inner display,
centered at x 1038:
approximately x `[983,1093)`px.
These are approximate physical bounds because the published 8-inch diagonal and the user's dent width are approximate.

Where information is arranged on opposing sides of the fold,
its clearance is **`max(min_padding, crease_width)`** after both terms are expressed in the
same physical coordinate system.
The user reconfirmed **`min_padding = 7.5mm` as a minimum total gap between opposing information** on 2026-09-26,
including on future devices whose physical crease is narrower than 7.5mm.
For a wider crease,
the physical crease width still governs.
This is one total left-to-right information gap,
not 7.5mm on each side and **not** a required empty surface gap between panes.
Text,
labels and other informative marks stay out;
backgrounds,
borders,
padding,
field/row containers and hit regions may span the center.
The former fixed 24dp player spacer and fixed 414dp pane geometry do not satisfy this rule.
D34 white and D41 black remain accepted player color treatments where those surfaces are used,
not a mandated 24dp blank stripe.

Do **not** store `crease_width` as a fixed dp value:
dp varies with Android display scaling while the physical dent does not.
The current AVD density of 390dpi would convert about 110px to about 45dp,
but that is only a runtime conversion for this setting,
not the design constant.
The AVD's zero-width hinge sensor area describes emulated occlusion,
not the user's visible 7.5mm dent.
No other page is required to become two panes.

Here "content" means **information the user must perceive**:
keep readable text,
result data,
labels and other meaning-bearing marks visibly clear of the crease itself.
A continuous page or input surface,
row background,
divider
or interaction region may cross the centre.
A hit region crossing it does not by itself violate E2.
Do not infer a fixed 24dp text exclusion from the player's spacer,
force every surface to its black/white colors,
or strand a Search query and results in different halves to clear the crease.
Judge information placement against the physical crease band in native panel-pixel captures,
then convert only the current layout's coordinates to dp for Compose.
I initially read the user's YouTube timestamp/title observation as praise;
that was wrong.
The captured characters approach the center closely enough to fall within the approximate 7.5mm band,
so YouTube is a **negative near-crease example** for this player's text placement.
Android's system-owned bars are outside this app-content requirement.
The earlier "no app-owned paint or hit region" version of E2 was an erroneous interpretation and is withdrawn.

The numeric floor was selected only after a debug-only Compose comparison showed the player with Search closed,
empty Search and results for P7.5,
P14 and P20 on the disposable Pixel 9 Pro Fold.
The earlier measurement-bar form,
Search-only comparison and gray-strip player prototype were rejected as
incomplete or as applying the floor to surfaces.
P14 and P20 were not selected as hard floors;
the decision does not prohibit naturally wider information spacing.
The accepted player browser,
full deck,
right-side Search layout and track-row surfaces remain structurally intact.
The captured 200% keyboard-closed node-box projections support this visual choice but do not certify every glyph's ink,
long names,
other display settings or keyboard-open fit.
The evidence is in `evidence/crease-floor-native-comparison.md`.
No production Search implementation was authorized.

### E3. Tabletop posture = candidate tabletop-c
The user’s own proposal,
and better than either option offered:
the **track list stays continuous** and only the row that would fall in the crease moves out of it.

#### Platform note

Compose can detect tabletop posture;
desktop toolkits cannot,
so this behaviour is Android-only by nature.

#### Rejected

Splitting the screen into list-above / controls-below at the hinge
(tabletop-a),
and a posture-agnostic layout (tabletop-b).
Amended 2026-12-03 by the human.
Asked after a first build hid the text of the row on the hinge instead of moving the row,
the human answered "Row hops the hinge,
but only the edge of text avoids hinge",
and chose "All text keeps off the hinge" over the track list only.
So in tabletop posture a row hops past the hinge only when its text would touch the hinge band,
and the clearance is measured from the text's edges:
the row's box,
fill,
state layers and ring may still cross the hinge (D130).
The row hops whole,
its box,
fill,
ring and tap target with its text,
and the rows after it follow it,
so the list stays continuous with an empty strip at the hinge;
the option the human chose said so,
and named its cost:
while scrolling,
the rows past the hinge pause and then jump.
(Clarified by the session on 2026-12-03,
after a round read the earlier wording as moving only the drawn text,
which left a text over its neighbour's row and away from its own tap target.)
Asked on 2026-12-03 for the tabletop captures,
the human answered "Build E3,
then capture".
Built on Android in `20710fb077` (2026-12-03):
the strip is as tall as the gap from the band's bottom edge to the crossing row's highest text,
and the deck moves its groups whole.
Measured on the Fold's inner display (390 dpi,
band 110 px):
while scrolling,
a crossing one-line row holds for one row pitch (117 px of scroll),
then jumps 169 px (the band plus its text);
a row with a supporting line holds 175 px and jumps 213 px.
No emulator frame of this rule existed at the merge;
the README gallery's tabletop capture is its visual check.
`831cb36203` (2026-12-03) carries the band to every destination
(it had reached only the player screen) and applies the same rule to Search results and status,
Settings and its template editor,
Licenses,
the first-run pane,
the track menu popup and the feedback overlay;
the top bars stay above the band and do not hop.
Measured on the emulator's half-opened Fold,
whole 2152 by 2076 display:
no text pixel inside the widened band (rows 982 to 1094) in the track list,
folder grid,
rail,
Search results,
Settings,
template editor,
track menu and first-run frames,
with the empty strip visible wherever a row crossed
(`package/music-player/android-app/tabletop-hinge-band-frames-2026-12-03.md`).
The same holds for every text the hinge crosses:
the track list,
the folder grid,
the alphabet rail and the player deck.
The band is the platform's fold bounds widened to D110's 7.5 mm floor (110 px on the Fold's inner display),
because the platform reports the half-opened hinge as a line of no height:
adopted from the first build,
open to the human's veto.
The human answered at 2026-12-03T21:00:36-05:00 through the question tool:
"Keep 7.5 mm" for the band,
and "Keep all four" for the smaller choices asked with it,
two of which are E3's:
the top bars stay above the hinge and never hop,
and a folder-grid cell that the hinge crosses moves whole.

---

## F. Input

### F1. Keyboard map: draft only (candidate keys-a), superseded by D102
Not reviewed by the user;
the map the human accepted in D102 replaces it.
Current draft:
```text
Space        play / pause
Ctrl ←/→     previous / next track
←/→          seek ±5s
↑/↓          volume
Ctrl F       RESERVED for a future search (D25)
Ctrl O       open the folder picker (D25)
Ctrl L       jump to the playing track
Ctrl M       cycle end-of-track mode
any letter   type-to-jump in the folder grid
Ctrl ,       settings
```
Media keys are expected to work on both platforms (MPRIS on Linux,
media session on Android).
D82 accepts Android's standard media notification presentation,
with no custom notification design round.

---

## G. Round 4 decisions (2026-09-03)

### D19. No album art, permanently
Art-free utility is now an explicit decision,
not an accident of the work so far.
No artwork in the deck,
in track rows,
on the cover screen,
or in the picker.
The fork between "art-free utility" and "art-led moody" is closed in favour of the former,
so row treatment,
deck and visual system stay as built.
Do not propose artwork again.

### D20. Volume = icon button + vertical popover slider, everywhere: superseded in-app by D43
The YouTube model,
chosen over the inline full-width slider row.
Spec:
a 48dp icon button in the transport block;
tapping/clicking it opens a vertical slider popover anchored to the button (MD3 menu surface,
`surface container high` #1A1A1F,
elevation level 2,
corner-extra-small container,
44px slider handle on a 16px track per md3-tokens.md).
Same on Android and desktop;
on desktop the popover also takes ↑/↓ and scroll.
**Revises D18**:
the transport block loses its volume row,
which frees a full row of vertical space in both the unfolded left half and the cover screen.
**Revises D14**,
the cover screen keeps volume,
but as the icon,
not the inline slider.

### D21. Command bar: global hotkey, configurable, off by default (superseded by D47)
A command bar exists.
Its hotkey can be registered globally (works when the app is not focused),
that setting is **off by default**,
and it is configurable.
Consequences to design:
a fourth Settings row (D11 said the pane is deliberately short,
it stays short at four),
plus the in-app binding,
which must not collide with F1's map.
Global hotkey registration differs per platform (Android has no equivalent;
on Linux/Wayland it is compositor-dependent),
check feasibility per platform before drawing the setting.

### D22. Scrollbars: desktop bar always visible; the letter rail has none
Touch input keeps Material's non-interactive fading 4dp bar.
Pointer input gets the same bar **always visible and draggable**,
with a 12dp grab zone,
it does not fade.
Chosen by last input,
never the OS-native scrollbar.
The letter rail (D17) shows **no scrollbar at all** on either input,
because its 27 cells are self-describing.
Closes the two open sub-points on the scroll-a spec.

Amended by D125 (2026-10-14):
the desktop folder names list shows no scrollbar on either input either.
The track list,
Search,
Settings and the template editor keep the bars described here.

### D23. The picker shows no folder counts
The picker is one scrolling list now (D125);
that it shows no counts stands.

No library total ("1,043 folders") and no per-letter count.
The picker is a filter
(D17),
and a count is a list affordance,
it implies a length the user is not meant to care about.
Removes the header count from unf-h and the count beside the letter.

### D24. Track order within a folder = tag track number, filename as fallback
Where files carry a track-number tag,
that is the order and that is the number shown in the row.
Where the tag is missing,
the folder falls back to filename order.
Mixed folders sort tagged tracks first by number,
then untagged by filename.
Folder order everywhere else stays name order.

### D25. Ctrl+F is reserved for a future search; Ctrl+O opens the folder picker
Reverses F1's draft,
which had Ctrl+F opening the picker on the grounds that there is no search.
Search is now expected to arrive later and keeps its idiomatic binding.
Ctrl+O,
previously "open a directory",
opens the **picker**;
the map is to be aligned with IntelliJ IDEA conventions generally,
which needs one pass over the whole list
(open-questions #6) before F1 comes off draft.
Neither J/K nor Ctrl+arrows was ticked,
so next/previous stays as drafted (Ctrl+arrows) pending that pass.

### D26. Scan indicator = scan-F (candidate scan-ef, right frame)
A 56dp bar at the bottom edge:
"Analysing true peak · 412 of 1,218" plus a **fixed-width (100dp) Pause button that is always rendered**,
so nothing appears,
disappears or reflows mid-scan,
the defect that killed scan-a.
The bar itself appears
when analysis starts and leaves when it finishes (D13).

#### Rejected

scan-E,
a 2dp determinate line on the bottom edge with no text or control (too little for an hour-long operation);
scan-b;
scan-d.

### D27. First run opens the system music library and asks before analysing
If the platform exposes a designated music library,
Android MediaStore,
XDG `XDG_MUSIC_DIR` on Linux,
Music on macOS/Windows,
the app **opens it automatically on first launch**;
no empty state,
no "Open a folder" step.
Analysis does **not** start on its own.
The bottom edge asks once,
with four answers,
all 48dp:
```text
Scan once        analyse this library now, ask again next time
Always scan      analyse now and whenever a new library appears — no more asking
Dismiss once     don't analyse; ask again next launch
Dismiss forever  never ask; Re-analyse on the track menu is the only entry point (D12)
```
Candidate first-run-a shows all four states.
Until a library is analysed,
rows show duration only and the deck subtitle omits the dB value,
the absence is not an error
and is never explained in place.
Note this pushes against D10's empty state,
which now only applies when no system library exists or the user declined it.

D84 (2026-10-05) supersedes the ask-before-analysing prompt and its four answers:
true-peak analysis is automatic and non-optional.
Automatic opening of the system music library stands.

### D28. The picker rail adapts to the library's writing systems (revises D3, D17)
Only writing systems present in the library get a section in the rail:
Latin A to Z,
Japanese kana rows (+ 漢 for kanji),
Cyrillic,
Greek,
Hangul,
then #.
A Latin-only library shows no other section;
a Japanese-only library opens on kana.
Sections are separated by a hairline in the one-column rail.
This replaces the single "#" bucket
that every non-Latin name used to fall into.
`candidates/buckets.js` holds the model.

This decision covers the rail only.
Presentation of the names is D31.

### D29. Undo toast floats above the error bar, both visible (candidate toast-a)

D83 supersedes the error-bar owner and its layout reservation.
The remaining overlay requirements still apply:
content width,
left alignment,
16dp owner separation and no player-layout push.
Historical collision treatment:

Closes the collision.
The toast is content-width,
left-aligned,
48dp,
over the list,
16dp above whatever owns the bottom edge:
it lifts when the error bar (D9) is up and drops when the bar is dismissed.
It never pushes layout and never spans the window.

### D30. Design for ~1,000 folders; small and huge libraries degrade gracefully
~1k is the design scale.
A 30-folder library and a 20,000-folder library must not break,
but neither is drawn,
and neither gets special-cased UI for now.

### D31. Picker names = plain text, several per line: chosen (candidate pk-g, 2026-09-03)
Chosen over pk-h (14px with middot separators,
2.0 screens):
the 16px/24dp-gap version reads as a set of targets rather than as running text,
and the density gain was not worth it.
Selection marking uses **primary colour + a 2dp MD1-style indicator at the bottom edge of the whole 48dp target**,
never underlined label text and never a filled pill.
The indicator is spatial state chrome,
not link decoration.
The accepted extent is "2 to 2.5 screens per letter is not absurd",
which finally closes the scroll-length constraint that ran through six rejected candidates.
The presentation that satisfies every constraint in D17 at once:
```text
16px Roboto 400, on-surface #E6E0E9      plain text — no fill, no radius, no outline
several names per line, natural width    wrapping flex row, column-gap 24dp, row-gap 0
48dp minimum height per name             C1 target rule, met without a pill
nothing truncated                        names take the width they need
selected: primary + 500 + 2dp target-width indicator
          never text underline or filled pill
```
D207 replaced "nothing truncated":
a name takes two lines at most,
then an ellipsis.

This is the unf-f/g/h/i layout with the chip styling removed,
the layout was never the problem.
**Measured** extent at 418dp (not estimated,
review-notes #1):
names pack about 2.1 per line,
so C (72 names) is 35 lines / 2.2 screens and the worst letter,
S
(90 names),
is 41 lines / 2.5 screens,
against 4+ screens for one name per row.
pk-g reads these off the DOM and displays them,
so the claim can be re-checked at any width.
Rejected on the way here:
wrapped chips (unf-f/g/h/i,
the styling);
one name per row in one,
two or three columns (pk-a,
pk-b,
pk-c,
pk-e,
pk-f);
a rail accordion that re-introduced prefix ranges (pk-d).

### D32. The dark ramp is the project's own, measured down from black (candidate dark-b)
Chosen over 2a (MD3's own dark containers sitting above the #000 window),
because MD3's steps are warmer and start higher,
the panes read as grey cards floating on black,
which defeats the point of true black.
The ramp,
in place of MD3's dark `surface-container-*` roles:
```text
window / lowest      #000000     MD3 would be #0F0D13
low                  #0A0A0D     MD3 #1D1B20
container            #121216     MD3 #211F26
high                 #1A1A1F     MD3 #2B2930
highest              #22222A     MD3 #36343B
```
Five token values now diverge from the bound design system and are this project's to maintain;
everything else in the dark scheme (primary,
secondary-container,
outline,
on-surface) stays MD3's.
This is the concrete form of B1's "where MD3 and true black disagree,
the surface roles get overridden,
not the rule".

### D33. Only the surviving candidates get rebuilt on the design-system bundle
unf-j,
pk-g,
first-run-a,
toast-a and scan-ef,
plus everything built from now on.
The other ~60 candidates keep their hand-inlined values as history and are not touched.
Every rebuilt file **pins its scheme inline on its own root**:
the host sets `data-theme="dark"` on `<html>`,
and inheriting that silently inverts a light design
(review-notes 5g).

### D34. Light uses 1c with white pane spacers and a visible rail line
Use the `1c` tonal structure.
The vertical spacer between panes and the 16dp horizontal divider between the folder picker and transport are white.
The original 24dp vertical width does not establish safe placement of information across the user's 7.5mm crease.
E2 applies `max(min_padding, crease_width)` to informative material in physical space;
borders,
backgrounds and padding may cross.
D34 settles spacer color where
that surface is used,
not a mandatory blank width.
Keep the 1dp letter-rail boundary in dynamic `outlineVariant`;
keep pane and track-row outlines absent.
The user chose clarification option D2 and marked the horizontal divider in
`~/Pictures/Screenshots/Screenshot_20260904_191909.png` (outside this repository).

#### Why

White removes the two prominent gray bars while the thin rail boundary still
separates the letter targets from folder names.

#### Rejected

`1a`,
which uses another tonal hierarchy;
`1b`,
which outlines panes and rows;
a white rail line,
which disappears against adjacent white surfaces;
making all three separators white.

### D35. Light supporting text uses one neutral role (candidate dbtp-a)
Use one `onSurfaceVariant` supporting line for both duration and true peak.
Do not give the true-peak substring a stronger role or move it to a trailing column by default.

#### Why

Custom display templating is planned,
so users will be able to choose what the row displays and emphasizes.
The product default should remain neutral rather than hard-code true-peak emphasis.

#### Rejected

`3b`,
which strengthens true peak;
`3c`,
which creates a trailing true-peak column.

### D36. Current track uses a soft neutral container and bold title
D219 adds the bar on the row's left edge on Android,
and D218 says how the title turns bold.

Do not prefix tracks with interface-generated numbers.
Remove the play icon and its reserved leading slot from every row so titles retain the full list width.
Mark the current row with `surfaceContainerLow` plus a bold title,
and expose current state semantically.
This is matrix treatment T3.

#### Why

The user selected 3B.
The neutral container plus weight differentiates current
state through more than one visible channel without reducing title width or restoring the rejected saturated fill.

#### Rejected

Sequential UI ordinals;
saturated `primaryContainer` current-row fill;
play icon or reserved state column;
color-only or shape-only treatment;
T1,
T2,
and T4.

### D37. Transport uses tight spacing and outlined skip buttons
Use 8dp spacing between the existing playback groups and outlined styling for the
separate Previous and Next icon buttons.
Pause remains filled.
This is matrix choice 1B.

#### Why

The user explicitly chose 1B after reviewing all nine native candidates.

#### Rejected

The other eight spacing and skip-button combinations from the existing-screen refinement matrix.

### D38. Open uses a tonal button
Use the Material tonal button treatment for the existing folder `Open` action.
Retain both the folder icon and explicit `Open` label.
This is matrix treatment O2 and completes selection 3B with D36.

#### Why

The user selected 3B.
Tonal treatment increases prominence through container fill,
shape,
icon,
and label while remaining calmer than the filled primary action.

#### Rejected

Filled,
elevated,
and outlined Open treatments from this matrix.

### D39. Unfolded TalkBack traversal is pane by pane
Traverse the folder area first,
the playback deck second,
and the track pane last.
Keep the two left-pane regions contiguous before moving to the track pane.
This is accessibility treatment F1.

#### Why

The user selected F1.
It is predictable from spatial layout and avoids jumping between panes or placing playback before browsing context.

#### Rejected

F2 browse first,
which separates the two right-pane regions;
F3 playback first,
which front-loads controls before browsing context.

### D40. Current track uses structured TalkBack state speech
Announce `Current track. Another Xronixle. 4:35 · −1.2 dBTP. Button.` through a
state description while retaining structured visible descendants.
Do not repeat the title
or replace row semantics with one hand-composed sentence.
This is accessibility treatment S1.

#### Why

The user selected S1.
It removes the baseline duplicate title while preserving component structure and deriving speech from visible content.

#### Rejected

S2,
`Selected. Current track: Another Xronixle, 4:35, −1.2 dBTP. Button.`,
because its single hand-composed label duplicates visible strings in code.

### D41. Dark structural surfaces remain stable black
The folder canvas and navigation rail stay true black,
the playback deck stays the fixed `#0A0A0D` neutral,
and only component roles follow Android's generated dynamic color.
This is structural reach R1 from the native 2 × 3 dark matrix.

#### Why

The user selected R1.
Structural surfaces then read identically under every wallpaper,
color style,
and contrast setting while buttons,
chips,
seekbar,
and text still honor Android's resolved roles.
The true-black spacer and track canvas keep the screen identity.

#### Rejected

R2 generated rail and deck,
and R3 generated folder canvas,
rail,
and deck.
Both let uncontrolled wallpaper hue occupy structural surfaces and move the structural
contrast boundary with the palette.

### D42. The current row neutral follows Android surfaceContainerLow
The current track's soft neutral container resolves from Android's generated
`surfaceContainerLow` role per environment instead of a fixed hex,
keeping D36's soft container plus bold title with no icon,
ordinal,
or reserved column.
This is current-row source C2.

#### Why

The user selected C2,
overriding the C1 > C2 ranking.
The row then belongs to Android's generated container ramp under every wallpaper,
and the captured role evidence shows its text pairs meeting the recorded contrast minima in all six environments.
Combined with D41,
the accepted appearance is the captured `stable-dynamic` column:
fixed black structure carrying a generated current-row neutral.

#### Rejected

C1 fixed `#0A0A0D` current row,
which stays palette-independent but detaches the
row from the generated container ramp its surrounding text roles follow.

### D43. No in-app volume control (2026-09-17; a slider in Settings since D194)
The user removed the in-app volume control functionality.
No volume icon,
slider,
or popover remains on any in-app surface:
unfolded deck,
cover deck,
or desktop pane.
D20's icon plus popover treatment and D14's cover volume icon are superseded.
Volume adjustment belongs to the system:
hardware keys,
the system media session,
and whatever Android's standard notification presentation.
D82 removes the custom media-notification design round;
functional media-session integration remains separate.

#### Why

The user's instruction of 2026-09-17.
It removes a control the system already owns and frees a deck element on both Android surfaces.

#### Rejected

Keeping D20's icon button and popover in-app.

### D44. The cover deck takes its content height (2026-09-17)
The cover deck carries no 440dp height cap:
at 200% text the deck takes its content height and the track list absorbs the remainder.
The unfolded deck keeps its cap and internal scroll.

#### Why

User correction:
the 200% cover capture clipped the segmented mode group's bottom border mid-target.
On the single-pane cover a nested deck scroll hides control state,
while a shrinking list keeps every control visible.

#### Rejected

Keeping the 440dp cap on the cover,
which clips controls at 200% text.

### D45. Cover light surface = flat with hairlines at both seams (L3, 2026-09-17)
The cover light scheme uses one flat `surfaceContainerLowest` surface with
`outlineVariant` hairlines at the top-row and deck seams.

#### Why

The user selected L3.
L1's deck-seam hairline plus ramp can make a selected first track read as detached from the list,
because the current row's generated low container sits between two separation cues.
L3 keeps every row on one surface and separates structure only at the seams.

#### Rejected

L1 ramp with a deck-seam hairline,
and L2 pure ramp without hairlines.

### D46. Cover picker opened state = P4, temporary pre-1.x decision (2026-09-23)
D104 (2026-10-10) later adds the upward caret while open,
drops the pre-1.x revisit and defers further improvement to another major version.

Use P4 as the current design baseline for the folded cover screen:
the app-bar folder title
and caret open the picker in the list slot,
leaving the deck visible.
This is explicitly a **temporary pre-1.x decision**,
not final acceptance of the picker interaction or a production implementation authorization.
The user chose P4 while believing a better solution exists;
keep a dedicated improvement question open before 1.x rather than representing P4 as the ideal solution.

#### Why

P4 is the user's selected working variant from the P1 to P4 native comparison.
The form's P4 evidence covers dark at 100% text;
its dark 200%,
L3 light 100%,
and L3 light 200% states were not captured.
The dark 200% and L3 light 100% captures depict P2;
no L3 light 200% picker capture exists.
Check the selected variant in those states before claiming corresponding visual coverage;
validate focus and return behavior through native interaction,
not screenshots alone.
The comparison's recommendation was P2;
the user's P4 selection takes precedence.

#### Post-decision visual check (2026-09-23)

Native folded captures now cover P4 in dark at 200% and L3 light at 100% and 200%
(`questions/render/cover-round-cover-picker-p4-s200.png` and `cover-round-cover-picker-p4-light-s{100,200}.png`,
with matching XML).
All three are opaque 1080 × 2424px cover rasters.
The 200% mode group's final target ends at y=2326 of 2424,
with its bottom border visible above the navigation bar.
L3's top-row and deck hairlines remain separate from the selected folder indicator.
These are visual checks of the opened state.
A separate debug-only interactive P4 study on the folded cover at 200% verified closed to open via the title,
open to closed via the title and Android Back,
and dismissal by selecting the current folder.
Keyboard activation and Back preserved input focus on the trigger;
touch dismissal left it unfocused in touch mode.
`questions/evidence/cover-round-cover-picker-p4-interaction.json` links the native hierarchies.
TalkBack accessibility focus was not measured.
D46 remains provisional.

#### Not selected for the temporary baseline

P1 and P3 use a floating panel;
P2 uses the MD3 outlined text-field trigger with the in-slot picker.
These are comparison alternatives,
not permanent prohibitions on exploring a better pre-1.x solution.

### D47. Search button opens a separate search page (2026-09-23)
The user rejected every I/G/R command-bar candidate and directed the design to a
**separate search page opened by a Search button**.
Do not restyle a command palette
or offer a docked/floating command bar as another option in this round.
Show the button in the player context,
then a coherent Search destination with its own identity,
query entry,
results and Back path.
"Separate page" names the navigation/interaction destination,
**not** a requirement to occupy the whole unfolded display.
The user explicitly allows a one-half Search screen as one possible layout;
other layouts remain open.
This is a design-only direction,
not an authorization for production implementation.

#### Supersession

D21's user-facing command-bar surface is superseded by this page.
Its configurable global hotkey and extra Settings row applied to that command bar;
do not transfer them to Search or silently keep them as settled page requirements.
Whether a global invocation exists for the new page is open if the user raises it.
D25's reservation of Ctrl+F for future search and Ctrl+O for the folder picker remains,
but the full keyboard map is still a separate unfinished round.

#### Still open

Search targets,
result actions/ranking,
the search button's exact placement on each platform,
and page empty/error behavior need visual and interaction evidence.
These details are not determined merely by choosing a page.

### D48. One integrated top bar on the Search page (2026-09-23)
The user corrected the first Search-page prototype:
it had a separate "Search" app bar and query bar.
Merge Back,
query input,
and Clear into **one page-level search header**,
with results directly beneath it.
The Search region must not stack a player header above the query or add another in-app title strip.
Context outside a bounded Search region may remain visible if a candidate uses only part of the unfolded display;
that layout is permitted,
not selected.
A baseline M3 full-content Search header (72dp with a divider) supplies the visual anatomy.
The player continues to expose a distinct Search button that opens the page
(D47).
This is a design decision,
not a production implementation instruction.

### D49. Pixel 9 Pro Fold is the visual source for every platform (2026-09-23)
The user corrected the desktop Search-page round:
all visual decisions follow the Pixel 9 Pro Fold's **folded cover** and **unfolded inner** screens.
The cover is 1080 × 2424 physical px,
and the inner panel is 2076 × 2152 physical px.
The original cover estimate of about 411 × 923dp was derived from published pixel density,
not device configuration.
Direct AVD probing reports 390dpi on both panels,
making its captured cover about 443 × 994dp and its inner display about 852 × 883dp;
see `device-metrics.md`.
This corrects the review scale,
not the user's physical-panel choice.
Desktop inherits those treatments even where that is less optimal for a desktop window.
Do not substitute 360 × 640,
480 × 600,
or 1100 × 640 desktop mock windows as visual decision targets.
The unfolded centre connector keeps **informational material** clear under clarified E2;
this does not ban continuous surfaces or hit regions.
Those native Slint experiments are historical only.

#### Effect

Redraw D47/D48's Search button and one-header Search page on both real
Fold panels in a debug-only native Android prototype,
in light and dark.
A desktop port or window-size selection does not overrule the chosen Fold geometry or create a parallel design vote.
Production implementation remains unauthorized.

### D50. The unfolded control deck remains visible (2026-09-24)
The user requires the playback/control deck to **never be hidden while the Fold is unfolded**.
D53 and D54 permit only their explicitly measured floating-Gboard and font-update-banner exceptions;
other keyboard states remain subject to this requirement.
This includes the D47 Search destination,
regardless of whether Search occupies one side or more of the display.
A Search layout may replace folder or track content,
use a temporary pane,
or span a surface,
but it must reserve visible space for the existing deck instead of drawing over it or replacing the whole player view.
Verify its visibility
while the query is focused and Android's keyboard is present,
not only in keyboard-closed screenshots;
"never" includes typing.
A 200% text probe with real floating Gboard shows a counterexample:
its x `[274,1180)`,
y `[310,1081)` key surface overlaps the deck title at `[258,1042][781,1145]` on the 2076 × 2152px inner panel.
Do not mark D50 fully validated from the debug bottom-IME captures.
The real split-keyboard test passed after settling,
while a Gboard font-update banner briefly clipped the final mode.
D54 accepts that measured brief banner overlap;
D50 still governs non-exempt keyboard states.
D47's separate-page interaction does not supersede this persistent control region.

#### Rejected evidence

The debug-only `search-layout-docked` study overlays the deck;
`search-layout-wide-list` and `search-layout-wide-grid` replace the view containing it.
Their native captures do not qualify as review choices,
regardless of their query/result placement.
No production change is authorized.

### D51. Search uses the IME-lifted left deck (2026-09-24)

The user selected **A** from the native Fold Search comparison.
On the unfolded panel,
Search's integrated Back/query/Clear header and results stay together on the right;
the existing playback/control deck remains at the
bottom-left when the keyboard is closed and lifts above the visible system keyboard while typing.
The upper-left keeps the **same folder browser** when Search is open,
including while typing;
its visible viewport may shorten above the IME-lifted deck.
Do not replace it with a `Current folder` caption or blank it solely because the keyboard appeared.
Search must not hide the deck or its controls (D50).
At the measured tall keyboard height,
only part of the existing browser header fits.
The user accepts a little viewport clipping,
including around Open,
rather than a different upper-left composition.
Do not claim every folder target is reachable while that viewport is short;
keep the full deck visible.
The cover uses one full-width Search destination with the same integrated header.
D49 makes this Fold treatment the visual source for desktop too.

B (fixed upper-left deck) and C (Search left with an upper-right deck) were not chosen.
Their native captures remain historical comparison evidence,
not active choices.
The corrected A-only review was recaptured with the same folder browser
visible in the shortened upper-left viewport under a 300dp debug IME;
its unfolded deck and query/results remained visible.
On 2026-09-25 the user said “Okay,
I like it” after reviewing that correction.
This affirms the retained-browser composition,
not the separate synthetic 415dp title/transport reflow or universal D50 compliance.
The older real-Gboard PNGs predate that browser correction.
A later real Gboard floating-keyboard probe at 200% text obscured part of the deck title;
moving that keyboard lower obscured more controls.
D53 accepts this specific real floating-Gboard overlap with the unfolded deck without changing the user's A selection.
On the folded cover,
the same real floating mode covered both matching result labels while a focused `cam` query remained visible.
D55 accepts that separate observed cover overlap.
A separate disposable Fold AVD verified real Gboard split input on the
inner panel and full-width input on the cover at 100% and 200% text.
At settled 200%,
its inner IME began at y `1352` and the final mode ended at y `1313`;
cover result labels stayed above its y `1605` keyboard.
The original AVD's active Gboard was an update to versionCode `175981944`,
not the preloaded `175753756`.
Updating the disposable Gboard to the same version did not reproduce its floating behavior,
so version alone is not an explanation.
A Gboard font-update banner on the disposable inner panel temporarily
raised the IME top to y `1140` and clipped the final mode until dismissed.
D54 accepts that measured brief banner overlap;
D53 separately accepts the floating-keyboard deck overlap.
Other D50 states and the user's A selection remain unchanged.
Other heights remain unverified.
A debug-only app probe subsequently observed the docked bottom inset and bounding rectangle;
its synthetic 415dp banner-height reflow is not a chosen replacement.
`evidence/gboard-geometry.md` indexes sanitized real Gboard evidence;
its passing split and full-width states do not supersede the floating and banner counterexamples.
This is a **design choice only**;
it does not authorize production changes.

### D52. Remove the redundant positive-results heading (2026-09-24)

The user directed removal of the separate `Results for “cam”` text after choosing A.
Positive Search results start directly beneath the single Back/query/Clear header on both Fold panels;
do not repeat the query as a results heading.
The query remains visible in the header,
and folder/track labels still identify result meaning.
Keep the distinct no-results and library-unavailable explanations,
because they convey states rather than repeat a successful query.
This is design-only until implementation is separately authorized.

### D53. Real floating Gboard may obscure the unfolded deck (2026-09-26)

The user explicitly said that “real floating Gboard still obscures the deck” is **acceptable**.
When real floating Gboard overlays the unfolded playback deck during Search,
that specific occlusion is an exception to D50's otherwise complete-deck visibility requirement.
Do not move or replace selected Search A merely to make the deck visible beneath a user-positioned floating keyboard.
The actual folder browser remains above the bottom-left deck;
query and results remain together on the right (D51),
and D52 still removes the repeated positive-results heading.

This exception does **not** permit clipping or hiding the deck under a docked or split keyboard.
D54 separately accepts the measured transient Gboard font-update banner;
D53 alone does not generalize to other keyboard overlays.
D55 separately accepts the observed floating cover keyboard obscuring both Search result labels;
D53 alone does not authorize that cover behavior.
The synthetic 416dp anticipatory reservation and inline deck reflow remain unaccepted debug-only studies.
This is a design-scope clarification,
not production authorization or proof that the remaining D50 states pass.

### D54. The brief Gboard font-update banner may clip the deck (2026-09-26)

When asked about the measured `Keyboard font size updated` state,
the user said “That brief banner is also acceptable.”
On the disposable Fold at 200% text,
this real Gboard banner briefly raised the IME top to y `1140` and clipped
the final mode to `[73,1076][965,1140]` until its `OK` action was tapped.
D54 accepts **that measured transient system banner overlap** as a second exception to D50;
it is not approval to hide the deck beneath ordinary settled docked or split keyboards,
nor beneath arbitrary taller keyboards or persistent banners.
The selected A still keeps the actual folder browser above the bottom-left
deck and the integrated Search query/results on the right.

The synthetic 415dp inline title/transport reflow and 416dp anticipatory
reservation remain unaccepted debug-only studies;
no banner-specific layout change is required by this decision alone.
D55 separately accepts the measured cover result-label overlap;
D54 alone does not authorize it.
No production implementation is authorized.

### D55. Real floating Gboard may obscure folded-cover Search matches (2026-09-26)

When asked about the measured cover state and given its sanitized capture path,
the user answered “Also acceptable.”
At 100% text on the folded cover,
real floating Gboard covered both matching result labels,
`Camellia` and `Another Xronixle`,
while the focused `cam` query remained visible.
D55 accepts that **specific floating-keyboard result overlap** without changing D47's separate cover page,
D48's single Back/query/Clear header,
or D52's removal of the repeated positive-results heading.
It does not approve an obscured query,
missing or nonfunctional search results,
or ordinary docked/full-width keyboards hiding matching labels.
The accepted A review still shows results with its separate debug IME;
the sanitized real-Gboard capture is the evidence for this exception.
D53 concerns the unfolded deck,
D54 concerns the brief unfolded font-update banner,
and D55 concerns the folded-cover floating keyboard.
No production implementation is authorized.

### D56. The folded-cover Search result list fits above a bottom keyboard (2026-09-26)

The user chose **R** in the cover-viewport design review.
For the selected A cover Search page,
keep the integrated Back/query/Clear header fixed and give **only the scrolling
results viewport** keyboard-aware bottom space while an ordinary docked or full-width keyboard is open.
Positive matches still start directly beneath the header (D52).
Long result names retain their wrapping and the last result and supporting
text must be reachable by scrolling above the keyboard,
not remain stranded beneath it.
The selected unfolded Search layout,
upper-left folder browser and bottom-left deck are unchanged.

The same installed debug APK supplied a 200% text-scale failure control:
with a 300dp bottom keyboard,
row 18 remained at y `[2151,2254]` below keyboard top y `1693` even after another end-of-list swipe.
The opt-in cover-only viewport brought its title and supporting line to
y `[1479,1582]` and `[1582,1673]` above that keyboard.
At 100%/200%,
the final row was also scroll-reachable above **settled real full-width Gboard** in this debug fixture.
These are bounded design-study results,
not validation of animation frames,
all keyboard geometries,
real search ranking or activation.

The measured R prototype required another swipe to recover the final row
after hiding and refocusing the keyboard.
D63 to D68 subsequently settled the interaction direction:
D68 requires the intended row to remain visible after same-query keyboard refocus.
Native realization and verification remain open;
R selects the cover viewport direction,
not that extra swipe as a requirement.
C's unchanged cover viewport was rejected for the measured end-of-list occlusion.
D55 remains the separate accepted **floating** cover Gboard exception,
not a waiver for ordinary full-width input.
The comparison and limits are in `evidence/search-result-overflow.md`.
No production implementation is authorized.

### D57. The observed inner floating Gboard may obscure some Search result lettering (2026-09-26)

The user chose **A** in the separate inner floating-result review.
At 200% text in the selected A long-results fixture,
real floating Gboard covered portions of middle **right-pane result labels**
while the `cam` query stayed readable and later results were visible below the keyboard.
D57 accepts **this specific observed floating overlay** as a bounded exception to visual result-lettering visibility.
It does not extend to other floating placements,
ordinary docked or split keyboards,
an obscured query,
missing matches or nonfunctional result actions.
Whether the covered rows can be scrolled into clear space,
reached or activated was **not** established;
D57 does not accept their absence or inaccessibility.

D53 independently accepts the measured floating-keyboard overlap with the left playback deck;
D55 concerns floating results on the folded cover.
D56 keeps the folded-cover result list scrollable above ordinary full-width keyboards.
No inner layout move,
IME placement mechanism,
production implementation or further device experiment was selected.
The sanitized native capture and bounded fixture are in:
`questions/floating-results-review.html`
and `evidence/search-result-overflow.md`.

### D58. Search header and result rows share leading columns (2026-09-29)

The user corrected a visible offset in the Search-opened state:
**Back arrow and folder/music result icons share one horizontal center**,
and **query text and result titles share one horizontal start**.
The integrated header already used a 48dp leading icon target,
but debug result rows used a 24dp icon plus 12dp spacer.
At 200% text before the correction,
inner query `cam` began at x `1249` while result `Cam` began at x `1220`;
on the cover the same pair began at x `156` and x `127`.

Debug-only commit `baa37caaf` centers 24dp result icons inside the same 48dp leading slot as Back on both panels.
On the subsequently installed disposable Fold APK,
UI Automator reported `cam` and `Cam` both starting at x `1249` on the
inner display and both at x `156` on the cover at **100% and 200% text**.
In native 200% light-scheme screenshots,
the Back,
folder and music glyphs had respective horizontal centers x `1190` on the inner panel and x `97` on the cover;
the old folder icon centers were x `1161` and x `68`.
The Back `IconButton` remains 48dp in the debug source;
the 48dp result slot is decorative,
not an activated result target.
The corrected icon paint starts beyond the measured inner crease,
and the browser/deck and static fixture order remain as before.
This is not a universal E2 glyph-ink or accessibility pass.
See `evidence/search-header-result-alignment.md` for the pixel method,
positive control and bounded image set.
Result activation,
ranking and accessibility still require separate decisions and verification.
This is a design-only alignment correction,
not a production Search implementation or permission for new IME tests.

### D59. Emphasize each visible Search match using the OS accent in OKLCH (2026-09-29)

Before deciding #116 membership or order,
the user required each visible `cam` match (including case variants such as
`Cam`) to be highlighted **in place** in Search results.
That includes result titles and the supporting parent-folder text when it contains the match;
`cam` must visibly match `Cam` in the accepted fixture.
This establishes the shown ASCII case equivalence,
not general Unicode casefolding.
The emphasis does not restyle the retained left folder browser or turn a static row into an action.
The first debug-only highlight used the theme's tertiary-container role
and rendered purple;
the user rejected that color and specified a color **derived from the selected theme and adjusted in OKLCH**.
A3 makes the OS accent the theme source.
The revised debug fixture uses `MaterialTheme.colorScheme.primary` and the
existing `mixOklchWithNeutral` utility to derive light and dark match fills
(note 2026-10-13:
that utility is deleted,
and the Search match fill is now a role derived in `core/ThemeRoles.kt`,
D108),
with bold text as a second cue.
No fixed purple swatch,
new production Search feature,
result membership/rank,
Unicode matching grammar or keyboard behavior is decided here.
The corrected disposable-AVD APK SHA-256 `7195af99031158bfb8efce2abab3c98ebaf17928739c290010bc6dea1317244f`
was captured at 100% and 200% in light/dark with the keyboard closed;
`evidence/search-match-emphasis-native.md` records bounded contrast,
text bounds and provenance.
The exact prototype blend is reviewable and not a universal palette pass.

### D60. Search results use direct names, not parent-only track expansion (2026-09-29)

After reviewing D59-highlighted native inner and cover examples,
the user selected **Scope D** over P.
A folder may appear because its **own name** matches;
a track may appear because its **own final filename component** matches.
`Track.displayPath` and `PageEntry.name` can contain relative folder segments (see
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/Track.kt`
and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/Page.kt`);
indexing either entire displayed path would violate this decision.
Parent and ancestor folder segments remain disambiguating context,
not sources of track matches.
D sets the eligible fields,
not a current-directory-only coverage limit or a file-index implementation.
The synthetic `Another Xronixle` row must **not** appear solely because
its immediate parent is `Camellia` for query `cam`.
This keeps matching-folder results visible without deciding what tapping
that folder does (review task 129).
It does not decide broader Unicode equivalence,
filename extension handling,
mid-word substring matching,
multiple query terms,
result count limits or an index implementation.
The user's choice is a design direction,
not authorization for production Search code.

### D61. Mix result types by relevance rather than grouping by kind (2026-09-29)

The user independently selected **Order M** over folders-first F and tracks-first T in the same D59-highlighted matrix.
For the accepted `cam` examples,
an exact `Cam` track precedes the prefix `Camellia` folder,
which stays near the top;
`Live at Camellia` remains a match beginning at a later word.
Other direct track and folder hits interleave across those observed relationships.
The example does not decide whether `cam` inside `Scamper` should match.
This does not select a concrete scorer,
normalization rule,
locale-aware or deterministic tie-break,
result action,
or a production implementation.
The selected A header,
actual left browser,
complete deck,
D58 columns,
D59 theme-derived highlighting and E2 floor remain unchanged.

### D62. Search-library choice is outside the current UI review (2026-09-29)

After the D/M selection,
a further W/A word-boundary question was prepared.
The user corrected the task boundary:
**the eventual choice of a good fuzzy search library does not affect the
UI design and is not this agent's job right now**.
Withdraw the W/A question rather than asking the user to specify a
hand-rolled matcher or evaluating/installing a library now.
The W/A native fixtures remain historical exploratory evidence only;
neither rule is selected.
D60's direct-name result presentation,
D61's mixed visual order,
D59's in-place OS-accent match highlighting,
and the selected A layout remain the current design.
Future implementation may use a library to produce result identities and match ranges,
but must not silently change these selected visible behaviors;
a genuine conflict returns for design review then.
Continue the separate UI questions for Back/Clear/focus,
empty/unavailable states,
result activation and accessibility.
No production Search implementation is authorized by this correction.

### D63. Search entry requests query edit focus (2026-09-29)

The user selected the recommended **E-fast** interaction under review task 127:
opening the separate Search destination requests query edit focus and a
keyboard so the user can begin typing without first selecting the field.
This is an interaction intent,
not proof that every native keyboard appears or fits the selected layout.
Actual focus and keyboard behavior need implementation-boundary verification.
Accessibility focus remains a separate review task 118 decision.

### D64. The visible Back arrow exits Search directly (2026-09-29)

The user selected **A-exit**:
activating the page-level Back arrow returns to the player even when a keyboard is shown.
The arrow does not first dismiss the keyboard while leaving Search open.
D47 required a Back path from a separate destination;
D64 now settles that visible control's first action while typing.
System Back is distinct:
Android SDK 37 documents default IME interception when the keyboard is shown and a conditional IME-owned bypass,
so the logic walkthrough models keyboard-first system Back only as an illustrative baseline,
not a cross-keyboard guarantee or a selected app override.
Returning must not replace the retained left folder-browser location or playback deck with a Search fixture.
No native return-focus target is selected here (review task 118).

### D65. Clear preserves the current edit-focus state (2026-09-29)

The user selected **C-keep**:
Clear erases the query without leaving Search and does not itself force query refocus or reopen a dismissed keyboard.
If edit focus and the keyboard are already active,
they remain active;
if the keyboard was dismissed or edit focus moved away,
Clear preserves those states.
The debug prototype's empty-query action was not evidence of this focus policy;
this is the new design decision.

### D66. A new Search visit starts with an empty query (2026-09-29)

The user selected **Q-new**:
after returning to the player,
opening Search again begins with a fresh empty query rather than restoring the previous text.
D63 requests edit focus on that new visit.
This describes navigation within a running session;
process restoration and posture changes were not compared here.

### D67. A restored query would start results at the top (2026-09-29)

The user also selected the recommended conditional **P-top** preference:
**if** a future design restores a previous query on re-entry,
it should begin at the first results instead of reviving the prior deep result position.
Under D66's active Q-new behavior,
there is no restored result set and P-top has no immediate effect.
Do not treat P-top as permission to restore the previous query,
nor as a result-activation rule.

### D68. Same-query keyboard refocus preserves row visibility (2026-09-29)

The user selected **S-visible** as the desired interaction:
after scrolling to a result and hiding then refocusing the keyboard without changing the query,
keep the intended row visible in the resized viewport.
Preserving only a raw list offset is insufficient:
the D56 cover observation required another swipe to recover the final row after keyboard refocus,
and that extra swipe was not selected.
The middle-row and final-row logic walkthrough illustrates this
visibility distinction but cannot prove a native scroll correction.
Verify it with a future implementation before claiming it works with arbitrary keyboard geometries;
do not restart IME experiments in this design review without first making a compelling case to the user.
D57's bounded floating-Gboard overlap and review task 129 result activation remain separate.

The user accepted all review task 127 recommendations and pointed out that
asking for an additional preference answer was unnecessary.
Treat these choices as selected,
not as pending defaults in the review form.
No production Search change or search-library choice is authorized.

### D69. Search status claims follow verified query and source state (2026-09-29)

The empty/unavailable review has one evidence-led direction,
not an additional preference ballot:
keep **no query yet**,
**completed current-query no match**,
**confirmed empty searchable inventory** and **known source failure** separate in the selected A result region.
A partial scan,
source refresh,
prior-query results or an empty track list cannot by itself establish
that no folder/track name matches the current query.
Peak analysis is not a prerequisite for name Search under D27.
An explicit source failure takes precedence over ordinary empty-query or no-match copy;
it does not silently erase the query,
leave Search,
steal edit focus or reopen a dismissed keyboard.
The fixed debug states and `questions/search-status-evidence.html`
illustrate this distinction on both Fold panels at 100% and 200% text without executing a real lookup.
This selects status **truth conditions**,
not an index scope,
matcher,
backend state implementation or result tap.

### D70. Keep the unqueried prompt and completed-no-match treatment (2026-09-29)

The selected A right pane may show the existing “Search your music” /
“Type a name to explore your library” prompt while a usable source has no query.
Do not label this first visit “No results.”
For a **fully evaluated** nonempty query with zero direct-name hits,
keep the query and Clear in the fixed header and show a no-match title
naming the entered text with “Try another name” support.
The native `zzq` fixture demonstrates this paint only;
it does not prove a search ran,
long-query wrapping,
keyboard-open fit or arbitrary text.
D52's rejected repeated **positive-results heading** does not ban a no-match diagnostic from naming the affected input.
The real Search scope and completion signal belong to implementation work;
without that signal,
do not render a final no-match verdict.

### D71. Do not promise a library recovery that has no owner (2026-09-29)

Reject the debug fixture's broad “Library unavailable” /
“Search returns when the library is available” as selected Search copy.
Its inner screenshot keeps visible folders and an already-playing track,
while the fixed unavailable marker proves neither total library loss nor automatic recovery.
Only a **known inability to search the current source** may replace the
result region with a Search-specific unavailable explanation.
Name the cause when known and present only a recovery action whose owner can actually perform it;
changing to another folder is a scope change,
not repair of the original source.
Do not infer unavailability from a zero-length track list or missing device-wide permission alone:
a held folder may still be a readable source,
while the current production permission gate may prevent Search opening.
The exact cause-specific sentence and control depend on a future real source-status signal;
no generic button or successful retry is promised by this decision.
Preserve the integrated header,
query,
actual left browser and complete deck without presenting their stale content as freshly verified.

This is **written by an agent**.
These D69 to D71 directions were derived from the existing decisions,
production source selection and sanitized native fixture review.
They are recorded with a correction/veto path rather than another ceremonial preference question,
in response to the user's correction after the D63 to D68 selection.
No production Search change,
fuzzy-library work,
new IME experiment or original-AVD modification is authorized.

### D72. A folder Search result opens its folder without autoplay (2026-09-29)

Carry the existing `selectPage(page)` action into Search:
a folder result returns to the ordinary player folder view with that folder selected and its queue page scope updated.
It does **not** load another track or stop the already-playing stream.
Changing only the visible left picker while leaving the right Search
pane open would not expose the selected folder's track view on the unfolded panel,
and would hide the outcome entirely on the folded cover.
This is a coherence decision from the existing player behavior,
not evidence that a Search row is currently clickable.
The new Search visit after this return starts with an empty query (D66).

### D73. Track Search results carry existing play/pause row semantics (2026-09-29)

A directly named result for a different track starts that track,
using the existing non-current player-row meaning.
`PlayerController.playIndex(index)` calls `playCurrent()`;
its source path selects the track's owning page in player state.
A result for the already-current track uses the existing current-row `togglePlay()` meaning:
pause while playing,
resume when its URI is already loaded,
or load it if necessary.
Do **not** call `playIndex(current)` and describe that as an equivalent toggle.
The historical parent-only `cam` result for the deck's Another Xronixle is excluded by D60;
a current-track test needs a direct own-name query such as `Another`.
No result handler,
file-error path,
scroll-to-row or accessibility focus has been implemented or verified by this design decision.

Amended by D127 (2026-10-14):
a result for a different track no longer starts that track.
It selects it,
as a row click does (D124);
the current-track toggle in this decision stands.

### D74. Successful track result activation returns to player (2026-09-29)

After the source-backed track-action defaults were presented,
the user chose **Return** over **Stay** for the track-navigation consequence.
A successful other-track start (since D127,
an other-track select) leaves Search and presents the ordinary player view with the selected owning page;
a successful current-track play/pause action likewise returns to player,
without inventing a playhead restart or changing the selected page solely
for that toggle.
The separate Search query ends on return;
a later Search opening is fresh under D66.
Do not claim that the new track's row is scrolled into view or that its accessibility focus was restored:
`refresh(followCurrent = true)` selects the page,
not a proven row position.
A stale or failed result activation must not claim playback succeeded or substitute a different target;
it stays in Search for truthful error handling,
with D9's missing-item bar as the incumbent presentation precedent to verify during future implementation.
The [historical Stay/Return logic comparison](questions/archive/search-result-activation-before-return.html)
was not an Android tap test.
No production Search implementation,
fuzzy matcher selection or new IME experiment is authorized.

### D75. Search opens with query accessibility focus (2026-09-29)

This is **written by an agent**.
Adopted as an evidence-led recommendation under the user's instruction
to record strongly determined defaults with a correction/veto path,
not as a separately answered questionnaire.
The user subsequently accepted the reviewed goals as “good enough” and asked to continue design work.
That confirms D75 to D80's design direction,
not the unverified native behavior.
Initial accessibility focus goes to the query field on both Fold panels.
Its accessible name remains “Search music”;
the current value is separate from that name.
Back remains the preceding reachable control in the header's reading order.
This is separate from D63's request for **edit focus** and a keyboard:
neither focus system proves or overrides the other.
Query-first prioritizes the Search task just invoked;
Back-first would announce escape first but require another forward gesture to reach the field.
Material guidance permits either initial target and does not select ours.
The fixed `cam` fixture did not exercise a real Search-entry transition,
so this is a design goal,
not verified initial TalkBack focus.

### D76. Keep Search together in reading order (2026-09-29)

The linear Search region is Back,
query,
Clear when present,
then the current results or status.
On the inner panel,
the retained folder region follows as a whole,
including its header,
alphabet rail and folder grid,
then the complete playback deck.
Do not interleave the left alphabet rail between the query and results.
The cover has only its full-width Search destination;
do not add a cover Search deck to reproduce the inner layout.
D39 still governs the ordinary player outside Search.

Search is not an accessibility modal or focus trap.
Expose named regions so retained browser/deck controls are discoverable
without traversing every hit in a large result list;
the host application's actual region-navigation route needs verification.
Keep visual composition unchanged and do not add repeated visible headings
or hide the retained controls merely to simplify traversal.

### D77. Each result is one named action (2026-09-29)

Expose each result as one actionable semantic unit:
own filename/folder name once,
track/folder kind,
useful parent context and the real activation meaning.
A folder offers Open folder without autoplay under D72.
A different track offers Play track (D127 changed this to Select track,
because a different track is only selected).
An already-current track offers Pause track while playing,
or Play track while paused/unloaded,
using D73's actual toggle semantics.
“Current track” is structured state,
not a synonym for “playing” or a second copied title.
The resulting playback state remains discoverable on return.

Disambiguate equal names with their relative parent path.
For a root-level item,
use the library-root context rather than inventing a parent or saying “unknown”.
Parent context describes location,
never eligibility from a parent-only match.
Decorative type icons and D59 highlight fragments are not extra accessibility stops.
Retain visible title/support text,
actual minimum 48dp action targets and a labeled focus boundary;
do not replace useful child text with a synthetic duplicated sentence.
Exact platform speech and row activation remain implementation gates.

### D78. Announce meaningful current Search changes without focus theft (2026-09-29)

Make the results/status region persistently discoverable and announce
meaningful changes without moving query edit or accessibility focus.
Coalesce result updates rather than interrupting speech for every key,
and cancel superseded announcements after another query,
Clear or leaving Search.
Completion belongs to the **current query and source evaluation**,
not a silence timer.
Announce an exact result count only when its scope is known;
partial/stale results never establish completed no match under D69.
If useful results appear while evaluation continues,
distinguish availability from completion instead of announcing absence.

An empty query retains D70's search invitation,
not a failed lookup announcement.
Completed no match may name the query;
confirmed empty searchable inventory and known source failure retain their distinct D69/D71 meanings.
Do not announce an unsupported recovery action,
a fabricated total or hidden old-query success.
Exact cause-specific error/recovery language remains dependent on
internal review task 131's future source-status owner.

### D79. Return focus explains the actual navigation outcome (2026-09-29)

Visible Back returns accessibility focus to the player control that invoked Search when it still exists.
If that control disappeared,
use the current folder context as a deterministic fallback,
not a disposed Search node.
This does not change the distinct system-Back/IME boundary in D64.

After a successful folder action,
focus the selected folder context in the ordinary player:
its selected folder item on the inner panel or folder title on the cover.
After a successful other-track action,
reveal and focus that track's player row on its owning page.
After a successful current-track toggle,
focus its player row if present on the retained page;
otherwise use the deck's current-track context without changing pages solely for the toggle.
A missing target falls back to the destination's folder context.

Transfer focus only after the selected action genuinely succeeds and the destination is ready.
A stale/failed activation remains in Search with a truthful,
discoverable diagnostic and no substitute target.
Do not let a delayed completion move focus after later navigation.
These are desired targets,
not proof of scroll-to-row,
native success/error handling or TalkBack return speech.

### D80. Preserve meaningful focus through Search changes (2026-09-29)

For same-query updates,
keyboard refocus and fold/layout changes,
preserve the focused result's identity and make its target visible when
that item still exists.
This complements D68's visibility goal without promising arbitrary keyboard fit.
If an item vanishes,
focus the next surviving item in the current order,
then the preceding one,
or the query if no result survives;
do not silently activate a replacement.
If Clear removes its own focused control,
accessibility focus falls back to the query while D65's edit-focus and keyboard-state contract remains unchanged.
A new query cancels old-result focus restoration,
but an update must not steal focus from editing.
Hardware-keyboard mapping remains separate from these screen-reader goals.

These recommendations can be corrected or vetoed in chat.
They close the **design choices** for internal review task 118,
not native accessibility acceptance.
See `evidence/search-accessibility-boundaries.md` and `evidence/search-talkback-native-baseline.md`.
The inner baseline is fixed-query,
keyboard-closed and 200% only;
cover physical-swipe delivery has no positive control.
No production Search code,
matcher selection,
new IME experiment or original-AVD change is authorized.

---

### D81. Supporting text is user-configurable through templates in Settings

Supporting text is templated and the user can configure it in Settings.
The user reaffirmed this agreement when the filename review presented
supporting text as a fixed placement/visibility policy.
Search filename review must preserve this configurability.
D35's neutral default supporting-text role does not hard-code its content.

The fixed-policy filename question is withdrawn.
The native captures remain evidence of exact authored layouts,
not implemented templates,
Settings functionality or accepted defaults.
Template fields,
grammar,
editor details,
other row-type scope and interactions with required distinguishing information remain undesigned.
Title customization is not implied by configurable supporting text.
D77's accessible-action naming direction and the need for visible distinction
before activation remain intact;
no automatic suffix restoration or collision fallback is selected.
No production implementation is authorized by this clarification.

### D82. Accept Android's standard media notification presentation

The human explicitly chose no special designs for Android media notifications.
Accept the presentation Android provides;
do not build notification variants or ask for appearance,
layout or custom-action design preferences.
This closes the custom notification design backlog item.
Functional playback/session wiring and truthful metadata remain implementation responsibilities,
not proof supplied by this design choice.
No production implementation,
live playback or real-device notification mutation is authorized here.

### D83. Error feedback is an auto-dismissing, dismissible overlay

The human rejected a bar that changes player layout.
Use a floating toast/snackbar for error feedback,
with automatic expiry and immediate manual dismissal.
Try to fit the message in two visible lines.
When more detail would need additional lines,
direct the user to capture Android logs rather than expanding the message
or reserving player space.
Full operation details belong in tagged diagnostics,
not a growing on-screen bar.

This supersedes D9's layout-reserving bar and D29's bar-specific collision owner,
not their truthful outcome requirements or the Undo capability gate.
Feedback appearing,
expiring or being dismissed must not resize the folder browser,
track viewport or deck.
Do not reinterpret an accepted request as successful trash or log capture
as actual storage recovery.

D155 (2026-12-24) amends the automatic expiry on desktop:
a message that holds the keyboard does not run out.

The current work remains an isolated authored design study.
No production storage,
playback,
IME or TalkBack operation is authorized by this presentation change.

### D84. True-peak analysis is automatic and non-optional (2026-10-05)

The human withdrew D11's `Analyse true peak in the background` row:
Settings provides no switch for analysis,
because true-peak analysis is automatic and not optional.
This supersedes D11's third row and D27's ask-before-analysing prompt,
whose four answers (`Scan once`,
`Always scan`,
`Dismiss once`,
`Dismiss forever`) existed only to make analysis optional.
D27's automatic opening of an available system music library stands.
D12's Re-analyse on the track menu stands.
D26's scan bar stands;
reading its Pause/Resume control as a temporary pause that does not make
analysis optional is this record's interpretation,
not the human's statement.
When analysis runs is not selected here.
No production implementation is authorized by this record.

### D85. The Settings pane has no closing sentence (2026-10-05)

The human dropped settings-a's closing paragraph,
`That's everything. There is no library to configure, no tags to read, and no audio processing beyond normalisation, so
this pane stays short until the app grows.` D11's wording about the pane saying out loud that it is short is withdrawn
with it.
The sentence was mock copy that no decision chose,
and D81 already adds template configuration to Settings.

D86 (2026-10-05) then removes the pane's two remaining rows.

### D86. Prefix stripping and resume are always on, not settings (2026-10-05)

The human withdrew D11's two remaining rows:
`Strip common prefixes from filenames` and `Resume where I left off` are always on and are not settings.
This supersedes the same-day answer that only the analysis switch goes,
which `HANDOFF.md` recorded under the two-row Settings publication.

The behaviours stand as D11 described them,
without a switch:
titles are shown without a common filename prefix,
as in `Another Xronixle` for `かめりあ(Camellia) - Another Xronixle.flac`,
and launch restores folder,
track and position,
paused.

With D84 and D85,
nothing of settings-a's content remains.
Settings stays a destination only because D81 places template configuration there;
that content is undesigned (section 11e of `open-questions.md`).
The Fold placement used by the Settings study was adopted from D50,
D51 and existing Settings behaviour,
not accepted,
and this record does not change that.
The published two-row Settings study is withdrawn by this record.

A scoped source reading on the same day,
not an acceptance of production:
Android `PlaybackService` already loads a persisted session through `SessionStore.load` when it starts,
with no setting;
whether it restores folder,
track and position paused as D11 words it was not checked.
`core/RelPath.kt` strips the longest common directory prefix from displayed
paths and `rowDisplay` strips a folder label;
a search of Android and desktop production source found no code that removes
a shared filename prefix or the extension as D11's example does.
No production implementation is authorized by this record.

D87 (2026-10-05) answers what the Settings page then holds:
nothing.

### D87. The Settings page stays and is empty (2026-10-05)

Asked nothing further,
the human said of the Settings page:
leave it empty.
Settings therefore remains a destination with its header and its way back,
and draws no row,
no sentence and no placeholder below the header.
This supersedes the reading in D86 that Settings stays only because of D81;
it stays because the human kept it.
D81's template configuration is still placed in Settings and still undesigned (section 11e of `open-questions.md`),
so the page is empty until that is designed.
The Fold placement of the page remains adopted from D50,
D51 and existing Settings behaviour,
not separately accepted.
The human also said that an empty page needs no study,
so no native study of the empty page is built;
the withdrawn two-row study is kept as a record and is not replaced.
No production implementation is authorized by this record.

### D88. Nothing is locked by hash (2026-10-05)

The published first-run study had been left uncorrected on the ground that
its review verification bound the page by hash.
Told so,
the human said:
do not lock by hash,
ever.

What follows from it:

- No check fails or refuses because a page,
  template,
  builder,
  test or record differs from a recorded digest.
- A recorded digest is never a reason to leave something uncorrected or to put a correction off.
- Review-verification records carry no digest of a page,
  template,
  builder,
  test,
  manifest or report.
  Those fields were removed from the published records under `questions/evidence/` on this date,
  and each record says so in `pageDigestsRemoved`.

This is **written by an agent**.
A narrower reading the agent adopted,
not the human's words,
and open to veto:
digests that only name what was captured stay for now.
Those are the digest of each published screenshot in a witness manifest,
the digest of the debug APK that produced a set of captures,
and the digests of browser screenshots that were looked at.
The builders still compare each embedded screenshot with its manifest digest,
and some still require the manifest's APK digest to equal a value written in the builder.
Under the widest reading of the human's words those are locks too.
Removing them is asked of the human,
not done.

Asked the same day,
the human answered:
remove both.
So the narrower reading is withdrawn.
No builder compares a screenshot with a digest,
and no builder requires an APK digest or a prototype commit to equal a value written in it.
A manifest may still say which APK and which commit produced its captures;
that is a statement,
and nothing is checked against it.
What a builder checks about an image is what it measures from the image itself.

On 2026-10-06 the agent reported that its private emulator-capture scripts,
which are outside this repository,
still compared the study APK's digest:
to keep one set of captures to one build,
and before replacing the package already installed in the emulator.
One such comparison had refused a capturing visit the night before.
Asked whether D88 covers those scripts too,
the human answered yes,
remove them.
The scripts that run a visit now tell builds apart by commit name and replace the study's package by its application id.
Those changed scripts were checked for syntax only;
no visit has run with them yet.
Scripts of finished studies still hold such comparisons;
they are not run any more,
and one that is reused gets the same change first.

Asked the same day whether to make this a rule for the whole repository in `AGENTS.md`,
the human declined:
"There are legit (rare) situations in which locking by hash is desired."
So D88 binds this package's design evidence and its capture tooling,
and is not a ban for the repository at large.

### D89. The template language and editor follow KWGT, with stated omissions (2026-10-05)

The human named KWGT (Kustom Widget Maker) as precedent for D81's template
editor and had it run first-hand in a throwaway emulator.
`doc/planning/music-player-template-editor.md` lists what KWGT's formula language and editor do,
with a recommendation to keep or omit each.
The human answered:
"I'll go with your recommendations with what to omit and keep."

Kept:

- literal text with formulas between a pair of delimiters;
- field functions that take a mode word,
  with the player's own fields;
- nested calls and formatting functions;
- text conversion for case and for cutting to a length;
- `if` and comparisons,
  so a row can say what to show when a field has no value;
- a live preview on every keystroke;
- signature and argument help while typing;
- error lines that name the function and the problem;
- a field list that inserts at the caret.

Omitted:

- arithmetic,
  unless a use appears;
- global variables;
- markup for colour,
  bold,
  italic and the like;
- functions for weather,
  battery,
  network,
  calendar,
  notifications and web content;
- silence about a formula left open,
  which the player reports instead;
- saved favourite formulas;
- the button row for markup,
  colour and the globe.

Not decided by this answer,
because the note recommended nothing there:
the rest of text conversion,
regular-expression match and combined conditions,
whether the preview uses stand-in values or a real track,
whether ready-made examples are offered,
and whether an edit applies as typed or on an explicit save.
Those go to the built editor study as variants.

Also undecided:
the field inventory and names,
which row types get templates,
default templates,
fallback for an empty field or an invalid template,
the exact delimiter and function spelling,
and the editor's layout on the Fold.
D81's limits stand:
title customization is not implied,
and D77's visible distinction before activation remains required.
No production implementation is authorized by this record.

### D90. The agent's picks for the template entries left open by D89 (2026-10-05)

Asked whether the entries D89 left open were the human's to pick,
the human answered:
you choose,
but for extremely obscure features (for a music player) like regex lean on no.

This is **written by an agent**.
The agent's picks,
each open to the human's veto:

- Text conversion stays at case and cutting to a length.
  Cutting with an ellipsis,
  padding,
  splitting and regular-expression replace are omitted.
  A row already shortens text that does not fit,
  and the others have no evident use in a track row.
- Regular-expression match is omitted.
- Combining conditions with `&` and `|` is omitted,
  unless a use appears.
  A nested `if` covers the case of two fields that may each be absent.
- The preview shows real tracks from the open library,
  not stand-in values,
  so the user sees their own names and the rows where a field has no value.
  Stand-in values are used only when no library is open.
  (D95,
  2026-10-06:
  a library is always open,
  so stand-ins are used only while the open library holds no track.)
- No list of ready-made examples.
  The default template is the example,
  and the field list inserts at the caret.
- An edit applies as typed while the template is valid,
  as Android settings do,
  with a way back to the default.
  While the template is invalid the rows keep the last valid template and the editor shows the error.
  There is no separate save step.

These are picks about scope and behavior,
not about appearance.
The editor's layout on the Fold is still to be built and looked at.
No production implementation is authorized by this record.

### D91. The editor's preview scrolls with the page (2026-10-06)

The editor study built three layouts of the preview,
because at 200% text the baseline loses the preview while typing inside a call:
the preview at the top of one scrolling page,
both preview rows fixed under the header,
and only the two result lines fixed under the header.
The agent ranked the fixed result lines first and the scrolling baseline last.

Asked through the question tool with the review page open,
the human chose none of the offered options and wrote:
"I've seen the preview,
and I have to say this isn't the way.
Least surprises vs the base platform is more appropriate,
and it doesn't prevent users from wanting to see more in a easy manner.
Preview scrolls."

So the preview scrolls with the page,
as the baseline has it,
and nothing is fixed under the header.
The two pinned layouts are rejected.
The reason given is a standard beyond this page:
prefer what surprises least against the base platform,
when the user can still reach the rest easily.
The agent's ranking weighed what stays in view at 200% text over that,
and was wrong for this human.

The rule the second build added,
that the page scrolls while the field has focus so the lines under it clear the keyboard,
was not asked about and is not decided by this answer.
No production implementation is authorized by this record.

### D92. The template language has no conditionals (2026-10-06)

The study's assumptions were put to the human through the question tool:
one template for the track row's supporting line;
KWGT's spelling,
with `mi`,
`tf`,
`tc`,
`if` and `+`;
the fields `title`,
`file`,
`ext`,
`folder`,
`path`,
`len` and `peak`;
the default template;
and the D90 picks.
The human answered:
"Keep except conditionals.
This is templating.
For prior arts:
We're not Vue,
we're just HTML."

So:

- The language has no conditional.
  `if` and the comparisons that exist only to feed it are removed.
  This supersedes the entry of D89 that kept them.
- Everything else put in that question stands and is no longer only assumed:
  the one template studied,
  the spelling without `if`,
  the field list,
  and the D90 picks.
- The default template used `if` to leave out the true peak,
  its separator and its unit while a file is not analysed.
  It cannot stand as written.
  What a row shows around a field that has no value is therefore open again,
  and is asked of the human with options,
  not picked by the agent.

No production implementation is authorized by this record.

### D93. An empty field is plain substitution (2026-10-06)

Asked through the question tool what a template shows around a field that has no value,
now that it has no conditional,
the human chose plain substitution over optional brackets
(foobar2000's `[...]`,
which its reference calls a conditional section) and over before-and-after arguments
(in the manner of git's `% x` placeholders).

So:

- Text outside `$...$` is always shown,
  and a field with no value yields nothing,
  as text in HTML would.
  A separator a user writes next to an empty field stays in the line.
- `mi(peak)` yields the true peak with its unit,
  for example `−1.2 dBTP`,
  and nothing while the file is not analysed yet.
- The default template is `$tf(mi(len), m:ss)$ $mi(peak)$`.
  An analysed file reads `4:35 −1.2 dBTP`;
  one not analysed yet reads `5:12`.
  The middle dot between duration and peak that C2 describes is gone from the default line.
  Analysis is automatic (D84),
  so the missing peak is temporary.

No production implementation is authorized by this record.

### D94. Where the page rests while typing is the platform's (2026-10-06)

The second editor build replaced the platform's own scrolling to a focused field with an authored rule:
scroll so the lines under the field clear the keyboard by 8dp,
and never scroll the field's upper edge out of view.
Asked through the question tool whether that should also follow the platform,
as D91 asks of the preview,
the human chose the platform default.

So the authored rule is removed.
When the field takes focus and the keyboard opens,
the page rests wherever Android puts a focused text field.
The first build's captures showed what that costs at 200% text:
the last line under the field can end flush against the keyboard,
and the field's label can slide under the header when the field and its help are taller than the visible page.
This supersedes the last paragraph of D91,
which left the rule undecided.

No production implementation is authorized by this record.

### D95. A library is always open (2026-10-06)

Shown the rebuilt editor study,
whose last state previewed sample values under the note that no library is open,
the human wrote:
"What do you mean 'No library open'?
The app should always have a library open,
even if the opened library is empty.
It auto opens OS default library if no sessions are in the store."

So no screen of the player has a state without a library.
When no session is stored,
the app opens the operating system's default library (D27),
and that library may hold no track.
The editor's preview uses sample values only while the open library holds no track,
and says so.
This corrects the reading of D90 that spoke of no library being open.

Whether this also removes the first-run study's state without an opened source
(`evidence/first-run-access-boundaries.md`) is put to the human,
not assumed.

No production implementation is authorized by this record.

### D96. Scrolling suffices to reach the field list (2026-10-06)

With the keyboard open the list of insertable fields sits under the template field and is mostly out of view.
Asked through the question tool whether that is worth designing for under D91's standard,
the human answered that scrolling suffices.
The field list stays where it is.

No production implementation is authorized by this record.

### D97. Which rows get templates: one built version, for approval (2026-10-06)

Asked what comes next in the template round,
the human wrote:
"Field list and other rows are pretty inconsequential and you only need to build one version
(according to the best of your design skills) and ask for me to approve.
Do both."

The field list needs nothing more (D96).
For the other rows the agent builds one version,
its own design,
and asks for approval;
`doc/planning/music-player-template-editor.md` holds the proposal.
Nothing in that proposal is decided until the human approves it.

No production implementation is authorized by this record.

### D98. The template editor is accepted as shown (2026-10-06)

Shown the rebuilt review page with the empty library in place of no library (D95),
and asked through the question tool whether the editor under `What is decided` was right as shown,
the human answered "Right as shown".
The question also stated the agent's reading that the field list stays where it is (D96) and invited a correction;
none was given.
D89 to D96 stand as the editor's design,
evidenced by `evidence/template-editor-boundaries.md`.
Typing is not connected in that study,
so real typing remains untried.

No production implementation is authorized by this record.

### D99. Two lines get templates: track rows and the playing track (2026-10-06)

The human approved the D97 version as built.
Settings lists two templates under `Templates`:

- `Track rows`,
  the supporting line of a track row,
  with the default `$tf(mi(len), m:ss)$ $mi(peak)$` (D93).
- `Playing track`,
  the line under the playing track's title in the deck,
  with the default `$mi(track)$ of $mi(total)$ $mi(peak)$`,
  which reads `1 of 16 −1.2 dBTP`,
  or `1 of 16` before analysis.
  Its fields are the track fields and two more:
  `track`,
  the file's place in its folder,
  and `total`,
  how many tracks the folder holds.

Each editor is titled with its template's name,
so the track rows' editor is `Track rows`,
not `Supporting line`.
The playing track's preview shows two files as rows.
The deck's line loses its middle dot.
Search results are not templated:
their second line stays the parent folder D77 requires.
Folder names and every title stay as they are.
This closes the row-type coverage D81 left open.

No production implementation is authorized by this record.

### D100. First run: access declined stays, no source opened goes (2026-10-06)

Asked which of the first-run study's states survive D95,
the human chose to keep the state where Android's music permission is refused
and to drop the state with no source opened.
Under D95 the system library is open even when its tracks cannot be read,
so the kept state shows that library as open but unreadable,
offering to grant access or to open a folder.
D10's empty state,
which D27 had narrowed to no system library or a declined one,
now applies only to this declined state.
The first-run study (`evidence/first-run-access-boundaries.md`) is to be rebuilt for this;
the agent's version of its copy is proposed in `doc/planning/music-player-first-run-access.md`.

No production implementation is authorized by this record.

### D101. The declined first-run state is approved as built (2026-10-06)

The human approved the agent's version of the declined state as built:

- Title `The device music library can't be read`.
- Body `It is open as your library,
  but access to music on this device was not granted.
  Allow access,
  or open a folder i
- nstead.`
- Buttons in this order:
  `Allow access` filled,
  then `Open a folder` and Settings outlined.
- The true-peak explanation below the buttons,
  as D10 asks.
- The inner panel's left half blank,
  as in the no-audio states.

The question stated that once Android stops showing its permission prompt after repeated refusals,
`Allow access` can only open the app's page in Android's settings,
and that at 200% text the state now scrolls slightly on both panels.
`evidence/first-run-access-boundaries.md` holds the study.

No production implementation is authorized by this record.

### D102. The keyboard map is accepted as built (2026-10-10)

Asked whether to accept the whole IntelliJ-aligned keyboard map shown at `questions/keyboard-map.prototype.html`,
the human answered `Accept as built`.
This closes D25's request for one whole-map pass and replaces the F1 draft.
On Windows and Linux,
then macOS:

- Search `Ctrl+F` and `Command+F`;
  the folder picker `Ctrl+O` and `Command+O` (both from D25).
- Settings `Ctrl+Alt+S` and `Command+Comma`.
- Jump to the playing track `Ctrl+G` and `Command+L`.
- Previous and next track `Ctrl+Left` and `Ctrl+Right`,
  and `Command+Shift+[` and `Command+Shift+]`.
- Space toggles play and pause,
  and `Ctrl+M` cycles the end-of-track mode;
  these and previous and next work only while the playback area has focus,
  so editing fields and focused controls keep their own keys.
- Bare arrows keep their native behavior.
  There is no seek or volume on them,
  so Up and Down have no special meaning after D43 removed in-app volume.
- Escape closes the innermost popup,
  otherwise leaves Search.
- Media and volume keys stay with the operating system.

Which keys Linux compositors and macOS actually deliver,
media-key delivery,
accessibility traversal and IME behavior were not exercised;
the implementation has to verify them with their real owners.
Implementing the map is developer work.
No production implementation is authorized by this record.

### D103. Remaining Search behavior is closed as a design item (2026-10-10)

Asked whether to close the open-questions entry on Search behavior left after D51 and D52,
the human chose to close it and keep the verification notes.
Every design choice in it is decided (D58 to D74).
Native focus restoration,
system Back,
IME and TalkBack behavior stay listed as implementation gates in `open-questions.md` and the Search evidence records,
and need verification when an implementation is authorized.
No production implementation is authorized by this record.

### D104. The folded-cover picker is P5 without its container (2026-10-10)

Asked whether to approve the agent's P5 for the folded cover's folder picker,
the human answered:
approve P5,
but remove the container,
with no further build and capture round.
The human added that they are still unsatisfied with the picker,
and will deal with that and any further improvement in another major version of the app.

So the design is P4 whose caret points up while the picker is open and down otherwise.
The title is not wrapped in a tonal container,
and nothing else about P4 changes:
the app-bar title and caret open the picker in the list area while the deck stays visible,
and the folder names,
letter rail and deck are as D46 and D17 settle.
The open state is shown by the caret's direction and by the picker replacing the track list;
a second marker on the trigger itself was not chosen.
The captures in `questions/cover-picker-revisit.html` show P5 with its container,
so they are evidence of the built candidate and not of this decision;
no capture of the decided state exists,
and opening,
closing,
Back,
focus return and TalkBack are unmeasured for it.
D46 stays a provisional baseline that the human has said they will revisit in another major version;
the before-1.x revisit is closed by this answer.

No production implementation is authorized by this record.

### D105. Move to trash on Android follows what the platform allows (2026-10-10)

Asked how to implement D8's immediate delete with Undo on Android,
where a delete reaches files by two routes that behave differently,
the human chose:
for a folder the user opened through the picker (a persisted storage-access grant)
the app deletes immediately and Undo copies the file back,
and for the device-wide system music library the app uses Android's own trash request with its system confirmation.
The copy-back creates a new document with the same name and bytes,
so its timestamps and identity change;
the system library's Undo is Android's own restore,
not the in-app overlay.
D8 stays the design for every source where the platform allows it.

This is a platform-feasibility decision made during production implementation.

### D106. Nearly every action has a keyboard shortcut, chosen as JetBrains would (2026-10-11)

The human asked that nearly every action have a shortcut,
for two reasons:
better end-to-end testing through real key input,
and a more keyboard-friendly app,
and said that when in doubt the choice is whatever JetBrains would have picked.
The orchestrator decided the table on the human's standing instruction to decide remaining questions.
It extends D102,
whose bindings all stay.
Windows and Linux first;
on macOS the same action takes the Command-based JetBrains macOS binding where D102 gives one,
and otherwise Command in place of Ctrl and Option in place of Alt.

Kept from D102:
Search `Ctrl+F`,
folder picker `Ctrl+O`,
Settings `Ctrl+Alt+S`,
jump to the playing track `Ctrl+G`,
previous and next track `Ctrl+Left` and `Ctrl+Right`,
play and pause `Space`,
end-of-track mode `Ctrl+M`,
`Escape` closes the innermost popup and otherwise leaves the current page.

Playback:
- Seek back and forward 10 seconds:
  `Alt+Left` and `Alt+Right` (JetBrains navigates back and forward with these);
  60 seconds with `Shift` added.
- Pick a playback mode directly:
  `Ctrl+Shift+1` to `Ctrl+Shift+4` (Repeat,
  In order,
  Shuffle the folder,
  Shuffle all).
- Restart the track:
  `Ctrl+Home`.

Browsing:
- Previous and next folder:
  `Alt+Up` and `Alt+Down` (JetBrains moves to the previous and next member with these).
- Jump to the folder of the playing track:
  `Ctrl+Shift+G`.
- Focus the folder picker `Alt+1` and the track list `Alt+2`,
  the way JetBrains opens its tool windows.
- Inside a focused list:
  `Up`,
  `Down`,
  `Home`,
  `End`,
  `PageUp`,
  `PageDown` move the focus ring,
  `Enter` plays the row,
  `Space` on a list keeps play and pause,
  a letter key moves to the first folder starting with it.
- Open a folder with the system dialog:
  `Ctrl+Shift+O`.
- Rescan the library:
  no binding (D113 removed `F5`;
  the library refreshes by itself).
- Quit (desktop):
  `Ctrl+Q`.

On the focused track row,
or the row the menu is open on:
- Open its menu:
  `Menu` key or `Alt+Enter` (D114 replaced `Shift+F10`,
  which is Run in JetBrains).
- Move to trash:
  `Delete`.
  Copy path:
  `Ctrl+Shift+C` (JetBrains copies the path with this).
- Show in file manager:
  `Ctrl+Shift+E`.
  File details has no dedicated key (D114:
  reach it through the menu).
- With the menu open,
  `Up`,
  `Down` and `Enter` choose a row and `Escape` closes it.

Pages:
- In Settings,
  `Enter` opens the focused row;
  in the template editor `Ctrl+Enter` applies and leaves,
  and `Escape` leaves,
  and `Ctrl+Shift+Backspace` resets the template to its default.
- In Search,
  `Up` and `Down` move through the results,
  `Enter` opens the focused result,
  `Escape` leaves.

Search also opens on a double tap of `Shift` (JetBrains Search Everywhere):
two presses and releases of Shift within 400 ms with no other key between them,
on the player page only.
Settings and the template editor are modal pages
where Search is not offered,
so `Ctrl+F` and double Shift do nothing there (a human correction of 2026-10-11).

Key hints (asked for by the human on 2026-10-11):
while the modifiers of a shortcut are all held down,
every control
that has such a shortcut shows its key as a small badge on or beside it,
for example `F` on the Search button while `Ctrl` is held,
and `Alt+Left` style remainders such as `Left` and `Right` on the seek controls while `Alt` is held;
holding more modifiers narrows the badges to the bindings that use them.
The badges appear after the modifiers have been held for 300 ms,
so quick chords never flash them,
and disappear when any required modifier is released.
Badges never take pointer input and do not move other content.

Discoverability:
the shortcut is shown in each menu row and in the tooltip of every button that has one.
A command palette on `Ctrl+Shift+A` (JetBrains Find Action) that lists every action with its shortcut is wanted and
is a later item,
because it is a new screen.

Bare keys never fire while a text field has focus,
and the playback keys follow D102's focus rule.
Every shortcut is covered by an end-to-end test that presses the real keys through the nested compositor and reads the
resulting state,
which is the second reason for this decision.

#### Keep a wheel-scrolled track under the pointer (2026-12-17T00:56:33-05:00)

The owner reported a second selection jumping back to the previous track or its neighbor.
"Right pane desktop wide screen,
playing."
The owner specified "wheel."
and chose "Include it in 0.1.16 after its checks pass".

Codex reproduced the jump in a 1280 by 644 desktop window at scale 3.
With focus on the deck and track 1 playing,
scrolling the list by 720 logical pixels brought track 12 under the pointer.
Clicking selected track 12 but also moved focus to the list.
The keyboard reveal then moved the viewport back to offset 0.
Another click at the same location selected track 2.
With focus already on the list the pointer kept its target.
These results explain the jump and the repeated click.
They do not establish that a single click sent a different index from the one under the pointer.

A row click now selects the keyboard target without requesting a scroll.
In the running player both clicks left the offset at 720 and the second paused track 12.
Tab and the list keys still reveal the keyboard target.
The release review identified a second path when returning to the window after scrolling.
Codex reproduced the same offset change in a window activation test.
Window activation restores the focus zone without asking the track list to reveal a row.
The owner reported that the published desktop build appeared to work.
The wheel replay on that build was checked by Codex.

### D107. True-peak analysis progress is a system notification, never an in-app banner (2026-10-11)

The human said the analysis banner should never block anything,
changed their mind about the bar,
and asked for a system notification with a progress bar,
noting that both Android and KDE can show one.
This supersedes D26's 56dp bottom bar and D13's appearance and disappearance of that bar on both platforms:
the player screen draws no analysis indicator and reserves no space for one,
so nothing it shows can cover or move content.

The orchestrator decided the details on the human's standing instruction to decide remaining questions:

- The notification is titled `Analyzing true peak`,
  its text is the count `412 of 1,218`,
  and it shows a determinate progress bar.
  It is silent,
  low priority and ongoing while analysis runs,
  and it is removed when analysis finishes.
- D26's Pause and Resume control stays as the action button on the notification,
  with the same temporary-pause reading
  that D84 records.
- Android posts it on its own low-importance channel.
  Android 13 and later need the notification permission:
  the app
- asks
  for it once,
  when the first analysis starts,
  and if it is declined the analysis runs without any indicator.
- Linux desktop on KDE Plasma reports it as a Plasma job through `org.kde.kuiserver` (the job view that Dolphin's
  compress action uses and that the human's own `compress-to-sqfs` service menu script drives):
  the notifications applet shows the app's name and icon,
  the title `Analyzing true peak`,
  the count as the info line,
  a determinate bar with the percent,
  and a native Pause button (the job is suspendable,
  not killable,
  because D84 keeps analysis non-optional).
  Where `org.kde.kuiserver` is absent,
  Linux falls back to one freedesktop notification replaced in place,
  with the progress hint,
  updated at a limited rate.
  Where neither answers,
  analysis runs without an indicator.
  macOS and Windows get the same behavior through their own notification APIs in a later step.
- The taskbar progress of the desktop app (the `LauncherEntry` hint) keeps its own meaning and is not changed here.

### D108. The OS accent is the theme root and every derived color is computed in OKLCH (2026-10-11)

The human confirmed that the desktop has to follow the OS accent as A3 says (it did not:
`ui/theme.slint` used fixed primaries),
and stated that every color manipulation after a root color is obtained must be done in OKLCH.
Obtaining the root color is not a manipulation,
and it is the only thing taken from the platform on either system:
the desktop root is the portal,
Windows or macOS accent that Slint 1.18 exposes,
and the Android root is the system accent
(on API 31 and later the middle tone of the system accent palette,
`android.R.color.system_accent1_500`;
the human corrected an earlier reading of this record that kept the platform's own `dynamicLightColorScheme` and
`dynamicDarkColorScheme` roles,
so Android's HCT-derived roles are not used).
From the root,
on both platforms,
everything the app derives (tonal steps,
container and on-container roles,
hover and pressed layers,
mixes with neutral,
match highlights as in D59,
gradients and any lightening or darkening) is computed by moving lightness,
chroma and hue in OKLCH and converting back to sRGB with gamut handling.
It is never computed by sRGB mixing or by HSV or HSL operations,
such as `Color.brighter`,
`Color.darker` or `Color.mix` in Slint,
or `lerp` and `copy(alpha)` on sRGB values in Compose.
When no accent is available the fixed baseline from the Fold captures is the root and the same derivation applies.
Alpha-only layering (state layers over a surface) is allowed because it does not change a color's lightness,
chroma or hue.

Retune of 2026-10-12 under B4 (the orchestrator's decision,
open to the human's veto):
counting the 8 and 12 percent state layers,
four drawn light-scheme text pairs of the old fixed baseline were below 4.5.
The fixed light baseline moved by lightness only in OKLCH:
primary `#4E5E8B` to `#455481` (delta-E 3.46),
on-surface-variant `#5C5E6A` to `#585A65` (1.48) and the search match fill `#CFD9F0` to `#C9D2E9` (2.08).
Dark is unchanged.
Primary is not fitted on the hovered and pressed deck-segment fills because primary text is never drawn on them.
Rust and Kotlin share one fixture of 52 roots in both schemes that a test on each side checks.

### D109. The single-pane Settings is one full-width column with 16dp margins (2026-10-12)

The human asked for the stock Android Settings layout to be measured on the owned Pixel 9 Pro Fold with its display size
changed only through Settings (and Developer options' Smallest width as the fallback),
then on a Pixel Tablet,
and said
that if neither shows two panes the conclusion is that two-pane Settings does not exist.
It was measured with a headful emulator (record outside this repository,
in `~/temp/agent/agent-settings-ref3/notes.txt`):
stock Settings of the Play-store Android 17 image shows one full-width column at every size tried,
from 320 dp to 1200 dp on the Fold's inner display (default 851 dp),
at all five Display size steps,
on the folded cover (443 dp),
and at 1101,
1280 and 1506 dp on a Pixel Tablet.
The first conclusion drawn from that,
that two-pane stock Settings does not exist,
was wrong and is withdrawn:
a later round with the human's instruction to set the large-screen option found that the split is gated by the system
properties `persist.settings.large_screen_opt.enabled` and `persist.settings.large_screen_opt_for_dp.enabled` (either
one;
read once per Settings process in `ActivityEmbeddingUtils`),
which a production build such as the Play-store image does not let a shell set;
on a rootable image (`google_apis_ps16k`,
API 37.1,
`userdebug`) setting one gives two panes at 720 dp current width and above.
Measurements of that stock two-pane form are outside this repository,
in `~/temp/agent/agent-settings-ref3/round4/`:
list pane 0.3632 of the window,
rows 72.6 dp,
selected row filled in the detail pane's color as a pill of about 27.5 dp corners,
no divider,
cross-fade when the selection changes,
the detail pane starting on the first destination,
a sub-page in the detail pane gets a Navigate up button.
They are the reference for D110,
not the target:
D110 overrides the ratio on a crease and the tinted backgrounds.

The music player's Settings page therefore has one form on every window width,
following the measured stock layout:
the list is full width with no maximum column width and no centering (this replaces the 640 dp centered column of the
earlier redesign),
16 dp side margin so a card is the page width minus 32 dp,
rows 72 dp tall with a 40 dp circular icon at x = 32 dp and the title at x = 84 dp,
2 dp between rows of one group and 16 dp between groups,
with the group corner rounding already built.
The human then rejected Google's tinted backgrounds ("the non-transparent gray-ish bg is uncalled for;
everything should be in one color,
white or black"):
the page,
the header,
the cards and the rows all use the one canvas color of the player,
pure white in light (D34) and pure black in dark (D41),
with no separate page tint,
card fill or header band
(this removes the `settings-page`,
`settings-card` and header-band tokens of the earlier redesign).
Groups and rows are therefore separated by the spacing above and by their text and icons alone,
with no fill,
border or divider line (the divider lines were already removed on 2026-10-11),
and the group corner rounding survives only as the shape of the pressed,
hovered and selected states.
Fills that carry state or an icon are not backgrounds in this sense and stay:
the 40 dp icon circle and the selection fill of D110,
each a role derived from the accent under D108.
The music player's template rows (D87 and D99) had no icon;
the human asked that an icon be picked for each from Material Symbols and embedded,
so every row has the stock leading icon and keeps the 72 dp two-line height.
The orchestrator picked `queue_music` for the Track rows template and `play_circle` for the Playing track template,
in the Outlined style at weight 400 on the 24 px grid,
drawn in a 40 dp circle filled with the secondary container role
(D108 derivation) with the icon in the on-secondary-container role.
They are embedded as vector path data in each app,
with no icon font,
no download and no network access at run time,
the way the app already embeds its other icons;
the Material Symbols license (Apache 2.0) text goes under `LICENSES/`
and the README names the source.

#### Appearance and Settings icon colors (2026-12-17T02:58:46-05:00)

The owner requested "Use colorful settings row icons with predefined colors."
and clarified "No,
not white symbol.
Oh right look at my phone for inspiration."
Codex measured the Pixel 6 Settings icon pairs and assigned them by category.
Keep the same circle and symbol colors on both platforms,
in both themes and during selection.

- Templates uses `#67D4FF` and `#004D68`.
- Playback uses `#FFAEE4` and `#8D0053`.
- Appearance uses `#FFB683` and `#753403`.
- About uses `#A1C9FF` and `#04409F`.

Only leading icons change.
Selection still has its fill and bold title.
Appearance follows Playback and precedes About.
The owner chose "Keep Android on system sizing.
Put only Invert theme under Appearance there
and keep the expandable size controls on desktop."
Both apps remember the Invert theme switch.
It starts off and flips the active scheme when on.
Desktop Text size starts collapsed and opens in place to show the existing controls and reset.

### D110. Settings is two panes of half the screen each when unfolded, and its text dodges the crease (2026-10-12)

The human has seen Google's two-pane Settings and does not fully agree with it,
and decided that this player's Settings still takes two panes on the unfolded screen,
each exactly half of the screen,
with text kept out of the crease.
This replaces D109's "one form on every width" for the wide case;
D109's measurements,
row geometry and icons stand for the list.

- Wide means the same condition under which the player shows two panes (the unfolded Fold inner display on Android,
  a window of 600 px or more on desktop).
  Below that,
  Settings stays the single full-width page of D109,
  where a tap on a row opens that template's editor page and Back returns.
- Wide:
  the left pane is the Settings list of D109 (heading,
  rows with icons,
  72 dp rows,
  group rounding) and the right pane is the editor of the selected row (D89 to D99),
  shown in place so selecting a row never navigates.
  On a device with a crease the panes are exactly half of the window each.
  The human then added that a device without a crease does not need that:
  whether the device has a crease is detected through the platform API (on Android the
  Jetpack WindowManager `FoldingFeature` of a vertical fold or hinge,
  from `WindowInfoTracker`;
  the desktop knows of none,
  see D210),
  and without one the split follows the platform default ratio,
  which the orchestrator reads as the stock Settings value
  `config_activity_embed_split_ratio` = 0.3636 for the list pane that the stock Settings APK ships.
  The human confirmed on 2026-10-12 that 0.3636 is the ratio on a device without a crease;
  the setting is closed.
  No row or editor moves when the selection changes (the same stability as the Folders panel).
  The selected row is shown with a filled selection shape in the secondary container role plus a bold title (two
  channels,
  not color alone),
  and the first row,
  Track rows,
  is selected when Settings opens so the right pane is never empty.
- Crease:
  only on a device where the API reports a crease.
  E2 governs there.
  Text,
  labels and other informative marks
- in either pane keep a clearance of `max(7.5 mm, crease width)` in total across the center,
  shared half to each pane,
  measured in physical units and never stored as a fixed dp value;
  backgrounds,
  row and card containers,
  hit regions and the selection fill may span the center.
  Where a row's title would reach the band,
  it ends before the band (ellipsis) and the right pane's content starts after it.
  The player knows of no crease on a desktop (D210),
  so there the split follows the default ratio and the clearance is the pane's ordinary 16 dp inset.
  The same holds for a tablet or any other large screen whose API reports no crease.
- Back closes Settings in the wide form and in the single form alike,
  and in the wide form Escape closes it too.

### D111. Search works while scanning is still running (hard requirement, 2026-10-12)

The human stated it as a hard requirement on Search:
it must still be functional while the library is still being scanned.
It binds both platforms and whatever engine D47 to D74 end up on:

- Search is available from the moment any track is known.
  It is never disabled,
  hidden or replaced by a scanning state,
  and the analysis sweep (D84) never gates it either.
- Each keystroke searches every track known at that moment.
  While the scan keeps adding tracks,
  the open Search page refreshes its results in place,
  keeping the query,
  the caret and the scroll position,
  and without moving a row the user is about to tap.
- Neither the scan nor the sweep blocks a keystroke:
  the index takes track additions incrementally in small batches,
  no
- lock
  or transaction is held across a scan batch,
  and the per-keystroke latency target holds while scanning,
  as it does at rest.
- The requirement is tested with a scan that is deliberately slow,
  on both platforms,
  by typing while tracks arrive and
  checking that results appear for the tracks already known and later for the new ones.

### D112. Search runs on an in-memory index, not on Turso search (2026-10-12)

The human suggested replacing the app's own search algorithm with Turso's built-in search.
Both Turso mechanisms were measured against D47 to D74,
D111 and the 1,000,000-track bar (scratch record outside this repository,
in `~/temp/agent/agent-tursofts/`):

- Turso's two ways to search are full-text search (Tantivy,
  `USING fts`) and vector search.
  Neither is exact for the
- rules without Rust re-applying them:
  FTS has no custom ranking or rerank hook (only `fts_score` ordering is pushed into the index;
  any other `ORDER BY` makes SQLite sort every candidate,
  which measured seven to ten times slower than Rust at 1,000,000),
  and `fts_highlight` highlights whole tokens only and returns tagged text,
  not ranges.
  Vector search is similarity,
  not containment:
  no query had an exact result at the 500 cap,
  and exact results needed k at or above the match count at 250 to 390 ms per query;
  the only vector index (`toy_vector_sparse_ivf`) built 200,000 rows in 209 s.
- Turso FTS with word-start grams does satisfy the rules (parity 44 of 44) and stays usable while a scan adds tracks,
- but it still needs the same in-memory table of normalized names,
  adds a 186 MiB index file,
  a 26 to 33 s rebuild and multi-second write transactions at 10,000-row batches,
  needs the `turso_core` source patched to compile on the newest nightly,
  makes the Android library 26 percent larger,
  and is experimental.
  In 0.8.2 a plain `ORDER BY ... LIMIT n` over
  an FTS-matched table returns wrong rows unless written `LIMIT n OFFSET 0`.

This is **written by an agent**.
Decision (the orchestrator's,
on the human's standing instruction to decide,
open to the human's veto):
Search uses an in-memory index of normalized names in each app,
with first and second character buckets,
a best-500 list per first character,
off-thread batch normalization with an append-only write lock,
search on a worker thread,
and a refresh signal
after every batch so open results update in place (D111).
Turso stays the store of the peak cache only.

### D113. Refresh and re-analysis are automatic and never exposed to the user (2026-10-12)

The human said that refreshing the library and re-analyzing true peaks must always be handled perfectly by the app and
not be exposed as user actions.
This supersedes D12's menu entry "Re-analyse true peak" (the last manual entry point) and
the D106 rows `F5` (rescan) and `Ctrl+Shift+F5` (re-analyse).

- No rescan or re-analyze command exists anywhere in the user interface,
  keyboard map,
  menus,
  tooltips or settings,
  on both platforms.
  Trash and Undo keep reloading the library internally.
- The library follows the disk by itself:
  changes are detected and applied without a user action (desktop:
  the live watcher with its catch-up rescan;
  Android:
  observers of the source plus a reload when the app returns to the front).
- Analysis follows the files by itself:
  a new,
  replaced or edited file (its fingerprint changed) is measured again,
  a
- file
  that failed to decode is retried when the library next changes or the app next starts,
  and a failure is reported once per file in plain words (D83) instead of offering a retry button.
  Current state (note added 2026-10-14):
  on Android the report is a system notification,
  not a D83 message (D123).
- The D107 notification stays the only analysis surface.

### D114. The track menu opens with Menu or Alt+Enter, and every menu row has an access key (2026-10-12)

The human noticed that `Shift+F10` is Run in JetBrains' keymap,
which D106 uses as its tie-breaker.
Decided by the human:

- The track row's menu opens with the `Menu` key or `Alt+Enter` (JetBrains' key for the actions on the item under the
  cursor).
  `Shift+F10` is not bound.
- File details has no dedicated key;
  the menu reaches it.
- Every menu row has an access key,
  as JetBrains and desktop menus do:
  one letter per row,
  drawn underlined in the row label (a second channel besides the letter itself is the underline),
  and pressing the letter while the menu is open runs
  that row and closes the menu.
  Letters are unique within the menu,
  chosen from the row's own words (for example Play,
  Shuffle from here,
  Details,
  Copy filename,
  Show in file manager,
  Move to trash),
  and the rows' `Up`,
  `Down`,
  `Enter`,
  `Escape` keys stay.
  On Android the access keys work with an attached keyboard.

### D115. Readings made while fixing the list defects (2026-10-12)

This is **written by an agent**.
The orchestrator's readings of earlier decisions,
adopted from the desktop lists work and open to the human's veto:

- D22 and C1:
  the scrollbar's grab zone is 12 px across the scroll axis (D22),
  and the thumb is never shorter than 48 px along it (C1).
  The thumb widens from 4 to 8 px on hover or drag,
  so state is shown by color and width.
- D31:
  names take the width they need,
  up to the pane.
  A longer name ends in an ellipsis,
  with the full name as a
- tooltip
  (only while it is cut) and as the accessible label.
  A highlighted Search match is never the part that is cut.
- D1 and D18:
  the Shuffle segment keeps the width of "Shuffle Camellia" for every folder name,
  so the deck never re-lays itself out while the user browses;
  a longer name gets the middle ellipsis on the name only.
- D28:
  each writing system after the first starts with a 1 px hairline in the rail,
  which also separates look-alike
- Latin,
  Cyrillic and Greek letters.
- D36:
  the playing row carries a 4 px bar in the primary role on its left edge besides bold and the soft fill,
  so the emphasis does not depend on the script of the title.
- The Hangul syllable that renders as two jamo in some sessions is a font fallback gap,
  not an app or renderer defect:
  `doc/troubleshooting/slint-hangul-split-jamo-droid-sans-fallback.md`.
  Open question:
  bundle a Hangul-capable font.

### D116. No bundled Hangul font, and no optimized test profile (2026-10-12)

This is **written by an agent**.
Two questions left open by earlier work,
decided by the orchestrator on the human's standing instruction to decide,
open to the human's veto:

- No Hangul font is bundled.
  The app already depends on system fonts for every CJK script (Inter has none),
  so bundling one script would be inconsistent and a full CJK bundle costs tens of megabytes.
  A session whose fontconfig picks a fallback without that syllable shows it as two jamo;
  the cause and the Slint constraint are in `doc/troubleshooting/slint-hangul-split-jamo-droid-sans-fallback.md`.
- `[profile.dev]` and `[profile.test]` keep their defaults.
  An `opt-level = 1` test profile ran a 771-test suite in 3.99 s instead of 8.9 s in one sandbox,
  but made a cold dependency build 12.5 minutes instead of about 4,
  and that cold build hits every fresh worktree and CI run.
  Revisit if the suite grows.

### D117. A focus ring is only a ring, drawn the way Firefox draws it but hugging the element (2026-10-12)

The human asked that focus rings look like what HTML and CSS draw,
except that CSS rings are rectangles and ours hug the element,
that a focus ring be merely a ring with no other change such as a background color,
and,
when told that browser default outlines are broken lines,
that the app follow whatever the latest Firefox desktop source does.
The source
(mozilla-firefox/firefox,
`layout/style/res/ua.css` rule `:focus-visible { outline: 1px auto; }`,
painted by `Theme::PaintAutoStyleOutline` in `widget/Theme.cpp`) draws two solid rings,
not a broken line.
This replaces the "2 px ring plus the state layer" wording of D106 and the focus fill of the earlier focus work.

- The ring is the pair Firefox paints:
  an inner ring 2 px (dp on Android) wide in the `primary` role,
  flush against the element's edge (Firefox's default `outline-offset` is 0,
  so there is no gap),
  and an outer ring 1 px wide in the `on-primary` role around it,
  which keeps the ring readable on any surface because `on-primary` contrasts with `primary`.
- Both rings are solid and follow the element's own shape:
  the inner ring's inner radius is the element's corner radius
  and each ring's outer radius is the radius plus the widths inside it,
  so a pill stays a pill,
  a circle a circle and a rounded rectangle keeps its curve;
  an element with square corners gets a 2 px outer radius,
  as in Firefox.
- The ring is drawn outside the element,
  is never clipped by a parent and never moves content.
- It appears for keyboard focus only (CSS `:focus-visible`).
- Focus adds no fill,
  tint,
  state layer,
  bold or size change.
  Hover and pressed keep their own state layers.
- The human chose Firefox over Chromium on 2026-10-12.
  Chromium draws the same two solid rings (2 px next to the
- element,
  1 px outside,
  flush) in a neutral focus color with a white or #101010 outer ring;
  it was rejected because it carries no accent and its neutral pair conflicts with D118.

Amended 2026-12-04 by the owner's answer of 2026-12-04T06:11:56-05:00
("Accent ring,
inverse primary (Recommended)"):
on the Undo and notice pill,
which takes the inverse surface colour (D8 as amended 2026-12-04),
the near ring takes the inverse primary role,
the accent colour the pill's Undo label takes,
and the outer ring the inverse surface role,
the pill's own colour.
On that pill the `primary` ring reaches only 1.725 to 1 in light mode and 1.362 to 1 in dark mode,
under the 3 to 1 the focus ring tests hold the near ring to on every surface,
while the inverse primary holds at least 4.5 to 1 on the pill at rest for every accent the theme tests sweep.
The options put beside it were the pill's neutral text pair
(the inverse on-surface near and the inverse surface outer),
which passes 3 to 1 but carries no accent,
the reason this record turned Chromium's ring down,
and keeping `primary` and `on-primary`,
which fails 3 to 1 on the pill.
The widths,
the shapes,
the focus-only rule and the no-fill rule stand.

### D118. Grays are always accented unless the root color is completely neutral (2026-10-12)

The human decided that every gray the app draws carries the accent's hue,
unless the root color itself has no hue at all.
This narrows D108's near-gray rule and D41's stable neutrals.

- A root is completely neutral only when it has no chroma at all (its three 8-bit channels are equal).
  Then every gray
- is a true gray.
  A root with any chroma,
  however small,
  gives every gray the root's hue;
  a nearly gray root is not treated as gray.
- The tint of a gray is the role's own tint (it does not shrink when the root is weakly chromatic and does not grow when
  it is vivid);
  accent roles still scale with the root's chroma.
- Pure black and pure white (the canvas of D109) are not grays and stay as they are.
  The dark deck,
  the rail seam,
  the outlines,
  the surfaces and the text variants are grays and take the tint,
  in both schemes and on both platforms,
  from the same derivation and the shared fixture.

#### Raise the dark playback deck (2026-12-17T02:40:55-05:00)

The owner requested "5% addition in oklch lightness" and confirmed "Leave light mode as it is.
Only the dark deck gets more separation."
On Android and desktop add 0.05 to the dark deck's OKLCH lightness,
from 0.1463 to 0.1963.
Keep the existing chroma and hue rules,
black canvas and selected track color.
Keep the light deck at 0.9669.
[Issue 7018](https://github.com/Aquaticats/Monochromatic/issues/7018) tracks a future light mode review.

### D119. Context menus sit on the pure canvas color (2026-10-12)

The human decided that the background of a context menu is pure white in the light scheme and pure black in the dark
scheme,
the same canvas color as D109,
with no tint.
The menu stays distinguishable from the content under it by its existing boundary (outline or shadow),
not by a fill;
if it has none,
it gets a 1 px outline in the `outline-variant` role,
because a pure black menu over a pure black page would otherwise have no edge.

### D120. Focus ring on filled elements and clipped rows, and the dead page controls (2026-10-12)

The human answered three questions raised by the D117 build.

- An element filled with `primary` (the desktop Play circle,
  the first-run primary pill) keeps the D117 ring as written:
  the 2 px `primary` near ring merges with the fill and only the 1 px `on-primary` outer ring shows.
  There is no per-element color swap,
  gap or inside ring for them.
- Rows and fields that sit flush inside a clipped list (track rows,
  folder rows,
  Search results,
  template editor fields) draw the same two rings just inside their own edge,
  because an outside ring would be clipped by the list.
  This is the only exception to "outside the element" in D117.
- The Android page-control chain (`FoldablePageControls.kt`,
  `LedPageControls.kt`,
  `PageControlStyle.kt`,
  the `pageTabs` block in `MainActivity.kt`,
  the session-store style functions and their tests) had no callers and is deleted,
  which removes the last opaque gray literals outside D118's derivation.
  Current state (note added 2026-10-13):
  the human approved the deletion on 2026-10-12 and `1635237e73` made it,
  but that commit left `LedPageControls.kt` as a 24-line stub holding `ledSelectedFill`.
  The stub is gone too,
  and with it the Compose OKLCH adapters in `OklchComposeColor.kt` (`mixOklchWithNeutral`,
  `OklchNeutralMix`,
  `withOklchAlpha`,
  `oklchGradientStops`,
  `OKLCH_BLACK_LIGHTNESS`,
  `OKLCH_WHITE_LIGHTNESS`),
  which only the stub and `OklchColorTest.kt` still called;
  the adapters and that test file are deleted.
  The only OKLCH code left in the Android app is `core/OklchColor.kt`,
  called by `core/ThemeRoles.kt`.
  The page-control runbook,
  fold plan and handover under `doc/` are deleted for the same reason,
  and the Android README no longer describes the styles.
  Desktop has had no page-control styles since the `AppWindow` replacement of 2026-10-10.
- D118 as built also floors accent chroma at the largest gray tint of the scheme for every non-neutral root,
  so no accent is grayer than a gray;
  this is the orchestrator's reading and stays open to the human's veto.
- Update,
  2026-10-14 (D130):
  the first build of the flush rows' ring started the box at the crease clearance and held the text 8 dp from the ring,
  which pushed row text right of the heading column beside the crease.
  The box spans the pane and the text takes the heading column;
  D130 states the rule.

### D121. Closed veto windows: accent floor, AA retune, Turso bugs, targetSdk (2026-10-13)

The human answered four questions that had been open as orchestrator adoptions.

- The accent chroma floor of D118 stays:
  for a non-neutral root,
  accent chroma is at least the largest gray tint of the scheme.
  A completely neutral root keeps accents at chroma 0.
- The D108 light retune stays (primary `#4E5E8B` to `#455481`,
  delta-E 3.46;
  on-surface-variant `#5C5E6A` to `#585A65`;
  match fill `#CFD9F0` to `#C9D2E9`),
  so the D108 veto window is closed.
- The two Turso bugs written up in issue 678 are not filed upstream for now;
  nothing is published under the human's identity until they ask.
  D112 (in-memory index) stands.
- Android `targetSdk` stays on 36 with no extra emulator passes for API 33,
  34 and 36;
  D107 on those levels remains unverified.

### D122. The report of a file that cannot be played is a system notification, not an overlay (2026-10-14)

The human asked for it:
the in-window message "`name` can't be played."
appeared at launch for a library file that could not be decoded,
and it was misplaced on screen.
The owner chose a desktop notification and later specified how long to remember each warning.

- D83's overlay no longer carries the unplayable-file message.
  The window draws nothing for the report;
  the row keeps its "Can't be played" mark,
  which stays as the only in-window sign (D113's mark and its removal when a peak is measured are unchanged).
- Why:
  the report happens at launch and during sweeps,
  not in answer to anything the person just did,
  so it belongs in
  the desktop's notification area (D107's reasoning for the analysis indicator) and not on top of the player.
  D113's rule of one report per file in plain words stands;
  only the surface changes.
- Linux sends one `org.freedesktop.Notifications.Notify` call per report:
  the app's name,
  icon and desktop entry,
  the fixed title `Cannot play a file` (it names no file and no folder),
  the old wording as the text (one file named;
  several collapse to a count that names the first,
  D9),
  normal urgency,
  the server's default expiry and no action buttons.
  Files in one engine report give one notification.
- The desktop remembers a successful notification until the file changes or recovers.
  A repeated report,
  another folder open or restarting the app leaves the warning quiet.
  The version is the same path,
  size and modification time used by the peak cache.
  Missing metadata limits suppression to this process.
  Each failed row still gets its mark,
  regardless of notification history.
- The call runs on its own thread with its own session bus connection and a bounded wait,
  so the engine and the window never wait on the bus,
  and a failure here never disables the analysis indicator (D107) or the other way round.
- When the notification cannot be posted (no bus,
  no notification service,
  any failure) nothing is shown in the window:
  one warning is logged and the row mark is the only sign.
  There is no in-window fallback in any case.
- Platform limit:
  macOS and Windows have no notification code yet (the analysis indicator has none either,
  D107 leaves it to a later step),
  so there the row mark is the only sign and the unplayable-file message is not shown at all.
  This was not run on either system.
- What stays an overlay:
  every other D83 message,
  including the removed-file message (`file_gone_message`) and the file-action errors.
- Android is handled in D123.
#### Desktop playback and notification history (2026-12-17T11:15:23-05:00)

The owner chose "Notify once per unchanged file" and "HE-AAC uses an installed FFmpeg on desktop,
without bundling it."
This replaces the per-run interpretation in D122 and amends D113 and D128 for desktop.
The notification service must accept the message before the player saves a record.
A cached peak can describe the track when its decoder is no longer available.
Only a new successful decode with a peak clears the row mark and saved warning.

An unsupported HE-AAC track in MP4 can use FFmpeg through the same desktop audio source as peak measurement.
The implementation streams audio.
It does not rewrite the library or bundle a decoder.
On a long track,
probing different positions started a separate process for each seek.
The current-track worker now takes a single sequential pass for this decoder.
Normal playback still supports seeking.
Codex verified both paths on Linux.
This record cites no owner acceptance of the build.

### D123. On Android the analysis-failure message is a system notification, never an in-app message (2026-10-14)

D219 ended one part of this:
a song that cannot be played says so in its row on Android too.

The human decided that only the report of files whose true-peak analysis failed (D113) leaves the app's own message
overlay (D83) on Android;
the desktop app makes the same move under D122 on its own branch.
An analysis failure is an event the human did not ask for,
and it can appear while they are in another app,
so an in-app message that waits for a screen (the D113 hand-off) was either missed or arrived long after the sweep.

- The service that ran the sweep posts one system notification when the failed files are first reported,
  the same moment the in-app message used to appear.
  Several files in one report give one notification.
  A file keeps the D113 once-per-file rule (the sweep ledger tells the first failure from a repeat),
  so a repeat failure posts nothing.
- The wording is the old message word for word:
  `Could not analyze <file>.` as the title and
  `Its file could not be decoded. The app tries again when your library changes.` as the text;
  several files collapse to
  `Could not analyze 3 files, including <first>.` with `They could not be decoded.` and the same retry sentence.
  The text is shown expanded,
  so the retry sentence is not cut off.
- It is a separate notification on its own channel (`analysis-failure`,
  "Analysis problems") with its own id,
  never the D107 progress notification,
  which is neither replaced nor removed by it.
  The channel has low importance,
  which Android words as "Makes no sound":
  the event is not urgent,
  so no sound and no heads-up,
  and the notification waits in the shade.
  It has the app's small icon,
  cancels itself when tapped,
  has no action buttons,
  and tapping it opens the app.
  A later report replaces an earlier one that is still unread,
  as the in-app message did.
- What stays in the app:
  the tap-time message `Could not play <file>` (the track the human just tapped could not be
  opened) is a reply to their own action and stays an in-app message exactly as in D83.
- No fallback:
  when the notification cannot be posted (the notification permission is denied on Android 13 or later,
  notifications for the app are turned off,
  the channel is turned off,
  or the post itself fails),
  the app does not show the message in the app.
  It writes one warning line to the log (the reason and the number of files,
  no file names) and shows nothing.
  The failure then reaches only the log,
  and the failed file keeps no mark on its row on Android either.
  A failure to post never crashes the sweep or blocks it.
- Consequence:
  a person who declined the notification permission at the D107 prompt never hears about an undecodable file,
  as they never see the progress indicator either.

This amends D113's statement that a failure is "reported once per file in plain words (D83)":
the report is now this notification,
still once per file.
### D124. A row click or tap selects, the selected row toggles play (2026-10-14)

The human decided this on 2026-10-14,
after asking that clicking a track always select it when it is still unselected,
and that clicking a selected track toggle play and pause.
It reverses the earlier README text that said a click on a row other than the playing one,
and a tap on any row on Android,
played it at once.

- A click,
  a tap or Enter on the focused row of a track that is not the current track only selects it.
  The row becomes current,
  the deck shows it,
  the track is loaded paused at its start,
  and any playing track stops.
  The desktop `Command::SelectIndex` always did this;
  its UI wiring `play_row` followed it with `Play`,
  and that follow-up is removed.
  Android gets `PlayerController.selectIndex` (queue cursor,
  engine pause,
  paused load).
- A click,
  a tap or Enter on the current track toggles play and pause,
  whether it is playing or paused.
  Android calls the deck's `togglePlay`,
  so a current track that was restored from the saved session and never started starts,
  and a current track whose load failed is loaded again on the next tap.
  Desktop first differed on a failed load:
  its `load_current` skipped an unreadable file and reported it,
  so selecting such a row moved the selection to the next playable file.
  The human ruled otherwise the same day,
  and D128 makes desktop keep the unreadable row selected like Android.
  Android's `PlayerController.activateRow` holds the whole rule,
  and the host only forwards the tap.
- The Play item of the track menu keeps starting a track at once (desktop `play_row_now`,
  Android `playIndex`);
  it is an explicit Play,
  not a row click.
  Search results were left open when this decision was taken;
  the human ruled the same day that they follow this rule
  (D127).
- The folder and letter rails,
  long press and the right click are not track-row selects and are unchanged.
- A tap during the first library load keeps its choice as before,
  because `selectIndex` loads the track,
  and the loaded track is what `finishLoad` keeps.
- D129 adds the Auto-play on select setting:
  with it on,
  selecting a track that is not current also starts it.
  The D124 row-click rule is the default.
### D125. The folder names list shows no scrollbar (2026-10-14)

The human asked that the scrollbar on the folders panel go,
because the panel has several other ways to say where the user is.
This amends D22:
the desktop folder names list,
the column right of the letter rail,
draws no scrollbar on either input,
neither the always visible draggable bar for the pointer nor the fading bar for touch.

- The panel already shows position without a bar.
  The selected folder is primary,
  heavier and carries a 2 px bar on its bottom edge (D31).
  The letter rail (D17) circles the letter of the current folder's cell,
  and the names run in rail order under a heading for each cell (D28),
  so the heading in view says where in the alphabet the list is.
  The list order is the alphabet itself,
  and a scrollbar would add a length that D17 and D23 say the user is not meant to care about.
- What stays for moving the list:
  the wheel,
  a touch drag,
  the keyboard (Up,
  Down,
  the page keys,
  Home and End scroll the ringed folder into view),
  a rail tap that scrolls to its cell,
  and the reveal of the selected folder after Search,
  a shuffle or a folder key chord (D79).
  None of them changed.
- The names keep the 16 px right inset of the Android list (`NAMES_END`),
  so names wrap and end where they did before.
  Only the 12 px grab zone constant and its comment went.
- Other lists keep D22:
  the track list,
  Search results,
  Settings and the template editor still draw the always visible
  12 px bar for the pointer and the fading 4 px bar for touch.
  The rail already had none.
- The folder names still record whether the last pointer event was a touch,
  because the bars of those other lists follow the last input the app saw.
- Android needed no change:
  `FolderPickerPane.kt` draws no scrollbar and no scroll indicator on the names.
- Tests:
  two window tests in `desktop-app/src/ui_lists_window_tests.rs` assert that the picker has no scrollbar in the
  wide and the folded layout on both inputs,
  while the track list keeps its own bar in the wide layout.

### D126. The Search page is restyled on Android within the earlier decisions (2026-10-14)

How the playing song is marked among the results now stands in D219.

The human accepted option 1 of `doc/planning/android-search-page-refresh.md` ("Restyle within decisions") after the
proposal compared the Search page with the stock Search screen of Android Settings,
and ruled on its conflicts.

- Direction:
  restyle our own composables inside the accepted decisions,
  with no new color role and no new library component.
  R2 of the proposal is adopted as part of it:
  the header is the canvas color,
  not the `surfaceContainerHigh` band,
  and the divider uses `outlineVariant`,
  not `outline`.
  D48 keeps its anatomy (72 dp header,
  Back,
  query,
  Clear,
  divider);
  only the fill and the divider role change.
- No section labels:
  results stay one list mixed by relevance (D52,
  D61).
  The grouped rounded cards and the tinted page of the proposal's option 4 are not adopted (A2,
  D109,
  B1).
- No recents list on the empty page (D66,
  D70 stand).
- Desktop parity is wanted.
  The Slint port is a separate follow-up task;
  this change touches no desktop file.
  The `#### Specification for the desktop port` section is what the port copies.
- Not diagnosed items of the proposal,
  read from the code and not changed (D66 covers a new visit,
  not a posture change):
  the query survives a fold change because `PlayerHost` keeps it with `rememberSaveable` next to the route,
  and a second `lan` typed after `Ctrl+F` landed between the two because `Ctrl+F` on an open Search page only refocuses
  the field (`focusSearch`),
  and the field's caret restarts at the beginning of the text whenever the page rebuilds the
  header for the other panel (`BasicTextField(value: String)` keeps its selection in a `remember` that the layout
  switch drops).
  The emulator reproduced both:
  `lan` survived a fold,
  and `lan` typed again after `Ctrl+F` gave `lanlan`,
  then `x` gave `lanxlan`,
  which places the caret at index 0.
  Both are consequences of earlier designs,
  not violations of D66,
  so they were reported and left open.
- Update,
  2026-10-14,
  same day:
  the human asked for the caret to be fixed.
  The query stays kept by the host across a fold change and D66 still empties it for a new visit.
  A header rebuilt for the other panel starts the field with the caret at the end of the kept query,
  the caret the person placed survives (also across an activity recreation),
  and `Ctrl+F` on an open Search page puts the caret at the end and selects nothing.
  The desktop query field was not examined or changed.
- Update,
  2026-10-14,
  after review:
  a first version fed the field a `TextFieldValue` and moved the caret in an effect
  after `Ctrl+F`.
  A character typed right after the chord still landed first:
  on the emulator the chord was handled at 0 ms,
  the typed character reached the field at 7 ms (at the old caret,
  giving `ylan`),
  the first recomposition at 13 ms,
  the effect that placed the caret at 22 ms and the recomposition showing it at 27 ms.
  A field fed a `TextFieldValue` can only take a new value at composition,
  one frame at the earliest,
  so no composition-based placement could win against a key 7 ms behind the chord.
  The field is now a `TextFieldState`,
  whose edits apply at once:
  the key handler presses a `SearchFocusPort`,
  and the open page has registered what that does (caret at the end,
  nothing selected,
  focus,
  keyboard) before the next key is read.
  Three consequences follow.
  The field is the source of the query while the page is open,
  and the host's query only seeds it (edits are mirrored to the host).
  A field saved by an earlier layout must not overwrite a newer kept query (the activity is recreated on every fold
  change and Compose saves an unused restored entry again,
  so a stale `lan` came back over `lanx`),
  so `restoreOnlyWhileHolding` restores a saved field only while its text equals the query the page started with.
  `SearchFieldCaretWiringTest` pins all of it,
  including a press and a typed character in one event and with the frame clock held.

What stays:
D58 columns (Back center and result glyph center share one x,
query start and title start share one x),
D59 highlight,
D63 to D80 focus and keyboard behavior,
D66 and D70 copy,
D76 (not a focus trap),
D50 and D51 layout
(the deck stays visible and Search is the right half of the unfolded panel),
the shared OKLCH roles and the 52-root Rust
and Kotlin fixture (`ThemeRoles.kt`,
`theme_roles.rs` and the fixture are untouched),
and true-black dark (B1).

#### Specification for the desktop port

Sizes are dp on Android and logical px on desktop;
roles are the shared theme roles (Slint `Theme.<role>` with dashes).
Copy and the Rust page model do not change.

- Header:
  72 high,
  filled with `canvas` (pure white in light,
  pure black in dark),
  so the status strip above it,
  the header and the results are one tone.
  Remove the `Theme.surface-high` fill.
  Back and Clear keep their 48 targets,
  40 circular state layers and 24 glyphs at the same x as before.
- Divider:
  1 high,
  full pane width,
  directly under the header (y = 72),
  role `outline-variant` (was `outline`).
- Result row,
  flat on the canvas at rest,
  minimum height 72:
  the row's rounded shape spans x from `content-start-x - 8` to `width - end-inset + 8` (8 before the content on
  each side),
  corner radius 21.3 on all four corners,
  and the row content is padded 8 on each side so every glyph
  and title keeps its D58 x.
  On the inner panel `content-start-x` already holds half the crease plus 16,
  so the shape starts 8 after the crease clear zone and never inside it.
- Row icon:
  a 48 wide slot at the content start holding a 40 circle,
  centered in the slot (4 inside its edge),
  filled `secondary-container`,
  with the folder or music glyph at 24,
  centered,
  in `on-secondary-container`.
  The title starts at the content start plus 48 with no extra gap.
  The kind label stays on the glyph for assistive technology (D77).
- Row states:
  the hover and pressed layers (and the Android indication) are clipped to the 21.3 rounded shape.
  The keyboard highlight is the D117 pair of solid rings,
  drawn just inside the same rounded shape (D120):
  the outer ring 1 wide in `on-primary` at the shape's edge,
  the near ring 2 wide in `primary` inside it,
  following the 21.3 corners,
  shown for keyboard focus only,
  with no fill,
  tint,
  bold or size change.
  The ring and the state layers never leave the shape.
- Empty and no-result states (all five status states share one block):
  the block starts 72 below the divider's bottom edge on both layouts (no longer centered in the body),
  and it holds,
  top to bottom:
  a 72 circle filled `secondary-container` holding the 32 magnifier glyph in `on-secondary-container`;
  24 below it the title in the Material 3 `titleMedium` role (16 on a 24 line,
  tracking 0.15) at weight 500 (was `titleLarge` at 600);
  then the support line in `bodyMedium` in `on-surface-variant`,
  8 below the title on the cover and 12 on the inner panel.
  Cover:
  block centered horizontally,
  16 side padding.
  Inner:
  block left aligned at the content start,
  the circle's left edge at `content-start-x`.
- Keyboard clearance:
  on Android the cover block is padded by the keyboard and navigation insets,
  like the result list,
  and scrolls when the space above the keyboard is shorter than the block (large text,
  split or floating keyboard).
  The inner panel was already lifted by its row inset and also scrolls.
  Desktop has no on-screen keyboard;
  it keeps the block scrollable when the window is short.
- Unchanged on desktop and Android:
  highlight (bold plus the match fill role,
  square corners),
  result copy,
  second line,
  the 72 minimum row height,
  scrolling,
  the key hint rule (the Android app has no key hint badges;
  on desktop a hint badge slot at the row's end keeps its place inside the rounded shape's end padding).

Verification of the Android side,
with the commit's tests:
pixel and geometry cases in `SearchPageWiringTest` (header
and status strip pixels equal the canvas in both schemes,
divider pixel is `outlineVariant`,
the 40 and 72 circles,
the keyboard inset,
D58 columns on both panels,
the ring inside the rounded row) and `SearchLayoutTest`,
and a headful emulator pass on the Fold (cover,
inner panel,
light,
dark,
keyboard open,
Tab focus,
200 percent text).

#### Desktop port (addendum, 2026-10-14)

The Slint Search page (`package/music-player/desktop-app/ui/search.slint`) now copies
the `#### Specification for the desktop port` section,
on the branch `feat/desktop-search-restyle`.
The addendum records what was ported and the choices the specification left to the desktop,
so no new decision number is used.

Ported as specified:

- Header filled with `Theme.canvas` (the `Theme.surface-high` fill is gone),
  1 px divider at y = 72 in `Theme.outline-variant`.
- Each result row is flat on the canvas.
  A rounded shape (radius 21.3) spans `content-start-x - 8` to the page width minus 8,
  carries the hover and pressed layer (a `StateLayer` with the same radius),
  the D117 ring pair (a `FocusRing` with `inside` and the same radius,
  so the 1 px outer ring is on the shape's edge and the 2 px near ring inside it,
  following the corners) and the pointer target.
  The glyph and the title keep their D58 columns (the glyph centered on the Back arrow's x,
  the title on the query's x).
- Row icon:
  a 40 circle in `Theme.secondary-container` centered in the 48 slot,
  with the 24 glyph in `Theme.on-secondary-container`.
- The five status states (empty query,
  no match,
  scanning,
  unavailable,
  empty inventory) share one block that starts 72 below the divider's bottom edge on the cover and the inner panel:
  a 72 circle in `secondary-container` with the 32 magnifier in `on-secondary-container`,
  the title 24 below it (`Theme.title-medium`,
  weight 500,
  tracking 0.15 px,
  a 24 line),
  and the support line (`body-medium`,
  `on-surface-variant`,
  a 20 line) 8 below the title on the cover and 12 on the inner panel.
  The cover centers the block with 16 on each side;
  the inner panel starts the circle at `content-start-x`.
- The block sits in a `Flickable` whose content is as tall as the block plus its 72 offset,
  so a window shorter than
  that scrolls it with the wheel and a taller one does not move.

Desktop-specific choices and facts:

- The pointer target is the rounded shape's box,
  as on Android (the 8 px on each side of the shape no longer take the click).
  The target is a rectangle,
  so the four corner pixels outside the arc still take a click;
  the hover layer,
  the ring and the fill follow the arc.
- The scrollbar's 12 px zone starts 12 px from the page edge and its 4 px track 8 px from it,
  which is exactly where the shape ends,
  so the track never touches the ring at rest.
  The 8 px thumb of a hovered or dragged bar reaches 2 px
  into the shape's last pixels and can cover the ring's right edge for the length of the thumb,
  as it did for the old square ring.
- The hint badge clause has nothing to keep:
  the desktop result rows have no key hint badge (`ui/search.slint` has none
  and the page shows no badge over its rows),
  so no slot was added.
  A future badge belongs inside the shape's 8 px end padding.
- The crease sentence does not apply on desktop as built:
  `ui/app_window.slint` never sets `content-start-x` on the Search page,
  so both layouts use the default 16 and the inner panel's page already starts at the pane's left edge
  (half the window width),
  after the crease.
  That changed later:
  `ui/app_window.slint` gives the inner panel the room the fold needs.
- The sentence that the kind label stays on the glyph for assistive technology (D77) has nothing to keep on desktop:
  the desktop result rows and their glyphs expose no accessible role or label today (the only accessible elements of
  `ui/search.slint` are Back and Clear),
  before and after the port.
  This predates the port and was left open.
- The status title keeps eliding on one line at a narrow width,
  as before;
  Android wraps it.
  The title weight is the 500 instance of the variable Inter font (`ui/fonts/InterVariable.ttf`),
  and `letter-spacing` is a Slint `Text` property (checked in the `i-slint-compiler` 1.18.1 `builtin_elements.rs`).
- The result list's scrollbar is drawn for any non-empty result list,
  scrollable or not,
  because `search.slint` sets `visible: root.rows.length > 0` on it,
  which replaces the bar's own `scrollable` rule.
  This predates the port and was left alone.
  Mended on 2027-01-01:
  the bar stands only while the results do not fit.

Verification:
`ui_search_restyle_tests.rs` (thirteen window tests on the software renderer,
light and dark,
cover and inner panel:
header and divider pixels,
row and circle geometry and roles,
the ring pixels in the near band,
the hover layer clipped to the shape,
the block geometry of all five states,
scrolling,
and the square highlight,
columns and copy that stay),
the updated row case of `ui_focus_ring_pages_tests.rs`,
and a before and after capture of the release build in the nested compositor (empty,
`lan`,
no results and the keyboard ring,
light and dark,
1000 by 800 and 443 by 900).
Not verified:
macOS,
Windows,
a real Plasma session,
touch input.

### D127. Search results follow the row click rule (2026-10-14)

The human decided this on 2026-10-14,
through the question tool,
after D124 had left Search open:
Search results follow the same rule as the track rows.

- Activating a Search result that names a track,
  by a click,
  a tap or `Enter` on the ringed result,
  and that is not the current track,
  only selects the track.
  It becomes the current track,
  the deck shows it,
  it is loaded paused at its start,
  and any playing track stops.
  The browser still jumps to the track's page as before (D74:
  the page returns to the player with the owning page selected),
  and the Search query still ends on the return (D66).
- Activating the result of the current track toggles play and pause,
  as a click on the current row does.
  Starting a track from Search therefore takes two activations,
  the first to select and the second to play,
  as for a row.
- This changes D73's first paragraph,
  which said a result for a different track starts that track at once.
  D73's current-track toggle,
  D72 (a folder result opens its folder without autoplay) and D74's return to the player stand.
- D129:
  with Auto-play on select on,
  the result of a track that is not current is also started;
  this is the default behavior of D127 only while the setting is off.
- The explicit Play item of the track menu stays play-at-once on both platforms (desktop `play_row_now`,
  Android `playIndex`).
  It is an explicit Play,
  not a click on a row or a result.
- The spoken action of a result for a track that is not current was "Play track" (D77),
  which no longer describes the action.
  It is now "Select track" on both platforms;
  the current track keeps "Pause track" while it plays and "Play track" while it is paused.
  This is **written by an agent**.
  This follows from the ruling and is the implementer's reading,
  open to a veto.
- Code:
  Android `SearchActivation.PlayTrack` became `SelectTrack` and `PlayerHost.openSearchResult` calls
  `PlayerController.selectIndex` (the current-track case still calls `togglePlay`);
  desktop `ui_search::activate_result` calls `ui_wire::play_row`,
  the click rule,
  and `play_row_now` serves the menu Play only.
- Tests:
  `PlayerHostModelTest` (the decision),
  `PlayerHostWiringTest` (a tap on a result through the real host selects paused,
  the second tap plays),
  `ui_search_activation_tests.rs` and the Enter case of `ui_keys_window_tests.rs`
  (the commands the desktop sends).

### D128. An explicit select keeps an unreadable row selected on desktop (2026-10-14)

The human decided this on 2026-10-14,
through the question tool,
after D124 had left it open:
desktop behaves like Android when the file of a clicked row cannot be opened.

- A click,
  `Enter`,
  a Search result or the menu Play on a row whose file cannot be opened makes that row the current row.
  It stays selected and paused,
  nothing is loaded (a playing track stops and its decoder is dropped,
  so a later toggle cannot resume it),
  and the window is told the row is current with no length.
- The failure is reported once through the existing path:
  the row's "Can't be played" mark (D113) and the system notification of D122,
  which posts once for an unchanged file across restarts.
  A retry of the same failure leaves the mark where it is.
- The next click on that current row sends the toggle (the window knows the row is current),
  and the toggle loads the row again.
  If the file decodes now,
  it loads and plays,
  and the mark goes when a peak is measured for it (D113).
  The Play button does the same when a row is selected and nothing is loaded.
- Only explicit selects stay on the chosen row.
  Playback-driven moves keep walking past unreadable files and report them:
  the natural end of a track,
  Next and Previous.
  A launch or a folder open that preselects a file,
  the restore of the last session,
  the stop at the end of a folder,
  and a Play with nothing selected (the first track of the shown page) also keep the walk,
  because none of them is a choice of one row.
- Code:
  `Controller::load_selected` (`controller_flow.rs`) opens only the current row's file;
  `Command::SelectIndex`
  and `start_playing` with a selected row use it,
  and `load_current` is unchanged.
- The desktop clears a failure on a successful sweep or a successful playback decode with a known peak.
  A background cache lookup alone leaves the mark in place.
- Tests:
  `controller_flow_tests.rs` (an unreadable select stays and drops the old decoder,
  the second click retries and reports nothing more,
  a readable file loads and plays and gets its peak,
  the Play button stays on the row,
  Next,
  Previous and the natural end still skip).

### D129. Auto-play on select: a setting that brings back play-on-select, default off (2026-10-14)

The human asked for "a setting to auto play on select,
default to off".
This is **written by an agent**.
The meaning,
the Settings row and the stored form below are the implementer's reading of that one line,
open to a veto.
It amends D124 and D127,
which stay as the rule for the default.
D133 (2026-10-22) later changed the default to on;
this record stays as the decision was taken.

- With the setting on,
  a click,
  a tap or `Enter` on a track row that is not the current track selects it and starts it at once,
  and so does activating the result of such a track in Search.
  This is the behavior before D124.
- With the setting off,
  which is the default and what an unmigrated or missing value means,
  D124 and D127 apply as written:
  the track is only selected.
- Unchanged in both modes:
  the current row (or result) still toggles play and pause;
  the explicit Play item of the track menu still plays at once;
  the folder and letter rails,
  long press and right click are not track selects;
  an unreadable selected row stays selected and is reported once (D128),
  and with the setting on it simply does not start.
- The setting is one pure rule on each platform,
  inputs the setting and whether the row is current,
  output select only,
  select and play,
  or toggle:
  `rowActivationFor` in `RowActivation.kt` on Android and `row_activation_for` in `row_activation.rs` on desktop.
  Android `PlayerController.activateRow` takes the setting from the host (tap,
  `Enter`,
  Search result);
  desktop `ui_wire::play_row` reads it from the screen state (click,
  `Enter`,
  Search result),
  and `play_row_now` forces it on
  for the menu Play.
- Stored in each platform's existing settings storage,
  outside the template texts:
  desktop in `session.json` as `auto_play_on_select` (a missing field is off,
  an old file loads unchanged,
  and the shutdown snapshot keeps the stored value);
  Android in the `session` preferences under `auto_play_on_select` (a missing key is off).
- The Settings page gets a third row in its own group headed "Playback",
  after the two template rows,
  in the stock Settings switch-row form:
  72 dp row,
  40 dp icon circle (Material Symbols Outlined `autoplay`),
  the title "Auto-play on select",
  one supporting line,
  and a trailing Material 3 switch (52 by 32,
  24 dp thumb).
  It toggles in place on click,
  tap,
  `Space` or `Enter` and never opens an editor or changes which template is selected;
  on an unfolded window the detail pane keeps the selected template's editor.
  The group heading's 16 dp top padding is the gap between the two groups (D109).
- The state is shown in more than one way (CXD):
  the thumb sits right when on and left when off,
  the track is the accent
  when on and the canvas with an outline border when off,
  the thumb holds a check mark when on and a cross when off,
  and the supporting line names what selecting does,
  "Select and play at once" or "Select first,
  then Play".
  Colors are existing roles only (`primary`,
  `on-primary`,
  `outline`,
  canvas);
  the dark scheme stays true black.
- The spoken action of another track's Search result follows the setting:
  "Select track" when off (D127),
  "Play track" when on.
  The switch row is announced as a switch with the title as its label and the state as its value.
- Keyboard:
  the switch row is the last stop of the list (Down,
  Up,
  Home and End,
  Tab on Android),
  with the focus ring of D117 on its group-rounded shape;
  reaching it selects nothing.
- A narrow list pane cannot hold the title beside the switch (the pane is 218 px at 600 and 309 px at 850,
  and about 213 dp on the unfolded Android screen),
  so below 300 px or dp of row width the switch sits under the supporting line,
  and the title and line wrap instead of being cut.
  At the 443 dp cover and in the wide pane the switch stays beside the text.
- Tests:
  the pure rule on both platforms,
  the stored value (default off,
  missing field,
  round trip,
  old file),
  the Settings switch row in real windows (default,
  click,
  `Space`,
  `Enter`,
  the state it draws,
  the unfolded detail pane,
  the ring),
  the click,
  `Enter` and Search paths with the setting on and off,
  and the desktop end-to-end session `auto-play` (off by default,
  `Space` on the row turns it on,
  a click plays at once,
  and the setting survives a restart).

### D130. Beside the crease only text dodges it; fills, state layers and rings may reach it (2026-10-14)

The human ruled it after a screenshot of the inner display showed the track rows' text 11 dp right of the subfolder
headings and the library title,
while the cover display (no crease) showed all of them aligned.
It states the rule that D58,
D110 and D120 already imply for flush rows,
and corrects how D120's ring was built.

- Text columns win.
  In one pane the title bar,
  the subfolder headings and the row text start at the same x,
  which is the larger of the ordinary 16 dp inset and the pane's crease clearance (`paneTextInsetDp`,
  half of `max(7.5 mm, crease width)`,
  22.64 dp on the Fold inner display at density 390 when the crease reports no width).
  The end side is the mirror in the left pane.
- Beside the crease only text dodges it.
  The row's box (the current row's fill,
  the press and hover layers,
  and the D120 focus ring just inside the box edge) is not text and may reach the crease and the pane's edge,
  so it spans the pane edge to edge on every display,
  as the fill always did on the cover.
  No clearance applies to it.
- The cause:
  the D120 ring work started a flush row's box at the pane clearance and kept at least 8 dp between the ring
  and the text (`ROW_RING_TEXT_START_MIN`,
  11 dp from the box edge).
  Beside the crease the clearance already equalled the text inset,
  so the text was pushed right by that minimum,
  to 33.64 dp (82 px at density 2.4375) while the headings sat at 22.64 dp (55 px),
  and the fill began at the clearance instead of the pane edge.
  Measured from pixels on the emulator,
  glyph edges stood 84 px and 56 px from the pane edge,
  and the fill began 55 px from it.
- With the box at the pane edge the ring's gap to the text is 13 dp on the cover and 19.64 dp beside the crease,
  so the 8 dp minimum between the ring's inner edge and the text holds with no clamp.
  `trackRowColumns` keeps the floor
  (ring depth plus gap) for an ordinary inset below 11 dp,
  so the text never moves off the column while that inset is 16 dp.
- The same rule fixed the template editor's field rows in two ways.
  Their 3 dp padding for the ring put their text at 19 dp while the section headings stayed at 16 dp,
  with or without the crease inset;
  the ring lies inside the row edge
  (D120) and needs no padding.
  And the crease inset padded the whole scrolling column,
  so a row's box began at the inset;
  each text now takes the inset itself and the field row applies it after its clickable,
  so the box spans the pane.
  The hairlines between the rows are not text and now start at the pane edge too.
- Audited and unchanged:
  Search result rows (D126,
  D58),
  whose rounded shape starts 8 dp after the clear zone by the
  human's earlier decision and whose content already sits at the header's column (measured on the device:
  query text
  and result titles 1 px apart),
  so they are a candidate for this rule only if the human wants the shape to reach the crease.
  Search's own column is half the crease plus 16 dp plus the 48 dp glyph slot,
  which is not the player pane's inset,
  and this change does not touch it.
  Also unchanged:
  the folder names (outside ring,
  text column at 12 dp plus the 4 dp name padding,
  in the left pane,
  which has its crease clearance at the end only),
  the letter rail cells (ring inside a circle,
  no crease beside them)
  and the Settings list rows (the fill spans the pane and only the text end takes the extra inset,
  D110).
- Code:
  `core/TrackRowGeometry.kt` (`trackRowColumns`),
  `TrackListPane.kt`,
  `TemplateEditor.kt`.
  Tests:
  `TrackRowGeometryTest`,
  `RowAlignmentWiringTest` (bounds and pixels of the real pane) and `TemplateEditorAlignmentWiringTest`.

### D131. On Android a track the player moved to by itself and cannot open is walked past and reported by notification (2026-10-18)

D128 settled it for the desktop (playback-driven moves keep walking past unreadable files and report them),
D122 and D123 put those reports in the system notification area with no in-app fallback,
and the tap-time message stays in the app.
Android had none of the walk:
every failed load,
however it started,
set the one in-app "Could not play" message and stopped.
The human's rulings are applied here;
This is **written by an agent**.
D131's readings are the implementer's,
open to a veto.

- The origin of a load decides.
  A tap,
  Enter,
  a Search result,
  a menu Play and the Play button on a current row are taps:
  the in-app message,
  the row stays selected,
  nothing moves on.
  The natural end of a track,
  Next,
  Previous,
  a Play with nothing selected,
  the restore of the last session and the readied first track at the end of a folder are moves:
  the player passes the file and loads the next one the move would have reached,
  with the same play or paused intent,
  and the in-app message is never shown.
- Direction follows the move:
  Previous walks backward,
  the natural end walks the way a natural end goes (an In order folder still ends and readies its first track paused,
  Repeat steps on to the next track),
  the others walk forward
  and wrap like Next.
  The walk gives up after one try per track of the queue,
  paused.
- A timeout of the descriptor open ends the walk at once instead of trying the next file,
  because a music library that does not answer would make each next file wait the 8 s limit;
  the report then says the library did not answer in time.
- The report is one system notification on the existing `analysis-failure` channel ("Analysis problems") under its own
  id (4203),
  so it does not replace an analysis-failure notification (4202) and vice versa;
  a later report replaces an earlier one of its own kind.
  The text is the tap message's words as a title and a text:
  `Could not play <file>.` with `Its file could not be opened.`,
  and for several files `Could not play 3 files, including <first>.` with `They could not be opened.`
  The report names every file of the walk and grows with it;
  the service posts it 400 ms after the last failure,
  so a
  walk past many files is one notification and the system's limit on notification updates cannot drop the last one.
- No fallback,
  as D123:
  with the permission denied,
  notifications off or the channel off,
  one warning without file names goes to the log under the tag `UnplayableFiles` and nothing is shown in the app.
- Not decided here:
  the channel is still named "Analysis problems" in the system settings,
  which no longer describes the unplayable report;
  renaming it is a separate choice for the human.
  A file already reported is reported again when a later walk meets it (D122's once-per-run reading is not applied).
- Code:
  `PlayerController` (`loadTrack`,
  `walkPastUnplayable`),
  `core/UnplayableWalk.kt` (`LoadOrigin`,
  `UnplayableReport`,
  the attempt cap),
  `core/AnalysisFailureNotice.kt` (`unplayableFilesNotice`),
  `AnalysisFailureNotification.kt` (`postUnplayableFilesNotification`) and the wiring in `PlaybackService`.
  Tests:
  `PlayerControllerUnplayableWalkTest`,
  `AnalysisFailureNoticeTest`,
  `AnalysisFailureNotificationTest`.

### D132. Settings gets an About group with one Licenses row on both platforms, designed without mockups (2026-10-18)

The human decided through the agent's question tool:
"add a licenses row to settings,
doesn't need mockups,
just do it,
this one is pretty simple and low-impact in terms of design".
The owner decision of the same day to use Slint under its Royalty-free license
(`doc/decision/music-player-third-party-licenses.md`) is why the row exists:
that license asks for the AboutSlint widget in an About screen.
No mockup,
candidate set or native study was made,
by that decision;
this record and the built screens are the whole design.
It adds a row to a page whose rows D87,
D97,
D99 and D129 name,
so it is recorded here as the next row of the page.
This is **written by an agent**.
D132's readings are the implementer's,
open to a veto.

- The Settings page ends with a third group,
  headed "About",
  after Templates and Playback.
  The heading has the form of the other two group headings.
  The group holds one row,
  Licenses,
  in the stock 72 px or dp row form,
  with the 40 px or dp icon circle of the other rows and group rounding at all four corners.
  Like the Playback switch row it is never a selection:
  the selected template and the editor beside it stay as they are.
- The icon is the Material Symbols Outlined `license` (weight 400,
  grade 0,
  size 24),
  from the same pinned commit as the other Settings icons,
  on both platforms.
  This is **written by an agent**.
  The first builds drew `license` on desktop and `description` on Android;
  the agent unified them on `license` on 2026-10-18,
  which the human has not been asked about and may veto.
- The supporting line is each platform's own wording,
  not unified:
  "Third-party notices" on desktop and "Open-source libraries used by this app" on Android.
- The row is a button for assistive technology and the last keyboard stop of the list,
  after the Playback switch;
  Enter and Space open it on both platforms.
  The focus ring follows the row's group rounding (D117).
- The desktop page (`ui/licenses.slint`) covers the whole window in both the narrow and the wide form,
  drawn on the one canvas color with no band,
  card or divider.
  Its header holds the Back arrow (spoken "Back") and the title Licenses.
  Under the header sits the Slint "Made with Slint" widget (`AboutSlint`,
  112 px band,
  the light or dark logo by scheme,
  a click opens slint.dev),
  then a "Notices" heading,
  then the notice text in a list that builds only the lines in view.
  Back and Escape return to Settings,
  which reopens with the Licenses row as the keyboard position.
  The arrow keys,
  Page Up,
  Page Down,
  Home and End scroll the text;
  the keys that hold a modifier pass on.
- The Android page (`LicensesPage.kt`) takes the window on every width,
  also on the unfolded screen where Settings has two panes and a row shows its content in the right pane (D110).
  The text is a 1.7 MB document,
  not a setting,
  and it takes the window (the right half of a creased screen,
  so no text crosses the fold).
  Putting it in the right pane instead is an open choice.
  The header is the Settings header with a Back button spoken "Back to Settings" and the title Licenses.
  A `LazyColumn` draws the notices in blocks:
  titles carry the heading role and differ by size,
  weight and color,
  wrapped prose is joined into paragraphs,
  other lines keep a monospace face.
  A spinner with "Loading licenses" shows while the asset loads,
  and a message shows if it cannot be read.
  Back (the button or the system gesture) returns to Settings,
  and on the unfolded screen Escape does too.
  The list is one keyboard stop;
  Up,
  Down,
  Page Up,
  Page Down,
  Home and End scroll it.
- Not decided here:
  whether the row should carry the name About,
  or the page a title that includes it;
  and whether
  the desktop page counts as the "About" screen "accessible from the top level menu" of section 2(a) of the Slint
  license (the release notes carry the Slint badge for section 2(b) so the answer does not decide whether the license
  is met).
- Code:
  `desktop-app/ui/settings.slint` (the About heading and `licenses-row`),
  `desktop-app/ui/licenses.slint`,
  `desktop-app/src/ui_licenses.rs`;
  `SettingsPage.kt`,
  `SettingsIcons.kt` (`SETTINGS_LICENSES_ICON`),
  `LicensesPage.kt` and `core/LicenseNoticeBlocks.kt` on Android.
  Facts,
  measurements and the license reading:
  `doc/decision/music-player-third-party-licenses.md`.

#### Keep Licenses beside the Settings list when it fits (2026-12-17T03:02:06-05:00)

The owner said "I want it to display on the right side when it allows."
and "This is where we deviate."
Codex saw About tablet beside the Settings list on the Tab S4 and Credits in a separate full-screen HTML viewer.
The player follows the layout of About tablet.
This amends D132's full-screen rule on both platforms.

Use D110's existing width decision and pane split.
On wide screens keep the list and Back on the left,
mark Licenses as selected and show notices on the right.
Selecting a template brings its editor back.
Back or Escape closes wide Settings.
On narrow screens keep the separate detail view and return to the list with Back.
The desktop attribution and the Android notice reader stay in the detail view.

#### Verify the Settings detail and color changes (2026-12-17T03:29:02-05:00)

Codex built and checked the D109,
D118 and D132 amendments.
The owner specified "I want it to display on the right side when it allows."
There is no owner acceptance of the new player builds in this record.

- In a nested desktop window,
  selecting Licenses kept the list and displayed the Slint attribution on the right.
  Resizing from 1280 to 455 logical pixels gave the notices the whole window.
  Escape restored the list with the Licenses row focused.
  Expanding Text size,
  changing the pane title from 20 to 21 px and restarting retained 21 px.
  Inversion survived restart and the player changed to dark when the test desktop switched to light.
- On the API 37 Fold emulator,
  opening Licenses on the cover and unfolding kept the notices open beside the list.
  Invert theme persisted across a cold start.
  In each running app the baseline dark deck measured `#151518`.
  Both themes showed all four icon color pairs,
  with contrast between 5.45 and 5.51 to one within the pairs.
  Both development builds showed their short notice in place of a release's full bundle.
- The Android suite passed 1,557 tests including the wide and narrow paths.
  Desktop tests exposed stale keyboard assumptions and an assertion that required the old icon colors.
  The updated test checks the actual pixels.
  The focused desktop rerun passed all 99 Settings tests.
  The desktop end-to-end scripts passed the type check.
  The final Android icon constant and documentation cleanup passed Detekt.

### D133. Auto-play on select defaults to on on every platform (2026-10-22)

The human asked:
"Make 'Auto-play on select' default to on for all platforms."
This changes only the default of D129;
the rule,
the Settings row and the switch are as D129 describes them.

- A first run and a store with no value for the setting now read on:
  desktop `session.json` with no `auto_play_on_select` field,
  and the Android `session` preferences with no `auto_play_on_select` key.
- A value the person saved stays as saved,
  so someone who turned the setting off keeps it off.
  A file or preference that never held the key reads on,
  including one an older build wrote.
- With the setting on at first launch,
  D124 and D127 apply only after the person turns it off:
  a click,
  a tap or `Enter` on another track selects and starts it,
  and a result in Search does the same.
- Tests:
  the stored default and the old-file reads on both platforms,
  the fresh-install switch drawn on in the Android wiring test,
  and the desktop end-to-end session `auto-play`,
  whose first launch now starts with the setting on.

### D134. On Android a notification sound ducks the music instead of pausing it (2026-10-23)

The human reported that other apps lower their volume for about a second when a message sound plays,
while this player paused until the sound ended,
and chose "duck,
and pause only for real interruptions".
Cause and the source reading:
`doc/troubleshooting/music-player-android-pauses-instead-of-ducking-for-notification-sounds.md`.

- A can-duck focus loss (a notification sound,
  a navigation prompt) lowers the engine volume to a fifth of the user volume and keeps playing;
  the regained focus restores it.
  A paused player stays paused and is lowered too.
- A transient loss that does not allow ducking (a call),
  a permanent loss and the headphone unplug still pause,
  as
  before;
  a permanent loss also clears a duck.
- The engine does the ducking because Android never ducks AAudio output,
  which this engine uses,
  so the focus request keeps `setWillPauseWhenDucked(true)` to have the listener told.
- The pure rule is `volumeWhileDucked` in `core/FocusDuck.kt` and the user volume and the duck flag are kept apart in
  `RustEngine.kt`.
- Not verified on a device:
  the human asked for no loudspeaker playback,
  so the behavior rests on the Android source reading and the unit test of the rule.

## Pending after the theme picks (2026-09-04)

- Order of remaining work:
  my recommendation:
   cover screen,
   accessibility pass,
  command bar.
   `open-questions.md` 11c.

User's instruction closing the session:
record the session,
update the handover,
and implement nothing further.

### D135. In a stacked mode control the folder name uses the whole Shuffle cell (2026-12-02)

The human chose option 1A of the form `questions/ui-fix.html`
(answered 2026-12-02T22:49-05:00 in plain text:
"1A").
This amends D1 for the 2×2 and the one-per-row arrangements only:
there the Shuffle segment already spans its cell,
so the folder name may use the cell's whole label width,
and only a name wider than that gets D1's middle ellipsis on the name.
The label width always leaves room for the check mark,
whether Shuffle is selected or not.
Selection changes where the name sits inside its cell without changing how much of it fits.
The cell width follows the window,
never the name,
so the deck still does not re-lay itself out while the person browses (D18).
Applies to desktop and Android.
Prototype captures:
`questions/render/ui-fix/p360-cap0-full1-*.avif`.
The Shuffle label always reserves room for the check mark,
so its width never changes with the selected mode:
kept by the human at 2026-12-03T21:00:36-05:00 ("Keep all four",
asked through the question tool with three other veto-open choices).

### D136. The mode control spans the seek row, and in one row the Shuffle segment takes the width left (2026-12-02)

The human answered option 2 of the same form with:
"expand,
but the outside of the modes selector should always align with the outside of 0:04 and 3:47".
So in every arrangement the mode control's outer left edge lines up with the outer left edge of the elapsed time label,
and its outer right edge with the outer right edge of the total time label.
In one row the Repeat,
In order and Shuffle all segments keep their natural widths,
and the Shuffle segment takes all the width they leave,
showing the folder name whole when it fits and D1's middle ellipsis on the name when it does not.
That width follows the window,
never the name (D18),
and never the selection:
every segment reserves room for the check mark,
so the Shuffle label keeps one width whichever mode is selected
(adopted 2026-12-03 from the cross-vendor review,
open to the human's veto).
Amends D1's cap at the rendered width of "Camellia" for one row.

Confirmed by the human on 2026-12-02T22:52-05:00 ("Same switch as today"):
the control still chooses one row only when the four segments fit with the Shuffle label at D1's "Camellia" width,
and otherwise falls back to 2×2 and then one per row as D1 orders;
the extra width is given to the Shuffle segment only after one row is chosen.
The human answered on 2026-12-03 (asked through the question tool after the cross-vendor review found the conflict):
"Align only on its own row".
So in very wide windows,
where the transport buttons and the mode control share one line,
that line stays as it was (the one-row control hugs its content beside the transport,
D18),
and the edge alignment applies whenever the mode control has a row of its own.
Applies to desktop and Android.

#### Center visible mode content on desktop and Android (2026-12-16T19:49:57-05:00)

The owner clarified the scope of movement in D18,
D135 and D136 after using the player with the corrected middle ellipsis in issue 6942.
"The \"Prevent movement\" should be more in terms of anything big or many things together."

The owner chose "Center each unselected label and center the check plus text together when selected."
Reserve the check and gap when measuring every label.
Include them in the centered group only when the check is visible.
Only the labels gaining or losing the check shift,
by half the check and gap.
The segment edges,
number of rows,
neighboring controls and the cut in a long folder name stay fixed.
This replaces the requirement that every label keep its position.

The owner approved animating the local shift and confirmed the result in the installed desktop player.
"Nice,
the animation works."
The check fades while its label slides over 150 ms.
A new selection during the slide continues from the current position.
The selected state changes immediately.

#### Align the visible deck edges (2026-12-16T23:04:52-05:00)

The owner marked the heading,
clocks and mode selector in issue 6942's follow-up and asked for both sides to line up.
"123 and 456 should align but they still aren't?
Fix this too and finds out why earlier fixes didn't stick."

Use a common outer inset for the full heading,
the visible elapsed and total times and the mode selector on its own row.
Center a short heading as a group.
Keep the slider still when the number of digits changes.
The shared transport line keeps its content width.

Codex traced the mismatch to what the checks measured.
Desktop commit `9015eaf8e5d` reserved room for `888:88` and put both clocks against the slider.
The heading had its own 16 px inset.
Commit `d75455c2863` lined the selector up with the 31 px edges of the clock boxes.
The tests compared those boxes and missed the space outside the digits.
The subsequent check mark changes moved content inside each mode button only.

Codex reproduced the report in a 640 logical pixel pane at scale 3 with a long title and clocks of `1:40` and `3:35`.
The visible left and right insets in physical pixels were 52 and 58 for the heading,
147 and 142 for the clocks,
and 93 on each side for the selector.
Right alignment alone still left 120 px after the title because the renderer cut it after aligning the line.
The desktop now fits a long title before aligning its ellipsis,
retaining the renderer's handling of bidirectional runs.
The measured insets were 97 on each side of the heading,
95 for each clock and 93 for the selector.
The font's side bearings account for the remaining space inside the common edge.

The desktop regression tests failed on the old clock pixels and heading bounds.
On Android the clickable heading added 4 dp to both outer edges.
The Compose test found the folder at 20 dp while the clock and mode button began at 16 dp.
Padding now stays on the separator side and the focus ring stays outside the target.
All 1,556 Android unit tests passed,
including the unmerged text bounds of both heading parts.
The owner tried the published desktop build of 0.1.16 and reported "Nice.
I'm trying it and I think everything works."
Codex [closed issue 6942](https://github.com/Aquaticats/Monochromatic/issues/6942#issuecomment-7798660176)
at 2026-12-17T02:31:38-05:00.

#### Size the desktop clocks by track duration (2026-12-17T00:46:06-05:00)

The owner pointed out "Inter has tabular number mode."
and chose "Use Inter’s tabular digits and size the clocks by track duration".
A duration of `3:35` reserves one minute digit and `10:00` reserves two.
The slider can resize between tracks.
Neither digit substitutions nor a change from `9:59` to `10:00` during playback moves it.
Keep normal text for the accessibility labels.

The deck uses one inset and one available width for its separate rows.
A flexible layout can share those edges but cannot select a font feature or set the alignment inside a text box.
Use the [bundled Inter figures](../../../doc/troubleshooting/slint-tabular-clock-digits.md) on desktop.
Android already requests `tnum`.
Codex repeated the scale 3 check with the same pane and times.
Visible insets in physical pixels were 97 and 97 for the title,
97 and 96 for the clocks and 93 and 93 for the selector.
The measurement allows for the glyph side bearings.
The desktop test checks the rendered digits,
slider width at minute boundaries and accessible time strings.

#### Balance folder and track names in columns (2026-12-18T14:45:46-05:00)

The owner chose "Balance both names + Columns."
for the heading design review.
A short name should leave its spare room to the other.
Avoid a fixed percentage cap.
When both are long,
give them comparable room and cut in the middle of each name that still overflows.
At large text sizes on Android,
keep the slash and align the starts of wrapped lines in each column.
The owner selected bounded changes to letter and word spacing.
The [review record](HANDOFF.md) covers the visible outer edges and the questions still open.
The owner requested design rounds with images before implementation.

#### Choose the break before adjusting letter spacing (2026-12-18T15:36:13-05:00)

For a long name without spaces,
the owner chose "Rebalance and fit (Recommended)."
Allow the break,
the column widths and the slash to move.
Use the available room for the other name.
The owner added "we also need to avoid breaking up obvious words as much as possible."
Prefer a break between recognizable words even when splitting a word would yield more equal widths.
The owner clarified "We don't need to put PascalCase together."
and "camelCase and the like neither."
Treat transitions between the words in these names as possible breaks.
Keep the spelling and case intact.
See the [precedents](evidence/deck-heading-prior-art.md) for initials,
phrase breaks and middle cuts.
This is a design choice for the visual review.

#### Keep information on a second line and center the visible slash (2026-12-18T16:07:13-05:00)

The owner said "Allow max 2 lines everywhere.
Prefer 2 lines when one line would lose info."
Keep a complete pair on one line when it fits.
Try two lines at every text size on desktop and Android before omitting text.
Keep the two columns and their separator when wrapping.
The owner specified "Either side of slash (ink to ink) spacing must always be the same."
Measure from the rightmost mark in the folder to the slash and from the slash to the leftmost mark in the title.
Give digits on the same line a common baseline even when one name includes Japanese text.

The owner approved the [visual study](questions/deck-heading-edges.html) with "Approved.
Go implement."
On desktop a second line at the normal size adds 24 logical pixels above the controls.
On Android both lines use the available heading area.
Keep playback controls anchored to the bottom.

### D137. A field the example track lacks reads "None for this track" (2026-12-02)

The human chose option 3A of the same form.
In the template editor's field list
(on desktop `ui/template_editor.slint`,
on Android `TemplateEditor.kt`),
a field whose value is empty for the example track shows "None for this track" instead of "No value yet",
which read as a value still loading.
Applies to desktop and Android.

### D138. The Settings examples are the first two library tracks inside a folder (2026-12-02)

The human chose option 4A of the same form.
The preview and the field list take the first two tracks of the library that sit in a folder,
so every field has a value in a library with loose files at its root;
with fewer than two such tracks they take the first two tracks,
as before.
They stay real tracks from the open library (D90,
D95);
stand-in values still appear only while the library holds no track.
Applies to desktop and Android.

### D139. In a narrow header "Open folder" drops its label when that lets the folder title fit (2026-12-02)

The human answered option 5 of the same form with:
"Hide label of 'Open folder' when hiding it would cause the folder title to fit."
So when the header's folder title is cut,
and showing the "Open folder" button with its icon only would give the title enough room to show whole,
the button shows its icon only,
keeping its tooltip and its spoken name "Open folder" and its 48 px target (ATS).
On Android the action reads "Open" and has no tooltip;
there it keeps that spoken name and its 48 dp target
(adopted 2026-12-03 from the cross-vendor review,
open to the human's veto).
When the title would stay cut even with the label hidden,
the label stays:
asked on 2026-12-02T22:52-05:00,
the human chose "Hide only if the title then fits" over hiding it whenever the title is cut.
Applies to desktop and Android.
On Android the folder button reads "Open" and keeps that word as its spoken name when the label hides:
kept by the human at 2026-12-03T21:00:36-05:00 ("Keep all four",
asked through the question tool with three other veto-open choices).

### D140. Audio focus after a phone call is out of scope (2026-12-03)

The human,
2026-12-03,
on the audio focus check after a phone call that the targetSdk 37 device runs had left for them:
"not in scope,
ever".
No check,
test,
capture or release step covers audio focus after a call,
on Android or desktop,
and no brief or plan lists it as open.

### D141. The README sells the app first and repeats no component README (2026-12-02)

The README's audience is people deciding whether to try the app,
and they come first
(answered through the question tool on 2026-12-02T20:28:53-05:00).
The first screen holds a short pitch,
a hero image,
a few highlights and a link to the downloads;
the gallery follows,
then the detailed behaviour,
with build,
architecture and contributing last.
Length is not a limit:
"The README has no length limits,
but we shouldn't duplicate stuff either."
(answered 2026-12-02T20:33:28-05:00).
So product behaviour lives in the package's `README.md`,
exhaustive commands and implementation detail in the component READMEs,
linked rather than repeated,
and the README never repeats what a component README holds.
The gallery covers every user-visible state at least once,
with the strongest views first and no separate gallery page
(same time,
"No length limits."):
every state once on its main device
(desktop standard or narrow window;
Android cover or inner display),
plus the player and Search on each other shape and setup
(ultrawide,
portrait,
smallest window;
tabletop,
360 dp phone,
landscape),
about 45 images per colour scheme
(the option "Main + two views",
answered 2026-12-02T21:13:15-05:00).
No staleness check is added:
the capture tasks are run again when someone notices the gallery is out of date
(answered 2026-12-02T20:28:53-05:00).
The gallery shows the committed applications only,
never a Claude Design export,
and the README states the availability as under active development,
with pre-release downloads and a build from source,
without implying that the repository extraction in `doc/planning/music-player-repository-extraction.md` has happened.

The answer that started this work named two app weak spots and no more:
the mode button whose label is cut to `Shuffle Ast…ale` (D135),
and the Settings preview that picks a loose track whose Folder field reads `No value yet` (D137,
D138).
Any other weak spot gets its own decision
(answered 2026-12-02T20:26:37-05:00).

### D142. The gallery opens with a hero pair and shows every view in both colour schemes (2026-12-02T22:19:09-05:00)

The human delegated the layout,
answering the form `design/questions/readme-presentation.html`:
"I'm delegating the full creative options to you,
and don't omit anything."
This is **written by an agent**.
The session's picks,
each keeping every view and both colour schemes in sight:
the hero is the desktop window beside the Fold's cover display,
following the reader's colour scheme through a `<picture>` (form option 1A);
every view shows light and dark as two full-size images,
stacked (2C),
because a `<picture>` per view would hide one scheme from each reader and the human set no length limit;
the narrow windows and phones show light and dark side by side near true size in one image (3B);
and a row of three accents (`#4E5E8B`,
`#2563EB`,
`#0F766E`) shows the accent-derived theme (4A).
The hero's `<picture>` needs `markdown/lfs-image-url` and `markdown/autofix` to read HTML images,
which they do since `78673d8bf3`.
Each image's window shape,
setup and shown width are in `readme-gallery/doc/captures.md`.

### D143. The template editor draws in the app's own font, with no monospace face (2026-12-15)

Asked which font draws the code in the music player's template editor (issue 5205),
the human asked back:
"Should we really use monospace font for the template editor?"
The session answered no and asked again,
and the human chose "Inter,
no monospace (Recommended)".
So the template field,
the help line and the insert column take the app's own font on the desktop,
Inter Variable,
and the Android editor takes its normal text font.
The editor holds one template that wraps and has no columns to keep straight,
what is typed looks like the row it makes,
and nothing more has to be shipped.
The monospace face came from the plan of the editor's study,
which the owner accepted as a whole on 2026-10-06;
no record shows the font chosen by itself.
The Licenses page keeps its monospace face,
because a license's tables need it,
and this decision does not reach it.

### D144. Settings lets people set the memory for track levels (2026-12-22)

The human asked:
"Add a setting to the music player to allow users to tune the mem limit."
Asked how people set it,
the human chose:
"Minus and plus buttons,
plus allow putting in a number."
This is **written by Claude**.
What follows is the implementer's reading of those two lines,
open to a veto.

- The setting is on both platforms,
  in its own Settings group.
  The draft text is "Memory for track levels",
  with a supporting line that says Automatic or the chosen size.
- It limits only the memory that keeps saved track levels:
  the peak cache's records and the table of gains
  ([the rule for that cache](../truepeak-core/README.md#peak-cache)).
  Search and the rest of the app are not counted.
- The default is Automatic:
  the smaller of 100 MB and 1/128 of the device's memory,
  as `cache_budget.rs` works it out.
  A reset goes back to it.
- Minus and plus go to the next smaller or larger power of two in MB.
- The number between them can be typed:
  whole MB,
  from 1 to the memory the device has,
  which the app reads from the system.
  `Enter` or leaving the field applies it.
  A number outside the range becomes the nearest allowed one,
  and an empty field keeps the old value.
- It applies at once and survives a restart.
  A lower limit evicts at once,
  and the tracks that can start next are kept longest.
  A higher one is filled at idle.
- It is stored in each platform's existing settings storage.
  A missing value means Automatic.
- The number,
  both buttons and the reset have names of their own for a screen reader,
  and the buttons say the new size.
- On desktop the row opens a page beside the list,
  or one of its own in a narrow window,
  as D146 has Text size do;
  on Android the controls are in the row itself.
- Its icon is the Material Symbol `memory` in `#5629A4` on `#D9BAFD`,
  the same on both platforms.
  The other groups' pairs are tones 30 and 80 of the palette's orange,
  pink,
  blue and light blue,
  and this is its purple.

### D145. A Text size can be typed as a number on desktop (2026-12-22)

The human asked,
right after choosing buttons and a typed number for the memory setting:
"And the fonts - allow putting in a number too."
This is **written by Claude**.
What follows is the implementer's reading,
open to a veto.

- Each of the four Text size values on desktop can be typed between its minus and plus buttons.
  The buttons and **Reset text sizes** stay as they are.
- The rules are those of the memory number:
  `Enter` or leaving the field applies it,
  a number outside the range becomes the nearest allowed one,
  and an empty field keeps the old value.
  `Escape` puts the old value back.
- The range stays `MIN_TEXT_SIZE_PX` to `MAX_TEXT_SIZE_PX` in `desktop-app/src/text_size.rs`.
- Both settings use one control,
  so they look and behave alike.
- Android has no Text size setting,
  because it follows the device's font size.

### D146. Text size opens its own page on desktop (2026-12-22)

The human sent a picture of the Text size row with its down arrow and wrote:
"Make this open instead of fold/unfold."
Asked what opening means,
the human chose "Opens its own page (Recommended)" over always showing the sizes.

- A click,
  `Enter` or `Space` on the row opens the four sizes and the reset beside the settings list in a wide window,
  or as a page with a Back button in a narrow one.
- It then works like the template rows and Licenses (D110,
  D132),
  the selected row and the way back included.
- The down arrow goes.
- This replaces "Desktop Text size starts collapsed and opens in place" in the record of the Settings icon colors.

### D147. The message on a folder the player cannot write to is a system notification (2026-12-23)

The owner was shown the message built inside both apps,
at the top of the list and over the list's end,
and answered:
"System notification instead."
This continues D107,
D122 and D123.

This is **written by Claude**.
The details are the session's,
taken from those decisions and open to the owner's veto:

- Both apps post one system notification with the texts of `doc/planning/music-player-cache-in-the-music-folder.md`:
  the bold line is the title,
  the paragraph the text,
  shown whole.
- It has one action,
  **Learn more**,
  which opens the help page.
  D122 and D123 have none;
  here the owner asked for the link
  ("In the warning,
  link to our gh's appropriate doc page or something.").
- It is posted once for a folder and a situation,
  as D122 warns once for an unchanged file,
  and again when the situation of that folder has changed.
- It makes no sound,
  except that the three messages on a change
  (a drive that has just become read-only,
  a folder that could be written before,
  a full drive) are posted with the system's normal weight.
- When it cannot be posted there is no message in the app.
  The line in Settings stands for as long as the folder cannot be written,
  with the same link.
- The two placements inside the apps are taken out again.

### D148. Who caused a message decides where it appears (2026-12-23)

There are two kinds of messages.

The person caused it and waits for an answer.
It appears in the app,
where they are looking:

- as a snackbar,
  with Undo when the action can be undone;
- over nearly the whole window when nothing else in it can be used,
  as after opening the player without any tracks.
  This is not a snackbar and shares nothing with one:
  it does not go by itself,
  cannot be dismissed,
  does not wait behind another message,
  and stays until there are tracks.

It came about by itself.
The person may be looking elsewhere,
so in most cases it is a system notification:

- persistent for a state that lasts:
  it stays until the state is over,
  and the app takes it away;
- not persistent for something that happened once:
  the person clears it,
  and it does not come back.

A new message is sorted this way before it is built.
The rule stands behind D107,
D122,
D123,
D131 and D147,
which each moved one message out of the app.

#### In the owner's words

"There are only two types of warning messages.
1. user triggered and is expecting - like for example,
when deleting a track,
we show a snackbar with undo.
2. others - most should be a system notification,
some persistent,
some non-persistent."

"In type 1,
opening the player and there are no tracks counts as user triggered and is expecting,
but due to in such situations most screenspace can't be used,
we can and should display pseudo-fullscreen message."

"And record the rule while smoothing out the language and logic."

About the message over nearly the whole window:
"say explicitly in this case it doesn't count as a 'snackbar'."

#### Today's messages, sorted

This is **written by Claude**.
The sorting is the session's and open to the owner's veto.

Snackbar:

- a track moved to the trash,
  with Undo,
  and what goes wrong with it;
- a file name copied or a file shown in the file manager,
  and their failures;
- a folder just chosen that cannot be opened or kept;
- a track just tapped that cannot be played or finds no sound output.

Nearly the whole window,
looking as D150 says:

- no folder chosen yet,
  and no music where the player looked;
- a folder without music in it;
- a folder that is not there or does not answer yet;
- no permission to read the music on Android.

Persistent notification:

- the progress of the measuring (D107);
- no sound output on desktop;
- a keyring or keystore that does not answer,
  with Unlock on desktop,
  and measuring again because of it.

Notification that is not persistent:

- the selected track's file removed from the folder;
- the last track that could not be opened again;
- files that cannot be played,
  and files whose measuring failed (D122,
  D123,
  D131);
- a sound output lost while nobody touched the app;
- a folder that cannot be written (D147),
  once for a folder and a situation.

No message at all:
a search without a result,
which is the answer to the search and stands in it,
the marks on the rows,
and the lines in Settings.

#### When a system does not keep a notification

The owner:
"Also be aware some OSes don't properly support persistent notifications (or they don't follow Android semantics).
Deal with them in the best UX possible."

A persistent notification can disappear while its cause goes on.
[Since Android 14 a person can dismiss an ongoing one](https://developer.android.com/about/versions/14/behavior-changes-all).
A Linux notification server keeps one only if it reports
[the capability `persistence`](https://specifications.freedesktop.org/notification-spec/latest/protocol.html),
and one that a desktop portal is asked to keep
[is shown as that desktop decides](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Notification.html).
So a lasting state does not depend on it:

- The app shows a lasting state where it matters for as long as it lasts:
  a missing sound output at the playback controls,
  a folder that cannot be written and a silent keyring in Settings.
  That is a state and no message:
  it covers nothing and asks for nothing.
- The notification goes out once,
  when the state begins.
  The app asks the system what it can do and uses the most lasting form there is.
- Whoever dismisses it has read it.
  It comes again only when the state has ended and begun anew.
- When the state ends the app withdraws it everywhere.
- When a state stands in the way of what the person does,
  such as Play without a sound output,
  that is a message of the first kind and is answered on the spot.
- Nothing takes the place of a notification that cannot appear at all.
  The owner on 2026-12-24:
  "consider running on a system that can't show a notification at all or notification denied user error
  and let what's going to happen happen."
  And why:
  "It's the system standard interface for sending users things they might want to know about.
  If a user denies or uses a system that doesn't have it,
  then we can assume the user does not want to receive things they might want to know about.
  Going around the system standard interface for sending users things they might want to know about,
  even in the app,
  can be considered a dark pattern."
  D123 had decided the same for one message on 2026-10-14.
  So the app also asks for the permission once and never again (D107).
  On macOS and Windows the system can and the player cannot yet:
  that is a gap of the player,
  to be closed by notifications there and not by a message in the app.

### D149. No huge layout change without need (2026-12-23)

The owner,
on pictures of a player without tracks that had lost its header or its playback controls:
"I'm adding a new rule:
Huge unnecessary layout changes are banned.
'Today' doesn't violate this rule.
Consider overall feel/transition(term used loosely)."

And:
"I wasn't telling you to drop the redo.
I was only saying you have to not make the state worse and follow the new rule."

A state is judged by the overall feel of passing into the next one,
as when tracks,
a folder or a sound output come or go,
not by its picture alone.
A change of layout between them that is huge and not needed is out;
nothing may get worse than it was.
"Today" is the layout of 2026-12-23,
in which the header and the playback controls stand in the same place with and without tracks.
The owner said that it does not break the rule,
which does not make it the best one.
The look without tracks was chosen afterwards (D150).

The pictures were turned down for two more reasons.

- Words and a button ran across the middle of the wide window.
  E2 holds for this message on desktop too,
  although D110 says that desktop windows have no crease.
- The letters were unevenly spaced.
  `slint-viewer` draws with another renderer than the app unless it is told `--backend winit-femtovg`;
  the app itself spaces them evenly.

### D150. The player without tracks, no sound output, and no new text sizes (2026-12-24)

Chosen by the owner among built variants
(`questions/message-of-a-player-without-tracks-and-no-sound-output.html`).

Without tracks:
the first layout of the page,
"lined up,
with the words in the controls when there is no other room".

- The header and the playback controls stand as they do with tracks;
  the controls are switched off.
- The headline and the sentence under it start at the left edge and at the height of the first track title,
  so the list takes their place without a jump.
- One button,
  "Open a folder",
  and none in the two states in which the folder opens by itself.
  The settings are in the header.
- A headline that needs two lines is broken so that both are about equally long.
- When the window leaves no room for the message above the controls,
  the headline and the sentence stand in the controls' title lines,
  which are empty without a track.
  Note of 2026-12-31T16:31:00-05:00:
  since D162 such a window shows the round button in place of the controls,
  so there is always room for the message in the list.
  That was checked at every height up to 1000 with three text sizes,
  and the way into the title lines is gone from the code.

No sound output:
"No sound output" with a struck-out loudspeaker in the line under the track title,
after the track's place in the list,
for as long as it lasts.
Nothing moves when the output goes or comes back.
The system notification of D148 does the telling.

No new text sizes.
The owner on the variant with a larger headline:
"why am I not approving a larger headline?
Because we have not gotten enough control/confidence of the UI/UX yet
and introducing more font sizes now is a surefire move to dig ourselves into a hole later."
So a new piece of the player takes a text size the player already has.

Turned down:
the larger headline;
a player without playback controls until there are tracks;
only the new starting point,
which leaves the smallest window without a word;
a strip above the controls and a mark beside the play buttons for the sound output.

### D151. A permission is asked for once, and a refusal costs nothing else (2026-12-24)

The owner:
"I had to use many really bad Android apps that keep asking for permissions even after being denied.
Some of them restrict core app functions even because of that.
Some of them even uses algorithms and cloud to find out if we didn't really grant the permission
but made it look like we granted it."

And:
"the problem with these apps:
They don't require these permissions for core functionality."

- The app never opens the prompt for the music of the device by itself,
  also not at the first start.
  Playing does not need it:
  a chosen folder plays without any permission.
  The first screen shows `Allow access` and `Open a folder` beside each other,
  and only the press on the first one opens the prompt.
  Until this day the app asked at the first start,
  and by itself again at the next one after a refusal.
- For notifications it asks once in its life,
  at the first measuring (D107).
- A refusal takes away what the permission is needed for and nothing else.
  Without the music of the device a chosen folder plays everything;
  without notifications nothing is told (D148).
- The app takes a grant at its word.
  When the music of the device comes back empty,
  it says that no audio was found and offers a folder;
  it does not look for the reason.
- It holds no permission it does not need.
  Two came in with libraries and are taken out:
  "run at startup",
  which only let the measuring go on after a restart of the phone before the player was opened,
  and "view network connections",
  which nothing used.
  The app has no permission to use the internet.

The owner chose the first start ("Only when pressed") and the startup permission ("Remove it")
from options on the same day.

### D152. Settings has a page "Permissions" (2026-12-24)

The owner:
"And put a 'permissions' page in settings so users who are missing out by accidentally denying can check."

The page is there on every system.
The owner:
"Make 'Permissions' there on every system and leave it empty if a system needs none."
So the row stands in Settings on Android,
Linux,
macOS and Windows alike,
and where there is nothing to give or take the page holds its title and nothing else.

macOS has something to show already today.
The owner:
"I know at least Mac has really messy permissions that can deny reading dirs."
And:
"Mac also interact weirdly with external drives."
And on those drives:
"it also enforces full disk access permissions sometimes."
Read in the code on this day,
not yet tried on a Mac:
a denied folder inside the opened one counts as "nothing is there",
so its tracks leave the list without a word;
a denied opened folder counts as a drive that gives no answer.
Neither names the cause.

It is a row of the Settings list that opens a page of its own,
as Text size and Memory do.
For each permission a person can give or take it says what it is for,
what goes without it,
and whether it is allowed now.
A press leads to where it is changed.
On Android that is the system's prompt while the system still shows it,
else the app's page in its settings;
the permissions there are the music of the device and notifications (D151).

The page is there to be found.
Nothing points to it:
no badge,
no count of what is missing,
no message,
and a permission that is not allowed is shown as a state and not as a fault.

### D153. The desktop player is to ship as a Flatpak too, and to work under AppArmor and SELinux (2026-12-24)

The owner:
"Please note we're planning to distribute it as a flatpak too,
and it has to be compatible with apparmor and selinux."

- The Flatpak comes beside the other packages and replaces none.
- Work on the desktop player from now on takes both into account:
  a new call to the system,
  a new program it starts or a new place it writes to is checked against them before it is built.
- On Linux the page "Permissions" (D152) can therefore have something to show.

What the player reaches for today on Linux,
read in the code on this day:
the keyring,
the notification service and Plasma's job view over the session bus,
RealtimeKit,
PipeWire,
the file chooser through the desktop portal or `zenity`,
`xdg-open`,
`xdg-user-dir`,
the trash,
the mount table and `/sys/dev/block`,
file watching,
the hidden folder in the music folder,
and a decoder program for some AAC files.
What a sandbox changes for each of them is in `doc/planning/music-player-desktop-as-a-flatpak.md`,
what the two policies do in `doc/planning/music-player-desktop-under-apparmor-and-selinux.md`:
without changes a Flatpak has no notifications,
no keyring,
no sound,
a trash of its own and no copying of names;
AppArmor and SELinux leave the player alone on the usual systems,
except for the decoder program where a profile for `ffmpeg` is loaded.

The owner chose on the same day,
from options and by message ("We plan to self-host flatpak."):

- People get the Flatpak from a repository of our own,
  so that updates come by themselves,
  and also as a single file to download,
  which brings none.
  Not Flathub:
  read on 2026-12-24,
  its requirements want the extent of AI-generated code disclosed,
  let reviewers reject an app for it,
  and allow no AI in the build file or the submission.
- The player holds the permission for the Music folder from the installation on,
  so that the first start opens into the music.
  Any other folder is chosen in the system's dialog.

### D154. Parts that can stand on their own become packages of their own (2026-12-24)

The owner:
"And don't forget to untangle out libraries that can stand on their own as you go."
Before that,
about using `package/fs-id` to recognize drives:
"We've got a mix of everything here in this repo,
man.
This is part of the reason I started this monorepo."

- Something new that needs nothing of the player becomes a package of its own at once,
  or goes into the package that already does this job.
- What is tangled into the player today is taken out as work touches it.
  Which parts those are,
  who else in the repository needs them and in which order they come out is in
  `doc/planning/music-player-parts-that-can-stand-on-their-own.md` once it is written.
- When a part comes out,
  the copies of the same job elsewhere in the repository move onto it.

### D155. What the review before the merge of 2026-12-24 settled (2026-12-24)

This is **written by Claude**.
The owner has not decided this and can overrule each point.

An overall review in eight parts,
and two rounds on Android emulators after it,
found faults that were mended the same night.
Some mends needed a choice.

On every system:

- What the folder holds is named by the provider or the system,
  never by an id nobody can read.
  Until a provider has said a name,
  the folder is called "Selected folder".
- A setting,
  the chosen folder and the last place are written by one operation under one lock.
  A settings file that cannot be understood is put aside as `session.json.unreadable` before a new one is written,
  and one that cannot be read is left alone.

On desktop:

- A message that holds the keyboard does not run out,
  error cards included;
  when it goes,
  the keyboard is back where it was before.
  This amends D83.
- A track pressed while a folder is still being walked sounds at once.
  Next,
  Previous and the end of the track wait until the list for it is made.
- A quit waits for the levels just measured,
  within the time a quit had already.

On Android:

- A read that fails while a track plays,
  with no card leaving,
  goes on to the next track after a second and a half,
  with a notification:
  `Its file could not be read.`,
  and `They could not be read.` for several files.
  The second and a half is a choice and no measurement:
  it lets the news of a pulled card come first.
- The app takes the signal with which Android asks a process to let go of a card,
  and closes its files on every removable volume,
  because Android does not say which one is meant.
  A track on a second removable volume can pause for some seconds.

Known and left:

- On Android a library of a million tracks does not fit into the memory a phone gives an app;
  by reckoning the end comes at about 400,000 tracks.
  The plan for the rest is in `plan-a-million-tracks-on-android.md` beside this file once it is written.
- A folder that cannot be written keeps only the place that was saved last when another folder is chosen,
  because the session has room for one folder.
- Two copies of the desktop player that run at once can undo each other's settings.

### D156. What the desktop window builds of a large library (2026-12-24)

This is **written by Claude**.
The owner has not decided this and can overrule each point.

A library of a million tracks can hold 100,000 folders,
and the window stood still while the folder picker was built for all of them:
818 milliseconds at 10,000 folders,
measured on a rented machine.
The mends needed choices.

- The folder picker builds only the names in view,
  as the track list does.
  What a person sees and presses is as before.
- A screen reader is given the names in view,
  each with its place among all folders,
  and not all names at once.
  The ring that the arrow keys move was not announced then.
  Since D197 it is:
  the name with the ring is what a screen reader is given as the focused element.
- The names of more than 256 folders are laid out on a thread of their own,
  half a second after a new list has come,
  also while the picker is closed.
  Whoever opens the picker sooner sees its pane empty until that is done:
  about 0.6 seconds at 10,000 folders and 1.8 at 100,000.
  With two panes the old names stay until the new ones are ready.
  The 256 and the half second are choices and no measurements.
- That the picker is made ahead costs memory in a large library even if nobody opens it.
  How much is not known.

### D157. What the desktop window shows while a folder is walked for the first time (2026-12-24)

This is **written by Claude**.
The owner has not decided this and can overrule each point.

On a distant share the first songs came 37.7 seconds after the start,
because the window waited for the end of the whole walk,
and the walk waited for the player's own files in the folder.
The mends needed choices.

- The songs found so far are listed as soon as the walk reports them,
  and again each time their number has doubled.
  The folder a person is looking at stays on the screen when more arrive.
- A song pressed during the walk plays.
  While nothing is loaded the transport stays off,
  as before.
- A folder that holds no cache is walked before its mark and its cache are made.
  Levels and the place wait in memory until the cache is there.
  If it cannot be made,
  the private cache is used and the place is kept on this computer.
- A start with a saved song but no kept list still shows only that song and its folder until the walk ends.
- What is written for a new folder in its first seconds does not reach the folder if the player quits
  before the cache is made.
  The place is kept on this computer,
  and the next start makes the rest again (D158).

Measured on the imitated distant share,
from the start of the app to the first rows:
2.7,
2.8 and 6.5 seconds.
Nobody knows yet why the last one took so long.

### D158. What a quit leaves behind on the desktop (2026-12-24)

This is **written by Claude**.
The owner has not decided this and can overrule each point.

A quit waits for no drive that does not answer.
What follows was chosen for the least code.

- On a drive that answers,
  every measured level is in the music folder after a quit.
- On a slow or silent one,
  the levels measured since the last write of the folder can be lost,
  as when the player is killed.
  The next start measures them again by itself.
  No second place on this computer holds them.
- The place,
  the volume and the other settings are in the session file of this computer.
  The start after finds them,
  and its own writes bring the place into the folder.
- The mark of a new folder and the facts about its files are made again by the next start.
- A quit does not wait for the library's worker to free what it held.

### D159. When measured levels are written into the music folder (2026-12-24)

This is **written by Claude**.
The owner has not decided this and can overrule each point.

A desktop player that was killed while it measured lost the levels of the whole run,
because they were written only at its end.
The phone wrote after every batch,
which on a drive that knows only whole files comes to more than a terabyte for a million songs.

- Both apps write while they measure,
  and wait the longer between two writes the larger the file is:
  ten times as long as a link of 10 Mbit/s needs for the whole file.
  That is 22 seconds at 10,000 songs and 36 minutes at a million.
- What a killed player loses is what it measured since the last write.
  The next start measures it again.
  There is no second place for levels on this computer:
  one was built and taken out again,
  because it would save so little.
- A folder whose files take no additions gets the file written anew,
  and the private cache is used only where that fails too.

The numbers and the ways that were not taken are in
[the facts file on a cloud drive](plan-the-levels-file-on-a-cloud-drive.md).

### D160. The desktop player answers media keys and the system's media controls (2026-12-24T18:51:49-05:00)

On 2026-12-24 a trial of the Flatpak showed that media keys,
headphone buttons and the player panel of the desktop do nothing,
with and without Flatpak,
because the player offers no such service on any desktop system.
Asked whether it should,
with "All three systems",
"Linux first" and "Leave it" to choose from,
the owner chose "All three systems":
Linux,
macOS and Windows.

What the question said about it holds:

- The player tells the system the song's title,
  its folder and whether it plays,
  and the system sends back play,
  pause,
  next,
  previous and seek.
- Nothing is stored and no permission is asked for.
- The title can show in the system's panel and,
  as the person has set their system,
  on the lock screen.
- There are no cover pictures (D19).

D102 says "Media and volume keys stay with the operating system".
That stands:
the app binds none of these keys itself,
the system receives them and passes them on.
Volume stays with the system altogether (D43).

### D161. Every font size is in the catalog (2026-12-24T19:34:48-05:00)

The owner,
about the 11 pixels typed straight into the key badge in `ui/focus.slint`:
"Fix that.
And add a decision to music player saying every font size must be cataloged."
Asked for with it,
instead of a new entry for 11:
"Make it use our 12 instead."

So every font size in the player comes from the catalog,
and none is typed in where a text is drawn.
The key badge takes `Theme.body-small`,
which is 12.

How that is read here (**Written by Claude**):

- On the desktop the catalog is the type scale in `ui/theme.slint`
  and the four sizes a person can change in `ui/text_size.slint` (D145).
  What a person sets there is their own choice and needs no entry.
- On Android it is the typography of the app's Material theme.
- A catalog size multiplied by the system's text scale is still that size.
- A new entry is a new text size,
  which D150 rules out for now.
  A text that seems to need one takes the nearest size there is.

### D162. In a short window the deck becomes a round button (2026-12-24T19:57:11-05:00)

At 370 by 427 pixels the playback controls left one track row in view.
Seven ways out were built and shown;
the owner took none of them and answered:
"A short window:
Deck becomes a FAB.
[a video] Click/scroll anywhere else to dismiss full deck.
The FAB's 'icon' is 'first char of current album',
'first char of current track',
'play pause status',
'current mode',
each in a quarter."

The video (`radial-04-radialarc-v5-remapped.webm`) is Material Design's radial transformation:
a press on the button sends it along an arc to where the card will stand,
while its circle grows until the card fills it.
Closing runs the same way back.
In the video the background darkens;
here it does not ("No darkening list").

So:

- In a short window a round button floats over the list,
  and the list has the room the deck took.
- Pressing it turns it into the full deck,
  with every control the deck has.
- A click or a scroll anywhere else turns the deck back into the button.
- The button shows four things,
  a quarter each:
  the first character of the current album,
  the first character of the current track,
  whether it plays or is paused,
  and the current mode.

How the rest is read (**Written by Claude**,
and the owner can overrule each point):

- A window is short when the full deck would leave less than two track rows in view.
- The album is the folder the deck names,
  and both characters are the first ones of what the deck shows,
  as they stand there.
  A character is what a reader takes for one,
  also when it is made of several code points.
- The quarters stand in the order the owner named them:
  album and track above,
  play status and mode below.
- The button is one target.
  Its quarters show and are not pressed one by one,
  because a quarter is smaller than the 48 pixels a target has.
- Escape closes it too,
  and the shortcuts work without opening it.
- With the system's reduced motion the deck appears and goes without travelling.
- The letters take a size from the catalog (D161).

Asked the same day what a click beside the open deck does,
and whether Android gets the button too,
the owner answered (2026-12-24T20:09:08-05:00):
"No darkening list.
Close and act."
And:
"Both now".

So the list behind the open deck stays as bright as it is,
a click there closes the deck and does what it does without a deck,
such as playing the song it hits,
and a scroll closes it and moves the list.
The desktop and the Android app are built at the same time.

The owner on the built button and its recording (2026-12-24T21:38:43-05:00):

- The upper right quarter shows "Always the very first character" of the track,
  also when that is a digit of its number.
- "56px is enough.
  You can in fact check the math.
  assume 16px font size."
  The math:
  in a circle of 56 pixels a square of 16 fits into each quarter,
  with 2 pixels to the middle and 2 to the edge.
  So letters and marks are 16 pixels,
  a size of the catalog.
- The opened controls stand "At the bottom".
- "No lines between the quarters.
  Approve everything else."
  Approved with that:
  for the mode the marks of what gets played
  (a numbered list,
  a folder with the shuffle arrows and so on),
  sound bars for playing and two bars for paused,
  a shadow with a thin edge in place of darkening.

The owner on the button built for Android (2026-12-24T23:04:22-05:00),
which had opened a floating card in the middle of the window:

"This ain't it.
The FAB and deck should always be at their usual positions
(so phone held sideways would have the fab on right bottom corner of left half
and expands into a deck taking up the bottom of left half)."

How that is read (**Written by Claude**):

- The opened deck is the deck of a tall window,
  at the same place and of the same width,
  height and shape:
  in one column across the whole bottom,
  with two panes across the bottom of the left one.
  It lies over the list there and takes no room from it.
  There is no card of its own,
  so no margin,
  rounded corner or width limit.
- The button stands in the lower corner,
  at the end of the line,
  of the area that deck takes.
- Only the list under the button keeps room at its end;
  with two panes the track list keeps its whole height.
- Everything outside that deck is "beside it".
- The opened deck never covers the top row or the header,
  as in a tall window.
  Where the rest is too low for the whole deck,
  as in a window of 360 by 360,
  the deck scrolls inside.
  So a click or a finger always finds a place beside it.

What it does when the system asks for less motion is decided in D172:
it appears and goes at once.

The owner on the page with the pictures and recordings of the desktop's finished button (2026-12-25T01:34:15-05:00):
"You just opened a page.
I approve it."
That covers the desktop as built,
also the open deck that leaves the top row free.
The Android button is shown on its own.

The owner on the page with the pictures and recordings of the Android button and deck (2026-12-25T02:28:10-05:00):
"Right,
but the message goes to the right half,
because then it doesn't need to dodge."
So button and deck are accepted as on that page.
With two halves side by side a message stands at the bottom of the right half,
at the same place whether the deck is open or not,
and nothing lifts it.
That it holds in a tall window with two halves too,
such as on an unfolded phone,
is the owner's answer of 2026-12-25T02:30:21-05:00:
"Right half there too".
The desktop app already did so.
In one column,
such as in split screen,
there is no right half:
there it stays over the button or the opened deck,
as built (**Written by Claude**).

Turned down with the floating card:
a smallest window height,
title lines that give way first,
one button for the four modes,
list and controls that scroll as one,
controls beside the list,
and the row of these one after another.

### D163. Undo by keyboard works while its message is there (2026-12-24T20:02:24-05:00)

The owner,
on bringing a deleted track back with the keyboard:
"Ctrl+Z only while the message is there."

So Ctrl+Z,
on the Mac ⌘Z,
does what the button `Undo` in the message does,
on the desktop and on Android with a keyboard.
Once the message is gone it does nothing,
and nothing is remembered longer than the message shows.

### D164. The desktop pauses when the headphones are pulled out (2026-12-24T20:02:24-05:00)

The owner,
between pausing and going on through the speakers:
"Pause".

It is what the phone does.
Music never starts to come out loud because a plug or a radio link was lost.

### D165. Files that are only in the cloud are measured like all others (2026-12-24T20:02:24-05:00)

OneDrive,
iCloud and Google Drive list files that are not on the computer until something reads them.
Measuring all of them downloads the whole library.
The owner,
asked whether to measure only those already there:
"We talked about this,
measure all anyway."

So the background measuring makes no exception for them,
as the owner had said before
("Everything,
in the bg").

### D166. In a narrow window "Open folder" becomes an icon button (2026-12-24T20:02:24-05:00)

The owner,
on a folder name that is cut beside the button:
"the button becomes an icon button in this case."

This widens D139.
There the label went only when the name then fitted whole;
now it goes whenever the name is cut and gets more room without it.
Tooltip,
spoken name and the 48 px target stay as D139 has them,
on the desktop and on Android.

### D167. Two lines are laid out as well as limits allow (2026-12-24T20:02:24-05:00)

Asked to choose between lines of equal length and letters that are never spaced out,
the owner took neither:
"we are using a pretext-like algorithm to layout the text as good as it can be within limits."

So the layout of `paired-text` stays as it is,
with the limits it has:
up to 0.022 of the letter size to fit a line,
and up to 0.088 to give two lines of a name the same right edge.
The second one comes from the study of 2026-12-18,
where the owner chose "Rebalance and fit" with letters spaced that far before their eyes
([the record](HANDOFF.md)).
A line that would need more stays shorter than the other.

The owner on that second limit when Claude had read the answer as ruling it out:
"wouldn't that be fine?"
It is.

### D168. The Flatpak may ask the system about drives (2026-12-24T20:02:24-05:00)

The owner,
on letting the Flatpak talk to UDisks so that it lets go of a drive that is ejected:
"yes".

The package names that one permission,
and what for,
beside those of D153.

### D169. Other apps on Android see a part of a long queue (2026-12-24T20:03:15-05:00)

The owner,
on what an app that controls the player gets to see of the queue:
"a part".

That is up to 1,000 songs around the one playing,
and the part moves with it.
With shuffle over everything the whole queue would take more memory than Android gives the app
from about 180,000 songs on (worked out,
not seen).
The notification,
the lock screen,
the car,
watches and headphones show no list,
so nothing changes there.

### D170. The question about notifications says what they are for (2026-12-24T20:04:27-05:00)

The owner first asked whether the system's own dialog can show the reason,
and then decided:
"On systems where we can suggest what we're using the permission for,
just show it unprompted.
On systems where we can't,
display a snackbar saying what the permission is for while the allow/deny system dialog is pending."

So the app asks by itself,
and nobody has to find a row in the settings first:

- Where the system's dialog takes a text from the app,
  the reason stands in the dialog and nothing else is shown.
- Where it takes none,
  a snackbar says what the permission is for while the dialog waits for an answer,
  and goes with the answer.

What each system can do,
looked up on this day:

- macOS takes no text.
  Apple's list of [reason texts](https://developer.apple.com/documentation/bundleresources/protected-resources) has none for notifications,
  and the [request](https://developer.apple.com/documentation/usernotifications/unusernotificationcenter/requestauthorization%28options:completionhandler:%29)
  takes only the kinds of notification.
- Android shows none either.
  Android 17 has `android:purposeString` for a permission,
  which "may appear in the runtime permission grant dialog" (`attrs_manifest.xml` of its SDK).
  Tried on the emulator the same evening with Android 17 QPR2 (API 37.2) and the newest Canary:
  an app with the text installs,
  and the dialog is the same with and without it,
  for notifications and for the music of the device.
  The system's switch for it is compiled in as off,
  no code of the dialog reads it,
  and the SDK of Android 18 Beta 2 has the attribute no more.
  Not tried on a phone.
- Linux and Windows do not ask.

How the rest is read (**Written by Claude**):

- The moment stays that of D151:
  once in the life of the app,
  at the first measuring.
  On the Mac this is new;
  until now it asked only on a press in Settings.
- A refusal is final,
  as D151 has it.
  The page of D152 is where a person changes their mind.
- The permission for the music of the device is still asked for only on a press (D151).
- As no system that asks shows a reason today,
  the snackbar is the way on Android and on the Mac.

### D171. Songs are opened from a file manager, never from inside the app (2026-12-24T22:06:32-05:00)

The owner:
"Avoid supporting opening a file or multiple files from a file manager from inside the app,
ever;
still properly support opening a file or multiple files from a file manager by clicking inside a file manager invoking our app;
in situations where we'd have full control of the dir we open the most common parent dir;
in situations where we'd not have full control of the dir and only have visibility into the opened files,
we call it a virtual folder."

What this replaces:
until this day only Linux offered the player for songs,
several songs at once ended it with "unexpected argument",
and a song that was opened was selected but not played.
From inside,
both apps offer only folders,
and that stays so.

How the rest is read (**Written by Claude**):

- It holds for Linux,
  the Flatpak,
  Windows,
  the Mac and Android.
  A virtual folder is what the Flatpak and Android get when the system hands over songs and not their folder.
- The most common parent is the deepest folder that holds all the opened songs;
  for one song it is the song's own folder.
  It is opened like a folder a person chose,
  except for the next start.
- The owner on the next ordinary start (2026-12-24T22:42:09-05:00),
  between "My own folder again" and "The folder of that song":
  "My own folder again".
  So what comes in from outside is a visit:
  the next start shows the folder the person chose with "Open folder",
  at the place where they stopped there.
  It holds for a real folder,
  a virtual one and songs from several drives alike.
  A folder or song named on the command line comes in the same way and is a visit too
  (**Written by Claude**).
- The first of the opened songs is selected,
  and "Auto-play on select" in Settings decides whether it plays
  (D129,
  on by default since D133),
  as for a song clicked in the list.
  The owner pointed to that setting (2026-12-24T22:07:18-05:00).
  Until then the desktop passed it over:
  only `--start-playing` on the command line made a named song play.
- A virtual folder lists the opened songs and nothing else.
  Nothing is written beside them;
  their levels go to the private cache.
- A song can be moved to the trash from there only where Undo can put it back:
  yes for ordinary files on several drives,
  no for songs the Flatpak or Android was only lent.
  A lent song is a single file that lies directly below its own document in the Flatpak.
  A folder chosen in the system's dialog lies there too,
  but it stays an ordinary folder with "Move to trash" in its menu (**Written by Claude**,
  2026-12-31).
  Where the system does not say where that folder really is,
  as on Ubuntu 24.04,
  the player says so and leaves the song alone
  ([7355](https://github.com/Aquaticats/Monochromatic/issues/7355)).
- A player that already runs takes the songs,
  and no second one starts.
- Songs from different drives have no folder in common that anybody means,
  so they make a virtual folder too.
- The documents used "virtual folder" for the pages named by a letter;
  those get another word,
  so the term means one thing.

### D172. Less motion takes away the big movement and leaves the small animations (2026-12-25T01:24:13-05:00)

The owner,
first about the Mac (2026-12-25T01:22:52-05:00):
"Mac's reduce motion is different than everyone else's.
Even with reduce motion,
Mac only eliminates some animations."
Then for every system:
"And what we really should do for reduce motion on every platform:
as in Android dev settings terminology,
animator animations are not eliminated,
unless Android dev settings explicitly turns that one off too."

Asked what the round button of D162 does then,
which travels and grows into the full controls,
the owner chose "At once" over a fade and over keeping the movement.

So,
on every system that asks for less motion:

- The round button and its deck change places at once,
  with nothing in between.
- The small animations stay:
  changes of color,
  check marks,
  short fades,
  a switch that slides over.

How each system says it (**Written by Claude** from the sources linked):

- Android has three scales:
  for windows,
  for transitions and for animators.
  With the scale for windows or for transitions at zero the big movement goes.
  With the scale for animators at zero everything goes.
  The accessibility setting `Remove animations`
  [sets all three to zero](https://android.googlesource.com/platform/packages/apps/Settings/+/refs/heads/main/src/com/android/settings/accessibility/DisableAnimationsPreferenceController.java),
  so an app cannot tell it from the developer settings,
  and everything goes there too.
- macOS asks an app to
  [avoid large animations](https://developer.apple.com/documentation/appkit/nsworkspace/accessibilitydisplayshouldreducemotion),
  which is this rule.
- Linux says it through the
  [settings portal](https://raw.githubusercontent.com/flatpak/xdg-desktop-portal/main/data/org.freedesktop.portal.Settings.xml).
- On Windows Slint 1.19 drops every animation by itself when the system's animations are off.
  The player has to keep the small ones there.

### D173. Measuring uses several cores also while music plays (2026-12-25T03:10:00-05:00)

Android measures with one thread while the phone charges.
Claude proposed several threads there while no music plays.
The owner:
"even when music is playing."
And on Claude's condition that nobody is using the phone (2026-12-25T03:12:00-05:00):
"exempt when our app is in the foreground" "...and is the only app visible."

It goes with the owner's words of 2026-12-23 on measuring everything in the background:
"'on a phone it also slows down what you want to hear' - not necessarily true if we are smart."

So several threads measure while nobody uses the phone,
and while the player itself is in front and the only app visible.
While another app is visible,
also beside the player in split screen,
one thread measures.
Music never lowers the number:
what keeps it whole is that what is heard is read and decoded first.
How many threads,
and by what Android tells that the phone is in use,
is found by the run that builds it (**Written by Claude**).
**Written by Claude** (2026-12-25T11:19:00-05:00):
the owner's words name the measuring,
not one of its two jobs,
so the foreground service and the charging job both measure with several threads while D173 allows them and one otherwise.
**Written by Claude** (2026-12-25T14:50:09-05:00):
the threads of both jobs read behind the playing song,
and their priority follows their number:
nice 9 while several may measure,
the lowest while one does.
At Android's thermal status `THERMAL_STATUS_MODERATE` or above one thread measures.
`DECISION.peak-sweep-parallelism.md` has the Pixel 6 figures and the Android source lines.

### D174. On Windows a setup file tells the system about the player (2026-12-25T15:25:20-05:00)

Asked who should write into Windows that the player exists,
the owner chose "A setup file (Recommended)",
over a button in Settings,
a Windows package and nothing.
What the question said it does:
the person downloads it and runs it once,
and Windows warns that it does not know the publisher;
afterwards the player is in the Start menu,
under "Open with" and in Default apps,
and the media panel names it;
the program,
a shortcut and registry entries are stored for that person's account only,
and all are removed under Installed apps;
the plain program stays available beside it and writes nothing.
The trials behind it are in [the plan](plan-songs-opened-from-a-file-manager.md#ways-for-windows-to-know-the-player).

### D175. Every start goes to the running player (2026-12-25T15:25:20-05:00)

Asked what a start without a song does while the player runs,
the owner chose "Running player (Recommended)" over a second player.
What the question said:
the running window comes to the front where the system allows it,
and asks for attention where it does not;
two folders playing side by side are given up.
So there is one player for each person,
on every desktop system,
with or without songs named (D171 said it for songs).

### D176. Messages in the Android player stay where they are built (2026-12-25T15:25:20-05:00)

Shown the pictures in `android-messages/`
and the one weak spot
(with the phone sideways,
Android darkens the sentence beside its own question,
and its letters then have a contrast of 3.66 to 1),
the owner chose "Right as it is (Recommended)" over larger letters there.

### D177. The icon on computers is a light triangle on a thicker dark one (2026-12-25T17:56:33-05:00)

The icon was a white triangle with nothing behind it,
so it could not be seen on white or light surfaces,
such as the "Open with" list,
the title bar and the taskbar of Windows in light colors.
Asked which icon the computer versions should get,
and shown [today's and three others](the-desktop-icon-on-light-and-dark-options.svg) (a black tile,
a white triangle with a dark edge,
one blue),
the owner answered in their own words:
"#eee triangle on a bigger (as in stroke size) #111 triangle".

Both strokes follow the same triangle.
The light stroke is 2 and the dark one 5 of the icon's 24 units wide,
chosen from five pairs drawn at real sizes:
at 16 pixels the dark edge is then a whole pixel wide.
This is **written by Claude**.
The Android icon stays white on black,
because the question was about computers.

### D178. The next release follows four open pieces (2026-12-25T19:40:48-05:00)

Asked by another session that collected the open questions of all sessions,
through the question tool,
the owner chose "After those pieces (Recommended)".
The release goes out once these are on `main` and tested together:

- many songs at once from Explorer,
- the trial of a million songs in the running Android app,
- the folder that is read twice after a cancelled walk,
- the pictures in the README.

No date was named.
The answer reached this file through that session's message;
This is **written by Claude**:
the owner is told once more,
in this session,
before the release is started.

### D179. Nothing is promised about the place in a song after the phone itself restarts (2026-12-25T19:45:08-05:00)

The owner,
asked whether a restart of the Pixel 6 should be tried:
"Skip it,
say this is something we won't bother to make right or wrong."

It is untested,
and no behavior is promised either way.
An update,
an ended process and swiping the app away were tried on that phone and keep the place.

### D180. What needs a person's hands is tried in virtual machines (2026-12-25T19:45:08-05:00)

The owner,
asked which short trials to do by hand
(headphones pulled out of the Pixel and of the computer,
a USB stick on the Windows laptop):
"I don't exactly have wired headphones...but you already did the scenarios in vms,
right?
If so,
good enough,
if not,
do it."

So a sound output that disappears and comes back while a song plays,
and a drive that is removed and comes back,
are tried in an emulator,
a guest or on a runner,
and nothing waits for the owner.
Both answers came through the session that collected the open questions.

### D181. The Flatpak's update source lies at Cloudflare, and the release workflow signs it (2026-12-25T20:40:42-05:00)

Asked through the question tool where the Flatpak repository of D153 should live,
the owner chose "Cloudflare storage",
against the recommended GitHub repository of its own.
Asked who holds the key that signs the updates,
the owner chose "The release workflow (Recommended)".

As the options said,
that means a storage bucket of its own with an access key of its own,
the signing key in the secrets of the release workflow,
and an encrypted backup of it beside the Android key.
Files are uploaded in the order that never shows a half update:
everything new first,
the summary that names it last.
What was tried and measured is in
[the page about the Flatpak repository of our own](../../../doc/planning/music-player-desktop-the-flatpak-repository-of-our-own.md).
The next release does not wait for it,
because the single file ships either way.

### D182. What lies between two samples is worked out from forty of them (2026-12-25T22:01:53-05:00)

This is **written by Claude**.

A song can be mastered so loud that the line a converter draws through its samples goes above full level
where no sample does.
The meter drew that line through four samples at a time.
On 884 songs of a real library it read up to 3.83 dB too low,
and 71 songs still went above full level after being turned down.

It now uses a filter of the kind the standard for such meters (ITU-R BS.1770) uses,
from forty samples and at three points between every two.
No song of the 884 goes above full level any more.
On a computer that costs no more time than before,
on a phone's kind of processor a quarter more.
Fifty-two samples would bring the largest error from 0.23 to 0.16 dB for a fifth more time;
twelve,
as the standard's own example has,
were up to 1.94 dB off on invented signals.
Because the measuring changed,
every device measures its library once more.
The figures stand in [`truepeak-core/README.md`](../truepeak-core/README.md#what-it-measures).

### D183. A figure says whether a person sees it or only the app has it (2026-12-26T02:03:56-05:00)

The owner,
on a table that gave the time until the "whole list" is "visible":
""Whole list visible (to user)" is never a good metric,
because even in the most extreme case the app displays only 150 or so tracks at most (8k screen vertical).
If you meant "Whole list visible (to app)",
you were too vague."

The figure was the moment the app held every row in memory.

This is **written by Claude**:
measurements,
changelogs and reports name what a person notices
(the first songs on the screen,
a tapped song that sounds) apart from what the app has done inside
(all rows in memory,
the folder read to its end).
An inner figure stands with what a person cannot do until then,
and never in a changelog on its own.

### D184. A time decides nothing in the ordinary tests (2026-12-26T03:55:00-05:00)

The owner,
on a release that three red tests had stopped:
"Why would we run timing-dependent tests on machines whose load aren't predictable?"
And on speed tests in a workflow of their own:
"gh CI can run multiple jobs one after another in a workflow,
why not fold that in a release workflow so everything runs on gh?"

There was no reason.
The release runs the whole suite on every system,
and tests with a time limit had become part of that suite.

- A test that takes a time prints it in the ordinary suite and fails for nothing else than a wrong result.
  What does not depend on the machine is counted instead,
  such as the songs a turn goes through.
- Speed is a job of its own in the release workflow,
  as it is for async-prompt:
  a machine for itself,
  where the last release and the new one take turns,
  so what else the machine does falls on both.
  A slower one is not released.
- What is tried after a release is out,
  its files,
  their attestations and the Flatpak from the repository of our own,
  is the last job of the same workflow.

This is **written by Claude**:
the limits themselves stay and hold in a release build;
the two jobs come with the release after 0.2.0,
which does not wait for them.
A test that is not about time and still needs another thread to be quick is a faulty test and is mended,
wherever it runs.

### D185. Alphas come out without being asked about (2026-12-26T04:22:00-05:00)

Narrowed on 2026-12-28 by the owner:
"Change the alpha rule(s) to say auto publish only triggers for critical bug fix/perf work."
Any other alpha is asked about first
(`AGENTS.md` rule `WNR`).
What an alpha leaves out,
as told here,
holds on.

The owner:
"I'm granting you standing authorization to release alphas."
And a moment later,
on hearing that the player's release workflow refuses them:
"Music player should have set up alpha releases too.
So fix the workflow."

An alpha is a version that ends in `-alpha.N`,
as for the crates of this repository.
The owner's standing rule for them is of 2026-11-11:
"make the release pipeline avoid running any extra work for alphas",
and before it "Alphas don't even have to resolve all flakes"
([what an alpha release leaves out](../../crate-release/cli/README.md#what-an-alpha-release-leaves-out)).

A version without that ending is not covered:
the owner is told before it starts,
as for 0.2.0.

This is **written by Claude**,
none of it said by the owner:

- The first sentence was read as the music player and the packages taken out of it.
  The owner then made it a rule for everything:
  `AGENTS.md` rule `ALR`,
  an alpha release on GitHub is pre-authorized.
- The workflow learns them at once and not after 0.2.0.
  0.2.0 is not out yet,
  so the first alpha may be one of 0.2.0 itself:
  whichever is ready first comes out first.
- An alpha of the player builds and signs every file,
  and waits for no push check,
  no test suite and no speed comparison.
- An alpha does not go into the Flatpak repository,
  so nobody who installed the player from there gets one by an update.
  It stands on GitHub beside its other files.
- Android updates an app only to a higher number,
  so the number that is made from the version gets room for the alphas.

### D186. The Mac file of a release is built on a Namespace machine (2026-12-26T06:20:00-05:00)

GitHub had no free Mac twice while 0.2.0 was built,
and dropped the job after 15 minutes each time.
The owner has a plan at Namespace,
a company that rents machines for GitHub jobs.
Asked where the Mac file of a release should be built from now on,
the owner chose "Namespace for every release" over "Only alphas and test runs there" and "Stay on GitHub".

What the question said beside it:
the job holds no key and only reads our public code,
the file people download is then built on the machine of a second company,
one job of 13 minutes takes about 780 of the plan's 250,000 units a month,
and 0.2.0 stays as it is.

At 06:24,
while the third try of 0.2.0 waited for a Mac of GitHub's,
the owner went further:
"Don't bother with getting a mac on gh for music player releases ever,
and not even now."
So 0.2.0 is built on a Namespace Mac too,
and no release waits for one of GitHub's again.

This is **written by Claude**:
the run of 0.2.0 that waited was stopped;
it had published nothing.
A run keeps the workflow it was started with,
so 0.2.0 comes from a new run,
and with everything that is on main by then.
The machine has the same macOS as before (15),
so the file stays what it was;
everything else of a release stays on GitHub.
The new run starts once a trial has built the file there and its tests are green.

### D187. Every release goes on the owner's phone and computer (2026-12-26T18:02:00-05:00)

The owner,
back after half a day in which two alphas had come out and were installed nowhere:
"Get the latest vers on my phone and this pc - and make this standing for Music Player.
I gotta dogfood."

So whoever releases the player puts that release on the owner's phone and on the owner's computer,
without asking,
in any session.

This is **written by Claude**:
the latest version is read as the newest published one,
alphas included.
A change that is on `main` and in no release is not installed.
The app is installed over the one there and never removed first,
so the library and the place in the song stay.
A player that runs on the computer is not closed:
it keeps the old program until the owner quits it.
The steps are in [the release runbook](../../../doc/runbook/release-the-music-player.md),
"Cut a release".

Added 2026-12-27T04:12:00-05:00:
at 04:06 that night the script that put 0.2.1-alpha.4 on the phone played loudly from it and woke the house.
It had set the volume to 0,
Android ignored that without an error,
and the script did not read it back.
The owner:
"You should have set system volume of my Android phone to low automatically and deterministically."

So nothing plays on the phone before its volume was brought down **and reads as 0**,
twice:
before the app is started and right before it plays.
When it does not read 0,
or cannot be read,
nothing plays,
and the install is finished without that check.
The volume is left at 0 afterwards,
and the owner turns it up
(how it is checked and that it stays at 0 are **Written by Claude**).

Changed 2026-12-28T03:50:00-05:00:
the installs of 0.2.1-alpha.5 and 0.2.1-alpha.6 still used the phone's own volume,
although the slider of D194 was there.
The owner:
"I introduced the volume slider just for this?"
So a trial silences the player itself with that slider and leaves the phone's own volume alone.
The row in Settings must read "0%,
silent" before anything plays;
otherwise nothing plays.
The slider goes back to what it said before once playback is paused
(that it goes back is **Written by Claude**:
the owner uses this player,
and it would be silent for no visible reason).

### D188. File details shows everything there is about a song (2026-12-26T19:48:00-05:00)

The owner asked whether File details shows too little,
saw built versions of it
([the page](questions/file-details-shows-more.html)) and answered:
"Everything and the kitchen sink,
just order smartly."
Then:
"Order - you choose."
and "I'm pre-approving this."

So both apps show every tag the file holds and everything that is known about its sound and the file itself.

This is **written by Claude**:
the order,
the words and how it is built.

- The rows stand in groups,
  from what people ask first to what nearly nobody asks.
  A row or a group that has nothing to say is left out,
  except the rows of Sound and File:
  those say "Unknown".
  1.  The file name and its folder.
  2.  The recording,
      right below and without a heading:
      Title,
      Subtitle,
      Version,
      Artist,
      Album,
      Album artist,
      Track ("4 of 12"),
      Disc ("1 of 2"),
      Date,
      Genre.
  3.  Sound:
      Format with its bit depth (`FLAC, 24-bit`),
      Bit rate,
      Sample rate,
      Channels,
      Duration,
      True peak,
      Playback level.
  4.  File:
      File size,
      Modified,
      Created,
      Picture (`Front cover, JPEG, 1000 × 1000, 240 KB`),
      Encoder,
      Encoder settings,
      Encoded by,
      Encoding date and Tagging date.
  5.  People:
      Composer,
      Lyricist,
      Writer,
      Arranger,
      Conductor,
      Ensemble,
      Soloist,
      Performer,
      Remixer,
      Producer,
      Engineer and whoever else is named.
  6.  Release:
      Work,
      Movement,
      Label,
      Catalog number,
      original date,
      artist and album,
      Country,
      Medium,
      Type,
      Copyright,
      License,
      Language,
      Mood,
      Tempo,
      Key,
      Grouping,
      Rating and the like.
  7.  Levels written in the file:
      ReplayGain and the like.
      The player does not use them:
      it measures.
  8.  Comments and lyrics:
      each text below its label and over the whole width.
  9.  Chapters:
      time and title.
  10. Links and numbers:
      web addresses,
      ISRC,
      barcode,
      MusicBrainz,
      AccurateRip.
  11. Other tags:
      whatever has no place so far,
      under the name it has in the file,
      and the names made for sorting.
      Data that is no text says only how much it is.
- Everything stands in one list that scrolls,
  and nothing hides behind a "show more".
  The owner:
  "people can scroll,
  so that's why we can get away with putting everything in there."
- Playback level says by how much the player turns the song down.
  It never turns one up.
- A picture in the file is told as a line of text.
  It is not drawn ([D19](#d19-no-album-art-permanently)).
- A value stands right below its label,
  and short facts stand side by side in columns,
  as many as the width and the text size leave room for,
  up to five.
  They are read from left to right and then downwards,
  in the order of this decision.
  A value that does not fit its cell on one line takes the whole width.
  Duration,
  Bit rate,
  True peak and Playback level always keep their cell,
  so nothing moves when a measurement arrives.
  Chapters stay a list:
  the time,
  and the title right beside it.
  The owner,
  on 2026-12-26,
  with the empty space between the labels and the values at the right edge marked in a picture:
  "Fix this problem too."
  And then:
  "Use columns where appropriate."
  How the columns are laid out is **written by Claude**.
- The dialog uses nearly the whole window,
  up to a width of 840.
  On a screen with a hinge or a fold nothing of it lies on that line:
  with a vertical one it stands whole in the right half,
  with a horizontal one its rows leave the line free as the app's lists do.
  The owner,
  on 2026-12-26:
  "since the popup is modal,
  we don't need to limit their sizes too much - just take care to not make text land on hinges on hinge-ful screens
  (this means some screens would have it only on the right side)."
  The number is **written by Claude**.
- Several values of one tag stand in one row.
  The same value from two kinds of tags in one file stands there once.
- "Created" is left out where the system does not know it,
  as on Android.
- The duration is the measured one,
  and the file's own until the song is measured.
- What the old ID3v1 tag at the end of an MP3 says is used only where no other tag says it:
  it cuts every text at 30 characters.
- Technical data that iTunes writes as comments goes to "Other tags".
- The file's words are shown as they are.
- Reading comes from one package,
  `package/audio-file-facts/core-rust`,
  which gives both apps the finished rows in this order.
  The apps add what only they know:
  name,
  folder,
  size,
  dates,
  true peak and playback level.
  Android's own reader (`MediaExtractor`) goes from this dialog:
  what the player can play,
  the package can read.
- The click starts the read on its own thread and the window keeps running.
  The dialog opens when the facts arrive or after 120 ms,
  whichever is first
  (the 120 ms are **Written by Claude**:
  of the 4,428 files in the owner's library 99.8 of 100 were read within 66 ms,
  measured 2026-12-26).
  When the facts arrive first the dialog opens with everything in it.
  When the wait ends first it opens as tall as the window allows and says that it is reading,
  so nothing moves when the rows come.
### D189. Show in file manager selects the song (2026-12-26T20:53:03-05:00)

The owner:
"'Show in file manager' should open file manager with the file pre-selected in it."

- The file manager opens the song's folder with the song selected.
  On Linux the player opened only the folder until then.
- Where no file manager can be told which file is meant,
  the folder opens,
  and the message says so.
  This and the rest is **written by Claude**.
- The window does not wait for the file manager.
- The code is a package of its own,
  `package/show-in-file-manager/core-rust`.

### D190. A file Symphonia refuses without good reason goes to FFmpeg (2026-12-26T22:26:48-05:00)

The owner:
"Auto fallback to ffmpeg for cases where symphonia is too strict or outright wrong (and we can prove)."

It follows from the answer to "Why webm can't?":
Symphonia refuses a whole file for a missing entry that no player needs,
and FFmpeg reads the same file
([the proof for WebM and Matroska](../../../doc/troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid.md)).

What this means in the player (**Written by Claude**):

- The player holds a list of proven refusals:
  the format,
  the words Symphonia answers with,
  and the page that proves that the file is valid or that the missing entry is not needed to play it.
  Only an answer on this list sends a file to FFmpeg.
  Any other error stays what it is today:
  a damaged file is told as one that cannot be played.
- It happens without a setting and without a message,
  as with HE-AAC.
- FFmpeg is the one installed on the computer,
  found and started as for HE-AAC;
  the player still brings none
  (the owner on 2026-12-17:
  "HE-AAC uses an installed FFmpeg on desktop,
  without bundling it").
  Without it such a file cannot be played,
  as today.
- "Outright wrong" also means a file Symphonia plays without an error but with the wrong sound.
  No answer gives such a file away,
  so its entry on the list names what the file says of itself.
  The first is FLAC with 32 bits per sample:
  Symphonia 0.6.1 has one bit too few where it puts two channels together,
  and loud samples come out wrong by up to full scale
  ([the proof](../../../doc/troubleshooting/symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly.md))
  (added 2026-12-26,
  **Written by Claude**).
- Each entry has a test with an invented file that Symphonia must refuse.
  When a later Symphonia reads it,
  that test fails and the entry goes.
- Playing,
  measuring and seeking use the same way.

The player lists files ending in `.webm`,
`.mkv` and `.mka` from then on,
in both apps
(**Written by Claude**).
Without that the proven refusals could not occur:
all of them are in these formats.
They are treated as `.mp4` files are today:
one with a picture is listed too,
and its sound is played.
Telling them apart would mean opening every such file while the folder is read,
which a slow drive pays for with each one.

Not covered by the owner's words:
Android,
where an app finds no installed FFmpeg.
There such a file stays refused.

A stereo FLAC file with 32 bits per sample is not refused,
so on Android,
and on a computer without FFmpeg,
it plays as Symphonia decodes it,
and its loud passages can sound wrong.
That stays so until Symphonia releases the fix,
which others have reported and written
([what is open there](../../../doc/troubleshooting/symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly.md));
on 2026-12-27 it was not merged.
Since the same evening it no longer waits for that (D195).
The two other ways were weighed and are worse:
a decoder of our own means carrying a patch of several hundred lines,
and refusing every such file also takes away those that play right.
The test of the list's entry fails once Symphonia decodes them,
and tells us that this is over.
This is **written by Claude**.

Note added 2026-12-27 (**Written by Claude**):
the list is empty now.
The fork's Symphonia reads every file it once listed
(32-bit FLAC,
Matroska without a listed element,
Matroska with junk after an unknown-size Segment,
WAV IMA ADPCM declaring 3 bits),
so `decode_refusals.rs`,
its FFmpeg fallback and the list's tests are gone;
the fixtures stay as tests that Symphonia reads those files.
The owner's decision for FFmpeg stands for everything Symphonia cannot decode,
such as HE-AAC.

This is **written by Claude**:
File details asks an installed `ffprobe` about a file Symphonia cannot read,
also when the player does not play it:
the list above says what is played,
while any unreadable file may still have facts to show,
and without `ffprobe` or a usable answer the dialog says "Unknown" as before.
The end-to-end suite checks a hanging stand-in `ffprobe`:
File details shows "Reading the file…" while it runs,
an ordinary file shows its facts at once,
and Ctrl+Q or SIGKILL of the app ends the stand-in.

A film the drive gives faster than its header is read may be whole already;
it stays,
because it fits.
This is **written by Claude**.

### D191. UniFFI comes from its makers' newest commit (2026-12-26T23:54:56-05:00)

The owner:
"Fix our fault and try to track latest UniFFI."
Earlier the same day:
"We don't need our own copy of uniffi since upstream merged our pr,
right?"

- The Android app takes UniFFI from `mozilla/uniffi-rs`,
  newest `main`,
  and no longer from the fork `Aquaticat/uniffi-rs`.
- "Our fault":
  the loader of the unit tests made a new copy of the host library at every call.
  It makes one for each class loader
  (Java refuses to load one file into two of them).
- "Track":
  the daily update moves UniFFI like every other dependency,
  and a commit that breaks the app's tests is found by the checks after the push,
  so it already reached `main` and the checks stop further work there
  (how that is built is **Written by Claude**).
- It goes back to released versions once a release has the setting `loader_function`.

### D192. A wrong song after a hard stop of the Android app is mended only without more code (2026-12-27T04:07:00-05:00)

A trial on an emulator ended the app with `am force-stop` while a song played.
The next start showed the song chosen before it once,
and once the right song at its beginning.
The owner,
told that the app sometimes resumed the wrong song after a hard stop:
"that is fine",
and then:
"only stays if fixing it would introduce more net LoC."

So the cause is looked for.
A mend that leaves the app with no more lines of code than before is made;
one that needs more is not,
and then it stays as it is.
Counted are the lines of the app without comments and tests,
and the right song at its beginning after such a stop is treated the same way
(both **Written by Claude**).
What was tried on the owner's phone still holds and stays tested:
an update,
an ended process and swiping the app away keep the place (D179).

**Result on 2026-12-27** (**Written by Claude**):
the mend is made and leaves the app eight lines shorter.
The chosen song is stored sealed with the key of the level cache.
While that cache was locked,
a newly chosen song could not be sealed,
and the save then kept the older song and its place.
Now such a save drops the older song and writes its own place,
and the record in the music folder names the song.
`LockedCacheLoadTest` holds this and fails with the old code.
The wrong song was seen once in the running app and did not come back in a later trial of the same version,
so this is the way the code allows it,
not one that was watched while it happened.

### D193. The phone's own library lists no films, and one sentence serves every unplayable file (2026-12-27T05:15:00-05:00)

This is **written by Claude**,
after films were tried on an emulator:

- The library that Android keeps itself (MediaStore) files a WebM or Matroska file with a picture under videos,
  so the app lists none from there,
  and that stays.
  Reading them would need the permission to see videos,
  which the app does not ask for (D151),
  and would put every camera video among the songs.
  A chosen folder lists them.
- Both players are offered for `.webm` and `.mkv` in a file manager,
  and for `.mp4` they are not:
  a phone's camera writes those,
  and every tap on one would ask which app.
- On Android a file that cannot be played or measured is told with "No sound could be read from it.",
  in place of "Its file could not be opened."
  and "Its file could not be decoded."
  (D122 and D123).
  That is true of a damaged file,
  of an unknown format and of a film without sound alike.
  Telling a film without sound from the others in both apps was built and taken out again:
  it took more than a thousand lines for a sentence.

### D194. Settings has a slider for the volume of the app itself (2026-12-27T04:14:00-05:00)

The owner,
after a trial had played loudly from the phone at night:
"Add a slider in the settings in "Playback" section,
setting the volume of the app itself,
defaults to 100%,
and can be set to 0% easily."
It is there so that a trial can silence the player and leave the device's own volume alone
(the owner,
2026-12-28:
"I introduced the volume slider just for this?").

It is in both apps,
below "Auto-play on select".
This takes back D43 for Settings only:
the deck gets no volume control,
and the volume keys stay with the system.

This is **written by Claude**:

- At 100% the player sounds as it did before the slider existed,
  and at 0% it is silent and plays on.
- Between them a percentage is the third power of itself as a factor on the samples,
  so that half way sounds clearly quieter and the low end can be set finely.
- It is heard while the slider moves.
  The rule that a level changes by one decibel a second is for the levels of songs and does not hold it back.
- Whoever drags to the left end gets 0%,
  not 1% or 2%:
  the last piece of the way counts as the end.
  It is longer on Android,
  where the handle stays a little behind the finger,
  and there the right end counts the same way as 100%:
  only then does the player sound as it did without the slider.
  The arrow keys count percentages and not places on the bar;
  otherwise their small step would end in the same piece again and never leave an end.
- It is kept on the device where it was set,
  never in the music folder,
  so the phone does not make the computer quiet.
- It holds from the first sound after a start.

### D195. The player takes Symphonia from a fork of our own (2026-12-27T21:18:58-05:00)

The question was what happens to FLAC with 32 bits per sample where no FFmpeg is installed.
The answers offered were a corrected copy of our own,
not playing such files,
and waiting for Symphonia.
The owner:
"We're forking Symphonia.
To our Aquaticat gh account.
And we fold in the fixes we know to it."

What this means (**Written by Claude**):

- The fork is [`Aquaticat/Symphonia`](https://github.com/Aquaticat/Symphonia),
  public like the owner's other forks.
  Its `main` is the makers' newest `main` with our fixes on top,
  one commit for each fault,
  each with a test that fails without it.
- "The fixes we know" are the faults our own pages prove
  ([which files Symphonia refuses](../../../doc/planning/which-files-symphonia-refuses-and-ffmpeg-reads.md)
  and the pages it leads to),
  and what the makers' `main` has mended since their last release.
  What Symphonia does not have at all,
  such as HE-AAC,
  is no fault and stays as it is.
- Both apps and `package/audio-file-facts/core-rust` originally took Symphonia from the fork.
  D202 superseded these runtime dependencies on 2026-12-31.
  The benchmark still uses the fork as the previous-player control.
- A detour to FFmpeg (D190) or a workaround in the player goes when the fork reads the file right by itself.
  FFmpeg stays for what Symphonia does not have.
- It ends the wait D190 names for FLAC with 32 bits:
  such a file then plays right on Android and on a computer without FFmpeg too.
- Our fix goes from the fork when the makers have one of their own.
- Nothing is sent to the makers from the fork.
  The owner's own reports go on as before.

### D196. Levels are always re-measured when the decoder changes (2026-12-27T21:35:53-05:00)

Whenever Symphonia or opus changes,
even only to another revision of the same version number,
every cached peak level is measured anew rather than kept.
The owner:
"I suggest to always re-measure.
In the sense of after upgrades which change the logic."

This is **written by Claude**:

- `decoder_stack_id` hashes each decoder package's name,
  version,
  source line (including a git repository and its revision),
  and checksum,
  so the Symphonia fork's move to the makers' newer main changes it with no further change.
- The cache keeps levels only under the current identity and deletes the others on open,
  so the first open after an upgrade measures them again.

### D197. What 1.0 of the music player waits for (2026-12-28T04:06:56-05:00)

Asked through the question tool what must be finished before the player is called 1.0,
the owner chose every piece offered:

- "Search in CJK names":
  a search finds a word anywhere in a Chinese or Japanese name,
  where it finds only the start of such a name now.
- "Desktop screen reader":
  the control or row the keyboard lands on is spoken.
- "Chinese text on Windows":
  a trial on a Windows machine shows whether some Chinese characters appear as empty boxes there,
  and if they do,
  that is mended.
- "TalkBack on Android":
  one pass through the shipped pages with Android's screen reader,
  and mends for what it finds.

The question took two more things for granted,
and the owner did not object:
a plain release of everything the alphas brought,
and a README that matches the code.

This is **written by Claude**:

- The pieces come from a review of the player last checked on 2026-12-26.
  No record said before what 1.0 means.
- Korean belongs to the first piece as well,
  because the choice was named "CJK".
- `cam` still does not match inside `Scamper`:
  the new rule is for scripts written without spaces,
  not for words of letters.

### D198. A song whose level is not known starts at -3 dB (2026-12-28T04:06:56-05:00)

The owner chose "Start at -3 dB",
over -5 dB,
which Claude recommended,
and over staying at -1 dB.
From there the level still moves by at most one decibel a second to the song's own.

What was known when it was chosen,
counted from the levels kept beside the owner's music on that day,
4,424 measured songs:

- Starting at -1 dB,
  3,537 songs can go over the ceiling of -1 dBTP,
  2,559 of them over full scale.
- Starting at -3 dB,
  1,701 can go over the ceiling,
  851 of them over full scale.
- Starting at -5 dB,
  278 can go over the ceiling,
  54 of them over full scale.

These are the peaks of whole songs:
a song goes over only when its loud part is heard before its level is known.
So the README may not promise that the ceiling always holds;
it says that the first play of a song can go over it.

### D199. Every song keeps its own level, also between songs that belong together (2026-12-28T04:06:56-05:00)

The owner chose "Leave it as it is",
over a level that glides across the join,
which Claude recommended,
and over one level for a whole folder.

Neighbouring songs of a folder in the owner's library differ by 0.46 dB in the middle case,
by more than one decibel in 1,150 of 4,022 pairs,
and by 7.57 dB at most.
One level for each folder would have made half of the songs at least 1.28 dB quieter.

### D200. The work after 0.2.1-alpha.6 gets no release of its own (2026-12-28T04:56:20-05:00)

The owner:
"No release for this stretch - too insignificant even for an alpha."

The stretch is the work that began on 2026-12-28 after 0.2.1-alpha.6:
Search inside Chinese,
Japanese and Korean names,
the start at -3 dB,
what a screen reader hears on the desktop,
and Chinese characters on an English Windows.

This is **written by Claude**:

- It lands on `main` as it is finished,
  and no version is raised for it.
- The standing permission for alphas covers only critical bug fix/perf work since the same day (D185).
- Issues it mends stay open,
  because no release has the mend.
- D197 stands:
  1.0 still waits for the same pieces.
  When a release comes is the owner's word.

### D201. Unfolded Settings is read left half first (2026-12-28T07:13:33-05:00)

This is **written by Claude**,
and open to the owner's veto.

On the unfolded Settings page of the Android app TalkBack reads the whole left half first:
Back,
the heading and the list.
Then it reads the whole right half,
with the heading of that half first.

#### Why

D39 orders the player and D76 orders Search;
for Settings nothing was written down.
On 2026-12-28 TalkBack read the heading of the right half before the list on the left,
so a person heard the name of a page before the list in which that page is chosen
([record](../../../doc/audit/music-player-android-heard-with-talkback-item-by-item-2026-12-28.md)).
The left half first is what D39 does on the player:
no jump between the halves,
and the place where something is chosen before what was chosen.

#### Rejected

The right half first,
because on opening Settings the person comes for the list.

### D202. Port the player's FFmpeg readers and decoders to shared Rust (2026-12-31T05:54:40-05:00)

The owner asked about porting the portion of FFmpeg the music player needs to replace FFmpeg and Symphonia,
then decided “Lets do this.”
The owner chose “Remove ffprobe once supported formats have equivalent metadata”.
The initial choice “Replace libopus last (recommended)” was superseded by “do it as soon as possible.”

Both apps are to use one Rust library for the file formats and audio they play.
The [benefits and limits](../../../doc/planning/music-player-without-symphonia.md)
and [code quality comparison](../../../doc/audit/music-player-code-quality-compared-with-rust-ports-of-ffmpeg.md)
explain the scope.
The sound device,
user interface and true-peak meter stay.

- The fork remains available for paths the port does not yet cover.
  Replacing them must preserve the audible start and end,
  seeks,
  peak measurement and partial reads.
- Replace `libopus` first.
  The owner chose “Adapt a safe Rust implementation of the Opus standard into our library,
  with attribution and reference checks (recommended).”
  The [Opus comparison](../../../doc/planning/music-player-without-symphonia.md)
  found smaller errors for the reference decoder than for FFmpeg's native decoder on ten of twelve vectors.
  Keep the existing readers during the comparison so the old and new decoders get the same packets and trims.
- Remove the File details fallback only after supported formats have equivalent metadata in both apps.
  Losing information on otherwise unreadable formats is an accepted consequence of that choice.
- FFmpeg remains a reference for verification.
  A port must preserve the original files' licence and attribution.
  No release was requested.

#### Source choice, 2026-12-31T06:09:04-05:00

The owner delegated implementation choices for this session,
saying “Where ffmpeg looks sus,
go from the specs and look at prior-art.”
Codex chose the standalone `oxideav-opus` implementation for Opus after testing the alternatives.
The [decoder evidence](../../audio-decode/core-rust/README.md) records the comparison and its limits.

#### Reading existing implementations, 2026-12-31T09:03:10-05:00

The owner clarified “This is not a clean room port.
We are free to read what others are doing,
including but not limited to for example Symphonia.”

Read the pinned Symphonia fork directly alongside FFmpeg,
format specifications and other implementations.
Preserve licence terms and attribution for any source adaptation.
Check output against independent references when implementations disagree.
The target remains the shared,
in-process Rust library in D202 and D204.
An implementation used for reference need not remain in either product.

#### Replacing the installed programs, 2026-12-31T06:47:05-05:00

D202 supersedes the installed HE-AAC and File details paths in D190.
Codex chose `aac-decoder` after comparing Rust implementations with FFmpeg on the player fixtures.
The owner delegated that choice without selecting a crate.
Playback,
seeking and both meter paths now consume MP4 packets inside the player,
with the same decoder versions on desktop and Android.
[The AAC comparison](../../audio-decode/core-rust/README.md) includes the explicit HE and HE v2 controls.
The initial implementation used the reconstructed output rate and 250 ms of seek history.
It dropped sound before the requested frame.
Symphonia supplied those packets until the move to the shared reader.

The desktop reader previously asked an installed `ffprobe` only when the shared reader returned no facts.
Codex compared the rows of every playable fixture with the shared reader.
The first pass showed a mono label on stereo HE-AAC v2.
Adding a signed 64-bit WAV test showed a playable file the old reader could not describe.
The shared reader now recognises both cases.
The [dialog test](../desktop-app/src/audio_file_facts_tests.rs) compares every row and checks the playing layout.
The [WAVE tests](../../audio-file-facts/core-rust/src/wave_tests.rs) check the title,
duration,
bit depth and data rate.
This met the owner's condition for retiring `ffprobe` on the supported corpus.
An unsupported file can lose information that only the external program could supply.

#### Completing the shared playback path, 2026-12-31T11:51:21-05:00

The owner delegated the implementation choices in D202.
Codex implemented and tested this revision.
No owner review of this revision is recorded.

- Commit `1413e3df179` removed the last desktop fallback.
  Both apps now use the [same Rust decoder](../../audio-decode/core-rust/README.md).
  The [input audit](../../audio-decode/core-rust/fixture-audit.md) includes the scope and trim limits.
- The production AAC implementation adapts `rusty_aac`.
  The original `aac-decoder` remains a comparison in tests.
  AAC-LC restores the previous transform when seeking.
  The HE fixtures repeat the spectral band replication header every ten packets.
  Commit `9d5e6b0f059` restores eleven packets where available,
  one for overlap in addition to that interval.
  Replay can also reuse observed noise positions for the same stream.
  The interval is a measured property of the tested files.
- D196 still requires fresh peak measurements after the decoder logic changes.
  The shared [source identity](../truepeak-core/src/measuring_code.rs) covers local decoder edits.
  The [package identity](../truepeak-core/src/decoder_lock_hash.rs) covers versions,
  registry checksums and revisions.
  Commit `ef423eb3ad9` removed the retired names from that calculation.
- The [metadata notice](../../audio-file-facts/core-rust/NOTICE.md) identifies the adapted MPL files.
  Their complete source accompanies the rest of the repository at the release tag.

### D203. Match or beat existing decoding speed (2026-12-31T07:00:22-05:00)

The owner set the performance requirement for D202.
“Everything must match or > speed of what we have currently.
This is non-negotiable.
We only support CPUs with AVX2+ on x86 and Tensor G1+ / Apple M1+ on ARM.”
The owner added “And go nuts on optimizations.”

Use the existing player as the comparison for each change and take turns with a repeated control.
Compare the same work,
including the output samples,
seek position,
first sound,
peak measurement and reads from a partially available file.
A faster average across a mixed playlist cannot erase a slower supported case.
Keep the precision and timing tests when optimizing.
Distinguish measured hardware from the other supported targets.
An emulator's decoding checks establish behavior,
not phone speed.

#### Decoder and speed checks, 2026-12-31T07:40:34-05:00

The owner delegated implementation choices for this session in D202.
Codex implemented and checked the change.
No owner review of this revision is recorded.

The first `oxideav-opus` decoder took more time than the previous C decoder on both Ryzen and M1.
Commit `7f0b29f92ba` moved packet decoding to the Rust `opus1` implementation.
Keep `oxideav-opus` for header and packet validation.
The player calls a safe API.
The dependency uses internal unsafe Rust for CPU-specific operations and initialization.
The [source notices](../../audio-decode/core-rust/NOTICE.md) accompany both players.
Use C Opus and the retired FFmpeg process only for comparisons.

Commit `f6ba1dee1a5` connected both players to the shared FLAC,
Ogg Opus and Matroska Opus readers.
Preserve Opus pre-skip and padding in samples.
The WebM control kept an extra 24 samples of `seek.webm`,
while FFmpeg and the new reader both produced 57,600.
Commit `be492254d93` reduced FLAC decoding time on the middle Tensor G1 CPU cluster.
The [repeatable comparisons](../../audio-decode/core-rust.bench/README.md) keep startup and whole-file costs separate.
These in-memory comparisons cover the reader and decoder.
They do not settle overall playback latency or peak scan speed for every source.

#### Progressive MP4 playback and AAC synthesis, 2026-12-31T08:20:12-05:00

The owner delegated the implementation choices in D202 and required speed parity in D203.
Codex implemented and checked these changes.
No review of this revision by the owner is recorded.

- `e601cf57052` implemented the presentation clock and `4861d92c91f` indexed packets and preserved the original source.
  Follow the QuickTime File Format descriptions of the edit list and time-to-sample atoms.
  The [comparison](../../audio-decode/core-rust.bench/src/mp4_clock_tests.rs) also checks the previous fork's trims.
- `83faeed28c8` adapted the MIT `aac-decoder` source.
  The original HE-AAC whole-file comparison exceeded parity on Ryzen at 1.003.
  Avoiding a PCM copy alone left that result unchanged.
  At that revision the synthesis filter bank in `src/vendor/aac-decoder/src/sbr/qmf.rs`
  computed independent samples in parallel without changing the order of operations for a sample.
  The [current AAC source](../../audio-decode/aac) replaced it on 2026-12-31.
  Keeping a source copy adds maintenance work.
  The registry version remains a separate control for every output sample.
- `9b42485ecc4` connected both players.
  Use the new path for a complete progressive file with a supported audio description and a local media box.
  The original path remains available for partial files and unsupported layouts.
  Reproduce the same AAC-LC decoder history even on a seek past the end.
  An overshoot followed by a seek to 0.1 seconds in `tone.aac.m4a` exposed a difference between memory and file playback.
  The [regression check](../desktop-app/src/decode_from_bytes_tests.rs) forces both routes.
- `c5f3d1d8736` added explicit AAC and Opus grants after checking the notices that both apps generate.
  The generated files had omitted the imported AAC permission and part of the Opus copyright list.

See the [MP4 measurement record](../../audio-decode/core-rust.bench/README.md) for the comparisons and their limits.

### D204. Embed audio decoding directly in the host process (2026-12-31T08:23:34-05:00)

The owner confirmed “This has to be embeddable directly w/o a new process.
Just making sure we're on the same page.”

The [Rust library](../../audio-decode/core-rust/README.md) must accept the host's byte source
and return decoded frames through ordinary function calls.
Playback,
seeking,
peak analysis and File details must work without a child process,
a helper service or an external media executable.
Any remaining codec adapter or format fallback must also run in the host process.
External tools may supply test references.

Codex verified this with a separate Rust consumer and a process trace on Linux.
The [measurement record](../../audio-decode/core-rust.bench/README.md) covers the control and its limits.
No review of the record by the owner has been recorded.

### D205. The desktop's text follows the system's text size (2026-12-31T12:12:01-05:00)

The owner on 2026-12-31 at 10:33 and 10:34 (UTC-05:00),
as the review page they handed over that day quotes it:
"Yes to sp."
"Yes to box follow text and read GNOME Large Text switch too."
On how the player looks today,
with the default font settings:
"this looks just right to me.
Make this the base or something."
At 12:12 the owner chose "Count KDE's font size".

- Today's sizes are 100%,
  and at 100% no pixel changes.
- A size grows as Android's `sp` does:
  a large size grows less than a small one,
  by Google's table.
  A size times the system's factor is still that size (D161),
  so this adds no new size (D150).
- Boxes,
  rows and buttons grow with their text;
  gaps and padding stay.
- GNOME's `text-scaling-factor` counts.
  KDE has no such number:
  the size of its General font divided by its default of 10 points takes its place,
  so a font of 12 gives 120%.
  Both can answer on KDE,
  where GNOME's number was 1 on the owner's computer on 2026-12-31,
  so the two are multiplied.
- Windows and macOS stay at 100% for now.
  Windows has a number to read (`TextScaleFactor`);
  for macOS a maintainer of Slint found no public one.

### D206. The strip of letters follows the folder names (2026-12-31T11:17:00-05:00)

The owner,
as the review page of 2026-12-31 quotes it:
"This might overturn a decision I made a long time before,
but make A-Z rail scroll (minimally) as different letters' dirs are in view
such that when I'm viewing FGH the rail has at least FGH in view."

The rail moves by the shortest way that shows every letter whose folders are in view,
and stands still when they all show already.
This replaces "scrolls on its own" in D17,
in both apps.
The rail still has no scrollbar (D22),
and the circle stays on the letter of the open folder or the tapped one.

### D207. Names in every list take two lines at most (2026-12-31T11:33:00-05:00)

The owner's rule of 2026-12-18,
"Allow max 2 lines everywhere.
Prefer 2 lines when one line would lose info.",
holds for the lists of both apps too:
song titles,
the line under them,
subfolder headings,
folder names,
and the name and folder of a Search result.
A name that fits keeps one line,
and one that needs more than two ends in an ellipsis on the second.
This replaces "a longer name ends in an ellipsis" in D115 and "nothing truncated" in D31.

Three names stay at one line.
The owner,
as the review page of 2026-12-31 quotes it:
"Leave them at one line".
They are the folder in the Shuffle button (D1),
the folder name at the top of a page (D139)
and the name at the top of a song's menu.

### D208. "Open folder" has 16 on both sides (2026-12-31T08:56:00-05:00)

The owner saw that the icon and the words stand left of the middle on the desktop,
and settled 16 px and 16 dp on both sides,
in both apps,
as the review page of 2026-12-31 records it.
Google's guide recommends 16 dp for small buttons and calls 24 deprecated.
A2 stands:
this one measure of Material's Expressive update saves room.

### D209. Undo chooses the song again, paused (2026-12-31T12:12:01-05:00)

Asked what should happen when the playing song is moved to the trash,
where the music stops,
no song is chosen and Play starts the folder's first song,
the owner answered "Leave it as it is".
Asked what Undo should do,
the owner chose "File back and song chosen,
paused":
the song is chosen again at its place,
and the music waits for Play.
When another song has been started meanwhile,
Undo stops it;
the option said so.

Rejected:
going on with the next song,
and an Undo that plays on by itself or brings back only the file.

### D210. A PC can have a fold, and the player is to support it once the system can say where (2026-12-31T12:12:01-05:00)

The owner had pointed out that there are foldable PCs.
Shown that no desktop system reliably tells an app where the fold is,
the owner answered:
"Correct the notes,
and say we plan to build for foldable desktops as soon as the wm can tell us."

So D110's "desktop windows have no crease" means:
the player does not know of one.
Settings keeps its split of 0.3636 on the desktop until then.
The plan is to keep text out of the fold there as on Android (E2)
as soon as a window manager or system tells the window where its fold is.
On 2026-12-31 the review found Windows without a public call for it,
only a registry value that Chromium reads as a stopgap and that no PC was shown to write;
macOS and Wayland had nothing.

The owner then asked for
"a stub or something for each platform that's ready to swap for future wm adapters".
How it stands,
**written by Claude**:

- `system_fold_from_wayland.rs`,
  `system_fold_from_windows.rs` and `system_fold_from_macos.rs` each answer that no fold is known.
  An adapter replaces one of them and nothing else.
- The layouts follow a made-up fold in the tests:
  text and controls keep its clearance (E2),
  and a lying fold moves rows of the song list.
- The scroll bar of Settings stands at the end edge of its pane,
  and moves only for a fold that hides what is under it,
  by half its width.
  Rows,
  their text and their controls end before the bar.

### D211. The screens are to be written once, by a generator (2026-12-31T10:40:00-05:00)

The owner,
as the review page of 2026-12-31 quotes it:
"I've also decided to do the generator just after fixing this.",
where "this" is the text size (D205).
The generator reads the desktop's `.slint` files and writes Compose screens for Android.

What the owner set for it by 11:10 of the same day:

- "The generator shouldn't become overfitted to Music Player."
  It is a package of its own that knows no app.
- "Existing markup may be changed."
- "Default colors:
  Use md3's default colors instead.
  Eliminate Slint's defaults."
- Android's screens are Compose,
  not Slint itself.
  The owner on 2026-12-31 at 12:20 (UTC-05:00):
  "Slint itself can run on Android,
  we are just not going to do that.
  Compose instead.
  Why?
  Stable talkback support."
- Its license is the GPL with an exception for what it writes and for the code its output calls,
  while the player and its libraries stay as they are.
  Claude proposed this in the review,
  and the owner answered "Okay."

### D212. Android's backup holds only the settings (2026-12-31T12:15:28-05:00)

Shown that the phone's backup and a move to a new phone copy the settings and the saved session,
with the opened folder in plain text,
the owner chose "Only the settings".
Templates,
text sizes and the like come along to a new phone;
the opened folder,
the last song and its place do not.

Rejected:
the backup switched off.
It loses the settings with every new phone,
and [Android's page on backups](https://developer.android.com/identity/data/autobackup)
says that on devices of some makers `android:allowBackup="false"` does not stop a transfer from one device to another.

### D213. The end goal is complete unification, and the words of the generator's license exception (2026-12-31T12:32:31-05:00)

Asked whether what holds the screens together on Android stays handwritten,
the owner answered:
"Generate the whole window too.
The end goal is complete unification."
So nothing about the player is to be written twice in the end:
the screens and the window come from the desktop's `.slint` files through the generator (D211),
and the logic under them from shared Rust crates.
The way there is
[the generator's plan](../../../doc/planning/compose-screens-from-slint-files.md),
which the owner chose with this change.

The owner also chose these words for the exception to the GPL,
modeled on Bison's:

> As an additional permission under section 7 of the GNU General Public License version 3,
> you may convey a work that contains output of compose-from-slint,
> including the support files it copies into that output,
> changed or unchanged,
> under terms of your choice,
> so long as that work is not itself a program that generates screens from those support files.

#### One superset that degrades gracefully (2026-12-31T12:33:38-05:00)

The owner,
on what unification means:
"This doesn't mean go with desktop or android assumptions or build a subset;
we build a superset and gracefully degrade."

This is **written by Claude**,
as the reading of it:

- A shared screen,
  and a shared piece of logic,
  holds everything that either app can do today.
  Nothing goes because the other app lacks it.
- It asks what the device offers,
  never which system it runs on:
  a fold and where it is,
  a finger,
  a pointer that hovers,
  a keyboard,
  a keyboard on screen,
  bars of the system that cover an edge,
  a back gesture that follows the finger,
  a trash that asks by itself.
- What a device does not offer is left out quietly,
  and the rest of the screen stays whole.
  A device that offers it later gets it without a change to the screen,
  so a PC that says where its fold is (D210) is served by the rule the phone has.
- Where the two apps differ without such a reason,
  that is a question of its own for each case,
  and neither app's way wins by default.
- What stands on a screen because of what an app is made of is asked for in the same way.
  The mark "Made with Slint" on the page Licenses is the case at hand:
  Slint's royalty-free license asks for it where Slint is distributed in an application,
  which the desktop app does and the Android app does not.
  So the page gets a property for it,
  the desktop says yes and Android no,
  and Android's page goes on without the mark as it does today.
- One part that cannot be written for an app keeps only itself from being written.
  The generator names the component it concerns,
  and `--app-drawn` leaves that one to the app while everything around it is written.
  It works that way since 2027-01-01T07:40:36-05:00 (`e4f3904ed57`);
  the owner's question whether it makes sense that a logo on one page holds up the whole window
  (2027-01-01T06:59) showed that it had not.

#### What is shared, and what a shared crate looks like (2026-12-31T16:31:00-05:00)

**Written by Claude**,
as what the work on the review settled:

- `package/music-player/theme-roles` holds the colors of both themes,
  `package/music-player/row-templates` the second line of a song with the editor's sentences and help,
  and `package/music-player/folder-rail` the strip of letters beside the folders.
- Such a crate knows neither Slint nor Android.
  Android reaches it through `package/music-player/android-app/rust` with one call for many rows,
  never one call for each song.
- Before an app moves onto a crate,
  the same cases go through its old code and the crate,
  and each difference is settled on its own,
  the richer answer first.

### D214. Flexbox and layouts place things on every screen (2026-12-31T13:22:55-05:00)

The owner asked "Are we not using flexbox correctly?".
On that day the desktop's screen files held 759 typed positions and 212 typed heights,
beside 61 layouts and no flexbox,
so a larger text did not make its row taller.
Shown that,
the owner decided:
"Yes so use flexbox preperly.
And slint flexbox has gotten much better."

- `FlexboxLayout` places what stands side by side and may have to wrap;
  `HorizontalLayout` and `VerticalLayout` place what never wraps.
  Texts,
  icons and buttons get no typed position and no typed height.
- A touch target is a least height of 48,
  not a height.
- The long lists are no exception.
  An earlier wording here said that Rust has to know a row's height before it is drawn;
  the owner asked "what?",
  and it was wrong.
  Slint's `ListView` measures each row as it draws it and estimates the rest from the average (1.19.1).
  The song list gets its heights from Rust because it was built as a list of its own.
  Tried on 2027-01-01,
  and the song list stays a list of its own
  (see "The song list stays a list of its own" in this decision).
- The Android screens are written from the same files (D211),
  so the generator has to know `FlexboxLayout` too.

Slint has the element since 1.18.0.
A wrapping flexbox in a scroll area,
which looped on 1.17,
draws on 1.19.1.

#### How the boxes and flexboxes come out on Android (2026-12-31T16:31:00-05:00)

**Written by Claude**,
from cases measured in both:

- A flexbox of Slint becomes the `FlexBox` of Compose,
  with Slint's defaults written out.
- A row or a column becomes a layout of the generator's own support code.
  The `Row` and `Column` of Compose share out free space in another way
  and close the gap of a hidden cell,
  so a screen would come out different from the desktop's.
- The rows of a generated list and of a generated `for` carry no key,
  as Slint's `for` knows none:
  a row's state belongs to its place in the model.
  Since 2026-12-31T21:45:17-05:00 (`d772aeb1f7f`);
  before,
  each row carried the key of its item,
  and Compose ends the app when two rows of a list have the same one,
  which two songs of the same name and length do.
  What it costs:
  the rows in view,
  about ten,
  lay out their text again when a song enters or leaves above them.

#### The song list stays a list of its own (2027-01-01T02:50:00-05:00)

**Written by Claude**,
from [a trial with our copy of Slint](../../../doc/audit/music-player-desktop-song-list-as-slints-listview-2027-01-01.md).
The owner has not seen this yet.

`ListView` measures the rows it draws and guesses the others from their average,
as this decision says.
What it did not say is what that guess costs when rows have one,
two or three lines:

- A jump to the exact place of row 90,000 of 100,000 showed row 93,913 on top.
- The handle of the scrollbar changed its length by up to 44 percent in one step of scrolling.
- A kept place came back at another song.
- A row cannot learn where it stands,
  so it cannot move clear of a lying fold.

So the list whose places Rust computes stays (`src/ui_lists/`).
What stands inside a row is still placed by layouts.
Lists whose rows all have one height,
or whose place nobody keeps,
go on using `ListView`.

#### On Android the song row is shared, and the list is Android's own (2027-01-01T04:44:00-05:00)

**Written by Claude**,
from [a trial of the desktop's whole list written for Android](../../../doc/audit/music-player-desktop-song-list-written-for-android-2027-01-01.md).
The owner has not seen this yet.

- With 100,000 songs the generated list ends the app:
  Compose can't measure something 7,260,000 high.
  Android's own list draws them.
- The desktop keeps a few rows and fills them with other songs while scrolling.
  TalkBack stays with the row,
  so after scrolling it stands on another song.
- One step of scrolling took half again as long
  and three and a half times the memory.

So the row,
with everything that stands in it,
comes from the desktop's file,
and `LazyColumn` holds it.
The generator writes the window around it and leaves this place to the app.

How the app fills that place,
since 2027-01-01T06:57:58-05:00 (`24daedceeb3`):
the generator is told the component's name with `--app-drawn`
and writes everything about it that the rest of the window needs,
its properties,
its callbacks,
its size and whether it is shown,
but not what stands in it.
For that it writes an interface,
`TrackListPaneApp` for the song list,
and every generated screen that holds the component asks for it when it is made.
An app that forgot to draw its part therefore does not compile;
the other ways,
a drawing function that may be left out or a table of them,
would leave an empty place on the screen that nobody is told about.

#### The Permissions page is one page for both apps (2027-01-01T06:55:53-05:00)

**Written by Claude**.
The owner has not seen this yet.

`ui/permissions_page.slint` holds both rows,
**Music on this device** and **Notifications**,
and each app says which it has:
Android both,
Windows and macOS the second,
Linux none.
A row that is not shown takes no room.

Where the two hand-written pages differed,
the shared one looks like Android's:
the library group's blue circle with the outlined bell,
the circle at the middle of the row,
and the status in regular weight.
The words stand 12 px beside the circle and their lines on each other,
as in every row of Settings in both apps;
the desktop's page alone had 16 and 4.
The Android app shows it since 2027-01-01T07:51:31-05:00 (`e05c5006ac1`),
the first of its screens that is written from the desktop's file;
the hand-written page is gone.
So on Windows and macOS that row changes a little.
Android changes in two places nobody is likely to notice:
the title stands 2 dp further right,
and at 200 percent text one explanation takes a line less,
because the optical size of the letters now follows the size that is really drawn.

### D215. Both apps have the page Text size, and its sizes are in sp (2026-12-31T13:58:20-05:00)

Asked whether Android should get the page where the desktop sets the sizes of four kinds of text,
on top of the system's own size,
the owner answered:
"1,
and change the units to sp."
The first option was "Both apps get it".

- The four sizes are sp in both apps:
  a size a person sets still grows and shrinks with the system's text size.
  The page names the unit so;
  `px` goes from its words.
- This replaces the line of D145 that Android has no such setting.
  That line was the implementer's reading and not an answer of the owner.
- The page is not written a second time in Kotlin:
  Android gets it with the Settings screens that are generated from the desktop's files (D211).
  This half is **written by Claude**.
- The Android app has it since 2027-01-01T08:53:29-05:00 (`2f300a6e609`),
  under Appearance in Settings.
  Its four sizes start where the app's texts stood before,
  22 for titles and group headings and 16 for folders and songs,
  so nothing changes for somebody who never opens the page;
  the desktop starts at 20 and 14.
  While a number is being typed,
  the system's Back puts the old one back.
  This is **written by Claude**.

Rejected:
the page on the desktop only,
and in neither app.

### D216. A folder whose name begins with an accented Latin letter stands under the plain letter (2026-12-31T13:58:20-05:00)

The desktop gave `Ö` and `É` letters of their own in the strip beside the folder names,
Android put them under `O` and `E`.
The owner chose "Under the plain letter" for both.
Letters of other scripts are not touched by this.

Rejected:
a letter of its own,
which is right for languages such as Swedish and makes the strip longer.

### D217. How the other differences between the two apps are settled (2026-12-31T13:58:20-05:00)

Three records list what the two apps do differently without a reason in the device
([lists](../../../doc/audit/music-player-what-the-lists-of-the-two-apps-do-differently-2026-12-31.md),
[controls and frame](../../../doc/audit/music-player-what-the-controls-and-the-frame-of-the-two-apps-do-differently-2026-12-31.md),
[Settings](../../../doc/audit/music-player-what-the-settings-of-the-two-apps-do-differently-2026-12-31.md)).
Where one app can do more,
both get it (D213).
What follows is **written by Claude**,
open to a veto;
each is built when its screen moves,
and not twice.

- What a screen reader is told is the richer of the two:
  headings
  (a title in the shared files is a `HeadingText`,
  which the generator writes as a heading for TalkBack;
  Slint has no role for it,
  so the desktop's screen readers hear a text),
  lists with their count,
  a message when Search finds nothing,
  a mistake in a template.
- Every keyboard way of one app works in the other:
  arrow keys in the results of Search (D106 asks for it),
  the strip of letters,
  double Shift,
  `Ctrl+O` in a wide window.
- The song menu opens at the pointer for a mouse,
  and at the row for a finger or the keyboard.
- Left and Right on the seek bar move by five seconds,
  Page Up and Page Down by a tenth of the song.
  On the volume they move by five percent,
  Page Up and Page Down by ten.
- A message stays as long as its text takes to read (the desktop's rule),
  and longer when the system asks for longer (Android's).
- The memory for track levels has a page of its own in both apps,
  as the owner chose for Text size (D146).
- `Reset to default` in the template editor stands in the header,
  in room that is always kept free.
- A song that takes long to open shows the small circle in its row.
- File details of a file that cannot be read keep their rows and say "Unknown" (D188).
- The label "Open folder" becomes "Open" and then the picture alone where the room ends,
  so both words of D139 stay in use.

### D218. Both apps draw with Roboto Flex, and bold in a title is its grade, set in Slint itself (2026-12-31T14:43:26-05:00)

A name may take two lines (D207),
and bold letters are wider,
so a word could jump to the next line when a song starts.
The plan reserved the height of the bold name;
the owner saw that this does not keep the line break:
"Otherwise,
I don't see how you can allow 2 rows but no wrapping changes."

The owner's words in this order:

- "Bold text in song titles:
  Use Inter's font settings to avoid growing."
- "letter-spacing might not be the best way?"
- "If Inter proves to be lacking,
  switch everything to Roboto Flex,
  which is already used in our system monitor."
- On a font file made for this,
  in which weight stands for grade:
  "I have to say that's the wrong way to go about it.
  What are people saying?"
- "No need to artificially match Inter."
- On adding the setting to Slint in a copy of our own:
  "1,
  but start from Slint main."
- On offering it to Slint as a pull request after it runs here:
  yes.
  With the text in front of them on 2027-01-01T05:53:38-05:00:
  "Open a gh issue in our repo instead,
  reminding us to do it later.
  And delay filing upstream until at least after the next alpha."
  ([issue 7390](https://github.com/Aquaticats/Monochromatic/issues/7390))

Measured on 2026-12-31 with the font files we ship:
no setting of Inter 4.001 gives bold the width of regular (at optical size 24 a title still comes out between 1.2% narrower and 2.2% wider).
In Roboto Flex 3.200 the axis `GRAD` changes no glyph's width,
up to its highest value of 150,
where it reads as bold.

- Text that turns bold and back (the playing song,
  the chosen folder,
  a chosen row in Settings) keeps weight 400 and sets `GRAD` 150.
  Text that is always bold keeps a real weight.
  This half is **written by Claude**.
- Roboto Flex stays as it was drawn:
  no letter heights changed to look like Inter.
- Android sets the axis with what Compose has for it,
  and brings the font along;
  until now it drew with the phone's own font,
  which nobody had decided.
- The desktop gets a property `font-variations` in our copy of Slint,
  which starts from Slint's main branch.
  Slint's maintainer wants such settings
  ([slint-ui/slint#11960](https://github.com/slint-ui/slint/pull/11960)).
  When Slint has its own,
  our copy goes.
- D143's "Inter" for the template editor becomes Roboto Flex;
  that it has no monospace face stays.

How it came out,
**written by Claude**:

- On the desktop `app_window.slint` names the font once,
  and every text sets its optical size to the size it is drawn in,
  through `Theme.variations(size, grade)`.
  What measures text in Rust uses the same font,
  size and optical size.
- A matched part of a name in Search counts as text that turns bold and back.
- A name in letters Roboto Flex does not have (Chinese,
  Japanese) has no grade and stays plain.
- Neither app adds space between letters.
  Android took Material's spacing until 2026-12-31,
  by which a line came out 66 wide that is 64 wide on the desktop;
  it also places letters at fractions of a pixel now,
  as the desktop does.
  The heading of the deck keeps the spacing that its own fitting chooses (D126).

Rejected:
letter spacing,
a changed font file,
waiting for Slint.

#### Our own accesskit_winit too (2026-12-31T16:51:00-05:00)

Slint's main branch draws its windows with winit 0.31 since 2026-12-10,
which is a beta,
and AccessKit has no version for it.
So Slint switched AccessKit off there (`enable_accesskit: { false }` in `internal/backends/winit/build.rs`),
and a player built on it would be silent to a screen reader.
Told that this was found,
the owner decided:
"We're forking accesskit_winit too."

- The fork is `Aquaticat/accesskit`.
  Its crate `accesskit_winit` learns winit 0.31,
  and our copy of Slint switches AccessKit on again with it.
- The port goes forward
  ("Fix forward.
  If you don't note that agents might just re-introduce EventLoopProxy<T> or the like."):
  winit 0.31 has no generic user event,
  so neither fork nor the player brings `EventLoopProxy<T>` back,
  imitates it,
  or keeps code for winit 0.30 alive beside the new one.
  A request goes into a queue of our own and the loop is woken.
- When AccessKit brings a version for winit 0.31 and Slint uses it,
  our copy of it goes.
- Both forks carry it since 2026-12-31T17:50:00-05:00.
  In a hidden KWin a program built on it was read through the accessibility bus:
  its label,
  its button and its slider stand there,
  a press through the bus changes the label and is reported,
  and the focus follows.
  For Windows and the Mac it compiles;
  no screen reader was tried there
  ([what was wrong and what changed](../../../doc/troubleshooting/slint-main-has-no-screen-reader-with-winit-0-31.md)).

Rejected with it:
the setting `font-variations` on the released Slint 1.19.1,
and a player that is silent to a screen reader until Slint repairs it.

### D219. What the review of 2026-12-31 settled in small things (2026-12-31T14:47:50-05:00)

The owner handed over the review page with "Do this.
You pick your order,
raise anything you think is sus with me as you go."
The page names what was wrong.
How each point is solved is **written by Claude** and open to a veto.
All of it is built and tested.

Lists:

- **The playing song** carries the same mark in both apps,
  in the song list and in Search:
  a 4 px bar in the main color on the left edge of its row,
  the soft fill (D36) and a bold title.
  In Search the bar stays inside the row's round corners.
- **A song that cannot be played** says "Can't be played" in its second line on Android,
  as on the desktop (D122),
  and TalkBack reads it with the row.
  It goes when the song opens,
  when a new measurement succeeds or when another list comes.
- **A click on a folder name that is in view** does not move the folder list,
  and the keyboard goes on from the clicked folder.
- **A subfolder heading** has 16 px above its name and 4 px below its second line.

Search:

- **A word begins** after every character that is no letter,
  no digit and no mark:
  `roll` finds `Rock&Roll`.
  An apostrophe belongs to the word before it only when a letter,
  a digit or a mark stands right before it.
  So `till` finds `'Till I Collapse`,
  and `t` does not find `Don't`.
  Chinese,
  Japanese and Korean names stay as D197 has them.
- **The search icon** has the color of the gear beside it.

Playback:

- **The line under the title** counts the song in its own folder (D6),
  also while another folder is on screen.
- **The seek bar** follows Material 3's slider at its end:
  the unfilled part and its dot are drawn only while there is more than half the bar's height left.
- **Skipping quickly** measures at most three songs at once.
  After three quick skips the playing song waits for one of them to finish.
- **A call to an Android engine that was released** answers as if no song were playing.

Messages and screen readers:

- **A folder the system refuses to watch** gives a lasting system notification (D148):
  "New songs may not appear right away".
  It goes when watching works again or another folder is opened.
  Until then the player looks through the folder again when its window comes to the front,
  at most once a minute.
- Each text is said once.
  A text inside a row,
  a button or a group has no name of its own when that row,
  button or group already says it.
- **Tips and selected text** use the player's own colors.

What stands behind both apps:

- The theme's colors and the way a row's second line is filled are each one Rust crate
  (`theme-roles`,
  `row-templates`).

- A new window is never larger than the free area of its screen.
  480 by 600 stays the size it asks for;
  at a scale of 150% on a screen of 1280 by 800 that would be 900 pixels tall,
  with the playback controls below the edge (issue 7354).

### D220. Freya is tried beside Slint for the desktop window (2026-12-31T15:10:00-05:00)

The owner asked "What'd you think of [https://github.com/freya-rs/freya](https://github.com/freya-rs/freya) ?",
and on the first answer:
"No,
what?
1.
We've already decided to use compose for Android.
2.
Author is planning rtl.
3.
You have to give it the row heights?
Are you sure?
I read through it and it seems to support some sort of flexbox.
4.
One person:
So am I.
5.
The generator:
It's not like we ever feared of writing things again."

So Android,
a missing feature the author plans,
the number of authors and the work of writing the window again do not count against it.

Then,
between trying it with the generator waiting,
staying with Slint,
and switching now:
"Try it beside Slint and start the generator based on Slint anyway."

- "IME support needs to be measured as well.
  With newest fcitx with newest launch method.
  If our nested wayland session can't do it,
  make it."
  And:
  "You might also want fcitx pinyin."
- The trial is thrown away.
  It is judged by what a person has in the end:
  start,
  memory,
  scrolling,
  screen reader,
  names in every script,
  a computer without a graphics card,
  Windows and the Mac.
- The review of 2026-12-31 and the generator (D211) go on with Slint.

Measured on 2026-12-31 with 0.6.0-alpha.6 from its main branch:
rows size themselves by their content,
also with a wrapped name.
The list that builds only the rows in view needs a height per row for its scroll range,
which a row can report itself.
With heights of their own it adds them up from the first row,
so a small scroll at the end of a million rows took 6.4 ms against 0.07 ms with one height for all.
A title in Roboto Flex's grade 150 broke at the same words as the regular one.

The trial is over.
Asked on 2027-01-01T05:53:38-05:00 whether the window stays with Slint,
with what was measured,
the owner chose "Stay,
delete the trial".
Its branches are deleted,
the records stay:
[typing Chinese](../../../doc/audit/music-player-typing-chinese-with-fcitx-in-the-freya-window-2026-12-31.md),
[screen reader and names](../../../doc/audit/music-player-freya-window-beside-slint-window-screen-reader-and-names-2026-12-31.md),
[start, memory and scrolling](../../../doc/audit/music-player-freya-beside-slint-start-memory-scrolling-2026-12-31.md),
[Windows and the Mac](../../../doc/audit/the-freya-window-beside-the-slint-window-on-windows-and-the-mac.md).

### D221. One alpha release comes when everything of this stretch is finished, the generated screens too (2026-12-31T19:03:18-05:00)

The owner at 18:59:
"Yes 1 alpha release,
when you finish everything."
Asked what "everything" is,
with "Both players,
without the generated screens" recommended,
the owner chose
"With the generated screens too".

This ends D200 for the work that began on 2026-12-28.

So these have to be finished,
which is **written by Claude** from the question's text:

- the mends of the review of 2026-12-31
  and the song list that no longer measures every name,
- the play queue that both apps share,
- Roboto Flex and the bold titles by grade on the desktop (D218),
- Android rows compiled at install,
- the place that names a fold on each desktop system (D210),
- the desktop player on Wayland alone
  ([no X11](../../../doc/decision/no-x11.md)),
- Android's screens written from the desktop's `.slint` files,
  the whole window included
  ([the plan](../../../doc/planning/compose-screens-from-slint-files.md)).

Nothing of the Freya trial (D220) is in it.
It is one release,
and it goes on the owner's phone and computer as every alpha does (D187).
1.0 still waits for the owner's word (D197).

The Mac file is built on a Mac of Namespace (D186).
Its machines stop when the plan is used up
([when, and what switches over by itself](../../../doc/decision/ci-provider.md),
"The machines stop when the plan is used up").
Claude asked what to do then,
and wrongly wrote in the question that the allowance was used up already.
The owner answered:
"You'll have gh controlling our mac m1 via this machine's mvm soon TM.
Coordinate well.
If by the time namespace is exhausted and "soon" is still "soon",
use gh's mac in the meantime."
So the Mac of Namespace builds it as long as the plan lasts,
and a Mac of GitHub's stands in after that,
until the owner's own M1 can be reached through `mvm`.

### D222. Both apps play from one shared queue (2026-12-31T21:19:59-05:00)

**Written by Claude**;
the owner has not judged it.
It follows the owner's goal for the two apps (D211):
"The end goal is complete unification."

What plays next is worked out in one place,
the crate [`play-queue`](../play-queue/README.md):
the play modes,
which folder a mode covers,
what was played before,
and the song drawn ahead for the next start.
The desktop uses it directly,
Android through generated bindings.
Kotlin's own queue is gone.

What a listener can notice:

- In "Shuffle" of a folder,
  opening another folder drops the song that was drawn ahead.
  Next then plays from the folder that is shown,
  on Android as well,
  where it played one more song of the folder before.
- Both apps draw with the same generator,
  so the same start gives the same order.
  Nobody is promised a certain order,
  and the session file does not keep one.

How the two sides talk,
so that a library of a million songs stays fast:

- Kotlin names a page by its folder and not by its number,
  so a rescan that moves the folder keeps the page.
  Android can hand over names with half a character in them,
  which Rust text cannot hold;
  such a half becomes the replacement character before it crosses.
- The order of all songs crosses packed,
  four bytes a song,
  and only when it changed.

The session file keeps names:
the mode,
the page and the song.
#### The saved session is one crate too (2026-12-31T23:27:00-05:00)

**Written by Claude**,
after the owner's "Generate the whole window too.
The end goal is complete unification."
and the step named here before it.

- `package/music-player/play-session` holds the names under which a value is kept,
  what stands in for a missing or broken one,
  and where a start goes on.
  Each app still opens,
  encrypts and writes its own files.
- A value that cannot be read falls back alone;
  the rest of the session stays.
- On Android every setting stands in two files:
  `settings`,
  which the backup takes (D212),
  and the session file,
  where 0.2.1-alpha.6 looks.
  The session file is written first.
  It wins where the two differ,
  but only once it is marked complete.
  So a change made after going back to 0.2.1-alpha.6 comes along at the next update,
  and a backup on a new phone keeps its settings.
- Where the apps differed and no decision says which is right,
  both stay as they were:
  a chosen memory limit above what the device has becomes Automatic on the desktop
  and the device's most on Android.

### D223. When a gain in speed is worth its code (2027-01-01T07:31:28-05:00)

Asked whether a start that is 20 to 57 ms faster is worth about 220 lines,
the owner took it,
against Claude's advice,
and then gave the rule:

"Still take small perf wins when the extra code needed would make sense
and not fight against other stuff
and not greatly bloat the app
(+1k effective code not counting test/comment/blank LoC).
Take big perf wins always."

An hour before,
about a scroll step that had become a little slower,
the owner had said:
"still investigate,
but because the difference is little,
do not greatly bloat the code just to fix it."
The rule says how much "greatly" is.

What came in with it:
the desktop writes down which installed fonts draw the visible names in other scripts
and asks those first at the next start
(`src/fallback_families_for_missing_characters.rs`).
From the first picture on the system's own order applies again
(**written by Claude**),
because a remembered font may also hold a sign,
such as a star,
that another font draws today,
and a name must not look different from one start to the next.

And the song list,
since 2027-01-01T08:33:22-05:00 (`3e9aa8c368a`):
the number of its first row is set when it changes
and no longer computed from the scroll position,
so a frame that stays within one row calculates no row.
A slow drag takes 0.72 times as long per frame,
for about twenty lines
([why Slint needs it](../../../doc/troubleshooting/slint-binding-with-the-same-value-still-recalculates-its-readers.md)).

### D224. A folder that refused a write is asked again by itself (2027-01-01T11:27:00-05:00)

**Written by Claude**,
approved by nobody.
On the desktop,
five minutes after a write into the music folder failed,
the player tries the kept levels and the last place again,
and every five minutes after that.
When the folder takes them,
the warning goes and both are in the folder,
without the listener doing anything.
Before,
the warning could stay although the folder had long been writable again,
until the listener moved within a song or chose another one.
The five minutes are the wait that the measuring of levels already uses after a failed write.
A folder that stays read-only gets no second notification:
one comes per folder and reason.
It was found because a test of the warning waited forever in one run of the push checks.

### D225. A paused player lets its sound output rest (2027-01-01T12:57:23-05:00)

**Written by Claude**,
approved by nobody.
While a player is only open or paused,
or its last song has ended,
its sound output rests in both apps,
so the phone,
the tablet or the computer can sleep.
Before,
the output ran from the opening of the app on,
also in 0.2.1-alpha.6:
on the test tablet Android held its lock `AudioMix` for more than ten minutes after a pause,
and the player used about 9 percent of one core meanwhile.
With the output at rest the lock is gone three seconds after the pause,
stays away for the thirteen minutes measured,
and the player uses about half a percent.

- On Android a pause freezes what the device still holds,
  so Play goes on with the next sample.
  The end of a song asks for a stop instead,
  which comes after the last sound has been heard.
- On the desktop the output rests after half a second of silence,
  so everything handed over before has been heard.
  The player keeps its place,
  its name and its volume in the system's mixer.
- Play after a rest sounds about 18 ms later on Linux,
  which is one turn of PipeWire;
  asking PipeWire for a turn at once repeated a part of the sound.
- A sound device that cannot pause (some with ALSA) keeps running as before.
- A device that leaves while the output rests is noticed on Play at the latest.

### D226. Where the two apps still looked different, the shared screens follow what was already decided (2027-01-01T19:22:15-05:00)

Every screen of the Android app was drawn again from the desktop's files,
and each was compared with its old drawing.
What follows is **written by Claude**,
open to a veto.
None of it is a new choice:
each point follows an answer the owner gave before.

- The folder title at the top of the window is cut in the middle when it is too long,
  in both apps.
  The owner chose that cut for the names in the player's heading
  ("cut in the middle of each name that still overflows")
  and for the folder on the Shuffle button (D1).
  The end of a folder's name often tells two of them apart.
- The button beside it reads "Open folder",
  then "Open",
  then shows its picture alone,
  as the room gets less (D217).
- The song menu is pure white or pure black with an outline and no shadow,
  which D119 allows.
  It may be up to 360 wide,
  the song's name stays in view while the rows scroll,
  and the letter for "Move to trash" is T.
- The round button was kept 56 wide at every text size;
  the owner then chose that it grows with the text (D227).
- The second button of the first start takes its colors from the theme both apps share.
- The template page keeps its room under the field free,
  so nothing below jumps when a help line or a mistake appears.
- Tab goes through the top of the window in the order D106 gave the desktop.
- Android keeps its own line heights,
  and shows the keys beside a menu's rows only while a keyboard is in use.
- The player panel has the desktop's measures on Android too:
  circles of 40 for the three transport buttons where Android drew 48
  (the place that takes the finger stays 48),
  an empty clock instead of `0:00` while no length is known,
  a heading that takes a second line only when a name needs it,
  and the line for a missing sound output as the desktop draws it.
  The owner's goal is that the two apps become one (D211).

### D227. Four looks and one release the owner chose (2027-01-01T21:21:46-05:00)

The page [five questions about the player's looks](questions/what-the-two-apps-still-draw-differently.html) asked,
with pictures of both forms.
The owner answered "1A 2A 3A 4A 5A",
which is the recommended form of each,
in both apps:

- The lines between alphabets in the letter strip are short and darker,
  so the change of alphabet is seen and the letters stay one column.
- The round button grows with the text:
  56 at normal text and 92 at 200 percent.
  This takes back the point of D226 that kept it at 56.
- The card of File details is white or black with a thin outline,
  like the song menu it opens from.
- A tap on the words of a message stays on the message,
  so no song starts that the message hides.
- The program `monochromatic-nested-wayland-session` gets a release.
  The question called it a first one,
  which was wrong:
  the owner pointed out that there are releases already,
  and the newest was 0.7.1 of 2026-12-17.
  What is published is the next version,
  with typing through an input method,
  the place of its list of suggestions
  and the keyboard for menus that open over a window.
  The checks at GitHub that type Chinese into the player need it.

### D228. The Android app may take up to a second to open (2027-01-01T22:28:52-05:00)

The generated window opens later than the one drawn by hand:
about 540 ms against about 390 ms until the first frame,
on a Samsung Galaxy Tab S4 (Snapdragon 835),
both compiled ahead in full.
Told that an agent was starting on this,
the owner said:
"Window starting speed:
Within 1s all fine."

- Nobody works on the time to open while it stays under a second on a device of that kind.
- The second also holds for the first start after an install,
  before Android has compiled the app;
  that is **written by Claude**.
  That one took 976 to 1,074 ms on the same day,
  without a profile recorded for the new window.
- Scrolling has no such allowance:
  a frame that comes late is seen.

### D229. The template field grows its padding with the label (2027-01-02T03:23:52-05:00)

This is **written by Claude**;
the owner has not been asked.

- The word "Template" stands on the outline of its field,
  so its lower half reaches into the field.
  The text keeps half a label line of room from the outline,
  and never less than 8.
  At normal text that is the 8 it had.
  At 200 percent the label touched the text before.
- The folder list of the generated window keeps what the one drawn by hand had:
  one dp of room beside the letter strip in the light theme,
  the strip at the right edge in right-to-left reading,
  and its place after the screen is turned.

### D230. The alpha goes out with Settings opening slower than before (2027-01-02T08:35:15-05:00)

The new Android window scrolls as fast as the old app.
Some other actions take longer on the test tablet,
a Galaxy Tab S4 with a Snapdragon 835.
The owner was shown the slowest moment of each,
new window against old app,
measured in turns:

- choosing a folder:
  62 to 97 ms against 42 to 90,
- leaving Settings:
  110 to 148 ms against 92 to 136,
- the song menu:
  84 to 104 ms against 23 to 53,
- turning the tablet upright:
  224 to 250 ms against 83 to 101,
- opening Settings:
  262 to 270 ms against 65 to 84.

Asked whether that is enough for the alpha,
with one more round of work and waiting until all of it is level as the other answers,
the owner chose "Publish today (Recommended)".

- The alpha waits for no more speed.
- What was said with the answer holds:
  the work on it goes on for the release after this one.

### D231. Turning or folding the device keeps the Android window (2027-01-02T06:23:46-05:00)

This is **written by Claude**;
the owner has not been asked.

- Android ends an activity and builds it again when the screen is turned,
  folded or shared with another app.
  The manifest says that the player takes these changes itself,
  so the window that is there is laid out for its new size.
  Google recommends this for apps drawn with Compose alone
  ([the page on configuration changes](https://developer.android.com/guide/topics/resources/runtime-changes)).
- After a change of the system's text size,
  language or dark theme Android still builds the window again,
  because those have resources of their own.
- `TurningKeepsTheWindowTest` holds both.

### D232. What does not show costs nothing in the generated window (2027-01-02T05:26:19-05:00)

This is **written by Claude**;
the owner has not been asked.

- A part made of plain rectangles alone,
  such as the layer under a pointer or the ring around the focused control,
  is composed only while it can be seen.
  A page has more of them than texts.
- A part that reads its own size,
  or that the app draws,
  is composed always.
- `init` code in the `.slint` files runs once the whole part is made and linked,
  as in Slint itself.
  The generator ran it earlier until this day,
  so the keyboard did not go back to the row a page was opened from.
