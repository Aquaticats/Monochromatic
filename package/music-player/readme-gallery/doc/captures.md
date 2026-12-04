# What the gallery captures

Unapproved and non-final.
Captured from the release build of commit `30bbc7c0723c` in the nested Wayland compositor (monochromatic-nested-wayland-session 0.6.3), headless, with a private appearance portal and a private PipeWire null sink.
Every desktop image below was written by `mise run //package/music-player/readme-gallery:capture:desktop`, which builds the invented library, drives the app, strips each screenshot, and searches the AVIF settings of each capture.

## The window shapes

### two-pane

1012 by 800 logical pixels, captured at scale 3.

the standard two-pane window of the first gallery, widened from 1000 to the README column so the compositor's ceiling scale 3 reaches the 3036 pixels the column needs

### narrow

443 by 900 logical pixels, captured at scale 3.

the narrow window of the first gallery, 443 by 900; no scale can widen it to the column, so the README shows it at a third of its pixel width

### ultrawide

3440 by 1440 logical pixels, captured at scale 1.

the owner's ultrawide monitor, 3440 by 1440, which already holds more than three pixels per column pixel at scale 1

### portrait

1440 by 2560 logical pixels, captured at scale 2.1083333333333334.

the owner's portrait monitor, 1440 by 2560, captured at the smallest scale that fills the column's pixels

### smallest

360 by 800 logical pixels, captured at scale 3.

the smallest window the app allows, whose `min-width` is 360 px in `desktop-app/ui/app_window.slint`; the app sets no smallest height, and 800 shows the deck and the first rows

## How the gallery is laid out

The owner's layout answer of 2026-12-02T22:19:09-05:00 shows every view in both colour schemes as two full-size images, stacked, and the narrow windows and phones side by side near true size; the three accents (#4E5E8B, #2563EB, #0F766E) form an accent row.
The colour scheme of each image is in its name, so a README `<picture>` can pick one scheme per reader.

Captured from the debug build of commit `30bbc7c0723c` on an Android emulator (Android emulator version 37.2.13.0 (build_id 16740729) (CL:N/A)), headful on the host GPU, from a private copy-on-write copy of the owned Pixel 9 Pro Fold AVD and a 360 dp phone AVD made from the installed system image.
Every Android image below was written by `mise run //package/music-player/readme-gallery:capture:android`, which pushes the invented library into the emulator, rescans MediaStore, drives the app over adb, crops the status bar, the display cutout and the navigation bar away, and strips each capture.

## The Android setups

### fold-cover

1080 by 2424 pixels on the fold emulator's cover display.

the cover display of the Fold, the phone-shaped layout: the main Android device, which shows every view the gallery has, as the owner asked for on 2026-12-02T20:39-05:00 ("how it works on foldables")

### fold-inner

2076 by 2152 pixels on the fold emulator's inner display.

the Fold opened on its inner display, where the app shows its two panes side by side

### phone-360

1080 by 1920 pixels on the phone emulator's primary display.

a 360 dp phone: the Nexus 5 device definition on the installed system image, which is the narrowest Android width the owner named ("small Androids")

### phone-landscape

1920 by 1080 pixels on the phone emulator's primary display.

the same 360 dp phone in landscape, by the emulator's own `rotate` command

### fold-tabletop

2152 by 2076 pixels on the fold emulator's inner display.

the Fold half-opened in tabletop posture (`adb emu posture 2`), where E3 keeps every row's text off the hinge band, so the frame is E3's own visual check

## The views

### library

the two-pane library with a track playing, its rows carrying their lengths and true peaks

### search

the Search page over a query that matches several invented titles and folders

### settings

the Settings page, with its templates, the Auto-play on select switch and the Text size group

### menu

the track menu opened from the keyboard

### hints

the key hint badges, held visible with Ctrl down

### empty

the first-run pane of a library that holds nothing

### player

the player with a track playing and its seek position moved

### folders

the folder picker of the narrow window, open over the track list

### template-none

the template editor over a library of loose files only, where the example track sits in no folder (D137)

### library (Android)

the cover library with a track playing, its rows carrying their lengths and true peaks

### menu (Android)

the row menu of the playing track, opened by holding its row, with the six actions and their access keys

### folders (Android)

the folder picker of the cover layout, open over the track list

### search (Android)

the Search page over a query that matches several invented titles and folders

### settings (Android)

the Settings page, with its templates, the Auto-play on select switch and the Licenses row

### template-none (Android)

the template editor over a library of loose files only, where the example track sits in no folder (D137)

### empty (Android)

the first-run pane of a device whose music permission is refused

### player (Android)

the playing library and its deck, with the seek position moved

## The desktop images

### `desktop-library-two-pane-light.avif`

- View: the two-pane library with a track playing, its rows carrying their lengths and true peaks
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-library-two-pane-light.png`, 298124 bytes
- AVIF: 571772 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-menu-two-pane-light.avif`

- View: the track menu opened from the keyboard
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-menu-two-pane-light.png`, 313388 bytes
- AVIF: 319928 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-hints-two-pane-light.avif`

- View: the key hint badges, held visible with Ctrl down
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-hints-two-pane-light.png`, 304910 bytes
- AVIF: 585530 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-search-two-pane-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-two-pane-light.png`, 235679 bytes
- AVIF: 437465 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-settings-two-pane-light.avif`

- View: the Settings page, with its templates, the Auto-play on select switch and the Text size group
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-settings-two-pane-light.png`, 305121 bytes
- AVIF: 284406 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-library-two-pane-dark.avif`

- View: the two-pane library with a track playing, its rows carrying their lengths and true peaks
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-library-two-pane-dark.png`, 299075 bytes
- AVIF: 95149 bytes, SSIMULACRA 2 90.45 at `q80 s6 422 ssim`

### `desktop-menu-two-pane-dark.avif`

- View: the track menu opened from the keyboard
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-menu-two-pane-dark.png`, 314779 bytes
- AVIF: 63515 bytes, SSIMULACRA 2 90.17 at `q80 s6 422 ssim`

### `desktop-hints-two-pane-dark.avif`

- View: the key hint badges, held visible with Ctrl down
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-hints-two-pane-dark.png`, 305958 bytes
- AVIF: 100990 bytes, SSIMULACRA 2 90.73 at `q80 s6 444 ssim`

### `desktop-search-two-pane-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-two-pane-dark.png`, 238437 bytes
- AVIF: 76981 bytes, SSIMULACRA 2 90.31 at `q80 s6 422 ssim`

### `desktop-settings-two-pane-dark.avif`

- View: the Settings page, with its templates, the Auto-play on select switch and the Text size group
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-settings-two-pane-dark.png`, 307252 bytes
- AVIF: 50846 bytes, SSIMULACRA 2 90.10 at `q70 s6 444 ssim`

### `desktop-empty-two-pane-light.avif`

- View: the first-run pane of a library that holds nothing
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-empty-two-pane-light.png`, 162742 bytes
- AVIF: 303570 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-empty-two-pane-dark.avif`

- View: the first-run pane of a library that holds nothing
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-empty-two-pane-dark.png`, 164152 bytes
- AVIF: 43670 bytes, SSIMULACRA 2 90.29 at `q70 s6 444 ssim`

### `desktop-player-narrow-light.avif`

- View: the player with a track playing and its seek position moved
- Window shape: narrow, 1329 by 2700 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 443 CSS px, which the README gives the image as its width attribute, because 1329 pixels cannot fill the column: the compositor's ceiling scale cannot make it fill the column
- PNG capture: `desktop-player-narrow-light.png`, 198759 bytes
- AVIF: 225237 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-search-narrow-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: narrow, 1329 by 2700 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 443 CSS px, which the README gives the image as its width attribute, because 1329 pixels cannot fill the column: the compositor's ceiling scale cannot make it fill the column
- PNG capture: `desktop-search-narrow-light.png`, 109432 bytes
- AVIF: 193431 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-folders-narrow-light.avif`

- View: the folder picker of the narrow window, open over the track list
- Window shape: narrow, 1329 by 2700 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 443 CSS px, which the README gives the image as its width attribute, because 1329 pixels cannot fill the column: the compositor's ceiling scale cannot make it fill the column
- PNG capture: `desktop-folders-narrow-light.png`, 138705 bytes
- AVIF: 154007 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-player-narrow-dark.avif`

- View: the player with a track playing and its seek position moved
- Window shape: narrow, 1329 by 2700 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 443 CSS px, which the README gives the image as its width attribute, because 1329 pixels cannot fill the column: the compositor's ceiling scale cannot make it fill the column
- PNG capture: `desktop-player-narrow-dark.png`, 199465 bytes
- AVIF: 44529 bytes, SSIMULACRA 2 90.42 at `q80 s6 444 ssim`

### `desktop-search-narrow-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: narrow, 1329 by 2700 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 443 CSS px, which the README gives the image as its width attribute, because 1329 pixels cannot fill the column: the compositor's ceiling scale cannot make it fill the column
- PNG capture: `desktop-search-narrow-dark.png`, 111732 bytes
- AVIF: 17192 bytes, SSIMULACRA 2 90.62 at `q70 s6 444 ssim`

### `desktop-folders-narrow-dark.avif`

- View: the folder picker of the narrow window, open over the track list
- Window shape: narrow, 1329 by 2700 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 443 CSS px, which the README gives the image as its width attribute, because 1329 pixels cannot fill the column: the compositor's ceiling scale cannot make it fill the column
- PNG capture: `desktop-folders-narrow-dark.png`, 138743 bytes
- AVIF: 30530 bytes, SSIMULACRA 2 90.65 at `q80 s6 422 ssim`

### `desktop-player-ultrawide-light.avif`

- View: the player with a track playing and its seek position moved
- Window shape: ultrawide, 3440 by 1440 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-player-ultrawide-light.png`, 124291 bytes
- AVIF: 204351 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-search-ultrawide-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: ultrawide, 3440 by 1440 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-ultrawide-light.png`, 108211 bytes
- AVIF: 171741 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-player-ultrawide-dark.avif`

- View: the player with a track playing and its seek position moved
- Window shape: ultrawide, 3440 by 1440 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-player-ultrawide-dark.png`, 123237 bytes
- AVIF: 35282 bytes, SSIMULACRA 2 90.76 at `q80 s6 420 ssim`

### `desktop-search-ultrawide-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: ultrawide, 3440 by 1440 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-ultrawide-dark.png`, 108880 bytes
- AVIF: 31172 bytes, SSIMULACRA 2 90.02 at `q80 s6 420 ssim`

### `desktop-player-portrait-light.avif`

- View: the player with a track playing and its seek position moved
- Window shape: portrait, 3036 by 5397 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-player-portrait-light.png`, 389728 bytes
- AVIF: 647252 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-search-portrait-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: portrait, 3036 by 5397 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-portrait-light.png`, 347672 bytes
- AVIF: 569208 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-player-portrait-dark.avif`

- View: the player with a track playing and its seek position moved
- Window shape: portrait, 3036 by 5397 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-player-portrait-dark.png`, 387447 bytes
- AVIF: 99909 bytes, SSIMULACRA 2 90.30 at `q70 s6 444 ssim`

### `desktop-search-portrait-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: portrait, 3036 by 5397 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-portrait-dark.png`, 348139 bytes
- AVIF: 89703 bytes, SSIMULACRA 2 90.14 at `q70 s6 444 ssim`

### `desktop-player-smallest-light.avif`

- View: the player with a track playing and its seek position moved
- Window shape: smallest, 1080 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: the compositor's ceiling scale cannot make it fill the column
- PNG capture: `desktop-player-smallest-light.png`, 151788 bytes
- AVIF: 162892 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-search-smallest-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: smallest, 1080 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: the compositor's ceiling scale cannot make it fill the column
- PNG capture: `desktop-search-smallest-light.png`, 105036 bytes
- AVIF: 93255 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-player-smallest-dark.avif`

- View: the player with a track playing and its seek position moved
- Window shape: smallest, 1080 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: the compositor's ceiling scale cannot make it fill the column
- PNG capture: `desktop-player-smallest-dark.png`, 152440 bytes
- AVIF: 32830 bytes, SSIMULACRA 2 90.48 at `q80 s6 444 ssim`

### `desktop-search-smallest-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: smallest, 1080 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: the compositor's ceiling scale cannot make it fill the column
- PNG capture: `desktop-search-smallest-dark.png`, 106899 bytes
- AVIF: 18027 bytes, SSIMULACRA 2 90.33 at `q70 s6 444 ssim`

### `desktop-library-two-pane-light-2563EB.avif`

- View: the two-pane library with a track playing, its rows carrying their lengths and true peaks
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #2563EB, place 2 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-library-two-pane-light-2563EB.png`, 297863 bytes
- AVIF: 570658 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-library-two-pane-light-0F766E.avif`

- View: the two-pane library with a track playing, its rows carrying their lengths and true peaks
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #0F766E, place 3 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-library-two-pane-light-0F766E.png`, 295681 bytes
- AVIF: 577450 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-template-none-two-pane-light.avif`

- View: the template editor over a library of loose files only, where the example track sits in no folder (D137)
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-template-none-two-pane-light.png`, 316587 bytes
- AVIF: 292935 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-template-none-two-pane-dark.avif`

- View: the template editor over a library of loose files only, where the example track sits in no folder (D137)
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-template-none-two-pane-dark.png`, 318958 bytes
- AVIF: 52270 bytes, SSIMULACRA 2 90.13 at `q70 s6 444 ssim`

## The Android images

### `android-library-fold-cover-light.avif`

- View: the cover library with a track playing, its rows carrying their lengths and true peaks
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: light
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-library-fold-cover-light.png`, 152078 bytes
- AVIF: 70008 bytes, SSIMULACRA 2 90.10 at `q98 s6 444 iq`

### `android-menu-fold-cover-light.avif`

- View: the row menu of the playing track, opened by holding its row, with the six actions and their access keys
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: light
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-menu-fold-cover-light.png`, 145269 bytes
- AVIF: 180202 bytes, SSIMULACRA 2 100.00 at `lossless`

### `android-folders-fold-cover-light.avif`

- View: the folder picker of the cover layout, open over the track list
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: light
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-folders-fold-cover-light.png`, 109567 bytes
- AVIF: 130277 bytes, SSIMULACRA 2 100.00 at `lossless`

### `android-search-fold-cover-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: light
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-search-fold-cover-light.png`, 82493 bytes
- AVIF: 148579 bytes, SSIMULACRA 2 100.00 at `lossless`

### `android-settings-fold-cover-light.avif`

- View: the Settings page, with its templates, the Auto-play on select switch and the Licenses row
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: light
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-settings-fold-cover-light.png`, 93696 bytes
- AVIF: 47669 bytes, SSIMULACRA 2 90.04 at `q94 s6 444 ssim`

### `android-library-fold-cover-dark.avif`

- View: the cover library with a track playing, its rows carrying their lengths and true peaks
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: dark
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-library-fold-cover-dark.png`, 152876 bytes
- AVIF: 34658 bytes, SSIMULACRA 2 90.11 at `q80 s6 422 ssim`

### `android-menu-fold-cover-dark.avif`

- View: the row menu of the playing track, opened by holding its row, with the six actions and their access keys
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: dark
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-menu-fold-cover-dark.png`, 154239 bytes
- AVIF: 34846 bytes, SSIMULACRA 2 90.07 at `q80 s6 422 ssim`

### `android-folders-fold-cover-dark.avif`

- View: the folder picker of the cover layout, open over the track list
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: dark
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-folders-fold-cover-dark.png`, 110215 bytes
- AVIF: 25491 bytes, SSIMULACRA 2 90.71 at `q80 s6 422 ssim`

### `android-search-fold-cover-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: dark
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-search-fold-cover-dark.png`, 85505 bytes
- AVIF: 23004 bytes, SSIMULACRA 2 90.26 at `q70 s6 444 ssim`

### `android-settings-fold-cover-dark.avif`

- View: the Settings page, with its templates, the Auto-play on select switch and the Licenses row
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: dark
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-settings-fold-cover-dark.png`, 88415 bytes
- AVIF: 28563 bytes, SSIMULACRA 2 91.31 at `q80 s6 422 ssim`

### `android-player-fold-inner-light.avif`

- View: the playing library and its deck, with the seek position moved
- Setup: fold-inner, 2076 by 2152 pixels
- Colour scheme: light
- Crop: `2076x1938+0+136`, which removes the status bar, the display cutout and the navigation bar
- README width: 692 CSS px, which the README gives the image as its width attribute, because 2076 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-player-fold-inner-light.png`, 132265 bytes
- AVIF: 258741 bytes, SSIMULACRA 2 100.00 at `lossless`

### `android-search-fold-inner-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Setup: fold-inner, 2076 by 2152 pixels
- Colour scheme: light
- Crop: `2076x1938+0+136`, which removes the status bar, the display cutout and the navigation bar
- README width: 692 CSS px, which the README gives the image as its width attribute, because 2076 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-search-fold-inner-light.png`, 178267 bytes
- AVIF: 182793 bytes, SSIMULACRA 2 100.00 at `lossless`

### `android-player-fold-inner-dark.avif`

- View: the playing library and its deck, with the seek position moved
- Setup: fold-inner, 2076 by 2152 pixels
- Colour scheme: dark
- Crop: `2076x1938+0+136`, which removes the status bar, the display cutout and the navigation bar
- README width: 692 CSS px, which the README gives the image as its width attribute, because 2076 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-player-fold-inner-dark.png`, 133662 bytes
- AVIF: 45032 bytes, SSIMULACRA 2 90.73 at `q80 s6 422 ssim`

### `android-search-fold-inner-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Setup: fold-inner, 2076 by 2152 pixels
- Colour scheme: dark
- Crop: `2076x1938+0+136`, which removes the status bar, the display cutout and the navigation bar
- README width: 692 CSS px, which the README gives the image as its width attribute, because 2076 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-search-fold-inner-dark.png`, 181024 bytes
- AVIF: 36746 bytes, SSIMULACRA 2 90.18 at `q80 s6 422 ssim`

### `android-player-fold-tabletop-light.avif`

- View: the playing library and its deck, with the seek position moved
- Setup: fold-tabletop, 2152 by 2076 pixels
- Colour scheme: light
- Crop: `2152x1852+0+88`, which removes the status bar, the display cutout and the navigation bar
- README width: 717 CSS px, which the README gives the image as its width attribute, because 2152 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-player-fold-tabletop-light.png`, 129515 bytes
- AVIF: 248714 bytes, SSIMULACRA 2 100.00 at `lossless`

### `android-search-fold-tabletop-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Setup: fold-tabletop, 2152 by 2076 pixels
- Colour scheme: light
- Crop: `2152x1852+0+88`, which removes the status bar, the display cutout and the navigation bar
- README width: 717 CSS px, which the README gives the image as its width attribute, because 2152 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-search-fold-tabletop-light.png`, 175451 bytes
- AVIF: 183058 bytes, SSIMULACRA 2 100.00 at `lossless`

### `android-player-fold-tabletop-dark.avif`

- View: the playing library and its deck, with the seek position moved
- Setup: fold-tabletop, 2152 by 2076 pixels
- Colour scheme: dark
- Crop: `2152x1852+0+88`, which removes the status bar, the display cutout and the navigation bar
- README width: 717 CSS px, which the README gives the image as its width attribute, because 2152 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-player-fold-tabletop-dark.png`, 130990 bytes
- AVIF: 43263 bytes, SSIMULACRA 2 90.21 at `q80 s6 422 ssim`

### `android-search-fold-tabletop-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Setup: fold-tabletop, 2152 by 2076 pixels
- Colour scheme: dark
- Crop: `2152x1852+0+88`, which removes the status bar, the display cutout and the navigation bar
- README width: 717 CSS px, which the README gives the image as its width attribute, because 2152 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-search-fold-tabletop-dark.png`, 178279 bytes
- AVIF: 37446 bytes, SSIMULACRA 2 90.50 at `q80 s6 444 ssim`

### `android-template-none-fold-cover-light.avif`

- View: the template editor over a library of loose files only, where the example track sits in no folder (D137)
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: light
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-template-none-fold-cover-light.png`, 121288 bytes
- AVIF: 36322 bytes, SSIMULACRA 2 90.07 at `q94 s6 422 ssim`

### `android-template-none-fold-cover-dark.avif`

- View: the template editor over a library of loose files only, where the example track sits in no folder (D137)
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: dark
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-template-none-fold-cover-dark.png`, 121995 bytes
- AVIF: 24618 bytes, SSIMULACRA 2 90.81 at `q80 s6 422 ssim`

### `android-empty-fold-cover-light.avif`

- View: the first-run pane of a device whose music permission is refused
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: light
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-empty-fold-cover-light.png`, 114353 bytes
- AVIF: 198429 bytes, SSIMULACRA 2 100.00 at `lossless`

### `android-empty-fold-cover-dark.avif`

- View: the first-run pane of a device whose music permission is refused
- Setup: fold-cover, 1080 by 2424 pixels
- Colour scheme: dark
- Crop: `1080x2213+0+152`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-empty-fold-cover-dark.png`, 114688 bytes
- AVIF: 32702 bytes, SSIMULACRA 2 90.67 at `q80 s6 420 iq`

### `android-player-phone-360-light.avif`

- View: the playing library and its deck, with the seek position moved
- Setup: phone-360, 1080 by 1920 pixels
- Colour scheme: light
- Crop: `1080x1776+0+72`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-player-phone-360-light.png`, 114625 bytes
- AVIF: 48198 bytes, SSIMULACRA 2 90.24 at `q94 s6 444 iq`

### `android-search-phone-360-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Setup: phone-360, 1080 by 1920 pixels
- Colour scheme: light
- Crop: `1080x1776+0+72`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-search-phone-360-light.png`, 92150 bytes
- AVIF: 27218 bytes, SSIMULACRA 2 90.26 at `q94 s6 444 ssim`

### `android-player-phone-360-dark.avif`

- View: the playing library and its deck, with the seek position moved
- Setup: phone-360, 1080 by 1920 pixels
- Colour scheme: dark
- Crop: `1080x1776+0+72`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-player-phone-360-dark.png`, 115919 bytes
- AVIF: 30808 bytes, SSIMULACRA 2 90.52 at `q80 s6 422 ssim`

### `android-search-phone-360-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Setup: phone-360, 1080 by 1920 pixels
- Colour scheme: dark
- Crop: `1080x1776+0+72`, which removes the status bar, the display cutout and the navigation bar
- README width: 360 CSS px, which the README gives the image as its width attribute, because 1080 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-search-phone-360-dark.png`, 95947 bytes
- AVIF: 15333 bytes, SSIMULACRA 2 90.09 at `q70 s6 444 ssim`

### `android-player-phone-landscape-light.avif`

- View: the playing library and its deck, with the seek position moved
- Setup: phone-landscape, 1920 by 1080 pixels
- Colour scheme: light
- Crop: `1920x936+0+72`, which removes the status bar, the display cutout and the navigation bar
- README width: 640 CSS px, which the README gives the image as its width attribute, because 1920 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-player-phone-landscape-light.png`, 90737 bytes
- AVIF: 35928 bytes, SSIMULACRA 2 90.14 at `q94 s6 444 ssim`

### `android-search-phone-landscape-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Setup: phone-landscape, 1920 by 1080 pixels
- Colour scheme: light
- Crop: `1920x936+0+72`, which removes the status bar, the display cutout and the navigation bar
- README width: 640 CSS px, which the README gives the image as its width attribute, because 1920 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-search-phone-landscape-light.png`, 98361 bytes
- AVIF: 33215 bytes, SSIMULACRA 2 90.46 at `q94 s6 444 ssim`

### `android-player-phone-landscape-dark.avif`

- View: the playing library and its deck, with the seek position moved
- Setup: phone-landscape, 1920 by 1080 pixels
- Colour scheme: dark
- Crop: `1920x936+0+72`, which removes the status bar, the display cutout and the navigation bar
- README width: 640 CSS px, which the README gives the image as its width attribute, because 1920 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-player-phone-landscape-dark.png`, 92431 bytes
- AVIF: 23325 bytes, SSIMULACRA 2 90.45 at `q80 s6 422 ssim`

### `android-search-phone-landscape-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Setup: phone-landscape, 1920 by 1080 pixels
- Colour scheme: dark
- Crop: `1920x936+0+72`, which removes the status bar, the display cutout and the navigation bar
- README width: 640 CSS px, which the README gives the image as its width attribute, because 1920 pixels cannot fill the column: no Android display is 3036 pixels across
- PNG capture: `android-search-phone-landscape-dark.png`, 101323 bytes
- AVIF: 22060 bytes, SSIMULACRA 2 90.16 at `q80 s6 422 ssim`

## What the AVIF settings mean

The owner's rule of 2026-12-02 keeps, for each image, the settings of the smallest file that scores at least 90 in SSIMULACRA 2 against the PNG capture. The settings searched are `avifenc`'s quality, speed, chroma subsampling and codec tuning, plus its lossless setting.
The search walks a quality ladder at one reference cell and stops at the first quality that holds the threshold; it widens to the other speeds, subsamplings and tunings only when a lossy setting qualified, and it always measures the lossless setting as its fallback.

## What is not here

- The Fold half-opened in tabletop posture: E3 (the tabletop layout) is not on main, so those views wait for it. `mise run //package/music-player/readme-gallery:capture:android` shoots them once the app it installs logs `tabletopBand=`.
- The Android app's feedback messages and its trash flow, which neither half of the gallery shows.
- Nothing of the owner's D135 to D139 round: it landed on main before the desktop capture ran, so every desktop image shows the merged deck and Settings, including the template editor's "None for this track" at `desktop-template-none-two-pane-light`.
- The desktop title bar, the taskbar progress and the loading indicators, which the nested compositor does not draw or which do not last long enough for a stable frame.
