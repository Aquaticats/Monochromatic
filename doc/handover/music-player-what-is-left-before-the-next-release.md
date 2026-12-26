# Music player: release 0.2.0 and what is left after it

State of 2026-12-26 04:59 (UTC-05:00).
Written by the coordinating session,
which keeps it current;
an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## Release 0.2.0 needs a new run

Three runs published nothing:
[51918166737](https://github.com/Aquaticats/Monochromatic/actions/runs/51918166737)
and [51922051945](https://github.com/Aquaticats/Monochromatic/actions/runs/51922051945)
met the faults in [the release runbook](../runbook/release-the-music-player.md),
"Failure modes a previous run met",
which are mended.
In [51931393706](https://github.com/Aquaticats/Monochromatic/actions/runs/51931393706)
everything was green but the Mac file,
for which GitHub had no machine in three tries;
it was stopped at 06:25.
The owner wants no Mac of GitHub's for the player's releases any more
([D186](../../package/music-player/design/decisions.md)).

The next run is started from main,
by one dispatch,
as soon as:

- the trial on `ci/music-player-the-mac-file-of-a-release-comes-from-a-namespace-machine`
  has built the Mac file on a Namespace machine with a green test suite,
  and its change of the runner is on main;
- `package/music-player/changelog/0.2.0.md` names what came to main since 05:30.

A change that is ready by then comes along;
none is waited for.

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

Finished and on main since 05:30,
for the release after 0.2.0
(its changelog does not name them yet):

- Windows notifications that are clicked.
- The last song among a million on Android.
- The single Flatpak file updates itself too.
- The release tries its own public files
  (job `verify-published`),
  and the player's time limits are a job of the release
  ([D184](../../package/music-player/design/decisions.md)).
- The place in the song when a stick comes back under another letter,
  and the USB stick cases that nobody had tried.
- The two Windows builds of a release take less time
  ([measured](../planning/music-player-windows-second-build-measured-2026-12-26.md));
  the next release that is not an alpha shows how much.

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
