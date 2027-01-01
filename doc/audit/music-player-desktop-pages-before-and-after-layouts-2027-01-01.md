# Every desktop page beside main before and after layouts place it, 2027-01-01

Unapproved and non-final.
Written by Claude on 2027-01-01.
Decided by none:
this is an audit record,
not a change to the player's code.
Checked by Claude with the commands and numbers named in this file.
No repair was made in this run.

## What was photographed

Both programs were built from their branch tips as they stood at the start of the run:

- `main` at `8081f8970887545d4d1a9cd16ba6987098a28948`,
  the `origin/main` tip when the run started,
  built on a rented Beam machine with `cargo build --release --locked`
  after installing the system libraries the build needs,
  with the same profile for both programs.
- `feat/music-player-android-app-its-screens-come-from-the-desktops-files`
  at `6034804e67cce78c2697fb87571fd0f57038cd78`,
  built the same way on a rented Beam machine.

Every picture was drawn by the real release binary in
`monochromatic-nested-wayland-session --headless --gpu software`,
with a private session bus,
a stand-in `org.freedesktop.portal.Settings` service kept beside this record
in
[`music-player-desktop-pages-before-and-after-layouts-2027-01-01-evidence/`](music-player-desktop-pages-before-and-after-layouts-2027-01-01-evidence/).
The portal sends the asked text scale once,
as GNOME's `text-scaling-factor`,
with KDE's General font at its 10 point default,
so the player multiplies by 1 and reaches 100 or 200 percent once.
Each program logged `factor=1.0` respectively `factor=2.0` at its start;
the lines stand in
[`system-text-scale-lines.txt`](music-player-desktop-pages-before-and-after-layouts-2027-01-01-evidence/system-text-scale-lines.txt).
Both programs used the same work path,
label and invented libraries,
one after the other,
so the folder path in File details breaks at the same place in both.
The invented libraries and the driver that took the pictures
are kept beside this record,
so the next comparison starts with one command.

The volume note belongs here,
because the old record claimed a silent output.
In this run the host default sink was the owner's loudspeaker,
not a silent one,
and the invented tones of the playing-song states were audible there.
The owner said so at 2027-01-01T08:05-05:00,
after every capture had ended;
no player of this run was started after that.
The volume is drawn only in the Settings Volume row,
which reads 100% in both programs in these pictures,
so no pair changes for it.
The kept driver now starts every session with
`"app_volume_percent": 0`,
so a playing song sends only zeros (D194);
the invented songs were not remade silent,
because their measured peak is drawn in the rows.

States photographed at 443,
850 and 1100 px wide,
at 100 and at 200 percent system text,
in light and in dark:
the song list plain,
with a playing song,
with two-line names and empty;
the folder list closed and open;
Search with results,
with none and with one;
the song menu;
File details of a song with many facts and of one that cannot be read;
a message with Undo and an error message;
the Settings list,
the template editor with and without a mistake,
Text size,
Memory,
Permissions and Licenses;
the Settings line about a folder the app cannot write to;
the round button and its card in a short window;
the first start without a folder.
That is 24 states,
144 pictures per program per text scale,
288 per program in all.
At 100 percent,
56 of the 144 pairs are pixel-identical.
At 200 percent,
24 of the 144 pairs are pixel-identical.
The counts stand in
[`pixel-differences-100pct.txt`](music-player-desktop-pages-before-and-after-layouts-2027-01-01-evidence/pixel-differences-100pct.txt)
and
[`pixel-differences-200pct.txt`](music-player-desktop-pages-before-and-after-layouts-2027-01-01-evidence/pixel-differences-200pct.txt)
beside this record.
Every pair that differs was looked at enlarged,
in sheets made from the differing box of each pair.
Four WebP pairs are kept beside this record,
where a picture says more than a line:
the Shuffle cut,
the Settings rows at 850 px,
the Undo message at 443 px,
and the template editor at 443 px,
all at 200 percent.

## What is done, and what is not

- `main` and `feat` at 100 and at 200 percent,
  light and dark,
  all widths:
  complete,
  288 pictures per program,
  counted pixel by pixel against each other.
- The line that says what is wrong under the title
  (`No sound output` or `Folder not there`)
  is shown in no state photographed here,
  because every state has sound output and its folder present.
  Its break at 200 percent therefore stays uncompared in pictures;
  the line under the title as photographed (`1 of 4 -6.0 dBTP` and the like)
  stands in the same place in both programs in every pair that shows it.
- The song menu is the same file on both branches today
  (`ui/menu.slint` has no diff between the two build commits),
  and at a true 200 percent in a 900 px window it fits whole;
  the cut last entry of the earlier run was at 400 percent,
  not 200.

## The list, worst first

- The Shuffle segment at 1100 px and 200 percent cuts the folder name in `feat`,
  where `main` shows it whole.
  `Shuffle Aster Vale` (ink 194 px wide) becomes `Shuffle Ast…ale` (174 px wide),
  losing `er V` to the middle ellipsis;
  `Shuffle Glass Rooms` loses one more letter than on `main` (`Gla…ms` against `Gla…oms`).
  A listener looking for the folder name reads less here than before.
  Worse.
  The cause is the larger check slot at 200 percent:
  `check-size` follows the label size in
  `package/music-player/desktop-app/ui/deck.slint:86`,
  `check-slot` adds the 8 px gap at `deck.slint:90`,
  and the cell label width subtracts that slot at `deck.slint:182` and `deck.slint:199`,
  drawn by
  `package/music-player/desktop-app/ui/mode_segment.slint`.
  At 443 and 850 px the segments stack full width and nothing is cut.
  Picture:
  [`shuffle-segment-1100-200.webp`](music-player-desktop-pages-before-and-after-layouts-2027-01-01-evidence/shuffle-segment-1100-200.webp).
  It stays so (**Written by Claude**):
  on `main` this name fits with no room to spare,
  so a longer one is cut there as well;
  a tick that stays small beside doubled letters would be the worse trade;
  and D1 wants this name shortened in its middle when the button is full.

- The seek bar and the Previous and Next buttons are shaded a fraction differently
  in every picture that shows the deck,
  at both text scales.
  At 100 percent the largest channel difference is 9 of 255 in light
  and 10 of 255 in dark,
  on the button outlines;
  the seek bar itself differs by at most 7.
  At 200 percent the same places differ by at most 18 on the buttons
  and 14 on the seek bar.
  No edge,
  text or glyph moves by a pixel;
  enlarged,
  the two look the same shade to the eye.
  The same.
  In `feat` the parts stand in
  `package/music-player/desktop-app/ui/seek_row.slint`
  and
  `package/music-player/desktop-app/ui/transport_button.slint`;
  in `main` both stand in
  `package/music-player/desktop-app/ui/deck.slint`.
  No picture is kept,
  because none shows a visible difference.

- The check mark of the selected mode segment is larger at 200 percent in `feat`.
  Its ink is 24 px wide against 12 px on `main` at 443 px,
  because `check-size` follows the label size in
  `package/music-player/desktop-app/ui/deck.slint:86`
  where `main` fixed it at 18 px;
  at 100 percent both draw it the same size,
  and those pairs differ nowhere in the mode row.
  The words beside it stand in the same place at 100 percent,
  and at 1100 px and 200 percent the wider slot is what cuts the Shuffle name above.
  The same,
  and the tick itself easier to see.
  The file is
  `package/music-player/desktop-app/ui/mode_segment.slint`.

- The Search results list has no scrollbar track in `feat` where `main` draws a pale 4 px line
  at the right edge (x 435..438 at 443 px,
  y 73..899,
  3308 pixels in each such pair,
  at both text scales and all widths).
  The results themselves stand in the same places,
  and the list fits its window in these states,
  so nothing is hidden by the missing track;
  the bar now shows only while the results do not fit,
  as its own drawing rule in
  `package/music-player/desktop-app/ui/scrollbar.slint`
  already says.
  `main` forced it visible whenever rows exist,
  in its
  `package/music-player/desktop-app/ui/search.slint`;
  `feat` dropped that override in the same file.
  The same,
  and cleaner where nothing scrolls.

- The Settings rows wrap onto more lines at 200 percent in `feat`
  where `main` cuts them with an ellipsis.
  At 850 px,
  `Memory for track levels` stands whole on two lines
  with `Automatic, up to 100 MB on this device` whole on three lines below it,
  where `main` shows `Memory for tr…` and `Automatic, up to …`;
  `Permissions` and `Licenses` likewise stand whole instead of cut.
  The rows grow taller and what follows stands lower,
  in a window 2000 px tall that scrolls,
  so nothing is pushed out of sight;
  at 443 px only the Memory line wraps and the Settings sub-pages are identical,
  and at 1100 px the same rows wrap with the right-hand page unchanged in place.
  Better:
  a listener reads the whole line instead of guessing its end.
  The files are
  `package/music-player/desktop-app/ui/settings.slint`
  and
  `package/music-player/desktop-app/ui/settings_list_row.slint`.
  Picture:
  [`settings-rows-850-200.webp`](music-player-desktop-pages-before-and-after-layouts-2027-01-01-evidence/settings-rows-850-200.webp).

- The template editor at 443 px and 200 percent shows whole what `main` cuts.
  Its heading reads `Track rows` whole against `Track r…`,
  and the Path field wraps `Aster Vale/01 First Lantern.flac` whole
  with `mi(path)` on the line under it,
  where `main` ellipsises the path to `Aster Vale/01 First Lanter…`
  with `mi(path)` beside it.
  The mistake sentence stands in the same place in both programs.
  Better.
  The file is
  `package/music-player/desktop-app/ui/template_editor.slint`.
  Picture:
  [`template-editor-443-200.webp`](music-player-desktop-pages-before-and-after-layouts-2027-01-01-evidence/template-editor-443-200.webp).

- The message cards are taller at 200 percent in `feat`,
  with their controls under the words instead of squeezed beside them.
  The Undo card at 443 px grows from 92 px to 140 px high:
  the words take two full-width lines and `Undo` stands under them at the right,
  where `main` breaks the words after `Moved 02 Quiet` and puts `Undo` beside the third line.
  At 850 px the same card grows from 92 px to 140 px.
  The error card grows by 19 px at every width (122 to 141 px at 443 px)
  with the same four lines of words and more air around them.
  Nothing is cut,
  and the words stand wider.
  Better.
  The file is
  `package/music-player/desktop-app/ui/overlays.slint`.
  Picture:
  [`message-undo-443-200.webp`](music-player-desktop-pages-before-and-after-layouts-2027-01-01-evidence/message-undo-443-200.webp).

- The folder-write notice and the rows under it wrap at 200 percent in `feat`
  where `main` cuts or squeezes them.
  At 1100 px the sentence `The app can't add files to this folder.` stands on one line
  with `Learn more` under it at the right,
  where `main` holds both on that line;
  at 850 px the sentence takes two lines against four narrow ones on `main`;
  and the Settings rows below wrap whole instead of ending in ellipses,
  as in the Settings item above.
  The same words stand everywhere,
  with nothing cut.
  Better.
  The files are
  `package/music-player/desktop-app/ui/folder_write_failure_notice.slint`
  and
  `package/music-player/desktop-app/ui/settings.slint`.

- The `Learn more` link of the folder-write line is shaded a fraction differently
  at 443 px and 100 percent (506 pixels,
  x 304..378,
  y 83..93,
  same place in both),
  and the warning glyph and close cross of the error message at 850 px and 100 percent
  differ the same invisible way (202 pixels together).
  Enlarged,
  both read as the same words and signs in the same places.
  The same.
  The files are
  `package/music-player/desktop-app/ui/folder_write_failure_notice.slint`
  for the link and
  `package/music-player/desktop-app/ui/overlays.slint`
  for the message signs;
  the link's shading difference is the deck shading family above,
  in the first file's button label.

- Everything else is in the same place in both programs.
  The song list plain,
  with a playing song,
  with two-line names,
  with the subfolder heading `Salt Garden` and its count,
  and empty stand row for row as on `main` at both text scales;
  Search with none stands identical at 443 px;
  the song menu stands identical apart from the deck band behind it;
  File details is identical at 443 and 850 px at both scales,
  and at 1100 px differs only in the deck sliver below the card,
  where the Shuffle cut above shows through;
  the folder path in File details breaks at the same character in both,
  because both programs were given the same path;
  the Settings sub-pages Text size,
  Memory,
  Permissions and Licenses
  are identical at 443 px at both scales,
  and at the wider widths differ only in the Settings list pane already named;
  the round button without its card is identical everywhere it was photographed,
  and its card differs only in the deck band.
  The same.
  The song rows stand in
  `package/music-player/desktop-app/ui/song_row.slint`
  and their heading in
  `package/music-player/desktop-app/ui/heading_row.slint`,
  placed by
  `package/music-player/desktop-app/ui/tracks.slint`;
  File details stands in
  `package/music-player/desktop-app/ui/file_details.slint`;
  the menu stands in
  `package/music-player/desktop-app/ui/menu.slint`,
  the same file on both branches.

## What it says

At the ordinary text size no page looks worse with layouts:
what differs is shading nobody can see,
the Search track line that no longer draws where nothing scrolls,
and nothing else.
At double text size the pages mostly gain:
Settings rows,
the template editor and the messages now wrap whole
instead of being cut,
and no text found in these states touches an edge or overlaps another.
One place is worse:
at 1100 px wide the Shuffle segment cuts the folder name
(`Shuffle Ast…ale` for `Shuffle Aster Vale`),
because the larger check slot at 200 percent takes the room the name had.
Everything else that differs at 200 percent is the deck's shading,
its larger check tick,
and the taller,
wider arrangements named above.
