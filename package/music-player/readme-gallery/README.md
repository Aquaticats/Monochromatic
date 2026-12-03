# readme-gallery

Builds the invented library the music player's README gallery shows,
drives the release build in the nested Wayland compositor to capture the desktop gallery,
drives the debug build on Android emulators to capture the Android gallery,
and picks the AVIF settings of every capture.

Unapproved and non-final:
this document was written by an agent,
the owner has not read it,
and what it describes is open until the round's report says what was checked.

## What it does

Four commands,
run as the package's tasks:

- `library` writes the invented music library the README shows:
  generated FLAC tones with invented names,
  artists across the alphabet,
  Japanese,
  Chinese and Korean folders and titles,
  a one-character folder and track,
  an extremely long folder and title,
  nested albums,
  varied lengths and true peaks,
  and loose tracks at the root.
  It writes a second,
  loose-only library as well,
  for the Settings state where the example track sits in no folder.
- `capture:desktop` starts one session per window shape and colour scheme in the nested compositor,
  drives the app with real keys and clicks,
  waits on the app's own state lines rather than on fixed sleeps,
  and writes one stripped PNG per view.
- `capture:android` starts one emulator per device as its own systemd user unit (headful, host GPU, from a private
  reflink copy of the owned AVD and a 360 dp phone AVD made from the installed system image), pushes the invented
  library into the guest, drives the debug build over adb by the app's own accessibility labels, crops each capture to
  the rectangle the platform's insets leave, and writes one stripped PNG per view.
- `avif` searches the encoder settings of every PNG and writes the AVIF the README links to.

```sh
# the release build the desktop capture drives, and the debug build the Android one drives
mise run //package/music-player/desktop-app:build
mise run //package/music-player/android-app:build

# library, captures and AVIFs
mise run //package/music-player/readme-gallery:gallery
```

`capture:android` wants a headful emulator it can start itself, which means a session with `DISPLAY` or
`WAYLAND_DISPLAY` set; it refuses with that reason rather than launching headless, which the emulator skill bans. It
also wants the crash-consent dialog of a previous emulator crash answered once on the desktop: while that dialog stands,
every launch of the same AVD copy stops before it opens its console port
(`doc/troubleshooting/android-emulator-crash-consent-dialog-blocks-a-launch.md`).

The AVIF files land in `package/music-player/asset/readme/`,
the PNG captures and the records of what was measured in this package's `target/gallery/`,
and the list of every capture in `package/music-player/readme-gallery/doc/captures.md`.

## How wide each image is

The owner's rule of 2026-12-02T20:37:56-05:00 is that every image holds at least three of its own pixels for each CSS
pixel the README shows.
GitHub's README column is at most 1012 CSS px wide,
so a window that may fill the column is captured at the smallest compositor scale that reaches 3036 pixels across,
and a window narrower than that is shown at a third of its pixel width,
which the capture list states for each of its images.

## The AVIF settings

The owner's rule of 2026-12-02T20:48:41-05:00 keeps,
for each image,
the settings of the smallest file that scores at least 90 in SSIMULACRA 2 against the PNG capture.
`avif-settings.ts` holds the axes and the choice,
`avif-measure.ts` measures one candidate,
and `avif-search.ts` walks the search.
The measurement the search is designed around,
and the settings it lands on for crisp text,
are recorded in `doc/captures.md`.

Measured on 2026-12-03 over the gallery's 34 captures,
correcting the count an earlier commit message gave (14 lossless and 20 lossy):
**18 images keep the lossless setting** and score 100.00,
and **16 keep a lossy cell** at quality 70 or 80,
4:4:4,
tuned for SSIM,
scoring 90.02 to 90.76.
Every lossy one is a dark-theme capture and every light one is lossless:
a bright capture of this app's text tops out near 88.7 at any lossy setting,
while the dark theme clears 90 at quality 70.
Each image is searched separately,
so the settings are per image, not per theme.

## Why two data files carry magic numbers

`library-spec.data.ts` and the quality ladder in `avif-settings.ts` hold rows such as a track's length in seconds,
its true peak in dBTP and its frequency in hertz.
Those numbers are content,
not settings:
a name for each would read `FORTY = 40` and hide the shape of the table.
The rule `eslint/no-magic-numbers` is therefore turned off around exactly those tables,
with the reason on the disable line,
and nowhere else in the package:
an `rg 'no-magic-numbers'` over this package finds those two blocks and no other suppression.

## The Android setups

The Android table (`src/android/`) holds one setup per device state, named in `setups.ts`:
the Fold's cover display,
which shows every view,
the Fold's inner display,
a 360 dp phone,
the same phone in landscape by the emulator's own `rotate`,
and the Fold half-opened in tabletop posture by `adb emu posture 2`,
which is confirmed with `cmd device_state`.

The tabletop views wait for E3,
the tabletop layout,
which is not on main:
`capture:android` shoots them only when the app it installs logs a hinge band,
so the images are declared and recorded here rather than missing from the table.

Every step names a control by the text or the accessibility description the app publishes,
never by a coordinate,
so one step set works on every setup: `steps.ts` holds the vocabulary and the playing, seeking and Search steps,
`steps-views.ts` the Settings, template and first-run steps,
and `session.ts` turns each into a tap or a wait.

## What is not here yet

The Android capture has run against a live emulator only in the round that built it, and that round's launch was
blocked by the emulator's crash-consent dialog before any image was shot
(`doc/troubleshooting/android-emulator-crash-consent-dialog-blocks-a-launch.md`).
So `capture:android` is written, linted and unit-tested, and its first real run is still owed.
