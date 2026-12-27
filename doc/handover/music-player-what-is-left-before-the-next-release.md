# Music player: release 0.2.0 and what is left after it

State of 2026-12-27 08:56 (UTC-05:00).
Written by the coordinating session,
which keeps it current;
an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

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

## Four alphas are out

[0.2.1-alpha.4](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.1-alpha.4),
published on 2026-12-27 at 02:10,
follows those of 2026-12-26 at 10:24,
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

## Before a change lands

The session reads the whole difference of a branch before it lands.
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
- The next alpha,
  0.2.1-alpha.5,
  landed on `main` on 2026-12-27 at 08:30 (`a713cd033ab`);
  its first release run was stopped before it built anything,
  because on Android the arrow keys could not leave 0% or 100% of the volume slider.
  With that mended (`6f1ffbdd69c`) it was dispatched once from `main` at 08:54:
  [52118643123](https://github.com/Aquaticats/Monochromatic/actions/runs/52118643123).
  - It holds WebM and Matroska in both apps and the installed FFmpeg for files Symphonia refuses
    ([D190](../../package/music-player/design/decisions.md)),
    the song after a hard stop (D192),
    how films are offered and told (D193),
    the volume slider in Settings of both apps (D194),
    a mended patch for the Flatpak
    ([zbus 6.9.0](../troubleshooting/zbus-6-inside-a-flatpak-with-xdg-dbus-proxy-before-0-1-6.md))
    and shell lines in the READMEs that work in fish,
    bash,
    zsh and pwsh.
  - Checked on it:
    a dry run of the whole release with every platform
    ([52103159657](https://github.com/Aquaticats/Monochromatic/actions/runs/52103159657)),
    Windows and the Mac
    ([52103162550](https://github.com/Aquaticats/Monochromatic/actions/runs/52103162550)),
    and the checks of the running desktop app.
  - Also checked before it landed:
    Linux and Android in full on its last code,
    the slider of both apps used by hand
    (the emulator found three faults at the ends of the Android slider and one for screen readers;
    all are mended;
    the steps a screen reader makes were not tried there,
    only in the unit tests),
    and [the sound of the desktop slider](../audit/music-player-the-sound-of-the-desktop-volume-slider.md).
    Its pictures were shown to the owner at 08:14.
  - Then:
    install the release on the computer and the phone,
    and write its record into the release runbook.
- After that alpha,
  each on a branch of its own.
  What is finished is brought together on `feat/music-player-what-follows-0.2.1-alpha.5`,
  so that one check of each system serves all:
  - File details for a file only FFmpeg reads,
    `fix/music-player-desktop-app-file-details-name-what-ffmpeg-plays`;
    read and found good,
    the trial with an `ffprobe` that never answers is being made.
  - The divider lines of Settings in tabletop posture,
    which cut through the text,
    `fix/music-player-android-app-divider-lines-move-with-the-text-in-tabletop`.
  - The README pictures of Settings with the slider,
    `docs/music-player-readme-pictures-of-the-desktop-settings-show-the-volume-slider` and
    `docs/music-player-readme-pictures-of-the-android-settings-show-the-volume-slider`.
- Not decided:
  what Android,
  and a computer without FFmpeg,
  do with a 32-bit FLAC file.
  Today they play it as Symphonia decodes it,
  which is wrong for some of them
  ([the proof](../planning/which-files-symphonia-refuses-and-ffmpeg-reads.md)).
- An Ogg file joined from several streams plays only its first one.
  Two ways were tried and neither is worth its code,
  so it is not built for now (**Written by Claude**);
  [issue 7331](https://github.com/Aquaticats/Monochromatic/issues/7331) holds what was learned.
- Being built on `feat/music-player-release-runs-the-desktop-app-through-its-checks`,
  on the owner's word of 2026-12-27:
  the release workflow puts the finished Linux program through the checks that drive the running app
  (`package/music-player/desktop-e2e`) before it publishes a plain version.
  An alpha leaves it out (D185).
  Until that is on `main`,
  the run is started by hand on a rented machine.
  The code is written and read;
  its two trial releases at GitHub are missing,
  one that passes and one that has to fail.
  The first reached 151 of 152 checks there on 2026-12-27;
  the check that failed killed the player after its measuring had already ended,
  and is being made to kill by state.
  A branch that changes the workflow builds every platform in a dry run whatever `platforms` says,
  so these two never run at the same time.
  The CI session adds ARM64 Linux to the job `tests` of the same workflow at the same time;
  whoever lands second merges.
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
  the 32-bit FLAC report is added there when its cause is proven.
- On `main` since 2026-12-27 and for the next alpha:
  UniFFI comes from its makers and no longer from a copy of our own,
  and the daily update follows their `main`
  ([D191](../../package/music-player/design/decisions.md)).
- In the Kotlin code UniFFI generates,
  a method called on a closed object reads freed memory instead of failing,
  also in upstream's newest code.
  A test for the new File details dialog found it on 2026-12-26.
  The app keeps itself from such a call.
  A patch and a text for upstream are prepared;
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
Nothing plays on the phone before its volume reads 0
(the same decision,
and step 9 of "Cut a release" in the [release runbook](../runbook/release-the-music-player.md)).
[Why Android ignored the command that sets the volume](../troubleshooting/android-ignores-a-volume-command-from-adb-without-an-error.md) is known,
and the check of the volume never said silent while a volume was up in eight states of an emulator.
On the phone itself `cmd audio set-volume 3 0` was not tried yet:
its two readings are looked at the next time the phone is plugged in,
before anything plays there.
0.2.1-alpha.4 is on both,
and it is what runs on the computer since 2026-12-27 04:06.

- One write of levels opens its file once and comes at most every half minute.
  What that saves there is measured with `measure-9.sh` in the session's folder
  the next time songs are measured;
  at the moment every song is.

## Not before

- 2027-01-31:
  signing for the Mac,
  and with it the notifications and media keys that need a signed program there.
  The owner said to be asked again on that day.

## Seen and left

- A read that the Flatpak's document portal never answered,
  once in the running player and not in 800 rounds without it:
  [the record](../troubleshooting/xdg-document-portal-a-read-that-is-never-answered.md).
- Windows tests under Wine are with the session that keeps the checks at GitHub.
- A file that opens in a file manager with `gio open` and several names comes one name a call,
  so only the last song stays:
  file managers send one call.
