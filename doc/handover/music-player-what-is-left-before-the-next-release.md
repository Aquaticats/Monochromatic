# Music player: what is left before the next release

State of 2026-12-25 22:55 (UTC-05:00).
Written by the coordinating session,
which keeps it current;
an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## What the release waits for

D178 names four pieces that are tried together first.
Three are on main (many songs at once from Explorer,
a folder read only once at a start,
the README pictures).
The fourth is the trial with a million songs on Android:

- Every mend from the first trial is on main since 2026-12-25 22:32.
- The second trial runs on a rented emulator:
  first reading,
  five starts after the program was killed,
  a look for one new song.
  It must show that no start runs out of memory (256 MB of heap),
  how long the whole list takes to appear and how long the window ever stands still.
- Its figures go into
  [`plan-a-million-tracks-on-android.md`](../../package/music-player/design/plan-a-million-tracks-on-android.md).

Seen in the second trial and looked at on the same machine afterwards:
the place in the last song comes back a minute after the start,
and measuring begins a minute after it was asked for,
both only with a library of this size.

Then the four are tried together,
the owner is told once more in the session,
and the release starts (version 0.2.0 in `desktop-app/Cargo.toml` and `android-app/rust/Cargo.toml`).
The version is **Written by Claude**;
the owner was told and did not object.

## Running

Each is one branch;
the session reads its whole difference before it lands.

- Windows sound:
  `test/music-player-desktop-app-headphones-and-a-usb-stick-in-a-windows-guest`.
  A restarted sound service no longer pauses,
  and sound is back after about a second.
  Left:
  the headset pulled and plugged in again,
  quitting while the sound service is stopped,
  suite and Clippy on Windows.
- Windows notifications that are clicked:
  `test/music-player-desktop-app-notifications-clicked-in-a-windows-guest`.
- A song that never answers:
  `fix/music-player-desktop-app-a-song-that-never-answers-does-not-hold-the-player`.
  Seen in the Flatpak:
  the file system of the document portal never answered a read,
  the engine waited for that song's first piece without an end,
  and no button worked any more.
  A network share that hangs does the same.
  A newer wish is to end that wait.
  The release takes this along.
- Flatpak,
  second start and media keys:
  `test/music-player-desktop-app-a-second-start-inside-the-flatpak`.
  Everything tried works,
  also two hundred songs opened at once.
  Left:
  why the portal did not answer.
- Flatpak,
  the repository of our own at Cloudflare (D181):
  `feat/music-player-the-flatpak-repository-at-cloudflare`.
  Afterwards the session makes the storage,
  the program in front of it,
  the signing key with its encrypted backup and the secrets of the release environment.
  The release does not wait for it.
- Android's sound worker onto the shared producer of samples:
  `refactor/music-player-android-app-the-sound-worker-uses-the-shared-ring-producer`.
- The measuring bench without avoidable closures:
  `refactor/music-player-truepeak-core-bench-without-avoidable-closures`.

## Next

- Four README pictures of Android again
  (Search on the opened Fold in light and dark,
  the opened deck on a phone held sideways in light and dark),
  as soon as the trial gives the machine with a graphics card back.
- Format `package/music-player/desktop-app` with one command after the open desktop branches landed.
  The files that would pass the line limit are split already.

## Waits for the owner's phone

- Songs measured in a minute while it charges.
- The time to read the music folder before and after four folders are asked at once.

## Not before

- 2027-01-31:
  signing for the Mac,
  and with it the notifications and media keys that need a signed program there.
  The owner said to be asked again on that day.

## Seen and left

- Windows tests under Wine are with the session that keeps the checks at GitHub.
- A file that opens in a file manager with `gio open` and several names comes one name a call,
  so only the last song stays:
  file managers send one call.
