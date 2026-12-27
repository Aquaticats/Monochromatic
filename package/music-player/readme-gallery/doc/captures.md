# What the gallery captures

Unapproved and non-final.
Captured with the gallery at commit `b66500be8bf2` in the nested Wayland compositor (monochromatic-nested-wayland-session 0.7.1),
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

### two-pane-tall

1012 by 916 logical pixels,
captured at scale 3.

the two-pane window 116 px taller,
because the Volume row of D194 made the Settings list 116 px longer and the Permissions row the Settings pictures name otherwise leaves the window

## How the gallery is laid out

The owner's layout answer of 2026-12-02T22:19:09-05:00 shows every view in both colour schemes as two full-size images,
stacked,
and the narrow windows and phones side by side near true size;
the three accents (#4E5E8B,
#2563EB,
#0F766E) form an accent row.
The colour scheme of each image is in its name,
so a README `<picture>` can pick one scheme per reader.

Captured with the gallery at commit `a07c03073374` on an Android emulator (Android emulator version 37.3.10.0 (build_id 16970787) (CL:N/A)),
headful on the host GPU,
from a private copy-on-write copy of the owned Pixel 9 Pro Fold AVD and phone AVDs made from the installed system image,
the 360 dp Nexus 5 phone and the Pixel 8 phone in landscape.
Every Android image below was written by `pants --no-pantsd run //package/music-player/readme-gallery:capture.android`,
which pushes the invented library into the emulator,
rescans MediaStore,
drives the app over adb,
crops the status bar and the navigation bar away,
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

2400 by 1080 pixels on the phone emulator's primary display.

a usual-height phone:
the Pixel 8 device definition on the installed system image,
2400 by 1080 pixels at 420 dpi,
held sideways by the emulator's own `rotate` command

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
Playback including the Volume row,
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

the File details dialog with its ordered groups of tags and facts,
from the title through cover,
chapters and links

### details-scrolled

the File details dialog after scrolling down to its later groups of facts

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

### round-button

the short window with its round playback button closed

### deck-open

the short window with the deck open over the track list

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

### paused (Android)

the deck paused,
its centre control reading Play,
with the playing track still selected

### details (Android)

the File details dialog with its ordered groups of tags and facts,
from the title through cover,
chapters and links

### details-scrolled (Android)

the File details dialog after scrolling down to its later groups of facts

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
  153777 bytes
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
  155104 bytes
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
  199324 bytes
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
  137729 bytes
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
  159282 bytes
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
  199981 bytes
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
  137672 bytes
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
  160319 bytes
- AVIF:
  24234 bytes,
  SSIMULACRA 2 85.17 at `q50 s6 444 ssim`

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
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-round-button-short-light.png`,
  87570 bytes
- AVIF:
  the settings search has not run yet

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
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-deck-open-short-light.png`,
  87171 bytes
- AVIF:
  the settings search has not run yet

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
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-round-button-short-dark.png`,
  81493 bytes
- AVIF:
  the settings search has not run yet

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
  the compositor's ceiling scale cannot make it fill the column
- PNG capture:
  `desktop-deck-open-short-dark.png`,
  85942 bytes
- AVIF:
  the settings search has not run yet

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
  124404 bytes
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
  108349 bytes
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
  123342 bytes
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
  108966 bytes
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
  389348 bytes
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
  346952 bytes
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
  386902 bytes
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
  347518 bytes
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
  152372 bytes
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
  152634 bytes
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
  302039 bytes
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
  300080 bytes
- AVIF:
  82387 bytes,
  SSIMULACRA 2 85.74 at `q70 s6 444 ssim`

### `desktop-template-none-two-pane-tall-light.avif`

- View:
  the template editor over a library of loose files only,
  where the example track sits in no folder (D137)
- Window shape:
  two-pane-tall,
  3036 by 2748 pixels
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
  `desktop-template-none-two-pane-tall-light.png`,
  388374 bytes
- AVIF:
  57272 bytes,
  SSIMULACRA 2 85.10 at `q60 s6 420 ssim`

### `desktop-template-none-two-pane-tall-dark.avif`

- View:
  the template editor over a library of loose files only,
  where the example track sits in no folder (D137)
- Window shape:
  two-pane-tall,
  3036 by 2748 pixels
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
  `desktop-template-none-two-pane-tall-dark.png`,
  393952 bytes
- AVIF:
  63694 bytes,
  SSIMULACRA 2 86.82 at `q60 s6 444 ssim`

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
  283341 bytes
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
  283345 bytes
- AVIF:
  70921 bytes,
  SSIMULACRA 2 85.67 at `q60 s6 422 ssim`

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
  302544 bytes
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
  316723 bytes
- AVIF:
  48788 bytes,
  SSIMULACRA 2 85.69 at `q60 s6 422 ssim`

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
  307603 bytes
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
  235983 bytes
- AVIF:
  55755 bytes,
  SSIMULACRA 2 85.05 at `q60 s6 444 ssim`

### `desktop-settings-two-pane-tall-light.avif`

- View:
  the Settings list beside the template editor,
  with Templates,
  Playback including the Volume row,
  Appearance,
  Memory and About
- Window shape:
  two-pane-tall,
  3036 by 2748 pixels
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
  `desktop-settings-two-pane-tall-light.png`,
  376905 bytes
- AVIF:
  56354 bytes,
  SSIMULACRA 2 85.04 at `q60 s6 420 ssim`

### `desktop-text-size-two-pane-tall-light.avif`

- View:
  the Text size page of four size steppers and Reset beside the settings list
- Window shape:
  two-pane-tall,
  3036 by 2748 pixels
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
  `desktop-text-size-two-pane-tall-light.png`,
  322559 bytes
- AVIF:
  82300 bytes,
  SSIMULACRA 2 85.00 at `q60 s6 444 ssim`

### `desktop-memory-two-pane-tall-light.avif`

- View:
  the Memory for track levels page beside the settings list,
  with a chosen whole-MB limit and Reset to Automatic active
- Window shape:
  two-pane-tall,
  3036 by 2748 pixels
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
  `desktop-memory-two-pane-tall-light.png`,
  298878 bytes
- AVIF:
  81840 bytes,
  SSIMULACRA 2 85.37 at `q70 s6 422 ssim`

### `desktop-licenses-two-pane-tall-light.avif`

- View:
  the notices opened from Settings,
  beside the list when both panes fit
- Window shape:
  two-pane-tall,
  3036 by 2748 pixels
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
  `desktop-licenses-two-pane-tall-light.png`,
  902221 bytes
- AVIF:
  132886 bytes,
  SSIMULACRA 2 85.31 at `q60 s6 420 ssim`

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
  310002 bytes
- AVIF:
  74388 bytes,
  SSIMULACRA 2 85.64 at `q60 s6 444 ssim`

### `desktop-details-two-pane-light.avif`

- View:
  the File details dialog with its ordered groups of tags and facts,
  from the title through cover,
  chapters and links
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
  320162 bytes
- AVIF:
  53555 bytes,
  SSIMULACRA 2 85.08 at `q60 s6 420 ssim`

### `desktop-details-scrolled-two-pane-light.avif`

- View:
  the File details dialog after scrolling down to its later groups of facts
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
  `desktop-details-scrolled-two-pane-light.png`,
  379164 bytes
- AVIF:
  69757 bytes,
  SSIMULACRA 2 85.24 at `q60 s6 422 ssim`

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
  301388 bytes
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
  304270 bytes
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
  304477 bytes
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
  169178 bytes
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
  301950 bytes
- AVIF:
  69147 bytes,
  SSIMULACRA 2 85.10 at `q60 s6 422 ssim`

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
  266652 bytes
- AVIF:
  the settings search has not run yet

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
  302876 bytes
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
  317941 bytes
- AVIF:
  50566 bytes,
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
  308660 bytes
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
  238494 bytes
- AVIF:
  58512 bytes,
  SSIMULACRA 2 85.87 at `q60 s6 422 ssim`

### `desktop-settings-two-pane-tall-dark.avif`

- View:
  the Settings list beside the template editor,
  with Templates,
  Playback including the Volume row,
  Appearance,
  Memory and About
- Window shape:
  two-pane-tall,
  3036 by 2748 pixels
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
  `desktop-settings-two-pane-tall-dark.png`,
  382537 bytes
- AVIF:
  62620 bytes,
  SSIMULACRA 2 86.95 at `q60 s6 444 ssim`

### `desktop-text-size-two-pane-tall-dark.avif`

- View:
  the Text size page of four size steppers and Reset beside the settings list
- Window shape:
  two-pane-tall,
  3036 by 2748 pixels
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
  `desktop-text-size-two-pane-tall-dark.png`,
  326196 bytes
- AVIF:
  84890 bytes,
  SSIMULACRA 2 85.50 at `q60 s6 420 iq`

### `desktop-memory-two-pane-tall-dark.avif`

- View:
  the Memory for track levels page beside the settings list,
  with a chosen whole-MB limit and Reset to Automatic active
- Window shape:
  two-pane-tall,
  3036 by 2748 pixels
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
  `desktop-memory-two-pane-tall-dark.png`,
  302646 bytes
- AVIF:
  74285 bytes,
  SSIMULACRA 2 86.05 at `q60 s6 420 iq`

### `desktop-licenses-two-pane-tall-dark.avif`

- View:
  the notices opened from Settings,
  beside the list when both panes fit
- Window shape:
  two-pane-tall,
  3036 by 2748 pixels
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
  `desktop-licenses-two-pane-tall-dark.png`,
  913658 bytes
- AVIF:
  144989 bytes,
  SSIMULACRA 2 86.13 at `q60 s6 444 ssim`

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
  311014 bytes
- AVIF:
  76641 bytes,
  SSIMULACRA 2 86.32 at `q60 s6 420 iq`

### `desktop-details-two-pane-dark.avif`

- View:
  the File details dialog with its ordered groups of tags and facts,
  from the title through cover,
  chapters and links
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
  322407 bytes
- AVIF:
  52811 bytes,
  SSIMULACRA 2 85.05 at `q50 s6 444 ssim`

### `desktop-details-scrolled-two-pane-dark.avif`

- View:
  the File details dialog after scrolling down to its later groups of facts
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
  `desktop-details-scrolled-two-pane-dark.png`,
  382764 bytes
- AVIF:
  72393 bytes,
  SSIMULACRA 2 86.26 at `q60 s6 422 ssim`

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
  303156 bytes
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
  305206 bytes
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
  305789 bytes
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
  169816 bytes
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
  303329 bytes
- AVIF:
  73012 bytes,
  SSIMULACRA 2 86.88 at `q60 s6 420 iq`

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
  258115 bytes
- AVIF:
  the settings search has not run yet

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
  which removes the status bar and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-fold-inner-light.png`,
  132450 bytes
- AVIF:
  32158 bytes,
  SSIMULACRA 2 85.07 at `q60 s6 420 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-inner-light.png`,
  178083 bytes
- AVIF:
  27970 bytes,
  SSIMULACRA 2 85.43 at `q60 s6 422 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-licenses-fold-inner-light.png`,
  398548 bytes
- AVIF:
  68186 bytes,
  SSIMULACRA 2 86.02 at `q50 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-fold-inner-dark.png`,
  133667 bytes
- AVIF:
  33876 bytes,
  SSIMULACRA 2 85.39 at `q60 s6 420 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-inner-dark.png`,
  180984 bytes
- AVIF:
  29138 bytes,
  SSIMULACRA 2 86.06 at `q60 s6 422 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  692 CSS px,
  which the README gives the image as its width attribute,
  because 2076 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-licenses-fold-inner-dark.png`,
  402893 bytes
- AVIF:
  79994 bytes,
  SSIMULACRA 2 86.16 at `q60 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  717 CSS px,
  which the README gives the image as its width attribute,
  because 2152 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-fold-tabletop-light.png`,
  129695 bytes
- AVIF:
  30892 bytes,
  SSIMULACRA 2 85.34 at `q60 s6 420 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  717 CSS px,
  which the README gives the image as its width attribute,
  because 2152 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-tabletop-light.png`,
  175458 bytes
- AVIF:
  25073 bytes,
  SSIMULACRA 2 85.08 at `q50 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  717 CSS px,
  which the README gives the image as its width attribute,
  because 2152 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-fold-tabletop-dark.png`,
  130981 bytes
- AVIF:
  32814 bytes,
  SSIMULACRA 2 85.63 at `q60 s6 422 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  717 CSS px,
  which the README gives the image as its width attribute,
  because 2152 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-tabletop-dark.png`,
  178281 bytes
- AVIF:
  28954 bytes,
  SSIMULACRA 2 85.66 at `q60 s6 422 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-phone-360-light.png`,
  114597 bytes
- AVIF:
  21006 bytes,
  SSIMULACRA 2 85.80 at `q50 s6 444 ssim`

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
  which removes the status bar and the navigation bar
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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-phone-360-dark.png`,
  115948 bytes
- AVIF:
  24453 bytes,
  SSIMULACRA 2 86.02 at `q60 s6 422 ssim`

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
  which removes the status bar and the navigation bar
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
  which removes the status bar and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-phone-landscape-light.png`,
  90753 bytes
- AVIF:
  15784 bytes,
  SSIMULACRA 2 85.39 at `q50 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-deck-opened-phone-landscape-light.png`,
  98905 bytes
- AVIF:
  22385 bytes,
  SSIMULACRA 2 86.07 at `q50 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-phone-landscape-light.png`,
  98364 bytes
- AVIF:
  16643 bytes,
  SSIMULACRA 2 86.23 at `q60 s6 420 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-player-phone-landscape-dark.png`,
  92435 bytes
- AVIF:
  18510 bytes,
  SSIMULACRA 2 86.16 at `q60 s6 422 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-deck-opened-phone-landscape-dark.png`,
  98990 bytes
- AVIF:
  25757 bytes,
  SSIMULACRA 2 85.74 at `q60 s6 422 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  640 CSS px,
  which the README gives the image as its width attribute,
  because 1920 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-phone-landscape-dark.png`,
  101336 bytes
- AVIF:
  17619 bytes,
  SSIMULACRA 2 85.97 at `q60 s6 422 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-library-fold-cover-light.png`,
  152121 bytes
- AVIF:
  23817 bytes,
  SSIMULACRA 2 85.37 at `q50 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-menu-fold-cover-light.png`,
  144824 bytes
- AVIF:
  26819 bytes,
  SSIMULACRA 2 85.68 at `q60 s6 422 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-folders-fold-cover-light.png`,
  108296 bytes
- AVIF:
  17639 bytes,
  SSIMULACRA 2 85.53 at `q50 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-cover-light.png`,
  82528 bytes
- AVIF:
  18344 bytes,
  SSIMULACRA 2 85.28 at `q60 s6 420 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-settings-fold-cover-light.png`,
  154519 bytes
- AVIF:
  26735 bytes,
  SSIMULACRA 2 85.02 at `q60 s6 420 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-licenses-fold-cover-light.png`,
  65520 bytes
- AVIF:
  68223 bytes,
  SSIMULACRA 2 87.97 at `q50 s6 420 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-permissions-fold-cover-light.png`,
  80689 bytes
- AVIF:
  the settings search has not run yet

### `android-details-fold-cover-light.avif`

- View:
  the File details dialog with its ordered groups of tags and facts,
  from the title through cover,
  chapters and links
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-details-fold-cover-light.png`,
  162595 bytes
- AVIF:
  27764 bytes,
  SSIMULACRA 2 85.31 at `q60 s6 420 ssim`

### `android-details-scrolled-fold-cover-light.avif`

- View:
  the File details dialog after scrolling down to its later groups of facts
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  light
- Crop:
  `1080x2213+0+152`,
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-details-scrolled-fold-cover-light.png`,
  183990 bytes
- AVIF:
  37378 bytes,
  SSIMULACRA 2 85.72 at `q60 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-paused-fold-cover-light.png`,
  152778 bytes
- AVIF:
  23308 bytes,
  SSIMULACRA 2 85.50 at `q50 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-none-fold-cover-light.png`,
  31988 bytes
- AVIF:
  4342 bytes,
  SSIMULACRA 2 85.36 at `q40 s6 420 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-wrapped-fold-cover-light.png`,
  116491 bytes
- AVIF:
  the settings search has not run yet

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-library-fold-cover-dark.png`,
  153747 bytes
- AVIF:
  26952 bytes,
  SSIMULACRA 2 85.04 at `q60 s6 422 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-menu-fold-cover-dark.png`,
  144939 bytes
- AVIF:
  27372 bytes,
  SSIMULACRA 2 86.75 at `q60 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-folders-fold-cover-dark.png`,
  108833 bytes
- AVIF:
  20242 bytes,
  SSIMULACRA 2 85.99 at `q60 s6 422 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-search-fold-cover-dark.png`,
  85505 bytes
- AVIF:
  19470 bytes,
  SSIMULACRA 2 87.84 at `q60 s6 420 iq`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-settings-fold-cover-dark.png`,
  160779 bytes
- AVIF:
  30414 bytes,
  SSIMULACRA 2 86.35 at `q60 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-licenses-fold-cover-dark.png`,
  64998 bytes
- AVIF:
  82072 bytes,
  SSIMULACRA 2 87.16 at `q60 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-permissions-fold-cover-dark.png`,
  82296 bytes
- AVIF:
  the settings search has not run yet

### `android-details-fold-cover-dark.avif`

- View:
  the File details dialog with its ordered groups of tags and facts,
  from the title through cover,
  chapters and links
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-details-fold-cover-dark.png`,
  161280 bytes
- AVIF:
  28329 bytes,
  SSIMULACRA 2 87.04 at `q60 s6 420 ssim`

### `android-details-scrolled-fold-cover-dark.avif`

- View:
  the File details dialog after scrolling down to its later groups of facts
- Setup:
  fold-cover,
  1080 by 2424 pixels
- Colour scheme:
  dark
- Crop:
  `1080x2213+0+152`,
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-details-scrolled-fold-cover-dark.png`,
  183197 bytes
- AVIF:
  37469 bytes,
  SSIMULACRA 2 85.76 at `q60 s6 420 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-paused-fold-cover-dark.png`,
  154444 bytes
- AVIF:
  27305 bytes,
  SSIMULACRA 2 86.76 at `q60 s6 444 ssim`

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
  which removes the status bar and the navigation bar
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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-wrapped-fold-cover-dark.png`,
  117204 bytes
- AVIF:
  the settings search has not run yet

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-mode-shuffle-folder-fold-cover-light.png`,
  153317 bytes
- AVIF:
  23432 bytes,
  SSIMULACRA 2 85.35 at `q50 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-mode-shuffle-folder-fold-cover-dark.png`,
  154793 bytes
- AVIF:
  27124 bytes,
  SSIMULACRA 2 85.14 at `q60 s6 422 ssim`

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
  20888 bytes
- AVIF:
  4275 bytes,
  SSIMULACRA 2 86.33 at `q50 s6 444 ssim`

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
  24210 bytes
- AVIF:
  3994 bytes,
  SSIMULACRA 2 86.02 at `q50 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-trash-fold-cover-light.png`,
  148940 bytes
- AVIF:
  21686 bytes,
  SSIMULACRA 2 85.25 at `q50 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-trash-fold-cover-dark.png`,
  148979 bytes
- AVIF:
  25841 bytes,
  SSIMULACRA 2 85.98 at `q60 s6 444 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-template-none-fold-cover-light.png`,
  121288 bytes
- AVIF:
  17055 bytes,
  SSIMULACRA 2 87.78 at `q50 s6 420 ssim`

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
  which removes the status bar and the navigation bar
- README width:
  360 CSS px,
  which the README gives the image as its width attribute,
  because 1080 pixels cannot fill the column:
  no Android display is 3036 pixels across
- PNG capture:
  `android-template-none-fold-cover-dark.png`,
  121995 bytes
- AVIF:
  19684 bytes,
  SSIMULACRA 2 86.46 at `q60 s6 444 ssim`
