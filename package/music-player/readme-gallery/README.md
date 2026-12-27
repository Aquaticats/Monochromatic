# Music Player screenshot gallery

The [player README](../README.md#gallery) shows the actual apps in both colour schemes.
Use this package to create the [documented views](doc/states.md) with invented music,
then check the [capture record](doc/captures.md) for dimensions,
crop rectangles and AVIF quality.

## Capture the apps

- `library` generates FLAC tones in artist folders and nested albums,
  with invented tags for every song and a four-line lyric and embedded cover on the featured song.
  A second library holds loose files for the template preview.
- `capture:desktop` opens the desktop release build in a nested Wayland compositor with a private audio sink.
  The driver waits for keyboard focus and peak analysis before acting.
  It seeks with `Alt+Shift+Right` and verifies the reported position.
  A fixed click used to press Previous when the mode controls wrapped.
- `capture:android` boots disposable emulators on the host GPU.
  Each private ADB server starts with `--one-device` before its emulator.
  The driver checks the display dimensions before cropping out the system bars.
- `avif` measures the encoder settings for each PNG.
  Full and named runs share one concurrency gate sized to the host's CPUs and available memory (1 GiB per slot),
  start the largest captures first,
  and run each image's widening cells concurrently without batch barriers.

### Refresh part of the gallery

Pass a single name or a comma-separated selection to `--only`.
Use session names for capture and image names without extensions for encoding.
Selected Android sessions share one launch per device.
The capture tables determine the order.
An unknown name stops the selection.
Pants cannot forward arguments to a generated target,
so a partial run names the package's CLI through the runnable root `//:node`;
`pants --no-pantsd export-codegen //package/music-player/readme-gallery:gallery` runs the whole gallery.

```sh
# Run from the repository root after preparing the apps and the generated library.
pants --no-pantsd run //package/music-player/readme-gallery:capture.desktop -- --only two-pane-light,two-pane-dark
pants --no-pantsd run //package/music-player/readme-gallery:capture.android -- --only fold-inner-light,fold-inner-dark
pants --no-pantsd run //package/music-player/readme-gallery:avif -- --only desktop-menu-two-pane-light,desktop-menu-two-pane-dark
```

Both full and named AVIF runs share one concurrency gate across all images and their widening cells,
sized from the host's CPU count and available memory (`MemAvailable` on Linux,
1 GiB per slot).
The second phase tests only the three non-reference cells that won across the 2026-12-04 and 2026-12-18 runs
(`s6 422 ssim`,
`s6 420 ssim` and `s6 420 iq`);
every speed 10 cell,
every `psnr` cell,
`s6 422 iq` and `s6 444 iq` had zero wins and were permanently removed.
Each search writes its own candidate directory and the task writes one combined record.
Keep the PNGs and `target/gallery/avif-measurements.json` from the last full run.
A partial run keeps existing measurements for the images it skips.
Check that their PNGs are still identical before reusing them.
After a partial capture,
encode every changed image before publishing the list.

The `commit` and `host` fields identify the last run of each capture tool.
The app can come from a different build.
Check the desktop binary's `--version` and the APK version before capturing.
Record which builds supplied the pictures with the [release checks](../../../doc/runbook/release-the-music-player.md).

## Build and run

The library's names follow the owner's answer of 2026-12-02T20:34-05:00:
"The generated library should have CJK,
extra short names,
and extra long names."
Its loose tracks sit at ordinary levels,
as the library answer of 2026-12-02T20:26:37-05:00 asked.

```sh
# the release build the desktop capture drives, and the debug build the Android one drives
pants --no-pantsd export-codegen //package/music-player/desktop-app:build
pants --no-pantsd export-codegen //package/music-player/android-app:notices
pants --no-pantsd export-codegen //package/music-player/android-app:build

# library, captures and AVIFs
pants --no-pantsd export-codegen //package/music-player/readme-gallery:gallery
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
- File details shows where a file lies,
  so the capture opens the gallery library at `/mnt/Music`;
  put the generated library there (a bind mount of the scratch library is enough) before capture.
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

### AVIF measurements from December 4 (2026-12-04T02:09:05-05:00)

The search at the bar of 85 covered the 100 captures available then.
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
At the first search at 85,
the 69 images that had an AVIF at 90 shrank from 12,516,558 bytes to 2,699,448 bytes together.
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
a usual-height Pixel 8 phone in landscape by the emulator's own `rotate`,
and the Fold half-opened in tabletop posture by `adb emu posture 2`,
whose committed state is read back from `dumpsys device_state`,
because `cmd device_state print-state` prints the state's identifier rather than its name.
The owned AVD is `Pixel_9_Pro_Fold`,
the one the SDK lists;
the phones are `Nexus 5` and `Pixel 8` device definitions on the installed system image.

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

Search waits for the query in the `EditText` field and for the on-screen keyboard to close.
A wide display can show the same title in the deck and in Search.
Only a result under the field and in its column is a target.
The Settings button must reappear after the tap.
The driver also checks that the deck offers Pause before taking a playing frame.

## What the Android capture shows

The Fold cover shows the library,
a long folder and title,
the row menu,
folder picker,
Search with and without results,
Settings,
Licenses,
template editor,
File details,
Undo,
paused playback,
folder shuffle,
the first-run page after denying music access and the system's media cards.
The open Fold shows the license notices beside the settings list.
Its inner display,
the tabletop posture,
the 360 dp phone and the Pixel 8 phone in landscape show the player and Search.
See the [view inventory](doc/states.md) for exclusions.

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
The platform picks its own background for the card.
On the December 3 captures,
0.49 % of the notification card's pixels differ between them and 0.016 % of the lock screen card's,
measured with `magick compare -metric AE` on 2026-12-03.
