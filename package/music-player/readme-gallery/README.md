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
- `capture:android` starts one emulator per device as its own systemd user unit,
  headful on the host GPU,
  from a private reflink copy of the owned AVD and from a 360 dp phone AVD made from the installed system image;
  it pushes the invented library into the guest,
  drives the debug build over adb by the app's own accessibility labels,
  crops each capture to the rectangle the platform's insets leave,
  and writes one stripped PNG per view.
- `avif` searches the encoder settings of every PNG and writes the AVIF the README links to;
  `avif -- --only <image>` searches that one image and keeps what the earlier run measured for every other image,
  in `target/gallery/avif-measurements.json` and in the capture list,
  so it needs that file from an earlier full run:
  with none,
  every other image's line in the capture list reads as not searched until a full `avif` run.

Both captures take `--only <session>`:
`capture:desktop -- --only two-pane-light` starts that one desktop session,
and `capture:android -- --only fold-cover-light` that one Android session.
A narrowed run keeps what an earlier run measured for every image it did not shoot:
the record keeps those entries in the session table's order,
then the images this run shot,
with the sizes and crops the runs that shot them measured,
and the run logs how many entries it kept.
A run without `--only` writes every image of its table.
Either way the record's `commit` and `host` lines name the latest run,
so a record assembled from several runs is headed by the newest commit,
while each image below keeps the size the run that shot it measured.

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

`capture:android` wants a headful emulator it can start itself,
which means a session with `DISPLAY` or `WAYLAND_DISPLAY` set;
it refuses with that reason rather than launching headless,
which the emulator skill bans.
Each launch points `ANDROID_EMU_CRASH_REPORTING_DATABASE` at a folder of its own run (`src/android/emulator.ts`),
so the crash-consent dialog an earlier emulator crash raises never stops it
(`doc/troubleshooting/android-emulator-crash-consent-dialog-blocks-a-launch.md`).

The AVIF files land in `package/music-player/asset/readme/`,
the PNG captures and the records of what was measured in this package's `target/gallery/`,
and the list of every capture in `package/music-player/readme-gallery/doc/captures.md`.
The list is rendered one sentence to a line,
then wrapped by the repository's own `monochromatic-lint --fix` on standard input
(`src/captures-document.ts`),
so it passes the `markdown/semantic-line-breaks` rule the repository sets to error;
that fix only adds line breaks,
which is why `capture:desktop`,
`capture:android` and `avif` each check that the linter starts before they run.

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
The rule stays as written:
scoring at display size instead would discard the detail the three-pixel capture exists for.
The encoder is `avifenc` of the system `libavif` package,
as the desktop runner already depends on the system ImageMagick.

Measured at the bar of 85 over the gallery's 100 captures:
unit `music-player-readme-gallery-avif-at-bar-85-2026-12-04`,
which ended at 2026-12-04T01:18:03-05:00,
searched every desktop capture,
and unit `music-player-readme-gallery-avif-android-after-the-notice-fix-2026-12-04`,
which ended at 2026-12-04T02:09:05-05:00,
searched every Android capture again from the build with the notice fix of `f23d09ed22`.
**Every image keeps a lossy cell** and none falls back to the lossless setting.
The kept cells score 85.01 to 87.97,
all at speed 6 and tuned for SSIM,
with 4:4:4,
4:2:2 or 4:2:0 chroma as the search found smallest for each image.
Quality 50 or 60 holds for 95 of them;
`desktop-player-portrait-light` and `desktop-search-portrait-light` need quality 88,
`desktop-library-two-pane-light-0F766E` needs quality 70,
and the two empty Search pages of the Fold's cover display hold at quality 40.
The 100 AVIFs hold 4,015,013 bytes together,
against 19,633,392 bytes of stripped PNG.

The first bar of 90 kept the lossless setting for every light capture:
on 2026-12-03,
over that day's 34 captures,
a bright capture of this app's text topped out near 88.7 at any lossy setting,
while the dark theme cleared 90 at quality 70.
At the first search at 85 the 69 images that had an AVIF at 90 shrank from 12,516,558 bytes to 2,699,448 bytes together.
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
so one step set works on every setup:
`steps.ts` holds the vocabulary and the playing,
seeking and Search steps,
`steps-views.ts` the Settings,
template and first-run steps,
and `session.ts` turns each into a tap or a wait.

## What the Android capture shoots

`capture:android` writes 46 images.
The cover display shows every view in both colour schemes:
the library,
the row menu,
the folder picker,
Search with results and with none,
Settings,
the Licenses page,
the template editor,
the File details notice,
the notice after Move to trash,
the paused deck,
the Shuffle mode,
the first-run pane of a device whose music permission is refused,
and the platform's media card on the notification shade and on the lock screen.
The Fold's inner display,
the Fold half-opened in tabletop posture,
the 360 dp phone and that phone in landscape show their player and Search.

## What it needs from the guest

The captured app is whatever APK it is given:
the task refuses a missing one and names the build task,
so a stale APK is a stale frame set.
Build `//package/music-player/android-app:build` first,
after `//package/music-player/android-app:notices` when the images should show the license notices
rather than the note a development build carries.

The capture turns the guest's lock screen on,
because the media card is drawn there,
and keeps the screen on while the guest charges;
every session wakes the guest and dismisses the keyguard before it starts the app.
The landscape frames cut the app's own header,
because the app draws its header under the status bar there and the crop removes the measured status bar;
the list states each file's crop.

The media card is the platform's own drawing of the app's playback session,
so both of its views are cropped to the card the platform reports in its accessibility tree,
not to the app's content rectangle,
and the list states the card's rectangle for those two files.
The platform draws the card in its own container colour,
so its light and dark files are the same picture
(0.49 % of the notification card's pixels differ between them and 0.016 % of the lock screen card's,
measured with `magick compare -metric AE` on 2026-12-03).
