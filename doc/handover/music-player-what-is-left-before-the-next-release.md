# Music player: what is left before the next release

State of 2026-12-26 02:09 (UTC-05:00).
Written by the coordinating session,
which keeps it current;
an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## What the release waits for

The four pieces D178 names are on main and tried:
many songs at once from Explorer,
a folder read only once at a start,
the README pictures,
and the trial with a million songs on Android
(third trial,
2026-12-26 01:24 to 01:50,
[its figures](../../package/music-player/design/plan-a-million-tracks-on-android.md)).
What is left:

- A song that never answers,
  `fix/music-player-desktop-app-a-song-that-never-answers-does-not-hold-the-player`.
  A network share or a document portal that hangs held the engine for ever,
  and no button worked any more;
  a newer wish ends that wait.
  - A fault of the branch itself is mended on it:
    a quit while the saved song's drive gave no answer saved the song's start instead of the person's place,
    which the version on main keeps.
    An older test had been red over it in every check of the branch,
    and was taken for a fault of the new tests at first.
  - Open:
    `a_hung_seek_is_ended_by_pause_and_the_engine_answers` was red in three of nine repeats.
    Whether that is the player or the test is being measured with and without the mend (unit `mp-hung-seek`).
  - Open:
    the real player on a file system that hangs
    (job `music-player-desktop-a-song-that-never-answers-does-not-hold-the-player-4`).
- Then the owner is told once more in the session,
  and the release starts by merging
  `build/music-player-the-release-0-2-0-everything-ready-but-not-started`,
  which holds the version 0.2.0,
  the changelog and the mended runbook and READMEs.
  **Never merge that branch before the owner was told**:
  a changed version on main starts the release by itself.
  Before the merge the changelog gets its sentences for what landed since:
  a drive that hangs no longer holds the buttons,
  the phone's media service has less to do,
  and the click on a Windows notification if that landed.

The version is **Written by Claude**;
the owner was told and did not object.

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
  `feat/music-player-desktop-app-the-single-flatpak-file-updates-itself`,
  not begun.
  Lands after 0.2.0.
- One test of the window on Windows,
  `scale_1m_window_is_bounded_by_the_page`,
  took 227 ms against its bar of 150 ms in one run of the suite.
  The run 51913103569 times it alone and beside others in turns.

## On the owner's phone

The owner allows trials at any time.
The state of main of 2026-12-26 00:17 is installed and plays without a dropout.

- One write of levels opens its file once and comes at most every half minute;
  on main since 2026-12-26 02:08.
  The build for the phone runs (unit `mp-phone-build-10`);
  then `measure-9.sh` in the session's folder measures again what Android's media service costs,
  if songs are left to measure.
- The time until the music folder is read after a fresh start:
  8.5 s to 10.8 s in the version before,
  10.0 s to 17.1 s with four folders asked at once,
  but with some 3,000 songs still to measure,
  which the version before had not.
  The unit `mp-phone-starts` waits until all are measured and times six starts.
  If four at once is not faster there,
  it is asked only of providers that answer slowly.

## After the release

- The Flatpak repository (D181) stands and is empty;
  the release fills it.
  Then an installation from it and an update are tried on a machine
  ([the runbook](../runbook/music-player-flatpak-repository.md)).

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
