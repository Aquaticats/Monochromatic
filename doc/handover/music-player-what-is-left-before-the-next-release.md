# Music player: what is left before the next release

State of 2026-12-25 23:17 (UTC-05:00).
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
  - a tapped song sounded after 4.3 s while songs were measured and the folder was read again;
    the main thread stood for 1.5 s of it.
    The trial's machine records such taps now,
    the cause is not known yet;
  - the last song comes back a minute after the start:
    `perf/music-player-android-app-the-last-place-comes-back-before-all-rows-are-taken`;
  - the page of the list is read again about 75 times a second while songs are measured:
    `perf/music-player-android-app-only-a-measured-song-on-the-page-reads-the-page-again`.
- Measuring begins a minute after it was asked for.
  Also recorded on that machine;
  the release does not wait for it.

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
  the repository of our own at Cloudflare (D181):
  `feat/music-player-the-flatpak-repository-at-cloudflare`.
  Afterwards the session makes the storage,
  the program in front of it,
  the signing key with its encrypted backup and the secrets of the release environment.
  The release does not wait for it.
- Android's sound worker onto the shared producer of samples:
  `refactor/music-player-android-app-the-sound-worker-uses-the-shared-ring-producer`.
- The Rust format of `package/music-player/desktop-app`:
  `style/music-player-desktop-app-the-rust-format`,
  in its check.
  The open desktop branches format themselves before they merge main.

## Next

- Four README pictures of Android again
  (Search on the opened Fold in light and dark,
  the opened deck on a phone held sideways in light and dark),
  as soon as the trial gives the machine with a graphics card back.

## Waits for the owner's phone

- Songs measured in a minute while it charges.
- The time to read the music folder before and after four folders are asked at once.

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
