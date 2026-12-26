# Music player: release 0.2.0 and what is left after it

State of 2026-12-26 04:59 (UTC-05:00).
Written by the coordinating session,
which keeps it current;
an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## Release 0.2.0 is on its third run

The owner was told and the release branch merged on 2026-12-26 at 02:53.
Two runs published nothing,
[51918166737](https://github.com/Aquaticats/Monochromatic/actions/runs/51918166737)
and [51922051945](https://github.com/Aquaticats/Monochromatic/actions/runs/51922051945).
What they met is in [the release runbook](../runbook/release-the-music-player.md),
"Failure modes a previous run met".
The mends are on main,
the last of them since 04:57.
The third run was started from main at 04:58:
[51931393706](https://github.com/Aquaticats/Monochromatic/actions/runs/51931393706).
State at 05:25:
its push checks passed,
the Android build starts,
Windows x64 is due shortly after 06:00.
The Mac job never started:
GitHub had no free Mac and dropped it after 15 minutes.
The unit `mp-release-mac-again` waits for the end of the run,
then runs only the failed jobs again (`gh run rerun 51931393706 --failed`),
up to eight times while no Mac is free,
and stops when any other job is red.
Its output is `mac-again.out` in the session's scratch folder `keep/release-0-2-0`.
Without that unit,
run that one command by hand once the run has ended.
Do not start another run while this one is open,
a dry run of the same workflow included:
all of them share one queue.
If another job is red,
read every red job of the run and of its push checks,
the Android ones too,
before another run.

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

The session reads the whole difference of a branch before it lands.

Finished changes stand together on
`integration/music-player-notifications-last-song-single-flatpak-public-files-and-the-place-on-a-stick`,
where they are checked as one:
the desktop check runs,
the Android tests are green and their lint runs,
the release steps passed.
They land on main when both checks are green;
the release's proof has passed,
so they no longer stand in its way.
In it:

- Windows notifications that are clicked.
- The last song among a million on Android.
- The single Flatpak file updates itself too.
- The release tries its own public files.
- The player's time limits are a job of the release
  ([D184](../../package/music-player/design/decisions.md)).
- The USB stick cases that nobody had tried,
  and the place in the song when a stick comes back under another letter.

Still being worked on,
each on its own branch:

- Alphas of the player come out of the release workflow,
  `feat/music-player-release-workflow-brings-out-alphas-without-the-long-gates`
  ([D185](../../package/music-player/design/decisions.md)):
  built and read;
  its own tests have not run yet,
  and an alpha must save no Alpine cache.
  The first alpha may come before or after 0.2.0.
- The release times the new version against the last one,
  `test/music-player-desktop-app-a-test-that-times-two-players-in-turns`.
- Why Windows refuses to eject a stick while its songs are measured,
  `test/music-player-desktop-app-why-windows-refuses-to-eject-a-stick-being-measured`.
- Why the second Windows build of a release takes 34 minutes,
  `perf/music-player-release-the-second-build-on-the-windows-machine-takes-less`;
  the two builds stay in one job
  ([the grouping stays](../decision/music-player-releases.md)).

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
