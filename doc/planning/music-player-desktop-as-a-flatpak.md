# What changes inside a Flatpak sandbox for the desktop music player

Status:
design study,
no product code.
Written on 2026-12-24 (UTC) for decision D153
in [`package/music-player/design/decisions.md`](../../package/music-player/design/decisions.md).
It answers,
for each Linux resource the desktop player reaches for,
whether it works without permission,
through a portal,
only with a manifest permission,
or not at all inside a Flatpak;
what the player does today when that resource fails;
and how the music folder should be reached.

Evidence comes from three kinds of place,
and each claim names which one it rests on:

- the player's source in this repository at commit `92f6bebb64b`,
  cited as `path:line`;
- upstream source read from two shallow clones in the scratch folder
  `/home/user/temp/agent/music-player-desktop-what-changes-inside-a-flatpak-scratch/keep/src/`:
  `xdg-desktop-portal-2026-12-24` at `383383e02538af1487e14b9e2acda7a3684bc410`
  and `flatpak-2026-12-24` at `7f83d9ed987b3bc00aeff005cca4ff7df09f635a`;
- published documentation,
  linked at the page and section it was read in.

Claims that only a run can settle are marked `Trial T<n>`,
and each trial's steps stand in the section "Trials still owed".
No package was installed and no guest was started for this record.

## The four answers at a glance

Works without any manifest permission:

- the desktop portal and its interfaces,
  because Flatpak allows calls to `org.freedesktop.portal.*` by default;
- reading the private cache and config under `~/.var/app/<app-id>`,
  which becomes `$XDG_CONFIG_HOME` and `$XDG_CACHE_HOME`.

Works through a portal:

- the folder chooser and a chosen folder's access,
  through `FileChooser` and `Documents`;
- notifications,
  through `org.freedesktop.portal.Notification`;
- freeing the decode thread's nice level,
  through `org.freedesktop.portal.Realtime`;
- opening a URI,
  through `org.freedesktop.portal.OpenURI`
  (which `flatpak-xdg-utils`' `xdg-open` in the runtime calls).

Needs a manifest permission:

- the keyring,
  `--talk-name=org.freedesktop.secrets`,
  or the Secret portal,
  which needs none;
- Plasma's job view,
  `--talk-name=org.kde.kuiserver`;
- the direct notification service,
  `--talk-name=org.freedesktop.Notifications`;
- PipeWire,
  `--filesystem=xdg-run/pipewire-0` for the native socket,
  as `--socket=pulseaudio` does not expose that socket;
- a music folder reached without the chooser,
  `--filesystem=xdg-music`,
  a concrete path,
  `home`,
  or `/run/media`;
- `xdg-user-dir MUSIC`,
  which needs `--filesystem=xdg-music`
  or the host's user-dirs file,
  else the tool cannot see the configured folder.

Does not work at all as the code stands:

- the `trash` crate's freedesktop backend writes to the app-private `$XDG_DATA_HOME/Trash`,
  not the host's trash,
  and its portal backend is not enabled;
- `xdg-open` on a path the app cannot see,
  or a folder inside a document grant,
  cannot open a file manager on the host path;
- the document portal cannot report its own grants through `List` or `Info` inside the sandbox,
  so a Permissions page must read the mount,
  not the store;
- the freedesktop `value` progress hint has no field in the Notification portal.

## The sandbox the player lands in

### Files and folders

A Flatpak app starts with no host files except the runtime,
`/app`,
`~/.var/app/$FLATPAK_ID`,
and `$XDG_RUNTIME_DIR/app/$FLATPAK_ID`;
only the last two are writable.
This is the opening paragraph of "[Sandbox Permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html)".
The home folder is replaced by an empty directory unless a permission exposes it
(`common/flatpak-exports.c` in flatpak,
function `flatpak_exports_add_path_dir`,
called from `common/flatpak-context.c:4139`),
so `$HOME` is still the same string,
`/home/<name>`,
but it holds nothing of the host's.
`/tmp` is a private directory unless `/tmp` is shared
(`common/flatpak-run.c:598-624` in flatpak).
`/var`,
`/var/cache`,
`/var/config`,
`/var/data` and `/var/tmp` map to `~/.var/app/$FLATPAK_ID` (`common/flatpak-context.c:4166-4169` in flatpak,
which sets `XDG_DATA_HOME`,
`XDG_CONFIG_HOME`,
`XDG_CACHE_HOME` and `XDG_STATE_HOME`).
The host's `/var/lib/flatpak` and `~/.local/share/flatpak` are hidden by default
("Reserved Paths" on the same documentation page).

### Session bus

Flatpak proxies the session bus and allows the app to own its own name,
`org.mpris.MediaPlayer2.<app-id>`,
and its subnames
(`common/flatpak-context.c:3662-3670` in flatpak;
[Sandbox Permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html),
section "D-Bus access").
Every call to a name matching `org.freedesktop.portal.*` is allowed,
and broadcasts are allowed from those names under `/org/freedesktop/portal/*`
(`common/flatpak-run-dbus.c:297-299` in flatpak).
Nothing else is reachable without `--talk-name=<name>`,
and a broad `--socket=session-bus` turns the filtering off,
which Flathub's linter rejects (`finish-args-arbitrary-dbus-access` in
[the linter error list](https://docs.flathub.org/docs/for-app-authors/linter)).

### `/proc`, `/sys` and the runtime directory

Flatpak mounts a new `/proc` and runs the app in its own PID namespace
(`common/flatpak-run.c:2434-2438` in flatpak).
`/proc/self/mountinfo` is therefore the sandbox's mount table,
not the host's;
its FUSE and bind mounts appear,
and the device numbers of a bind mount are the backing filesystem's.
`/sys` is not shared except five directories,
`/sys/block`,
`/sys/bus`,
`/sys/class`,
`/sys/dev` and `/sys/devices`,
bound read-only when they exist
(`common/flatpak-run.c:2344-2351` and `:2457-2463` in flatpak;
[Sandbox Permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html),
section "Reserved Paths").
So `/sys/dev/block/<major>:<minor>/ro` is readable,
and the player's device read-only check keeps its input.
`$XDG_RUNTIME_DIR` is `/run/user/<uid>` as on the host
(`common/flatpak-run.c:680-683` in flatpak).

### The app's own directories

The player resolves its config directory through `directories::ProjectDirs` with the triple `dev`,
`monochromatic`,
`musicplayer`
(`package/music-player/desktop-app/src/identity.rs:147-161`).
On the host that is `~/.config/musicplayer`;
inside Flatpak `$XDG_CONFIG_HOME` is `~/.var/app/<app-id>/config`,
so the session file (`src/session.rs:439-442`),
the peak cache (`src/peakcache.rs:237-241`) and both notification histories
(`src/folder_write_notification_history.rs:112`,
`src/unplayable_notification_history.rs:33`) move into `~/.var/app/<app-id>/config/musicplayer`.
A first Flatpak run therefore starts without the host installation's session
and without its measured levels;
that is a data-migration question for the owner,
not a sandbox failure.

## Each Linux resource

### Keyring, `org.freedesktop.secrets`

Today:
`src/peakcache_keystore.rs:48-61` calls `src/peakcache_keystore/linux_secret_service.rs`,
which opens the session bus,
calls `org.freedesktop.secrets` at `/org/freedesktop/secrets`
(`SERVICE` and `ROOT_PATH` at `:30-32`),
and reads only unlocked items;
a locked item answers `KeystoreAnswer::NeedsYou` (`:88-114`).
A missing or failing service answers `Unreachable`.
The notices then show the waiting and broken-keystore states in the app,
with an Unlock button that raises the system prompt (`src/keystore_notices.rs:592-601`).

Inside Flatpak:
the name is not in the proxy's default allowances
(`common/flatpak-run-dbus.c:297-299`),
so the direct calls fail and answer `Unreachable`.
Two ways exist to keep the keystore:

- add `--talk-name=org.freedesktop.secrets`;
- or switch to the Secret portal (`org.freedesktop.portal.Secret`).

The Secret portal hands the app a per-application master secret,
"stored in the user's keyring,
under the application ID as a key",
in an opaque format whose length "might not be sufficient"
([portal Secret documentation](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Secret.html)).
The player's cache expects one 32-byte library secret
(`src/peakcache_keystore.rs:54`),
so the portal path needs a key-derivation step from the portal secret,
and the stored item moves from its own attributes
(`ATTR_APP_VAL = "dev.monochromatic.music-player"`,
`:48`) to the portal's per-app entry.
The same portal secret can key the two notification histories,
which read the keystore secret quietly
(`src/folder_write_notification_history.rs:126-141`).

Which to choose:

- Direct `org.freedesktop.secrets` keeps every code path and both apps' shared secret format unchanged,
  but adds a talk permission for the whole Secret Service,
  which exposes every item the app is allowed to read,
  not just its own.
- The Secret portal needs no manifest permission
  (the maintenance claim of `org.freedesktop.portal.Secret` is an entitlement `v1` in its documentation),
  is keyed by the Flatpak app ID,
  and is the interface designed for sandboxed apps.
  Its cost is a format change,
  a KDF and a lock to the Flatpak app ID:
  a host installation's existing item would not be found by the Flatpak build
  and the other way round.

Verdict:
needs `--talk-name=org.freedesktop.secrets` today,
or the Secret portal with a derivation change.
Failing today is already handled:
the player shows the broken-keystore state and plays without measured levels.

### Notifications, `org.freedesktop.Notifications` and `org.kde.kuiserver`

Today the player has two Linux paths:

- `src/analysis_notification_wire.rs:69-116` asks `org.kde.kuiserver` at `/JobViewServer`,
  interface `org.kde.JobViewServerV2`,
  for an `org.kde.JobViewV3` job,
  with a determinate bar and a native Pause button
  (`:255-343`).
- Where that name is absent,
  it sends one `org.freedesktop.Notifications.Notify` call at `/org/freedesktop/Notifications`,
  replacing it in place by its returned id,
  with the `value` hint as the bar and Pause or Resume as the action
  (`:311-355`).
- `src/folder_write_notification.rs:13` posts D147's folder-write message
  through `org.freedesktop.Notifications` with a `learn-more` action
  when the server lists `actions` (`src/folder_write_notification_wire.rs:209-260`).
- `src/unplayable_notification_wire.rs:4-91` posts the unplayable-file report through `Notify` as well.
- If neither the job view nor the notification service answers,
  one warning is logged and analysis runs with no indicator for the rest of the run
  (`src/analysis_notification.rs:22-25`,
  `src/analysis_notification_worker.rs:303`).

Inside Flatpak neither bus name is allowed by default,
so all of these calls fail and the player falls into the no-indicator behaviour:
analysis still runs,
and the folder-write and unplayable reports are lost.

The Notification portal and the direct service differ in what can be said:

- The portal's `AddNotification(id, a{sv})` carries `title`,
  `body`,
  `markup-body`,
  `icon`,
  `sound`,
  `priority`,
  `default-action`,
  `default-action-target`,
  `buttons`,
  `category` and `display-hint`
  ([`org.freedesktop.portal.Notification.xml`](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Notification.html),
  in the clone at `data/org.freedesktop.portal.Notification.xml`).
  It has no progress or `value` key;
  the portal filters unknown keys with a debug message
  (`desktop-portal/notification.c:1052` in xdg-desktop-portal).
  So the analysis bar becomes a count in the title and body only.
- Replacement works by reusing the id,
  and withdrawal is `RemoveNotification`.
- Buttons take a `label` and an `action`.
  An action name starting with `app.` is sent through D-Bus activation as `org.freedesktop.Application.ActivateAction`;
  any other name comes back as the portal's `ActionInvoked` signal
  (XML introduction).
  The player's action keys are `pause`,
  `resume` and `learn-more`
  (`src/analysis_notification_wire.rs:119-128`,
  `src/folder_write_notification_logic.rs:79-87`),
  so they arrive as `ActionInvoked`,
  a broadcast the Flatpak proxy delivers under `/org/freedesktop/portal/*`.
- The portal keeps notifications after the app exits,
  and the app cannot learn whether one was shown (XML introduction).
- The portal checks a `notifications` permission table entry for the app:
  unset is allowed and stored as yes;
  `no` is refused with "Showing notifications is not allowed" (`desktop-portal/notification.c:224-246` and `:1087`).
- The direct service gives what the portal lacks:
  `value` for the bar,
  `urgency`,
  `suppress-sound`,
  `resident`,
  and `desktop-entry` to name the app
  (`src/analysis_notification_wire.rs:311-343`,
  `src/folder_write_notification_wire.rs:209-260`).

Which to choose:

- `--talk-name=org.freedesktop.Notifications` keeps the current wires,
  the progress bar,
  the silenced low-weight messages and the desktop-entry grouping.
  It asks for a talk permission to every notification by the app,
  which is the same power the portal gives,
  minus the per-app switch in the desktop's permission page.
- The Notification portal needs no manifest permission,
  works with the user's permission page,
  and gives buttons and replacement,
  but loses the bar and the sound/urgency hints.
  Its `ActionInvoked` handling,
  `display-hint` and button rendering depend on the desktop backend,
  so their behaviour on Plasma and GNOME is `Trial T3`.

Plasma's job view is a separate name.
`org.kde.kuiserver` needs `--talk-name=org.kde.kuiserver`;
Flathub's linter forbids a wildcard `org.kde.*`
(`finish-args-wildcard-kde-talk-name`) but not this exact name.
The job view gives the determinate bar and native Pause button D107 requires without any portal field for progress.
Without it,
the fallback is either direct `Notify` with `value`
(`--talk-name=org.freedesktop.Notifications`) or the portal with no bar.

Verdict:
needs a manifest permission for any current path.
The choices are the portal alone (no bar,
permission-page aware) or the two talk names (unchanged behaviour,
including the bar).

### Decode-thread priority, `org.freedesktop.RealtimeKit1`

Today `src/thread_priority.rs:59-103` opens the system bus,
calls `org.freedesktop.RealtimeKit1` at `/org/freedesktop/RealtimeKit1`,
and asks `MakeThreadHighPriorityWithPID(pid, tid, -10)`.
A refusal logs a warning and playback continues at normal priority (`:97-100`).
The system bus is not connected inside a Flatpak sandbox by default
(the introductory paragraph of "[Sandbox Permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html)").

The Realtime portal,
`org.freedesktop.portal.Realtime`,
offers `MakeThreadHighPriorityWithPID`,
`MaxRealtimePriority`,
`MinNiceLevel` and `RTTimeUSecMax`,
and proxies to the same RealtimeKit with PID namespace mapping
([portal Realtime documentation](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Realtime.html),
`data/org.freedesktop.portal.Realtime.xml` and `desktop-portal/realtime.c:153-195` in xdg-desktop-portal).
It needs no manifest permission and checks the same permission table entry
(`desktop-portal/realtime.c:176-186`).
`src/thread_priority.rs` calls the system bus directly,
so it must switch to the portal to keep the nice raise inside Flatpak.
Without the switch the thread stays at normal priority and nothing else breaks.

Verdict:
needs a code change to reach `org.freedesktop.portal.Realtime`;
direct `org.freedesktop.RealtimeKit1` is unreachable in the sandbox.

### PipeWire

Today the player links `libpipewire` and connects to the user's PipeWire daemon
(`package/music-player/desktop-app/Cargo.toml:141-148`,
`src/output_pipewire.rs:112-216`).
Flatpak has no `pipewire` socket type:
the list in `common/flatpak-context.c:58-72` holds x11,
wayland,
pulseaudio,
session-bus,
system-bus,
fallback-x11,
ssh-auth,
pcsc,
cups,
gpg-agent and inherit-wayland-socket.
`--socket=pulseaudio` binds the host's PulseAudio socket to `/run/flatpak/pulse/native` and sets `PULSE_SERVER`
(`common/flatpak-run-pulseaudio.c:314-348` in flatpak),
which serves PulseAudio clients,
not the native PipeWire client library;
the native socket is `/run/user/<uid>/pipewire-0`.
A Flatpak app therefore needs `--filesystem=xdg-run/pipewire-0`
together with `--socket=pulseaudio` (for the ALSA devices and the fallback servers `--socket=pulseaudio` also grants,
per the same code's `:353` comment).
WirePlumber classifies a client with `pipewire.access.effective=flatpak`
and gives it `Perm.RX` on non-manager objects
("[Client Access Control](https://pipewire.pages.freedesktop.org/wireplumber/policies/client_access.html)",
section "Selecting access for a client";
the older module's rule is in
"[Media Session: Access Flatpak](https://pipewire.pages.freedesktop.org/media-session/page_media_session_module_access_flatpak.html)").
`RX` allows the client to see the objects and link its own stream
to the default sink at the session manager's discretion,
which is what playback needs;
whether a `pw_stream` connects and starts audio under that policy on this host is `Trial T4`.

Failing today:
when no output opens,
the controller treats it as no sound output,
shows the "No sound output" line and posts the persistent notification
(`src/ui_notices.rs:42-48`,
`package/music-player/design/decisions.md`,
D150).
Inside Flatpak with the socket missing,
the same state appears:
the PipeWire client cannot connect,
and the player reports no sound output with its restart advice.

Verdict:
needs `--filesystem=xdg-run/pipewire-0` (and `--socket=pulseaudio`
for the documented sound socket and its ALSA/fallback reach).

### Folder chooser, portal or `zenity`

Today `src/folder_chooser.rs` picks between the portal and `zenity`:
when the portal name `org.freedesktop.portal.Desktop` is owned or activatable,
it calls `rfd::FileDialog::new().pick_folder()` (`:226-244`);
otherwise it runs `zenity --file-selection --directory` itself (`:119-128`,
`src/dialog_backend.rs:35-56`).
When neither exists it shows the "no folder chooser" message
(`NO_DIALOG_MESSAGE`,
`src/dialog_backend.rs:56`).
The portal probe works inside Flatpak because the portal name is always talkable.

The chooser returns a path inside the document portal:
`rfd` 0.18 sends `OpenFile` with `directory=true` and no `writable` option
(`rfd-0.18.0/src/backend/xdg_desktop_portal.rs:166-177`,
`src/backend/xdg_desktop_portal/portal/file_dialog.rs:105-135`).
The portal frontend starts every selection with `XDP_DOCUMENT_FLAG_WRITABLE | XDP_DOCUMENT_FLAG_DIRECTORY`
and clears writable only for an explicit `writable=false`
(`desktop-portal/file-chooser.c:67` and `:85-87` in xdg-desktop-portal),
then registers the URI through the Documents portal
(`:117-121`,
which calls `AddFull` with `REUSE_EXISTING | PERSISTENT | AS_NEEDED_BY_APP`,
permissions `read`,
`write` and `grant-permissions`,
`desktop-portal/xdp-documents.c:54-76`).
`zenity` is in the freedesktop runtime (`components/zenity.bst` in freedesktop-sdk's runtime stack,
searched in the platform element list),
but inside the sandbox it opens a GTK dialog over the sandbox's own view
and returns a path the app is not allowed to open;
so the portal branch is the one the runtime always chooses inside Flatpak.
Whether the runtime's `zenity` is present and the portal probe still chooses the portal is `Trial T5`.

Verdict:
works through the portal,
with no manifest permission.
A folder chosen through the chooser is writable and persistent,
which is the portal path analysed under "The music folder weighs most".

### `xdg-open`

The player calls `xdg-open` in two places:

- `src/ui_files.rs:103-108` opens the track's parent folder
  ("Show in file manager"),
  passing a host path;
- `src/folder_write_notification.rs:170-178` opens the help URL of a folder-write notification.

Inside Flatpak the runtime provides `flatpak-xdg-utils`' `xdg-open`,
which forwards `http` and other URIs to `org.freedesktop.portal.OpenURI`
(the freedesktop-sdk platform stack contains `components/flatpak-xdg-utils.bst`,
and the Debian package description of `flatpak-xdg-utils` explains that
its `xdg-open` and `xdg-email` call the portals over D-Bus).
For a `/run/flatpak/doc/<id>/...` path in a document grant,
`xdg-open`'s `OpenFile` call takes the descriptor and the portal
resolves the document path to the host path before launching
(`desktop-portal/open-uri.c:665-763` in xdg-desktop-portal,
calling `xdp_resolve_document_portal_path` at `desktop-portal/xdp-documents.c:476-501`).
For the help URL the portal's `OpenURI` need no manifest permission.
For a path the app was not granted,
such as a sandbox-relative path under an unmapped folder,
the file descriptor cannot be opened and the call fails.
`src/ui_files.rs` reports `FileActionError::Spawn` only when the program cannot start
(`:140-150`);
a non-zero exit from `xdg-open` is not checked in `show_in_file_manager`.

Verdict:
works through the `flatpak-xdg-utils` `xdg-open` and the portal
when the path is inside a grant or is a URL;
fails silently for paths outside a grant.
The failure path is `Trial T6`.

### `xdg-user-dir`

`src/main_startup_helpers.rs:285-304` finds the music folder in four steps:
`XDG_MUSIC_DIR`,
the user-dirs file through `directories`,
the `xdg-user-dir MUSIC` command (`:88-182`),
then `~/Music`.
The command is in the freedesktop runtime's platform stack
(`components/xdg-user-dirs.bst`).
Its answer comes from `$XDG_CONFIG_HOME/user-dirs.dirs`.
Flatpak writes that file in the sandbox only from the app's own `--filesystem=xdg-*` entries:
each matched XDG entry appends `XDG_<dir>_DIR` to an in-memory string
(`common/flatpak-context.c:3962-3964` in flatpak),
which is written into `config/user-dirs.dirs` (`:4384-4391`).
With `--filesystem=home` the host's `user-dirs.dirs` is read-only bound instead
(`:4377-4380`).
Without `--filesystem=xdg-music` or `home`,
the sandbox has no `user-dirs.dirs`;
`xdg-user-dir MUSIC` prints the fallback inside the sandbox,
`$HOME/Music` in the temporary home,
which does not exist.
The player then falls through to `home_music_candidate`,
also `~/Music` in the empty home,
finds no directory,
and starts with no library.

Verdict:
works without permission,
but answers nothing useful unless `--filesystem=xdg-music` or `home` is granted
(or the chooser path is used).
The fallback order means the startup does not crash;
it just opens no library.

### The trash

`src/ui_files.rs:183-189` calls `trash::delete`,
`src/ui_files.rs:309-355` lists the trash and restores for Undo.

`trash` 5.4.1 is compiled with its default features
(`trash-5.4.1/Cargo.toml:66-71` in the crate source in the cargo registry):
`freedesktop`,
`coinit_apartmentthreaded`,
`jiff`.
Its freedesktop backend implements the trash specification directly:
it deterministically picks the home trash from `XDG_DATA_HOME`
as `$XDG_DATA_HOME/Trash` (`trash-5.4.1/src/freedesktop.rs:724-736`),
or a per-volume `.Trash/<uid>` or `.Trash-<uid>` next to the music
(`:442-487`),
and moves the file by `fs::rename` with a copy fallback across devices
(`:596-625`).
Inside Flatpak,
`$XDG_DATA_HOME` is the app's private `~/.var/app/<app-id>/data`,
so a track inside the music folder (if that folder is a host bind mount)
is renamed to a trash under the app's private directory,
not the desktop's trash.
The desktop's file manager sees no trashed item;
the WebDAV/gio `trash://` view sees none;
the file still exists under `~/.var/app/<app-id>/data/Trash`.
If the music folder is reached through the document portal,
`rename` from the FUSE mount to the private trash is across filesystems,
so the backend falls into copy and delete.
A cross-device copy through FUSE loops every byte and deletes the original,
which loses the single atomic step that Undo relies on.
The crate's `portal` feature sends `TrashFile` with a descriptor
(`trash-5.4.1/src/lib.rs:35-43`,
`src/portal.rs:57-112`) and is not enabled.
The trash portal itself exists:
`org.freedesktop.portal.Trash.TrashFile(fd)`
([portal Trash documentation](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Trash.html)).
But the crate's own documentation notes an upstream limitation:
it rejects a path containing a symlink and cannot handle all cases
([upstream issue](https://github.com/flatpak/xdg-desktop-portal/issues/518),
quoted in `trash-5.4.1/src/lib.rs:35-43`);
`src/portal.rs:88` repeats that reason.
The player's `comparable_path` already resolves the parent symlinks
(`src/ui_files.rs:203-223`) for its own matching,
so the app's own paths are fine,
but the crate's portal backend still refuses a leaf symlink (`src/portal.rs:80-82, 118-120`).

Verdict:
as built,
does not work correctly inside Flatpak;
enabling the `portal` feature fixes the trash location and gives a real host trash move,
at the cost of losing the symlink-leaf case.
If the portal backend is not adopted,
the freedesktop trash must be redirected to the host trash,
which means a broader filesystem permission
(`--filesystem=xdg-data` or the home trash path),
and that is worse.

### The mount table and `/sys/dev/block`

`src/folder_write_failure_facts.rs:4-5` reads `/proc/self/mountinfo` and `/sys/dev/block/<major>:<minor>` flags,
and `folder_write_failure_facts/btrfs.rs:133-141` asks the btrfs ioctl
whether a subvolume is read-only.
The decision texts for every situation are in `src/folder_write_failure.rs:150-268` and `:321-470`.

Inside Flatpak:

- `/proc/self/mountinfo` exists and describes the sandbox's mounts.
  The music folder's bind mount shows the backing filesystem name
  (`ext4`,
  `nfs4`,
  `fuse` and so on) and options as the host mounted it,
  because a bind mount keeps the superblock identity.
  For a document-portal path,
  the filesystem name is `fuse` (or `fuse.xdg-documents`),
  not the music drive's filesystem.
- `/sys/dev/block` is under `/sys/dev`,
  one of the five read-only shared directories
  (`common/flatpak-run.c:2344-2351` in flatpak),
  so the device read-only,
  removable and SCSI-type reads still work
  for a real block-device music folder.
- The btrfs ioctl on a bind-mounted directory passes through to the same filesystem,
  so a read-only subvolume is still detectable,
  `Trial T7`.
- For a document-portal path,
  `st_dev` and `st_ino` are FUSE's,
  so any decision keyed on device or filesystem type sees FUSE.
  The folder-write situation would classify a read-only document grant as `AnythingElse` or `PermissionDenied`,
  not as a drive that became read-only.

Failing today:
the failure notice already has a fallback,
`FolderWriteFailureSituation::AnythingElse`,
using the system reason.
Inside Flatpak the specific situations remain reachable for a bind-mounted folder
and are lost for a document-portal folder.

Verdict:
works without permission for bind-mounted folders;
for document-portal folders the facts are FUSE's,
not the drive's.

### File watching through `notify`

`src/watch.rs:1-20` watches the source root recursively with
`notify_debouncer_mini` over the `notify` crate's `recommended_watcher` (inotify on Linux).
Registration walks every directory of the root before any change is seen;
the module's header records that cost as 28 to 45 seconds at a million tracks
(`:12-20`).
An overflow or error turns into "everything changed" (`:556-561`).

Inside Flatpak a bind-mounted host folder is the same kernel filesystem,
so inotify works exactly as on the host and receives host changes.
A document-portal folder is a FUSE filesystem;
whether inotify reports changes made to the backing folder by the host
(for example a sync service or a file manager) through the FUSE mount is `Trial T8`.
The FUSE kernel module emits no events of its own for backing-directory changes
when the change happens outside the mount,
and the portal's `document-portal-fuse.c` comment at `:55-74` says
"at any point some other process can rename an exposed file on the real filesystem
and we won't be told about this".
The player's own rescan on launch and on registered watch
(`src/watch.rs:556-580`) still catches up at startup.
If inotify reports nothing through FUSE,
external changes during a run are missed until the next rescan,
which is what D148's message on a file that left the folder relies on (`src/ui_notices.rs:23-45`).

Verdict:
works without permission on a bind-mounted folder;
works only conditionally on a document-portal folder (`Trial T8`).

### The hidden `.monochromatic-music-player` folder

`src/music_folder_cache.rs:108-117` names the hidden folder
`.monochromatic-music-player` at the topmost folder of the library on the opened folder's device,
stopping at the home folder and at the device edge
(`:337-423`,
`:425-570`).
`hold_writer_number` (`:974-1145`) creates the folder with `fs::create_dir_all`,
lists `writer-number-<hex>.lock` files
and locks one with an OS file lock for the process lifetime.
Shared code in `truepeak-core` appends records to one file per device,
and the own-write state is replaced atomically through `session::replace_file`
(`src/music_folder_cache/own_write_state.rs:452-459`,
`src/session.rs:426-435`).

Inside Flatpak with a bind-mounted folder (`--filesystem=xdg-music` or a path),
all of this is the host folder directly:
`create_dir_all`,
`flock`,
`rename`,
`fsync`,
`statfs` and `readdir` behave as on the host.
With a document-portal folder:

- The path the app sees is `/run/flatpak/doc/<doc-id>/<folder-name>/...`.
  `cache_folder_for` calls `fs::canonicalize` on the opened folder and on home;
  home inside the sandbox is the temporary directory,
  so the candidates are the opened folder and its parents only up to the doc root,
  not the home boundary.
  The topmost hidden folder is the one next to the granted folder inside the grant,
  which is where the host installation would also write
  if the grant's root is the library root.
- Writing works because the chooser grant carries `write`
  (`desktop-portal/xdp-documents.c:54-67`),
  and the FUSE inode mode strips write bits only when the grant lacks write
  (`document-portal/document-portal-fuse.c:1423-1426`).
- `create_dir_all`,
  `mkdir`,
  `unlink`,
  `rmdir`,
  `rename`,
  `create`,
  `open`
  and `truncate` are implemented by the document FUSE
  (`document-portal/document-portal-fuse.c`,
  ops table around `:3601-3630`).
- `flock` is implemented (`:3540`,
  ops table `:3630`),
  by proxying to an OFD lock on the backing file
  (comment at `:148-170`).
- `fsync`,
  `fdatasync` and `fsyncdir` are implemented
  (`:2239`,
  `:2302`,
  `:2669`) by forwarding to the backing file descriptor.
- `statfs` forwards to `fstatvfs` for physical inodes
  (`:3162-3195`),
  and reports a mostly empty buffer for virtual ones.
- Atomic rename works inside a directory grant because `rename` is implemented on the FUSE mount.
  A rename from the FUSE mount to the private config directory crosses filesystems and fails with `EXDEV`;
  `session::replace_file` only replaces within the app's private config directory,
  and the own-write state also lives in the app folder inside the grant
  (`own_write_state_path`,
  `src/music_folder_cache/own_write_state.rs:19-20`),
  so no cross-filesystem rename is needed by today's code.
- Cache files are read by the player through the FUSE mount too,
  so every metadata read is a FUSE round trip;
  the portal sets cacheable lifetimes to zero for real files
  (`document-portal/document-portal-fuse.c:55-74`),
  so every `stat`,
  `opendir` and file open goes to the portal process.
  The test `Trial T9` measures this at the library scale.

Verdict:
works inside a document grant with no manifest permission;
the write,
lock,
fsync and rename paths all exist in the portal's FUSE.
It changes what the app's own `st_dev` facts mean (see the mount table section)
and it pays one portal round trip per metadata call.

### Private cache and the writable-folder fallback

The private cache (`config_dir/peak-cache`,
`src/peakcache.rs:237-263`) and the session file live in `~/.var/app/<app-id>/config/musicplayer`,
which is writable with no manifest permission.
The writable-folder plan of [`music-player-cache-in-the-music-folder.md`](music-player-cache-in-the-music-folder.md)
puts the readable cache inside the music folder whenever it can be written;
inside Flatpak that works for a bind-mounted folder and for a document grant
as described above.
When the music folder cannot be written,
the fallback private cache also works under Flatpak,
with the keystore caveat from the keyring section.

### The decoder program, FFmpeg for HE-AAC

`src/decode_he_aac.rs:76-139` searches `PATH` for an executable named `ffmpeg`
and runs it with `-protocol_whitelist file`,
the input path,
a WAV stream on standard output and no output file
(`:156-178`).
No FFmpeg means the native Symphonia decode error is returned
(`:76-79`),
which ends as an unplayable or analysis-failed report.

Inside Flatpak,
`PATH` holds `/app/bin` and the runtime's `/usr/bin`.
The freedesktop runtime includes FFmpeg in the platform stack
(`components/ffmpeg.bst`,
listed in the runtime stack element),
and the Freedesktop SDK's FFmpeg element is described as "Base ffmpeg we ship in the SDK,
no patented codecs"
([ffmpeg.bst reference](https://freedesktop-sdk.gitlab.io/documentation/reference/api-reference/fdsdk/elements/components/ffmpeg.html)).
Whether `/usr/bin/ffmpeg` is in the runtime rather than only in the SDK,
and whether its AAC decoder accepts the HE-AAC files the player falls back for,
is `Trial T10`.
The runtime documentation says the Freedesktop runtime provides a "toolchain stack,
graphics stack and all the Flatpak extension points"
([Flathub: Runtimes](https://docs.flathub.org/docs/for-app-authors/runtimes)),
and host codecs are never seen inside the sandbox:
RPM-repo codecs do not apply inside a Flatpak
(Fedora Discussion answer on codecs in Flatpaks,
quoted from the search result at `discussion.fedoraproject.org/t/.../190321`).
The former `org.freedesktop.Platform.ffmpeg-full` extension is discontinued
since Freedesktop SDK 25.08 and replaced by the automatically installed
`org.freedesktop.Platform.codecs-extra` runtime extension
([Flatpak: Extensions](https://docs.flatpak.org/en/latest/extension.html),
section "Extensions or extension points defined by runtime").
So the player either relies on the runtime's `/usr/bin/ffmpeg`
or bundles its own decoder;
it cannot call the host's `ffmpeg`.

Verdict:
the FFmpeg lookup in `PATH` keeps working if the runtime carries
`ffmpeg` (the fallback then matches today's behaviour);
No file is written for decoding,
so no filesystem permission is involved.

### The clipboard

The correction of 2027-01-01:
the player on Linux copies a file name through the running Slint window's ordinary Wayland clipboard
(`wl_data_device`) via `Platform::set_clipboard_text` in `src/ui_files.rs`.
That connection belongs to the window's event loop and works inside a Flatpak sandbox,
so the manifest needs neither `--socket=x11` nor `--share=ipc` (doc/decision/no-x11.md).

Earlier the desktop app copied through `arboard::Clipboard::new()` and `set_text`,
with `arboard`'s `wayland-data-control` feature.
`arboard` 3.7.0's Linux chooser checks `WAYLAND_DISPLAY` first and tries the Wayland data-control protocol;
on failure it falls back to X11 (`arboard-3.7.0/src/platform/linux/mod.rs:133-149`).
Its README names the protocols `ext-data-control-v1` and `wlr-data-control-unstable-v1`
(`arboard-3.7.0/README.md:27-33`).
On Linux `arboard` is no longer built for the player;
Windows,
macOS and Android keep it.

With the old `arboard` path inside Flatpak:

- Flatpak creates the Wayland socket with a security context when the compositor supports `wp_security_context_v1`
  (`common/flatpak-run-wayland.c:163-250, 281-312` in flatpak).
  Under that context,
  KWin and Mutter withhold the data-control protocols from sandboxed clients;
  a recent report reproduces the missing protocol inside a Flatpak sandbox
  on KDE Plasma 6.8.4 and GNOME (Mutter) while the host's `wayland-info` lists `ext_data_control_manager_v1`
  ([WordCraft issue #8969](https://github.com/storytold/wordcraft/issues/8969),
  fetched on 2026-12-24).
  The issue quotes both the KWin and the Mutter reproduction and the sandbox registry probe;
  the same issue records that the X11 fallback works once `--socket=x11` is granted instead of `--socket=fallback-x11`.
  That report is third-party corroboration,
  so the player's own case is `Trial T11`.
- With `--socket=fallback-x11` and `--socket=wayland`,
  the sandbox has no X11 socket while Wayland runs
  (WordCraft issue #8969 comment;
  Flatpak's own conditional-permission documentation describes `fallback-x11` as overriding the X11 socket).
  So the X11 fallback fails too.
- `--socket=x11` exposes XWayland on a Wayland session,
  and the copy then succeeds through the X11 clipboard,
  as the same report shows.
- The clipboard portal `org.freedesktop.portal.Clipboard` is only for RemoteDesktop and InputCapture sessions
  (`desktop-portal/clipboard.c` in xdg-desktop-portal,
  `session_supports_clipboard`),
  so it is no general clipboard.

With the old `arboard` path,
`copy_text` returned `FileActionError::Clipboard` and under Flatpak on native Wayland the copy failed into the snackbar
failure (`src/ui_menu.rs`).
With the window clipboard,
copying works under the sandbox without X11.

Verdict:
the manifest asks for `--socket=wayland` alone;
no `--socket=x11` and no `--share=ipc` are needed.

## The music folder weighs most

### What a portal folder grant is

A folder chosen through the portal is not a bind mount.
The portal registers the folder in the document store,
and the app sees it under `/run/flatpak/doc/<doc-id>/<folder-name>/...`
(`common/flatpak-run.c:73` and `:1928` in flatpak;
`shared/xdp-utils.c:1591-1598` in xdg-desktop-portal).
Everything below the granted folder keeps its relative paths and names,
because the FUSE filesystem maps each entry by name to the backing directory
(`document-portal/document-portal-fuse.c`,
lookup code around `:1900-2160`).
The absolute path differs,
and the doc id is opaque
(`xdp_generate_token` in `document-portal/document-portal.c:443`).

### Writability, hidden folder, atomic rename, locks and fsync

The grant is writable by default as analysed above
(`desktop-portal/file-chooser.c:67`),
and the mode bits reflect the grant
(`document-portal/document-portal-fuse.c:1423-1426`).
The hidden folder and its writer locks work:
`mkdir`,
`create`,
`unlink`,
`rmdir`,
`flock`,
`fsync`,
`fsyncdir`
and `rename` are implemented by the FUSE filesystem
(`document-portal/document-portal-fuse.c`,
ops table `:3601-3630`;
`fsync` `:2239`,
`release` `:2302`,
`fsyncdir` `:2669`,
`mkdir` `:2698`,
`unlink` `:2735`,
`rename` `:2813`,
`rmdir` `:3022`,
`statfs` `:3162`,
`flock` `:3540`).
POSIX locks are proxied to OFD locks on the backing file
(`:148-170`).
What does not carry through is the device identity:
`st_dev` and `st_ino` are FUSE's,
so `cache_folder_for`'s device-edge search sees one FUSE device for the whole grant,
and `folder_write_failure_facts` reads a `fuse` filesystem from mountinfo.
The own-write state and the cache records sit inside the grant and are reached
by the same relative names as on the host,
so the host installation and the Flatpak installation would read and write
the same cache files if both pointed at the same folder.
That mutual readability is a feature of the design
([music-player-cache-in-the-music-folder.md](music-player-cache-in-the-music-folder.md))
and inside Flatpak it still holds through the grant.

### External changes and watching

The document portal's FUSE inode model says it does not control the backing
filesystem and cannot be told when another process renames or writes a file
(`document-portal/document-portal-fuse.c:55-74`).
The portal invalidates dentries only for its own virtual entries and for operations it handles.
The kernel's inotify events on a FUSE mount depend on the FUSE implementation
and on where the change happens,
so whether a change made by the host arrives at `notify` on `/run/flatpak/doc/...` is `Trial T8`.
If it does not,
the launch rescan and the watch registration's catch-up rescan still refresh the list (`src/watch.rs:556-580`),
but a change while the app runs is seen only after the next rescan,
and the once-per-run notice for a file that left the folder
(`src/ui_notices.rs:23-45`) would be delayed with it.

### Grants over restarts, updates and a remounted drive

The chooser registers the entry with `PERSISTENT`
(`desktop-portal/xdp-documents.c:69-71`),
and the document portal stores it in the permission store
(`document-portal/document-portal.c:454-462`),
which lives at `$XDG_DATA_HOME/flatpak/db/documents`,
that is `~/.local/share/flatpak/db/documents` on the host
(`document-portal/document-portal.c:1892`,
`document-portal/xdg-permission-store.c:53`).
An app update replaces the app deployment but not that store,
so the grant survives updates and restarts.
A remounted drive keeps the grant only if the portal can match it:
`find_id` matches the path,
flags and a file handle from `name_to_handle_at`,
and falls back to `st_dev` and `st_ino`
(`document-portal/document-portal.c:290-399`).
A filesystem that returns stable `st_dev` and `st_ino` across mounts
(for example ext4 on a fixed mount point) matches by the fallback;
a filesystem that hands out new inode numbers or a new device number per mount does not,
and the old entry would no longer match the remounted folder,
`Trial T12`.
A network or FUSE filesystem whose `st_dev` changes the same way is exposed to the same condition.
The portal's NEWS for 1.21.0 records a change to "Improve how the document portal keeps track of granted documents
to avoid access getting lost when the system is rebooted" (NEWS.md,
version 1.21.0 entry),
which names this class of loss.

### Network shares, rclone, MTP and `/run/media`

The portal registers a URI only if it has a local filesystem path:
`g_file_get_path` returning null fails with "URI ... not supported by the
document portal" (`desktop-portal/xdp-documents.c:105-140`).
A gvfs mount,
including MTP,
a WebDAV share or a rclone mount exposed through gvfs,
is only a local path inside the FUSE mount at `/run/user/<uid>/gvfs/...`
when that mount is visible in the sandbox;
the sandbox does not see it without `--filesystem=xdg-run/gvfs`
([Sandbox Permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html),
section "gvfs access").
rclone's own FUSE mount at a path under the home folder is a local path,
so the portal can register it,
but it is a FUSE filesystem on top of a network backend:
renames and locks are whatever rclone implements,
and a remount may change `st_dev`/`st_ino`.
An MTP or gvfs path registered if reachable would also be FUSE on FUSE.
`/run/media` is not visible unless `--filesystem=/run/media` or `host` is
granted ([Sandbox Permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html),
section "External drive access",
and the linter forbids a concrete `/run/media/foo` path,
rule `finish-args-absolute-run-media-path`
in [the linter error list](https://docs.flathub.org/docs/for-app-authors/linter)).
A folder on a drive under `/run/media` can therefore be chosen through the portal
only if the portal's file chooser exposes it to the user,
and the portal process runs on the host so it can see every host mount;
the chooser dialog shows the host filesystem,
not the sandbox's.
`Trial T13` checks the grant and the access.

### Speed at about 1,000,000 files

A document-portal path makes every directory read,
`stat`,
open and close a request to the portal's FUSE process,
and the portal sets attribute and entry cache lifetimes to zero
(`document-portal/document-portal-fuse.c:55-74`),
so the kernel re-asks on each lookup.
The portal keeps one open `O_PATH` file descriptor per backing inode it has seen (`:96-116`),
so a walk over a million tracks accumulates that many descriptors in the portal until the kernel sends `FORGET`,
which the same comment names as the reason for periodic invalidation (`:114-116`).
`src/watch.rs:12-20` already records a 28 to 45 second registration walk at a million tracks on the host without FUSE;
through FUSE it can only be longer,
and the portal's descriptor pressure adds a failure mode at scale.
The private cache,
the session and the peak measurements are cached in memory
and hit the disk at launch and when files change,
so the FUSE cost is concentrated in launch,
watch registration and rescans.
How much slower it is on this host is `Trial T9`.

### The same relative paths as outside?

Inside a document grant,
yes:
the grant's root appears as `/run/flatpak/doc/<doc-id>/<name>`,
and every path below it is the same relative path.
The root's absolute path differs,
and the session file stores `source_root` as an absolute path
(`src/session_record.rs`,
field `source_root`,
written by `src/session.rs`).
Inside Flatpak the host session's absolute root does not exist,
so a copied session file would not restore.
The host's own cache in the music folder is reached through the same relative names inside the grant,
so the tree of `.monochromatic-music-player` files is shared.

### The other ways to reach the folder

What each asks a person to accept:

#### Whole home or whole host (`--filesystem=home` or `host`)

Gives the player everything the user can read and write:
documents,
SSH keys,
browser profiles,
shell startup files.
The Flathub requirements say static permissions must be kept to an absolute
minimum and portals are mandatory where a suitable portal exists
([Flathub: Requirements](https://docs.flathub.org/docs/for-app-authors/requirements),
section "Permissions");
the linter flags `host-root` as never grantable and full home access only on
explanation (`finish-args-host-root-filesystem-access`,
`finish-args-full-home-config-access` in the linter list).

#### `xdg-music`

Gives read and write to the one XDG music directory,
`$XDG_MUSIC_DIR` or `$HOME/Music`
([Sandbox Permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html),
table of filesystem permissions).
It also makes `xdg-user-dir MUSIC` answer correctly,
because Flatpak writes `XDG_MUSIC_DIR` into the sandbox's `user-dirs.dirs`
from that permission (`common/flatpak-context.c:3962-3964`).
It is a static permission for a folder the user named as Music;
it cannot follow a different library folder,
a drive,
or a mount point chosen after install.

#### A concrete folder (`--filesystem=~/Music:rw` or another relative path)

Same reach as `xdg-music` for one fixed place,
with no dynamic `$XDG_MUSIC_DIR` expansion;
the linter rejects an absolute `/home/...` path (`finish-args-absolute-home-path`).

#### External drives (`--filesystem=/run/media` or `/mnt`)

Exposes every mounted drive under that tree,
read and write,
to the running process;
no subpath is allowed by the linter because device names vary
(`finish-args-absolute-run-media-path`).

#### Portal folder grants

No manifest permission.
The user picks the folder in a native dialog,
and the grant is scoped to that one folder and folder tree,
writable and persistent.
The cost is the FUSE indirection at scale,
the missing host device facts,
the conditional inotify behaviour,
and that a person who later revokes the grant stops the library from opening.

#### Read-only plus private cache

`--filesystem=xdg-music:ro` or a read-only grant,
with the cache in `~/.var/app/<app-id>/config`.
This keeps the library readable with the smallest write surface,
and loses the cache beside the music and the shared levels across devices.

### Ranking

The job is:
open the user's chosen library,
watch it,
read and write `.monochromatic-music-player` beside the music with locks and atomic renames,
survive restarts,
updates and device remounts,
and work for a library at about a million tracks.

1. Bind mount of a family of user folders the user already chose:
   `--filesystem=xdg-music` for the default library plus the portal chooser for any other folder.
   With `xdg-music`,
   the default music folder is a real host directory:
   inotify,
   device facts,
   locks,
   fsync and atomic rename all work,
   `xdg-user-dir` and `user-dirs.dirs` work,
   and startup does not need a dialog.
   The chooser then covers a library wherever the user keeps it,
   at the portal costs for that folder.
   A person accepts one named folder as static permission
   plus per-folder grants in the native dialog.
2. Portal chooser only.
   Every library folder is a grant the person picked,
   with no static folder permission.
   It does the job for a normal library on a local filesystem
   (write,
   hidden folder,
   locks,
   fsync,
   rename all implemented),
   and asks the person only for the folder they chose.
   It ranks below option 1 because the first-run folder needs a dialog,
   `xdg-user-dir` and `user-dirs.dirs` see nothing until the grant,
   inotify is conditional (`Trial T8`),
   and a million-track launch pays FUSE round trips (`Trial T9`).
3. Static whole-home or host.
   It does the whole job and needs no dialog,
   and it ranks below option 2 only because it asks a person to hand the app every file in their home folder,
   which the Flathub requirements call the thing to avoid and which no library feature needs.
   (Where it is ordered against option 4:
   it does every folder including external drives,
   while option 4 needs each path named.)
4. Static concrete path or `/run/media` plus a fixed folder.
   It gives the host-filesystem benefits of option 1 for a path that exists at install time,
   but a person cannot move the library without editing overrides,
   an external drive path is not always at the same mount point
   (the linter forbids a concrete `/run/media` subpath),
   and `/run/media` exposes every drive.
   It ranks below option 3 because it buys less reach for almost the same
   permission to the home tree when the path is under home,
   and is less predictable for drives.
5. Read-only folder plus private cache.
   It keeps playback working with the smallest write surface,
   and ranks below option 4 because the cache beside the music,
   the levels shared across host and Flatpak,
   and the read-only drive diagnostics all stop working,
   which the design of [`music-player-cache-in-the-music-folder.md`](music-player-cache-in-the-music-folder.md)
   treats as the fallback,
   not the target.

The pairing reasons,
restated concisely:
1 beats 2 because the default library avoids the dialog and FUSE;
2 beats 3 because two named grants do the job without handing over home;
3 beats 4 because it reaches every folder and drive without a fixed path;
4 beats 5 because the readable cache beside the music needs write access.

## The Permissions page on Linux

D152 asks for a page that says what each permission is for,
what goes without it and whether it is allowed now,
with a press that leads to where it is changed.
On Linux the parts are:

### What a person can switch off afterwards

- Static permissions:
  `flatpak override --user` changes the per-user override file for the app,
  held in `$XDG_DATA_HOME/flatpak/overrides/<app-id>`
  ([doc/flatpak-override.xml at commit `7f83d9ed`](https://github.com/flatpak/flatpak/blob/7f83d9ed987b3bc00aeff005cca4ff7df09f635a/doc/flatpak-override.xml),
  lines 54-77 in the clone):
  "Overrides are stored as text files in an overrides directory",
  `$XDG_DATA_HOME/flatpak/overrides` for the per-user installation,
  and a file named after the application ID holds that app's overrides.
  `flatpak override --user --nofilesystem=...`,
  `--nosocket=...`,
  `--no-talk-name=...` remove grants,
  and `--show` lists the current ones (local `flatpak override --help` on this host,
  Flatpak 1.18.6).
  `flatpak info --show-permissions <app-id>` prints the app's effective metadata
  (`doc/flatpak-metadata.xml:48-53` and the `info.c` option list at `:66-67`).
- Portal permissions:
  the portals' tables in the permission store,
  the same database directory the document portal's entry lives in
  (`~/.local/share/flatpak/db`,
  `document-portal/xdg-permission-store.c:53`).
  `flatpak permission-show <app-id>` lists the dynamic permissions
  (`doc/flatpak-permission-show.xml:36-52` in flatpak);
  `flatpak permission-reset <app-id>` resets them
  ([Flatpak: Using Flatpak](https://docs.flatpak.org/en/latest/using-flatpak.html),
  section "Troubleshooting");
  `flatpak permission-set` writes one table entry
  (`doc/flatpak-permission-set.xml`).
- GUI editors:
  Plasma's System Settings has an Application Permissions page since Plasma 6.5
  covering Flatpak permissions and portal permissions
  (KDE announcement quoted in the Manjaro forum thread on 2026-10-28,
  and KDE bug 499043 on the Flatpak permissions page),
  and Flatseal edits overrides on any desktop (How-To Geek article on Flatpak permission tools).
  These are third-party tools;
  `Trial T14` checks the exact page path on this host's Plasma.

### What the manifest holds for drives

`--system-talk-name=org.freedesktop.UDisks2` (D168).
What it is for:
hearing that the drive of the opened folder is being ejected or unmounted,
so the player closes what it holds there.
What goes without it:
the eject can answer "busy" for as long as the player has a file of the drive open,
and nothing else changes.
A person switches it off with
`flatpak override --user --system-no-talk-name=org.freedesktop.UDisks2 dev.monochromatic.musicplayer`.

### How the player reads present state

Inside the sandbox the effective context is at `/.flatpak-info`,
read-only,
as a key file with a `[Context]` group
(`doc/flatpak-metadata.xml:48-53, 132-139`,
and the example at `:1339-1343`).
`common/flatpak-run.c:1670-1707` in flatpak mounts it with `0600` and a read-only bind;
it lists `shared`,
`sockets`,
`devices` and `filesystems`,
and the `[Session Bus Policy]` group lists talk and own names.
The app can also detect Flatpak through the `container` environment variable
set by the same code (`common/flatpak-run.c:1697-1701`),
and its app ID is in `FLATPAK_ID` (`common/flatpak-run.c:866`).
It does not have a Flatpak app-ID question yet:
`src/identity.rs` names the package `dev.monochromatic.music-player`
in the secret-service attributes (`linux_secret_service.rs:48`)
and `monochromatic.music-player` as the Wayland app id and desktop entry basename
(`package/music-player/desktop-app/share/applications`),
so the app ID must be chosen first (see open questions below).

For portal grants the app cannot use `Documents.List` or `Documents.Info`:
both answer "Not allowed in sandbox" (`document-portal/document-portal.c:1471-1474` and `:1511-1514`);
`Lookup` is refused the same way (`:1385-1388`).
`GetHostPaths` is available in the sandbox with read permission for the document
and was added in version 5 (`data/org.freedesktop.portal.Documents.xml:279-300`).
The granted folders are visible as entries of `/run/flatpak/doc`,
whose host-side view is `by-app/<app-id>` (`shared/xdp-utils.c:390-400`),
so the page can list the document IDs the app currently holds by reading
that directory,
and ask `GetHostPaths` only for the host path display.
The notification permission is in the `notifications` table with id `notification`
(`desktop-portal/notification.c:224-246`);
the permission store is not directly reachable from the sandbox to read it,
so the only in-app reading is what a failed portal call reports,
which by design is "not allowed" (`:1087`).
The Realtime portal has no read method for its permission,
only the call's refusal (`desktop-portal/realtime.c:176-186`).

### How it opens the place to change it

The page must open the desktop's own permission editor,
because the player cannot change Flatpak metadata from inside its sandbox.
What exists to open:

- a GUI:
  `gnome-control-center` or Plasma System Settings' Application Permissions on desktops that ship it,
  else Flatseal;
- commands:
  `flatpak override --user ...`,
  `flatpak permission-set ...`,
  `flatpak info --show-permissions <app-id>`.
The app's own sandbox can run `flatpak`?
  The freedesktop runtime does not ship the Flatpak CLI,
  and the CLI talks to a system bus or to files the sandbox
cannot see without `--filesystem=~/.local/share/flatpak` and a talk name,
so `flatpak` commands are a host-terminal or documentation path,
  not a button the app can press to complete the change.
A press can open a documentation page with the exact commands through `xdg-open` and the OpenURI portal,
or launch a desktop settings app if its executable is in the runtime
(`gnome-control-center` and `systemsettings` are not in the freedesktop runtime).
This is a limit on D152's "A press leads to where it is changed",
and whether the page shows commands,
  a URL,
  or nothing where no editor is reachable is an owner question.

## Flathub's written requirements

Read on 2026-12-24 from [Requirements](https://docs.flathub.org/docs/for-app-authors/requirements),
[MetaInfo guidelines](https://docs.flathub.org/docs/for-app-authors/metainfo-guidelines),
[the linter list](https://docs.flathub.org/docs/for-app-authors/linter),
[Runtimes](https://docs.flathub.org/docs/for-app-authors/runtimes),
and [Shared Modules](https://docs.flathub.org/docs/for-app-authors/shared-modules).

### Permissions

- "Static permissions must be kept to an absolute minimum.
  Applications should rely on XDG Portals and follow established XDG standards wherever possible."
  (Requirements,
  section "Permissions").
- "When a suitable XDG portal exists,
  is supported across the ecosystem,
  and covers the application's use case ... using the portal becomes mandatory instead of static permissions."
  (same section).
- Every pull request is assessed for permissions by a moderator;
  passing the linter does not approve them (linter page,
  section "Permissions and moderation").
- The linter rejects as never grantable:
  `--socket=session-bus` or `--socket=system-bus`,
  wildcard `org.freedesktop.*` and `org.kde.*` talk names,
  `--filesystem=host-root`,
  `--talk-name=org.freedesktop.portal.*`
  (portals need no talk name),
  `--no-talk-name`,
  `--nosocket=*`,
  and both `--socket=x11` and `--socket=fallback-x11` together
  (linter page,
  the `finish-args-*` rules).
- The linter requires `--share=ipc` with either X11 socket
  (`finish-args-x11-without-ipc`),
  forbids a concrete `/home/...` path (`finish-args-absolute-home-path`)
  and a concrete `/run/media/...` subpath (`finish-args-absolute-run-media-path`),
  and asks an explanation for full home access
  (`finish-args-full-home-local-access` and its siblings).

For this player that makes the portal chooser mandatory whenever a portal covers the use case,
and the ranking under "The music folder weighs most" has to be read against that:
`--filesystem=home` and `host` would be held for moderator review and are the ones the Requirements single out.

### Offline build and vendored sources

- "All dependencies needed to build and run the application must be present
  in the manifest as sources with publicly accessible URLs or must be included
  as local sources in the submission pull request."
  and "There is no network access during the build process."
  (Requirements,
  section "No network access during build").
- "All source available submissions must be built entirely from source code."
  (section "Building from source").
- The Flathub manifest repository must not contain binary or precompiled files
  (section "No network access during build").
- Rust crates come in as a generated `cargo-sources.json` from `Cargo.lock`
  using `flatpak-cargo-generator.py` from `flatpak-builder-tools`,
  with `CARGO_HOME` and `CARGO_NET_OFFLINE=true`
  ([flatpak-cargo-generator README](https://github.com/flatpak/flatpak-builder-tools/blob/9d86d336a39b9af38b86f114b6ce5820fe260f91/cargo/README.md)).
  The Slint documentation's Linux packaging guide uses the same script
  ([Slint: Linux Packaging](https://docs.slint.dev/latest/docs/slint/guide/platforms/desktop/packaging/linux.md)).
- The player's workspace has path dependencies on unpublished crates
  (`paired-text`,
  `search-core`,
  `truepeak-core`) and a build script that reads its own `Cargo.lock`
  (`package/music-player/desktop-app/build.rs:27-54`);
  a Flatpak module must therefore build from the repository checkout
  as a source,
  with those sibling directories copied alongside
  (or built from the same git source),
  not from a crate registry.
- The app's `Containerfile.icons` and icon PNGs are build-time inputs for release packaging,
  not needed inside the Flatpak image if the icons are installed as files in the manifest.
- The AI policy:
  "Flathub manifests must not contain AI-generated or
  AI-assisted content" and "AI tools or agents must not open or automate Flathub submission pull requests,
  or generate their commit messages,
  descriptions,
  review comments,
  or replies."
  (Requirements,
  section "Generative AI policy").
  This study and any manifest written here can be committed to this repository,
  but the Flathub submission itself must be authored and opened by a person.

### Metadata, licence and application ID

- The MetaInfo file goes at `/app/share/metainfo/<id>.metainfo.xml`
  with `<id>` exactly equal to the Flatpak application ID
  (MetaInfo guidelines,
  sections "Path and filename" and "ID").
- It needs `metadata_license` for the file itself and `project_license`
  as an SPDX expression;
  the project's licence is `LGPL-3.0-or-later`
  (`package/music-player/desktop-app/Cargo.toml:4`) and `LICENSES/LGPL-3.0-or-later.txt` exists beside the package.
- It needs `developer`,
  `name`,
  `summary`,
  `description`,
  a `launchable` pointing at `<id>.desktop`,
  an icon,
  a `content_rating` OARS entry,
  a `url type="homepage"`,
  one or more screenshots,
  and a `releases` entry (MetaInfo guidelines).
  None of these exist in the player package today:
  the package has a `.desktop` file with `Exec=music-player %F` and `Icon=music-player`
  (`package/music-player/desktop-app/share/applications/`),
  and icons under `dist/icons/icon-*.png` and `asset/icon.svg`,
  but no `.metainfo.xml` (searched the package).
  A Flatpak installs the desktop file as `<id>.desktop` and the icon as `<id>`,
  and the linter rejects a desktop `Exec` of `flatpak run`
  (`desktop-file-exec-has-flatpak-run`),
  `NoDisplay=true`,
  and an icon whose value is not `$FLATPAK_ID`
  or `$FLATPAK_ID.*` (`desktop-file-icon-key-wrong-value`).
  So the desktop entry basename and the icon name change under Flatpak,
  and the `WindowAttributes` app_id hook that sets `monochromatic.music-player`
  (`package/music-player/desktop-app/src/main.rs:768`,
  calling `launcher::set_window_app_id`,
  whose constant is `APP_ID = "monochromatic.music-player"` in `src/identity.rs:72`) must match the Flatpak ID
  or KDE stops attaching taskbar progress.
- Application ID:
  "The ID must not exceed 255 characters and must have at least 3 components.
  Applications must not exceed 5 components.
  Each component must contain only the characters `[A-Z][a-z][0-9]_`.
  A dash `-` is only allowed in the last component."
  (Requirements,
  section "Application ID").
  The player's current identifiers contain a dash and a three-part name:
  `dev.monochromatic.music-player` (`linux_secret_service.rs:48`),
  `APP_ID = "monochromatic.music-player"` (`src/identity.rs:72`),
  `MACOS_BUNDLE_IDENTIFIER = "dev.monochromatic.musicplayer"`
  (`src/identity.rs:87`),
  and the repository remote `Aquaticats/Monochromatic`
  (`package.json:8-10`).
  `dev.monochromatic.music-player` has a dash in its last component,
  which the rules allow,
  and 3 components,
  but the first component `dev` is not a domain the project controls
  under the "Control over domain or repository" section,
  and `monochromatic` is a reserved project-group name only for its owners.
  A code-hosting ID must be `io.github.<owner>.<app>` with at least 4 components
  (Requirements,
  section "Application ID",
  "Code hosting").
  Which of the two possible kinds of ID the project can verify is an owner question.

### The runtime for Slint and PipeWire

Candidates:

- `org.freedesktop.Platform//26.08` with `org.freedesktop.Sdk//26.08`,
  plus `org.freedesktop.Sdk.Extension.rust-stable` for the build.
  The freedesktop runtime branch is released every August and supported for
  two years ([Flathub: Runtimes](https://docs.flathub.org/docs/for-app-authors/runtimes));
  the Freedesktop SDK [release page](https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/releases)
  lists 26.08 as released on 2026-08-31,
  supported until 2028-09,
  as fetched during this study.
  The runtime supplies libpipewire's matching library,
  Wayland,
  X11,
  fontconfig,
  freetype,
  FFmpeg and zenity
  ([`elements/platform.bst`](https://freedesktop-sdk.gitlab.io/documentation/reference/api-reference/fdsdk/elements/platform.html)
  in freedesktop-sdk's runtime stack).
  The player links `libpipewire` with bindgen (`libspa-sys` needs headers),
  so the SDK side needs the PipeWire headers and `clang`
  (`org.freedesktop.Sdk.Extension.llvm22` or the SDK's own clang,
  `Trial T10`).
  Slint's `backend-winit-wayland`,
  `renderer-femtovg` and `renderer-software` features need no Skia (Skia would need the Skia source bundle of
  [Slint: Linux Packaging](https://docs.slint.dev/latest/docs/slint/guide/platforms/desktop/packaging/linux.md),
  section "The Skia Renderer"),
  which fits this player
  (`Cargo.toml:103`).
- `org.kde.Platform//6.x` with `org.kde.Sdk//6.x`.
  Built on the same freedesktop runtime and adds Qt and KDE frameworks,
  which the player does not link;
  it is heavier for no library the player uses.
  Its advantage would be Plasma's job view client libraries,
  which the player does not use either (it talks `org.kde.kuiserver` over D-Bus).
- `org.gnome.Platform//50` with `org.gnome.Sdk//50`.
  Built on the same freedesktop runtime and adds GTK,
  GStreamer and GVFS,
  none of which the player links.

`org.freedesktop.Platform//26.08` is the matching runtime:
it is the base the other two inherit,
carries the PipeWire client library the Rust crate binds to,
and adds no toolkit the app does not use.
Whether `org.freedesktop.Sdk//26.08` has libpipewire headers and `clang` for `libspa-sys`,
and whether the runtime's `ffmpeg` decodes the app's HE-AAC fallback files,
is `Trial T10`.

### What else Flathub's own rules say that touches this player

- "Applications that rely on host components or complicated post installation
  setups for core functionality will not be accepted."
  (Requirements,
  section "Host-dependent applications").
  A player that needs the host's `zenity` or `xdg-open` is covered because
  both exist in the runtime (`flatpak-xdg-utils` and `zenity` in the platform stack);
  a player that needed the host's `ffmpeg` would not be.
- The linter rejects a talk name starting with `org.freedesktop.portal.*`
  because portals are already allowed (`finish-args-portal-talk-name`).
- `--talk-name=org.freedesktop.Secrets` is rejected
  (`finish-args-incorrect-secret-service-talk-name`);
  the correct spelling is `org.freedesktop.secrets`.
- The package's third-party notices and `about.toml`
  (`package/music-player/desktop-app/about.toml`) are for the host release;
  the Flatpak's `/app/share/licenses/<id>` must contain each module's licence files (Requirements,
  section "Installing license files").

## AppArmor and SELinux

What Flatpak itself ships:

- Flatpak relies on namespaces and seccomp rather than on a MAC label
  (Simon McVittie's Flatpak introduction,
  "Does not require LSMs (AppArmor,
  SELinux)",
  and the 2022 LWN article by the same author:
  "Flatpak's mount namespace in a specific way,
  with a file `/.flatpak-info`").
- The Flatpak tree ships one SELinux policy module,
  `selinux/flatpak.te`,
  and it only defines the system helper's domain (`flatpak_helper_t`),
  ending in `unconfined_domain(flatpak_helper_t)`.
  There is no per-app SELinux label:
  `common/flatpak-dir.c:476-479` marks `AssumedAppArmorLabel` as "Intentionally not exported",
  and I found no AppArmor profile for apps in the Flatpak source tree.
- Seccomp setup and the socket-family allowlist are in `common/flatpak-run.c:1988-2109`.

What that means for D153's "compatible with AppArmor and SELinux":

- On an SELinux host,
  the Flatpak app runs in the user's SELinux domain
  (`unconfined_u:unconfined_r:unconfiled_t` for an unconfined user),
  as any host process the user starts does.
  The portal processes (xdg-desktop-portal,
  the document and permission stores) and the Flatpak helper run in their own domains and must be allowed to
  exchange the file descriptors and sockets they already use for every Flatpak app.
  The player itself introduces no SELinux label,
  type transition or socket family of its own;
  its PipeWire,
  Wayland,
  D-Bus and FUSE use is the same as any other app's.
  A confined user account (`staff_u`) is a different matter:
  a third-party draft policy (secureblue PR #1219) reports that Flatpak does not
  run under SELinux confined users without extra policy,
  which is outside what the player can fix.
- On an AppArmor host,
  bubblewrap may be confined by the distribution's `bwrap` profile,
  and Ubuntu restricts unprivileged user namespaces with AppArmor;
  the reports around Ubuntu 24.04 and 26.04 show Flatpak failing with "bwrap:
  setting up uid map:
  Permission denied" when the host's profile
  or sysctl does not allow it
  (Zorin forum thread on CIS-hardened Ubuntu 24.04,
  Launchpad bug 2079983 on the `bwrap` profile interacting with Flatpak).
  This is a host-policy precondition for every Flatpak app,
  not something the player's manifest changes.
- The player's own AppArmor/SELinux exposure inside the sandbox is therefore:
  no profile of its own,
  the user's domain,
  the Flatpak seccomp filter,
  and the portals' mediation.
  The thing to verify on real hosts is `Trial T15`:
  run the built Flatpak under an AppArmor-enforcing host and an SELinux-enforcing
  host and check that the portal calls (file chooser,
  notifications,
  realtime) and the music folder access work,
  and that no denial appears in the audit log.
- Because D153 says new calls to the system are checked against both before they are built,
  the rule this record proposes is:
  a new call is acceptable if it goes through an existing portal or through the app's own sandboxed resources;
  a new talk name,
  filesystem path,
  device,
  or direct system-bus service adds a sandbox surface that AppArmor and SELinux
  hosts must already have allowed for that service.

## What stops working inside Flatpak today, without code change

- The direct Secret Service call:
  the keyring answers `Unreachable`,
  and the app shows the broken-keystore notice and no measured levels.
  Playing and measuring still work through the private cache path.
- Plasma job view and direct `org.freedesktop.Notifications`:
  the analysis runs without an indicator,
  and the folder-write and unplayable-file reports are not shown.
  The persistent "No sound output" state stays in the window
  (`src/ui_notices.rs:42-48` and D148),
  which stands.
- The decode thread priority request:
  stays at normal priority.
- PipeWire:
  no native socket,
  so no sound output;
  the player shows the "No sound output" message and advice to start PipeWire.
- `xdg-user-dir MUSIC` and the `~/Music` fallback:
  nothing found unless `--filesystem=xdg-music` or `home`,
  so no library opens on first run.
- `zenity` as a fallback chooser:
  opens a dialog that cannot see host folders,
  so only the portal chooser works.
- `xdg-open` on a folder outside a grant:
  the file manager does not open,
  and the failure is not reported because the exit code is not checked.
- The trash:
  the track goes to the private trash,
  not the desktop's;
  through a portal folder the move is a copy and delete.
- The clipboard on a native Wayland session:
  with the old `arboard` data-control path it failed because the sandbox compositor refuses that protocol;
  the window's own `wl_data_device` clipboard now works without X11 permission.
- The device-facts branch of the folder-write notice:
  sees FUSE for a document-portal folder,
  so the specific drive situations are lost there.
- File watching on a document-portal folder:
  external changes are seen only on rescan (`Trial T8`).

Everything else works without a manifest permission or through the portal:
the peak cache in the private config directory,
the session restore inside the sandbox,
the window and renderer,
the desktop portal's Settings interface for the accent colour
(`src/ui_theme.rs` / `color_scheme.rs` through the portal),
the analysis files and the track decoding through Symphonia and libopus
(bundled by Cargo),
and FFmpeg when the runtime carries it (`Trial T10`).

## What has to change

In the player:

- Choose an application ID without a dash in the domain portion and that Flathub can verify;
  use it for `FLATPAK_ID`,
  the desktop entry name,
  the icon name,
  the WM class/app_id hook,
  and the Secret portal's per-app key.
- Add an AppStream MetaInfo file,
  a desktop entry named after the ID,
  an icon named after the ID,
  screenshots,
  a homepage URL,
  an OARS rating
  and a releases entry.
- Switch the decode-thread priority call to `org.freedesktop.portal.Realtime`
  (with the direct `org.freedesktop.RealtimeKit1` call kept for non-Flatpak Linux),
  because the portal needs no permission and maps the PID namespace.
- Decide the notification path:
  portal `org.freedesktop.portal.Notification` for everything,
  with the progress shown in title and body,
  or direct `org.freedesktop.Notifications`
  plus `org.kde.kuiserver` under `--talk-name`,
  which keeps the bar and the sound/urgency hints.
- Decide the keyring path:
  the Secret portal with a KDF from its per-app secret,
  or `--talk-name=org.freedesktop.secrets`.
- Enable `trash`'s `portal` feature for trash and restore,
  or accept the private trash and document it;
  the portal feature loses symlink leaves.
- Make "Show in file manager" report a non-zero exit from `xdg-open`,
  and open the portal-resolved host folder when the track sits in a document
  grant (the portal's `OpenFile` resolves it,
  but from a path outside a grant the call fails).
- Read the granted folders for the Permissions page from the document mount
  (`/run/flatpak/doc`) and use `GetHostPaths` for display;
  read the static context from `/.flatpak-info`;
  accept that the notification and realtime permissions can be shown only as the result of the portal's call.
- Make a Permissions page action that cannot change the permission from inside
  the sandbox open the documented way to change it rather than appear to do it.
- Install the desktop entry,
  icon,
  MetaInfo,
  and licence files under `/app/share/...` in the Flatpak module,
  and install the FFmpeg-less build
  if the runtime already provides `/usr/bin/ffmpeg`.

In the manifest (a new file beside the package's other packaging,
not built here):

- runtime `org.freedesktop.Platform//26.08`,
  SDK `org.freedesktop.Sdk//26.08`,
  `sdk-extensions: org.freedesktop.Sdk.Extension.rust-stable`,
  plus whatever builds `libpipewire` headers (`Trial T10`).
- `finish-args` matching the chosen answers,
  for example:
  `--socket=wayland`,
  `--device=dri` for the femtovg renderer if it uses GL,
  `--socket=pulseaudio` and `--filesystem=xdg-run/pipewire-0`,
  and the chosen music-folder permission
  (`--filesystem=xdg-music` under ranking option 1),
  plus the chosen talk names.
- Cargo sources from `Cargo.lock` through `flatpak-cargo-generator.py`,
  the repository workspace as one or more modules with its path dependencies,
  and the vendored Slint licence text only if a notice is required inside the image.

## Questions only the owner can answer

- Which application ID,
  and in which verification class:
  `io.github.Aquaticats.music-player` (code-hosting ID,
  needs the repository to exist under that owner),
  a domain the project controls
  (for example `dev.monochromatic.musicplayer` if the owner controls it),
  or another?
  This choice is one-way:
  Flathub renames are accepted only conservatively
  (Requirements,
  section "Renaming Flatpak ID").
- Notifications:
  portal only (no progress bar,
  permission page aware),
  or `--talk-name=org.freedesktop.Notifications` and `--talk-name=org.kde.kuiserver` (unchanged D107 bar and sound)?
- Keyring:
  Secret portal with a derivation from the portal's per-app secret
  (breaks the shared secret with a host installation and Android's format?),
  or `--talk-name=org.freedesktop.secrets` (keeps the format,
  asks for the whole Secret Service)?
- Music folder:
  ranking option 1 (`--filesystem=xdg-music` plus the portal chooser for other folders),
  or option 2 (portal chooser only)?
- Trash:
  adopt the crate's portal feature and drop symlink-leaf support,
  or keep the freedesktop trash and document that Flatpak moves tracks to the app's private trash?
- Clipboard:
  settled by the owner's 2026-12-31 decision (`doc/decision/no-x11.md`):
  copying uses the window's own `wl_data_device` clipboard and asks for no X11 permission.
- Permissions page:
  what should a press do where the app cannot open an editor
  or run `flatpak` from inside its sandbox:
  show commands,
  open a documentation URL,
  or open a settings app when one is present?
- Is the host installation's session and measured cache to be migrated into
  the Flatpak's private config directory on first run,
  or does the Flatpak installation start fresh?
- Flathub submission under the AI policy:
  the manifest must not be AI-generated,
  and the submission pull request must be opened by a person.
  Who authors the manifest and who submits it?

## Tried in GNOME and Plasma sessions on Wayland

On 2026-12-24 the Flatpak of the task `build.flatpak` was used in GNOME 49 and Plasma 6.7.6 on Fedora 43:
[what was seen](../audit/music-player-desktop-as-a-flatpak-in-gnome-and-plasma-on-wayland-2026-12-24.md).
Of the trials in "Trials still owed",
this answers `Trial T11` for the manifest's `--socket=x11` only:
"copy file name" reaches another program in both sessions.
The player offered no MPRIS service then.
On 2026-12-25 media keys,
the panels and an ejected drive were tried
([the same page](../audit/music-player-desktop-as-a-flatpak-in-gnome-and-plasma-on-wayland-2026-12-24.md#media-keys-and-drives-tried-on-2026-12-25)).

## Trials still owed

Each line states the steps;
none was run for this record,
because this study installs nothing and starts no guest.

- `Trial T3`:
  build a sandbox-free mock of the portal or run the Flatpak on Plasma 6.x and on GNOME,
  post a notification through `org.freedesktop.portal.Notification` with title,
  body and two buttons,
  send `RemoveNotification` with the same id,
  and read the portal's `ActionInvoked` signal;
  record which of the button labels,
  body markup,
  icon and replacement the desktop rendered.
- `Trial T4`:
  build the Flatpak with `--filesystem=xdg-run/pipewire-0`
  and `--socket=pulseaudio`,
  play a track,
  and run `flatpak run --command=sh` with `pw-cli info 0` inside the sandbox;
  record whether the stream reaches the default sink and what `pipewire.access.effective` the host reports.
- `Trial T5`:
  inside the Flatpak sandbox run `which zenity xdg-open xdg-user-dir ffmpeg`,
  and check `/run/flatpak/doc` exists.
- `Trial T6`:
  in the Flatpak,
  run "Show in file manager" on a track inside a portal grant and on a track outside every grant;
  record `xdg-open`'s exit status and what the desktop opened.
- `Trial T7`:
  inside the Flatpak with a bind-mounted read-only btrfs subvolume as the folder,
  make the cache write fail and read `/proc/self/mountinfo`;
  record the filesystem name,
  the mount options,
  `/sys/dev/block/<major>:<minor>/ro` and which situation the notice chose.
- `Trial T8`:
  grant a folder through the portal,
  keep the player open,
  change a file in the folder from the host (and through a sync service),
  and record whether `notify` emits an event,
  whether a rescan runs,
  and
  after how long the list changed.
- `Trial T9`:
  grant a tree with a million small files through the portal,
  measure launch scan,
  watch registration and cache write on the FUSE path
  and on the same tree bind-mounted,
  with the host's load reported and alternating runs of the two arms as the project rule requires.
- `Trial T10`:
  inspect the built Flatpak:
  `flatpak run --command=sh` for `/usr/bin/ffmpeg -decoders | grep aac`,
  `pkg-config --cflags libpipewire-0.3` in the SDK,
  and decode one HE-AAC file with each.
- `Trial T11`:
  on this host's Wayland Plasma and on a GNOME Wayland session,
  with `--socket=wayland --socket=fallback-x11`,
  run the clipboard copy and record `arboard`'s warning and the result;
  then repeat with `--socket=x11`.
- `Trial T12`:
  create a grant on an ext4 and on a vfat USB drive,
  reboot,
  remount at the same and at a different mount point,
  and check whether `/run/flatpak/doc/<old-id>` still opens the folder.
- `Trial T13`:
  mount an rclone or gvfs location on the host,
  open the Flatpak's file chooser,
  choose the folder,
  and record what path the portal returns
  and whether write,
  lock and rename work.
- `Trial T14`:
  on this host,
  open Plasma System Settings and record the exact page,
  its name,
  and which of the player's static and portal permissions it shows and can switch off.
- `Trial T15`:
  build the Flatpak,
  run it once on an AppArmor-enforcing host
  and once on an SELinux-enforcing host,
  exercise the chooser,
  notification
  and realtime calls,
  and read the audit log for denials.

## Trial of lent songs (2026-12-25)

**Written by Claude**,
unapproved and non-final.
Run on a rented Ubuntu 24.04 guest
(Flatpak 1.14.6,
`xdg-desktop-portal` 1.18.4,
private `dbus-run-session`,
Xvfb with `SLINT_BACKEND=software`) with the Flatpak built from commit `9e4152410fc`.
The player's log was the proof in every case.

- One song below `~/Music` opened its own folder.
  A lent song outside opened as "Opened songs" with one row.
  Two lent songs of different folders opened as "Opened songs" with two rows.
  A folder below `~/Music` beside a lent song opened as "Opened songs" with only the lent song.
- A second start with a lent song handed it to the running player;
  the first player logged `the running player took songs from a later start has_activation_token=false files=1`,
  then played `outside-three.flac` from the lent path.
- The first player owned `dev.monochromatic.musicplayer` on the private session bus
  (`this start holds the name and serves later opens`),
  with no bus permission in the manifest.
- After the document portal was killed and its mount remounted
  while a lent song was open (playing,
  then paused),
  the player wrote no line about the song and its `ui_state` kept the same row.
- `Show in file manager` for a lent song was tried.
  In the Flatpak,
  `xdg-open` (from `flatpak-xdg-utils` in the runtime)
  called `org.freedesktop.portal.OpenURI.OpenFile` with the lent folder fd;
  the player uses `xdg-open` on the parent folder (`src/ui_files.rs:144-148`).
  Calling `OpenURI.OpenDirectory` directly from inside the sandbox
  with an fd to `/run/user/1000/doc/<id>` made the stand-in `org.freedesktop.FileManager1`
  receive `ShowItems(['file:///run/user/1000/doc/<id>'], '')`,
  the portal path rather than the host folder.
  Upstream 1.21 resolves the document path to the host path
  (`desktop-portal/open-uri.c:673-675` and `:714-738`,
  `desktop-portal/xdp-documents.c:476-508`);
  portal 1.18.4 did not.
  The lent-song menu keeps the entry out,
  as the plan says,
  until a portal shows the host folder.
