# Music player: a second start inside the Flatpak (2026-12-26)

**Written by Claude.**
Trial of decisions D171 and D175 of the music player
in the real Flatpak sandbox on a rented Ubuntu 24.04.5 machine,
with Flatpak 1.14 and the app installed from a build of commit `5dd849bcfbbafc9c11d097df76be0a738702e602`.
The display was `Xvfb :99` with `SLINT_BACKEND=software`;
headless Weston crashed in `libpixman` before the window opened.
All starts ran in one private `dbus-run-session`.
No sound server was present,
so the player logged `sound output did not open` throughout.
The session bus showed one `dev.monochromatic.musicplayer` owner in every case.

## What worked

- **Start.**
  `this start holds the name and serves later opens app_id="dev.monochromatic.musicplayer"object_path=/dev/monochromatic/musicplayer` after 77 to 196 ms;
  `now playing emitted name=track-01.flac` after 243 to 570 ms.
  One `music-player` process.
- **Second start without a song.**
  `flatpak run dev.monochromatic.musicplayer` exited 0 in 54 to 105 ms.
  The holder logged `the running player was asked to come forward has_activation_token=false`.
  Players stayed one,
  bus owner `:1.6` unchanged.
- **One song through the file manager path (`gio open`).**
  18 ms;
  holder logged `the running player took songs from a later start has_activation_token=false files=1`,
  `queue applied; the library rows are projected next names=1`,
  `now playing emitted name=outside-one.flac`,
  and a `ui_state` with `"folder":"Opened songs"` after 41 to 58 ms.
  The bus call was `org.freedesktop.Application.Open` with
  `file:/run/user/1000/doc/10530ca3/outside-one.flac` (a document portal path).
  Players stayed one,
  owner unchanged.
- **Two starts at the same moment.**
  Both wrappers started 3 ms apart.
  One holder appeared after 67 ms (`:1.73`);
  the handover line appeared after 122 ms.
  Logs had one holder and zero in the other start;
  players stayed one.
- **Start while the first is still starting.**
  Second wrapper started 226 ms after the first,
  when the firstalready held the name.
  Handover line appeared after 300 ms;
  players stayed one,
  owner `:1.97` unchanged.
- **Start right after SIGKILL.**
  First killed 22 ms before the second wrapper started.
  The new start held the name after 75 ms from the kill,
  emitted `track-02.flac` after 129 ms and`"playing":true` after 135 ms.
  New owner `:1.146`,
  one player,
  old wrapper exit 127.
- **MPRIS inside the sandbox.**
  The player owned
  `org.mpris.MediaPlayer2.dev.monochromatic.musicplayer.instance2_1798253508919069515` (the sandbox pid appears as 2).
  `Identity` was `Music Player`,
  `DesktopEntry` `dev.monochromatic.musicplayer`,
  `PlaybackStatus` `Playing`,
  metadata `xesam:title='01'`,
  `xesam:artist=['In']`,
  `mpris:length=300000`.
  `Pause`,
  `PlayPause`,
  `Pause`,
  `Play` and `Next` each reached the app
  (`a media control was pressed event=...`),
  toggled `"playing":false/true` on the right presses,
  and `Next` emitted `now playing emitted name=track-02.flac`.

## What failed or stayed unfinished

- **Twenty files in one `Open` through the exported desktop entry's Exec line**
  (`flatpak run --file-forwarding dev.monochromatic.musicplayer @@ ... @@`) sent one call with twenty
  `file:///run/user/1000/doc/<id>/song-NN.flac` URIs.
  The holder logged `took songs from a later start ... files=20` 85 ms after the wrapper started,
  but **never logged `queue applied ... names=20`**,
  a now-playing change or `"folder":"Opened songs"` in the 28s before the player was stopped.
  One-file opens applied in 40 to 60 ms,
  so a twenty-file single Open is a clear fault:
  the visit waits in the named-path look and never reaches the queue.
  This needs a unit test around the folder thread (`look_at_named_paths` on twenty paths).
- **Twenty files with `gio open`.**
  GLib sends twenty separate single-URI `Open` calls over 255 ms;
  the player accepted each as `files=1` and replaced the queue with a one-song queue each time,
  logging twenty `queue applied ... names=1` lines.
  Only the last named song is left in the queue.
  Whether rapid successive one-file opens should merge is a design question;
  no test covers it yet.
- **`Gio.DesktopAppInfo.launch_uris` from a short Python process** returned `True` but sent no D-Bus call.
  The script had no GLib main loop for the async D-Bus activation,
  so this is likely a harness artifact,
  not anapp result.
- **Native player beside the Flatpak one was not run.**
  The two installs use different single-instance names (`monochromatic.music-player` for the native build,
  `dev.monochromatic.musicplayer` for the Flatpak app) and therefore different MPRIS names too.
  Which one receives a song from a file manager depends on which desktop entry is default
  (`audio/flac` pointed at the Flatpak entry here),
  not on the hand-over code.
  This case is unmeasured.

## Where

- Machine `mp-second-flatpak-1` (Google Cloud,
  spot) was rented for the morning and destroyed after the run.
- Scripts and logs:
  `/home/user/temp/agent/music-player-desktop-a-second-start-inside-the-flatpak-scratch/keep/`
  (`results.log`,
  `player-second-none.log`,
  `mpris-player.log`,
  `open-calls.log`,
  `cases-inner.sh`).
- The Flatpak build,
  native build dependencies and probes are in the same scratch folder.
