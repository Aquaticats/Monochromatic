# Music player: release 0.2.0 and what is left after it

State of 2026-12-26 19:18 (UTC-05:00).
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

## Three alphas are out

[0.2.1-alpha.3](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.1-alpha.3),
published on 2026-12-26 at 19:12,
follows those of 10:24 and 15:49;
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
- Being worked on (**Written by Claude**):
  `ci/music-player-tests-on-windows-and-mac-the-packages-of-the-app-too` lets the run on Windows and the Mac
  test the packages the app is built from as well.
  All eighteen pass on Windows.
  On the Mac one fails:
  on a FAT drive a song does not come back from the trash (`package/trash-and-put-back`);
  it stays in the trash,
  and its cause is being looked for.
  The branch also mends an answer of `package/debounced-folder-watch` that the player does not use.
- Being worked on:
  File details shows every tag and every fact of a song
  ([D188](../../package/music-player/design/decisions.md)).
  Three branches:
  the new package `package/audio-file-facts/core-rust` on
  `feat/audio-file-facts-every-fact-a-sound-file-holds-in-one-ordered-list`,
  and the dialogs of both apps,
  made from it,
  on `feat/music-player-desktop-app-file-details-shows-every-fact-of-a-song`
  and `feat/music-player-android-app-file-details-shows-every-fact-of-a-song`.
  The code of all three was read on 2026-12-26 and is being mended in a second round;
  the owner then asked for columns,
  a larger dialog and nothing on a hinge,
  which D188 holds.
- Being worked on:
  "Show in file manager" opens the file manager with the song selected
  ([D189](../../package/music-player/design/decisions.md)),
  on `fix/music-player-desktop-show-in-file-manager-opens-it-with-the-song-selected`,
  with a new package `package/show-in-file-manager/core-rust`.
- When both are on `main`:
  release 0.2.1-alpha.4,
  then the owner's phone and computer (D187).
- After 0.2.1-alpha.4:
  a file Symphonia refuses without good reason goes to the installed FFmpeg
  ([D190](../../package/music-player/design/decisions.md)),
  on `feat/music-player-desktop-app-installed-ffmpeg-reads-what-symphonia-wrongly-refuses`.
  Beside it a search for further proven cases,
  on `docs/planning-which-files-symphonia-refuses-and-ffmpeg-reads`:
  the search itself is done,
  and the cause of the wrong sound of 32-bit FLAC files is being proven with a small fix.
  What Android,
  and a computer without FFmpeg,
  do with a 32-bit FLAC file is decided when the size of that fix is known.
- After 0.2.1-alpha.4:
  an Ogg file joined from several streams plays only its first one,
  because the desktop player takes Symphonia's `ResetRequired` for the end of the song
  (`package/music-player/desktop-app/src/decode.rs` and `opus.rs`).
  Find what Android does,
  then play such a file to its end.
  Both apps list WebM and Matroska files from then on,
  on `feat/music-player-both-apps-list-webm-and-matroska-files`.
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
- After 0.2.1-alpha.4:
  UniFFI comes from its makers again and no longer from a copy of our own.
  The owner on 2026-12-26:
  "We don't need our own copy of uniffi since upstream merged our pr,
  right?"
  The copy's only commit is [upstream's pull request 3130](https://github.com/mozilla/uniffi-rs/pull/3130),
  merged on 2026-12-21.
  No release holds it yet,
  so the three pins in `rust-catalog.toml` go to a commit of upstream's `main`
  (**Written by Claude**).
  Being worked on,
  on `fix/uniffi-kotlin-jni-a-closed-object-refuses-calls-instead-of-reading-freed-memory`.
  With upstream's commit of 2026-12-23 six tests of the Android search fail (2026-12-26);
  with the commit before it,
  where our own change was merged,
  they pass,
  so the branch pins that one.
  The later one failed in the unit tests only:
  their loader made a new copy of the library at every call.
  That is being proven and mended there,
  and the branch then follows upstream's newest `main`
  ([D191](../../package/music-player/design/decisions.md)).
- On the same branch:
  in the Kotlin code UniFFI generates,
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
0.2.1-alpha.3 is on both since 2026-12-26 19:14;
the player that runs on the computer is still 0.2.1-alpha.2 until the owner quits it.
After that,
listen on the session bus whether only the player still sends progress for its taskbar button.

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
