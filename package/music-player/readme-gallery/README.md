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
- `capture:android` starts one emulator per device as its own systemd user unit (headful,
  host GPU,
  from a private
  reflink copy of the owned AVD and a 360 dp phone AVD made from the installed system image),
  pushes the invented
  library into the guest,
  drives the debug build over adb by the app's own accessibility labels,
  crops each capture to
  the rectangle the platform's insets leave,
  and writes one stripped PNG per view.
- `avif` searches the encoder settings of every PNG and writes the AVIF the README links to.

```sh
# the release build the desktop capture drives, and the debug build the Android one drives
mise run //package/music-player/desktop-app:build
mise run //package/music-player/android-app:build

# library, captures and AVIFs
mise run //package/music-player/readme-gallery:gallery
```

`capture:android` wants a headful emulator it can start itself,
which means a session with `DISPLAY` or
`WAYLAND_DISPLAY` set;
it refuses with that reason rather than launching headless,
which the emulator skill bans.
It
also wants the crash-consent dialog of a previous emulator crash answered once on the desktop:
while that dialog stands,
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
the settings of the smallest file that scores at least the owner's bar in SSIMULACRA 2 against the PNG capture.
The bar is `SSIMULACRA2_THRESHOLD` in `src/avif-settings.ts`:
85 since the owner's answer of 2026-12-03T21:00:36-05:00 ("Change the bar to 85."),
in place of the 90 the rule first named.
`avif-settings.ts` holds the axes and the choice,
`avif-measure.ts` measures one candidate,
and `avif-search.ts` walks the search.
The measurement the search is designed around,
and the settings it lands on for crisp text,
are recorded in `doc/captures.md`.

Measured on 2026-12-03 at the first bar of 90,
over the gallery's 34 captures of that day,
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
so the settings are per image,
not per theme.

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

The Android table (`src/android/`) holds one setup per device state,
named in `setups.ts`:
the Fold's cover display,
which shows every view,
the Fold's inner display,
a 360 dp phone,
the same phone in landscape by the emulator's own `rotate`,
and the Fold half-opened in tabletop posture by `adb emu posture 2`,
whose committed state is read back from `dumpsys device_state`,
because `cmd device_state print-state` prints the state's identifier rather than its name.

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
so one step set works on every setup:
`steps.ts` holds the vocabulary and the playing,
seeking and Search steps,
`steps-views.ts` the Settings,
template and first-run steps,
and `session.ts` turns each into a tap or a wait.

## What the Android capture shoots

`capture:android` writes 46 images:
the cover display's every view in both colour schemes (the library,
the row menu,
the folder picker,
Search with results and with none,
Settings,
the Licenses page,
the template editor,
the File details
notice,
the paused deck,
the Shuffle mode,
and the platform's media card on the notification shade and on the lock
screen),
the Fold's inner display,
the 360 dp phone and that phone in landscape with their player and Search,
the Fold
half-opened in tabletop posture,
the trash confirmation in both schemes,
and the first-run pane of a device whose music
permission is refused.

Two of those views are the platform's own drawing rather than the app's:
the media card is cropped to the node the
platform reports for it,
so the rectangle a reader sees is the card's and not the display's.

## What it needs from the guest

The captured app is whatever APK it is given:
the task refuses a missing one and names the build task,
so a stale APK is
a stale frame set.
Build `//package/music-player/android-app:build` first,
and run
`//package/music-player/android-app:notices` before it when the images should show the license notices rather than the
note a development build carries.

The capture turns the guest's lock screen on,
because the media card is drawn there,
and keeps the screen on while the
guest charges;
every session wakes the guest and dismisses the keyguard before it starts the app.
The landscape frames
cut the app's own header,
because the app draws its header under the status bar there and the crop removes the measured
status bar;
the list states each file's crop.

The media card is the platform's own drawing of the app's playback session,
so both surfaces are cropped to the card the
platform reports in its accessibility tree,
not to the app's content rectangle:
the list states the card's rectangle for
those two files,
and the platform draws the card in its own container colour.
