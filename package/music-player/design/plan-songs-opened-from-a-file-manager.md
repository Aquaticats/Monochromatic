# Plan: songs opened from a file manager

How D171 in [`decisions.md`](decisions.md) is built.
Not approved and not final.
**Written by Claude** wherever it chooses;
the owner answered the question about the next start (2026-12-24T22:43:01-05:00,
D171) and has seen nothing else of it.
Steps 1,
2 and 3 are built (see "What happens today"),
and Android's steps 8,
9 and 10
(**Written by Claude**,
not approved);
step 4's Linux hand-over is built with `DBusActivatable`,
the service files and install lines,
and every start goes to the running player (D175,
Written by Claude,
not approved);
step 5's Flatpak service file is in the manifest,
its cold activation was not tried in a guest;
step 6's macOS document types and delegate method are built
(**Written by Claude**,
not approved),
and a trial on a GitHub `macos-15` runner on 2026-12-25 showed the added method receiving
songs and folders from `open -a` and from the default handler;
a signed and notarized bundle in Finder,
a Dock drop and the privacy question were not tried,
and the rest is not built.

## What it rests on

- Linux and the Flatpak were tried on 2026-12-24 (local time) on a rented Ubuntu 26.04 guest without a desktop session:
  Flatpak 1.16.6,
  GLib 2.88.0,
  `xdg-desktop-portal` 1.21.1,
  runtime 26.08,
  a private session bus from `dbus-run-session`,
  small stand-in programs and `gio launch`.
  Nautilus,
  Dolphin and a KDE launcher were not run.
- macOS and Windows rest on their documents and on the sources of `winit` 0.30.13 and Slint 1.19.1.
  On macOS the system's CoreTypes and `UniformTypeIdentifiers` were read from small command-line
  programs (macOS 27.2.1),
  Clippy and the tests of `opened-files` and the touched desktop files passed on a GitHub `macos-15`
  runner,
  and a branch-only trial workflow there opened tones and folders with `open -a` and with the player
  as default handler for WAV (2026-12-25);
  Finder itself,
  a signed and notarized bundle,
  a Dock drop and the privacy question were not tried.
  What was run on Windows is under "Ways for Windows to know the player".
- Android rests on its documents,
  on the source of Android's own Files app and on the emulator trial under "Android".
  No phone was run.
- What the desktop player does today is covered by its tests.

## What happens today

### Desktop

Steps 1 and 2 of this plan are built,
for every desktop system alike.

- [`cli.rs`](../desktop-app/src/cli.rs) takes any number of paths.
- [`named_paths.rs`](../desktop-app/src/named_paths.rs) asks about them on a thread for each drive
  and gives one folder and one song,
  by the rule of [`common-folder`](../../common-folder/core-rust/README.md).
- [`controller_visit.rs`](../desktop-app/src/controller_visit.rs) opens that folder as a visit,
  or selects the song where the folder is open already.
  The named song is loaded before the walk starts and sounds at once,
  and the list keeps it current without loading it again when it arrives
  (**Written by Claude**,
  open to a veto).
- Songs on different drives open as one list named "Opened songs",
  by [`controller_opened_songs.rs`](../desktop-app/src/controller_opened_songs.rs),
  on one page with the file names as shown paths,
  and its first named song is selected and sounds at once
  (**Written by Claude**).
- Once one named path has answered,
  the other drives are waited for until a second and a half have passed since the start of the look.
  When the answered paths make a list,
  an unanswered path whose name is a song's stays in the list at its named place,
  and the first song that answered is selected;
  the late song is also asked when working out the common folder
  (**Written by Claude**).
- On the list of opened songs,
  a rescan and a change told by the drive ask each remembered song once whether it is there,
  on one asking thread for each drive,
  grouped by the shared drive rule of `named_paths.rs`,
  which lets a silent drive hold up no other;
  a drive still answering one asking is not asked again until its thread ends,
  and a refresh wanted meanwhile runs once when that drive ends;
  a song is gone only when the folder it lay in still answers as a folder,
  so a pulled-out drive keeps its songs and the playing song goes on,
  while a folder deleted with its songs keeps its rows until they are played (the lesser wrong);
  one without an answer stays,
  and a song that comes back returns at its place in the list
  (**Written by Claude**).
- Trash with Undo is offered for a song of the list only where its folder may be written;
  the drive's own thread asks each folder once when the list arrives and at each refresh,
  the menu reads that answer without touching the disk,
  offers the entry until an answer says no,
  and a move that fails still says why;
  in an ordinary folder nothing changes;
  a move or its Undo asks the list to refresh
  (**Written by Claude**).
- Two songs shown under one name are told apart by their folder in the supporting line,
  only for those names,
  counted once when the list arrives rather than when the screen is drawn,
  and none is invented where the folder has no name
  (**Written by Claude**).
- The header,
  the deck's folder line and the media controls name the list "Opened songs"
  (**Written by Claude**).
- While the list of the open folder is still on its way,
  a second opening of that folder takes over its song.
  A song that the walk has not found yet,
  named while another song is current,
  is loaded at once like a visit's song;
  Next,
  Previous and the end of the song wait for the walk's list
  (**Written by Claude**,
  open to a veto).
- On Linux the first start that finds `identity::app_id()` free on the session bus takes the name,
  and a later start with songs hands them to the running player over
  `org.freedesktop.Application.Open`
  ([`package/opened-files/core-rust`](../../opened-files/core-rust/README.md)).
  The later start ends with success before it builds the backend,
  the window,
  the peak cache or the sound output.
  Every later start goes to the running player (D175):
  without songs it sends `Activate` and ends,
  and the running player brings its window forward with the token or asks for attention.
  The running player releases the name as the first step of its quit
  (`EngineQuit`,
  so a window-asked quit and an outside-asked quit both do),
  takes each handed-over open as `Command::OpenNamedWithSavedSettings` with its own saved playback mode
  and Auto-play on select setting,
  and uses the activation token it was given.
  On Windows the first start serves a local named pipe per application,
  session and person;
  a later start gives the foreground right,
  sends its paths and `--start-playing` or an empty request and ends,
  and a hung owner leaves it alone.
  The owner gathers one burst (its own paths and later starts) into one sorted `Opened`,
  so twenty Explorer processes arrive as one list (Written by Claude).
  The Windows crate tests passed on a GitHub `windows-2025` runner (9 of 9,
  2026-12-25);
  the built-player trial on that runner was still building at the run's wall-clock end and is not shown.
  On macOS the player declares the audio document types and folders in
  [`Info.plist`](../desktop-app/macos/Info.plist)
  and receives open URLs through an added method on winit's delegate class
  (**Written by Claude**,
  see "macOS" below).
  A trial on a GitHub `macos-15` runner (2026-12-25) showed `open -a` while closed and while running,
  three songs at once,
  a folder,
  one song from each of two folders,
  a name with spaces,
  an umlaut and CJK letters,
  and `open <song>` without `-a` after the runner set the player as default WAV handler,
  each reaching the player through `application:openURLs:`.
- The desktop entries
  ([native](../desktop-app/share/applications/monochromatic.music-player.desktop),
  [Flatpak](../desktop-app/flatpak/dev.monochromatic.musicplayer.desktop)) say `Exec=music-player %F`.
  Both entries set `DBusActivatable=true` and ship a D-Bus service file;
  the Flatpak build installs its entry and service file;
  the native desktop entry and service file are installed by the person.
  [`Info.plist`](../desktop-app/macos/Info.plist) declares the audio document types and folders
  with `LSHandlerRank` `Alternate`,
  and nothing registers the player on Windows as an opener.

How a visit is kept (**Written by Claude**,
open to a veto):

- The session takes no folder,
  track or position from a visit,
  whether it is saved by the player,
  by a change of track,
  or by a quit that the engine does not answer.
- The drive remembered for the chosen folder stays the one remembered.
- The chosen folder itself,
  or a song whose folder it is,
  is no visit:
  nothing tells the two apart for the person,
  and the folder's own record would bring back the newer place anyway.
- A visit to a folder below the chosen one,
  or above it,
  can write its newer place into the record that the chosen folder reads.
  The session notes such a visit,
  and the next opening of the chosen folder takes the session's place over that record.
  A newer place that another computer wrote into the record meanwhile is passed over that one time.

### Android

- [`AndroidManifest.xml`](../android-app/app/src/main/AndroidManifest.xml) has only the launcher filter
  on `MainActivity`,
  with no launch mode.
- A folder becomes the opened one through the folder picker:
  `onFolderChosen` keeps the persistable grant,
  `LibraryRoot.save` stores the tree address,
  `PlaybackService.reloadFromRoot` lists it.
- A list without a folder needs little of its own:
  a track is `Track(uri, displayPath)`,
  and the engine opens any content address with `openFileDescriptor`.
  What is new is a third source beside the chosen folder and the media library in
  [`LibrarySource.kt`](../android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LibrarySource.kt),
  and a session that is not overwritten while it shows.

## How songs arrive on each system

### Linux without a sandbox

Tried:

- With `%F` all songs come in one process;
  with `%U` too;
  with `%f` GLib starts one process for each.
  Spaces,
  quotes and `ü` arrive whole.
- The command line ends between 14,000 and 20,000 songs with paths of 116 bytes
  (`ARG_MAX` 2,097,152).
  GLib then starts nothing and answers "Argument list too long".
- With [`DBusActivatable=true`](https://specifications.freedesktop.org/desktop-entry/latest/dbus.html)
  GLib ignores `Exec` and sends one `org.freedesktop.Application.Open`.
  100,000 addresses arrived in one call,
  at a program that already ran.
- A second process started by hand found the name taken,
  sent `Open` to the first and left.
- A launcher that exits at once can lose the call:
  five cold starts by `gio launch` started the program five times and delivered nothing;
  five by a launcher that lived five seconds more delivered all five.
  A file manager stays alive.
  Trials of the player use such a launcher,
  never `gio launch`.
- The native entry's `MimeType` catches what this guest called FLAC,
  MP3,
  Ogg Vorbis,
  Opus,
  WAV,
  M4A and AAC files.
  The list needs no change.

Built as (**Written by Claude**):

- The player takes any number of paths.
- Before it opens a window it asks for its application id on the session bus.
  Taken:
  it sends `Open` to the holder and ends;
  without songs it sends `Activate` or starts,
  as the owner answers.
  Free:
  it serves `org.freedesktop.Application` and goes on.
  No session bus:
  it goes on as today.
- Both entries get `DBusActivatable=true` and a service file,
  which lifts the length limit for file managers.
  The native entry is named `monochromatic.music-player`,
  so its object path is `/monochromatic/music_player`,
  as the specification says for a hyphen.
  For a native install the person copies two files instead of one,
  and the service file names the program by its full path,
  so the release's install lines change.
- The name can be set for a test,
  so no test takes it on a person's bus.
- A player that is ending still holds the name until it has gone,
  and a quit can take a while on a slow drive (D158).
  It gives the name up as the first thing of the quit,
  so a new start does not hand its songs to a player that will not play them.
  `a_second_start_while_the_first_still_ends_works_and_undoes_nothing` stays true and gets a companion for this.
- Removing the two files takes a native registration away;
  uninstalling the Flatpak removes its export.
- A start **without** songs also goes to the running player (D175):
  it sends `Activate` and ends,
  and the running player brings its window forward with the token or asks for attention.
  Two players no longer run side by side.
- The window coming to the front is not promised.
  Wayland wants the caller's activation token,
  and `winit` 0.30 offers a token when a window is made,
  not for one that stands.

#### Whether the running player comes to the front (**Written by Claude**, 2026-12-25, not approved)

Seen on the rented VM `mpfront-1` (Ubuntu 26.04.1,
4 vCPU,
16 GiB,
no GPU),
with a standalone prototype window (winit 0.30.13 + softbuffer,
not the player).
The prototype owns `org.example.ProtoPlayer`,
implements `org.freedesktop.Application.Open/Activate`,
logs every call,
and calls `xdg_activation_v1.activate(token, surface)` on its standing window
through a second `wayland-client` connection on winit's `wl_display`.
GNOME 50.1 ran headless with `--headless --virtual-monitor 1280x800 --wayland`
(its log says `Created surfaceless renderer without GPU`).
Input and pictures went through Mutter RemoteDesktop and ScreenCast.
Plasma 6.6.7 ran headless with `kwin_wayland --virtual --width 1280 --height 800 --no-lockscreen`
and `plasmashell`;
KWin's active window and stacking order were read through its scripting engine.
No physical seat was used,
and the RemoteDesktop test harness drops focus when its session ends.

GNOME,
what was seen:

- A song opened in Nautilus (Ctrl+L,
  full path,
  Return,
  Return) while the player ran under Files sent `org.freedesktop.Application.Open` with
  `uris=['file:///home/ubuntu/songs/song%20one.flac']` and
  `platform_data={'activation-token':s='<uuid>_TIME0', 'desktop-startup-id':s='<uuid>_TIME0'}`.
  Both entries carried the same 42-character token.
  `xdg_activation_v1.activate(token, surface)` brought the player window to the front
  and focused it.
  Picture:
  [front-gnome.png](front-gnome.png);
  before the open:
  `test-gnome-matrix3-m0-nautilus-covers-player.png` in the trial's `keep` folder.
- A once-used token sent again from the socket,
  a token left from an earlier run,
  and an empty or missing token all left the window where it was:
  nothing was raised,
  nothing was focused,
  and no notification appeared.
  Pictures in the trial's `keep` folder:
  `test-gnome-matrix3-m3-after-old-token-T1.png`,
  `test-gnome-matrix3-m4-after-stale-token.png`,
  `test-gnome-matrix3-m5-after-empty-token.png`.
- A fresh token on a minimized window (`set_minimized(true)`;
  winit reports `is_minimized()` as `None` on Wayland):
  the player was restored and raised to the front.
  Pictures:
  `test-gnome-matrix3-m9-player-minimized.png`,
  `test-gnome-matrix3-m10-after-open-while-minimized.png` in the trial's `keep` folder.
- `request_user_attention(Informational)` (what `desktop-app/src/ui_window_focus.rs` calls for attention)
  did not raise the window;
  GNOME showed the banner `ProtoPlayer`,
  `Just now`,
  body `ProtoPlayer` and the quoted words `“ProtoPLAYER [player]” is ready`.
  Picture:
  [attention-gnome.png](attention-gnome.png).
  `focus_window()` (also called in `ui_window_focus.rs`) is a no-op on Wayland:
  no raise,
  no focus,
  and the banner stayed.
- A second start that does not use D-Bus activation (`DBusActivatable=false`,
  `StartupNotify=true`,
  `Exec=proto --role handoff ... %F`,
  MIME default set to it) received `XDG_ACTIVATION_TOKEN` and `DESKTOP_STARTUP_ID` in its environment,
  both the same 42-character token.
  It sent the token to the standing player,
  which called `xdg_activation_v1.activate`;
  the player came to the front and focused.
  Picture:
  [handoff-gnome.png](handoff-gnome.png);
  before:
  `test-gnome-handoff-before.png` in the trial's `keep` folder.
- The GNOME Shell launcher/overview could not be driven to the app entry on this headless seat:
  Enter closed the overview without calling D-Bus `Activate`,
  and an injected click activated the app's window directly
  (with two windows of the same app it raised the cover,
  the last-focused one).
  A `gio launch` of the desktop entry sent `Activate uris=[] platform_data={}`,
  so a launcher without a launch context gives no token.
  Whether GNOME Shell's menu click passes a token was not measured.
- Another workspace was not tried.

Plasma,
what was seen:

- Starting the prototype on the Plasma session gave `ProtoPLAYER [player]` active,
  then `ProtoCOVER [cover]` active over it
  (`stack=ProtoPLAYER [player] | ProtoCOVER [cover]`),
  then Dolphin's `songs — Dolphin` active in front
  (`stack=ProtoPLAYER [player] | ProtoCOVER [cover] | songs — Dolphin`).
- Launching the `DBusActivatable=true` desktop entry from KIO
  (`kioclient exec org.example.ProtoPlayer.desktop`,
  the same desktop-entry launch path as a menu entry) sent `org.freedesktop.Application.Activate` with `uris=[]` and
  `platform_data={'activation-token':s=''}`:
  the key is present but empty.
  A hand `Activate` with `{}` sent `platform_data={}`.
  Both produced a call to `xdg_activation_v1.activate` with an empty token;
  neither raised or focused the player:
  KWin's active window stayed Dolphin and the stacking order did not change.
  No notification banner was seen.
- Opening a song file itself on Plasma could not be completed:
  `kioclient exec file:///…/song%20one.flac` (with no portal backend)
  failed with `org.freedesktop.impl.portal.desktop.kde was not provided`;
  after installing `xdg-desktop-portal-kde`,
  it waited on `org.freedesktop.impl.portal.AppChooser.ChooseApplicationPrivate` with `ask=true`
  for a person,
  which the headless seat cannot answer.
  So the `Open` token Plasma's Dolphin path would supply is not measured here.
  Plasma screenshots were unavailable:
  `org.kde.KWin.ScreenShot2` answered `NoAuthorized`
  and KWin does not implement `wlr-screencopy`;
  the evidence is the KWin scripting state and the prototype event log.

What the player needs,
read from the pinned sources and confirmed by the prototype:

- `winit` 0.30.13 accepts an activation token only when a window is created
  (`wayland/window/mod.rs`),
  and `Window::focus_window()` is a no-op on Wayland;
  `request_user_attention` mints an `Attention` token,
  which GNOME turns into the `is ready` banner,
  not a raise.
  `i-slint-backend-winit` 1.19.1 reads the token from the environment for window creation
  and calls the same no-op `focus_window()`.
  So the current Slint/winit stack cannot raise its standing window alone.
- The working prototype adds about 70 lines in `src/wayland_activation.rs`:
  `Backend::from_foreign_display`,
  `Connection::from_backend`,
  `registry_queue_init`,
  bind `xdg_activation_v1`,
  `ObjectId::from_ptr` for winit's `wl_surface`,
  send `xdg_activation_v1.activate(token, surface)`,
  and `conn.flush()`.
  It needs `wayland-backend/client_system` and `wayland-client/system`;
  no winit patch was needed for this existing-window path,
  because it opens a second connection on winit's display.
  The player needs a public hook for that call on its existing window
  (or a patch to the Slint winit backend to expose it);
  a token passed only at window creation does not help a window that already stands.
- Where activation cannot raise the window,
  GNOME shows the `“<window title>” is ready` banner only when attention is requested
  (`request_user_attention`);
  with an empty,
  old or missing token and no attention call a person sees nothing move.
  On Plasma the tested menu-entry Activate arrives with an empty `activation-token`,
  so the player cannot raise itself there either.

What the player does now (**Written by Claude**,
2026-12-25,
not approved):

- `src/wayland_activation.rs` opens a second `wayland-client` connection on winit's own display,
  names winit's `wl_surface` by its raw handle,
  binds `xdg_activation_v1` and sends `activate(token, surface)` and a flush.
  It stays in `desktop-app/src` beside `src/ui_window_focus.rs`:
  it takes winit's window and serves one standing-window request in this one program,
  while a package of its own would need its own crate,
  lock,
  README and tests and no other caller exists.
- `ui_window_focus::way_for_token` sends a non-empty token after trimming to that path;
  an absent,
  empty or whitespace-only token chooses attention instead.
  On X11 the window is unminimized and `focus_window()` is called with no startup id,
  because winit 0.30 accepts a startup id only in `WindowAttributes` at window creation.
- After either raise attempt the window waits one second (`FRONT_WAIT`) for a `Focused(true)` event
  (`front_came` stops the timer);
  if none comes it calls `request_user_attention(Informational)`.
  An already focused window skips both and shows no attention notice.
- A window closed while music plays is not a separate state in the player:
  closing ends `app.run()`,
  the window is hidden and destroyed through `main_window_leaving::let_the_window_go`,
  then `engine.quit()` stops the sound and saves the session as the first step of quitting (see the quit paragraph under "Songs and folders opened from outside").
  There is no hidden-window state while music keeps playing.
- Trial with the real player on a rented Beam VM (Ubuntu 24.04.5,
  GNOME Shell 46.0 headless,
  PipeWire,
  Nautilus,
  branch built in release,
  its own desktop entry with Exec and no D-Bus activation,
  invented songs from `fixture/`),
  **Written by Claude**,
  2026-12-25,
  not approved:
  - (a) player runs under Files,
    `song one.flac` opened in Files:
    the player window came to front and selected `one`,
    playing (pause control shown);
    no notice appeared after two seconds.
    Picture after:
    `trial-gnome-a.png`.
  - Corrected after a second trial on a rented Google Cloud VM (same Ubuntu 24.04.5 and GNOME Shell 46.0 headless) that read the focused window and its minimized state from a GNOME Shell extension each step (the first trial's Files automation had failed for b and c:
    in the first trial's log b received `has_activation_token=true files=1` and c produced no `took songs` line at all):
  - (a) as above:
    state before `focus=songs`;
    after `focus=one` with Nautilus not focused;
    no empty banner field after two seconds;
    notification monitor count unchanged (2 before and after,
    the window's own analysing and no-sound notices).
  - (b) minimized through the shell (`minimized one`,
    state `minimized=true hidden=true focus=false`,
    Files focused),
    then `song two.mp3` opened in Files:
    state after `focus=two`,
    player `minimized=false hidden=false focus=true`,
    Nautilus focused false;
    log `has_activation_token=true files=1`.
    Picture:
    `trial-gnome-b.png`.
  - (c) three songs selected in Files (status `3 items selected`) and Return:
    state after `focus=one`,
    player focused true,
    Nautilus false;
    log `has_activation_token=true files=3`.
    Picture:
    `trial-gnome-c.png`.
  - (d) with Files focused,
    second start from a shell without `XDG_ACTIVATION_TOKEN`/`DESKTOP_STARTUP_ID`:
    state after keeps `focus=songs`,
    player not focused and the shell's banner field reads `Music Player / “one” is ready`;
    the shell extension then called the notification's own `activate()` (`clicked-notice Music Player / “one” is ready`),
    and state after `focus=one`,
    player focused true,
    banner null.
    Picture of the notice:
    `trial-gnome-d.png`.
  - (e) player in front,
    second start without a token:
    state before and after `focus=one` (title same,
    player focused true);
    the shell's banner field stayed null and the notification monitor count stayed 2.
  - X11 was not tried in the second round (out of scope of that brief) and the first round's plain Xvfb with openbox did not focus Files,
    so X11 a and b are still not shown.
  - Not shown in this run:
    a nested-compositor test (Smithay has `wayland::xdg_activation` with `XdgActivationState` and `XdgActivationHandler`,
  but the nested compositor does not wire it yet).

### Flatpak

Tried,
with the finish arguments that matter here (`xdg-music` and `~/Music`):

- The exported entry runs `flatpak run --file-forwarding … @@ %F @@`.
- A song under `~/Music` arrives as its own path,
  and the program sees the whole folder.
- A song outside arrives as `/run/user/<uid>/doc/<id>/<name>`,
  a folder that holds that one file.
  Each song gets its own `<id>`,
  also songs of one folder.
  The program **has only the songs,
  not their folder**.
- Size and modification time are those of the file,
  so the private cache knows it again.
  The attribute `user.document-portal.host-path` names the real path.
- These lent paths **do not survive a restart of the document portal**:
  after it,
  a forwarded song was gone and one exported by hand (the control) was still there.
  So a virtual folder of lent songs ends at logout at the latest.
- A lent song could be appended to,
  renamed and moved away,
  which removed the original.
  A file made beside it stays on the host as a hidden `.xdp-…` file in the song's folder:
  nothing may be written beside a lent song.
  Plain deletion was not tried.
- A symlink in `~/Music` to a song outside arrived as a lent path that could not be read.
- A plain path outside,
  given to `flatpak run` without forwarding,
  is not there.
- With `DBusActivatable=true` GLib lends an outside song itself before `Open`.
  It sent `file:/run/user/1000/doc/<id>/it's ü.flac`,
  with one slash and nothing escaped,
  beside a proper `file:///` address for the song under `~/Music`.
  The reader of `Open` must take both,
  and a test keeps these two strings.
- That guest's bus did not look for services among Flatpak's exports,
  so a cold activation of a Flatpak was not seen.
  GNOME and Plasma must show it.

Built as (**Written by Claude**):

- The same code as Linux without a sandbox,
  so no more permissions.
  Flatpak lets an app own its own id.
- A path under `$XDG_RUNTIME_DIR/doc/` is a lent song.
  Any lent song makes the whole opening a virtual folder:
  the deepest common folder of lent paths would be the portal's own mount.
- A song the sandbox cannot read is left out and told as unplayable,
  as today.

Tried on 2026-12-25 (UTC) on a rented Ubuntu 24.04 guest
(Flatpak 1.14.6,
`xdg-desktop-portal` 1.18.4,
private `dbus-run-session`,
Xvfb with `SLINT_BACKEND=software`),
with the Flatpak built at commit `9e4152410fc`
(**Written by Claude**,
unapproved):

- One lent song opened as "Opened songs" with `names=1` and played `outside-one.flac`.
  Two lent songs of different folders opened as one "Opened songs" list with `names=2`.
- A folder below `~/Music` beside a lent song opened as "Opened songs" with `names=1`,
  and only the lent song was in the list.
- A second start with a lent song handed it to the running player:
  the first player's log said `the running player took songs from a later start has_activation_token=false files=1`,
  then `now playing emitted name=outside-three.flac`,
  and it read and played that lent path.
- The first player held `dev.monochromatic.musicplayer` on the private session bus
  (`this start holds the name and serves later opens` from inside the sandbox,
  and `GetNameOwner` returned a unique name),
  with no bus permission in the manifest.
- The document portal ended and came back while a lent song was open,
  once playing a ten-second lent WAV and once paused:
  after the portal was killed and the mount remounted,
  the player wrote no line about the song,
  and its last `ui_state` stayed at the same row (folder "Opened songs",
  current index 0).
- **Show in file manager stays out for a lent song.**
  Today `src/ui_files.rs:144-148` runs `xdg-open` on the song's parent folder;
  inside the Flatpak that `xdg-open` called `org.freedesktop.portal.OpenURI.OpenFile`
  with an fd to the lent folder (seen on the private bus),
  not `OpenDirectory`.
  Calling `OpenURI.OpenDirectory` directly from inside the sandbox with an fd to
  `/run/user/1000/doc/<id>` reached the stand-in `org.freedesktop.FileManager1`
  with `ShowItems(['file:///run/user/1000/doc/<id>'], '')`,
  the portal path,
  not the host folder;
  that path is gone at logout.
  The 1.21 source describes the host path returned by `OpenDirectory`
  (`desktop-portal/open-uri.c:673-675` and `:714-738`,
  `desktop-portal/xdp-documents.c:476-508`),
  but 1.18.4 did not return it here;
  the entry stays out until a portal returns the host folder.

### macOS

From the documents and the sources:

- The bundle declares what it opens with
  [`CFBundleDocumentTypes`](https://developer.apple.com/documentation/bundleresources/information-property-list/cfbundledocumenttypes)
  in `Info.plist`.
  Launch Services reads it from the bundle,
  so the player writes nothing and removing the app removes it (to be confirmed on the Mac).
  [`LSHandlerRank`](https://developer.apple.com/documentation/bundleresources/information-property-list/cfbundledocumenttypes/lshandlerrank)
  `Alternate` offers the player under "Open With" without taking songs from another app.
- Songs do not come as arguments.
  AppKit calls
  [`application(_:open:)`](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/application(_:open:))
  on the app's delegate,
  one call with the selected files,
  and a running app gets the same call.
- The delegate is `winit`'s own,
  set in `platform_impl/macos/event_loop.rs`,
  and 0.30.13 has no such method.
  Its documentation says `winit` sets no delegate;
  the code does,
  and panics when another delegate is put there
  (`app_state.rs`,
  `ApplicationDelegate::get`).
  Slint offers no way in:
  [slint issue 12976](https://github.com/slint-ui/slint/issues/12976) is open.

Built as (**Written by Claude**,
not approved):
add `application:openURLs:` to the class `WinitApplicationDelegate` with `class_addMethod`
after Slint has made its event loop and before it runs,
and set the delegate again.
Another project describes the same way and says it has
[not run it on a Mac](https://github.com/jessolmstead/greycard/blob/main/docs/notes/148-the-finders-open.md).
The method stores the paths in the same `DeliveryState` as on Linux
and hands them on through the same `Holder::deliver_to`,
so it works before the window stands and after.
The method reads each `NSURL`'s path bytes with `fileSystemRepresentation`,
keeping spaces,
letters outside ASCII and non-UTF-8 names
(`package/opened-files/core-rust/src/macos.rs`,
Written by Claude).
When `WinitApplicationDelegate` or the app's delegate is not there under that name,
one warning line is logged and the player starts as today;
the macOS tests cover that and the added method headless.

Tried on a GitHub `macos-15` runner (macOS 15.8.3,
2026-12-25,
**Written by Claude**):
The trial built the release player,
assembled and ad-hoc signed the app bundle,
installed it in `/Applications` and registered it with `lsregister`.
The added method was called for every open while the player was closed and while it ran,
and `the running player took songs from a later start` named the paths and file counts.
The two pictures beside this plan are from that trial:
[a song opened while closed](mac-opens-songs-one-song.png) shows `First Tone.wav` on its letter page `F`
with `No sound output`,
and [one song from each of two folders](mac-opens-songs-common-folder.png) shows the common folder's
`Trial Folder One` page with `First Tone`,
`Lied für 東京` and `Second Tone`.
Both show only the player and the invented names.
The runner had no sound device:
the log says `the sound output did not open` with `Sample rate 44100 Hz is not supported`,
the window shows `No sound output` and the player goes on;
the chosen song was still selected and `now playing emitted` named it.
One fault showed when `Lied für 東京.wav` was opened:
`now playing emitted` named it,
then the log said `the selected track's file left the folder` and the window cleared the selection.
The name did not arrive as the disk stores it.
The trial made the file with `ü` as one letter (bytes `c3 bc`),
macOS handed the player `u` and two dots (`75 cc 88`),
and the player compares names byte by byte,
so the walk of the folder did not find the song it had been given.
Every song whose stored name holds such a letter is met by this when Finder opens it;
the change of folders has nothing to do with it.
It is mended on its own (branch `fix/music-player-desktop-app-a-song-opened-in-finder-is-the-one-that-stands-in-its-folder`,
**Written by Claude**,
not approved):
`package/disk-stored-names/core-rust` (`monochromatic-disk-stored-names`) gives each part of a named path the spelling the disk stores.
On macOS an ASCII part is asked by `getattrlist` with `ATTR_CMN_NAME` and `FSOPT_NOFOLLOW` (its case),
while a part with any other letter takes its spelling from its folder's listing,
so symbolic links keep the names they were named with and whatever the volume does the result is what the player's folder walk lists;
that listing is read once per parent folder and kept as a map from normalized (NFC,
lower case) key to listed names,
with an exact name winning and then `getattrlist`'s answer when two entries share a key (a case-sensitive APFS volume).
on Windows it asks `FindFirstFileW` with the exact name for each part,
one question per part,
and a drive or share root stays as it is;
on Linux and other systems it returns the path unchanged for the usual Linux file systems,
while FAT,
exFAT,
NTFS or a share mounted there may find a name in another case and file managers hand over the names they read.
`StoredNames` keeps the last parent folder's answer,
so the songs of one folder ask that folder's parts once and each song's own part after that.
The player asks it once for each named path before the drive is asked (`src/named_paths.rs`),
for the folder chosen in the dialog (`src/folder_chooser.rs`),
and for every folder a look finds as it leaves the looking thread (`src/waiting_for_a_folder.rs`),
without asking the drive again at each look of a refused or sleeping saved drive (`src/looking_for_the_saved_drive.rs`).
A song opened from Finder under another normalization or case is selected in the folder's own list,
the place in the song and the levels stay,
and a folder open already is not listed again.
The saved open callback sends `Command::OpenNamedWithSavedSettings`,
whose engine reads the session on its own thread,
so the macOS window thread reads no session file there.
Tests in the crate and in the desktop app cover a song made with one letter and opened with two,
the other way round,
another case,
a song in a subfolder with an umlaut,
a linked folder that keeps its link name,
two names differing only in case on a case-sensitive APFS volume,
a refused drive asked nothing at the second look,
a hundred songs of one folder asking its parent once and listing the folder once,
the crate's tests on Windows,
and the same on an exFAT RAM disk;
the trial repeats step e and opens a song from Finder in the folder saved at a restart on APFS and on the exFAT RAM disk.
The trial workflow was branch-only and is removed in the last commit.

Built document types (**Written by Claude**,
not approved):
`Info.plist` lists one audio document type with the UTIs macOS declares itself in CoreTypes
(`org.xiph.flac`,
`com.microsoft.waveform-audio`,
`public.mp3`,
`org.xiph.ogg-audio`,
`com.apple.m4a-audio`,
`com.apple.protected-mpeg-4-audio-b`,
`public.mpeg-4-audio`,
`public.mpeg-4`,
`public.aac-audio`,
`public.aiff-audio`,
`public.aifc-audio`)
and one folder document type (`public.folder`),
both `Viewer` with `LSHandlerRank` `Alternate`.
macOS 27.2.1 was read with `UniformTypeIdentifiers` from a command-line program:
it maps `.flac` to `org.xiph.flac`,
and `.ogg`,
`.oga` and `.opus` to `org.xiph.ogg-audio`,
so none of those three needs an imported type declared by the bundle.
A test in `src/playback_tests.rs` compares the plist's types with `AUDIO_EXTENSIONS`.
On the runner,
`lsregister -dump` listed `/Applications/Music Player.app` with `claimed UTIs` naming all eleven audio
UTIs and `public.folder`,
an `Audio file` claim with `rank: Alternate`,
and a `Folder` claim with `public.folder` and `rank: Alternate`;
after the runner wrote `com.microsoft.waveform-audio` to `LSHandlers` and restarted `cfprefsd`
and `lsd`,
`open <song>` without `-a` launched the player and its log showed the path.

The way not taken first is a handler for the Apple event `odoc`,
registered when `NSApplicationWillFinishLaunchingNotification` comes;
it replaces AppKit's own handler,
and stays as the second way if the added method is not called.

Shown by the trial on the GitHub runner (above):
opening with `open -a` while the player is closed and while it runs,
one song and three songs at once,
a folder,
one song from each of two folders,
a name with spaces,
an umlaut and CJK letters,
the default handler for WAV chosen inside the runner,
and `lsregister -dump` naming the claimed types.

Still to be tried on the Mac,
with the signed and notarized bundle:

- a double click and "Open With" in Finder while the player is not running:
  the call comes,
  and whether it comes before or after the window stands;
- the same while it runs,
  with one song and several:
  one process,
  one call;
- a drop on the Dock icon;
- a song in Downloads,
  Desktop or Documents:
  macOS may ask before the player lists the folder,
  and what a refusal leaves readable.

### Windows

From the documents:

- A program registers under
  [`HKCU\Software\Classes`](https://learn.microsoft.com/en-us/windows/win32/shell/fa-file-types):
  a ProgID of its own,
  listed under each extension's `OpenWithProgids`.
  That offers it under "Open with" and leaves the default with the person.
- A command verb (`"…\music-player.exe" "%1"`) starts **one process for each selected file**.
  Explorer also drops the verb above [15 items,
  or 100 with `MultiSelectModel=Player`](https://learn.microsoft.com/en-us/windows/win32/shell/how-to-employ-the-verb-selection-model).
- A `DropTarget` verb served by the program gets all selected files in one object,
  without a limit,
  and
  [can be answered by a process that already runs](https://learn.microsoft.com/en-us/windows/win32/shell/shortcut-choose-method).
- `winit` and Slint play no part:
  nothing of this comes through the window's events.
- `windows` is a dependency already,
  with `Win32_System_Com` and `Win32_UI_Shell`.

Built as (**Written by Claude**):
a `DropTarget` local server on a thread of its own,
for Explorer;
for starts from a command line,
the paths as arguments,
and a named pipe that hands them to a running player.

Ways for Explorer:

1. **`DropTarget`.**
   All files at once,
   no limit,
   one process.
   Costs COM code and a class id in the registry.
2. **Command verb with `Player` and a gathering pause.**
   Little code.
   At most 100 songs,
   one process for each,
   no order,
   and a wait that is either too short on a busy laptop or felt by the person.

Ranking:
1 > 2,
because only the first opens any number of songs without guessing when the last one has come.

To be tried on Windows before step 7 is built on it:
the verb shows for one and several files of each extension,
Explorer starts the server when the player is closed and calls the running one when it is open,
and the drag and drop setup of `winit` on the main thread does not disturb the server.

### Android

From the documents and the source of Android's own Files app (AOSP DocumentsUI):

- A click on one song sends
  [`ACTION_VIEW`](https://android.googlesource.com/platform/packages/apps/DocumentsUI/+/refs/heads/main/src/com/android/documentsui/AbstractActionHandler.java)
  (`buildViewIntent`) with the provider's document address,
  a read grant,
  a write grant where the document takes writes,
  and `FLAG_ACTIVITY_SINGLE_TOP`.
- Several selected songs have no "open":
  they arrive only through **Share**,
  as
  [`ACTION_SEND_MULTIPLE`](https://android.googlesource.com/platform/packages/apps/DocumentsUI/+/refs/heads/main/src/com/android/documentsui/files/ActionHandler.java)
  with `EXTRA_STREAM` and a read grant only;
  one shared song as `ACTION_SEND`.
  So the player registers all three for `audio/*`,
  or D171's "multiple files" cannot happen there.
  The price:
  the player then stands in the share sheet of every app that shares audio,
  not only of file managers.
- The grant lasts
  [while the stack of the receiving activity is active](https://developer.android.com/reference/androidx/core/content/FileProvider).
  Neither intent asks for a persistable one,
  so **the next start cannot show the virtual folder**,
  and shows the last real folder,
  as D171 says.
- A cloud provider sends addresses of its own authority,
  with no path in them.
  Its grants and names must be read from a real one.

Built as (**Written by Claude**):

- `MainActivity` gets `launchMode="singleTask"` and reads the intent in `onCreate` and `onNewIntent`,
  so the running player takes the songs and no copy of it starts inside the Files app's task.
- The activity passes the addresses to `PlaybackService` with a start intent that holds them as clip data
  and asks for the read grant again,
  so playing goes on after the activity's stack is gone
  (to be tried:
  swipe the app away while the second song is still to come).
- **Is the song in a folder the player was given?**
  For each kept tree of the same authority,
  build the document address under that tree and query it.
  The provider refuses a document outside the tree.
  Inside:
  it is a real folder,
  and the tracks take their addresses under the tree.
  An address of the media library (`content://media/…`) is first turned into a document address with
  [`MediaStore.getDocumentUri`](https://developer.android.com/reference/android/provider/MediaStore#getDocumentUri(android.content.Context,%20android.net.Uri)),
  where that answers.
- Opening a folder below the granted tree is new:
  today the saved folder is a tree address,
  and code finds a folder's tracks by the prefix `<tree>/document/`
  (`MusicFolderMeasuring.folderOf` and `stillToWrite`).

Tried on an emulator on 2026-12-24
(Android 37.2 image with Google Play,
headful;
Android's own Files app,
a probe app that only logged what it got,
and the test documents provider with opaque ids):

- One song:
  `ACTION_VIEW` with the document address as data,
  the type,
  and flags that grant reading and writing.
- Several:
  `ACTION_SEND_MULTIPLE`,
  read grant only,
  `EXTRA_STREAM` and clip data with the same addresses in the order they were selected.
  Songs of one type are sent as `audio/*`;
  one song of unknown type among them makes the type `*/*`.
- Addresses:
  `content://com.android.externalstorage.documents/document/primary%3AMusic%2F…` from storage folders,
  `content://com.android.providers.media.documents/document/audio%3A48` from the "Audio" root,
  and the provider's own with an opaque id from the second provider.
- `takePersistableUriPermission` was refused for every one of them,
  so no grant outlives the run.
- A service started with the addresses as clip data and `FLAG_GRANT_READ_URI_PERMISSION`
  read them 8 and 30 seconds later,
  also after the task was removed.
  Without that grant (the control) the read was refused with `SecurityException` once the task was gone.
- A document under a kept tree of the same provider answers a query and `findDocumentPath`;
  one outside the tree is refused by both.
  The test provider answers the query and throws `UnsupportedOperationException` for `findDocumentPath`.
- A media library address becomes a document under a kept tree with `MediaStore.getDocumentUri`,
  also without the media permission;
  a media documents address needs `getMediaUri` first.
  `getDocumentUri` on a document address throws.
- Android's storage provider calls `.wave` `application/octet-stream` and `.mp4` `video/mp4`;
  the other extensions the player lists are told as audio.

Seen with the built player on a second emulator
(2026-12-25):

- Songs listed alone have to lie in one folder.
  Loose files sit on letter pages
  and playing stays on a page,
  so of two shared songs the second never started until they were given one folder,
  "Opened songs".
- A rescan of the chosen folder during a visit replaced the opened songs,
  so a rescan lists the visited folder.
- With the app swiped away,
  the second of two lent songs started.

Still to be looked at on the phone:
what Google's Files app ("Files by Google") and a cloud app send for one and several songs
(media library or file provider addresses,
type,
grant),
and whether a cloud provider answers `findDocumentPath`.

Built from this (**Written by Claude**):

- The player is offered for `audio/*` and the `application/` types of Ogg and FLAC,
  and for `application/octet-stream` views only where the address ends like a song
  (`.wave`,
  `.flac`,
  `.opus`).
  It is not offered for `video/mp4`.
  A share of type `*/*` offers it all the same,
  because Android matches that type against any filter with a type;
  what is no song in it is left out.
- A song plays from its address under the kept tree before its folder is listed.
  The folder comes from `findDocumentPath`;
  where a provider has none,
  the tree's folders are listed until the songs are found.
- A visit keeps only the playback mode in the session.

## The virtual folder

**What it is.**
A list of the opened songs as the source,
in place of a folder.
Desktop:
where the source is `Option<PathBuf>` today (`source_root`,
113 mentions in 35 files),
it becomes one of a folder or a list of songs.
Android:
the third source in `LibrarySource`.
No walk,
no watcher,
no library file,
no facts file,
no place written into any music folder.

**Least code (Written by Claude):**
feed the list the walk would have given into the same preparation,
with the file name as the shown path.
Everything that works on the queue needs no change.

- **Name:**
  "Opened songs",
  in the header,
  and as the folder line of the media controls (D160).
- **One page.**
  Loose files sit on letter pages,
  and "In order" and "Shuffle the folder" stay on the current page.
  Opened songs on letter pages would play only those with the same first letter,
  so all of them make one page.
- **Order:**
  the list's own,
  by file name.
  The first of the opened songs is the first the system named;
  where the order of names means nothing,
  the first in the list.
- **Two songs with one name** are told apart by the supporting line,
  which names the song's folder where the system tells it
  (desktop paths,
  the portal's host path).
- **Search and shuffle** work on the queue as they are.
- **Trash:**
  offered only where Undo can put the song back,
  so for ordinary files on several drives,
  and not for songs that are only lent (D171).
  A lent song's trash entry would hold the lent path,
  which is gone after logout,
  and Android has no trash for a lent document.
- **Refresh:**
  ask each song again whether it is there,
  drop those that are not.
  Nothing new can appear.
- **Levels:**
  into the private cache,
  nowhere else.
  It knows a file by size,
  modification time,
  name and content
  (`stat_input` in `truepeak-core`),
  so it needs **no key for the folder**.
  On Android `TrackFingerprint.metaOf` takes the name from the last part of the address,
  which for a media or cloud address is a number or an opaque id;
  opened songs must give it the provider's display name,
  or one file gets as many records as it has addresses.
- **Next start:**
  the folder the person chose,
  as after every opening from outside (D171).
  The session keeps it and its place untouched meanwhile.
- **Do not apply:**
  folder pages and letter pages,
  the notice that a folder can only be read,
  the folder chooser's remembered folder,
  drive recognition and following a moved folder,
  the watcher,
  the walk's notices,
  the folder's write warnings,
  the Android media index and background scan of the folder.

## The opened folder

- One song:
  its own folder.
  Several:
  the deepest folder that holds them all.
  The first one is selected,
  and "Auto-play on select" decides whether it plays,
  read from the running player's setting.
  `--start-playing` still plays.
  A song that is current already is not paused.
- **The folder is open already:**
  select,
  without reading anything again.
- A song in a subfolder of the open folder makes that subfolder the opened one,
  because the song's own folder is the most common parent.
  Where the library's hidden folder lies at the music root,
  it is found upward and used.
- **Different drives:**
  a virtual folder,
  as D171's reading (Written by Claude there) has it.
  "Drive" is the mount point from [`mounted-volumes`](../../mounted-volumes/core-rust/README.md),
  on Windows the drive letter or share;
  not the device number,
  which differs between subvolumes of one disk.
  These songs are ordinary files,
  nothing is lent.
- **The home folder or a whole drive** (songs in `Downloads` and `Music` give the home folder):
  it is opened,
  as D171 says,
  and the remembered folder stays the one the person chose.
  What that costs is under "What opening a home folder costs".
  The same hidden folder appears in any folder a song is opened from.
- On Android the opened folder is the deepest folder below the granted tree that holds them,
  found from the document ids.
  Songs under two trees,
  or some outside every tree,
  make a virtual folder.
- A mix of folders and songs on the command line:
  a folder counts as itself in the common folder;
  one folder alone is opened as today.

## What opening a home folder costs

Measured on 2026-12-25 on a rented guest with 7 processors and 16 GB,
release build without link-time optimization,
one run of each,
before the named song was loaded before the walk started
(**Written by Claude**,
open to a veto);
the first-visit song times below are what that change removed from the wait.
The home folder is invented:
303,520 files in some 30,500 folders,
most of them small files in hidden folders and projects,
with 2,020 songs of 12 KB each.
Two songs are named,
one in `Downloads` and one in `Music`,
so the home folder is opened.
The storages are those of [`imitated-storage`](../../imitated-storage/core/README.md):
the guest's own disk,
and a hard disk that is the computer's only one.
The songs are tiny,
so measuring a real library takes far longer than here.

- Guest's own disk,
  first visit:
  the song is selected after 4.5 s,
  which is when the walk ends;
  every level is known after 7.6 s.
  Second visit:
  0.06 s and 1.0 s.
- Hard disk,
  first visit:
  the window names the folder after 0.1 s,
  the song is selected after **280 s**,
  every level is known after 316 s.
  Second visit:
  0.25 s and 1.0 s.
- The watcher takes **30,508 watches**,
  one for each folder,
  out of the person's limit for all programs
  (129,235 on the guest where this was counted).
  It was counted on the guest's own disk;
  the time to set them on a hard disk was not measured.
- The hidden `.monochromatic-music-player` folder written into the home folder holds 380 KB after the quit.
- The quit takes under 0.1 s.

Built (**Written by Claude**,
open to a veto):

1. Load the named song as soon as its folder is opened,
   without waiting for the walk.
   The path has answered already.
   This takes the 280 s away from what the person waits for,
   here and in every large folder visited for the first time.
   On a rented four-processor guest on 2026-12-25,
   the test `a_named_song_is_loaded_within_the_press_bar_while_the_walk_is_held`
   loaded the named song in 4.8 ms while the walk was held by its gate
   (debug test build,
   not the imitated hard disk above;
   **Written by Claude**,
   open to a veto).

Suggested,
and not built (**Written by Claude**),
best first:

1. For the home folder or a drive's root opened from outside,
   leave hidden folders out of the walk and the watcher,
   unless a named song lies in one.
   How much of the 280 s and of the watches that saves depends on the home folder and was not measured.
2. Leave the record folder as it is:
   it is small,
   and it is why the second visit is fast.

## Ways for Windows to know the player

Tried on 2026-12-25 in a guest with Windows 11 Enterprise Evaluation 10.0.26100,
with the `windows-x64` program of the release run 51723983874 (commit `dfe33c8b188`),
which is not signed.
**Written by Claude**;
the owner has seen none of it.
Every file and certificate in the guest was made for the trial.

### What holds for every way

- Without anything,
  the media panel says "Unknown app",
  and "Open with" does not list the player.
- A Start menu shortcut to the program names it in the panel,
  by the shortcut's file name and with the program's icon.
  It needs no `System.AppUserModel.ID` property and no code in the player.
  A shortcut that scoop made,
  through its `current` folder link,
  did not name it.
- The registry alone did not name it:
  `DisplayName` under `AppUserModelId\music-player.exe` and `FriendlyAppName` under
  `Applications\music-player.exe` both left "Unknown app".
- "Open with" is missing from Windows 11's menu when several songs are selected,
  and from the older menu under "Show more options" too.
  Several songs reach the player only through "Open" or Enter once it is their default,
  or through a command of its own.
- With the player as the default for `.wav`,
  three songs opened at once started three players,
  all playing.
  The hand-over of step 7 is needed with every way.
- No way tried makes the registry key of the notifications unneeded.
  The registry ways and the installer leave it as it is,
  and it stayed after the trial's uninstaller,
  which was not told to remove it.
  Under both packages no notification appeared.
- Windows makes nobody's default by itself.
  The person picks it under "Open with" or in Settings.
- After a removal,
  Windows keeps its own records:
  the chosen default under `Explorer\FileExts`,
  an entry under `ApplicationAssociationToasts`,
  `Compatibility Assistant` and `MuiCache` entries,
  and the notification settings.
  The next double click asks which app to use and lists nothing of the player.
- A release's program is called `music-player-<version>-windows-x64.exe`,
  so an update that is downloaded and started is a new path.
- The program's version resource names it `music-player`.
  Where Windows takes the name from the program,
  that is what a person reads.

![The media panel without a registration](https://monochromatic-lfs.aquaticat.workers.dev/f6ddce28030a7c2003a747d8d6cb64da2fb87f5af8de412d8a528e91d1e5c551/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/panel-unknown-app.png)

![Three songs opened at once: three players](https://monochromatic-lfs.aquaticat.workers.dev/2100684126945d95313ba0a46fbf077c7059dea6a263efef7eb5e35af632022b/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/three-songs-three-players.png)

### Way 1: the player registers itself

Tried with a script that wrote what the player would write (23 lines of PowerShell).

- Written,
  all for the current person:
  a ProgID `Monochromatic.MusicPlayer.Song` under `Software\Classes` with its command,
  icon and `Application\ApplicationName`;
  one value under `OpenWithProgids` of each file type;
  `Software\Monochromatic\MusicPlayer\Capabilities`;
  one value under `Software\RegisteredApplications`;
  the Start menu shortcut.
- Seen:
  "Music Player" with its icon under "Open with",
  a page of its own under Default apps,
  and its name in the media panel.
- The program moved:
  a double click on a song asks which app to use.
  The Start menu entry still started it,
  and Windows had rewritten the shortcut's target.
  Writing the registration again with the new path mended the double click.
- The program deleted without turning the registration off:
  the entries stay (the moved program showed what a dead path looks like).
- Removed by the script:
  nothing of its own is left.
- Rights and signature:
  none needed.
- Code:
  writing and removing those keys and the shortcut,
  and a row in Settings.
  It can live in the `opened-files` crate and serve other programs.
- Copies side by side and a stick:
  one registration for each person,
  so the last copy that wrote it wins.
  A stick that is pulled out leaves the dead entries.
  No stick was tried.

![Open with after the registration](https://monochromatic-lfs.aquaticat.workers.dev/3f67b94ec78176dd192ed4e77061e43932872255e4b63dd7e3c4619d607c540d/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/open-with-after-registration.png)

![The player on the Default apps page](https://monochromatic-lfs.aquaticat.workers.dev/a1be02be21c6ef7fa2acb92fb3914d888b2fb48af14e3c161f511fb3d1e2222c/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/default-apps-page.png)

![A double click after the program moved](https://monochromatic-lfs.aquaticat.workers.dev/b88f2695f3baf7d6409e173b5debace1ece8ebd7c6b71cd7cc0491896e3568d9/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/double-click-after-the-program-moved.png)

### Way 2: an installer

Tried with Inno Setup 6.7.1,
whose script had 42 lines,
and with a smaller MSI from WiX 3.14.1,
which had one file type and a shortcut.
Both were compiled by a command without a person.
GitHub's [Windows Server 2025 image](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md)
lists both tools.
An installer for ARM64 was not tried.

- Written,
  all for the current person,
  without a question for rights:
  the program under `%LOCALAPPDATA%\Programs\Music Player`,
  the uninstaller beside it,
  the Start menu shortcut,
  the keys of way 1,
  and one entry under `Uninstall`.
- Seen:
  the setup pages,
  then "Music Player" in the media panel.
- Removed:
  program,
  shortcut and keys are gone.
- Removed while the player ran:
  the keys and the shortcut went,
  the program and its folder stayed.
  Inno Setup's `AppMutex` would ask the person to close it first;
  not tried.
- The MSI installed without pages and was removed without a key of its own left.
- Rights and signature:
  none needed to build or install.
- Code:
  none in the player for registration,
  the script in the repository and one step in the release.
  A generator of that script could serve other programs.
- Copies side by side and a stick:
  the plain program stays as it is and registers nothing.
  A portable copy beside an installed one was not tried.
- Update by running a newer setup:
  not tried.

![The first page of the setup](https://monochromatic-lfs.aquaticat.workers.dev/102815425d9ec47953a878aa87b673041122b8a00f38ba1ed4b976ada20c67db/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/installer-first-page.png)

### Way 3: an MSIX package

Tried with a manifest of 11 lines,
`makeappx` and `signtool` from the `Microsoft.Windows.SDK.BuildTools` package,
and a self-signed certificate.

- Untrusted certificate:
  the install window says the publisher could not be verified and "Install" cannot be pressed.
  After an administrator trusted the certificate,
  it installed with one press and started without a warning.
- [Unsigned](https://learn.microsoft.com/en-us/windows/msix/package/unsigned-package):
  refused for a normal user;
  an elevated `Add-AppxPackage -AllowUnsigned` installed it.
- Written:
  the program under `C:\Program Files\WindowsApps`,
  and what the player writes into `%APPDATA%` and into the registry goes to a private place of the package.
- Seen:
  name and icon in the media panel and under "Open with".
- Removed:
  the program and the private place,
  with the session and settings in it.
  The measured levels beside the songs stay.
- **The player's notifications did not appear.**
  The same unplayable file gave "Cannot play a file" from the plain program and nothing from the package.
  The player posts under an id of its own;
  posting under the package's identity was not tried.
- **Three songs opened at once reached one player with one of them.**
  The manifest said `MultiSelectModel="Player"` and `%1`;
  one process started,
  with the last song.
  Taking all of them needs code in the player that was not tried.
- A copy for a stick is not this package:
  it installs for a person,
  one version at a time.

![A package whose certificate is not trusted](https://monochromatic-lfs.aquaticat.workers.dev/3c739b169e4c65814a7023c58a357c299281cf3784d352964779527aa196dd52/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/package-with-an-untrusted-certificate.png)

![The notification of the plain program](https://monochromatic-lfs.aquaticat.workers.dev/0c1d993b80c8b0e2fc3fc7391c984f3514cb063619b047923dc7373f856c717f/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/notification-from-the-plain-program.png)

![The same case from the package: no notification](https://monochromatic-lfs.aquaticat.workers.dev/57ab392d6f351da73cba67a7200eef24cbcd3cee3d7314fc28af311d0e40beb6/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/no-notification-from-the-package.png)

### Way 4: a package beside the plain program

[Packaging with external location](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/grant-identity-to-nonpackaged-apps)
(a manifest of 11 lines).
The release's program has no manifest resource,
so one that names the package was added with `mt.exe`.

- It registered for a normal user after the certificate was trusted.
  Microsoft asks for a trusted signature.
- Seen:
  name and icon in the media panel and under "Open with".
  The notification did not appear here either.
  The player's files stay in the real `%APPDATA%`.
- The folder moved:
  "Open with" still lists the player,
  and choosing it says "Windows cannot find" and names the song.
- Removing the package leaves the program and what the player wrote.
- It needs both a signature and somebody who registers it,
  an installer or the player.

![The media panel named by a package](https://monochromatic-lfs.aquaticat.workers.dev/93f0d8b8eaa8db419e7a2aea3077c62759e7f21a12f064f9d7598f9ae106e834/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/panel-named-by-a-package.png)

![After the folder beside the package moved](https://monochromatic-lfs.aquaticat.workers.dev/f4312f49a2063442460525282885a816d0ddc65aeb6a5657dbae757da6c9d0ab/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/package-moved-beside-the-program.png)

### winget, scoop and the Store

- winget with a
  [portable](https://github.com/microsoft/winget-cli/blob/master/doc/specs/%23182%20-%20Support%20for%20installation%20of%20portable%20standalone%20apps.md)
  manifest:
  the program under `%LOCALAPPDATA%\Microsoft\WinGet\Packages`,
  a command on `PATH`,
  an `Uninstall` entry.
  No shortcut and no file type.
  `winget uninstall` took it away.
- scoop:
  the program under `scoop\apps`,
  a command,
  a Start menu shortcut.
  No file type,
  and the panel said "Unknown app".
  `scoop uninstall` took it away.
- Neither registers the player.
  winget could hand out an installer;
  not tried.
- The Store was not tried:
  no account.
  From Microsoft's pages:
  an [individual or company account costs nothing](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account),
  an MSIX is [signed again by the Store](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)
  and shows no download warning,
  and an [MSI or EXE installer](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/app-package-requirements)
  in the Store needs a signature of our own and a silent install.

### Way 0: nothing

Tried:
"Open with",
"Choose another app",
"Choose an app on your PC",
the program's path,
"Always".

- Windows then lists it as `music-player`,
  writes `Software\Classes\Applications\music-player.exe` and its own default record,
  and a double click starts it with the song chosen.
- The media panel stays "Unknown app".
- It breaks when the program moves,
  and for every downloaded update.

### Signing and what Windows warns of

- Unsigned and downloaded (the mark of a download set by hand):
  the program,
  the setup and the MSI each showed "Windows protected your PC",
  with "Run anyway" behind "More info" and "Unknown publisher".
- Signed with the trial's certificate,
  trusted in the guest only as a person's certificate:
  the same window,
  naming the publisher.
- Microsoft says a
  [bought certificate still warns until the file or publisher has a reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation),
  and that EV certificates no longer skip this.
- Prices on [Microsoft's page](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)
  read that day:
  Artifact Signing about 9.99 USD a month,
  for organizations in the USA,
  Canada,
  the EU and the UK and for individuals in the USA and Canada;
  an OV certificate 150 to 300 USD a year;
  an EV certificate from 400 USD a year.
- [SignPath Foundation](https://signpath.org/terms.html) signs open source projects for nothing,
  under its own name as publisher.
- [The signing decision](../../../doc/decision/desktop-app-code-signing.md) already asks for a signature
  of an organization.
  The releases are not signed yet.
  Ways 1,
  2 and 0 work without it;
  ways 3 and 4 do not reach a person without it or the Store.

![Windows on the downloaded program](https://monochromatic-lfs.aquaticat.workers.dev/40868ef1c090e6364ab5151111458177305acd869e6e130e420ed4d3ef311443/doc/audit/music-player-desktop-how-windows-gets-to-know-the-player-2026-12-25/smartscreen-on-the-download.png)

### Not tried

A stick,
a drive letter that changes,
an update in place by setup or package,
ARM64,
the Store,
a bought certificate,
the 15 and 100 item limits of a command,
a `DropTarget` under any way,
and a person's own computer.

### Pros, cons and ranking

- Installer.
  For:
  no registration code in the player;
  the person removes it under Windows' Installed apps;
  the path stays;
  nothing to buy;
  the portable program stays as it is.
  Against:
  a second thing to download and release;
  its own download warning;
  only who installs gets the name and "Open with".
- The player registers itself when asked.
  For:
  one download;
  works from wherever it lies.
  Against:
  registry code of our own;
  dead entries when the program is deleted first;
  every downloaded update needs the registration written again;
  copies take it from each other.
- MSIX.
  For:
  Windows writes and removes everything;
  the Store would take the download warning away.
  Against:
  a certificate or the Store;
  notifications and several songs need new code;
  settings leave with the package;
  no stick.
- Package beside the program.
  For:
  the player's files stay where they are.
  Against:
  every cost of a signature,
  plus somebody who registers it;
  no notifications as built.
- Nothing.
  For:
  no code and nothing of ours stored.
  Against:
  "Unknown app",
  and a person has to browse to the program.

Ranking:

1.  Installer > the player registers itself,
    because Windows removes what the installer wrote even after the person forgot the player,
    and the player needs no registry code.
2.  The player registers itself > MSIX,
    because it needs nothing bought and keeps notifications,
    settings and the portable program.
3.  MSIX > the package beside the program,
    because both need a signature and only MSIX does without a second registrar.
4.  The package beside the program > nothing,
    because it gives the name and "Open with".

winget and scoop are not ranked:
they register nothing.

## What stands on its own

D154 asks for it.

- **The rule for the common folder** needs nothing of the player:
  paths and mount points in,
  "this folder" or "no folder" out.
  A new crate,
  `package/common-folder/core-rust`.
  Android needs the same rule over document ids;
  it is a few lines of Kotlin there,
  and both sides run the same table of cases from one file,
  which costs less than a second native binding.
- **The names the disk stores for a named path** needs nothing of the player either:
  a path in and each part with the spelling its folder stores out,
  with symbolic links kept as named.
  A new crate,
  `package/disk-stored-names/core-rust`.
  A program compares paths byte for byte with a folder listing,
  and Finder and a terminal may hand another normalization or case.
- **Receiving what a file manager hands over** needs nothing of the player either:
  the D-Bus service and hand-over,
  the Mac's method,
  the Windows server and registration,
  answering with a list of paths and a waker.
  A new crate,
  `package/opened-files/core-rust`,
  beside `media-controls`.
- The Android side has no part that another program here needs today.

## Steps

Each is one run.

1. **Built.**
   The `common-folder` crate with its table of cases:
   one song,
   nested folders,
   a shared first part of a name that is not a folder,
   two mount points,
   the home folder,
   the root.
2. **Built.**
   Desktop:
   several paths,
   the common folder,
   the named song loaded before the walk starts,
   "Auto-play on select" for `OpenPath`,
   no second read of the open folder,
   the person's own folder and place kept in the session
   (what comes from outside is a visit,
   D171),
   a dead drive among several.
   Tests in `cli_tests` and the controller's,
   each branch;
   different drives still open the first song's folder until step 3.
3. **Built** (Written by Claude):
   the desktop virtual folder,
   "Opened songs".
   Built:
   `source_root` stays `Option<PathBuf>` with a `source_is_opened_songs` flag;
   one page with file names and the named order;
   the first named song selected and sounding while a later drive is silent;
   a silent drive's named song stays in the list at its place;
   no walk,
   watcher,
   library file or write under the songs' folders;
   levels in the private cache and found again under another list;
   the next ordinary start shows the chosen folder and place;
   `AnotherFolderOpened` sent from a folder to a list and back;
   a rescan and a drive-reported change ask each remembered song once on one thread for each drive,
   grouped by the same drive rule as named paths,
   with a drive still answering not asked again,
   drop a gone song,
   keep a song without an answer,
   and let the playing song go on;
   a song that comes back returns at its place;
   trash with Undo for a song of the list,
   the entry not offered where the drive's own thread answered that the song's folder may not be written,
   the menu reading that stored answer;
   the folder in the supporting line for two songs of one name,
   counted once when the list arrives,
   only for those names,
   with none invented where the folder has no name;
   "Opened songs" in the header,
   the deck's folder line and the media controls' folder line.
   Tests:
   `controller_opened_songs_tests`,
   `named_paths_tests`,
   `controller_visit_tests`,
   `waiting_for_a_folder_tests`,
   `ui_screen_view_tests`,
   `ui_trash_tests`,
   and the media controls' tests.
   A test times the opening of 10,000 songs against a 500 ms bar.
4. **Built** (Written by Claude,
   not approved):
   `opened-files` for Linux,
   the hand-over before the window,
   `DBusActivatable`,
   the service files and the install lines,
   and every start going to the running player (D175).
   Built:
   the `opened-files` crate with its tests on a private bus
   (cold start,
   running player,
   queued and later opens in order,
   100,000 songs,
   both address forms,
   a non-UTF-8 name,
   a stalled and a refusing holder,
   `Activate` without songs,
   `--start-playing` on a later start,
   release of the name,
   two simultaneous starts,
   no bus),
   the desktop player's call before any window,
   cache or sound output,
   with the name released first thing of `EngineQuit`,
   and its private-bus tests for songs,
   folders,
   `Activate` with a token and `--start-playing`.
   Tried in a headless GNOME 46.2 session on a rented Ubuntu 24.04 machine:
   one player started from the entry with one song,
   one window and second song arriving at the same player,
   and a start without songs showing the `is ready` attention notice.
   Not shown in that trial:
   a token-bearing start bringing the window forward from the entry,
   a person's own GNOME or Plasma session,
   Nautilus and Dolphin.
5. Flatpak:
   the service file in the manifest,
   lent paths.
   Check:
   the built Flatpak in a guest with a portal,
   songs inside and outside Music,
   cold activation.
   **A person:**
   the same in a real GNOME and Plasma session.
6. **Built and tried on the GitHub macOS runner** (Written by Claude,
   not approved):
   macOS:
   document types in `Info.plist`,
   the added method.
   Built:
   the plist's Alternate audio and folder types,
   the method added to `WinitApplicationDelegate` after Slint's event loop exists and before
   it runs,
   paths from file URL bytes,
   the same `DeliveryState` and `deliver_to` as Linux,
   one log line and a normal start when the class or delegate is absent,
   and headless tests for the added method and the plist's extensions.
   Shown on a GitHub `macos-15` runner on 2026-12-25:
   the ad-hoc signed bundle installed in `/Applications` received `open -a` while closed and while
   running,
   three songs at once,
   a folder,
   one song from each of two folders,
   a name with spaces,
   an umlaut and CJK letters,
   and `open <song>` without `-a` as the default WAV handler;
   `lsregister -dump` named the claimed types;
   the runner had no sound device,
   so the window showed `No sound output` and the log named the chosen song.
   Not shown:
   a signed and notarized bundle in Finder,
   a Dock drop,
   the privacy question in Downloads,
   Desktop or Documents,
   and real playback sound.
   Check:
   Clippy and the tests of `opened-files` and the touched desktop files passed on the macOS runner
   and on rented Linux.
   **The Mac:**
   the remaining list under "macOS".
7. Windows:
   first the trial under "Windows" in a guest,
   then the server,
   the pipe and the registration,
   with tests that write a registry key of their own.
   **The laptop:**
   "Open with" for one,
   20 and 200 songs.
8. The Android trial listed under "Android",
   on an emulator,
   headful;
   its captured intents become the test fixtures.
9. Android,
   built 2026-12-25:
   the three intent filters,
   `singleTask`,
   the service's grant,
   real folder or not,
   the folder below a tree,
   auto-play.
10. Android,
    built 2026-12-25
    (**Written by Claude**,
    not approved):
    songs that lie in no one given folder are a virtual folder named "Opened songs".
    They make one page,
    the first song plays before the providers are asked for folder names or levels,
    and the supporting line names a song's folder only where its provider told one.
    The visit keeps its opened songs and its cache facts,
    and drops them when it ends.
    A rescan asks each opened song once whether it still exists,
    keeps a song whose provider gives no answer or returns no cursor,
    and drops a song only on an empty answer or `FileNotFoundException`.
    Trash is offered only for songs in a storage provider tree the app may write to,
    with Undo as elsewhere,
    and a lent song has no trash entry and no message.
    Levels of opened songs go only to the private cache,
    keyed by the provider's display name with no folder key,
    and the folder rules of the person's own folder still apply to its own songs.
    The deck and the media controls name "Opened songs" as the folder line,
    the media metadata's subtitle beside the artist only in a virtual folder.
    The chosen folder,
    its track and its place stay saved,
    and no folder page,
    letter page,
    read-only notice,
    folder chooser memory,
    drive rule,
    watcher,
    walk notice,
    write warning,
    media index or background scan applies to the visit.
    **The phone:**
    Files and a cloud app,
    one and several songs,
    with the app swiped away,
    and the media controls' folder line where Android shows it.

A later tidy step renames "virtual folder" to "letter page" where it means a letter,
in comments and test names of `desktop-app`,
`search-core`,
`android-app` and `desktop-e2e`,
as the two READMEs now say.

## What the owner answered

### A start without songs while the player runs

Answered on 2026-12-25 with way 1:
every start goes to the running player (D175).
What was asked:

D171 says the running player takes the songs.
It says nothing of a start without any.

1. **One player for each person.**
   Every start goes to the running one.
   Two folders can no longer sound side by side.
2. **Only songs go to the running one;
   a start without them makes a second player,
   as today.**
   On Linux this rules out `DBusActivatable`,
   which starts no process from the menu,
   so more than about 14,000 songs opened at once start nothing.

Ranking:
1 > 2,
because 2 keeps second players at the price of large selections.
1 still ranks first after the trial under Linux without a sandbox,
with its catch now measured (**Written by Claude**,
not approved):
a second start that hands songs over can bring the running player to the front on GNOME
when the token arrives (Nautilus `Open` and the `Exec` handoff both did),
by calling `xdg_activation_v1.activate` on the standing window through a small module beside winit.
A click in the menu without songs is the open part:
Plasma's desktop-entry launch sent `Activate` with an empty `activation-token` and raised nothing,
GNOME's overview click could not be driven on the headless seat,
and with a cold,
old or empty token a person sees nothing move.
GNOME's `request_user_attention` is what shows the banner `“ProtoPLAYER [player]” is ready`;
`focus_window()` does nothing on Wayland.
So 1 needs the activation module
and,
for the menu click on Plasma,
either a token from the launcher or an attention banner instead of silence.

### Who registers the player on Windows

Answered on 2026-12-25 with way 1,
the setup file (D174).
What was asked:
The findings are under [Ways for Windows to know the player](#ways-for-windows-to-know-the-player).

"Windows knows nothing of the player:
the media panel says 'Unknown app',
and songs do not offer it under 'Open with'.
Something has to write that into Windows.
Who should?"

1.  **A setup file beside the plain program** (recommended).
    You download and run it;
    Windows warns once that it does not know the publisher.
    Afterwards the player is in the Start menu,
    under "Open with" and in Default apps,
    and the panel names it.
    Stored for you only:
    the program,
    a shortcut and registry entries,
    all removed under Installed apps.
    The plain program stays in the release and stores none of this.
2.  **A button in the player's Settings.**
    Nothing is written until you press it,
    and the same button takes it away.
    Stored:
    the shortcut and the registry entries.
    Delete the program without pressing it first and they stay.
3.  **A Windows package.**
    One install window,
    and removing it takes everything,
    your settings included.
    It needs a certificate that costs money each month or year,
    or the Store,
    and work before notifications and several songs behave again.
4.  **Nothing.**
    To open songs with it you find the program yourself under "Open with".
    The panel keeps saying "Unknown app".
    The player writes nothing for this.

Ranking:
1 > 2,
because Windows can remove the setup's entries without the player and it adds no registry code;
2 > 3,
because 3 costs money and loses notifications until more is built;
3 > 4,
because 4 never names the player.
