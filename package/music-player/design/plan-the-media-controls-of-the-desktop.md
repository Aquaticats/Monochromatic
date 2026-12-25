# Plan: media keys and media controls on the desktop

This page is what to build for D160 in [decisions.md](decisions.md):
the desktop player answers media keys and the system's media controls on Linux,
macOS and Windows.
**Written by Claude.**
It is unapproved and non-final,
and the owner has said nothing about it.
Steps 1 to 3 are built and tested on Linux,
and step 5 on a Windows 11 laptop;
step 6 (macOS) is done as far as it goes without a person,
see "What the Mac showed";
step 4 is open,
and so is what a person sees on Windows.

## Recommendation

Use the crate [`playwire`](https://github.com/SFG5453/playwire) 2.2.0,
behind a package of our own,
`package/media-controls/core-rust`.
**Written by Claude.**

The facts under this come from the crates' published source,
from throwaway programs on a private session bus on Linux,
and from `cargo check` for `x86_64-pc-windows-gnu`.
When it was chosen nothing had run on Windows or macOS;
"Name and icon" and "What the Mac showed" say what ran there since.

### Ways considered

#### A: `playwire` on all three

- For:
  one API for the three systems.
  On Linux a paused player did not wake:
  no voluntary context switch in ten seconds.
  It uses `zbus` 6,
  `windows` 0.101 and `objc2` 0.6,
  as the app already does.
  It adds to the app's lock file only itself,
  `objc2-media-player` and five more `objc2-*` framework crates.
  It needs no event loop of its own;
  on macOS it hands its work to the main queue.
  A missing bus is an error value.
  License `MIT OR Apache-2.0`.
- Against:
  first released in August 2026,
  one author,
  few users.
  The defects and limits under "What `playwire` leaves to us".

#### B: `mpris-server` for Linux, `windows` and `objc2-media-player` for the others

- For:
  [`mpris-server`](https://github.com/SeaDve/mpris-server) reads the position when a desktop asks,
  so nothing refreshes it.
  Every advertised button can be set truthfully.
  It uses `zbus` 6,
  and MPL-2.0 is accepted in the app's `about.toml`.
- Against:
  we write and keep the Windows and macOS halves,
  unsafe COM and Objective-C that only real machines prove.
  `playwire`'s two files for them are 385 and 440 lines.

#### C: `zbus` directly, `windows` and `objc2-media-player`

- For:
  as B,
  with no Linux dependency added.
- Against:
  as B,
  and we also write the two MPRIS interfaces.

#### D: `souvlaki` 0.9.3

- For:
  the oldest and most downloaded of these,
  MIT.
- Against:
  its Linux service thread polls,
  paused or not.
  In ten seconds paused,
  its `use_zbus` backend woke 1008 times and its default `dbus` backend 20 times.
  With no bus,
  the `use_zbus` backend panics on its thread;
  the default one needs the C library `libdbus`.
  It brings a second `windows` (0.62) and,
  with `use_zbus`,
  a second `zbus` (5),
  and the old `objc` and `block` crates.
  It publishes no `DesktopEntry`,
  and on Windows it panics without a window handle.
  Open:
  [a wrong position while playing](https://github.com/Sinono3/souvlaki/issues/88),
  [a hang setting metadata on Windows](https://github.com/Sinono3/souvlaki/issues/39).

Also looked at and not fit:
`smtc-tokio` (Windows only),
`mpris` (controls other players),
`nowhear` and `smtc-suite` (read other players),
`mpris-player` (last release 2023).

Ranking:
A > B > C > D.
A before B because B's gains (a position read on demand,
truthful buttons) cost two system backends of our own,
and A's gaps can be met in our package.
B before C because `mpris-server` already is the code C would write.
C before D because D wakes a paused player,
which the job forbids,
and C's cost is only code.
**Written by Claude.**

## What `playwire` leaves to us

- A second copy takes the first one's name.
  `zbus` 6.8.0 by default lets a requested name be replaced and replaces one (`src/fdo/dbus.rs`),
  and after the second copy quit,
  no player was on the bus.
  So each run asks for a name of its own:
  `org.mpris.MediaPlayer2.<app id>.instance<process id>_<start time>`.
  The start time is there because process ids repeat between sandboxes.
  Two such copies were both listed.
- On Linux the position is stored,
  not computed:
  two reads four seconds apart gave the same value.
  We hand it the position once a second while playing.
  Six seconds of that from two copies sent no signal.
- `CanQuit` and `CanRaise` are always true:
  we answer both.
- A panel may offer shuffle,
  repeat and,
  on Linux,
  volume,
  and `playwire` cannot switch these off.
  We ignore them (D43,
  and D160 names only play,
  pause,
  next,
  previous and seek).
- On Windows a state without a track is titled "Orchard".
  We never send one;
  we take the controls down.
- It offers no cover here (D19):
  the artwork address stays empty.

## The package

`package/media-controls/core-rust`,
crate `monochromatic-media-controls`,
laid out as [desktop-notification](../../desktop-notification/core-rust/README.md) is.
Add `playwire` through `rust-catalog.toml`.
**Written by Claude.**

- `MediaControlsThread::spawn(identity, on_request)`,
  `publish(Option<NowPlaying>)`.
  Its own thread holds `playwire`,
  so no caller waits for a bus or a system service.
- `Identity`:
  app name,
  app id,
  desktop entry,
  Windows AppUserModelID,
  Windows window handle.
- `NowPlaying`:
  track number,
  title,
  artist line,
  duration,
  position,
  playing.
- `Request`:
  `Play`,
  `Pause`,
  `PlayPause`,
  `Stop`,
  `Next`,
  `Previous`,
  `SeekTo`,
  `Raise`,
  `Quit`.
  A relative seek becomes `SeekTo` from the last published position;
  past the end it becomes `Next`,
  as [MPRIS asks](https://specifications.freedesktop.org/mpris-spec/latest/Player_Interface.html).
  A `SeekTo` past the duration is dropped.
- `None` drops the controls;
  the next `Some` makes them again.
- A failure to start is logged once and music goes on.
  It is tried again only after a `None`.
- MPRIS track ids lie under `/dev/monochromatic/media_controls/track`,
  one per track number.

When a publication reaches the system:

- at once,
  when the track,
  a text,
  the duration or playing changes;
- at once,
  when the position is two seconds or more from where playing would have brought it;
- otherwise,
  while playing only,
  every second on Linux,
  every five seconds on Windows
  ([Microsoft's advice](https://learn.microsoft.com/en-us/windows/apps/develop/media-playback/system-media-transport-controls)),
  and never on macOS,
  which
  [works the position out itself](https://developer.apple.com/documentation/mediaplayer/mpnowplayinginfopropertyelapsedplaybacktime).

The package has no timer.
The app's own position updates drive it,
and a paused player sends none.

## In the app

A new `src/media_controls_feed.rs`,
called on the window thread at the end of `ui_screen::apply_update`,
where every engine message leaves the deck as it now shows
(no press changes the deck's title,
folder or position by itself),
and which window tests drive without an engine.
It reads what the window now shows and publishes it,
so panel and player never disagree.
**Written by Claude.**

- Title:
  the deck's title (`deck_title`).
- Artist line:
  the deck's folder (`deck_folder`).
  The album stays empty,
  so no panel shows the folder twice.
  Android sends the file's artist tag there;
  D160 asks for the folder.
- Track number:
  raised each time the track name changes.
- Nothing chosen:
  publish `None`,
  so the player is not in the system's controls,
  as Android has no media notification then.
- A restored session:
  published paused,
  so a headset's Play resumes it.
- End of the queue:
  the track stays published,
  paused.
  Next and Previous go to the controller,
  which answers them as for the buttons.
- A changed list:
  the deck changes,
  so the publication does.
- Quit:
  nothing is waited for.
  The bus drops the name when the connection closes;
  that the other systems drop the entry with the process is unseen.

A request arrives on a thread of the system's or of `playwire`'s.
It is moved to the window thread (`slint::invoke_from_event_loop`),
and enters where the buttons do,
so a key does what a click does:

- `PlayPause`:
  `ui_wire::mark_user_acted`,
  then `ui_wire::toggle_play`.
- `Play`,
  `Pause`:
  `mark_user_acted`,
  then `Command::Play` or `Command::Pause`;
  `Play` also calls `keystore_notices::note_track_picked`,
  as `toggle_play` does.
- `Stop`:
  `Command::Pause`.
- `Next`,
  `Previous`:
  `Command::Next`,
  `Command::Prev`.
- `SeekTo`:
  `Command::Seek`,
  in seconds.
- `Raise`:
  what `ui_window_focus.rs` does to ask for the front.
- `Quit`:
  the path of `Ctrl+Q`.

## Name and icon

- Linux:
  the name is `Music Player`,
  and `DesktopEntry` is `identity::app_id_given(FLATPAK_ID)`.
  That is `dev.monochromatic.musicplayer` in the Flatpak,
  and `monochromatic.music-player` outside it,
  which is what the desktop file there is called.
  The bus name uses the same id.
- macOS:
  the player passes neither.
  Now Playing knows it by its code signature's identifier
  (measured,
  see "What the Mac showed").
- Windows:
  the player passes `identity::WINDOWS_APP_USER_MODEL_ID` and the window handle (`window_handle` in `ui_progress.rs`),
  and starts the package at the first publication that has a handle.
  Measured on a Windows 11 laptop:
  the entry's source AppUserModelId is the program's file name,
  not the id passed,
  and Windows has no display name for it
  (`AppInfo` finds none and `shell:AppsFolder` has no such entry),
  so the panel is expected to say "Unknown app";
  the panel itself was not looked at.
  A process that calls `SetCurrentProcessExplicitAppUserModelID` first is listed under that id instead.
  Apps without a Start menu shortcut
  [have shown as "Unknown app"](https://forum.obsidian.md/t/windows-media-controls-show-obsidian-as-unknown-app/119966),
  and [a shortcut with the id named one](https://stackoverflow.com/questions/79081153/how-does-the-windows-action-center-get-the-name-and-icon-of-an-application-playi).

## Flatpak

Flatpak lets an app own `org.mpris.MediaPlayer2.<app id>` and every name under it
([`flatpak-context.c`](https://github.com/flatpak/flatpak/blob/main/common/flatpak-context.c) adds `.*`,
and [`xdg-dbus-proxy`](https://github.com/flatpak/xdg-dbus-proxy) takes `.*` to include the name itself).
The instance name is under it,
so `finish-args` gains nothing.
`playwire` resolves to the app's own `zbus`,
so the Flatpak's patch of `zbus` 6.8.0 covers its connection too,
and builds outside Flatpak use the same code.
`cargo-sources.json` and the license notices are made anew from the lock.

## Tests without a person

A test or tool that starts the real player (`desktop-e2e`,
`readme-gallery`,
a Flatpak trial),
must point `DBUS_SESSION_BUS_ADDRESS` at a private bus,
or the run takes the person's media keys.
Step 3 checked each such starter:
the nested compositor hands its client a private bus whenever it starts one,
and only the `mcp` task let the person's bus through
([how a trial does it](../desktop-app/README.md#a-trial-never-takes-the-persons-media-keys)).

- Every system:
  the publication rules and request mapping,
  against a stand-in for `playwire` and a clock the test sets.
  `publish` returns at once while the stand-in blocks.
- Linux,
  on a private `dbus-daemon`:
  the test starts it and runs the player side in a child process with `DBUS_SESSION_BUS_ADDRESS` pointing there.
  Read the properties;
  call every method and receive every request;
  no signal from plain refreshes;
  two copies give two names and one survives the other;
  no bus gives one warning and no panic;
  a paused thread's voluntary context switches stay at zero.
- App:
  window tests give updates and check what is published.
- Windows:
  build and the shared tests on CI or a guest.
  In a signed-in session,
  the package's ignored tests read and press the controls from a second process through
  [`GlobalSystemMediaTransportControlsSessionManager`](https://learn.microsoft.com/en-us/uwp/api/windows.media.control.globalsystemmediatransportcontrolssessionmanager)
  ([how to run them](../../media-controls/core-rust/README.md#checks)).
- macOS:
  build and shared tests on CI.
  The position command has a test of its own that publishes nothing.
  A test program loaded into the player calls the registered commands and reads its entry
  ([how](../desktop-app/README.md#call-the-macs-commands-without-pressing-a-key));
  it takes Now Playing while it runs,
  so it is started by hand.
  The panel itself a person looks at.

## Steps

Each is one run of under an hour.

1. The package with its publication rules and a stand-in.
   Check:
   its `test` target.
2. The `playwire` backend.
   Check:
   the private-bus test.
3. The feed and requests in the app,
   with its README line.
   Check:
   the app's `test` target.
4. Flatpak sources and notices.
   Check:
   the Flatpak runs on a private bus in a guest and shows its name there.
5. Windows:
   window handle and AppUserModelID.
   Check:
   the Windows build and tests in a guest.
6. macOS.
   Check:
   the macOS build and tests on CI.

## Only the real machines show

Linux desktop:
headphone buttons.
Panel name and icon,
the lock screen and the seek bar were seen in guests on 2026-12-25
([the trial](../../../doc/audit/music-player-desktop-as-a-flatpak-in-gnome-and-plasma-on-wayland-2026-12-24.md#media-keys-and-drives-tried-on-2026-12-25)).

Windows laptop:

- name and icon,
  or "Unknown app";
- keyboard keys and headset,
  with the window minimized;
- the timeline,
  and dragging it;
- the entry goes at quit;
  what two copies show.

Mac,
with a signed release on a real screen,
for the owner:

1. Play a song and open Control Center's Now Playing tile:
   it reads `Music Player` with the player's icon,
   the title and the folder,
   and its bar moves and can be dragged.
2. Press the keyboard's play/pause,
   next and previous keys,
   also with the window minimized:
   the player answers each,
   and Music does not open.
3. Press a headset's button:
   the same.
4. Quit,
   start again,
   and before pressing anything in the window press play on the keyboard or headset.
   The restored track should start.
   The system held no Now Playing entry for a restored track it had never heard playing,
   so Music may open instead.
5. Start the player with a restored track while another app plays:
   the keys stay with that app.
6. Pause for some minutes,
   then play:
   the position is right.
   Quit:
   the tile loses the entry.

## What the Mac showed

Measured on 2026-12-24 on macOS 27.2.1 (Apple Silicon),
debug builds,
from inside the player's process and with `MediaRemote` from outside.
No key was pressed and no panel looked at.
**Written by Claude.**

- The player and the package build;
  the window's event loop runs the main queue,
  where `playwire` puts its work.
- Play,
  pause,
  toggle,
  next,
  previous,
  stop (pauses) and a move to a position each reached the app and changed the entry as its button would.
  A position past the end is dropped.
- A position that is negative,
  not a number or too large ended the player;
  the crate now answers that command itself
  ([record](../../../doc/troubleshooting/playwire-2-2-0-a-position-that-is-none-ends-the-program-on-the-mac.md)).
- The entry held the title,
  the folder,
  the length,
  the position,
  and rate 1 while playing,
  0 while paused.
  A restored session was published paused.
  With nothing chosen nothing is published.
- While playing for 8 seconds and while paused for 8 seconds the player wrote the position not once;
  a move to a position in the same watch was counted once.
  Paused,
  the `media-controls` thread used no processor time;
  playing,
  it is woken by each position the app publishes and tells the system nothing.
- After a song had played,
  the paused entry stayed the system's Now Playing.
- At a quit the take-down is queued on the main queue while the window goes;
  in one of several quits it had not run when the process ended.
  The end of a process takes its entry away,
  also a killed one's.
- Name and icon:
  a bundle signed ad hoc,
  with the identifier of `Info.plist`,
  was `Music Player`,
  `dev.monochromatic.musicplayer`.
  A plain binary,
  and the bundle as `bundle:macos` leaves it (only the linker's signature),
  had no name there and the identifier `music_player-<hash>`,
  so the unsigned bundle does not tell the system its name or icon that way.

Not seen:
the release as `sign:macos` and Apple's notarization leave it
(with the hardened runtime,
which keeps the test program out).

## Open for the owner

Windows has no name for the player's entry (see "Name and icon").
The known way to name it has two parts:

- the player calls `SetCurrentProcessExplicitAppUserModelID("Monochromatic.MusicPlayer")` at start,
  which stores nothing;
- a shortcut `Music Player.lnk` under `%APPDATA%\Microsoft\Windows\Start Menu\Programs`,
  pointing at `music-player.exe`,
  with its `System.AppUserModel.ID` property set to the same id.

D160 says nothing is stored,
so the shortcut needs the owner's yes.
Untried and cheaper:
the player's notifications already write a registry key,
`HKCU\Software\Classes\AppUserModelId\Monochromatic.MusicPlayer`,
with a display name and icon,
and the first part alone may be enough for the panel to read it.
