# The tabletop hinge band, measured frame by frame (2026-12-03)

**Unapproved and non-final.**
A writer round on Pi took these frames and this measurement;
no owner has reviewed them.

This is the visual proof E3 had none of.
The rule kept the track list,
the folder grid,
the alphabet rail and the player deck off the hinge band since
`20710fb077`,
and no emulator frame of it existed:
the earlier round's launches failed while another run's emulator was stuck,
and the README gallery's tabletop frames are 2076 px wide while the app logged its hinge across a window 2152 px
wide,
so their band position was unproven.
Every frame here is the whole 2152 by 2076 display,
the same pixels the app's own window reports,
so the band's rows in the log are the band's rows in the frame.

## How the band's position was read

- The posture is the Fold's inner display half-opened in tabletop posture:
  `cmd device_state base-state 2`,
  then `emu rotate` to the 2152 by 2076 landscape window,
  then `emu posture 2`,
  and `dumpsys device_state` answered `name='HALF_OPENED'` before the app started.
- The app logged the platform's fold:
  `FoldingFeature state=HALF_OPENED orientation=HORIZONTAL separating=true occlusion=NONE
  bounds=Rect(0, 1038 - 2152, 1038)`,
  which is `tabletopBand=TabletopBand(topPx=1038, bottomPx=1038)`,
  a line of no height.
- `dumpsys window` put the app's window at `frame=[0,0][2152,2076]`,
  so window pixels are frame pixels here.
- The screen widens that line to D110's 7.5 mm floor
  (`CREASE_FLOOR_WIDTH_PX`,
  7.5 mm of the panel's 141.08 mm across 2076 px,
  about 110.35 px):
  centred on 1038,
  floor(1038 - 55.18) to ceil(1038 + 55.18),
  which is **rows 982 to 1094**,
  112 rows.
- Each frame was captured with `screencap` and measured by counting,
  per row of pixels,
  those darker than a canvas
  near-white;
  light mode is the posture shot,
  so glyph ink,
  dividers and field outlines are all darker than the
  canvas.
  The column range of each measurement is the pane a reader is judging.

## What each frame shows

### `fold-tabletop-01-track-list-and-folder-grid.png`

The player as it opens:
the folder rail and names on the left,
the track list on the right.

- glyph pixels inside the band,
  right pane (columns 1076 to 2152):
  0
- nearest ink above the band:
  row 970,
  12 px above its top
- nearest ink below the band:
  row 1107,
  13 px below its bottom
- The track list's ordinary two-line pitch is 161 px;
  the pitch across the band is 215 px,
  which is the 54 px strip the crossing row opened plus its own pitch.

### `fold-tabletop-02-track-list-scrolled-once.png`

One swipe on the track list,
so the rows above the band travelled under it.

- glyph pixels inside the band:
  0
- nearest ink above:
  row 851,
  131 px above;
  below:
  row 1107,
  13 px below
- The crossing row's title is at the same rows as in the first frame while the rows above it moved up by 119 px:
  this is E3's accepted cost,
  a crossing row holds and then jumps.

### `fold-tabletop-03-folder-grid-scrolled.png` and `fold-tabletop-03b-folder-names-columns.png`

One swipe on the folder names,
so the names list put its next cell on the band.

- whole left pane (columns 0 to 1076):
  0 glyph pixels inside the band
- names column (columns 130 to 1076):
  0 inside;
  ink 160 px above and 15 px below
- rail column (columns 0 to 128):
  0 inside;
  ink 123 px above and 12 px below

### `fold-tabletop-04-search-results-text-on-the-band-before-the-window-local.png`

**This frame is the defect the brief reported,
reproduced.**
The same window,
the same posture and the query `lan`,
taken from the tree as it stood before this round's `PlayerHost` change.

- glyph pixels inside the band:
  **2988**
- the result text sits at rows 1037 to 1081,
  wholly inside the band
- cause:
  the band reached only the player screen,
  which provides its own `LocalTabletopBand`;
  the Search page,
  Settings,
  the template editor,
  the Licenses page and the first-run pane are drawn by the host
  outside that provider,
  so they read no band at all.

### `fold-tabletop-05-search-results-hopped.png`

The same screen after the host provides the widened band to every destination (commit named below).

- glyph pixels inside the band:
  0
- nearest ink above:
  row 929,
  53 px above;
  below:
  row 1102,
  8 px below
- The crossing result's text rests on the band's bottom edge,
  and the results continue below it.

### `fold-tabletop-06-settings-list-and-template-editor.png`

The wide Settings page:
the Settings list on the left,
the Track rows template editor on the right.

- Settings list pane (columns 0 to 1076):
  0 glyph pixels inside the band;
  ink 70 px above and 13 px below
- template editor pane (columns 1076 to 2152):
  0 inside;
  ink 145 px above and 64 px below

### `fold-tabletop-07-licenses-page-one-message-above-the-band.png`

The Licenses page of a debug build,
which carries no third-party notices:
it draws one message at the top and no notice blocks.

- glyph pixels inside the band,
  whole width:
  0
- nearest ink above:
  row 370,
  612 px above the band;
  the page's only text cannot be crossed by the band here.
- So this frame proves the page draws nothing on the band,
  not that its list hops.
  The list's hop is pinned by `TabletopTextCoverageWiringTest` alone,
  and a release build with the notice file is what would put a block on the band.

### `fold-tabletop-08-track-menu-over-the-band.png`

The track menu opened by long-pressing the row above the band,
so the menu itself spans it.

- glyph pixels inside the band (columns 1000 to 2152):
  0
- nearest ink above:
  row 970,
  12 px above;
  below:
  row 1122,
  28 px below
- The menu draws in a popup window of its own placed below the row.
  Its rows come to rest below the band only because the band is first said in that window's pixels
  (`tabletopBandInPopup`):
  read in the host window's pixels,
  the band would fall outside the menu's own frame and the heading would have
  been drawn on the fold.

### `fold-tabletop-09-first-run-pane.png`

The first-run pane,
shown after refusing the music permission:
title,
body,
the three actions and the analysis
explanation.

- glyph pixels inside the band,
  whole width:
  0
- nearest ink above:
  row 850,
  132 px above;
  below:
  row 1105,
  11 px below
- The `Settings` action is the block the band would cut,
  and it rests 11 px below the band with the explanation
  under it.

## What these frames do not prove

- The Licenses list's own blocks,
  for the reason above.
- The Search status panes:
  in this window they draw above the band,
  so no frame put one on it;
  their hop is pinned by the wiring case.
- The alphabet rail's own strip:
  the rail column's cells were scrolled and none crossed the band in the frames kept
  here,
  so the rail's numbers above measure the rail column beside the names,
  not a rail hop.
- The feedback overlay:
  it floats at the bottom edge of the window,
  and no frame put a message on the band.
