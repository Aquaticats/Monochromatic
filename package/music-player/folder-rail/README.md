# folder-rail

Shared folder rail model and letter-follow rule for the desktop and Android music players.

The desktop music player used to keep its rail sections,
cells and follow rule in `package/music-player/desktop-app`.
This crate is now the single owner of that behavior.
The desktop app depends on it by path.
The crate knows neither Slint nor Android;
a later change wires Android to it and deletes its Kotlin copies.

Status:
unapproved and non-final.
The crate holds the rail model and follow rule moved out of the desktop app so both apps can share them;
checks and measurements live in the round's report.

## Public surface

- `folder_rail`:
  `RailScript`,
  `RailCell`,
  `RailSection`,
  `script_of` and `rail_for` file folder names into writing-system sections and cells,
  and fold accented Latin leading letters under their plain letter (D216).
- `latin_initial`:
  `folded_latin_initial` maps an accented Latin initial to its plain base letter,
  leaving letters without a decomposition such as `Ø`,
  `Æ` and `ß` distinct.
- `rail_follow`:
  `RailLetterPlace` and `rail_offset_showing_letters` choose the shortest rail offset that shows the letters whose
  folders are in view (D206).

## Speed test

`tests/time_grows_linearly.rs` times `rail_for` over a growing invented library with
`assert_time_grows_linearly`,
so a rail build that repeated work per folder fails the ordinary suite.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/music-player/folder-rail:<task>`.
