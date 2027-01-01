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

- `feat/music-player-android-app-its-screens-come-from-the-desktops-files`
  at `08782a8caacbc71d5a4e85cfe54ebbad3b5527bc`,
  built on a rented machine with `cargo build --release --locked`
  after installing the system libraries the build needs
  (`libfontconfig1-dev`,
  `libfreetype-dev`,
  `libpipewire-0.3-dev`,
  `libdbus-1-dev`,
  `libwayland-dev`,
  `libxkbcommon-dev`,
  `clang`,
  `libclang-dev`,
  `libudev-dev`);
  the first attempt without them is kept in the scratch `keep/` logs.
- `main` at the pushed tip when the build started,
  `239e91358ef0e8875c860a5201d32006699cdb89` for the `a3c79d6c81f` commit it named,
  built the same way.
  The local `main` ref had already moved past that tip (`9233cb1e170`),
  and that newer commit is not on the remote,
  so no machine could be made for it;
  the build used the pushed commit the remote lists.

Every picture was drawn by the real release binary in
`monochromatic-nested-wayland-session --headless --gpu software`,
with a private session bus,
a stand-in `org.freedesktop.portal.Settings` service of this run's own
(serving the GNOME text-scaling-factor,
the KDE font size and the appearance color scheme),
and invented song and folder names only.
The silent sound output was the host PipeWire default sink `auto_null` reached through
socket links in the session runtime folder,
because AppArmor denies a private PipeWire server in a scratch runtime folder:
`pipewire` failed with
`unable to open lockfile '/home/user/temp/agent/player-every-page-in-pictures-beside-main-scratch/work/debug-work/rt/pipewire-0.lock': Permission denied`
at 2026-12-31T21:00-05:00 in an earlier run's record and again in this run;
no host profile was changed.

States photographed at 443,
850 and 1100 px wide,
at 100 percent system text,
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
144 pictures per program.

## What is done, and what is not

- `feat` at 100 percent,
  light and dark,
  all widths:
  complete,
  144 pictures.
- `main` at 100 percent,
  light and dark,
  all widths:
  complete,
  144 pictures,
  and counted pixel by pixel against `feat`.
- At double text size this run compares nothing.
  Its stand-in portal sent 200 percent twice,
  as GNOME's factor and as KDE's font size,
  and the player multiplies both,
  so its second set of pictures shows 400 percent,
  and only of the branch.
  At 200 percent most parts were compared one by one,
  when each moved into layouts:
  the real window before and after,
  at the same three widths,
  light and dark.
  What moved there was meant to,
  such as a state line that now breaks without a dot left hanging.
- The branch of this run is older than the song rows,
  the heading and the play buttons of the player panel,
  the Settings page and the window in layouts.
  All of them but the song rows were compared in pictures of their own.

## The list, worst first

1. **File details breaks its folder path in a different place,
   because the two paths differ.**
   The run kept the libraries of the two programs in folders with names of different length,
   `…/full-work-main/sessions/main-normal-850-s1-light/…` and `…/full-work-feat/sessions/feat-normal-850-s1-light/…`.
   Both programs break a path wherever the line is full (`wrap: char-wrap` in both).
   The report of the run took this for a fault;
   it is none.
   The cells below the path stand in the same places.

2. **The deck's seek bar and round buttons are shaded a fraction differently
   (merely different,
   invisible).**
   Every picture that shows the deck differs in the deck's band
   (at 850 px wide,
   x 64..361,
   y 679..778;
   about 1300 pixels),
   with a largest channel difference of 9 out of 255 measured on one such pair,
   so no edge,
   text or glyph moves:
   the seek bar fill and the Previous and Next button outlines are painted
   a few steps lighter or darker.
   The element is the seek bar and transport buttons in
   `package/music-player/desktop-app/ui/deck.slint`,
   rewritten by layouts in this branch.
   No picture of this is committed,
   because none shows a visible difference;
   the counts stand in the scratch `keep/pixel-differences-100pct.txt`.

3. **The Settings line's `Learn more` link is shaded a fraction differently
   (merely different,
   invisible).**
   At 443 px wide and 100 percent,
   `folder-write-line-443-1-light` differs by 506 pixels in x 304..379,
   y 83..94,
   the `Learn more` words of the folder-write line
   (`package/music-player/desktop-app/ui/settings.slint:478`),
   with the same small channel differences as the deck.
   The words stand in the same place in both programs.

4. **The song menu is cut when it is taller than the window.**
   Seen at 400 percent text in a window 900 px high:
   the last entry lies outside the window and the shortcuts are cut at the card's edge.
   `menu.slint` is the same on `main`,
   so the layouts did not bring it.
   Being mended on `fix/music-player-desktop-app-the-song-menu-fits-every-window`.

5. **Everything else at 100 percent is pixel-identical.**
   The Settings list,
   Text size,
   Memory,
   Permissions and Licenses pages,
   the template editor with and without a mistake,
   and the round button in a short window
   are identical in all 51 counted pairs that show no deck or File details
   (the full per-picture counts are in the scratch `keep/pixel-differences-100pct.txt`).
   In particular the template editor's mistake line
   (`The $ at character 1 has no closing $. Add a $ where the formula ends.`)
   stands in the same place in both programs.

## What it says

At the ordinary text size no page looks worse with layouts.
What differs at all is shading nobody can see.
