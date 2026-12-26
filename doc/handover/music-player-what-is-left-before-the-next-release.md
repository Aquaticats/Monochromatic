# Music player: release 0.2.0 and what is left after it

State of 2026-12-26 04:59 (UTC-05:00).
Written by the coordinating session,
which keeps it current;
an item that lands is deleted here.
The decisions are in [`decisions.md`](../../package/music-player/design/decisions.md),
the text of the release in [`changelog/0.2.0.md`](../../package/music-player/changelog/0.2.0.md),
the steps in [the release runbook](../runbook/release-the-music-player.md).

## Release 0.2.0 is out

[Published](https://github.com/Aquaticats/Monochromatic/releases/tag/music-player-v0.2.0) on 2026-12-26 at 08:58
by run [51951776237](https://github.com/Aquaticats/Monochromatic/actions/runs/51951776237).
All files match `SHA256SUMS` and their attestations,
the Linux program says its version,
and the Flatpak repository and the pages answer.
The download page leads to it.

Left of it:

- The Flatpak installed from our own repository
  ([its runbook](../runbook/music-player-flatpak-repository.md)):
  the job `verify-published` stopped at the runner's old node,
  and with the pinned one it stands still;
  `fix/music-player-release-the-check-of-the-public-files-runs-on-our-node`.
- The release's record in the runbook.
- The released file on the owner's phone.

## Running

The session reads the whole difference of a branch before it lands.

On main since 0.2.0,
so it is in the next release and belongs into its changelog:

- Windows ejects a stick at the first try,
  also while its songs are measured.

Still being worked on,
each on its own branch:

- macOS asks for the keychain password at the first start after an update,
  because every release has another signature,
  `fix/music-player-desktop-app-an-update-on-the-mac-asks-for-no-keychain-password`.
- A release times itself against the last one,
  `test/music-player-desktop-app-a-test-that-times-two-players-in-turns`:
  proven on GitHub,
  its last checks run.

A change to the desktop player runs on Windows and the Mac before it lands:
`gh workflow run music-player-tests-on-windows-and-mac.yml --ref <branch>`
([proposal for the push checks](../planning/music-player-tests-on-windows-and-mac-for-a-branch.md)).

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
