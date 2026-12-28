# Music player: release 0.2.0 and what is left after it

State of 2026-12-27 22:23 (UTC-05:00).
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

## Five alphas are out

[0.2.1-alpha.5](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.1-alpha.5),
published on 2026-12-27 at 09:26,
follows that of the same day at 02:10 and those of 2026-12-26 at 10:24,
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

## The fork of Symphonia

The player takes Symphonia from a fork of our own,
[`Aquaticat/Symphonia`](https://github.com/Aquaticat/Symphonia),
with every fix we know of
([D195](../../package/music-player/design/decisions.md),
2026-12-27).
What is left of that:

- The fork's `main` holds the mends for FLAC,
  for Matroska files that were refused,
  packed or had no usable index,
  and for the readers of MP4,
  WAV and Ogg.
- Two branches there are still open:
  `fix/mp4-lead-in-and-tail` cuts the lead-in and the padding of AAC in MP4,
  and `fix/mkv-seeking-back-without-cues` jumps back in a Matroska file without an index.
  The coordinating session reads each and brings it to `main`.
- The branch `feat/music-player-symphonia-from-our-fork` here switches both apps to the fork
  and takes out the workarounds and the entries for FFmpeg that the fork makes unnecessary.
- The branch `fix/music-player-songs-end-where-the-file-says` follows it:
  neither app cut the padding at the end of Opus songs,
  and both have to play the M4A cuts right.
- Then come the whole checks of both apps and the next alpha.
- The fork merges the makers' newest commits once a day by itself
  (its workflow `take-in-the-makers-newest-commits.yml`),
  and only when every test passes.
  A run with something new to merge has not happened yet:
  look at the first one.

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
- 0.2.1-alpha.5 is not on the owner's phone yet:
  a unit of the coordinating session waits until it is plugged in
  and installs it with its volume read as 0.
  Then the record in the release runbook gets its last sentence.
- On `main` for the next alpha since 2026-12-27 10:26,
  checked on Android,
  Linux,
  Windows and the Mac:
  - File details asks an installed `ffprobe` about a file Symphonia cannot read.
  - In tabletop posture the divider lines of Settings move with the text and no longer cut through it.
  - The README pictures of Settings show the volume slider.
  - The test of a film's stretch decides by state,
    so a fast machine no longer fails it.
  - A song that was let go,
    after a skip or because its card leaves,
    is not read on when the look at whether it is a film ends later
    (since 2026-12-27 afternoon,
    both apps).
  - On the desktop,
    opening another folder ends the look through the one before.
    Until then that look went on through the whole old folder,
    which slows a distant share down,
    and for folders that take no writes it wrote into the cached levels of the new one.

  They are small,
  so no alpha is made for them alone (**Written by Claude**).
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
- In 0.2.1-alpha.5:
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
0.2.1-alpha.4 is on the phone.
0.2.1-alpha.5 is on the computer;
the player that runs there since 2026-12-27 09:05 is still alpha.4,
until the owner quits it and starts it again.

- One write of levels opens its file once and comes at most every half minute.
  What that saves there is measured with `measure-9.sh` in the session's folder the next time songs are measured;
  at the moment every song is.

## Not before

- 2027-01-31:
  signing for the Mac,
  and with it the notifications and media keys that need a signed program there.
  The owner said to be asked again on that day.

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
  **Written by Claude**).
- A read that the Flatpak's document portal never answered,
  once in the running player and not in 800 rounds without it:
  [the record](../troubleshooting/xdg-document-portal-a-read-that-is-never-answered.md).
- Windows tests under Wine are with the session that keeps the checks at GitHub.
- A file that opens in a file manager with `gio open` and several names comes one name a call,
  so only the last song stays:
  file managers send one call.
