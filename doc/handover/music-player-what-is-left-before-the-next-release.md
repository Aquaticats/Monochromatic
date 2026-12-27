# Music player: release 0.2.0 and what is left after it

State of 2026-12-27 02:15 (UTC-05:00).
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
- Being worked on for the next alpha,
  both on `feat/music-player-both-apps-list-webm-and-matroska-files`
  ([D190](../../package/music-player/design/decisions.md)):
  both apps list WebM and Matroska files,
  and on the desktop a file Symphonia refuses without good reason goes to the installed FFmpeg.
  Read whole on 2026-12-27.
  Before it lands (**Written by Claude**):
  one landing after a seek that nobody has explained,
  one home for the code that both apps now have twice,
  and a measurement that an ordinary song does not start later,
  because every song now begins with a few pieces until its header is read.
- Not decided:
  what Android,
  and a computer without FFmpeg,
  do with a 32-bit FLAC file.
  Today they play it as Symphonia decodes it,
  which is wrong for some of them
  ([the proof](../planning/which-files-symphonia-refuses-and-ffmpeg-reads.md)).
- An Ogg file joined from several streams plays only its first one.
  `fix/music-player-both-apps-play-joined-ogg-files-to-their-end` plays such files to their end in both apps,
  but with more than three thousand new lines and a look through every ordinary Ogg file when it opens,
  so it is not merged (**Written by Claude**).
  None of the owner's Ogg files is a joined one.
  A much smaller way is looked for once the WebM branch is on `main`,
  because both change the same lines.
- Being worked on:
  the checks that drive the running desktop app (`package/music-player/desktop-e2e`),
  on `fix/music-player-desktop-e2e-the-checks-ask-for-the-player-as-it-is-today`.
  On 2026-12-27 eight of them were red with 0.2.1-alpha.4,
  and six of these also with 0.2.1-alpha.3:
  they ask for what the player no longer does,
  or cannot pass as root.
  The other two read the list one key too early.
  Once,
  with 0.2.1-alpha.3,
  Alt+1 did not move the keyboard to the folder list;
  whether the check or the player failed there is being found out.
- Being worked on:
  0.2.1-alpha.4 used by hand on a rented Linux machine,
  on `chore/music-player-0.2.1-alpha.4-the-desktop-app-used-like-a-person`;
  the last movements are tried on the published file.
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
- Being worked on for the next alpha:
  UniFFI comes from its makers again and no longer from a copy of our own
  ([D191](../../package/music-player/design/decisions.md)).
  The owner on 2026-12-26:
  "We don't need our own copy of uniffi since upstream merged our pr,
  right?"
  and "Fix our fault and try to track latest UniFFI."
  On `fix/uniffi-kotlin-jni-a-closed-object-refuses-calls-instead-of-reading-freed-memory`:
  the app runs with the makers' newest commit,
  the fault was the loader of our unit tests,
  and the daily update will follow the makers' `main`.
  `rust-catalog.toml` keeps its format,
  because the released `cargo-shadow` refuses a list with a key it does not know (**Written by Claude**).
  The test that no short value in File details breaks into two lines (`feat/music-player-android-app-file-details-shows-every-fact-of-a-song`) lands with it.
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
0.2.1-alpha.4 is on the computer since 2026-12-27 02:11;
the player that runs there is still 0.2.1-alpha.2 until the owner quits it.
The phone has 0.2.1-alpha.3;
it was not plugged in,
and the unit `mp-dog4-phone` installs the new version when it is.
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
