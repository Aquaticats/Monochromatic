# What the desktop gallery captures

Unapproved and non-final.
Captured from the release build of commit `b5fad7e63247` in the nested Wayland compositor (monochromatic-nested-wayland-session 0.6.3), headless, with a private appearance portal and a private PipeWire null sink.
Every image below was written by `mise run //package/music-player/readme-gallery:gallery`, which builds the invented library, drives the app, strips each screenshot, and searches the AVIF settings of each capture.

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

## The images

### `desktop-library-two-pane-light.avif`

- View: the two-pane library with a track playing, its rows carrying their lengths and true peaks
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-library-two-pane-light.png`, 297580 bytes
- AVIF: 572111 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-menu-two-pane-light.avif`

- View: the track menu opened from the keyboard
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-menu-two-pane-light.png`, 312937 bytes
- AVIF: 320066 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-hints-two-pane-light.avif`

- View: the key hint badges, held visible with Ctrl down
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-hints-two-pane-light.png`, 304431 bytes
- AVIF: 316374 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-search-two-pane-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-two-pane-light.png`, 235467 bytes
- AVIF: 437804 bytes, SSIMULACRA 2 100.00 at `lossless`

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
- PNG capture: `desktop-library-two-pane-dark.png`, 298561 bytes
- AVIF: 95268 bytes, SSIMULACRA 2 90.44 at `q80 s6 422 ssim`

### `desktop-menu-two-pane-dark.avif`

- View: the track menu opened from the keyboard
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-menu-two-pane-dark.png`, 314301 bytes
- AVIF: 63539 bytes, SSIMULACRA 2 90.18 at `q80 s6 422 ssim`

### `desktop-hints-two-pane-dark.avif`

- View: the key hint badges, held visible with Ctrl down
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-hints-two-pane-dark.png`, 305499 bytes
- AVIF: 98639 bytes, SSIMULACRA 2 90.17 at `q80 s6 422 ssim`

### `desktop-search-two-pane-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-two-pane-dark.png`, 238198 bytes
- AVIF: 77206 bytes, SSIMULACRA 2 90.30 at `q80 s6 422 ssim`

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
- README width: 443 CSS px, which the README gives the image as its width attribute, because the compositor's ceiling scale cannot make 1329 pixels fill the column
- PNG capture: `desktop-player-narrow-light.png`, 198759 bytes
- AVIF: 225237 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-search-narrow-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: narrow, 1329 by 2700 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 443 CSS px, which the README gives the image as its width attribute, because the compositor's ceiling scale cannot make 1329 pixels fill the column
- PNG capture: `desktop-search-narrow-light.png`, 109432 bytes
- AVIF: 193431 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-folders-narrow-light.avif`

- View: the folder picker of the narrow window, open over the track list
- Window shape: narrow, 1329 by 2700 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 443 CSS px, which the README gives the image as its width attribute, because the compositor's ceiling scale cannot make 1329 pixels fill the column
- PNG capture: `desktop-folders-narrow-light.png`, 138705 bytes
- AVIF: 154007 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-player-narrow-dark.avif`

- View: the player with a track playing and its seek position moved
- Window shape: narrow, 1329 by 2700 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 443 CSS px, which the README gives the image as its width attribute, because the compositor's ceiling scale cannot make 1329 pixels fill the column
- PNG capture: `desktop-player-narrow-dark.png`, 199465 bytes
- AVIF: 44529 bytes, SSIMULACRA 2 90.42 at `q80 s6 444 ssim`

### `desktop-search-narrow-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: narrow, 1329 by 2700 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 443 CSS px, which the README gives the image as its width attribute, because the compositor's ceiling scale cannot make 1329 pixels fill the column
- PNG capture: `desktop-search-narrow-dark.png`, 111732 bytes
- AVIF: 17192 bytes, SSIMULACRA 2 90.62 at `q70 s6 444 ssim`

### `desktop-folders-narrow-dark.avif`

- View: the folder picker of the narrow window, open over the track list
- Window shape: narrow, 1329 by 2700 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 443 CSS px, which the README gives the image as its width attribute, because the compositor's ceiling scale cannot make 1329 pixels fill the column
- PNG capture: `desktop-folders-narrow-dark.png`, 138743 bytes
- AVIF: 30530 bytes, SSIMULACRA 2 90.65 at `q80 s6 422 ssim`

### `desktop-player-ultrawide-light.avif`

- View: the player with a track playing and its seek position moved
- Window shape: ultrawide, 3440 by 1440 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-player-ultrawide-light.png`, 124298 bytes
- AVIF: 204283 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-search-ultrawide-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: ultrawide, 3440 by 1440 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-ultrawide-light.png`, 108255 bytes
- AVIF: 171673 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-player-ultrawide-dark.avif`

- View: the player with a track playing and its seek position moved
- Window shape: ultrawide, 3440 by 1440 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-player-ultrawide-dark.png`, 123230 bytes
- AVIF: 35308 bytes, SSIMULACRA 2 90.76 at `q80 s6 420 ssim`

### `desktop-search-ultrawide-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: ultrawide, 3440 by 1440 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-ultrawide-dark.png`, 108935 bytes
- AVIF: 31192 bytes, SSIMULACRA 2 90.02 at `q80 s6 420 ssim`

### `desktop-player-portrait-light.avif`

- View: the player with a track playing and its seek position moved
- Window shape: portrait, 3036 by 5397 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-player-portrait-light.png`, 389445 bytes
- AVIF: 647641 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-search-portrait-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: portrait, 3036 by 5397 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-portrait-light.png`, 347434 bytes
- AVIF: 569596 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-player-portrait-dark.avif`

- View: the player with a track playing and its seek position moved
- Window shape: portrait, 3036 by 5397 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-player-portrait-dark.png`, 387183 bytes
- AVIF: 99957 bytes, SSIMULACRA 2 90.31 at `q70 s6 444 ssim`

### `desktop-search-portrait-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: portrait, 3036 by 5397 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-search-portrait-dark.png`, 347820 bytes
- AVIF: 89772 bytes, SSIMULACRA 2 90.15 at `q70 s6 444 ssim`

### `desktop-player-smallest-light.avif`

- View: the player with a track playing and its seek position moved
- Window shape: smallest, 1080 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 360 CSS px, which the README gives the image as its width attribute, because the compositor's ceiling scale cannot make 1080 pixels fill the column
- PNG capture: `desktop-player-smallest-light.png`, 151788 bytes
- AVIF: 162892 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-search-smallest-light.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: smallest, 1080 by 2400 pixels
- Colour scheme: light
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 360 CSS px, which the README gives the image as its width attribute, because the compositor's ceiling scale cannot make 1080 pixels fill the column
- PNG capture: `desktop-search-smallest-light.png`, 105036 bytes
- AVIF: 93255 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-player-smallest-dark.avif`

- View: the player with a track playing and its seek position moved
- Window shape: smallest, 1080 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 360 CSS px, which the README gives the image as its width attribute, because the compositor's ceiling scale cannot make 1080 pixels fill the column
- PNG capture: `desktop-player-smallest-dark.png`, 152440 bytes
- AVIF: 32830 bytes, SSIMULACRA 2 90.48 at `q80 s6 444 ssim`

### `desktop-search-smallest-dark.avif`

- View: the Search page over a query that matches several invented titles and folders
- Window shape: smallest, 1080 by 2400 pixels
- Colour scheme: dark
- Accent: #4E5E8B (the gallery default), place 1 of the accent row
- README width: 360 CSS px, which the README gives the image as its width attribute, because the compositor's ceiling scale cannot make 1080 pixels fill the column
- PNG capture: `desktop-search-smallest-dark.png`, 106899 bytes
- AVIF: 18027 bytes, SSIMULACRA 2 90.33 at `q70 s6 444 ssim`

### `desktop-library-two-pane-light-2563EB.avif`

- View: the two-pane library with a track playing, its rows carrying their lengths and true peaks
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #2563EB, place 2 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-library-two-pane-light-2563EB.png`, 297283 bytes
- AVIF: 571005 bytes, SSIMULACRA 2 100.00 at `lossless`

### `desktop-library-two-pane-light-0F766E.avif`

- View: the two-pane library with a track playing, its rows carrying their lengths and true peaks
- Window shape: two-pane, 3036 by 2400 pixels
- Colour scheme: light
- Accent: #0F766E, place 3 of the accent row
- README width: 1012 CSS px, the README column, which the image fills without a width attribute
- PNG capture: `desktop-library-two-pane-light-0F766E.png`, 294935 bytes
- AVIF: 577795 bytes, SSIMULACRA 2 100.00 at `lossless`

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

## What the AVIF settings mean

The owner's rule of 2026-12-02 keeps, for each image, the settings of the smallest file that scores at least 90 in SSIMULACRA 2 against the PNG capture. The settings searched are `avifenc`'s quality, speed, chroma subsampling and codec tuning, plus its lossless setting.
The search walks a quality ladder at one reference cell and stops at the first quality that holds the threshold; it widens to the other speeds, subsamplings and tunings only when a lossy setting qualified, and it always measures the lossless setting as its fallback.

## What is not here

- The Android gallery: it is a later round, and `mise run //package/music-player/readme-gallery:capture:desktop` leaves `capture:android` beside it.
- Nothing of the owner's D135 to D139 round: it landed on main before this capture ran, so every image shows the merged deck and Settings, including the template editor's "None for this track" at `desktop-template-none-two-pane-light`.
- The desktop title bar, the taskbar progress and the loading indicators, which the nested compositor does not draw or which do not last long enough for a stable frame.
