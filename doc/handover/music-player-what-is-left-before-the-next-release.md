# Music player: release 0.2.0 and what is left after it

State of 2026-12-26 14:55 (UTC-05:00).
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

Left of it:

- The released file on the owner's phone,
  once it is plugged in again.

## The first alpha is out

[0.2.1-alpha.1](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.1-alpha.1),
published on 2026-12-26 at 10:24;
[the record](../runbook/release-the-music-player.md) says what was checked.
It carries two fixes since 0.2.0,
which also belong into the changelog of the next plain version:

- Windows ejects a stick at the first try,
  also while its songs are measured.
- macOS asks for no keychain password at the first start after an update.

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
  what concerns tests and tools,
  and what no longer applies.
- Open until release 0.2.0 is on the owner's phone:
  the mended ones of the Android app
  (each has a comment of 2026-12-16 that says what was mended).
- On `main` since 2026-12-26 and in no release yet:
  the priority of the sound thread on Windows (issue 6263),
  the window's code,
  the checks that drive the window,
  the documents and the design pages' checks,
  the Android app
  (it asks for the position only while it is visible,
  drops songs with a blank name,
  and closes the third opener of files when it ends)
  and its tests.
- Being mended on its own branch:
  the desktop app.
  Its tests pass on Windows and on the Mac;
  the whole Linux check runs.
- The unit tests of the Android app take 12 to 14 minutes at GitHub.
  Two branches shorten that:
  four test processes with a smaller heap,
  and the Rust parts of the build kept from one run to the next.
  The CI session adds the cache entry when it is told the task names,
  the outputs and the size
  ([what was measured](../planning/where-the-android-unit-tests-leg-spends-its-time.md)).
- Issues 1083 and 1064 wait for a run of `package/debounced-folder-watch/core-rust`'s tests on a Mac.
- Left open and not started:
  70 issues that ask to replace patterns (regular expressions) with other code,
  66 of them in pages and tools of the design.
  Nobody using the player meets them,
  and such wishes stay open until the owner asks for them
  ([the owner's words of 2026-12-17](questions-for-the-owner.md)).

## On the owner's phone

The owner allows trials at any time.
The state of main of 2026-12-26 02:15 is installed and plays without a dropout.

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
