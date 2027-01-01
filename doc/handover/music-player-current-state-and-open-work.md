# Music player: current state and open work

State of 2026-12-31T17:14:00-05:00.
Whoever works on the player next keeps this current,
and an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## What the review of 2026-12-31 asked for

The owner handed over a page of open problems and wrote:
"Do this.
You pick your order,
raise anything you think is sus with me as you go."
All of it is gathered on the branch `fix/music-player-what-the-review-of-2026-12-31-found`,
which has `main` with the new decoder in it and is not on `main` itself yet.
The owner's answers are D205 to D216,
D218 and D220,
what Claude settled is D217 and D219.

Done on that branch,
in both apps where both had the fault:
the playing song marked in its row and in Search,
a song that cannot be played says so,
Undo that chooses the song again,
letters that follow the folder names,
Search after signs and apostrophes,
measuring that does not pile up behind skipped songs,
Android's backup with the settings only.
On the desktop also:
the end of the seek bar,
a folder list that stays put,
tips and selected text in the player's colors,
the notice about a folder the system does not watch,
texts a screen reader hears once.

Since then also done there:
text and rows that grow with the system's size on every page of the desktop,
the page Text size in sp,
Android names on two lines,
the new window that fits its screen,
the trash in the Flatpak
(it offers "Move to trash" and says why Delete could do nothing),
the font as a package (`package/font/roboto-flex`),
and the playback controls as one layout.

Names on two lines in every list of both apps,
Android in Roboto Flex with the graded title,
Android's rows whole in their first frame,
its folder letters from the shared crate,
hidden playback controls that draw nothing,
and the sound,
keyboard and device tests at night are on it too.

What the branch still waits for:

- The desktop's song list lays out every name again at each change of the pane's width,
  not only those in view.
  An agent takes each name's width once instead
  (`perf/music-player-desktop-app-the-song-lists-heights-come-from-each-names-width-once`);
  its files hold the last findings of Clippy.
- Stored samples are turned into sound up to fifteen times slower on `main` since the afternoon of 2026-12-31
  (`package/audio-decode/core-rust/src/pcm.rs`,
  commit 6527b1dc59c);
  the repair is on
  `perf/audio-decode-core-rust-stored-samples-become-sound-by-vector-instructions-again`.
- Then both suites once more on the merged branch.

What comes after the branch,
and does not hold it:

- The desktop on Slint's main branch,
  with `font-variations` and the screen reader from our forks
  (`Aquaticat/slint`,
  branch `music-player`,
  and `Aquaticat/accesskit`;
  D218).
  Then the desktop takes Roboto Flex,
  and a title no longer breaks at another word when its song starts.
  The owner sees the text of the pull request to Slint before anything is posted.
- One of everything:
  the play queue is one crate and the desktop plays from it
  (`refactor/music-player-the-play-queue-is-one-crate`,
  merged after this branch has landed;
  the desktop's whole suite has not run on it).
  Android is being moved onto it,
  which also ends a fault there:
  with Shuffle the folder on,
  Next can play a song from the folder shown before.
  The session (what a restart remembers) follows.
- Android's screens written from the desktop's `.slint` files
  ([plan](../planning/compose-screens-from-slint-files.md)).
  The generator reads the early document and writes one composable for each component,
  and box layouts give Slint's places and sizes in nineteen drawings;
  neither is merged.
  Being written:
  the first component on the real layouts,
  flexbox,
  `if` and `for`,
  and `ListView`.
  A list in the form the generator is to write is as fast as the handwritten one on the emulator
  ([the measurement](../audit/the-new-song-list-form-is-as-fast-as-the-handwritten-one-2026-12-31.md)).
  On 2026-12-31 at 17:56 the owner said "yes" to the generated list going on their phone:
  once the generator itself has written the list and its tests are green,
  it is installed there beside the handwritten one,
  and both are measured.
- Freya beside Slint for the desktop window (D220),
  on the branch `try/music-player-desktop-window-in-freya`,
  which is never merged.
  Its window is being finished,
  and typing Chinese is being measured in the Slint window first
  (the nested session has `--input-method` for it).
  Then both are measured,
  and the owner decides.

When the branch has all it waits for:
the push checks,
one run on Windows and macOS,
a scan,
the merge to `main`,
and a comment on each issue it mends.
One alpha release comes when everything of this stretch is finished,
by the owner's word of 2026-12-31
([D221](../../package/music-player/design/decisions.md) lists what that is).

## The Rust decoder

The [shared Rust reader](../../package/audio-decode/core-rust/README.md) runs in both apps on `main`
([D202 to D204](../../package/music-player/design/decisions.md)).
Codex built it,
and the owner handed that session to the music player session on 2026-12-31 with
"No need to recheck."
No release has it.

Its files,
those of [the file facts](../../package/audio-file-facts/core-rust/README.md) and the decoders are explained line by line for somebody who knows only TypeScript.
The containers,
the file facts and AAC (`package/audio-decode/aac`) are done and on `main`,
without a finding of the linter or of Clippy for Linux and the Mac.
MP3 is a package of ours too (`package/audio-decode/mp3`);
eight agents explain it,
each some of its files,
and the linter and Clippy for the Mac stay red until they have finished.
The comparison programs (`package/audio-decode/core-rust.bench`) are explained by a ninth.
After that the linter runs over all of it once more.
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
0.2.1-alpha.6 is on the phone and on the computer.

- One write of levels opens its file once and comes at most every half minute.
  What that saves there is measured the next time songs are measured,
  with [the program beside the first measurement](../audit/music-player-what-writing-levels-costs-on-the-owners-phone-2026-12-25.md):
  the version that takes Symphonia from the fork measures every song once more.

## To look at once

- The nightly run of 2026-12-27
  ([run](https://github.com/Aquaticats/Monochromatic/actions/runs/52099269565))
  was red for the desktop player in Clippy and in `test.alpine`.
  Both were mended the same morning (`5059485ed45`,
  `a7e14f6e7e6`);
  no nightly run has ended since,
  so look at the next one.
- The icon for macOS 27 landed on 2026-12-28 without its own run on Windows and the Mac.
  The nightly check `music-player-desktop-tests` of `push-checks` runs those tests:
  look whether it is green.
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
  **Written by Claude**).
- A read that the Flatpak's document portal never answered,
  once in the running player and not in 800 rounds without it:
  [the record](../troubleshooting/xdg-document-portal-a-read-that-is-never-answered.md).
- Windows tests under Wine are with the session that keeps the checks at GitHub.
- A file that opens in a file manager with `gio open` and several names comes one name a call,
  so only the last song stays:
  file managers send one call.
