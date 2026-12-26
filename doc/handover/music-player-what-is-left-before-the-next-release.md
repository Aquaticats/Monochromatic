# Music player: release 0.2.0 and what is left after it

State of 2026-12-26 04:59 (UTC-05:00).
Written by the coordinating session,
which keeps it current;
an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## Release 0.2.0 is running

Run [51951776237](https://github.com/Aquaticats/Monochromatic/actions/runs/51951776237),
started from main at 08:05 on 2026-12-26 (**Written by Claude**).
The runs before it published nothing;
what stopped them is in [the release runbook](../runbook/release-the-music-player.md),
"Failure modes a previous run met".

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
each on its own branch,
for the release after 0.2.0:

- Windows refuses a first ejection while songs are measured:
  the mend is proven (10 of 10 against 4 of 10),
  a gap beside it is being closed,
  `test/music-player-desktop-app-why-windows-refuses-to-eject-a-stick-being-measured`.
- macOS asks for the keychain password at the first start after an update,
  because every release has another signature,
  `fix/music-player-desktop-app-an-update-on-the-mac-asks-for-no-keychain-password`.
- The player's Windows and Mac tests for a branch,
  so that no test meets Windows first in a release,
  `ci/music-player-its-windows-and-mac-tests-run-for-a-branch-on-namespace`.
- The release times the new version against the last one,
  `test/music-player-desktop-app-a-test-that-times-two-players-in-turns`:
  it lands once 0.2.0 is published,
  so that 0.2.0 is what it compares with.

For the owner to decide:

- Whether the Windows files of a release may come from a Namespace machine:
  a release gets 7 minutes shorter,
  and they are built on Windows Server 2022 instead of 2025
  ([measured](../planning/music-player-release-builds-on-namespace-measured-2026-12-26.md)).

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
