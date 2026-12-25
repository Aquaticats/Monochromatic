# What the gallery captures

Unapproved and non-final.
Captured with the gallery at commit `2ec124f7a6a` in the nested Wayland compositor (monochromatic-nested-wayland-session 0.7.1),
headless,
with a private appearance portal and a private PipeWire null sink.
Every desktop image below was written by `pants --no-pantsd run //package/music-player/readme-gallery:capture.desktop`,
which builds the invented library,
drives the app and strips each screenshot;
`avif` then searches the AVIF settings of each capture.

## The window shapes

### two-pane

1012 by 800 logical pixels,
captured at scale 3.

the standard two-pane window of the first gallery,
widened from 1000 to the README column so the compositor's ceiling scale 3 reaches the 3036 pixels the column needs

### narrow

443 by 900 logical pixels,
captured at scale 3.

the narrow window of the first gallery,
443 by 900;
no scale can widen it to the column,
so the README shows it at a third of its pixel width

### short

370 by 427 logical pixels,
captured at scale 3.

the short window of D162 and the app's window tests;
at this size the deck becomes a round button

### ultrawide

3440 by 1440 logical pixels,
captured at scale 1.

the owner's ultrawide monitor,
3440 by 1440,
which already holds more than three pixels per column pixel at scale 1

### portrait

1440 by 2560 logical pixels,
captured at scale 2.1083333333333334.

the owner's portrait monitor,
1440 by 2560,
captured at the smallest scale that fills the column's pixels

### smallest

360 by 800 logical pixels,
captured at scale 3.

the smallest window the app allows,
whose `min-width` is 360 px in `desktop-app/ui/app_window.slint`;
the app sets no smallest height,
and 800 shows the deck and the first rows

## How the gallery is laid out

The owner's layout answer of 2026-12-02T22:19:09-05:00 shows every view in both colour schemes as two full-size images,
stacked,
and the narrow windows and phones side by side near true size;
the three accents (#4E5E8B,
#2563EB,
#0F766E) form an accent row.
The colour scheme of each image is in its name,
so a README `<picture>` can pick one scheme per reader.

Captured with the gallery at commit `40296125e92c` on an Android emulator (Android emulator version 37.3.10.0 (build_id 16970787) (CL:N/A)),
headful on the host GPU,
from a private copy-on-write copy of the owned Pixel 9 Pro Fold AVD and a 360 dp phone AVD made from the installed system image.
Every Android image below was written by `pants --no-pantsd run //package/music-player/readme-gallery:capture.android`,
which pushes the invented library into the emulator,
rescans MediaStore,
drives the app over adb,
crops the status bar,
the display cutout and the navigation bar away,
and strips each capture.
The Settings and Licenses images were captured again at `381c88009a3d`,
when the Settings list got its Memory group.

## The Android setups

### fold-cover

1080 by 2424 pixels on the fold emulator's cover display.

the cover display of the Fold,
the phone-shaped layout:
the main Android device,
which shows every view the gallery has,
as the owner asked for on 2026-12-02T20:39-05:00 ("how it works on foldables")

### fold-inner

2076 by 2152 pixels on the fold emulator's inner display.

the Fold opened on its inner display,
where the app shows its two panes side by side

### phone-360

1080 by 1920 pixels on the phone emulator's primary display.

a 360 dp phone:
the Nexus 5 device definition on the installed system image,
which is the narrowest Android width the owner named ("small Androids")

### phone-landscape

1920 by 1080 pixels on the phone emulator's primary display.

the same 360 dp phone in landscape,
by the emulator's own `rotate` command

### fold-tabletop

2152 by 2076 pixels on the fold emulator's inner display.

the Fold half-opened in tabletop posture (`adb emu posture 2`),
where E3 keeps every row's text off the hinge band,
so the frame is E3's own visual check

## The views

### library

the two-pane library with a track playing,
its rows carrying their lengths and true peaks

### wrapped

the desktop deck with both names on two lines and their ends preserved

### text-size

the Text size page of four size steppers and Reset beside the settings list

### memory

the Memory for track levels page beside the settings list,
with a chosen whole-MB limit and Reset to Automatic active

### menu

the track menu opened from the keyboard

### hints

the key hint badges,
held visible with Ctrl down

### search

the Search page over a query that matches several invented titles and folders

### search-none

the Search page over a query that matches nothing,
with the page's own status text

### settings

the Settings list beside the template editor,
with Templates,
Playback,
Appearance,
Memory and About

### licenses

the notices opened from Settings,
beside the list when both panes fit

### template-none

the template editor over a library of loose files only,
where the example track sits in no folder (D137)

### editor

the narrow window's template editor page,
opened from a Settings row

### empty

the first-run pane of a library that holds nothing

### player

the player with a track playing and its seek position moved

### paused

the deck paused,
with the playing track still selected and its Play control showing

### folders

the folder picker of the narrow window,
open over the track list

### details

the File details dialog with the filename,
folder,
size,
duration,
sample rate,
channels and true peak

### copy

the Copy filename notice over the track list,
naming the file it put on the clipboard

### trash

the Undo message after the playing track's file was moved to the trash,
with its row gone

### mode-repeat

the mode control with Repeat selected

### mode-shuffle-folder

the mode control with Shuffle and the folder's name selected

### mode-shuffle-all

the mode control with Shuffle all selected

### library (Android)

the cover library with a track playing,
its rows carrying their lengths and true peaks

### wrapped (Android)

the cover deck sharing two lines between a long folder and a long title

### menu (Android)

the row menu of the playing track,
opened by holding its row,
with the six actions and their access keys

### folders (Android)

the folder picker of the cover layout,
open over the track list

### search (Android)

the Search page over a query that matches several invented titles and folders

### search-none (Android)

the Search page over a query that matches nothing,
with the page's own no-match headline

### settings (Android)

the Settings list with templates,
playback,
appearance,
memory and licenses

### licenses (Android)

the notices opened from Settings,
beside the list when both panes fit

### template-none (Android)

the template editor over a library of loose files only,
where the example track sits in no folder (D137)

### empty (Android)

the first-run pane of a device whose music permission is refused

### player (Android)

the playing library and its deck,
with the seek position moved

### paused (Android)

the deck paused,
its centre control reading Play,
with the playing track still selected

### details (Android)

the File details dialog with the filename,
folder,
size,
duration,
sample rate,
channels and true peak

### trash (Android)

the Undo message after the playing track's file was moved to the platform's trash

### mode-shuffle-folder (Android)

the mode control with the Shuffle segment that carries the folder's name selected

### notification (Android)

the media notification the platform draws from the app's media session,
cropped to the app's own card

### lock-screen (Android)

the lock screen's media card,
drawn from the same session and cropped to the app's own card

## The desktop images

### `desktop-library-two-pane-light.avif`

- View:
  the two-pane library with a track playing,
  its rows carrying their lengths and true peaks
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-library-two-pane-light.png`,
  302271 bytes
- AVIF:
  71011 bytes,
  SSIMULACRA 2 85.44 at `q60 s6 444 ssim`

### `desktop-menu-two-pane-light.avif`

- View:
  the track menu opened from the keyboard
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-menu-two-pane-light.png`,
  316633 bytes
- AVIF:
  44334 bytes,
  SSIMULACRA 2 85.02 at `q50 s6 444 ssim`

### `desktop-hints-two-pane-light.avif`

- View:
  the key hint badges,
  held visible with Ctrl down
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-hints-two-pane-light.png`,
  308437 bytes
- AVIF:
  73595 bytes,
  SSIMULACRA 2 85.34731321 at `q60 s6 444 ssim`

### `desktop-search-two-pane-light.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-search-two-pane-light.png`,
  235513 bytes
- AVIF:
  56009 bytes,
  SSIMULACRA 2 85.09 at `q60 s6 444 ssim`

### `desktop-settings-two-pane-light.avif`

- View:
  the Settings list beside the template editor,
  with Templates,
  Playback,
  Appearance,
  Memory and About
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-settings-two-pane-light.png`,
  345703 bytes
- AVIF:
  50154 bytes,
  SSIMULACRA 2 85.03821781 at `q50 s6 444 ssim`

### `desktop-text-size-two-pane-light.avif`

- View:
  the Text size page of four size steppers and Reset beside the settings list
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-text-size-two-pane-light.png`,
  304970 bytes
- AVIF:
  79541 bytes,
  SSIMULACRA 2 85.28473019 at `q60 s6 444 ssim`

### `desktop-memory-two-pane-light.avif`

- View:
  the Memory for track levels page beside the settings list,
  with a chosen whole-MB limit and Reset to Automatic active
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-memory-two-pane-light.png`,
  282844 bytes
- AVIF:
  70504 bytes,
  SSIMULACRA 2 85.46319717 at `q60 s6 444 ssim`

### `desktop-licenses-two-pane-light.avif`

- View:
  the notices opened from Settings,
  beside the list when both panes fit
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-licenses-two-pane-light.png`,
  778483 bytes
- AVIF:
  129157 bytes,
  SSIMULACRA 2 86.63570550 at `q60 s6 444 ssim`

### `desktop-copy-two-pane-light.avif`

- View:
  the Copy filename notice over the track list,
  naming the file it put on the clipboard
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-copy-two-pane-light.png`,
  309880 bytes
- AVIF:
  75454 bytes,
  SSIMULACRA 2 85.38 at `q60 s6 444 ssim`

### `desktop-details-two-pane-light.avif`

- View:
  the File details dialog with the filename,
  folder,
  size,
  duration,
  sample rate,
  channels and true peak
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-details-two-pane-light.png`,
  305834 bytes
- AVIF:
  61742 bytes,
  SSIMULACRA 2 84.77315398 at `q60 s6 420 ssim`

### `desktop-mode-repeat-two-pane-light.avif`

- View:
  the mode control with Repeat selected
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-mode-repeat-two-pane-light.png`,
  301928 bytes
- AVIF:
  71425 bytes,
  SSIMULACRA 2 85.27 at `q60 s6 444 ssim`

### `desktop-mode-shuffle-folder-two-pane-light.avif`

- View:
  the mode control with Shuffle and the folder's name selected
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-mode-shuffle-folder-two-pane-light.png`,
  304957 bytes
- AVIF:
  71514 bytes,
  SSIMULACRA 2 85.30 at `q60 s6 444 ssim`

### `desktop-mode-shuffle-all-two-pane-light.avif`

- View:
  the mode control with Shuffle all selected
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-mode-shuffle-all-two-pane-light.png`,
  304940 bytes
- AVIF:
  70053 bytes,
  SSIMULACRA 2 85.00 at `q60 s6 422 ssim`

### `desktop-search-none-two-pane-light.avif`

- View:
  the Search page over a query that matches nothing,
  with the page's own status text
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-search-none-two-pane-light.png`,
  170515 bytes
- AVIF:
  38957 bytes,
  SSIMULACRA 2 85.11 at `q60 s6 444 ssim`

### `desktop-paused-two-pane-light.avif`

- View:
  the deck paused,
  with the playing track still selected and its Play control showing
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-paused-two-pane-light.png`,
  303053 bytes
- AVIF:
  71198 bytes,
  SSIMULACRA 2 85.45 at `q60 s6 444 ssim`

### `desktop-wrapped-two-pane-light.avif`

- View:
  the desktop deck with both names on two lines and their ends preserved
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-wrapped-two-pane-light.png`,
  266657 bytes
- AVIF:
  68649 bytes,
  SSIMULACRA 2 85.21 at `q60 s6 444 ssim`

### `desktop-library-two-pane-dark.avif`

- View:
  the two-pane library with a track playing,
  its rows carrying their lengths and true peaks
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-library-two-pane-dark.png`,
  303158 bytes
- AVIF:
  72841 bytes,
  SSIMULACRA 2 86.79 at `q60 s6 420 iq`

### `desktop-menu-two-pane-dark.avif`

- View:
  the track menu opened from the keyboard
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-menu-two-pane-dark.png`,
  317987 bytes
- AVIF:
  50489 bytes,
  SSIMULACRA 2 86.31 at `q60 s6 422 ssim`

### `desktop-hints-two-pane-dark.avif`

- View:
  the key hint badges,
  held visible with Ctrl down
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-hints-two-pane-dark.png`,
  309599 bytes
- AVIF:
  75286 bytes,
  SSIMULACRA 2 86.62159361 at `q60 s6 420 iq`

### `desktop-search-two-pane-dark.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-search-two-pane-dark.png`,
  238494 bytes
- AVIF:
  58411 bytes,
  SSIMULACRA 2 86.00 at `q60 s6 422 ssim`

### `desktop-settings-two-pane-dark.avif`

- View:
  the Settings list beside the template editor,
  with Templates,
  Playback,
  Appearance,
  Memory and About
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-settings-two-pane-dark.png`,
  350485 bytes
- AVIF:
  58761 bytes,
  SSIMULACRA 2 88.45743125 at `q60 s6 444 ssim`

### `desktop-text-size-two-pane-dark.avif`

- View:
  the Text size page of four size steppers and Reset beside the settings list
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-text-size-two-pane-dark.png`,
  308306 bytes
- AVIF:
  82364 bytes,
  SSIMULACRA 2 85.72673730 at `q60 s6 420 iq`

### `desktop-memory-two-pane-dark.avif`

- View:
  the Memory for track levels page beside the settings list,
  with a chosen whole-MB limit and Reset to Automatic active
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-memory-two-pane-dark.png`,
  286199 bytes
- AVIF:
  71474 bytes,
  SSIMULACRA 2 86.67509230 at `q60 s6 420 iq`

### `desktop-licenses-two-pane-dark.avif`

- View:
  the notices opened from Settings,
  beside the list when both panes fit
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-licenses-two-pane-dark.png`,
  789214 bytes
- AVIF:
  133006 bytes,
  SSIMULACRA 2 86.25507642 at `q60 s6 444 ssim`

### `desktop-copy-two-pane-dark.avif`

- View:
  the Copy filename notice over the track list,
  naming the file it put on the clipboard
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-copy-two-pane-dark.png`,
  310295 bytes
- AVIF:
  77086 bytes,
  SSIMULACRA 2 86.35 at `q60 s6 420 iq`

### `desktop-details-two-pane-dark.avif`

- View:
  the File details dialog with the filename,
  folder,
  size,
  duration,
  sample rate,
  channels and true peak
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-details-two-pane-dark.png`,
  311010 bytes
- AVIF:
  65521 bytes,
  SSIMULACRA 2 83.09973469 at `q60 s6 420 ssim`

### `desktop-mode-repeat-two-pane-dark.avif`

- View:
  the mode control with Repeat selected
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-mode-repeat-two-pane-dark.png`,
  303414 bytes
- AVIF:
  73634 bytes,
  SSIMULACRA 2 86.55 at `q60 s6 420 iq`

### `desktop-mode-shuffle-folder-two-pane-dark.avif`

- View:
  the mode control with Shuffle and the folder's name selected
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-mode-shuffle-folder-two-pane-dark.png`,
  305546 bytes
- AVIF:
  73350 bytes,
  SSIMULACRA 2 86.49 at `q60 s6 420 iq`

### `desktop-mode-shuffle-all-two-pane-dark.avif`

- View:
  the mode control with Shuffle all selected
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-mode-shuffle-all-two-pane-dark.png`,
  306113 bytes
- AVIF:
  73405 bytes,
  SSIMULACRA 2 86.67 at `q60 s6 420 iq`

### `desktop-search-none-two-pane-dark.avif`

- View:
  the Search page over a query that matches nothing,
  with the page's own status text
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-search-none-two-pane-dark.png`,
  170427 bytes
- AVIF:
  32912 bytes,
  SSIMULACRA 2 85.11 at `q50 s6 444 ssim`

### `desktop-paused-two-pane-dark.avif`

- View:
  the deck paused,
  with the playing track still selected and its Play control showing
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-paused-two-pane-dark.png`,
  303786 bytes
- AVIF:
  73100 bytes,
  SSIMULACRA 2 86.89 at `q60 s6 420 iq`

### `desktop-wrapped-two-pane-dark.avif`

- View:
  the desktop deck with both names on two lines and their ends preserved
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-wrapped-two-pane-dark.png`,
  258121 bytes
- AVIF:
  67294 bytes,
  SSIMULACRA 2 86.44 at `q60 s6 420 iq`

### `desktop-empty-two-pane-light.avif`

- View:
  the first-run pane of a library that holds nothing
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-empty-two-pane-light.png`,
  154145 bytes
- AVIF:
  33294 bytes,
  SSIMULACRA 2 85.78008050 at `q60 s6 420 ssim`

### `desktop-empty-two-pane-dark.avif`

- View:
  the first-run pane of a library that holds nothing
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-empty-two-pane-dark.png`,
  155652 bytes
- AVIF:
  28297 bytes,
  SSIMULACRA 2 85.70792874 at `q50 s6 444 ssim`

### `desktop-player-narrow-light.avif`

- View:
  the player with a track playing and its seek position moved
- Window shape:
  narrow,
  1329 by 2700 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  443 CSS px,
  which the README gives the image as its width attribute,
  because 1329 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-player-narrow-light.png`,
  199324 bytes
- AVIF:
  30955 bytes,
  SSIMULACRA 2 85.71 at `q50 s6 444 ssim`

### `desktop-search-narrow-light.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Window shape:
  narrow,
  1329 by 2700 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  443 CSS px,
  which the README gives the image as its width attribute,
  because 1329 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-search-narrow-light.png`,
  109432 bytes
- AVIF:
  25693 bytes,
  SSIMULACRA 2 85.63 at `q60 s6 444 ssim`

### `desktop-folders-narrow-light.avif`

- View:
  the folder picker of the narrow window,
  open over the track list
- Window shape:
  narrow,
  1329 by 2700 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  443 CSS px,
  which the README gives the image as its width attribute,
  because 1329 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-folders-narrow-light.png`,
  138665 bytes
- AVIF:
  22242 bytes,
  SSIMULACRA 2 85.29 at `q50 s6 444 ssim`

### `desktop-editor-narrow-light.avif`

- View:
  the narrow window's template editor page,
  opened from a Settings row
- Window shape:
  narrow,
  1329 by 2700 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  443 CSS px,
  which the README gives the image as its width attribute,
  because 1329 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-editor-narrow-light.png`,
  159282 bytes
- AVIF:
  20284 bytes,
  SSIMULACRA 2 85.60 at `q40 s6 420 ssim`

### `desktop-player-narrow-dark.avif`

- View:
  the player with a track playing and its seek position moved
- Window shape:
  narrow,
  1329 by 2700 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  443 CSS px,
  which the README gives the image as its width attribute,
  because 1329 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-player-narrow-dark.png`,
  199981 bytes
- AVIF:
  34768 bytes,
  SSIMULACRA 2 86.00 at `q60 s6 422 ssim`

### `desktop-search-narrow-dark.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Window shape:
  narrow,
  1329 by 2700 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  443 CSS px,
  which the README gives the image as its width attribute,
  because 1329 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-search-narrow-dark.png`,
  111732 bytes
- AVIF:
  14060 bytes,
  SSIMULACRA 2 85.01 at `q50 s6 422 ssim`

### `desktop-folders-narrow-dark.avif`

- View:
  the folder picker of the narrow window,
  open over the track list
- Window shape:
  narrow,
  1329 by 2700 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  443 CSS px,
  which the README gives the image as its width attribute,
  because 1329 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-folders-narrow-dark.png`,
  138900 bytes
- AVIF:
  22721 bytes,
  SSIMULACRA 2 85.55 at `q50 s6 444 ssim`

### `desktop-editor-narrow-dark.avif`

- View:
  the narrow window's template editor page,
  opened from a Settings row
- Window shape:
  narrow,
  1329 by 2700 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  443 CSS px,
  which the README gives the image as its width attribute,
  because 1329 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-editor-narrow-dark.png`,
  160319 bytes
- AVIF:
  24018 bytes,
  SSIMULACRA 2 85.17 at `q50 s6 444 ssim`

### `desktop-player-ultrawide-light.avif`

- View:
  the player with a track playing and its seek position moved
- Window shape:
  ultrawide,
  3440 by 1440 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-player-ultrawide-light.png`,
  124403 bytes
- AVIF:
  26935 bytes,
  SSIMULACRA 2 85.90 at `q60 s6 420 ssim`

### `desktop-search-ultrawide-light.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Window shape:
  ultrawide,
  3440 by 1440 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-search-ultrawide-light.png`,
  108341 bytes
- AVIF:
  23382 bytes,
  SSIMULACRA 2 86.11 at `q60 s6 420 ssim`

### `desktop-player-ultrawide-dark.avif`

- View:
  the player with a track playing and its seek position moved
- Window shape:
  ultrawide,
  3440 by 1440 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-player-ultrawide-dark.png`,
  123345 bytes
- AVIF:
  23847 bytes,
  SSIMULACRA 2 85.47 at `q50 s6 422 ssim`

### `desktop-search-ultrawide-dark.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Window shape:
  ultrawide,
  3440 by 1440 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-search-ultrawide-dark.png`,
  108946 bytes
- AVIF:
  20725 bytes,
  SSIMULACRA 2 85.50 at `q50 s6 422 ssim`

### `desktop-player-portrait-light.avif`

- View:
  the player with a track playing and its seek position moved
- Window shape:
  portrait,
  3036 by 5397 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-player-portrait-light.png`,
  389348 bytes
- AVIF:
  132983 bytes,
  SSIMULACRA 2 85.10 at `q88 s6 444 ssim`

### `desktop-search-portrait-light.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Window shape:
  portrait,
  3036 by 5397 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-search-portrait-light.png`,
  346957 bytes
- AVIF:
  119625 bytes,
  SSIMULACRA 2 85.08 at `q88 s6 444 ssim`

### `desktop-player-portrait-dark.avif`

- View:
  the player with a track playing and its seek position moved
- Window shape:
  portrait,
  3036 by 5397 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-player-portrait-dark.png`,
  386902 bytes
- AVIF:
  85425 bytes,
  SSIMULACRA 2 86.49 at `q60 s6 420 ssim`

### `desktop-search-portrait-dark.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Window shape:
  portrait,
  3036 by 5397 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-search-portrait-dark.png`,
  347434 bytes
- AVIF:
  76017 bytes,
  SSIMULACRA 2 85.67 at `q60 s6 420 ssim`

### `desktop-player-smallest-light.avif`

- View:
  the player with a track playing and its seek position moved
- Window shape:
  smallest,
  1080 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-player-smallest-light.png`,
  152372 bytes
- AVIF:
  22606 bytes,
  SSIMULACRA 2 85.55 at `q50 s6 444 ssim`

### `desktop-search-smallest-light.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Window shape:
  smallest,
  1080 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-search-smallest-light.png`,
  105036 bytes
- AVIF:
  13941 bytes,
  SSIMULACRA 2 85.08 at `q50 s6 444 ssim`

### `desktop-player-smallest-dark.avif`

- View:
  the player with a track playing and its seek position moved
- Window shape:
  smallest,
  1080 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-player-smallest-dark.png`,
  152634 bytes
- AVIF:
  25319 bytes,
  SSIMULACRA 2 86.13 at `q60 s6 422 ssim`

### `desktop-search-smallest-dark.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Window shape:
  smallest,
  1080 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-search-smallest-dark.png`,
  106899 bytes
- AVIF:
  14869 bytes,
  SSIMULACRA 2 85.46 at `q50 s6 444 ssim`

### `desktop-library-two-pane-light-2563EB.avif`

- View:
  the two-pane library with a track playing,
  its rows carrying their lengths and true peaks
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #2563EB,
  place 2 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-library-two-pane-light-2563EB.png`,
  302039 bytes
- AVIF:
  71586 bytes,
  SSIMULACRA 2 85.34 at `q60 s6 444 ssim`

### `desktop-library-two-pane-light-0F766E.avif`

- View:
  the two-pane library with a track playing,
  its rows carrying their lengths and true peaks
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #0F766E,
  place 3 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-library-two-pane-light-0F766E.png`,
  300080 bytes
- AVIF:
  83054 bytes,
  SSIMULACRA 2 85.85 at `q70 s6 444 ssim`

### `desktop-template-none-two-pane-light.avif`

- View:
  the template editor over a library of loose files only,
  where the example track sits in no folder (D137)
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-template-none-two-pane-light.png`,
  356982 bytes
- AVIF:
  51094 bytes,
  SSIMULACRA 2 85.34939364 at `q50 s6 444 ssim`

### `desktop-template-none-two-pane-dark.avif`

- View:
  the template editor over a library of loose files only,
  where the example track sits in no folder (D137)
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-template-none-two-pane-dark.png`,
  362023 bytes
- AVIF:
  60093 bytes,
  SSIMULACRA 2 88.29170106 at `q60 s6 444 ssim`

### `desktop-trash-two-pane-dark.avif`

- View:
  the Undo message after the playing track's file was moved to the trash,
  with its row gone
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-trash-two-pane-dark.png`,
  283345 bytes
- AVIF:
  70595 bytes,
  SSIMULACRA 2 87.23 at `q60 s6 420 iq`

### `desktop-trash-two-pane-light.avif`

- View:
  the Undo message after the playing track's file was moved to the trash,
  with its row gone
- Window shape:
  two-pane,
  3036 by 2400 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  1012 CSS px,
  the README column,
  which the image fills without a width attribute
- PNG capture:
  `desktop-trash-two-pane-light.png`,
  264145 bytes
- AVIF:
  63897 bytes,
  SSIMULACRA 2 85.51 at `q60 s6 444 ssim`

## The Android images

### `android-library-fold-cover-light.avif`

- View:
  the cover library with a track playing,
  its rows carrying their lengths and true peaks
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-library-fold-cover-light.png`,
  152076 bytes
- AVIF:
  23800 bytes,
  SSIMULACRA 2 85.15 at `q50 s6 444 ssim`

### `android-menu-fold-cover-light.avif`

- View:
  the row menu of the playing track,
  opened by holding its row,
  with the six actions and their access keys
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-menu-fold-cover-light.png`,
  144873 bytes
- AVIF:
  26930 bytes,
  SSIMULACRA 2 85.61 at `q60 s6 422 ssim`

### `android-folders-fold-cover-light.avif`

- View:
  the folder picker of the cover layout,
  open over the track list
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-folders-fold-cover-light.png`,
  109347 bytes
- AVIF:
  17742 bytes,
  SSIMULACRA 2 85.46 at `q50 s6 444 ssim`

### `android-search-fold-cover-light.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-cover-light.png`,
  82493 bytes
- AVIF:
  18324 bytes,
  SSIMULACRA 2 85.41 at `q60 s6 420 ssim`

### `android-settings-fold-cover-light.avif`

- View:
  the Settings list with templates,
  playback,
  appearance,
  memory and licenses
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-settings-fold-cover-light.png`,
  149716 bytes
- AVIF:
  22788 bytes,
  SSIMULACRA 2 85.32 at `q50 s6 444 ssim`

### `android-licenses-fold-cover-light.avif`

- View:
  the notices opened from Settings,
  beside the list when both panes fit
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-licenses-fold-cover-light.png`,
  309212 bytes
- AVIF:
  68201 bytes,
  SSIMULACRA 2 87.63 at `q50 s6 420 ssim`

### `android-permissions-fold-cover-light.avif`

- View:
  the Permissions page of Settings with Music on this device and Notifications and their allowed or not allowed states
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture and AVIF:
  not taken yet;
  the next round's capture and AVIF search fill these numbers

### `android-details-fold-cover-light.avif`

- View:
  the File details dialog with the filename,
  folder,
  size,
  duration,
  sample rate,
  channels and true peak
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-details-fold-cover-light.png`,
  118707 bytes
- AVIF:
  19196 bytes,
  SSIMULACRA 2 86.68 at `q60 s6 420 ssim`

### `android-paused-fold-cover-light.avif`

- View:
  the deck paused,
  its centre control reading Play,
  with the playing track still selected
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-paused-fold-cover-light.png`,
  151686 bytes
- AVIF:
  23453 bytes,
  SSIMULACRA 2 85.49 at `q50 s6 444 ssim`

### `android-search-none-fold-cover-light.avif`

- View:
  the Search page over a query that matches nothing,
  with the page's own no-match headline
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-none-fold-cover-light.png`,
  32052 bytes
- AVIF:
  4373 bytes,
  SSIMULACRA 2 85.23 at `q40 s6 420 ssim`

### `android-wrapped-fold-cover-light.avif`

- View:
  the cover deck sharing two lines between a long folder and a long title
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-wrapped-fold-cover-light.png`,
  117443 bytes
- AVIF:
  23523 bytes,
  SSIMULACRA 2 86.51 at `q60 s6 420 ssim`

### `android-library-fold-cover-dark.avif`

- View:
  the cover library with a track playing,
  its rows carrying their lengths and true peaks
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-library-fold-cover-dark.png`,
  153662 bytes
- AVIF:
  27842 bytes,
  SSIMULACRA 2 85.23 at `q60 s6 444 ssim`

### `android-menu-fold-cover-dark.avif`

- View:
  the row menu of the playing track,
  opened by holding its row,
  with the six actions and their access keys
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-menu-fold-cover-dark.png`,
  145359 bytes
- AVIF:
  29353 bytes,
  SSIMULACRA 2 85.22 at `q70 s6 420 ssim`

### `android-folders-fold-cover-dark.avif`

- View:
  the folder picker of the cover layout,
  open over the track list
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-folders-fold-cover-dark.png`,
  110076 bytes
- AVIF:
  19657 bytes,
  SSIMULACRA 2 85.10 at `q60 s6 420 ssim`

### `android-search-fold-cover-dark.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-cover-dark.png`,
  85461 bytes
- AVIF:
  19470 bytes,
  SSIMULACRA 2 87.84 at `q60 s6 420 iq`

### `android-settings-fold-cover-dark.avif`

- View:
  the Settings list with templates,
  playback,
  appearance,
  memory and licenses
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-settings-fold-cover-dark.png`,
  156111 bytes
- AVIF:
  27991 bytes,
  SSIMULACRA 2 85.12 at `q60 s6 422 ssim`

### `android-licenses-fold-cover-dark.avif`

- View:
  the notices opened from Settings,
  beside the list when both panes fit
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-licenses-fold-cover-dark.png`,
  307902 bytes
- AVIF:
  82124 bytes,
  SSIMULACRA 2 87.15 at `q60 s6 444 ssim`

### `android-permissions-fold-cover-dark.avif`

- View:
  the Permissions page of Settings with Music on this device and Notifications and their allowed or not allowed states
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture and AVIF:
  not taken yet;
  the next round's capture and AVIF search fill these numbers

### `android-details-fold-cover-dark.avif`

- View:
  the File details dialog with the filename,
  folder,
  size,
  duration,
  sample rate,
  channels and true peak
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-details-fold-cover-dark.png`,
  119602 bytes
- AVIF:
  19196 bytes,
  SSIMULACRA 2 87.08 at `q60 s6 420 ssim`

### `android-paused-fold-cover-dark.avif`

- View:
  the deck paused,
  its centre control reading Play,
  with the playing track still selected
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-paused-fold-cover-dark.png`,
  153164 bytes
- AVIF:
  26872 bytes,
  SSIMULACRA 2 85.17 at `q60 s6 422 ssim`

### `android-search-none-fold-cover-dark.avif`

- View:
  the Search page over a query that matches nothing,
  with the page's own no-match headline
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-none-fold-cover-dark.png`,
  33286 bytes
- AVIF:
  4629 bytes,
  SSIMULACRA 2 85.61 at `q40 s6 420 ssim`

### `android-wrapped-fold-cover-dark.avif`

- View:
  the cover deck sharing two lines between a long folder and a long title
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-wrapped-fold-cover-dark.png`,
  118177 bytes
- AVIF:
  24095 bytes,
  SSIMULACRA 2 85.48 at `q60 s6 420 ssim`

### `android-player-fold-inner-light.avif`

- View:
  the playing library and its deck,
  with the seek position moved
- Setup:
  fold-inner,
  2076 by 2152 pixels
- Colour scheme:
  light
- Crop:
  `2076x1938+0+136`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-fold-inner-light.png`,
  225393 bytes
- AVIF:
  34931 bytes,
  SSIMULACRA 2 85.99 at `q60 s6 422 ssim`

### `android-search-fold-inner-light.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Setup:
  fold-inner,
  2076 by 2152 pixels
- Colour scheme:
  light
- Crop:
  `2076x1938+0+136`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-inner-light.png`,
  176617 bytes
- AVIF:
  27841 bytes,
  SSIMULACRA 2 85.64 at `q60 s6 422 ssim`

### `android-licenses-fold-inner-light.avif`

- View:
  the notices opened from Settings,
  beside the list when both panes fit
- Setup:
  fold-inner,
  2076 by 2152 pixels
- Colour scheme:
  light
- Crop:
  `2076x1938+0+136`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-licenses-fold-inner-light.png`,
  408166 bytes
- AVIF:
  66846 bytes,
  SSIMULACRA 2 85.43 at `q50 s6 422 ssim`

### `android-player-phone-360-light.avif`

- View:
  the playing library and its deck,
  with the seek position moved
- Setup:
  phone-360,
  1080 by 1920 pixels
- Colour scheme:
  light
- Crop:
  `1080x1776+0+72`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-phone-360-light.png`,
  122030 bytes
- AVIF:
  21850 bytes,
  SSIMULACRA 2 85.89 at `q50 s6 444 ssim`

### `android-search-phone-360-light.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Setup:
  phone-360,
  1080 by 1920 pixels
- Colour scheme:
  light
- Crop:
  `1080x1776+0+72`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-phone-360-light.png`,
  92181 bytes
- AVIF:
  12306 bytes,
  SSIMULACRA 2 85.46 at `q50 s6 444 ssim`

### `android-player-phone-360-dark.avif`

- View:
  the playing library and its deck,
  with the seek position moved
- Setup:
  phone-360,
  1080 by 1920 pixels
- Colour scheme:
  dark
- Crop:
  `1080x1776+0+72`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-phone-360-dark.png`,
  115629 bytes
- AVIF:
  24265 bytes,
  SSIMULACRA 2 85.80 at `q60 s6 422 ssim`

### `android-search-phone-360-dark.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Setup:
  phone-360,
  1080 by 1920 pixels
- Colour scheme:
  dark
- Crop:
  `1080x1776+0+72`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-phone-360-dark.png`,
  95947 bytes
- AVIF:
  12689 bytes,
  SSIMULACRA 2 85.10 at `q50 s6 444 ssim`

### `android-notification-fold-cover-dark.avif`

- View:
  the media notification the platform draws from the app's media session,
  cropped to the app's own card
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1002x430+39+583`,
  the rectangle the platform draws the app's media card in
- README width:
  334 CSS px,
  which the README gives the image as its width attribute,
  because 1002 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-notification-fold-cover-dark.png`,
  19472 bytes
- AVIF:
  3719 bytes,
  SSIMULACRA 2 88.09 at `q50 s6 420 ssim`

### `android-lock-screen-fold-cover-dark.avif`

- View:
  the lock screen's media card,
  drawn from the same session and cropped to the app's own card
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1002x430+39+474`,
  the rectangle the platform draws the app's media card in
- README width:
  334 CSS px,
  which the README gives the image as its width attribute,
  because 1002 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-lock-screen-fold-cover-dark.png`,
  23676 bytes
- AVIF:
  3391 bytes,
  SSIMULACRA 2 85.74 at `q40 s6 444 ssim`

### `android-trash-fold-cover-light.avif`

- View:
  the Undo message after the playing track's file was moved to the platform's trash
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-trash-fold-cover-light.png`,
  143169 bytes
- AVIF:
  21017 bytes,
  SSIMULACRA 2 85.16 at `q50 s6 444 ssim`

### `android-trash-fold-cover-dark.avif`

- View:
  the Undo message after the playing track's file was moved to the platform's trash
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-trash-fold-cover-dark.png`,
  148581 bytes
- AVIF:
  26253 bytes,
  SSIMULACRA 2 85.90 at `q60 s6 444 ssim`

### `android-template-none-fold-cover-light.avif`

- View:
  the template editor over a library of loose files only,
  where the example track sits in no folder (D137)
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-template-none-fold-cover-light.png`,
  123222 bytes
- AVIF:
  16770 bytes,
  SSIMULACRA 2 87.45 at `q50 s6 420 ssim`

### `android-template-none-fold-cover-dark.avif`

- View:
  the template editor over a library of loose files only,
  where the example track sits in no folder (D137)
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-template-none-fold-cover-dark.png`,
  123962 bytes
- AVIF:
  19560 bytes,
  SSIMULACRA 2 86.71 at `q60 s6 444 ssim`

### `android-player-fold-inner-dark.avif`

- View:
  the playing library and its deck,
  with the seek position moved
- Setup:
  fold-inner,
  2076 by 2152 pixels
- Colour scheme:
  dark
- Crop:
  `2076x1938+0+136`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-fold-inner-dark.png`,
  226607 bytes
- AVIF:
  36329 bytes,
  SSIMULACRA 2 85.59 at `q60 s6 422 ssim`

### `android-search-fold-inner-dark.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Setup:
  fold-inner,
  2076 by 2152 pixels
- Colour scheme:
  dark
- Crop:
  `2076x1938+0+136`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-inner-dark.png`,
  179854 bytes
- AVIF:
  28697 bytes,
  SSIMULACRA 2 85.93 at `q60 s6 422 ssim`

### `android-licenses-fold-inner-dark.avif`

- View:
  the notices opened from Settings,
  beside the list when both panes fit
- Setup:
  fold-inner,
  2076 by 2152 pixels
- Colour scheme:
  dark
- Crop:
  `2076x1938+0+136`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-licenses-fold-inner-dark.png`,
  412329 bytes
- AVIF:
  80095 bytes,
  SSIMULACRA 2 86.53 at `q60 s6 444 ssim`

### `android-player-fold-tabletop-light.avif`

- View:
  the playing library and its deck,
  with the seek position moved
- Setup:
  fold-tabletop,
  2152 by 2076 pixels
- Colour scheme:
  light
- Crop:
  `2152x1852+0+88`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  717 CSS px,
  which the README gives the image as its width attribute,
  because 2152 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-fold-tabletop-light.png`,
  216408 bytes
- AVIF:
  33044 bytes,
  SSIMULACRA 2 86.13 at `q60 s6 420 ssim`

### `android-search-fold-tabletop-light.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Setup:
  fold-tabletop,
  2152 by 2076 pixels
- Colour scheme:
  light
- Crop:
  `2152x1852+0+88`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  717 CSS px,
  which the README gives the image as its width attribute,
  because 2152 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-tabletop-light.png`,
  173658 bytes
- AVIF:
  24733 bytes,
  SSIMULACRA 2 85.23 at `q50 s6 444 ssim`

### `android-player-fold-tabletop-dark.avif`

- View:
  the playing library and its deck,
  with the seek position moved
- Setup:
  fold-tabletop,
  2152 by 2076 pixels
- Colour scheme:
  dark
- Crop:
  `2152x1852+0+88`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  717 CSS px,
  which the README gives the image as its width attribute,
  because 2152 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-fold-tabletop-dark.png`,
  218395 bytes
- AVIF:
  35351 bytes,
  SSIMULACRA 2 85.66 at `q60 s6 422 ssim`

### `android-search-fold-tabletop-dark.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Setup:
  fold-tabletop,
  2152 by 2076 pixels
- Colour scheme:
  dark
- Crop:
  `2152x1852+0+88`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  717 CSS px,
  which the README gives the image as its width attribute,
  because 2152 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-tabletop-dark.png`,
  176198 bytes
- AVIF:
  27556 bytes,
  SSIMULACRA 2 85.04 at `q60 s6 420 ssim`

### `android-mode-shuffle-folder-fold-cover-light.avif`

- View:
  the mode control with the Shuffle segment that carries the folder's name selected
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-mode-shuffle-folder-fold-cover-light.png`,
  153237 bytes
- AVIF:
  23539 bytes,
  SSIMULACRA 2 85.28 at `q50 s6 444 ssim`

### `android-mode-shuffle-folder-fold-cover-dark.avif`

- View:
  the mode control with the Shuffle segment that carries the folder's name selected
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-mode-shuffle-folder-fold-cover-dark.png`,
  154639 bytes
- AVIF:
  27054 bytes,
  SSIMULACRA 2 85.34 at `q60 s6 422 ssim`

### `android-notification-fold-cover-light.avif`

- View:
  the media notification the platform draws from the app's media session,
  cropped to the app's own card
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1002x430+39+583`,
  the rectangle the platform draws the app's media card in
- README width:
  334 CSS px,
  which the README gives the image as its width attribute,
  because 1002 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-notification-fold-cover-light.png`,
  20507 bytes
- AVIF:
  3654 bytes,
  SSIMULACRA 2 85.58 at `q40 s6 444 ssim`

### `android-lock-screen-fold-cover-light.avif`

- View:
  the lock screen's media card,
  drawn from the same session and cropped to the app's own card
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1002x430+39+474`,
  the rectangle the platform draws the app's media card in
- README width:
  334 CSS px,
  which the README gives the image as its width attribute,
  because 1002 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-lock-screen-fold-cover-light.png`,
  23725 bytes
- AVIF:
  3389 bytes,
  SSIMULACRA 2 85.80 at `q40 s6 444 ssim`

### `android-empty-fold-cover-light.avif`

- View:
  the first-run pane of a device whose music permission is refused
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-empty-fold-cover-light.png`,
  114353 bytes
- AVIF:
  20856 bytes,
  SSIMULACRA 2 85.03 at `q50 s6 420 iq`

### `android-empty-fold-cover-dark.avif`

- View:
  the first-run pane of a device whose music permission is refused
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-empty-fold-cover-dark.png`,
  114688 bytes
- AVIF:
  24129 bytes,
  SSIMULACRA 2 87.16 at `q60 s6 420 iq`

### `android-player-phone-landscape-light.avif`

- View:
  the playing library and its deck,
  with the seek position moved
- Setup:
  phone-landscape,
  1920 by 1080 pixels
- Colour scheme:
  light
- Crop:
  `1920x936+0+72`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-phone-landscape-light.png`,
  126921 bytes
- AVIF:
  19876 bytes,
  SSIMULACRA 2 85.59 at `q50 s6 444 ssim`

### `android-deck-button-phone-landscape-light.avif`

- View:
  the round button that stands for the deck in a short window and the playing track and mode in its quarters
- Setup:
  phone-landscape,
  1920 by 1080 pixels
- Colour scheme:
  light
- Crop:
  `1920x936+0+72`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture and AVIF:
  not taken yet;
  the next round's capture and AVIF search fill these numbers

### `android-search-phone-landscape-light.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Setup:
  phone-landscape,
  1920 by 1080 pixels
- Colour scheme:
  light
- Crop:
  `1920x936+0+72`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-phone-landscape-light.png`,
  93624 bytes
- AVIF:
  13991 bytes,
  SSIMULACRA 2 85.38 at `q50 s6 444 ssim`

### `android-player-phone-landscape-dark.avif`

- View:
  the playing library and its deck,
  with the seek position moved
- Setup:
  phone-landscape,
  1920 by 1080 pixels
- Colour scheme:
  dark
- Crop:
  `1920x936+0+72`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-phone-landscape-dark.png`,
  128653 bytes
- AVIF:
  23402 bytes,
  SSIMULACRA 2 85.05 at `q60 s6 422 ssim`

### `android-deck-button-phone-landscape-dark.avif`

- View:
  the round button that stands for the deck in a short window and the playing track and mode in its quarters
- Setup:
  phone-landscape,
  1920 by 1080 pixels
- Colour scheme:
  dark
- Crop:
  `1920x936+0+72`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture and AVIF:
  not taken yet;
  the next round's capture and AVIF search fill these numbers

### `android-search-phone-landscape-dark.avif`

- View:
  the Search page over a query that matches several invented titles and folders
- Setup:
  phone-landscape,
  1920 by 1080 pixels
- Colour scheme:
  dark
- Crop:
  `1920x936+0+72`,
  which removes the status bar,
  the display cutout and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-phone-landscape-dark.png`,
  95414 bytes
- AVIF:
  16283 bytes,
  SSIMULACRA 2 86.14 at `q60 s6 422 ssim`

## What the AVIF settings mean

The owner's rule of 2026-12-02 keeps,
for each image,
the settings of the smallest file that scores at least 85 in SSIMULACRA 2 against the PNG capture,
the bar the owner set on 2026-12-03T21:00:36-05:00.
The settings searched are `avifenc`'s quality,
speed,
chroma subsampling and codec tuning,
plus its lossless setting.
The search walks a quality ladder at one reference cell and stops at the first quality that holds the threshold;
it widens to the other speeds,
subsamplings and tunings only when a lossy setting qualified,
and it always measures the lossless setting as its fallback.

## What is not here
- The desktop title bar,
  the taskbar progress and the loading indicators,
  which the nested compositor does not draw or which do not last long enough for a stable frame (the owner's exclusion of 2026-12-02).
- A pressed or hovered control,
  which is a moment of one pointer or key press rather than a state a reader returns to.
- The Android system's own surfaces that an action opens:
  the trash confirmation sheet,
  the permission dialog and the on-screen keyboard.
  They belong to the platform rather than to the app,
  and the keyboard can carry a vendor's name,
  so the capture dismisses them before it shoots.
- The Android lock screen and notification shade as whole screens.
  The two captures crop to the media card the app feeds,
  which is the part of them the app draws.


### `desktop-round-button-short-light.avif`

- View:
  the short window with its round playback button closed
- Window shape:
  short,
  1110 by 1281 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  370 CSS px,
  which the README gives the image as its width attribute,
  because 1110 pixels cannot fill the column:
  the ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-round-button-short-light.png`,
  87199 bytes
- AVIF:
  19539 bytes,
  SSIMULACRA 2 86.67653258 at `q60 s6 444 ssim`

### `desktop-round-button-short-dark.avif`

- View:
  the short window with its round playback button closed
- Window shape:
  short,
  1110 by 1281 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  370 CSS px,
  which the README gives the image as its width attribute,
  because 1110 pixels cannot fill the column:
  the ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-round-button-short-dark.png`,
  81732 bytes
- AVIF:
  14373 bytes,
  SSIMULACRA 2 88.46126753 at `q60 s6 420 iq`

### `desktop-deck-open-short-light.avif`

- View:
  the short window with the deck open over the track list
- Window shape:
  short,
  1110 by 1281 pixels
- Colour scheme:
  light
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  370 CSS px,
  which the README gives the image as its width attribute,
  because 1110 pixels cannot fill the column:
  the ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-deck-open-short-light.png`,
  89034 bytes
- AVIF:
  14909 bytes,
  SSIMULACRA 2 87.65132894 at `q60 s6 444 ssim`

### `desktop-deck-open-short-dark.avif`

- View:
  the short window with the deck open over the track list
- Window shape:
  short,
  1110 by 1281 pixels
- Colour scheme:
  dark
- Accent:
  #4E5E8B (the gallery default),
  place 1 of the accent row
- README width:
  370 CSS px,
  which the README gives the image as its width attribute,
  because 1110 pixels cannot fill the column:
  the ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-deck-open-short-dark.png`,
  88857 bytes
- AVIF:
  17930 bytes,
  SSIMULACRA 2 89.04434175 at `q60 s6 420 iq`
