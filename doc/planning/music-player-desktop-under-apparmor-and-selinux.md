# What AppArmor and SELinux stop the desktop music player from doing

Status:
unapproved and non-final,
written 2026-12-23 at worktree commit `92f6bebb64b`
on branch `docs/music-player-desktop-what-apparmor-and-selinux-stop`.
It answers D153,
"the desktop player is to ship as a Flatpak too,
and to work under AppArmor and SELinux",
which this branch does not carry yet because it is 461 commits behind `main`:
on `main` D153 stands in `package/music-player/design/decisions.md` beside D152,
D151,
D148,
D131,
D123 and D107.
Flatpak's own sandbox permissions are the subject of the sibling document and are not repeated here.
No guest was started,
no policy was loaded,
nothing was installed,
and no program was run for this writing:
claims taken from a policy text or another record's measurement are marked **Trial**,
with the steps that would settle them.

## What was read

- The desktop player's Linux code in `package/music-player/desktop-app/src` at this commit.
- D107,
  D123,
  D131,
  D148,
  D151,
  D152 and D153 in `package/music-player/design/decisions.md` on `main`.
- The repository's AppArmor,
  SELinux and `mvm` records in `doc/troubleshooting/`,
  and `package/mvm/cli/README.md` with `package/mvm/cli/src/registry.ts`.
- `package/music-player/desktop-e2e/README.md`.
- Distribution documentation and the current `apparmor.d` and `selinux-policy` sources,
  cited by reference link where they are web pages.

## Which policy applies to an install

### Plain install

The built artifact is one executable named `music-player` (`package/music-player/desktop-app/Cargo.toml:22-24`).
This branch ships only `share/applications/monochromatic.music-player.desktop`,
whose `Exec=music-player %F` names no install path,
so a plain install may sit in a home build folder,
in `/usr/bin`,
in `/opt`,
or in an AppImage added later.

AppArmor attaches a profile by path or xattr when a program is executed,
and a task whose path matches no profile stays unconfined
([`apparmor.d(5)`][aa-man]:
"Exec Attachment Conditional" and "Flags").
The unconfined parent's exec rule is `pix /**`,
"meaning use the best matching profile,
and if there isn't one fallback and inherit being unconfined"
([John Johansen on the AppArmor list][aa-unconfined-parent]).
None of the default profile sets names this player:
the `apparmor.d` collection at commit `5c34009a6ea104831c9a91a578f9255dbb289fe2` carries profiles for `ffmpeg`,
`ffprobe`,
`mpd`,
`mpv`,
`vlc` and `wl-copy` in [its tree][apparmor-d-tree],
and no profile whose name or path matches `music-player`.
Ubuntu has AppArmor installed and loaded by default
([Ubuntu AppArmor documentation][ubuntu-aa]),
Debian has enabled it by default since Debian 10
([Debian AppArmor progress page][debian-aa]),
and openSUSE Leap runs it by default on every installation
([openSUSE AppArmor start chapter][opensuse-aa]);
their profiles come from distro packages,
and this branch ships no package or profile for this player.
CachyOS as this workstation runs it enforces the `apparmor.d` collection with `default enforce`,
`include default`,
`reload yes` and `fsp no`
(`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md:452-457`).
Install location changes none of this,
because no profile attachment matches a home,
`/usr/bin`,
`/opt` or AppImage path.
Ubuntu 24.04 adds one gate for unconfined tasks:
`kernel.apparmor_restrict_unprivileged_userns=1` restricts creation of an unprivileged user namespace
([Ubuntu 24.04 release notes][ubuntu-userns]),
and the player never creates one:
`rg` finds no `unshare`,
`CLONE_NEW`,
`PROT_EXEC` or `mprotect` in `package/music-player/desktop-app/src`.
**Trial**:
`cat /proc/<player pid>/attr/current` on each of the four distributions
would show `unconfined` for the running player.

On SELinux,
exec chooses a domain through policy transition rules
([SELinux Notebook, "Process"][selinux-notebook]).
A file under `/usr/bin` carries `bin_t`,
one under `/opt` carries `usr_t`,
and a home build carries `user_home_t`;
the targeted policy transitions none of these to a confined application domain
unless a rule names the executable,
as it does for `/usr/bin/mplayer`,
`/usr/bin/vlc` and `/usr/bin/xine` through `mplayer_exec_t`
([`mplayer.fc`][mplayer-fc]).
The player therefore runs in its caller's domain.
Fedora's default mapping puts every Linux user,
administrators included,
in the `unconfined_u` SELinux user
([RHEL Using SELinux, "Confined and Unconfined Users"][rhel-users]),
whose login domain is `unconfined_t`.
"Unconfined processes ... fall back to using DAC rules exclusively"
([RHEL "Unconfined Processes"][rhel-unconfined]).
So a plain install in a default Fedora or openSUSE SELinux session
is stopped by SELinux on none of the operations it performs itself.

If an owner maps the login to a confined SELinux user such as `user_u` or `staff_u`,
the rules of that user's domain apply instead
([RHEL Using SELinux][rhel-users]),
and the player would then meet the same confinement as any other user program;
no record in this repository shows a desktop music player under a confined user.

### Flatpak install

Under a Flatpak,
the application runs inside a bubblewrap sandbox
(`bwrap` sets up the mount and user namespaces;
[John Johansen on the AppArmor list][aa-unconfined-parent] notes "flatpak uses bubblewrap").
On Ubuntu 24.04 the user-namespace restriction stops `bwrap` unless a profile grants `userns,`,
and Ubuntu cannot ship an unconfined `bwrap` profile because that would bypass the restriction;
an alternative profile ships disabled in `apparmor-profiles`
([Launchpad comment on the bwrap profile][ubuntu-bwrap]).
Which profile a Flatpak-launched binary finally runs under therefore depends on the host's `bwrap` policy,
not on the player;
D153's Flatpak manifest does not exist on this branch yet.

Under SELinux on stock Fedora,
Flatpak applications run in the user's domain:
"the apps ... launched by the user would also be unconfined"
([Fedora Discussion, "Flatpak ... run without SELinux confinement"][fedora-flatpak-unconfined]),
and the policy module shipped by Flatpak confines only the system helper,
with an `unconfined_domain(flatpak_helper_t)` call
([Flatpak commit adding its SELinux module][flatpak-selinux]).
`flatpak_t` as an application domain exists only in distributions that add it,
and its authors state `flatpak_t` "is currently only set up to run under an unconfined user"
([secureblue PR 2776][secureblue-flatpak-t]);
on Fedora 45 under `staff_u`,
Flatpak apps fail to launch without an extra bubblewrap module
([Fedora Discussion, "SELinux Confined Users on Fedora 45"][fedora-confined-flatpak]).
So a Flatpak install adds neither AppArmor nor SELinux confinement to the player on the defaults described here,
apart from the Ubuntu `bwrap` profile.

**Trial**:
run a Flatpak launch on Fedora 43 and on Ubuntu 24.04,
after `aa-status` and `getenforce`;
`ps -o pid,label,comm -p <player pid>` for SELinux
and `cat /proc/<player pid>/attr/current` for AppArmor
would record the actual domain or profile name.

## What an unconfined program is still stopped by

Under AppArmor an unconfined task is stopped by nothing in its own work,
except the Ubuntu 24.04 user-namespace gate described under "Plain install",
which refuses `unshare(CLONE_NEWUSER)` and makes opening `/proc/self/setgroups` for write answer `EACCES`.
Source:
`doc/troubleshooting/ubuntu-apparmor-userns-restriction-refuses-the-zfs-account-companion.md:21`.
Every program it executes can still be confined by a profile attached to that program's path at exec time,
which is how a helper meets AppArmor while the player does not.

Under SELinux an `unconfined_t` task falls back to DAC rules,
but these checks remain:
executable and writable memory checks still run in unconfined domains,
with `execmem` allowed unless the `deny_execmem` tunable is on,
and `execheap` and `execstack` behind the `selinuxuser_execheap` and `selinuxuser_execstack` booleans
([`unconfined.if` lines 43 to 55][selinux-unconfined-if]);
MCS and MLS ranges still apply;
and any executed helper that has a domain transition enters that confined domain.
The player makes no executable mapping,
so the memory checks do not touch it.

One SELinux denial reaches a plain install only when it is run as a **system** service,
not from the desktop session:
the system manager (`init_t`) may not execute files labelled `data_home_t` or `container_file_t`,
and a transient unit naming such a file fails with `status=203/EXEC`
(`doc/troubleshooting/selinux-denies-system-service-exec-of-home-files.md:3-20`).

## What the player reaches for

Each entry names the call,
the call site,
what a default policy can deny,
the error the player gets,
and what it does with the error.
"Default policy" means the plain install's policy described under "Which policy applies to an install".

### Secret service

The encrypted peak cache opens `org.freedesktop.secrets` on the session bus through `zbus`
(`package/music-player/desktop-app/src/peakcache_keystore/linux_secret_service.rs:30,63`).
A plain install runs unconfined under both LSMs,
so no policy denies the connection,
and the daemon's own policy is what governs the service.
Should a profile for the player omit the session-bus rule,
the connect or call fails and `load_quiet` answers `KeystoreAnswer::Unreachable` or `NeedsYou`
(`linux_secret_service.rs:89-126,180-191`);
the window then shows a keystore notice from `keystore_notices.rs:1-12`,
and playback keeps working.
A Flatpak that refuses the session bus name maps the same way;
that ground belongs to the sibling document.

### Notifications and the Plasma job list

The true-peak analysis indicator tries Plasma's `org.kde.kuiserver` first
and the freedesktop notification service second,
both over the session bus
(`package/music-player/desktop-app/src/analysis_notification_wire.rs:69,104,116`,
connection at `analysis_notification.rs:139-140`).
A plain install has no policy rule against it.
Under a confined profile without the matching `dbus` rule the call fails,
and the worker logs one warning and drops the indicator for the rest of the run while analysis continues
(`analysis_notification_worker.rs:299-305`).
Folder write notices and "Cannot play a file" notices use the same session-bus notification service
(`unplayable_notification_logic.rs:24-28`,
`folder_write_notification.rs`);
a refused bus call leaves only a log line and no in-app message,
which is D148's recorded design.

### RealtimeKit

The decoder thread asks the system bus service `org.freedesktop.RealtimeKit1` to set nice level `-10`
(`package/music-player/desktop-app/src/thread_priority.rs:29,69,88-95`).
A plain install is allowed by both LSMs.
A confined profile without a system-bus rule,
or rtkit's own policy refusing the call,
leaves the thread at normal priority;
decoding still runs.
No denial was observed or tried here.

### PipeWire

Linux output opens PipeWire first and falls back to ALSA only when the build carries the `alsa-fallback` feature
(`package/music-player/desktop-app/src/output_linux.rs:1-5,29-35`).
The PipeWire socket is `$XDG_RUNTIME_DIR/pipewire-0`
([PipeWire daemon documentation][pipewire-daemon]),
which a plain install reaches through DAC and an unconfined LSM domain.
Under a confined profile that omits the runtime socket,
the PipeWire connect fails;
a default build has no ALSA fallback,
and the window shows
"No sound output is available,
so nothing will be heard.
Start a sound server such as PipeWire,
or set up an ALSA sound card,
then restart the player."
(`ui_notices.rs:48`).

### Folder chooser

The chooser probes `PATH` for `zenity` and the session bus for `org.freedesktop.portal.Desktop`
(`package/music-player/desktop-app/src/folder_chooser.rs:190-202`,
constants at `dialog_backend.rs:35,136,209`).
The portal path goes through `rfd`'s folder dialog (`folder_chooser.rs:234`),
and the program path runs `zenity --no-markup --file-selection --directory` (`folder_chooser.rs:313-322`).
Neither `zenity` nor `xdg-open` has a profile in the `apparmor.d` collection at the checked commit,
and under SELinux neither has a domain in the policy's contrib tree.
A plain install is therefore not denied here.
At the player's own boundary the chooser can be absent for DAC or packaging reasons,
and the player already says so:
`NO_DIALOG_MESSAGE` reads
"This computer has no folder chooser for the player to open.
Install zenity,
or start the player with a folder:
music-player /path/to/music"
(`dialog_backend.rs:56`).
`zenity` exits 1 both on cancel and on failure to open a window (`folder_chooser.rs:130`),
so a policy denial aimed at `zenity` would be reported like a cancel;
no record shows such a profile.

### Opening files and links

"Show in file manager" spawns `xdg-open` with the parent folder
(`package/music-player/desktop-app/src/ui_files.rs:107,140`);
the folder write notification's help action runs `xdg-open` on the help URL and logs its exit or spawn error
(`folder_write_notification.rs:170-196`).
Under both plain policies `xdg-open` is unconfined,
and a failure to spawn becomes `FileActionError::Spawn` shown on screen by `ui_menu.rs:270-281`,
while the help action only logs a warning.
The Slint backend also reads the OS font scale from the settings portal asynchronously
and keeps its fallback until the portal answers
(`ui_font_scale.rs:15-17`),
so a missing portal costs the font setting,
not the window.

### Music folder discovery

The first music folder is found from `XDG_MUSIC_DIR`,
`user-dirs.dirs`,
the `xdg-user-dir MUSIC` command,
then `~/Music`
(`package/music-player/desktop-app/src/main_startup_helpers.rs:62-108`,
`default_library.rs:6-13`).
`xdg-user-dir` has no profile or SELinux domain,
so a plain install is not denied.
If it cannot run,
the fallback is silent and `~/Music` is used (`default_library.rs:40`).

### Trash

"Move to trash" calls the `trash` crate 5.4.1 (`package/music-player/desktop-app/Cargo.toml:134`),
built with its default `freedesktop` feature:
`trash::delete` moves the file,
`trash::os_limited::list` and `restore_all` serve Undo
(`ui_files.rs:184,326,351`).
The freedesktop backend reads `/proc/mounts`,
or `/etc/mtab` when that fails
(`trash-5.4.1/src/freedesktop.rs:800-807`),
and writes the home trash under `$XDG_DATA_HOME` or `~/.local/share/Trash`
(`trash-5.4.1/src/freedesktop.rs:724-736`),
whose files sit under `data_home_t` on Fedora,
which is the label of everything under `~/.local/share`
(`doc/troubleshooting/selinux-denies-system-service-exec-of-home-files.md:9-10`).
A plain install reaches all of that.
A failure comes back as `FileActionError::Trash` or `FileActionError::Restore`,
shown by `ui_menu.rs:438-444`,
and the file stays where it was.

### Mount table and device flags

To name why a write failed,
the player reads `/proc/self/mountinfo`
(`package/music-player/desktop-app/src/folder_write_failure_facts.rs:488`)
and `/sys/dev/block/<major>:<minor>/<name>`
(`folder_write_failure_facts.rs:533-540`).
A plain install reads both.
A profile or module for the player itself would have to allow `mountinfo`
and `/sys/dev/block` with their symlink targets;
on a read failure the fact arrives as `None`,
and the decision falls through to `FolderWriteFailureSituation::AnythingElse`
(`folder_write_failure.rs:514-526`),
whose text prefixes the system's own reason (`folder_write_failure.rs:145-147,253`).
A refused write from another account's folder is recognized earlier as `AnotherAccountsFolder`
(`folder_write_failure.rs:514-521`).

### File watching

Recursive watching uses `notify`'s inotify watcher on Linux
(`package/music-player/desktop-app/src/watch.rs:62-64,157,577`).
Neither default policy has a rule against inotify for an unconfined task,
and AppArmor has no inotify permission class in `apparmor.d(5)`.
A confined profile would still need directory read access for the initial scan,
and a watch overflow refreshes the library rather than stopping it.

### The hidden folder in the music folder

The cache lives in `.monochromatic-music-player` inside the opened music folder
(`package/music-player/desktop-app/src/music_folder_cache.rs:117`),
created with `create_dir_all` when the writer number is held (`music_folder_cache.rs:974-977`),
written through `OpenOptions` and a temporary name renamed into place
(`music_folder_library_service/desktop_cache_folder.rs:114,177-233`).
Atomic replacement of small files writes `<name>.tmp` beside the target and renames it
(`session_file_replacement.rs:37-44,54-71`).
DAC governs this for a plain install,
and neither LSM adds a rule for the unconfined player.

### Config and caches

The config directory comes from `directories::ProjectDirs` under the XDG config home
(`package/music-player/desktop-app/src/identity.rs:147-161`),
holding `session.json`,
`folder-write-notices.json` and `unplayable-notices.json`
(`session.rs:441`,
`folder_write_notification_history.rs:65-67`,
`unplayable_notification_tests.rs:416`);
the private peak cache sits under `config_dir/peak-cache/`
(`peakcache.rs:6`).
On Fedora these sit under the user's home directories,
which a plain install reaches by DAC,
and neither LSM stops the cached reads or the temporary-file renames.

### FFmpeg decoder

For HE-AAC in an MP4 container that the native decoder calls unsupported,
the player looks for `ffmpeg` on `PATH`,
passes the absolute track path as `-i`,
pipes PCM out of stdout,
and discards stderr
(`package/music-player/desktop-app/src/decode_he_aac.rs:71-102,107-134,158-176`).

This is where a default policy stops a plain install.
On the workstation's `apparmor.d` collection,
`ffmpeg` has a profile installed at `/etc/apparmor.d/ffmpeg` that allows
`owner @{user_music_dirs}/** rw,`
`owner @{user_videos_dirs}/** rw,`
and temporary-file patterns
(`doc/troubleshooting/apparmor-ffmpeg-profiles-cannot-use-files-of-the-repository.md:31-41`).
The same record observed `ffmpeg` 9.1 printing `Error opening input: Permission denied`
for a file outside those folders (lines 12 to 18 of that record).
The player's FFmpeg child inherits that profile whatever the player's own confinement is,
because an unconfined parent's exec uses the best matching profile for the executed program
([John Johansen][aa-unconfined-parent]).
Any HE-AAC track in a folder that is not the XDG music or videos folder,
such as a mounted share,
a removable drive,
`~/Plain`,
or any folder passed on the command line,
is refused to `ffmpeg`.
The child then fails and writes no PCM,
the probe in `Input::start` fails,
`Candidate::open` logs one warning and returns the error
(`decode_he_aac.rs:86-96`),
and the caller reports the path as failed (`decode.rs:676`).
On screen the row gets the second line "Can't be played"
(`ui_screen_rows.rs:165-175`),
a desktop notification titled "Cannot play a file" is attempted
(`unplayable_notification_logic.rs:24-28`),
and because stderr is null,
no reason is shown or logged.
The same refusal on Ubuntu or openSUSE requires `ffmpeg` to carry a distro profile;
the checked distro pages do not say which programs they profile,
so the claim for those distros is **trial** only.

**Trial**:
on a CachyOS session with the `apparmor.d` collection,
copy an HE-AAC `.m4a` into `/var/tmp` or a folder outside `@{user_music_dirs}` and open it in the player,
then repeat with the file inside `~/Music`;
`journalctl -k | rg 'apparmor="DENIED".*profile="ffmpeg"'` should show the first denied and the second allowed,
and the first row should read "Can't be played".

### Clipboard

"Copy filename" uses `arboard::Clipboard` (`package/music-player/desktop-app/src/ui_files.rs:163`).
The dependency is built with `wayland-data-control`
(`package/music-player/desktop-app/Cargo.toml:163-167`),
so arboard 3.7.0 speaks the Wayland data-control protocol in process through `wl-clipboard-rs`
(`arboard-3.7.0/src/platform/linux/wayland.rs:6-9`)
and does not spawn `wl-copy`.
The `apparmor.d` collection's `wl-copy` profile therefore does not apply here.
A failure is `FileActionError::Clipboard`,
shown on screen by `ui_menu.rs:276-280`.

## Removable and network drives, shared folders and labels

The player itself reads and writes whatever DAC lets the desktop user reach:
a removable drive mounted under `/run/media`,
an NFS or CIFS mount,
a Samba share,
or a container volume.
Under AppArmor the player is unconfined and nothing in its own file calls is denied.
The one path that breaks is the FFmpeg child described under "FFmpeg decoder":
the `ffmpeg` profile's allowed folders are the XDG music and videos folders and temporary patterns
(`doc/troubleshooting/apparmor-ffmpeg-profiles-cannot-use-files-of-the-repository.md:31-41`),
so tracks on those drives fail to decode when HE-AAC reaches FFmpeg.
The collection also uses strict user-file abstractions elsewhere:
`user-read-strict` grants only `owner @{HOME}/[^.]* rk,` plus the XDG user folders,
which denied `pdfunite` files under `~/Plain` and KeePassXC a key file under `~/Plain`,
and the same collection's enforcement run lists qBittorrent lock files among its denials
(`doc/troubleshooting/apparmor-pdfunite-cannot-read-pdfs-outside-the-xdg-user-folders.md:30-48`,
`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`).
Those denials hit confined helpers,
not the unconfined player.

Under SELinux the labels a share carries are:
`dosfs_t` for vfat,
`iso9660_t` for ISO 9660,
`fusefs_t` for FUSE block filesystems,
`removable_t` as the fallback for removable devices
([`filesystem.te`][selinux-filesystem-te],
[`removable_context(5)`][man-removable],
[mount(8) on removable media context][man-mount]),
`nfs_t` for NFS and NFSv4,
`cifs_t` for CIFS,
`samba_share_t` for files relabelled for Samba
([`samba.te`][selinux-samba-te]),
and `container_file_t` for a directory relabelled by `podman run --volume ...:Z`
(`doc/troubleshooting/selinux-denies-system-service-exec-of-home-files.md:7-20`).
A default `unconfined_t` player reads and writes all of them under the DAC fallback
([RHEL "Unconfined Processes"][rhel-unconfined]).
The hidden folder created in such a folder takes that folder's label:
when a file is created and no `type_transition` rule matches,
"the type component defaults to the type of the parent directory"
([SELinux Notebook, "Files"][selinux-notebook]).
So `.monochromatic-music-player` inside a Samba share is `samba_share_t`,
inside a `:Z` volume is `container_file_t`,
and inside an NFS mount is `nfs_t`.
The player's renames stay inside that one folder and filesystem:
the temporary file is written beside its target and renamed over it
(`session_file_replacement.rs:37-44,65-71`),
and the numbered cache files are renamed inside `.monochromatic-music-player`
(`desktop_cache_folder.rs:187-233`).
No rename crosses a label or a mount,
so nothing needs `relabelto`,
and a cross-filesystem rename the player never issues would have failed with `EXDEV` before SELinux mattered.
The temp file inherits the folder's type on creation,
so source and target of the rename share a label.

**Trial**:
in a Fedora 43 guest,
label one fixture folder `chcon -t samba_share_t` and another `container_file_t`,
open each in the player,
let it write its cache,
and check `ls -Z .monochromatic-music-player` shows the parent's type and that playback,
trash and undo still work.

## Starting other programs and memory rights

AppArmor applies the executed program's own path profile,
so from the unconfined player:
`ffmpeg` enters the `ffmpeg` profile,
while `xdg-open`,
`zenity` and `xdg-user-dir` stay unconfined because no profile attaches to them at the checked commit
([John Johansen][aa-unconfined-parent];
tree paths of the `apparmor.d` collection at `5c34009a6ea104831c9a91a578f9255dbb289fe2`).
The player calls notification and secret-service methods over `zbus` itself,
so distro profiles such as Ubuntu's `/etc/apparmor.d/notify-send`
(`doc/troubleshooting/notify-send-apparmor-refuses-a-private-session-bus.md:17-23`)
do not sit on its path.

Under SELinux an exec from `unconfined_t` stays in `unconfined_t`
unless the executed file's label has a domain transition
([SELinux Notebook, "Process"][selinux-notebook]).
`mplayer_exec_t` is such a label for `/usr/bin/vlc` and `/usr/bin/xine`
([`mplayer.fc`][mplayer-fc]);
among the contrib policy files matching `ffmpeg`,
`mplayer`,
`mpd`,
`vlc`,
`totem`,
`rhythmbox` or `audacious`,
the checked tree has only `mpd` and `mplayer`,
so `ffmpeg`,
`xdg-open`,
`zenity` and `xdg-user-dir` stay in the caller's domain.

AppArmor's `m` permission governs `PROT_EXEC` mappings under a profile,
and SELinux's unconfined memory checks allow `execmem` unless `deny_execmem` is on
([`unconfined.if`][selinux-unconfined-if]).
The player creates no executable mapping and no user namespace,
so neither check fires on it.

## Whether to ship an AppArmor profile or a SELinux module

A profile or module for the player itself would protect the code that parses untrusted media files:
the Rust decoders of `symphonia`,
`opus` and `truepeak-core`,
plus the player's own file and bus handling.
The FFmpeg child already carries AppArmor confinement through the collection's `ffmpeg` profile,
and the checked contrib policy tree carries no `ffmpeg` policy file.

Other players are confined by both projects.
The `apparmor.d` collection carries `mpv`,
`vlc` and `mpd` profiles;
the collection's [`mpv` profile][apparmor-d-mpv] allows `owner @{user_music_dirs}/{,**} rw`
and includes audio,
desktop and graphics abstractions (lines 13 to 46 of that file).
`selinux-policy` carries `mplayer.te`,
which confines `/usr/bin/mplayer`,
`/usr/bin/vlc` and `/usr/bin/xine` in `mplayer_t`
behind an `mplayer_execstack` boolean,
and `mpd.te`,
which confines the MPD daemon in `mpd_t` with booleans for home directories,
CIFS and NFS
([`mplayer.te`][mplayer-te],
[`mpd.te`][mpd-te]).

The options,
with what each costs:

- **Option A:
  ship nothing,
  keep the player unconfined,
  and fix what stops it.**
  Pros:
  nothing new can break a music folder,
  the player already behaves predictably under denied operations,
  and the only observed plain-install stop is the FFmpeg child's profile,
  which can be fixed in the profile or its local override.
  Cons:
  the Rust parsers get no LSM confinement,
  and every future helper profile can surprise the player again.
- **Option B:
  ship an AppArmor profile in the player's own packages.**
  Pros:
  confines the player itself for every user who installs it.
  Cons:
  the profile must first be tested on Ubuntu,
  Debian,
  openSUSE and CachyOS;
  it must allow music folders anywhere the user picks them
  (shares,
  removable mounts,
  home folders outside the XDG set),
  the XDG config and cache,
  the Trash directories,
  the session bus names for secrets,
  notifications and the portal,
  the system bus name for rtkit,
  the PipeWire socket,
  `/proc/self/mountinfo`,
  `/sys/dev/block`,
  and the exec of `ffmpeg`,
  `xdg-open`,
  `zenity` and `xdg-user-dir`.
  Every omitted rule breaks one of the paths listed under "What the player reaches for",
  usually as "Can't be played",
  a missing folder,
  or a generic write failure,
  which is the damage the repository already recorded for `ffmpeg`,
  `user-read-strict` and qBittorrent
  (`doc/troubleshooting/apparmor-ffmpeg-profiles-cannot-use-files-of-the-repository.md`,
  `doc/troubleshooting/apparmor-pdfunite-cannot-read-pdfs-outside-the-xdg-user-folders.md`,
  `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`).
  It also needs packaging work for every plain install layout,
  and AppImage would need its own attachment.
- **Option C:
  contribute an AppArmor profile to the `apparmor.d` collection.**
  Pros:
  the collection already maintains profiles for `mpv`,
  `vlc` and `mpd`,
  its users on CachyOS,
  openSUSE and Ubuntu get the profile when they install the collection,
  and the same profile can be tested against its abstractions first.
  Cons:
  its strict user abstractions have already hidden non-XDG folders from confined programs,
  so the profile must include every music folder rule and be tested with shares and removable drives;
  no profile for this player stands in the collection at the checked commit,
  so acceptance is not guaranteed;
  and a profile there does nothing for users of Ubuntu's,
  Debian's or openSUSE's default profile sets.
- **Option D:
  contribute a SELinux module to `selinux-policy`.**
  Pros:
  follows `mplayer.te` and `mpd.te`,
  and could give the player's cache folder its own type for confined users.
  Cons:
  default Fedora and openSUSE users run `unconfined_u`,
  so it changes nothing for them;
  Flatpak apps do not run under a domain on stock policy and fail under confined users,
  so the Flatpak install D153 adds gains nothing from it;
  Ubuntu and Debian do not use SELinux;
  and a module narrow enough to mean something needs booleans for home directories,
  NFS,
  CIFS and shares,
  as `mplayer.te` and `mpd.te` carry,
  plus upkeep in the policy tree.

Ranking:
A > C > D > B.
A ranks first because today's one measured plain-install stop is a helper's profile,
not the player,
and A fixes it without adding a new way for a music folder to fail.
C ranks over D because a Flatpak and a plain desktop install both run as an AppArmor-unconfined user
under stock SELinux,
so an AppArmor profile in the collection confines a real user's player
while a SELinux module does not.
D ranks over B because B repeats what C would already maintain upstream while adding packaging,
install-path and AppImage upkeep to this repository,
and the one thing B gives beyond C is coverage on default Ubuntu and openSUSE profile sets,
at the cost of the widest list of allowed paths to keep current.
If the owner wants the player confined on a stock Ubuntu or openSUSE host,
B becomes the only option that does it,
and then its list of allowed paths should start from C's tested profile.

## What a test in this repository would look like

`mvm` offers these fixed Linux images
([`package/mvm/cli/README.md` lines 3192 to 3218](package/mvm/cli/README.md)
and `package/mvm/cli/src/registry.ts`):
`ubuntu` (Ubuntu 24.04 LTS with dev tools),
`ubuntu-plain` (plain Ubuntu 24.04),
`fedora` (Fedora 43 Cloud Base),
and `alpine` (3.23).
There is no Debian,
openSUSE or CachyOS guest template;
`cachyos-plain` exists for the container backend only,
and a custom template name is accepted where an image name is
(`package/mvm/cli/README.md:231,503,1121`).

A Fedora guest runs its QEMU guest agent in `virt_qemu_ga_t`,
so `mvm exec` and `mvm push` cannot execute pushed files or read `/mnt/shared`,
and `getenforce` and `/var/log/audit/audit.log` are refused to the agent
(`package/mvm/cli/src/registry.ts:413`,
`doc/troubleshooting/mvm-fedora-guest-confined-by-selinux.md:3-20,126-184`).
A test therefore starts the player through a mechanism that lands in `unconfined_service_t`,
such as a unit whose `ExecStart` is `/usr/bin/env`,
which the guest record shows transitions to `unconfined_service_t` and can execute pushed files
(`doc/troubleshooting/mvm-fedora-guest-confined-by-selinux.md:375-395`).
That workaround itself is **trial** for this test.

What the test drives:
`package/music-player/desktop-e2e` hosts the release binary in a headless nested Wayland compositor,
presses every shortcut as real key events,
reads the app's own `ui_state` log lines,
screenshots,
files and the nested clipboard,
and prints one `PASS`,
`FAIL` or `SKIP` line per check
(`package/music-player/desktop-e2e/README.md:1-40`).
It needs PipeWire and the nested compositor in the guest,
which the Cloud images do not carry;
building that session is part of the test setup.

The cases worth driving:

- **Ubuntu 24.04 (`--image ubuntu-plain`)**:
  `aa-status` and `cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns`,
  then the plain player opening a folder,
  playing a track,
  writing `.monochromatic-music-player`,
  copying a filename,
  moving to trash and undoing,
  and choosing a folder.
  Expected:
  no AppArmor denial in the kernel log for the player,
  and no user-namespace error because the player creates none.
- **Fedora 43 (`--image fedora`)**:
  `getenforce` as root through the unconfined unit,
  the same flows,
  plus a fixture folder labelled `samba_share_t`,
  `nfs_t` or `container_file_t` with `chcon`,
  and an HE-AAC file in it.
  Expected:
  no AVC denial for `unconfined_t`,
  `ls -Z` shows the cache folder carrying the parent's type,
  and rename and restore work.
- **CachyOS with the `apparmor.d` collection (custom template)**:
  the `ffmpeg` profile installed,
  an HE-AAC track inside and outside `@{user_music_dirs}`.
  Expected:
  the outside track fails with `apparmor="DENIED" profile="ffmpeg"` in the kernel log,
  the inside track plays.
- **Debian and openSUSE**:
  no guest image exists;
  the same checks would need a custom template,
  or a run on a workstation of that distribution.

**Trial**:
every step in this section is a plan;
none was run for this writing.

## What to change in the player

Ranked by how much a user notices the missing or muted cause.

1.  **Show why FFmpeg refused a track.**
    `Input::start` discards FFmpeg's stderr (`decode_he_aac.rs:174-175`),
    so a permission refusal from the `ffmpeg` profile becomes only the generic failure path:
    the row reads "Can't be played" (`ui_screen_rows.rs:165-175`) and the notification says "Cannot play a file"
    (`unplayable_notification_logic.rs:24-28`).
    Capture stderr instead of `Stdio::null()`,
    and when the child exits without audio,
    carry the first error line into the error text the row or the notification uses.
    When that line contains `Permission denied`,
    say that the system refused the decoder access to the file,
    in plain words,
    without naming AppArmor.
2.  **Name a permission refusal when a folder or an entry answers nothing.**
    A saved folder whose `metadata` answers `PermissionDenied` is still treated as "there"
    (`waiting_for_a_folder.rs:283-292`),
    and an entry under the opened folder that answers `PermissionDenied`,
    `NotFound` or `NotADirectory` counts as "nothing is there"
    (`drive_answer.rs:155-157`,
    `folder_listing.rs:234-242,336-342`).
    AppArmor enforce mode returns `EACCES` or `EPERM` to userspace
    ([`apparmor.d(5)` Flags][aa-man]),
    and an SELinux denial returns `EACCES` as well
(`doc/troubleshooting/selinux-denies-system-service-exec-of-home-files.md:89` shows an AVC with `exit=-13`),
    so on Linux a policy refusal enters the same branch as a missing file,
    and the library loses tracks without a word.
    D152 records the same silent behavior for a denied folder on macOS.
    Give those states a reason when the errno is `PermissionDenied`,
    or when the profile's own listing of the opened folder works but every child is refused.
3.  **Keep an unreadable mount table or sysfs fact distinct.**
    When `/proc/self/mountinfo` or `/sys/dev/block` cannot be read,
    the fact is `None` and the write notice becomes `AnythingElse`
    (`folder_write_failure_facts.rs:488,533`,
    `folder_write_failure.rs:514-526`).
    That text already appends the system's reason (`folder_write_failure.rs:145-147,253`),
    so the user is not left without words;
    only a future confined profile for the player would make this path common.
4.  **Say when `xdg-user-dir` could not run.**
    Its failure falls back silently to `~/Music` (`main_startup_helpers.rs:90-108`,
    `default_library.rs:6-13,40`),
    which becomes an opened wrong folder under a future profile that omits its exec rule.
    This is low in user noticeability because the fallback is documented behavior today.

Paths that already report their failure and need no change for AppArmor or SELinux:

- The chooser with neither `zenity` nor portal shows `NO_DIALOG_MESSAGE` (`dialog_backend.rs:56`).
- Show in file manager,
  copy filename and move to trash report `Spawn`,
  `Clipboard`,
  `Trash` and `Restore` failures on screen (`ui_menu.rs:270-281,427-441`).
- A keystore that cannot be reached turns into a notice (`linux_secret_service.rs:89-126`,
  `keystore_notices.rs:1-12`).
- A notification bus that fails disables the analysis indicator
  and says so in the log (`analysis_notification_worker.rs:299-305`).
- A sound server that refuses leaves the "No sound output is available" message (`ui_notices.rs:48`).

## Questions only the owner can answer

- Should the player stay unconfined,
  with a local `/etc/apparmor.d/local/ffmpeg` rule or an upstream `apparmor.d` change
  for music outside `@{user_music_dirs}`,
  or should the player's own track folder be required to sit inside the XDG music folder?
- Should a profile be contributed to the `apparmor.d` collection (Option C),
  and is the upkeep of keeping its path list current accepted?
- Does the Linux "Permissions" page of D152 get anything to show for AppArmor or SELinux,
  and if so,
  from which source should it read a denial or a confinement state?
- Should `mvm` gain a Debian,
  openSUSE or CachyOS guest template for these checks,
  or is a run on each distribution's workstation enough?

[aa-man]: https://manpages.ubuntu.com/manpages/noble/man5/apparmor.d.5.html
[aa-unconfined-parent]: https://lists.ubuntu.com/archives/apparmor/2024-November/013408.html
[ubuntu-aa]: https://documentation.ubuntu.com/server/how-to/security/apparmor/
[ubuntu-userns]: https://documentation.ubuntu.com/release-notes/24.04/
[ubuntu-bwrap]: https://bugs.launchpad.net/ubuntu/plucky/+source/gnome-shell-extension-desktop-icons-ng/+bug/2064849/comments/11
[debian-aa]: https://wiki.debian.org/AppArmor/Progress
[opensuse-aa]: https://doc.opensuse.org/documentation/leap/security/html/book-security/cha-apparmor-start.html
[selinux-notebook]: https://github.com/SELinuxProject/selinux-notebook/blob/main/src/computing_security_contexts.md
[rhel-users]: https://docs.redhat.com/en/documentation/red_hat_enterprise_linux/8/html/using_selinux/managing-confined-and-unconfined-users_using-selinux
[rhel-unconfined]: https://docs.redhat.com/en/documentation/red_hat_enterprise_linux/7/html/selinux_users_and_administrators_guide/sect-Security-Enhanced_Linux-Targeted_Policy-Unconfined_Processes
[selinux-unconfined-if]: https://github.com/fedora-selinux/selinux-policy/blob/8a22f4474f77c7cb32cd6d18e3da75eaef8696de/policy/modules/system/unconfined.if#L43-L55
[selinux-filesystem-te]: https://github.com/fedora-selinux/selinux-policy/blob/8a22f4474f77c7cb32cd6d18e3da75eaef8696de/policy/modules/kernel/filesystem.te#L265-L329
[selinux-samba-te]: https://github.com/fedora-selinux/selinux-policy/blob/8a22f4474f77c7cb32cd6d18e3da75eaef8696de/policy/modules/contrib/samba.te#L120-L121
[mplayer-fc]: https://github.com/fedora-selinux/selinux-policy/blob/8a22f4474f77c7cb32cd6d18e3da75eaef8696de/policy/modules/contrib/mplayer.fc
[mplayer-te]: https://github.com/fedora-selinux/selinux-policy/blob/8a22f4474f77c7cb32cd6d18e3da75eaef8696de/policy/modules/contrib/mplayer.te
[mpd-te]: https://github.com/fedora-selinux/selinux-policy/blob/8a22f4474f77c7cb32cd6d18e3da75eaef8696de/policy/modules/contrib/mpd.te
[man-removable]: https://man7.org/linux/man-pages/man5/removable_context.5.html
[man-mount]: https://manpages.ubuntu.com/manpages/stonking/man8/mount.8.html
[fedora-flatpak-unconfined]: https://discussion.fedoraproject.org/t/sec-flatpak-chrome-chromium-and-firefox-run-without-selinux-confinement/141929/9
[fedora-confined-flatpak]: https://discussion.fedoraproject.org/t/selinux-confined-users-on-fedora-45/207389/4
[flatpak-selinux]: https://browse.dgit.debian.org/flatpak.git/patch/?id=bb46c1dbd63ff4b314836721267a1cf609f23ce8
[secureblue-flatpak-t]: https://github.com/secureblue/secureblue/pull/2776
[apparmor-d-tree]: https://github.com/roddhjav/apparmor.d/tree/5c34009a6ea104831c9a91a578f9255dbb289fe2/apparmor.d
[apparmor-d-mpv]: https://github.com/roddhjav/apparmor.d/blob/5c34009a6ea104831c9a91a578f9255dbb289fe2/apparmor.d/profiles-m-r/mpv
[pipewire-daemon]: https://pipewire.pages.freedesktop.org/pipewire/devel/page_daemon.html
