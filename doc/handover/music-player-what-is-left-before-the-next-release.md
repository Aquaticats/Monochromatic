# Music player: release 0.2.0 and what is left after it

State of 2026-12-26 03:32 (UTC-05:00).
Written by the coordinating session,
which keeps it current;
an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## Release 0.2.0 is on its second run

The owner was told and the release branch merged on 2026-12-26 at 02:53.
The first run,
51918166737,
published nothing:
six jobs were red,
none for a fault of the player.
What it met is in [the release runbook](../runbook/release-the-music-player.md),
"Failure modes a previous run met";
the mends are on main since 03:29.
The second run was started from main at 03:30:
[51922051945](https://github.com/Aquaticats/Monochromatic/actions/runs/51922051945).
Do not start another one while it runs.

- The second trial is done:
  the app lived through a first start,
  five restarts and a rescan,
  held at most 170 of 256 MB (161 in the restarts),
  and showed the whole list after 5.2 s to 5.7 s.
  Figures:
  [`plan-a-million-tracks-on-android.md`](../../package/music-player/design/plan-a-million-tracks-on-android.md),
  its last section.
- It showed faults that are mended and on main,
  to be measured in the third trial,
  which runs since 2026-12-26 01:03 (unit `mp-million-six`):
  - a tapped song sounded after 2.4 s to 4.3 s in folders whose program names songs by numbers
    (cloud drives,
    Android's media store);
  - the page of the list was read again about 75 times a second while songs are measured;
  - measuring began a minute after it was asked for,
    because every row's address was built,
    taken apart and looked up again;
  - the last song came back after a minute,
    now as soon as the folder's place answers,
    before the other rows.
When the run has ended:

- the public downloads and their attestations,
  as the runbook says;
- the Flatpak installed from the repository of our own on a rented machine
  ([its runbook](../runbook/music-player-flatpak-repository.md));
- the address of the help page that the app opens;
- `package/music-player/README.md` names 0.2.0 instead of 0.1.21;
- the release's record in the runbook;
- the released file on the owner's phone.

## Running

Each is one branch;
the session reads its whole difference before it lands.

- Windows notifications that are clicked:
  `test/music-player-desktop-app-notifications-clicked-in-a-windows-guest`,
  done and read;
  one package's tests are looked at once more.
  Lands after 0.2.0.
- The last song among a million on Android,
  `perf/music-player-android-app-the-last-song-sooner-among-a-million-songs`:
  it comes back 24 s to 26 s after a restart,
  long after the first songs stand there.
  Lands after 0.2.0.
- The single Flatpak file updates itself too,
  `feat/music-player-desktop-app-the-single-flatpak-file-updates-itself`.
  Lands after 0.2.0.

- The USB stick cases that nobody had tried,
  `test/music-player-desktop-app-the-usb-stick-cases-that-were-left-in-a-windows-guest`.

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
