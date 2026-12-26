# What the gallery captures

Unapproved and non-final.
Captured with the gallery at commit `3c6f542ed3ee` in the nested Wayland compositor (monochromatic-nested-wayland-session 0.6.3),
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

Captured with the gallery at commit `dab2191e545` on an Android emulator (Android emulator version 37.2.13.0 (build_id 16740729) (CL:N/A)),
headful on the host GPU,
from a private copy-on-write copy of the owned Pixel 9 Pro Fold AVD and a 360 dp phone AVD made from the installed system image.
Every Android image below was written by `pants --no-pantsd run //package/music-player/readme-gallery:capture.android`,
which pushes the invented library into the emulator,
rescans MediaStore,
drives the app over adb,
crops the status bar,
the display cutout and the navigation bar away,
and strips each capture.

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

the Settings list with its media library notice,
templates,
playback,
appearance,
memory and permissions

### permissions (Android)

the Permissions page of Settings with Music on this device and Notifications and their allowed or not allowed states

### licenses (Android)

the notices opened from Settings,
beside the list when both panes fit

### template-none (Android)

the template editor over a library of loose files only,
where the example track sits in no folder (D137)

### player (Android)

the playing library and its deck,
with the seek position moved

### deck-opened (Android)

the deck opened from the round button on the phone in landscape,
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
  298124 bytes
- AVIF:
  68793 bytes,
  SSIMULACRA 2 85.03 at `q60 s6 422 ssim`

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
  313388 bytes
- AVIF:
  48495 bytes,
  SSIMULACRA 2 85.62 at `q60 s6 422 ssim`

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
  304910 bytes
- AVIF:
  72641 bytes,
  SSIMULACRA 2 85.43 at `q60 s6 444 ssim`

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
  235679 bytes
- AVIF:
  55755 bytes,
  SSIMULACRA 2 85.05 at `q60 s6 444 ssim`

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
  305121 bytes
- AVIF:
  40974 bytes,
  SSIMULACRA 2 85.31 at `q50 s6 444 ssim`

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
  187582 bytes
- AVIF:
  35911 bytes,
  SSIMULACRA 2 85.54 at `q50 s6 422 ssim`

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
  306355 bytes
- AVIF:
  74388 bytes,
  SSIMULACRA 2 85.64 at `q60 s6 444 ssim`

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
  312206 bytes
- AVIF:
  76013 bytes,
  SSIMULACRA 2 85.21 at `q60 s6 444 ssim`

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
  300718 bytes
- AVIF:
  70875 bytes,
  SSIMULACRA 2 85.24 at `q60 s6 444 ssim`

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
  303273 bytes
- AVIF:
  70897 bytes,
  SSIMULACRA 2 85.29 at `q60 s6 444 ssim`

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
  302791 bytes
- AVIF:
  70810 bytes,
  SSIMULACRA 2 85.24 at `q60 s6 444 ssim`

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
  168919 bytes
- AVIF:
  38554 bytes,
  SSIMULACRA 2 85.45 at `q60 s6 444 ssim`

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
  301128 bytes
- AVIF:
  69147 bytes,
  SSIMULACRA 2 85.10 at `q60 s6 422 ssim`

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
  299075 bytes
- AVIF:
  72664 bytes,
  SSIMULACRA 2 86.86 at `q60 s6 420 iq`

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
  314779 bytes
- AVIF:
  50148 bytes,
  SSIMULACRA 2 86.30 at `q60 s6 422 ssim`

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
  305958 bytes
- AVIF:
  74963 bytes,
  SSIMULACRA 2 86.46 at `q60 s6 420 iq`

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
  238437 bytes
- AVIF:
  58512 bytes,
  SSIMULACRA 2 85.87 at `q60 s6 422 ssim`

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
  307252 bytes
- AVIF:
  45459 bytes,
  SSIMULACRA 2 85.47 at `q60 s6 422 ssim`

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
  189026 bytes
- AVIF:
  33752 bytes,
  SSIMULACRA 2 85.81 at `q50 s6 420 iq`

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
  307550 bytes
- AVIF:
  76641 bytes,
  SSIMULACRA 2 86.32 at `q60 s6 420 iq`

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
  313301 bytes
- AVIF:
  78291 bytes,
  SSIMULACRA 2 86.23 at `q60 s6 420 iq`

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
  301836 bytes
- AVIF:
  73497 bytes,
  SSIMULACRA 2 85.45 at `q60 s6 422 ssim`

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
  303945 bytes
- AVIF:
  73187 bytes,
  SSIMULACRA 2 85.39 at `q60 s6 422 ssim`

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
  303962 bytes
- AVIF:
  73356 bytes,
  SSIMULACRA 2 85.41 at `q60 s6 422 ssim`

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
  168834 bytes
- AVIF:
  39652 bytes,
  SSIMULACRA 2 86.28 at `q60 s6 420 ssim`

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
  301537 bytes
- AVIF:
  73012 bytes,
  SSIMULACRA 2 86.88 at `q60 s6 420 iq`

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
  162742 bytes
- AVIF:
  35105 bytes,
  SSIMULACRA 2 85.34 at `q60 s6 420 ssim`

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
  164152 bytes
- AVIF:
  30144 bytes,
  SSIMULACRA 2 85.58 at `q50 s6 444 ssim`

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
  198759 bytes
- AVIF:
  30861 bytes,
  SSIMULACRA 2 85.64 at `q50 s6 444 ssim`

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
  138705 bytes
- AVIF:
  22128 bytes,
  SSIMULACRA 2 85.54 at `q50 s6 444 ssim`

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
  161649 bytes
- AVIF:
  22599 bytes,
  SSIMULACRA 2 86.70 at `q50 s6 420 ssim`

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
  199465 bytes
- AVIF:
  34836 bytes,
  SSIMULACRA 2 85.85 at `q60 s6 422 ssim`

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
  138743 bytes
- AVIF:
  22796 bytes,
  SSIMULACRA 2 85.33 at `q50 s6 444 ssim`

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
  162773 bytes
- AVIF:
  24234 bytes,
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
  124291 bytes
- AVIF:
  26976 bytes,
  SSIMULACRA 2 85.99 at `q60 s6 420 ssim`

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
  108211 bytes
- AVIF:
  23438 bytes,
  SSIMULACRA 2 86.08 at `q60 s6 420 ssim`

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
  123237 bytes
- AVIF:
  28360 bytes,
  SSIMULACRA 2 87.68 at `q60 s6 420 ssim`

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
  108880 bytes
- AVIF:
  20981 bytes,
  SSIMULACRA 2 85.63 at `q50 s6 444 ssim`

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
  389728 bytes
- AVIF:
  132497 bytes,
  SSIMULACRA 2 85.16 at `q88 s6 444 ssim`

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
  347633 bytes
- AVIF:
  119371 bytes,
  SSIMULACRA 2 85.13 at `q88 s6 444 ssim`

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
  387447 bytes
- AVIF:
  85496 bytes,
  SSIMULACRA 2 86.72 at `q60 s6 420 ssim`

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
  348139 bytes
- AVIF:
  76306 bytes,
  SSIMULACRA 2 86.01 at `q60 s6 420 ssim`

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
  151788 bytes
- AVIF:
  22468 bytes,
  SSIMULACRA 2 85.44 at `q50 s6 444 ssim`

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
  152440 bytes
- AVIF:
  25378 bytes,
  SSIMULACRA 2 86.01 at `q60 s6 422 ssim`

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
  297863 bytes
- AVIF:
  70870 bytes,
  SSIMULACRA 2 85.33 at `q60 s6 444 ssim`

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
  295681 bytes
- AVIF:
  82387 bytes,
  SSIMULACRA 2 85.74 at `q70 s6 444 ssim`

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
  316587 bytes
- AVIF:
  42087 bytes,
  SSIMULACRA 2 85.35 at `q50 s6 444 ssim`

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
  318958 bytes
- AVIF:
  46696 bytes,
  SSIMULACRA 2 85.40 at `q60 s6 422 ssim`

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
  284985 bytes
- AVIF:
  69143 bytes,
  SSIMULACRA 2 85.44 at `q60 s6 444 ssim`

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
  285419 bytes
- AVIF:
  70921 bytes,
  SSIMULACRA 2 85.67 at `q60 s6 422 ssim`

## The Android images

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
  177960 bytes
- AVIF:
  34132 bytes,
  SSIMULACRA 2 85.33 at `q60 s6 420 ssim`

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
  144686 bytes
- AVIF:
  27818 bytes,
  SSIMULACRA 2 85.48 at `q60 s6 422 ssim`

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
  405087 bytes
- AVIF:
  67462 bytes,
  SSIMULACRA 2 85.35 at `q50 s6 420 ssim`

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
  227377 bytes
- AVIF:
  36295 bytes,
  SSIMULACRA 2 85.51 at `q60 s6 422 ssim`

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
  179914 bytes
- AVIF:
  28754 bytes,
  SSIMULACRA 2 85.96 at `q60 s6 422 ssim`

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
  406685 bytes
- AVIF:
  80381 bytes,
  SSIMULACRA 2 86.32 at `q60 s6 444 ssim`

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
  217490 bytes
- AVIF:
  33045 bytes,
  SSIMULACRA 2 85.96 at `q60 s6 420 ssim`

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
  173809 bytes
- AVIF:
  24747 bytes,
  SSIMULACRA 2 85.12 at `q50 s6 444 ssim`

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
  218992 bytes
- AVIF:
  35423 bytes,
  SSIMULACRA 2 85.64 at `q60 s6 422 ssim`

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
  176574 bytes
- AVIF:
  28326 bytes,
  SSIMULACRA 2 85.95 at `q60 s6 422 ssim`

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
  118894 bytes
- AVIF:
  20883 bytes,
  SSIMULACRA 2 85.93 at `q50 s6 444 ssim`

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
  92340 bytes
- AVIF:
  12311 bytes,
  SSIMULACRA 2 85.66 at `q50 s6 444 ssim`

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
  120482 bytes
- AVIF:
  23833 bytes,
  SSIMULACRA 2 85.90 at `q60 s6 422 ssim`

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
  96196 bytes
- AVIF:
  13677 bytes,
  SSIMULACRA 2 85.44 at `q60 s6 422 ssim`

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
  119153 bytes
- AVIF:
  16284 bytes,
  SSIMULACRA 2 85.26 at `q50 s6 444 ssim`

### `android-deck-opened-phone-landscape-light.avif`

- View:
  the deck opened from the round button on the phone in landscape,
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
  `android-deck-opened-phone-landscape-light.png`,
  98905 bytes
- AVIF:
  21109 bytes,
  SSIMULACRA 2 86.61 at `q60 s6 420 ssim`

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
  97611 bytes
- AVIF:
  11783 bytes,
  SSIMULACRA 2 85.23 at `q50 s6 444 ssim`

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
  114815 bytes
- AVIF:
  18768 bytes,
  SSIMULACRA 2 85.55 at `q60 s6 422 ssim`

### `android-deck-opened-phone-landscape-dark.avif`

- View:
  the deck opened from the round button on the phone in landscape,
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
  `android-deck-opened-phone-landscape-dark.png`,
  98990 bytes
- AVIF:
  22693 bytes,
  SSIMULACRA 2 85.98 at `q60 s6 444 ssim`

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
  94359 bytes
- AVIF:
  13455 bytes,
  SSIMULACRA 2 86.21 at `q60 s6 422 ssim`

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
  152710 bytes
- AVIF:
  23972 bytes,
  SSIMULACRA 2 85.32 at `q50 s6 444 ssim`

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
  146029 bytes
- AVIF:
  26966 bytes,
  SSIMULACRA 2 85.20 at `q60 s6 422 ssim`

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
  108661 bytes
- AVIF:
  17736 bytes,
  SSIMULACRA 2 85.28 at `q50 s6 444 ssim`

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
  82364 bytes
- AVIF:
  18312 bytes,
  SSIMULACRA 2 85.51 at `q60 s6 420 ssim`

### `android-settings-fold-cover-light.avif`

- View:
  the Settings list with its media library notice,
  templates,
  playback,
  appearance,
  memory and permissions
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
  120256 bytes
- AVIF:
  28625 bytes,
  SSIMULACRA 2 85.10 at `q60 s6 420 ssim`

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
  304762 bytes
- AVIF:
  58885 bytes,
  SSIMULACRA 2 86.39 at `q40 s6 420 ssim`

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
- PNG capture:
  `android-permissions-fold-cover-light.png`,
  80730 bytes
- AVIF:
  20793 bytes,
  SSIMULACRA 2 85.04 at `q50 s6 422 ssim`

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
  157873 bytes
- AVIF:
  24098 bytes,
  SSIMULACRA 2 85.81 at `q60 s6 420 ssim`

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
  152851 bytes
- AVIF:
  23940 bytes,
  SSIMULACRA 2 85.04 at `q50 s6 444 ssim`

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
  31986 bytes
- AVIF:
  4354 bytes,
  SSIMULACRA 2 85.33 at `q40 s6 420 ssim`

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
  117649 bytes
- AVIF:
  23675 bytes,
  SSIMULACRA 2 86.17 at `q60 s6 420 ssim`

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
  154456 bytes
- AVIF:
  27813 bytes,
  SSIMULACRA 2 85.26 at `q60 s6 444 ssim`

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
  146330 bytes
- AVIF:
  29406 bytes,
  SSIMULACRA 2 85.21 at `q70 s6 420 ssim`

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
  109373 bytes
- AVIF:
  19631 bytes,
  SSIMULACRA 2 85.16 at `q60 s6 420 ssim`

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
  85439 bytes
- AVIF:
  19434 bytes,
  SSIMULACRA 2 87.76 at `q60 s6 420 iq`

### `android-settings-fold-cover-dark.avif`

- View:
  the Settings list with its media library notice,
  templates,
  playback,
  appearance,
  memory and permissions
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
  166653 bytes
- AVIF:
  32812 bytes,
  SSIMULACRA 2 86.30 at `q60 s6 444 ssim`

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
  303995 bytes
- AVIF:
  74309 bytes,
  SSIMULACRA 2 86.86 at `q60 s6 444 ssim`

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
- PNG capture:
  `android-permissions-fold-cover-dark.png`,
  82326 bytes
- AVIF:
  22932 bytes,
  SSIMULACRA 2 85.28 at `q50 s6 444 ssim`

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
  159763 bytes
- AVIF:
  24256 bytes,
  SSIMULACRA 2 86.91 at `q60 s6 420 ssim`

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
  154759 bytes
- AVIF:
  27794 bytes,
  SSIMULACRA 2 85.25 at `q60 s6 444 ssim`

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
  33333 bytes
- AVIF:
  4636 bytes,
  SSIMULACRA 2 85.49 at `q40 s6 420 ssim`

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
  118694 bytes
- AVIF:
  24897 bytes,
  SSIMULACRA 2 87.03 at `q60 s6 422 ssim`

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
  154695 bytes
- AVIF:
  24042 bytes,
  SSIMULACRA 2 85.36 at `q50 s6 444 ssim`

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
  117554 bytes
- AVIF:
  27990 bytes,
  SSIMULACRA 2 85.25 at `q60 s6 444 ssim`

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
  20642 bytes
- AVIF:
  3688 bytes,
  SSIMULACRA 2 85.99 at `q40 s6 444 ssim`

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
  23722 bytes
- AVIF:
  3448 bytes,
  SSIMULACRA 2 86.18 at `q40 s6 444 ssim`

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
  149418 bytes
- AVIF:
  25068 bytes,
  SSIMULACRA 2 85.44 at `q60 s6 420 ssim`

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
  148968 bytes
- AVIF:
  26180 bytes,
  SSIMULACRA 2 85.92 at `q60 s6 444 ssim`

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
  123073 bytes
- AVIF:
  16781 bytes,
  SSIMULACRA 2 87.71 at `q50 s6 420 ssim`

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
  124044 bytes
- AVIF:
  19536 bytes,
  SSIMULACRA 2 86.73 at `q60 s6 444 ssim`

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
