# Music player: release 0.2.0 and what is left after it

State of 2026-12-26 04:25 (UTC-05:00).
Written by the coordinating session,
which keeps it current;
an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## Release 0.2.0 waits for its third run

The owner was told and the release branch merged on 2026-12-26 at 02:53.
Two runs published nothing,
[51918166737](https://github.com/Aquaticats/Monochromatic/actions/runs/51918166737)
and [51922051945](https://github.com/Aquaticats/Monochromatic/actions/runs/51922051945).
What they met is in [the release runbook](../runbook/release-the-music-player.md),
"Failure modes a previous run met".
The mends for the desktop are on `fix/music-player-two-tests-wait-for-what-another-thread-still-does`.

Before the third run is started,
once,
from main,
with no other release run active and the tag absent:

- that branch is on main,
  with the whole check green on its last state;
- `MediaIndexListingHeapTest` on Android is right every time.
  It is red in about one run of four,
  also in the push checks of the second run,
  which refuse the release.
  Its mend is on `fix/music-player-android-app-the-heap-tests-count-only-what-the-songs-hold`;
- every red job of the push checks is read,
  the Android ones too.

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
the session reads its whole difference before it lands,
and all of them land after 0.2.0.

- Windows notifications that are clicked:
  `test/music-player-desktop-app-notifications-clicked-in-a-windows-guest`,
  done,
  read and tested.
- The last song among a million on Android,
  `perf/music-player-android-app-the-last-song-sooner-among-a-million-songs`,
  done and read;
  its check runs.
- The single Flatpak file updates itself too,
  `feat/music-player-desktop-app-the-single-flatpak-file-updates-itself`,
  done and read.
  To look at before it lands:
  its build job now belongs to the GitHub environment `music-player-flatpak`,
  which may refuse a run from another branch than main.
- The release times the new version against the last one,
  `ci/music-player-the-release-times-the-new-version-against-the-last-one`,
  with the test it runs,
  `test/music-player-desktop-app-a-test-that-times-two-players-in-turns`
  ([D184](../../package/music-player/design/decisions.md)).
- The release tries its own public files,
  `ci/music-player-the-release-tries-its-own-public-files`.
- The USB stick cases that nobody had tried,
  `test/music-player-desktop-app-the-usb-stick-cases-that-were-left-in-a-windows-guest`:
  the audit page,
  the program that stopped Windows from ejecting the stick,
  and the cases with a paused song.
- The place in the song when a stick comes back under another letter,
  `fix/music-player-desktop-app-a-folder-back-under-another-path-opens-at-the-place-in-the-song`:
  it was lost in the Windows guest,
  which the README says it is not.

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
