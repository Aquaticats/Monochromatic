# Music player README and gallery

Note 2026-11-04T22:23:58-05:00:
the program `cli-git-native` is renamed `monochromatic-git-policy-cli`,
the command word `git cli-git` becomes `git monochromatic-git-policy-cli`,
the settings file `cli-git.config.jsonc` becomes `monochromatic-git-policy-cli.config.jsonc`,
and the folders,
logs and service units that carry `cli-git` carry `monochromatic-git-policy-cli`
(the list is in `doc/planning/git-policy-cli-program-rename.md`).
The new names arrive with the first release after this date;
this repository switches its installed program and its settings file when it installs that release.
This record keeps the names of its time.

## Status

Note 2026-12-02T20:23:26-05:00:
the gallery is no longer current.
After the 2026-10-14 retakes,
desktop titles went from 22 px to 20 px and folder names and track titles from 16 px to 14 px
(`574de143f6`,
`1b078497b9`,
`9783adb90d`,
2026-10-22),
which every desktop image shows;
Settings gained the Licenses row on both apps (`3d28f6d4e2`,
`3523a92d1b`,
2026-10-18)
and the Text size group on desktop (`ac4285511f`,
2026-10-22);
Auto-play on select is on by default (D133,
`ad48e433e7`),
while the four Settings images and their alt text show it off;
the phone deck gained a side gutter and a gap above the mode control (`c1353556da`).
The desktop Settings images show both loose tracks at -26.0 dBTP,
not the -1.0 and -7.0 dBTP this record gives for them.
The README names version `0.1.0`,
while the newest release tag is `music-player-v0.1.13` (2026-10-23),
and its Install link names `Aquaticat/Monochromatic`,
which GitHub redirects to `Aquaticats/Monochromatic`.
On 2026-12-02 the owner asked to update the screenshots and present the app better;
the retake method and the README presentation are being settled with the owner,
and nothing about them is decided until this record says so.

The desktop gallery in `package/music-player/asset/readme/` is current.
It was retaken on 2026-10-13 from a release binary built at the repository head,
hosted in the nested Wayland compositor through the session helpers of the `desktop-e2e` package.
It holds twelve PNGs of the desktop app:
the two-pane window,
Search,
Settings and the track menu,
each in light and dark,
plus the key hint badges (dark),
the narrow player (dark),
the narrow folder list (light) and the empty library (light).

On 2026-10-14 eight of the twelve were retaken from a release build of commit `4e71750a22`
(the branch `feat/desktop-gallery-retake`,
which includes D125,
the removal of the folders panel scrollbar):
the two-pane window,
the track menu and Search in light and dark,
the key hint badges and the narrow folder list.
Those eight showed the scrollbar on the right edge of the folder list (wide window) or of the folder picker (narrow
window),
and the fresh frames differ from the committed ones only there and in the deck's elapsed time.
The track list scrollbar is unchanged and still shows.
The other four stay as committed:
a fresh Settings capture in light and in dark and a fresh empty-library capture were pixel-identical to the committed
files (zero differing pixels at a 3 percent color tolerance),
which also shows that the regenerated library and the
method reproduce the first gallery,
and a fresh narrow player capture in dark differed only in the elapsed time and the seek knob (131 by 44 pixels).
Playback started from the keyboard this time (`Alt+2`,
five `Down` taps,
`Enter` on `03 Paper Lanterns`)
instead of a click on a row,
then a click on the seek bar (to about 1:20) and a click on a folder row to move the focus
ring off the track row,
so the two-pane,
menu and Search frames carry no ring until the menu key or `Ctrl` brings it
back,
as before.
The routing proof showed one output stream with one link,
to the private null sink.
The library had to match the first gallery in three places that show on screen:
the root folder is named `Music`,
the nine tracks of `Aster Vale` keep the durations and peaks in the captions
(for example `03 Paper Lanterns` is 4:03 at 0.703 of full scale for -3.5 dBTP),
and the loose tracks `Amber Hour`
(29 seconds,
-1.0 dBTP) and `Lantern Season` (36 seconds,
-7.0 dBTP) feed the Settings preview.

The Android gallery holds eight PNGs of the Pixel 9 Pro Fold emulator (API 37,
host GPU) with a generated library of
invented artists:
the cover display (library light,
player dark,
Search light,
track menu dark,
Settings light) and the inner display
(two panes light and dark,
two-pane Settings dark).
Each was cropped to remove the status bar and gesture bar at native width,
with demo mode on while capturing.
Every earlier Android capture was removed because it predated the focus ring,
gray and menu decisions (D117 to D119)
or showed names from a private corpus and a carrier name.
Retake the Android gallery after any change to those surfaces,
with the facts in "Android captures".

On 2026-10-14 all eight screens were captured again from a debug build of commit `e02e74edec`
(the list focus ring changes of D117 and D120,
which put the first list row 3 dp higher),
with the same library,
key sequences and crops as the first gallery.
Only `android-cover-menu-dark.png` was replaced,
because it is the one image where a reader sees the change:
the ring on the playing row now sits just inside the row's edges,
and the menu's focus ring moved with it.
The other seven were kept as committed from the first gallery (a debug build of commit `c6a3f9fde2`,
2026-10-13):
`android-cover-settings-light.png` and `android-inner-settings-dark.png` were pixel-identical to the new captures
(at a 3 percent color tolerance),
and the library,
player,
Search and two-pane captures differ only by rows 4 to 7 pixels higher,
the letter rail and
the playing row's fill reaching the pane edge,
with no change in content or rings.
So the eight PNGs do not all come from one commit:
the menu image is from `e02e74edec` and the rest from `c6a3f9fde2`.
If a reader-visible difference in row offset ever matters,
the same-commit set is a retake of those seven.
No ring shows on the Search result or on any touch capture,
as D117 intends.

All twenty oids in the README were checked against the sha256 of their files after the retake and agree.
The R2 URL check task has not run,
since the objects reach R2 on push.

Later on 2026-10-14 `android-cover-search-light.png` was retaken from the debug build of branch
`feat/android-search-restyle` (the D126 restyle of the Search page:
header and status strip in the canvas tone,
a thin `outlineVariant` divider,
results with a round tonal glyph disc),
with the same library,
the key sequence `Ctrl+F`,
`lan` and `Back`,
and the cover crop `1080x2240+0+125`.
It is the only Android image that shows the Search page (checked with `rg` over the README and by viewing the other
seven:
they show the library,
player,
track menu and Settings pages,
where Search is only a header button).
The other seven were not retaken,
because none of them draws a surface that D126 changed.
The README oid of the new file equals its sha256 (`b83ee72ae828`),
and all twenty embedded oids were checked again.
The desktop Search images (`desktop-search-light.png` and `desktop-search-dark.png`) showed the old page until the
Slint port of D126 landed.

On 2026-10-14 both were retaken from the release build of branch `feat/desktop-search-restyle` (the D126 desktop port,
on top of `a228fca025`),
in the nested compositor,
with the invented 35-track library and accent `4E5E8B`.
The sequence was the one in "Sequence":
`Alt+2`,
five `Down` taps and `Enter` on `03 Paper Lanterns`,
which since D124
only selects the row,
so a second `Enter` on the current row started playback (a transport Play click would do the
same;
no row click),
then a click on the seek bar (to 1:21 and 1:23),
a click on the folder row to clear the focus ring,
the track menu (`Menu`,
`Escape`),
the hint badges (dark only),
`Ctrl+F` and `lan`.
The routing proof showed one output stream with one link,
to the private null sink.
The new frames differ from the committed ones only in the Search page (the right half) and in a 156 by 44 pixel
box of the deck (the elapsed time and the seek knob),
at a 3 percent color tolerance.
Two details of the method changed since the first retake:
the ui_state log line does not follow typing,
so wait with a
sleep after `type` and read the screenshot instead of `search_query`;
and the compositor's process lookup is
`pgrep --exact music-player`,
so a release binary copied under another name starts but is never found,
and the routing
proof then reports zero streams (keep the binary named `music-player`,
in its own directory).
The new files are `31bce84b95e2` (light,
58 502 bytes) and `3a69f0b9b347` (dark,
59 450 bytes) by their sha256,
the
README oids were changed to match (`git cli-git fix --policy markdown/autofix` did not rewrite anything),
and all
twenty embedded oids were checked against the files again (zero mismatches).
The R2 check task has not run,
since the objects reach R2 on push.

Later on 2026-10-14 two branches changed Android and desktop images that show the Settings list or the track rows.
The record in this handover says who retook what,
and the final state of each image.

The branch `feat/auto-play-on-select` (D129,
the Auto-play on select switch row) retook the four Settings images,
the only images that show the Settings list (checked with `rg` over the README and by viewing the others):
`desktop-settings-light.png` and `desktop-settings-dark.png` from a release build in the nested compositor (1000 by 800,
accent `4E5E8B`,
an invented 35-track library with root `Music`,
loose tracks `Amber Hour` and `Lantern Season`,
`Ctrl+Alt+S`,
keyboard ring on Track rows,
switch off),
and `android-cover-settings-light.png` and
`android-inner-settings-dark.png` from the debug build on a private copy of the Pixel 9 Pro Fold emulator
(headful,
host GPU,
demo mode on,
an invented 13-track library `ApsLibrary`,
the gear on each display,
crops
`1080x2240+0+125` and `2076x1964+0+110`,
default off on a fresh install).
The Android library is smaller than the first gallery's,
so the track counts differ in those two images.
The new sha256 values were `2848bc4d7c2d` (desktop light),
`44d7735d2401` (desktop dark),
`eafa459ad9fd` (cover) and
`ae30ec73e56a` (inner).

The branch `fix/android-row-text-alignment` (D130:
the track rows' box spans the pane and their text starts in the
column of the headings) retook `android-inner-two-pane-light.png` and `android-inner-two-pane-dark.png` from its debug
build,
on the invented 35-track library in demo mode,
with the same crop (`2076x1964+0+110`).
The committed pair showed the defect itself:
the row text 11 dp right of the subfolder headings and the playing fill
starting at the crease clearance.
`android-cover-player-dark.png` was compared with the fixed build instead of retaken:
the cover list region of the
fixed build is pixel-identical to the build before the change (zero differing pixels in four captures),
and the
committed image differs from it by the 4 to 7 px row offset and the playing fill starting about 8 px in from the
pane edge,
both recorded by the earlier retake and neither caused by this change.
`android-inner-settings-dark.png` was retaken there too,
for the template editor change of D130 (the field rows' text
moved 3 dp left under the `Fields` heading,
and the editor's hairlines now start at the pane edge),
with the same crop;
`android-cover-settings-light.png` shows only the Settings list,
which D130 does not touch,
so it was kept.
The new sha256 values were `164afb146209` (two-pane light),
`bdfe6255fecb` (two-pane dark) and `4155db09c791`
(Settings dark).
The elapsed time on the deck differs from the earlier captures because the invented track resumes where the previous
session left it.

After the two branches met,
`android-inner-settings-dark.png` showed only one of the two changes in each branch's
version (the D129 file had the switch row beside the old template editor,
the D130 file had the aligned editor and no
switch row),
so it was retaken once more from the debug build of the merged head `2285fca73c`,
with the invented
13-track library `ApsLibrary`,
demo mode,
dark appearance,
the gear on the inner display and the same crop.
It shows the Playback group with the Auto-play on select switch off,
and the aligned template editor (the field text
under the `Fields` heading,
the hairlines from the pane edge).
Its sha256 is `0d57342b59f5`,
so that is the final value for the inner Settings image;
the other three Settings images
and the two two-pane images keep the values above.
Every other Settings and track-row image of both branches was left as its branch committed it.
For all of them the README oids equal the sha256 of their files (all twenty checked after the merged retake,
zero
mismatches),
and `git cli-git fix --policy markdown/autofix` rewrote nothing.
The R2 check task has not run,
since the objects reach R2 on push.

Facts learned:
a file pushed to an emulator needs `scan_volume --arg external_primary` (no trailing dot) and a second
scan before `is_music` and `duration` are filled,
or the app reports an empty library;
an adb server started with
another `HOME` needs that `HOME` for `adb emu kill` (the console token lives there);
a debug APK built in another
Gradle home is signed with another key,
so `adb uninstall` first;
after `cmd device_state base-state 0` the cover
display needs `KEYCODE_WAKEUP` and `wm dismiss-keyguard` before a capture is not black.

On 2026-10-15,
after every gallery branch had been pushed to `main`,
`mise run
//package/config/lfs-r2-worker:check:markdown-urls` ran and printed `26/26 Worker object URLs verified`,
with every
embedded README gallery URL answering `ok`,
so the R2 URL check task has now run.
Opening the README on github.com
in a logged-out browser was not done.

Last updated:
2026-10-15.

## Owner answers of 2026-12-02T20:26:37-05:00

Given through the question tool in the session that recorded the note under "Status" of the same evening.

- Scope:
  retake every image,
  rework how the README presents the app,
  and fix in the app the weak spots the screenshots expose.
  The option named two:
  the mode button whose label is cut to `Shuffle Ast…ale`,
  and the Settings preview that picks a loose track whose Folder field reads `No value yet`.
  Any other weak spot is not covered by this answer and gets its own decision.
  The session had recommended leaving app changes out,
  because each is a design decision of its own.
- Capture:
  a committed task for each platform builds the invented library,
  drives the app,
  captures,
  crops,
  strips metadata and writes the PNGs into `package/music-player/asset/readme/`;
  desktop reuses the `desktop-e2e` session helpers,
  Android drives a private headful copy of the emulator over adb,
  and every image is still viewed before it is committed.
- Library:
  a richer invented library of generated tones with invented names:
  more artist folders spread across the alphabet,
  varied durations and true peaks,
  nested albums,
  and loose tracks at ordinary levels.
- Platforms:
  Linux desktop and Android only,
  as before;
  no macOS or Windows captures.

- README audience (answered 2026-12-02T20:28:53-05:00):
  people deciding whether to try the app come first.
  The first screen holds a short pitch,
  a hero image,
  a few highlights and a link to the downloads;
  the gallery follows,
  then the detailed behaviour,
  with build,
  architecture and contributing last.
- Staleness check (same time):
  none.
  The capture tasks are run again when someone notices the gallery is out of date;
  the session had recommended a recapture check before each release.

- Detailed behaviour (answered 2026-12-02T20:33:28-05:00,
  in the owner's words "The README has no length limits,
  but we shouldn't duplicate stuff either."):
  it stays in the README after the gallery,
  and nothing in it repeats what a component README holds;
  product behaviour lives in the package README,
  exhaustive commands and implementation detail in the component READMEs,
  linked rather than repeated.
- Gallery coverage (same time,
  "No length limits."):
  every user-visible state has an image in the README,
  with the strongest views first;
  no separate gallery page.
- Release (same time):
  one pre-release of the music player after the dependency update,
  the two UI fixes and the new gallery have landed and been verified.
- Mid-session additions by the owner:
  "It might also be broken on the current deps/stack.
  Update the app itself too."
  and "I also see some current screenshots looking pixelated or blurry."

- Library names (owner,
  2026-12-02T20:34-05:00):
  "The generated library should have CJK,
  extra short names,
  and extra long names."
- Sharpness,
  measured 2026-12-02T20:34-05:00 on the README's GitHub page (logged out,
  `agent-browser`,
  window 1280 CSS px
  wide at device pixel ratio 1):
  the 1000 px desktop images display at 861 CSS px,
  the 443 px narrow ones at 443,
  the 1080 px cover images at 861 (about 1790 tall),
  and the 2076 px inner-display images at 861;
  at 1920 CSS px the desktop images display at 1000.
  So on a display of ratio 2 the desktop images are stretched about 1.7 to 2 times and the cover images about 1.6 times,
  and even at ratio 1 the desktop text is resampled to 0.861 of its size.
  Every new image is to hold at least two of its pixels for each CSS pixel it is displayed at:
  desktop captures at scale 2 (`SLINT_SCALE_FACTOR`,
  read by `i-slint-backend-winit` 1.19.1 in `winitwindowadapter.rs`),
  and Android images displayed smaller than their panel width,
  by a means the visual round decides.

- Image format (owner,
  2026-12-02T20:37:56-05:00,
  answering the sharpness question):
  "3px per displayed px,
  and we're supposed to convert them to avif and find the best settings."
  Each image holds at least three of its pixels for each CSS pixel it is displayed at,
  so a capture's scale follows from its displayed width
  (a 1000 px wide desktop window at scale 3,
  an ultrawide window at scale 1).
  github.com displays an AVIF served by the LFS worker:
  on 2026-12-02T20:41:54-05:00 a throwaway branch (`test/music-player-avif-readme-render-probe`,
  deleted afterwards) showed an AVIF from the worker through GitHub's image proxy at its natural width of 1000,
  beside a PNG control that also loaded,
  and the worker answered `content-type: image/avif`.
  The same 1000 by 800 image measured 21,819 bytes as AVIF (avifenc,
  quality 80,
  4:4:4) against 90,138 bytes as PNG.
- AVIF settings (2026-12-02T20:48:41-05:00):
  SSIMULACRA 2 (`ssimulacra2_rs`,
  added to the toolchain lock as a cargo tool) scores each candidate against the PNG capture,
  and the settings kept are those of the smallest file scoring at least 90.
  The encoder is `avifenc` of the system `libavif` package,
  as the desktop runner already depends on the system ImageMagick.
- Devices and windows (owner,
  2026-12-02T20:39-05:00:
  "The screenshots should also demonstrate how it works on foldables,
  ultrawides,
  small Androids,
  and the like.";
  picks at 2026-12-02T20:48:41-05:00):
  desktop in the standard two-pane window,
  the narrow window,
  an ultrawide window (3440 by 1440),
  a portrait monitor (1440 by 2560) and the smallest window the app allows;
  Android on the Fold's cover display,
  its inner display,
  the Fold half-opened in tabletop posture,
  a 360 dp phone,
  and a phone in landscape.
  No tablet and no Android desktop windowing.
- Dependencies (owner,
  2026-12-02T20:29-05:00:
  "It might also be broken on the current deps/stack.
  Update the app itself too."):
  Rust crates are already current,
  because `rust-catalog.toml` gives each a `>=` floor and the daily update moves the locks;
  the Android stack is pinned and is bumped to the newest stable releases,
  as `f1ed74dafc` did before
  (on 2026-12-02 AGP 9.4.1 against 9.5.3,
  Kotlin 2.4.21 against 2.5.0,
  Gradle 9.8.1 against 9.9.3,
  Compose BOM 2026.09.00 against 2026.12.00);
  `targetSdk` stays 36 for the reason `app/build.gradle.kts` gives.
  On the current locks the desktop release build,
  unit tests and clippy passed,
  and the Android debug build,
  unit tests and lint passed.
  The desktop end-to-end runner cannot find the compositor:
  `package/music-player/desktop-e2e/src/compositor-path.ts` asks `mise where`,
  while tools are now installed by `mpm-shadow` under `~/.local/share/monochromatic-dev/toolchain/`
  and linked from `.cache/toolchain-bin/`,
  so the runner and its README's install text need updating.

- Measured on 2026-12-02 for the visual round (each probe ran on a throwaway setup and was removed):
  - GitHub's README column is at most 1012 CSS px wide (window 1440 to 2560 CSS px wide,
    blob and tree views alike) and 861 at 1280;
    a Markdown image displays at the smaller of its natural width and the column,
    so a scale-3 capture of a narrow window,
    the 360 px smallest window,
    the portrait monitor,
    a phone or the cover display would display stretched to the column;
    only an explicit HTML width or a composite canvas keeps three image pixels per displayed pixel for those.
  - On github.com (throwaway branch `test/music-player-readme-html-image-probe`,
    deleted afterwards) `<img width="400">` displayed at 400 CSS px,
    and a `<picture>` with `prefers-color-scheme` sources showed the dark AVIF to a dark-scheme browser and the light
    one to a light-scheme browser,
    both through GitHub's image proxy.
  - `lint:monochromatic-lint` reports no finding for `<img>` or `<picture>`,
    and its `markdown/lfs-image-url` rule and the `markdown/autofix` policy read Markdown images only:
    a relative `<img src>` naming an LFS file was neither reported nor rewritten (control:
    a relative Markdown image on the same page was reported and rewritten).
    Extended on 2026-12-02 (`78673d8bf3`):
    the rule,
    and so `markdown/autofix`,
    now read an `img`'s `src` and the `srcset` URLs of an `img` and a `source`
    through a tokenizer,
    in HTML blocks and inline HTML,
    with one test per form and a control that fails without the change.
    The task's Dylint warm step fails to compile `dylint_linting` 6.4.0 on nightly-2026-11-30
    (`ErrorOutputType` is private),
    and the task goes on without it.
  - The nested compositor 0.6.3 renders at an output scale (`--scale`,
    0.5 to 3) and serves a private appearance
    portal (`--color-scheme`,
    `--accent-color`);
    `--size 1000x800 --scale 3` gave a 3000 by 2400 capture of the release build,
    with CJK names drawn by Noto CJK.
  - The desktop window's smallest width is 360 px (`desktop-app/ui/app_window.slint`,
    `min-width`),
    with no smallest height.
  - The desktop end-to-end suite with `E2E_COMPOSITOR` naming the installed compositor:
    120 passed,
    3 failed,
    1 not injectable;
    each of the three failed again when run alone (`E2E_ONLY`):
    `row/ctrl-shift-c` (the nested clipboard stayed empty),
    `browse/ctrl-shift-o` (no folder dialog window appeared,
    with `zenity` and the portal both found),
    and `click-through/toast-wide` (timed out).
    The suite's default library generator is `~/temp/agent/agent-scale/make-scale-library.ts`
    (`desktop-e2e/src/config.ts`),
    a scratch path that expires;
    the suite then falls back to its built-in library.

- Coverage (2026-12-02T21:13:15-05:00):
  every user-visible state once on its main device (desktop standard or narrow window;
  Android cover or inner display),
  plus the player and Search on each other window shape and Android setup;
  about 45 images per colour scheme.
- Review route (same time):
  Pi on DeepSeek only re-reviews the design before the owner confirms it;
  no Sonnet gate read.
- Adoptions kept (same time):
  the Android stack bump to newest stable,
  `avifenc` from the system package,
  the caption tone and the window sizes.
  `targetSdk`:
  the owner answered "My Pixel 6 is connected,
  check if targetSdk can be bumped."

- Pixel 6 check of `targetSdk` 37 (2026-12-02T21:15:32 to 21:17-05:00,
  on the owner's phone,
  Android 17,
  API 37,
  with the installed music player 0.1.13,
  `targetSdk=36`):
  with `cmd audio set-hardening enable`,
  which applies the API 37 background-audio rules to every app whatever its target,
  playback started by a media key while the app was visible kept advancing for 20 s on the home screen,
  paused from the background,
  and resumed from the background on a media key after 20 s paused;
  the app held a `mediaPlayback` foreground service (media3),
  and `dumpsys audio` logged no `AudioHardening` line for the app
  (its section did log lines for the shell's volume calls,
  so the probe can show a block).
  The owner heard the background playback.
  Not covered:
  the next track starting by itself at a track's end in the background,
  and the notification or lock screen buttons after the process was killed.
  (Audio focus regained after a call was listed here too;
  the owner ruled it out on 2026-12-03:
  "not in scope,
  ever",
  D140.)
  So `targetSdk` moves to 37 in the update,
  and those paths are run on the Pixel 6 with a debug build installed beside the release
  (`-PdebugApplicationIdSuffix=.debug`),
  never over it:
  the installed build looks release-signed (not debuggable,
  installed when v0.1.13 was published).
  Phone restored:
  playback paused,
  hardening override cleared (`mHardeningOverride=0`),
  media volume 10.
  Tool quirks:
  `doc/troubleshooting/android-17-audio-hardening-shell-commands-on-a-pixel-6.md`.

- Gallery layout (2026-12-02T22:19:09-05:00):
  the owner delegated it,
  in the owner's words "I'm delegating the full creative options to you,
  and don't omit anything.",
  answering the form `package/music-player/design/questions/readme-presentation.html`.
  The session's picks,
  each keeping every view and both schemes in sight:
  the hero is the desktop window beside the Fold cover display,
  following the reader's colour scheme through `<picture>` (form option 1A);
  every view shows light and dark as two full-size images,
  stacked (2C),
  because a `<picture>` per view would hide one scheme from each reader and the owner set no length limit;
  narrow windows and phones show light and dark side by side near true size in one image (3B);
  and a row of three accents (#4E5E8B,
  #2563EB,
  #0F766E) shows the accent-derived theme (4A).
  The hero's `<picture>` needs `markdown/lfs-image-url` and `markdown/autofix` to read HTML images,
  which they do since `78673d8bf3`.
- Opening the form with `xdg-open` started Calibre,
  which the owner called a defect of the browser selector;
  its install task now makes it the default for every type its desktop entry declares (`0abc9309ea`),
  and at 22:21:45 the form went through the selector to Helium.

- UI fixes (owner,
  2026-12-02T22:49-05:00,
  answering `package/music-player/design/questions/ui-fix.html` in plain text:
  "No,
  I meant 1A,
  2 expand,
  but the outside of the modes selector should always align with the outside of 0:04 and
  3:47,
  and 3A 4A 5 Hide label of \"Open folder\" when hiding it would cause the folder title to fit."):
  recorded as D135 to D139 in `package/music-player/design/decisions.md`,
  D136's one-row switch (unchanged from today) and D139's literal reading (the label hides only when the whole title then
  fits) were confirmed by the owner at 22:52.
- The desktop end-to-end runner finds the compositor on `PATH` (`1d83d06e33`);
  its run without `E2E_COMPOSITOR` logged `compositor /home/user/Monochromatic/.cache/toolchain-bin/monochromatic-nested-wayland-session`.

- Desktop end-to-end failures,
  diagnosed 2026-12-02T22:55-05:00 from the run without `E2E_COMPOSITOR`
  (120 passed,
  3 failed,
  1 not injectable):
  - `row/ctrl-shift-c` is an app defect on Wayland sessions without X11:
    the app logged `feedback message shown in the window id=error-1 kind=Error` at the copy.
    `copy_text` (`desktop-app/src/ui_files.rs`) uses `arboard` 3.7.0 with no features,
    and `arboard`'s `Clipboard::new` (`src/platform/linux/mod.rs` lines 132 to 149 of that release) tries the Wayland
    data-control clipboard only under its `wayland-data-control` feature,
    else X11,
    which the nested session (and a desktop without XWayland) does not have.
    With the feature its default wait is `foreground(false)` (`wayland.rs` line 65),
    so the copied text outlives the `Clipboard`.
    Fixed (`arboard` with `features = ["wayland-data-control"]` for the Linux build,
    with its lock entries):
    after it `row/ctrl-shift-c` and `click-through/toast-wide` each passed alone in the nested session
    (1 passed,
    0 failed),
    where every earlier run of this evening had failed them.
  - `click-through/toast-wide` follows from the clipboard failure:
    the check raises its toast with `Ctrl+Shift+C` and waits `NOTICE_GONE_MS`,
    5,200 ms (`desktop-e2e/src/wide-interaction.ts` line 71),
    sized for the "Copied" toast,
    before its control click on the row under it;
    the failed copy raised an Error toast instead (`id=error-6 duration_ms=10760` at 03:49:59),
    still showing at the control click,
    so the row could not answer.
    A run after the clipboard fix is the check of that.
  - `browse/ctrl-shift-o`:
    `rfd` found no `org.freedesktop.portal.FileChooser` on the nested session's private bus (`UnknownInterface`),
    fell back to `zenity`,
    which returned no folder after 2.4 s,
    and the app reported a cancel.
    A gap of the nested test session,
    not shown to be an app defect.
    A probe at 2026-12-02T23:22-05:00 ran `zenity --file-selection --directory` (zenity 4.2.2,
    gtk4 4.24.2) as the only client of a headless nested session:
    it stayed alive for the 6 s the session ran,
    drew no window (the screenshot at 6 s is the empty background),
    and printed only `gvfs` warnings until the session's end (`Lost connection to Wayland compositor`).
    Not yet known:
    why GTK maps no window there,
    and why the app's `rfd` saw "no folder" after 2.4 s in the suite.
    Next:
    either the nested compositor serves an `org.freedesktop.portal.FileChooser` stand-in on its private bus
    (as it serves the appearance portal),
    or the check accepts the zenity route once a zenity window is shown to map;
    the compositor is `package/nested-wayland-session`'s to change.

- Pi reviews (owner,
  2026-12-02T23:16-05:00):
  "For this session,
  treat any pi review as non-blocking.
  Lets continue."
  The design review run goes on;
  its findings are folded in when it reports,
  and implementation starts without waiting for it.

Adopted without a question,
because the facts decide them:
every image is retaken from one commit
(all twenty are stale for the reasons under "Status"),
and the README's version and Install link are corrected.

## Goal

`package/music-player/README.md` is the product and contributor entry point.
The component READMEs keep exhaustive commands and implementation detail.
The gallery shows the current committed applications only,
never a Claude Design export,
and it covers every discrete user-visible branch at least once rather than every combination of dimensions.
The README states the availability as under active development,
with pre-release downloads and a build from source.
It must not imply that the repository extraction in `doc/planning/music-player-repository-extraction.md` has happened.

## Desktop capture method

The capture scripts lived in `${HOME}/temp/agent/readme-shots/`,
which is scratch and is not kept.
Rebuild them from this description.

### Library

A small script writes mono 16-bit WAV tones at 22 050 Hz (a sine with its fifth and a slow tremolo) into invented
artist folders,
thirty-five files in all:
one artist with two albums (nine tracks),
twelve more artist folders of one to three tracks each,
and three loose tracks directly in the root so the virtual letter folders appear.
A second,
empty directory serves the empty-library capture.
No real library,
name or path is ever used.

### Session and audio

`startSession` in `package/music-player/desktop-e2e/src/session.ts` takes the window size,
the color scheme,
an
accent,
the library and a label.
It starts the nested compositor with the release binary in a transient systemd user unit and returns helpers:
`waitState`,
`click`,
`tap`,
`chord`,
`down` and `up`,
`type`,
`last` and `shot`.
The accent was `4E5E8B`.
Its config names the app directory,
the compositor path,
the release binary,
a scratch root and an output root.
`createNullSink` and `currentRouting` in `src/pipewire.ts` give a private PipeWire null sink and prove that the app's
output streams link only to it.
Check the routing once after starting a track.

### Sequence

Wide window,
1000 by 800 pixels:
wait for the player state,
wait about four seconds for the analysis to settle,
play `03 Paper Lanterns` (the first
gallery clicked its row;
the 2026-10-14 retakes used `Alt+2`,
five `Down` taps and `Enter`,
because a click on an
unselected row only selects it,
then,
since D124 made Enter on an unselected row select as well,
a second `Enter` on the
current row to play),
click the seek bar at (190,
648) for about 1:20,
click the
folder row at (100,
118) to clear the focus ring,
and take the two-pane shot.
Wait for the intended `ui_state` (`waitState`,
or a poll of `last` for the latest line,
since `waitState` without
`after` also matches older lines) before every shot.
Then `Alt+2`,
five `Down` taps and `Menu` for the track menu shot,
`Escape`,
hold `Ctrl` for 900 ms for the badge shot
(dark only),
`Ctrl+F` and type a short query for Search,
`Escape`,
and `Ctrl+Alt+S` for Settings.

Narrow window,
443 by 900 pixels:
play a row for the player shot,
then press the folder button for the folder list shot.
The 2026-10-14 retake played from the keyboard,
clicked the seek bar at (172,
748),
clicked the folder button at
(60,
28) for the folder list shot,
then clicked the `Aster Vale` row at (110,
118),
which closes the picker with no
focus ring on the track row,
for a player frame to compare with the committed one.

Empty library,
1000 by 800 pixels,
light only.

Click coordinates were fixed pixels fitted to the layout at capture time,
so find them again after a layout change.

### Finishing and limits

Convert each shot with `magick <in> -strip -define png:exclude-chunks=date,time <out>` into
`desktop-<state>-<scheme>.png`,
and read every image in full before committing it.

The nested compositor draws no desktop title bar and no KDE taskbar progress,
so those shell-owned states are not in the gallery.
The Slint embedded MCP server returns a black screenshot from a live winit FemtoVG session,
so use compositor screenshots,
as recorded in `doc/troubleshooting/slint-mcp-winit-femtovg-screenshot.md`.
Starting and loading indicators do not last long enough for a stable frame and are left out as intermediate frames.

## Android captures

These facts held for the earlier gallery and are the starting point for the next one.

- The SDK lists one AVD,
  `Pixel_9_Pro_Fold`.
  Emulator 37.1.11 crashes with software rendering during boot,
  so launch it with host GPU rendering,
  read-only,
  with no
  snapshot and disposable state,
  and never wipe the retained AVD data.
  Details:
  `doc/troubleshooting/android-emulator-37-software-renderer-sigsegv.md`.
  The generated `hardware-qemu.ini` can record a stale renderer,
  so pass the verified arguments explicitly.
- The inner display is 2076 by 2152 at density 390 and the cover display is 1080 by 2424.
  `cmd device_state` lists `CLOSED`,
  `HALF_OPENED`,
  `OPENED` and `REAR_DISPLAY_MODE`.
  Read it before each fold capture to confirm the posture.
- A synthetic FLAC library of 120 tracks in ten folders was accepted by MediaStore and by the folder grant.
  Remove stale copies in another format first.
- The media notification and the lock screen need `POST_NOTIFICATIONS` granted in the disposable state.
  Crop those captures to the application-owned media cards.
- Crop app captures to exclude the status bar and the navigation bar,
  which can carry a carrier name.
- Unfolded and tabletop captures looked the same because the app ignored the fold.
  The app now reads the fold through WindowManager (D110),
  so capture both postures again.

### Method of the gallery

These facts held for the 2026-10-13 gallery and its 2026-10-14 retake.
The scripts were scratch and are not kept,
so rebuild them from this description.

- Launch the emulator headful on the host GPU as its own systemd user unit,
  from a private reflink copy of the owned
  AVD (never the owned AVD),
  with its own emulator ports and adb server port.
  Delete `/sdcard/Music/RealAppTest` from the copy,
  push the invented library,
  and rescan with
  `content call --uri content://media/external_primary --method scan_volume --arg external_primary`.
  Query MediaStore afterwards:
  only the 35 invented rows may exist.
- The library is the generator of the desktop gallery (35 mono WAV tones,
  `Aster Vale` with `Salt Garden` of six
  tracks and `Night Ferry` of three,
  twelve more artist folders,
  three loose tracks).
- Build the native engine with `mise run //package/music-player/android-app:build:native` on the host,
  then
  `./gradlew :app:assembleDebug --no-daemon` in a capped container.
  Install the APK,
  and grant `READ_MEDIA_AUDIO` and `POST_NOTIFICATIONS`.
- Demo mode:
  `sysui_demo_allowed 1`,
  then the `com.android.systemui.demo` broadcasts for a 12:00 clock,
  full battery,
  one Wi-Fi icon,
  no mobile,
  no notifications.
  The crop below removes the bars anyway,
  so demo mode is the second layer.
- Switch panels with `cmd device_state base-state 2` (inner) or `0` (cover),
  and the scheme with `cmd uimode night`.
  Capture each display with `screencap -d <display id>` (inner `4619827259835644672`,
  cover `4619827551948147201`),
  force-stop and cold start the app before each screen,
  and take the capture only after a wait.
- Per screen:
  select `Aster Vale` and tap `01 Open Window` to play it;
  cover library is the folder button after that;
  track menu is `Alt+2`,
  `Menu`,
  `Down` three times and `Up` once,
  which puts the ring on Start shuffle from here;
  Search is `Ctrl+F` and the text `lan`,
  then `Back` to close the
  keyboard;
  Settings is the gear.
- Crops at native width:
  the cover display `1080x2240+0+125` of the 1080 by 2424 capture and the inner display
  `1964` high from `+110` of the 2152 capture.
  The status bar's frame is 136 pixels tall on the inner display and its icons end near row 105;
  the navigation bar starts at row 2074 on the inner display.
- Finish with `magick <raw> -crop <geometry> +repage -strip -define png:exclude-chunks=date,time <out>` and confirm
  that the file has only `IHDR`,
  `IDAT` and `IEND` chunks.
- Compare a new capture with the committed one at a 3 percent color tolerance:
  the deck's elapsed time always differs,
  so judge by where the differing pixels are.
- Restore the guest afterwards (demo mode off,
  night mode and posture back to the recorded values),
  then `sync`,
  wait
  8 seconds,
  `sync`,
  `adb emu kill`.

## Privacy and capture rules

- Use generated names and audio,
  disposable app state and storage,
  and never the user's real library.
- Inspect every region of every image,
  and mask or remove notifications,
  account names,
  host paths,
  device
  identifiers and unrelated windows.
- Strip image metadata,
  and do not capture audio.
- Confirm the intended rendered state before each capture:
  finished input is not a finished frame.
- End the nested compositor units and any emulator processes after the captures.

## Images on GitHub

The PNGs are Git LFS objects stored on the R2 worker,
and GitHub cannot render those from a relative link.
The full record is `doc/planning/lfs-readme-image-rendering.md`.

- The raw URL of an R2-only object returns the pointer text,
  and `media.githubusercontent.com` returns 404.
  The README therefore embeds `https://monochromatic-lfs.aquaticat.workers.dev/<oid>/<repo path>`.
  The host changed from `an1298.workers.dev` on 2026-10-01.
- Write a relative image link and commit.
  The `markdown/autofix` policy of `git-policy-cli` (rule `lfs-image-url` of the markdown linter) puts the Worker URL
  into the committed file,
  and a replaced image gets its new oid the same way.
  The working tree keeps the relative link until you check the file out again.
- The objects reach R2 on push,
  so the URLs resolve only afterwards.
  `mise run //package/config/lfs-r2-worker:check:markdown-urls` sends a `HEAD` request for every embedded URL and
  asserts status 200,
  an image content type,
  and the pointer's size.
- On 2026-10-13 the oid in each of the twelve desktop README image URLs equals the sha256 of its file,
  and so does each of the eight Android ones.
  On 2026-10-14,
  after the menu image was replaced,
  all twenty embedded URLs were checked against their files again.
  The markdown autofix did not rewrite the link inside the commit,
  so running
  `git cli-git fix --policy markdown/autofix -- package/music-player/README.md`
  wrote the new oid into the working tree,
  and a second commit recorded it.

## Next actions

Rewritten 2026-12-03T20:30-05:00.
Music player 0.1.14 is published (`music-player-v0.1.14`,
run 47237815617;
one download verified by checksum and attestation),
with the dependency update,
D135 to D139,
E3,
playback resumption and the new gallery and README.
What is still open:

1.  Gallery coverage:
    the gallery has 32 images per colour scheme against the owner's "about 45" and "every user-visible state";
    round `music-player-readme-gallery-complete-coverage-2026-12-04` inventories every state,
    captures the missing ones (feedback messages,
    the trash flow,
    the Android notification and lock-screen cards among them),
    fixes the capture list's stale "What is not here" text,
    and adds the images to the README.
    After it merges,
    the session runs `markdown/autofix` with the linter built from main,
    the URL check,
    and a logged-out look at github.com (pairs side by side,
    three image pixels per CSS pixel).
2.  The folder dialog in the nested session:
    `browse/ctrl-shift-o` fails on every end-to-end run;
    round `nested-wayland-session-file-chooser-dialog-maps-2026-12-04` diagnoses why a GTK window does not map there and fixes it.
3.  The `cargo:ssimulacra2_rs` toolchain row (`2d2e8cbf2d` on `feat/toolchain-cargo-rows-install-without-default-features`)
    waits for an `mpm-shadow` release that decodes `cargoNoDefaultFeatures`;
    unit `wait-for-mpm-shadow-release-carrying-cargo-no-default-features-2026-12-03` records the tag
    in `~/temp/agent/mpm-shadow-release-carrying-cargo-no-default-features-wait-2026-12-03/keep/release-tag.txt`.
4.  `markdown/autofix` for HTML images needs a `monochromatic-lint` release newer than 0.5.2-alpha.31;
    until then the session runs the linter built from main for that step.
5.  Owner answers of 2026-12-03T21:00:36-05:00,
    to the questions asked through the question tool:
    the AVIF bar becomes 85 ("Change the bar to 85.",
    a free-text answer in place of keeping 90 or scoring at display size);
    E3's 7.5 mm hinge floor stays;
    the four smaller veto-open choices stay
    (all recorded in `package/music-player/design/decisions.md` under E3,
    D135 and D139);
    the two Pixel 6 checks are skipped for now,
    so a media Play key with nothing saved stays untested in the published 0.1.14,
    and `EM1`'s `--one-device` server is not yet shown to leave the phone alone.
    The bar change is built after the coverage round (item 1) ends,
    in its worktree,
    where its captures are:
    `SSIMULACRA2_THRESHOLD` in `package/music-player/readme-gallery/src/avif-settings.ts` becomes 85,
    with the package README,
    the task description,
    the capture list's generated text and the unit test that names the value,
    and `mise run //package/music-player/readme-gallery:avif` re-encodes every image.
6.  Smaller items found on the way:
    `capture:android` does not build the APK it installs;
    Robolectric's API 37 colour captures differ from API 36 (the unit tests render at 36,
    `doc/troubleshooting/robolectric-api-37-pixel-captures-differ-from-api-36.md`);
    `doc/runbook/release-the-music-player.md` still names `Aquaticat/` URLs and the old mise route for the Android job.
7.  This handover is a log of the work;
    once items 1 and 2 land,
    its owner answers move to a decision record,
    its measured facts to the package docs and troubleshooting pages,
    and it keeps only what is open.

## Work log through 0.1.14

The previous next actions,
kept whole until each durable fact in them has moved to its canonical doc
(owner answers to `package/music-player/design/decisions.md`,
measurements to the package docs,
tool behaviour to `doc/troubleshooting/`);
item 7 of the next actions tracks that move.

Written 2026-12-03T00:13-05:00 after the cross-vendor review
(`~/temp/agent/music-player-readme-gallery-design-cross-vendor-review-2026-12-02-scratch/keep/report.md`,
scratch;
its findings that change the design are recorded here and in D135 to D139).

1.  Merged on 2026-12-03 at about 02:14 -05:00:
    the LFS rule round (`3dfe64d621`),
    the Android stack round (`e7cf446bd8`;
    Material3 is stable 1.5.0 because the pre-release pin's reason is gone,
    and the unit tests render on Robolectric's API 36 jar,
    `doc/troubleshooting/robolectric-api-37-pixel-captures-differ-from-api-36.md`)
    and the Android D135 to D139 round (`438bb118c7`;
    the shared transport line untouched,
    which the owner then chose:
    "Align only on its own row",
    recorded in D136).
    The desktop D135 to D139 round merged as `7a47d200cf` (2026-12-03T04:29-05:00;
    1652 tests passed,
    clippy clean,
    e2e 122 passed with only `browse/ctrl-shift-o` failing on the nested session's dialog gap),
    and D18 keeps the one D136 note that matches the owner's choice.
    The prototype worktree is removed;
    its branch `test/music-player-ui-fix-variants-prototype` stays,
    because D135 and this record cite its commit `8a508ca0c0`.
    Still running:
    Pi writer rounds,
    each in its own worktree under `.claude/worktrees/` and its own unit `pi-<name>`:
    `linter-lfs-image-url-reads-html-images-2026-12-02` (the LFS rule and autofix read `<img>` and `<source srcset>`);
    `music-player-android-build-stack-to-newest-stable-and-target-sdk-37-2026-12-02`;
    `music-player-desktop-app-d135-to-d139-2026-12-02`;
    `music-player-android-app-d135-to-d139-2026-12-02`;
    `music-player-readme-gallery-tooling-2026-12-02` (new package `package/music-player/readme-gallery`:
    the library generator,
    the desktop capture task,
    the AVIF settings search with `ssimulacra2_rs`).
    The session reads each report,
    fixes what is wrong and merges.
2.  Sharpness,
    from the review:
    every image holds at least 3 of its pixels per CSS pixel it is shown at,
    against GitHub's column of at most 1012 CSS px.
    Desktop windows are captured at least 1012 px wide with the compositor's `--scale 3`
    (one mechanism;
    `SLINT_SCALE_FACTOR` is not used),
    so a full-width image is at least 3036 px wide;
    an image narrower than 3036 px (the narrow-window pair,
    every Android image) carries an explicit HTML `width` of a third of its pixel width,
    which needs step 1's linter round.
3.  Android captures,
    after its D135 to D139 and stack rounds land:
    the Fold's cover and inner displays from the private AVD copy;
    a 360 dp phone from a new AVD on the installed Android 37.2 image with the `Nexus 5` device definition (360 dp);
    phone landscape by `adb emu rotate` on that phone;
    the tabletop posture by `adb emu posture 2`,
    confirmed with `dumpsys device_state`,
    after E3 (tabletop-c) is built on Android:
    the owner answered "Build E3,
    then capture" on 2026-12-03.
    The round on branch `feat/music-player-android-app-e3-tabletop-crease-row` (unmerged) built E3 differently:
    rows stay put and a row touching the hinge has its text hidden
    (in its capture "Idol Corruption" and "KillerToy" are blank),
    with the 110 px band floor from D110 (adopted,
    veto open),
    and only the track list handles the hinge
    (the folder row "Cynic · Cytus Sound Team · Cö shu Nie" and the rail's "J" sit on it,
    painted).
    Asked 2026-12-03T06:10-05:00;
    the owner answered "Row hops the hinge,
    but only the edge of text avoids hinge"
    and "All text keeps off the hinge",
    recorded as E3's amendment.
    A new round builds that shape on top of the first round's branch (its band reading,
    floor and debug host stay),
    then the tabletop capture follows.
    Merged as `20710fb077` (2026-12-03T11:03-05:00;
    build,
    1,461 unit tests with Robolectric wiring cases on real pixels,
    lint and detekt green);
    the gallery round's tabletop frames are its first look on the emulator,
    and the session reads them before the README uses them.
4.  One capture shows D137's "None for this track":
    the template editor over a library of loose files only,
    where D138 falls back to tracks without a folder.
5.  The Pixel 6 runs of the paths the targetSdk check left out,
    2026-12-03T04:34-05:00 to 04:36-05:00,
    with the `.debug` build at targetSdk 37 beside the release
    (script `~/temp/agent/pixel-6-target-sdk-37-background-paths-2026-12-03/check2.ts`,
    scratch;
    media volume lowered to 0 and restored to 11,
    the temporary tone folder and the debug build removed,
    the release app still installed):
    -   the next track at a track's end with the app in the background:
        works (`zz check 1` to `zz check 2`,
        state PLAYING;
        no audio hardening line for the app);
    -   Play after the system kills the paused app:
        fails;
        Android restarted the process at once,
        the restarted session held nothing (state NONE),
        and the media Play key started nothing,
        because the app implements no playback resumption
        although D86 restores folder,
        track and position at launch.
        Fixed by `89e8c23907` (2026-12-03T06:14-05:00:
        `onPlaybackResumption` from `SessionStore`,
        the set-media-item command and a manifest media-button receiver,
        both of which media3 1.11.1 requires);
        the session repeats the run on the merged build.
        On the device the merged fix still plays nothing (2026-12-03T06:23-05:00):
        the media key reaches the app and the saved track loads paused in the engine,
        but the player media3 sees reports no rows,
        so media3's play acts on an empty queue;
        the same writer round fixes that from the app's own log.
        Fixed by `a517c1c38d` (2026-12-03T08:06-05:00):
        the empty player reported idle,
        and the streaming scan's first batch unloaded the resumed track;
        now the resumed track stays loaded and the player shows it while the scan runs.
        The device repeat at 2026-12-03T08:12-05:00 (through the Android capture round's adb server,
        which had claimed the phone;
        `doc/troubleshooting/adb-server-of-an-emulator-run-claims-the-owners-usb-phone.md`):
        the restarted session showed the saved track "zz check 2",
        and the media key played it from the saved second to its last frame
        (`dumpsys media_session`:
        `state=PAUSED`,
        `position=8019`,
        the track's whole length;
        the log holds `track ended; advancing` 2.6 s after the key).
        Nothing could play after that:
        the queue names no current track while the scan has not listed the saved one,
        so `stopAtScopeEnd` readied nothing,
        and the engine keeps its ended state until a load or a seek,
        so every later Play opened its gate into an empty ring,
        silently.
        The same writer round read that log:
        the play was honoured
        (the resumed 8 s tone played from 5.45 s to its end before the check looked),
        and the defect was every later Play into an ended engine;
        fixed by `b007c1b257`
        (the combined Android check after it is green:
        build,
        1,441 unit tests,
        lint,
        detekt).
        Verified on the Pixel 6 at 2026-12-03T08:53-05:00 (debug build of `main` at targetSdk 37,
        a 60 s second track):
        track 1 advanced to track 2 in the background,
        and after a pause and `kill -9` of the process the media Play key resumed "zz check 2",
        state PLAYING,
        in the restarted process;
        no audio hardening line for the app;
        the phone restored (volume 11,
        test folder and debug build removed,
        release app installed).
        A run before it through another round's adb server lost the phone mid-run when that server ended
        and left the volume at 0 with the test folder and debug build on the phone;
        the session restored all three at 08:50,
        and the script now stops before changing anything when its first read fails.
        `a517c1c38d` had already made the player show the resumed track:
        the snapshot reports it as its one item while the queue names no current track,
        named by the display path the session saves beside the track's URI,
        and a scan batch that does not hold it no longer unloads it.
        On branch `fix/music-player-android-app-playback-resumption-on-the-device`
        (unapproved and non-final),
        `stopAtScopeEnd` seeks the ended resumed track back to its start when the queue has nothing to ready,
        and the one play of the deck and the media session seeks to the start first when the playhead sits at the end.
        The repeat should hear the saved track from the saved second,
        see `dumpsys media_session` report `state=PLAYING` with the track's title,
        and,
        after the track's end,
        find it readied at 0:00 where the next Play starts it.
        The first repeat (2026-12-03T06:16-05:00) stopped before any step:
        the phone was dozing behind its lock screen,
        and nothing on it changed;
        the combined Android check on `main` after the merge was green
        (build,
        1,431 unit tests,
        lint,
        detekt).
    -   Audio focus after a call:
        not checked and never to be;
        the owner,
        2026-12-03:
        "not in scope,
        ever" (D140).
    Two lessons for the script,
    kept here because they cost runs:
    `cmd media_session volume --set` is accepted and ignored on this Pixel (keys work);
    and `am kill` leaves a process with a foreground service alive,
    so the kill is `run-as <package> kill -9 <pid>`.
5a.
The toolchain round for `ssimulacra2_rs` (2026-12-03T08:05-05:00):
    its decoder half merged as `99faab99d3`
    (a cargo row may set `cargoNoDefaultFeatures`,
    honoured by mpm-shadow's `cargo-binstall` route and CI's cargo installs);
    a scratch install with the flag built `ssimulacra2_rs` 0.5.2 and scored a lossless pair 100.00.
    The row itself (`2d2e8cbf2d` on `feat/toolchain-cargo-rows-install-without-default-features`) waits for an `mpm-shadow` release
    whose tag contains `99faab99d3`:
    the installed 0.2.7-alpha.32 refuses the unknown field,
    so merging the row first makes every `toolchain:*` task exit 2
    (the round's report;
    `doc/troubleshooting/mpm-shadow-0-2-0-rejects-the-tagprefix-plan-field-in-an-existing-checkout.md`,
    the 2026-12-03 section).
    The session does not release `mpm-shadow` itself:
    `main` carries 192 commits of other sessions' `mpm-shadow` work since alpha.32,
    which go out after their own release reads.
    Unit `wait-for-mpm-shadow-release-carrying-cargo-no-default-features-2026-12-03` checks the tags every 30 minutes for 24 hours
    and writes the tag to `~/temp/agent/mpm-shadow-release-carrying-cargo-no-default-features-wait-2026-12-03/keep/release-tag.txt`;
    then the row merges and `mise run toolchain:install` runs.
    Until then the gallery's AVIFs come from the package's own search with a scorer built by that same flagged command,
    and the gallery branch merges with its own `ssimulacra2_rs` row left out of the plan and lock.
5f.
State at 2026-12-03T16:58-05:00:
    the final gallery (34 desktop and 30 Android views,
    AVIFs by SSIMULACRA 2) is committed;
    the README merged and its image URLs were written by the linter built from main
    (75 of 75 Worker URLs verified,
    67 images load on github.com logged out);
    the October gallery's 20 PNGs are deleted;
    E3 covers every text surface (`831cb36203`).
    The pre-release:
    version 0.1.14 on branch `chore/music-player-release-0-1-14` (`205afeb705`),
    a dry run of `music-player-release.yml` on that branch (run 47212339548),
    and a Claude Sonnet release-gate review are running;
    merging the branch to `main` publishes the release (immutable).
    The Claude Sonnet release-gate review (a second pass,
    same vendor) found three blockers,
    all seen in the first dry run:
    colon-named evidence files that fail every Windows checkout (renamed,
    `b608c23bb7`),
    unauthenticated GitHub lookups in the Android job's toolchain install,
    and `bundle:macos` reading no version (both fixed in `f32d472df3`,
    with the release notes' tested-platform text corrected).
    Open from it:
    the Windows code against the newer `windows` crate,
    and the Android release variant on the new stack (both proven by the next dry run),
    and a media Play key reaching the app with nothing saved,
    which may exceed Android's foreground-service start window
    (nobody has met it;
    no data is lost;
    test on the Pixel 6:
    clear the app's data,
    kill it,
    press Play,
    read logcat for `ForegroundServiceDidNotStartInTimeException`).
    The second dry run (47217363381) passed Android,
    macOS,
    Linux,
    Alpine and the notices;
    Windows still failed at checkout on paths past 260 characters,
    fixed by setting `core.longpaths` before checkout (`fix(ci)` on main).
    The third dry run (47223211915) built every target,
    Windows included (so the `windows` crate 0.101 compiles),
    and failed only two desktop deck tests on Windows,
    whose fixed window widths assume Linux font metrics;
    round `music-player-desktop-deck-tests-measure-their-arrangement-widths-2026-12-03` makes them measure.
    The fourth dry run (47232704031) passed all 18 jobs,
    its release job naming tag `music-player-v0.1.14` with all twelve files and `SHA256SUMS`;
    the deck tests now measure each arrangement's width (`817bddc8d6`).
    The release branch merged to `main` as `9d1394b62e` (2026-12-03T19:36-05:00),
    which starts the real release run.
    Published 2026-12-03T20:15-05:00 by run 47237815617:
    release `music-player-v0.1.14`,
    a pre-release with all twelve files and `SHA256SUMS`;
    the Linux x64 archive downloaded from it passes `sha256sum --check` against `SHA256SUMS`
    and `gh attestation verify --owner Aquaticats`.
    The README names 0.1.14.
    Still open from this work:
    the `cargo:ssimulacra2_rs` toolchain row
    (`2d2e8cbf2d` on `feat/toolchain-cargo-rows-install-without-default-features`,
    waiting for an `mpm-shadow` release that decodes `cargoNoDefaultFeatures`;
    the watcher unit in 5a records the tag),
    and the untested media Play key with nothing saved (above).
5d.
State at 2026-12-03T14:24-05:00:
    the gallery package (desktop and Android capture tasks,
    root folder `Music`) merged as `a065c5a1c7`,
    without its `cargo:ssimulacra2_rs` row (that row waits for the `mpm-shadow` release,
    5a).
    Its tabletop frames showed the Search results list does not hop the hinge,
    and their geometry (2076 px wide against a 2152 px window in the app's log) leaves the band's place in them unproven;
    round `music-player-android-app-e3-every-text-keeps-off-the-hinge-2026-12-03` covers every text surface and proves it on the emulator.
    Round `music-player-readme-rewrite-around-the-gallery-2026-12-03` writes the README with relative image links;
    after both,
    the session runs `mise run //package/music-player/readme-gallery:gallery`
    (the AVIF step with a scorer built with `--no-default-features` until the toolchain row lands),
    deletes the old `desktop-*.png` files,
    runs `markdown/autofix` and the URL check,
    looks at the rendered page logged out,
    and cuts the one pre-release.
5e.
The README round (branch `docs/music-player-readme-rewrite-around-the-gallery`,
2026-12-03T14:47-05:00):
    the rewrite follows the owner's order (pitch,
    hero `<picture>` pair,
    highlights,
    the gallery,
    behaviour,
    install,
    build,
    architecture),
    links its images by relative paths,
    and lints clean.
    It merges after the final gallery run,
    because its Android images do not exist yet and github.com would show them broken.
    The installed `monochromatic-lint` 0.5.2-alpha.31 predates `3dfe64d621`,
    so autofix cannot write Worker URLs for HTML images until a linter release carries it;
    the package's own `run` task builds the current linter for that one step.
5c.
The Android capture task (branch `feat/music-player-readme-gallery-android-captures`,
built on 5b,
    2026-12-03T12:23-05:00):
    `capture:android` exists and starts its adb server with `--one-device`;
    14 frames of the cover and inner displays,
    two of them unusable (keyboard up,
    an appended query);
    the tabletop,
    360 dp phone,
    landscape and first-run frames are not captured yet;
    a pass to fix those is running.
5b.
The gallery tooling (branch `feat/music-player-readme-gallery-tooling`,
unmerged at 2026-12-03T07:01-05:00):
    package `package/music-player/readme-gallery`,
    34 desktop views captured from the merged D135 to D139 build,
    the menu views opened on the playing track by Ctrl+G (D102),
    and AVIFs chosen by the package's own search with a scorer the round compiled itself.
    The owner's rule (the smallest file scoring at least 90 against the PNG capture) gives lossless for every light view
    and quality 70 to 80 for dark ones,
    7.0 MB in all;
    the rule stays as written,
    because scoring at display size would discard the detail the 3 px capture exists for.
    It merges after the toolchain round
    `toolchain-cargo-rows-install-without-default-features-2026-12-03` lands:
    its own `cargo:ssimulacra2_rs` row builds with default features,
    which the gallery round saw fail to link against this machine's VapourSynth R81,
    so merging it first would make `mise run toolchain:install` try that build.
    Before the final run of `mise run //package/music-player/readme-gallery:gallery`,
    the generated library's root folder is renamed from `library` to `Music`,
    because the library pane's title shows that name.
6.  The README rewrite (people trying the app first,
    the gallery layout of the owner's delegation,
    no repetition of component READMEs),
    then the URL check task and a logged-out look at github.com,
    then the one pre-release.

## The Android capture task, and what blocks its first run

Written 2026-12-03T11:05-05:00 by the round that built it
(branch `feat/music-player-readme-gallery-android-captures`,
package `package/music-player/readme-gallery`,
its report in `~/temp/agent/music-player-readme-gallery-android-captures-2026-12-03-scratch/keep/report.md`,
scratch).

The task is `capture:android`,
beside `capture:desktop`.
It starts one emulator per device as its own systemd user unit,
headful on the host GPU,
from a private reflink copy of the owned AVD and a 360 dp phone AVD made with the `Nexus 5` device definition,
pushes the invented library into the guest and rescans MediaStore twice,
checks the rows are exactly the pushed files,
installs the debug APK,
drives the app by its own accessibility labels,
crops each capture to the rectangle the platform's insets leave,
strips metadata,
and writes `target/gallery/android-captures.json` and `doc/captures.md`.

Facts the round measured,
each worth keeping:

- An emulator started with `-ports <console>,<adb>` registers as `emulator-<console>`.
  A round of this evening named the serial after the port beside the console,
  so every adb command missed the guest and the boot wait burned its whole bound.
- `adb emu kill` needs that serial;
  aimed at a device that is not there it exits 1 with `could not connect to TCP port <console>` and leaves the unit
  active.
- The private adb server is started as `adb -P <port> --one-device <serial> start-server` (skill rule EM1),
  and the run waits until `adb -P <port> devices` lists exactly that emulator before it drives anything.
- The guest's own numbers,
  read from the platform rather than typed:
  the cover display is 1080 by 2424 with a 152-pixel status bar and cutout and a navigation bar at row 2365;
  the inner display is 2076 by 2152 with a 136-pixel bar and a navigation bar at row 2074.
  The reader and its two real dumps are in `src/android/insets.unit.test.ts` and its `fixtures/`.
- The system draws a desktop-windowing handle at the top centre of the inner display,
  inside the status bar's own strip,
  so the crop removes it with the bar.
- The app's accessibility tree names every control the driving needs:
  `Folder: <name>`,
  `Search music`,
  `Settings`,
  `Play`/`Pause`,
  `Track position`,
  and the track rows by their text.

What blocks the first real run:
the emulator's crash-consent dialog stands on the owner's desktop,
so every launch of that AVD copy stops after `Showing crashdialog to get consent.` with no console port and no adb
device
(`doc/troubleshooting/android-emulator-crash-consent-dialog-blocks-a-launch.md`).
Four launches burned their boot bound that way.
Answering it once on the desktop is the prerequisite for the first capture,
and the four tabletop views then still wait for E3,
which is not on main:
the task declares them and shoots them only when the app it installs logs `tabletopBand=`.

## References

- [MusicBee library navigation elements](https://musicbee.fandom.com/wiki/Library_Navigation_Elements),
  [Roon folder browsing](https://blog.roonlabs.net/folder-browsing/) and
  [foobar2000 Facets](https://www.foobar2000.org/components/view/foo_facets) are the navigation precedent that the
  library design weighed.
- IntelliJ IDEA treats Control twice as Run Anything and Shift twice as Search Everywhere.
  The app's double Shift opens Search,
  as decided in `package/music-player/design/decisions.md` (D106).
