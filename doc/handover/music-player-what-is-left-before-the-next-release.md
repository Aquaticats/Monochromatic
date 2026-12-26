# Music player: release 0.2.0 and what is left after it

State of 2026-12-26 04:59 (UTC-05:00).
Written by the coordinating session,
which keeps it current;
an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## Release 0.2.0 is running

Run [51948335447](https://github.com/Aquaticats/Monochromatic/actions/runs/51948335447),
started from main at 07:33 on 2026-12-26 (**Written by Claude**).
Before it publishes,
two looks can still stop it with `gh run cancel`:
Clippy for the player's Windows code,
and pictures of the Mac window,
which is built with a newer Apple SDK now.

The runs before it published nothing;
what stopped them is in [the release runbook](../runbook/release-the-music-player.md),
"Failure modes a previous run met".
The Mac file comes from a Namespace machine
([D186](../../package/music-player/design/decisions.md)).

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
so they come with 0.2.0:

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
- Alphas of the player come out of the release workflow
  ([D185](../../package/music-player/design/decisions.md),
  [the runbook's section](../runbook/release-the-music-player.md#an-alpha-release));
  no alpha has tried it yet.

Still being worked on,
each on its own branch:

- The release times the new version against the last one,
  `test/music-player-desktop-app-a-test-that-times-two-players-in-turns`.
- Windows refuses a first ejection while songs are measured,
  because a look at a file's size and date was not counted as open:
  the mend is written,
  its proof is being made,
  `test/music-player-desktop-app-why-windows-refuses-to-eject-a-stick-being-measured`.
- How the Mac window looks and works when built with the newer Apple SDK,
  `ci/music-player-the-mac-window-built-with-the-newer-apple-sdk`.
- How long the long release builds take on bigger Namespace machines,
  a proposal for the owner,
  `ci/music-player-the-long-release-builds-on-bigger-namespace-machines`.
- Clippy for the player's Windows code in the push checks,
  `fix/music-player-desktop-app-clippy-for-windows`.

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
