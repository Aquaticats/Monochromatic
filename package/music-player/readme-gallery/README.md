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
  The library's CJK names are drawn by this machine's Noto CJK fonts.
- `capture:android` starts one emulator per device as its own systemd user unit (headful, host GPU, from a private
  reflink copy of the owned AVD and a 360 dp phone AVD made from the installed system image), pushes the invented
  library into the guest, drives the debug build over adb by the app's own accessibility labels, crops each capture to
  the rectangle the platform's insets leave, and writes one stripped PNG per view.
- `avif` searches the encoder settings of every PNG and writes the AVIF the README links to.

The library's names follow the owner's answer of 2026-12-02T20:34-05:00:
"The generated library should have CJK,
extra short names,
and extra long names."
Its loose tracks sit at ordinary levels,
as the library answer of 2026-12-02T20:26:37-05:00 asked.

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

## What a capture may show

The owner's capture answer of 2026-12-02T20:26:37-05:00 asks for a committed task per platform
that builds the invented library,
drives the app,
captures,
crops,
strips the metadata and writes the PNGs into `package/music-player/asset/readme/`,
and every image is viewed before it is committed.
The rules below hold for every image the tasks write.

- Only generated names and generated audio,
  on disposable app state and storage,
  never the owner's real library.
- Every region of every image inspected,
  with notifications,
  account names,
  host paths,
  device identifiers and unrelated windows masked or removed.
- Image metadata stripped,
  and no audio captured.
- The intended rendered state confirmed before each capture:
  a finished input is not a finished frame.
- A capture of the notification or the lock screen crops to the application-owned media card,
  because the surface around it can carry a carrier name.
- The nested compositor units and every emulator process ended after the captures.

## How wide each image is

The owner's rule of 2026-12-02T20:37:56-05:00 is that every image holds at least three of its own pixels for each CSS
pixel the README shows.
GitHub's README column is at most 1012 CSS px wide,
so a window that may fill the column is captured at the smallest compositor scale that reaches 3036 pixels across,
and a window narrower than that is shown at a third of its pixel width,
which the capture list states for each of its images.
The scale is the compositor's own `--scale`,
not the app's `SLINT_SCALE_FACTOR`.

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
The rule stays as written:
scoring at display size instead would discard the detail the three-pixel capture exists for.
The encoder is `avifenc` of the system `libavif` package,
as the desktop runner already depends on the system ImageMagick.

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
whose committed state is read back from `dumpsys device_state`,
because `cmd device_state print-state` prints the state's identifier rather than its name.
The owned AVD is `Pixel_9_Pro_Fold`,
the one the SDK lists;
the phone is a `Nexus 5` device definition on the installed system image.

No tablet and no Android desktop windowing are captured,
no macOS and no Windows capture is committed either,
and the desktop side is the standard two-pane window,
the narrow window,
an ultrawide window,
a portrait monitor and the smallest window the app allows
(owner's devices and windows answer of 2026-12-02T20:39-05:00,
picked at 2026-12-02T20:48:41-05:00).

The tabletop views are E3's own visual check,
and the layout is on main:
a session that runs on the half-opened Fold fails when the app it installed logs no hinge band,
so a build without E3 stops the run instead of shooting a layout the README does not describe.

The row menu is opened the way a person opens it on a phone,
by holding the playing row for 800 ms;
the key binding's own route reached nothing through `adb shell input`.

Search is typed by the app's own clear control and checked against the field's `EditText` node,
and the keyboard is closed by Back and checked against `dumpsys input_method` before any frame is shot,
because a frame with the system keyboard over it is not a frame of the app.
A deck that still offers Play fails the session too,
so every playing frame shows Pause.

Every step names a control by the text or the accessibility description the app publishes,
never by a coordinate,
so one step set works on every setup: `steps.ts` holds the vocabulary and the playing, seeking and Search steps,
`steps-views.ts` the Settings, template and first-run steps,
and `session.ts` turns each into a tap or a wait.

## What is not here yet

`capture:android` has run end to end on this machine: 30 frames across the Fold's cover and inner displays, the
whole-open inner display in tabletop posture, the 360 dp phone and that phone in landscape, in both colour schemes.
The landscape frames cut the app's own header, because the app draws its header under the status bar there and the
crop removes the measured status bar; the list states each file's crop.

The task drives an APK the caller built: it refuses a missing one and names the build task, and it installs whatever
that file holds, so a stale APK is a stale frame set. Build `//package/music-player/android-app:build` first.
