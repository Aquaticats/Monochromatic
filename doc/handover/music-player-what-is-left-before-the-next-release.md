# Music player: release 0.2.0 and what is left after it

State of 2026-12-26 02:56 (UTC-05:00).
Written by the coordinating session,
which keeps it current;
an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## Release 0.2.0 is on its way

The owner was told and the release branch merged on 2026-12-26 at 02:53;
the run is [51918166737](https://github.com/Aquaticats/Monochromatic/actions/runs/51918166737).
Do not start a second one:
a failed job is started again in that run
([the runbook](../runbook/release-the-music-player.md)).
Everything D178 names,
and the song that never answers,
is on main and tried;
the last records are
[a drive that gives no answer in the running player](../audit/music-player-desktop-app-a-song-that-never-answers-in-the-running-player-2026-12-26.md)
and the third trial in
[the plan for a million songs](../../package/music-player/design/plan-a-million-tracks-on-android.md).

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
  its last round.
  The release does not wait for it.
- The last song among a million on Android,
  `perf/music-player-android-app-the-last-song-sooner-among-a-million-songs`:
  it comes back 24 s to 26 s after a restart,
  long after the first songs stand there.
  Lands after 0.2.0.
- The single Flatpak file updates itself too,
  `feat/music-player-desktop-app-the-single-flatpak-file-updates-itself`.
  Lands after 0.2.0.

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
