# Music player: what is left before the next release

State of 2026-12-26 00:30 (UTC-05:00).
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

- The second trial is done:
  the app lived through a first start,
  five restarts and a rescan,
  held at most 170 of 256 MB (161 in the restarts),
  and showed the whole list after 5.2 s to 5.7 s.
  Figures:
  [`plan-a-million-tracks-on-android.md`](../../package/music-player/design/plan-a-million-tracks-on-android.md),
  its last section.
- It showed faults that are mended before the release (**Written by Claude**):
  - a tapped song sounded after 2.4 s to 4.3 s,
    for folders whose program names songs by numbers and not by paths
    (cloud drives,
    Android's media store;
    the phone's own storage gives paths and is not affected):
    the main thread walks the whole list several times per tap to find the song that was loaded.
    `perf/music-player-android-app-a-song-of-a-numbered-provider-is-found-without-walking-the-list`,
    read,
    in its whole check;
  - the page of the list is read again about 75 times a second while songs are measured:
    `perf/music-player-android-app-only-a-measured-song-on-the-page-reads-the-page-again`,
    read,
    in its whole check.
- Measuring begins a minute after it was asked for,
  and the first minute of a start computes far more than it must:
  for every row the address is built,
  taken apart and looked up again.
  `perf/music-player-android-app-a-row-is-asked-by-its-place-and-not-by-its-address`,
  read,
  in its whole check.
  The release does not wait for it (**Written by Claude**).

Mended and on main,
to be measured in the next trial with a million songs:
the last song comes back as soon as the list stands,
no longer after a minute.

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
  The attempt to open the new output at once is taken out (**Written by Claude**):
  it saved nothing in the guest,
  and it was the one way on which a pulled headset could go on loud over the speakers.
  Left:
  that,
  its test,
  suite and Clippy on Windows and Linux.
  It takes the record of the headset along
  (`test/music-player-desktop-app-a-headset-pulled-and-plugged-in-a-windows-guest`:
  paused in nine of nine pulls,
  went on at the same place).
- Windows notifications that are clicked:
  `test/music-player-desktop-app-notifications-clicked-in-a-windows-guest`.
  A click starts the player once more,
  which brings the running one to the front.
  Left:
  the clicks on a covered and a minimized window,
  a click after the player has quit,
  and the Pause button of the measuring notification,
  which Windows did not show.
- A song that never answers:
  `fix/music-player-desktop-app-a-song-that-never-answers-does-not-hold-the-player`.
  Seen in the Flatpak:
  the file system of the document portal never answered a read,
  the engine waited for that song's first piece without an end,
  and no button worked any more.
  A network share that hangs does the same.
  A newer wish is to end that wait.
  Built and read;
  mended after the reading:
  a button during a hung seek made the engine spin,
  Next could end the song it had just asked for,
  and a click on the bar dropped a song that was opening.
  Left:
  the tests of these and the real player on a file system that hangs.
  The release takes this along.
- Flatpak,
  the repository of our own at Cloudflare (D181):
  `feat/music-player-the-flatpak-repository-at-cloudflare`.
  Read;
  an upload cut right before its last file was taken for finished,
  and every client would have got a signature error until the next release:
  the order of the files changes,
  and the trial cuts after each of them.
  Afterwards the session makes the storage,
  the program in front of it,
  the signing key with its encrypted backup and the secrets of the release environment.
  The release does not wait for it.

## Next

- Four README pictures of Android again
  (Search on the opened Fold in light and dark,
  the opened deck on a phone held sideways in light and dark),
  second round since 00:14:
  `docs/music-player-android-app-four-readme-pictures-again`.

## On the owner's phone, running

The owner is back and allows trials at any time.
The state of main of 2026-12-26 00:17 is installed and plays without a dropout.

- The levels are written about every six seconds while songs are measured,
  each write opens the file eight times,
  and Android scans the file after each:
  about half a processor core for nothing.
  `perf/music-player-android-app-one-write-of-levels-opens-the-file-once`
  opens it once and writes at most every half minute (**Written by Claude**).
  Afterwards measured again on the phone with
  `measure-9.sh` in the session's folder.
- The time until the music folder is read after a fresh start:
  8.5 s to 10.8 s in the version before,
  10.0 s to 17.1 s with four folders asked at once,
  but with some 3,000 songs still to measure,
  which the version before had not.
  The unit `mp-phone-starts` waits until all are measured and times six starts.
  If four at once is not faster there,
  it is asked only of providers that answer slowly.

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
