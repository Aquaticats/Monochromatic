# Music player: current state and open work

State of 2027-01-02T03:18:00-05:00.
Whoever works on the player next keeps this current,
and an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## What is being worked on

The review of 2026-12-31 is on `main` since 2026-12-31T21:10
(the owner's answers are D205 to D216,
D218,
D220 and D221,
what Claude settled is D217 and D219).
No release has it.
The issues 7340,
7347,
7349,
7354 and 7355 say so and stay open until one does.

One alpha comes when everything of this stretch is finished,
by the owner's word
([D221](../../package/music-player/design/decisions.md) lists what that is).
Offered an alpha without the whole window,
or one at once and a second one later,
the owner chose on 2027-01-01 "As planned,
everything in one",
and chose it again at 22:42,
told that scrolling in the new window is slower and that its mend has no known end.
This is settled:
nobody asks it again.
On the owner's order the session that leads this asks itself every two hours "Can we parallelize better?"
(a cron of the session,
`23 */2 * * *`:
it is gone after a restart,
so set it again then,
and delete it when the alpha is out).
What went wrong up to here is in [Claude's limitations](../limitation/claude.md).
Each batch of repairs to the window is built for the tablet and looked at there as soon as it is merged:
the whole window first ran on the device at 22:18 that day,
and showed in minutes what thousands of tests had not.
On `main` since 2027-01-01T02:38 (`86fcce58e64`),
and in no release:
Roboto Flex in both apps with bold titles by grade (D218;
the desktop is built with our copy of Slint,
`Aquaticat/slint`,
branch `music-player`,
and with `Aquaticat/accesskit`),
the desktop player on Wayland alone ([no X11](../decision/no-x11.md)),
the place on each desktop system that names a fold (D210),
one saved session for both apps (D222),
Search that marks the song playing now,
Android rows compiled at install,
and the Permissions page placed by layouts.
Before it landed,
2,668 desktop tests,
Windows,
the Mac and the push checks ran;
the one red check was the Browser Selector's own speed test,
which was red on `main` before.

What was "the shared branch",
`feat/music-player-android-app-its-screens-come-from-the-desktops-files`,
is on `main` since 2027-01-01T13:29:59-05:00 (`5928fb7e1a9`),
and goes on as the branch where the next pieces meet.
It brought,
in no release yet:

- every desktop page placed by layouts and clear of a fold (D214);
- a song list that calculates no row in a frame that stays within one (D223),
  and a song menu that fits every window and takes the keyboard and the mouse in a real KWin;
- license notices in titles and paragraphs in both apps,
  cut by `package/music-player/license-notice-blocks`;
- a folder that refused a write is asked again by itself (D224);
- a paused Android player that lets its sound output rest,
  so the phone can sleep (D225,
  on the shared branch);
- in the Android app four pages written from the desktop's `.slint` files:
  Permissions,
  Text size,
  File details and Licenses.

Before it landed,
2,831 desktop tests,
2,851 tests of the Android app,
259 Compose tests,
Windows and the Mac were green.
The push checks of the tested state
([run](https://github.com/Aquaticats/Monochromatic/actions/runs/53175572210))
were red for four tests of the Git wrapper,
which this landing does not touch,
and for a test that runs only on a device and did not compile;
that one was mended before the landing.

What is still missing for the alpha,
on the shared branch or on branches based on it:

- **The whole Android window from the desktop's files** ([plan](../planning/compose-screens-from-slint-files.md)).
  Every page is drawn from the desktop's `.slint` files,
  Settings too,
  each in a hand-written frame,
  and the old drawings are deleted.
  The newest joined state is the branch `feat/music-player-android-app-the-screens-joined-and-under-test`.
  The window itself,
  `AppWindow` of `app_window.slint`,
  is the only one on that branch since `1a601b663ef` (2027-01-02T01:54):
  the old frame and its switch are deleted,
  and every test draws the new window.
  `PlayerHost.kt` stays the only host and hands its state over in one file for each part (`WholeWindow…kt`).
  The whole Android suite there,
  with no class left out,
  is green at `36c0548cd4f`,
  which holds `main` of 03:38:
  2,918 tests,
  lint and detekt without a finding.
  The desktop is green at `ab3dc29c445`,
  which holds `main` of 02:15:
  2,853 tests on Linux,
  and Windows and Mac (run 53264995252).
  The generator and its Compose suites are green (303 and 107).
  Parts of the window kept an old state:
  the song list stayed away after Search,
  titles in Search were cut beside an empty half row,
  the heading "Fields" and the template field did not follow their text,
  and the play bar could stand too low.
  Compose 1.13.1 lost the change each time,
  in two ways:
  - a part being composed that reads plain and derived states loses a change
    ([page](../troubleshooting/compose-1-13-1-loses-a-change-for-a-part-that-reads-plain-and-derived-states.md),
    on that branch until it lands).
    A kept value counts as changed for parts being composed (`KeptDerivedState.kt`);
  - a layout that reads a kept size while its children write theirs is forgotten.
    It reads again at the end of its measuring (`SlintSizesReadWhileMeasuring.kt`);
    an agent writes its page
    (`docs/troubleshooting-compose-forgets-a-layout-that-reads-a-derived-state-while-states-are-written`).
  What is left:
  - **What a person does in the new window takes longer than in the old app** (found 2027-01-02T03:44 on the tablet).
    Only the song list had been timed before.
    The alpha waits for this.
    Slowest frame in milliseconds,
    two rounds in turns,
    at `36c0548cd4f`,
    then at `e91d41f5e0c`,
    then in the old app:
    - opening Settings:
      875 to 1,450,
      319 to 393,
      67 to 128;
    - turning the screen:
      652 to 737,
      336 to 454,
      74 to 148;
    - choosing a folder:
      227 to 259,
      100 to 117,
      44 to 72;
    - opening the song menu:
      164 to 173,
      108 to 114,
      40 to 54;
    - a letter typed into Search:
      37 to 428,
      not measured yet,
      17 to 49;
  - the cause was that every size and every property was worked out anew,
    or kept by Compose at a cost that grows with the square of the elements.
    A layout works each of them out once for each of its passes now,
    parts being composed share the kept sizes of an element,
    and a placed element reads its place while it is measured
    (`904ce1bfb0c` to `e91d41f5e0c`);
  - no single cause is left.
    Five agents work on one action each,
    based on `e91d41f5e0c`:
    - `perf/music-player-android-app-each-song-row-is-composed-once-when-a-folder-is-chosen`;
    - `perf/compose-from-slint-hover-layers-and-focus-rings-cost-nothing-while-they-do-not-show`;
    - `perf/music-player-android-app-opening-settings-measures-and-composes-each-part-once`;
    - `perf/music-player-android-app-a-letter-typed-into-search-builds-only-what-changed`;
    - `perf/music-player-android-app-turning-the-screen-lays-the-window-out-once`;
  - `WholeWindowActionCountsWiringTest.kt` counts what each action composes,
    measures and reads.
    It has no limits yet:
    each agent adds one for its action;
  - the page about Android's recorder is ready to merge
    (`docs/troubleshooting-androids-method-recorder-stops-the-app-at-short-intervals`).
  Scrolling the songs took 19 ms a frame on the tablet against 8 to 14 in the old app;
  since `1f525fd0246` a typical frame is level with it (14,
    9 and 14 ms against 9,
    9 and 14,
    in turns).
  What made the difference:
  - the host asked which rows are seen while it was composed,
    so every row that came into view composed the whole window twice (`066ed4306a3`);
  - every generated component composed its children inside measuring (`8c00edcc584`,
    `7b47a696a36`);
  - the graphics chip worked out every icon and outline anew in each frame:
    a `Path` is kept as a picture now (`1d8ccaea71b`).
    This was most of it;
  - the canvas colour was painted up to five times over each other (`315781ff674`);
  - for each new row 200 songs were looked up by address,
    in the released app too (`048465d3c81`);
  - each text of a row was laid out four times (`7f1dd92f8d4`).
  Still open there:
  the song list is level with the old app since `ad1421511af`:
  in six rounds taken in turns 9 frames were late against 8.
  This holds for the song list only.
  The tablet was toured at system text sizes 1.3 and 2.0 beside the old app on 2027-01-02,
  and what it showed is mended:
  the number boxes of Text size,
  the foot of Search,
  Settings and the number pages above the keyboard,
  the switches in Settings,
  and the height of a song row at large text.
  Search results at 2.0 have no room between the rows,
  as Android's rows were decided (D126 and D207).
  For measuring,
  `dumpsys gfxinfo <package> framestats` names the stage that is slow,
  `debug.hwui.skia_tracing_enabled` with `atrace` lists the chip's drawing commands,
  and `debug.hwui.overdraw show` shows what is painted over and over.
- Opening the app may take up to a second (D228).
  The window takes about 540 ms,
  and about a second right after an install without a profile of its own:
  measure that again with the new profile.
- **The profile for compiling ahead** has to be recorded again on the tablet before a release,
  because `verifyReleaseBaselineProfile` stops the build while the profile names rows that are gone
  (`node bin/record-baseline-profile.ts --keep-app-data`;
  the build for it is `build.release.to.record.its.profile`).
- After the last merge:
  the whole suites again,
  the tour on the tablet at text sizes 1.0,
  1.3 and 2.0,
  and the numbers of scrolling.
- The folder links `uses/` that the generator's crate needs are missing;
  they wait until the open branches of that crate are merged,
  because they move code between folders.

The owner answered the
[five questions about the looks](../../package/music-player/design/questions/what-the-two-apps-still-draw-differently.html)
on 2027-01-01,
the first form of each.
The shared drawing does the first four already.
`monochromatic-nested-wayland-session` 0.8.0 is released since 2027-01-01T23:23:43-05:00,
on crates.io and on GitHub.
No release needs a dry run before it.

On the joined branch the player panel now keeps its rows clear of a lying fold in both apps.
No desktop system reports a fold today.

On `main` since the landing of 2027-01-01T02:38,
and in no release:
the installed fonts are read beside the start,
in the player and in the Browser Selector
([issue 7389](https://github.com/Aquaticats/Monochromatic/issues/7389) stays open until a release has it);
Undo on Android always lists the song again,
and a folder that is being filled fills the list;
the decoder's speed comparisons run on the builds that are handed out.
The owner's computer has the player of 2027-01-01T13:29:59-05:00.

## The Rust decoder

The [shared Rust reader](../../package/audio-decode/core-rust/README.md) runs in both apps on `main`
([D202 to D204](../../package/music-player/design/decisions.md)).
No release has it.
AAC and MP3 are packages of ours
(`package/audio-decode/aac`,
`package/audio-decode/mp3`).
All of it is explained line by line for somebody who knows only TypeScript.

"Fast enough" means faster than Symphonia on the same device,
by the owner's word of 2026-12-31.
MP3 is,
in every case measured,
on x86,
on ARM and on a Snapdragon 835
([the record](../audit/player-mp3-decoder-speed-comparison-2026-12-31.md)).
On agents who go through this code the owner said:
"Authorize the agent(s) to change/fix/improve as they go."

## Before 1.0

The owner chose what 1.0 waits for on 2026-12-28
([D197](../../package/music-player/design/decisions.md)).
What is left of it (**Written by Claude**).
All of it is on `main` since 2026-12-28,
and no release has it:

- A song whose level is not known starts at -3 dB in both apps
  (D198,
  [7341](https://github.com/Aquaticats/Monochromatic/issues/7341)).
- An English Windows draws the simplified Chinese characters it left out
  ([7359](https://github.com/Aquaticats/Monochromatic/issues/7359)).
  The start of the player adds the installed Chinese fonts until a `parley` after 0.14.0 carries its own mend
  (`src/slint_han_fallback_fonts.rs`).
- A screen reader hears every page of the desktop app
  ([7348](https://github.com/Aquaticats/Monochromatic/issues/7348),
  [7368](https://github.com/Aquaticats/Monochromatic/issues/7368),
  [7369](https://github.com/Aquaticats/Monochromatic/issues/7369),
  [7370](https://github.com/Aquaticats/Monochromatic/issues/7370)).
  Heard with Orca on Linux
  ([record](../audit/music-player-desktop-every-page-heard-with-orca-2026-12-28.md));
  Narrator,
  NVDA and VoiceOver were never heard.
- What TalkBack said wrong on Android is right
  ([7362](https://github.com/Aquaticats/Monochromatic/issues/7362),
  D201,
  [7363](https://github.com/Aquaticats/Monochromatic/issues/7363),
  [7364](https://github.com/Aquaticats/Monochromatic/issues/7364),
  [7365](https://github.com/Aquaticats/Monochromatic/issues/7365),
  [7367](https://github.com/Aquaticats/Monochromatic/issues/7367)).
  Heard on an emulator after the mends
  ([record](../audit/music-player-android-the-mends-heard-with-talkback-2026-12-28.md));
  one mend came after that run and is checked by tests only,
  that the media Next key makes the position slider say the time of the new song alone.
- Search finds words inside Chinese,
  Japanese and Korean names
  ([7339](https://github.com/Aquaticats/Monochromatic/issues/7339)).

What is left is a plain release with everything the alphas brought,
when the owner says so.
The work after 0.2.1-alpha.6 gets one alpha once all of it is finished
([D221](../../package/music-player/design/decisions.md)).

What else is known to be wrong with the player stands in the open issues with the label `app:music-player`.
Those from 7339 to 7371 were each checked in the code or by a run before they were opened on 2026-12-28,
and they name no mend.
Three of them are closed:
7344,
because the pass with TalkBack was done;
7346,
because D141 wants the README as it is;
and 7366,
which was wrong,
because a transcript had lost what TalkBack said.

Not decided:
whether 1.0 stops being marked as a pre-release at GitHub,
as every release is now,
and whether it waits for the Apple developer account,
which is asked about on 2027-01-31.

## Release 0.2.0 is out

[Published](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.0) on 2026-12-26 at 08:58
by run [51951776237](https://github.com/Aquaticats/Monochromatic/actions/runs/51951776237).
All files match `SHA256SUMS` and their attestations,
the Linux program says its version,
and the Flatpak repository and the pages answer.
The download page leads to it.

The Flatpak installs from our own repository and starts;
[the record](../runbook/release-the-music-player.md) says what was checked.

The published file was tried on the owner's phone on 2026-12-26 at 17:58.

## Six alphas are out

[0.2.1-alpha.6](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.1-alpha.6),
published on 2026-12-28 at 00:39,
follows those of 2026-12-27 at 02:10 and 09:26 and those of 2026-12-26 at 10:24,
15:49 and 19:12;
[the records](../runbook/release-the-music-player.md) say what was checked.
What they changed since 0.2.0 also belongs into the changelog of the next plain version:

- Windows ejects a stick at the first try,
  also while its songs are measured.
- Windows runs the player's sound ahead of ordinary programs.
- macOS asks for no keychain password at the first start after an update.
- The Android app no longer asks for the place in the song while its screen is not visible.
- The Android app leaves a file with a blank name out of the list.
- On KDE Plasma the bar on the taskbar button shows only the song,
  also while songs are measured.
- The install notes of the Linux files also work while the player runs.
- File details,
  "Show in file manager" and the trash on a FAT drive of a Mac,
  as [`changelog/0.2.1-alpha.4.md`](../../package/music-player/changelog/0.2.1-alpha.4.md) tells them.
- The volume slider,
  WebM and Matroska,
  FFmpeg and what else [`changelog/0.2.1-alpha.5.md`](../../package/music-player/changelog/0.2.1-alpha.5.md) tells.
- Symphonia from our fork and what else [`changelog/0.2.1-alpha.6.md`](../../package/music-player/changelog/0.2.1-alpha.6.md) tells.

## The fork of Symphonia

Release `0.2.1-alpha.6` took Symphonia from a fork of our own,
[`Aquaticat/Symphonia`](https://github.com/Aquaticat/Symphonia),
with every fix we know of
([D195](../../package/music-player/design/decisions.md)),
on 2026-12-28.
On `main` the old reader remains a benchmark control.
The faults it mends stand in [the troubleshooting pages](../troubleshooting/README.md#symphonia).
What is left of that:

- 0.2.1-alpha.6 brought it to people.
  The first start of that version measures the level of every song once more.
- The fork merges the makers' newest commits once a day by itself
  (its workflow `take-in-the-makers-newest-commits.yml`),
  and only when every test passes.
  A run with something new to merge has not happened yet:
  look at the first one.
- When the makers have a fix of their own,
  ours goes from the fork.
- A change of the fork is compared with FFmpeg on real files first,
  by [the programs beside this record](../audit/music-player-songs-of-a-real-library-decoded-like-ffmpeg-2026-12-28.md),
  and the whole checks of the player run once after that.
  In the night to 2026-12-28 the comparison came last,
  so the whole Linux check ran again for each of two faults it found.

## Before a change lands

A plain version goes through the checks of the running program
(`package/music-player/desktop-e2e`) before it is published,
in the job `desktop-e2e` of the release workflow;
an alpha does not (D185).
So nobody starts them by hand before a plain version any more.

The session reads the whole difference of a branch before it lands.
Every branch first takes `main` in and then goes through what its push would start,
beside its other checks,
so nothing waits longer for it:
`gh workflow run push-checks.yml --ref <branch> --field packages=changed`
(["Checking a branch before it lands"](../../package/monorepo-task/core-exec/README.md#checking-a-branch-before-it-lands)).
On Linux that run is the whole check of the desktop player:
on 2026-12-28 it ran all 2,624 tests of the app,
Clippy for Linux and Windows,
rustfmt and the closure rule within eight minutes
([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52246772308)).
So none of it runs a second time on a rented machine or on this computer
(the owner,
2026-12-28:
"My impression:
We don't need to run the linux check on here or a rented machine?",
"Please don't waste more.").
A rented machine is for what GitHub does not run,
such as showing that a new test fails without its mend.
Two changes of the player broke a lint rule on `main` on 2026-12-27,
one in a workflow and one in Rust,
because only their own tests had run before
(**Written by Claude**).
A change to the desktop player runs on Windows and the Mac before it lands:
`gh workflow run music-player-tests-on-windows-and-mac.yml --ref <branch>`
([the proposal](../planning/music-player-tests-on-windows-and-mac-for-a-branch.md)).
No push starts it,
because the month's units on Namespace would not last;
the CI session decided that.
Each night the same tests run on `main` when something they read changed since their last green night,
as the check `music-player-desktop-tests` of `push-checks`.
That finds what landed without a run by hand;
it does not replace the run before landing.

## Rented machines

Since 2027-01-01 a piece of work builds and tests on one rented machine that stays until the work is done,
so only what changed is built again.
Building the whole app from nothing for each test run is over,
by the owner's word.
Measured with the same tests of the Android app:
153 s for the machine and 411 s for the first round,
then 71 s after 19 changed files and 4 s without a change.
The machine is a `run-commit` whose command waits,
each round is an `mvm exec`,
it is rented `--rental on-demand` so that nobody takes it away,
it costs about 22 cents an hour,
ends after 30 idle minutes and leaves no disk.
The script stands in scratch
(`~/temp/agent/warm-machines/run-on-a-machine-that-stays.sh.txt`);
the `mvm` session knows of it and may build it into `mvm`.
Two traps:
`mvm` installs Java and the Android SDK only when the command line itself names `gradlew`,
and `mvm exec` is a normal user at Google while the checkout belongs to root.

A run on a rented machine takes one of the names `mp-android-1`,
`mp-android-2`,
`mp-apk`,
`mp-engine` and `mp-desktop-1` to `mp-desktop-5`,
never a new one:
the name is the prepared disk.
A new name starts without one
(on 2026-12-27 thirteen tests of the app took 16.5 minutes and an app build 10,
against 3 to 4 with a prepared disk),
and because all sessions share one disk quota,
it pushes out the oldest prepared disk of another.
On 2026-12-28 every prepared disk was deleted at the owner's word,
because keeping one costs more than the machine time it saves
([issue 7336](https://github.com/Aquaticats/Monochromatic/issues/7336)):
until that issue is settled,
remove the disk after the last run of a piece of work with `mvm --backend gcloud remove-template <name>`.

## The open issues at GitHub

On 2026-12-26 every open issue about the player was read against the code of that day,
199 of them,
by agents of the coordinating session (**Written by Claude**):
63 had been mended before and are released,
50 no longer apply,
2 are settled by a decision,
59 hold and cost nobody anything,
21 are real,
and 4 lost their mend in a later change.

- Closed:
  what is released and in use on a computer,
  what concerns tests,
  tools,
  documents and inner code,
  and what no longer applies.
- Open until a release with the mend is in use:
  the priority of the sound thread on Windows (6263),
  which needs somebody with 0.2.1-alpha.2 or later on Windows.
- Left as they are,
  because nobody meets them and the mend would be more code than it saves:
  3759,
  5178,
  5175 and 5222 (**Written by Claude**).
- The tests of the player and of ten packages it is built from no longer fail because a machine is busy
  (D184,
  `a84bb32c485`).
  The package that starts and watches programs is left to the Git tool's session (7329).
- The helpers those tests wait with are one package for tests,
  `package/waiting-in-tests/core-rust`
  (`8c1b140453a`).
- On `main` for the next alpha since 2026-12-28 01:00:
  WebM songs that state no durations end where the file says,
  and a jump in a WebM or Matroska file lands at the place asked for,
  also when the file's index points into the middle of a section,
  as it does for films.
  The icon shows on macOS 27 again,
  where the Dock and notifications had an empty square
  ([why](../troubleshooting/png2icns-writes-pictures-macos-27-does-not-show.md)).
  The first two are mends of our fork,
  found by [comparing the owner's library with FFmpeg](../audit/music-player-songs-of-a-real-library-decoded-like-ffmpeg-2026-12-28.md).
  The whole Linux check,
  the tests of the Android engine and the repository's own checks passed with them;
  Windows and the Mac too
  ([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52236133533)).
- An Ogg file joined from several streams plays only its first one.
  Two ways were tried and neither is worth its code,
  so it is not built for now (**Written by Claude**);
  [issue 7331](https://github.com/Aquaticats/Monochromatic/issues/7331) holds what was learned.
- The owner opens issues at Symphonia
  (2026-12-26:
  "I'm still going to open issues on Symphonia,
  with public repro repos.
  They only banned direct AI text and full PRs.")
  and writes their text.
  Ready since 2026-12-26:
  two public reproduction repositories,
  the facts and the small fixes that were tried,
  all on or beside
  [the page](../troubleshooting/symphonia-refuses-matroska-files-without-muxing-app-or-edition-uid.md).
  Whether somebody else has reported the same meanwhile is looked up again on the day of posting.
  [Issue 7330](https://github.com/Aquaticats/Monochromatic/issues/7330) reminds the owner to post;
  32-bit FLAC needs no report of its own,
  because others have reported it and proposed the fix;
  [the facts that could be added there](../troubleshooting/symphonia-flac-refuses-768khz-and-decodes-32-bit-wrongly.md)
  are written down.
- Since 0.2.1-alpha.5 UniFFI comes from its makers and no longer from a copy of our own,
  and the daily update follows their `main`
  ([D191](../../package/music-player/design/decisions.md)).
- In the Kotlin code UniFFI generates,
  a method called on a closed object reads freed memory instead of failing,
  also in upstream's newest code.
  A test for the new File details dialog found it on 2026-12-26.
  The app keeps itself from such a call.
  [The page](../troubleshooting/uniffi-jni-closed-object-refuses-calls.md) has the cause,
  a patch with its tests and a text for upstream;
  nothing is sent before the owner has read the text.
- With the CI session:
  the checks of the Android app at GitHub
  ([what was measured](../planning/where-the-android-unit-tests-leg-spends-its-time.md)).
  With a full cache its three machines took 445,
  693 and 595 seconds on 2026-12-26.
  That session keeps the Rust builds between runs next and cuts the three by new times;
  nothing is left to do here.
- A desktop change waits for others and then runs on Windows and the Mac together with them:
  a minute on a Mac costs ten units of the month's 250,000 on Namespace.
- Left open and not started:
  70 issues that ask to replace patterns (regular expressions) with other code,
  66 of them in pages and tools of the design.
  Nobody using the player meets them,
  and such wishes stay open until the owner asks for them
  ([the owner's words of 2026-12-17](questions-for-the-owner.md)).

## On the owner's phone

The owner allows trials at any time.
Every release goes on it and on the owner's computer,
alphas too ([D187](../../package/music-player/design/decisions.md)).
Before anything plays there,
the player's own slider in Settings goes to 0 and must read "0%,
silent";
the phone's own volume is left alone
(the same decision,
and step 9 of "Cut a release" in the [release runbook](../runbook/release-the-music-player.md)).
[The program for it](../runbook/set-the-players-own-volume-on-a-phone.ts) was tried on the phone on 2026-12-28:
from 100% to "0%,
silent" and back.
The phone's own volume still stands at 0,
where the owner put it on 2026-12-27:
the owner turns it up.
0.2.1-alpha.6 is on the phone.
The computer has the player of `main` at `5928fb7e1a9` since 2027-01-01T13:46
([why](../decision/our-own-programs-are-installed-from-main-on-the-owners-computer.md)),
in `~/.local/bin/music-player`,
with the version number of the alpha.

- One write of levels opens its file once and comes at most every half minute.
  What that saves there is measured the next time songs are measured,
  with [the program beside the first measurement](../audit/music-player-what-writing-levels-costs-on-the-owners-phone-2026-12-25.md):
  the version that takes Symphonia from the fork measures every song once more.

## The owner's tablet for tests

A Samsung Galaxy Tab S4 with a Snapdragon 835 and Android 17,
given on 2026-12-31 with "feel free to do whatever you want with it".
Nobody switches its screen off,
and every volume stands at 0.
It holds the reviewed player and the library of invented songs
(`package/music-player/android-app/tools/invented-library-provider`).
Measured there so far:
the MP3 decoder,
and the song list while it scrolls
(three rounds of about 860 frames,
1.4,
0.6 and 0.2 percent of them late).

## To look at once

- The nightly run of 2026-12-31
  ([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52962732618)) was red for the player:
  `ANDROID_APP_RUST_INPUTS` missed the test sounds,
  a name was shadowed in `licenses_tests.rs`,
  and `decode.rs` held avoidable closures.
  All of it was green again in the push checks of the shared play queue
  ([run](https://github.com/Aquaticats/Monochromatic/actions/runs/53076699148)).
  The nightly run of 2027-01-01
  ([run](https://github.com/Aquaticats/Monochromatic/actions/runs/53140193602)) is red for the player in one job,
  the keyboard checks of the running desktop program:
  keys no longer reach the open song menu.
  Since Slint 1.20 the menu is a window of its own on Wayland,
  which asks for the keyboard,
  and the compositor of those checks ignores that.
  A real KWin passes the keys on,
  and a test shows it
  ([record](../troubleshooting/slint-popup-windows-and-the-keyboard-on-wayland.md)).
  The compositor of the checks does so too on `main`;
  the job downloads its released version,
  so it stays red until that has a release.
- Before 2027-01-26 the repository variable `PUSH_CHECKS_ON_GITHUB_MACHINES` has to become `true`,
  because the plan at Namespace ends that day.
  Both workflows of the player already follow it:
  their Mac jobs then run on GitHub's `macos-15`.
- The trials of notifications and media keys on a rented Mac are on the branch
  `ci/desktop-notification-tried-on-a-mac-with-a-free-signature`,
  which is not for `main`.
  Its worktree `.claude/worktrees/mac-notifications-tried-with-a-free-signature` is clean and pushed,
  but `git worktree remove` refuses it,
  because it cannot compare the `.icns` file,
  which holds a carriage return.
- Three issues of 2026-12-28 about waste wait for a session of their own:
  [7336](https://github.com/Aquaticats/Monochromatic/issues/7336),
  [7337](https://github.com/Aquaticats/Monochromatic/issues/7337)
  and [7338](https://github.com/Aquaticats/Monochromatic/issues/7338).

## Not before

- 2027-01-31:
  the Apple developer account,
  which only takes away the warning a Mac shows when the app is opened for the first time.
  The owner said to be asked again on that day.
  Notifications and media keys on the Mac do not wait for it:
  both work in the released player,
  which is signed ad hoc
  ([the record](../audit/music-player-notifications-and-media-keys-on-a-mac-signed-ad-hoc-2026-12-28.md)).

## Seen and left

- Three places of the Android app where work that ends late could undo a newer choice,
  found on 2026-12-27 among 39 that were read:
  the pause after a file that could not be read on (`engine_worker_render_block.rs`),
  the watch of the chosen folder (`watchGrantedTree`)
  and the answer of the system's trash question (`TrashMediaStoreRequest`).
  Each needs two events within milliseconds or under the system's own dialog,
  and nothing is lost,
  so they stay (**Written by Claude**).
- When another folder is opened on the desktop while the drive of the one before needs more than a quarter of a second
  for its last write,
  a slow stick for example,
  the new folder is walked instead of shown from its kept list,
  and its kept place is not restored.
  Its levels come back with the walk.
  The mend would hand the writer number from one folder to the next and keep account of the folders still being written,
  which is more code than it saves,
  and nobody has reported it
  (found on 2026-12-27,
  Written by Claude).
- A read that the Flatpak's document portal never answered,
  once in the running player and not in 800 rounds without it:
  [the record](../troubleshooting/xdg-document-portal-a-read-that-is-never-answered.md).
- Windows tests under Wine are with the session that keeps the checks at GitHub.
- A file that opens in a file manager with `gio open` and several names comes one name a call,
  so only the last song stays:
  file managers send one call.
