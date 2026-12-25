# How the desktop player recognizes a drive and lets it go

Status:
proposed on 2026-12-23T22:42:26-05:00,
unapproved and non-final.
This is a design only:
no product code was written for it.
Checked here:
`monochromatic-lint` on this file and `pants --no-pantsd export-codegen //:check.files`.
Open:
every **trial** below,
and the owner questions in the last section.
All code lines named below are from this branch's base `cf21133ba0c`,
which carries the cache in the music folder and the read-ahead work;
the planning records this builds on live on `main`,
so they are linked rather than quoted by line.

This answers what [the desktop player on drives macOS mounts](music-player-desktop-on-external-drives-under-macos.md) found about mount paths and ejecting,
what [the player as a Flatpak](music-player-desktop-as-a-flatpak.md) found about what a sandbox sees,
D148,
D150,
D152,
D153 and D154 in `package/music-player/design/decisions.md`,
and what [the cache in the music folder](music-player-cache-in-the-music-folder.md) already puts beside the music.
The recognizing is built on `package/fs-id/core-rust`
(`monochromatic-fs-id`),
whose [README](../../package/fs-id/core-rust/README.md) says what it answers and what it does not.

## The one rule

A saved library is a **drive identity**,
a **folder below the mount point of that drive**,
and a **random mark** in the hidden `.monochromatic-music-player` folder that every app already writes beside the music.
The absolute path is a hint,
never the identity.

At the saved path only a contradiction refuses the folder;
anywhere else a match has to be shown:

- The saved mark at the saved path opens it at once,
  and no drive is asked anything.
- Another lasting identity at the saved path is another drive:
  it is refused,
  nothing is written there,
  and the folder-not-there screen of D150 stands.
- Another mark at the saved path refuses it too,
  unless the drive has the saved lasting identity.
  Two computers that synchronize one folder can each write a mark,
  and one of the two stays.
- A mark that is missing and an identity that cannot be had say nothing:
  the folder opens as it did before anything was remembered.
  Otherwise a read-only share would have to be chosen again at every start.
- An empty folder with nothing to show that it is the saved one counts as a leftover mount point.
- Under another path the folder opens when the lasting identity matches,
  and the stored mark where one was stored.
- Two mounted volumes that both match the stored identity and mark are ambiguous:
  neither is opened.
- An identity that `fs-id` calls unstable is never compared across starts.
  Only the mark in the hidden folder can recognize such a folder across a remount.

The rest of this document says what each piece must answer for the rule to hold on Linux,
macOS and Windows.

## Built differently from the design

Built on 2026-12-24;
[the player's README](../../package/music-player/desktop-app/README.md) says how it works now.
Where this list and a later section differ,
this list holds:

- The first form of the rule refused a folder at the saved path whenever its proof was missing.
  That is gone,
  and with it the state "not recognized" and its words (Q1 is left only for two drives that both fit).
- What is remembered lies in a file of its own,
  `drive-of-the-music-folder.json` in the player's configuration folder,
  and not in the session record,
  so no writer of the session can drop it.
  Nothing is migrated.
- The own-write state is kept under the mark.
- The mark is not forced to the disk:
  a lost or torn one is written anew.
- While the player waits for a drive it compares what is mounted,
  a list that asks no volume,
  and asks the volumes only when that changed.
- An eject while a track plays that is whole in memory does not stop the music (Q3):
  the drive is free then.

## What the player has today, and the loss that follows from it

- The session stores the opened folder as one absolute path,
  `source_root` in `package/music-player/desktop-app/src/session_record.rs:53`,
  and the selected track with it (`session_record.rs:53-60`).
  It stores no drive identity,
  no relative path and no mark.
- At a start the player sends `Command::RestoreWhenThere` with that path (`package/music-player/desktop-app/src/main.rs:1151-1161`).
  The looking thread calls `look_at_saved_folder` every three seconds (`waiting_for_a_folder.rs:82`,
  `:272`),
  which only asks whether the path is a directory and,
  when a place is saved,
  whether it is empty (`:283-291`).
  After two seconds of silence the window says the folder is not answering yet (`waiting_for_a_folder.rs:87`,
  `first_run.rs:283-292`).
- When the folder answers it is opened at that path,
  whichever drive now carries it:
  the cache folder,
  its facts and the saved track are all resolved below the path
  (`controller_waiting_for_the_folder.rs:146-170`,
  `controller_music_folder_start.rs:63-98`,
  `music_folder_library_service.rs:188-215`).
- The hidden cache folder is found by walking upward from the opened folder to the first `.monochromatic-music-player`,
  stopping at the home folder and at the device edge (`music_folder_cache.rs:117`,
  `:337-423`),
  so the hidden folder can lie in a folder above the one that was opened.
- The app folder's own-write record is named by a hash of the canonical cache path
  (`music_folder_cache/own_write_state.rs:242-285`),
  and `library_key` is that cache path (`music_folder_library_service.rs:215`).
  When the same drive mounts at another path the record is not found,
  the writer number is taken again and a new facts file is written
  (the macOS record's "The path of a drive" section,
  and its trial 3).
- The watcher is pointed at the absolute source root on an open or restore and nowhere else (`controller_audio_source_installation.rs:124-143`).
  No code listens for a mount or an unmount.

The losses are therefore exactly the three the brief names:
the drive under another path is not found,
another drive under the known path is opened as if it were the library,
and a leftover empty folder at the mount point is opened and gets cache files written into it (the last only when no track or place was saved yet:
`waiting_for_a_folder.rs:290`).

## What `fs-id` answers, and where it does not answer with a lasting identity

`resolve_fs_id(path)` returns an `FsIdResolution` with a checked text,
its mechanism,
whether it survives a reboot,
and the reason when it does not (`package/fs-id/core-rust/src/resolution.rs:61-87`).
The mechanisms are listed in `identity_text.rs:70-146`:
`fs-uuid`,
`volume-uuid`,
`volume-serial` and `zfs-fsid` are lasting,
`f-fsid` and `device-number` are not.

### What each call does

- **Linux**:
  it resolves the path (`std::fs::canonicalize`,
  `resolving_an_identity.rs:209-231`),
  reads `statfs` for ZFS and `f_fsid` (`asking_this_computer.rs:351-365`),
  and otherwise starts `findmnt --target <path> --output=UUID --noheadings` (`resolving_an_identity.rs:392-411`).
  A ZFS dataset answers `zfs-fsid_<number>` from the kernel without a program,
  because ZFS stores that number and OpenZFS keeps it across a reboot
  ([decision](../decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md)).
- **macOS**:
  it starts `df -P <path>` and then `diskutil info -plist <device>` and reads `VolumeUUID` (`resolving_an_identity.rs:426-446`).
  `diskutil` takes the device or mount point,
  not a folder inside a volume (`resolving_an_identity.rs:419-420`).
- **Windows**:
  it opens the path itself with no rights to its contents and reads the volume serial of the file's own volume,
  also when that volume is mounted in a folder of another drive;
  no program runs
  ([decision](../decision/windows-reads-the-volume-serial-of-the-file-itself.md);
  `asking_this_computer.rs:440-448`,
  `resolving_an_identity.rs:457-479`).
- When no lasting identity is had it falls back to `f-fsid` on Linux where nonzero,
  and to the device number elsewhere or where `f-fsid` is zero (`resolving_an_identity.rs:484-512`).
  The result then has `is_stable() == false` and a reason.

### Volume by volume

- **ext4,
  xfs,
  btrfs,
  f2fs and other block filesystems on Linux**:
  `fs-uuid` from `findmnt`,
  which asks libblkid for the filesystem UUID;
  lasting.
- **exFAT and FAT12/16/32 on Linux**:
  libblkid invents the text from the volume serial stored at format time,
  `VolumeSerialNumber` for exFAT ([util-linux exfat.c][blkid-exfat]) and the 32-bit serial for vfat ([util-linux vfat.c][blkid-vfat]);
  NTFS likewise uses its volume serial ([util-linux ntfs.c][blkid-ntfs]).
  `findmnt` prints that as `UUID`,
  so `fs-id` calls it `fs-uuid` and lasting.
  A re-format gives a new value;
  a byte copy keeps it.
- **exFAT and FAT on macOS**:
  `diskutil` prints a `Volume UUID` for an exFAT volume (for example "Volume UUID:
  555AF300-2369-3CE8-B4E1-D8F976CE9C86" in a captured `diskutil info` output).
  Apple's DTS engineer says the volume UUID is what `kDADiskDescriptionVolumeUUIDKey` returns,
  that APFS and HFS+ store it,
  and that when an exFAT volume has no Volume GUID directory entry "our exFAT VFS plug-in will synthesise a UUID by hashing the volume serial number"
  ([Apple developer forums][apple-exfat-uuid]).
  A captured FAT32 `diskutil info` shows the same full-length UUID form ([Apple Stack Exchange][fat-uuid-capture]).
  So `volume-uuid` is expected lasting on macOS for both,
  but the exact value differs from the one Linux prints for the same disk,
  and whether it survives remount and reboot for a FAT32/exFAT disk formatted on Linux or Windows is **trial** M1.
  NTFS on macOS is read only ([Apple 101830][apple-101830]);
  whether its Volume UUID is lasting is part of M1.
- **Windows,
  every local format including exFAT and FAT**:
  `volume-serial_<eight hex digits>`,
  read from the opened volume,
  lasting.
  The Windows decision checked NTFS and folder-mounted volumes in a virtual machine and saw the serial survive a reboot ([decision](../decision/windows-reads-the-volume-serial-of-the-file-itself.md)).
  exFAT and FAT store the same kind of format-time serial and the same call reads it;
  on a shared drive the value is the same as Linux's serial-derived text,
  though each system writes it under its own mechanism name.
- **tmpfs on Linux**:
  `findmnt` prints no UUID and the kernel's `f-fsid` is per boot;
  `fs-id` returns an unstable `f-fsid`,
  which is the honest answer for a filesystem whose contents vanish at reboot ([decision](../decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md),
  "Volumes that keep an identity that may change").
- **FUSE on Linux,
  including rclone and the Flatpak document portal**:
  every FUSE mount has `f_fsid` zero,
  so `fs-id` refuses zero and returns an unstable `device-number`
  ([decision](../decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md);
  `resolving_an_identity.rs:484-512`).
  rclone over a cloud backend and a `/run/flatpak/doc/...` portal folder are therefore both "no lasting identity".
- **Network shares**:
  on Windows a mapped share resolves to `\\server\share`,
  which has no drive letter,
  so the serial check refuses and `device-number` answers,
  marked unstable;
  Samba builds that serial from the share and server names,
  not from the disk ([decision](../decision/windows-reads-the-volume-serial-of-the-file-itself.md)).
  On macOS `df -P` prints a `//server/share` source,
  not one under `/dev/`,
  so `mounted_device` fails and `device-number` answers (`reading_command_output.rs:24-40`).
  On Linux NFS and CIFS were not examined for a stored number at all ([decision](../decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md),
  "Limits");
  `findmnt` normally prints no UUID for them and `f-fsid`/`device-number` would be unstable.
  **trial** L1 records what `findmnt` and `fs-id` print for NFS,
  CIFS and overlayfs on Linux.
- **macOS SMB shares**:
  same as any network share,
  `df -P` names no `/dev/` device,
  so no Volume UUID is asked and the answer is unstable.
- **macOS on ZFS**:
  `diskutil` is asked like any volume;
  nobody has looked at its answer ([decision](../decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md),
  "Limits").
- **Inside a Flatpak sandbox**:
  `/proc/self/mountinfo` is the sandbox's mount table,
  and a bind mount of `xdg-music` or another host path keeps the backing filesystem
  ([the Flatpak record](music-player-desktop-as-a-flatpak.md),
  "The mount table and `/sys/dev/block`").
  The sandbox has no block-device nodes by default,
  only character nodes like `/dev/null` ([Flatpak sandbox permissions][flatpak-sandbox],
  opening paragraph and "Reserved Paths"),
  while `findmnt --output=UUID` asks libblkid about the mount's source device.
  `findmnt` itself is expected in the runtime because the freedesktop SDK platform stack contains util-linux ([freedesktop SDK platform.bst][fdsdk-platform]).
  Whether `findmnt --target` therefore prints a UUID for a bind-mounted host ext4 inside the built Flatpak is **trial** F1;
  if it prints none,
  `fs-id` falls back to `f-fsid`,
  calls it unstable,
  and the mark in the hidden folder carries recognition there.
  For a portal folder the path is on the document portal's FUSE mount:
  `f_fsid` is zero and the answer is an unstable `device-number` (`st_dev` and `st_ino` are FUSE's:
  [the Flatpak record](music-player-desktop-as-a-flatpak.md),
  "The mount table and `/sys/dev/block`").

### What two copied drives look like

A byte-for-byte copy of a filesystem carries the same stored identity:
a copied ext4 UUID,
a copied exFAT or FAT serial,
a copied pool or dataset number
([decision](../decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md),
"Limits";
[decision](../decision/windows-reads-the-volume-serial-of-the-file-itself.md)).
For a ZFS copy imported beside its original,
whichever dataset is opened first keeps the number and the other gets a new one at that import,
so after a reboot the copy can hold the original's number.

`fs-id` alone therefore cannot tell a copy from its original,
and neither can a mark:
a copy of the whole library folder carries `.monochromatic-music-player` and its mark too.
What the mark does tell apart is two separately used libraries with the same stored serial,
a second card formatted by the same camera as the first (a discussed camera-card case:
[MacRumors thread][camera-serial]),
or a folder copied without the hidden folder.
The design does not promise to tell an identical clone from its original when both are attached;
it refuses to guess when both match,
as the one rule says.

## The random mark in the hidden folder

The hidden folder `.monochromatic-music-player` already exists at the library root,
is already found without listing (`music_folder_cache.rs:337-423`),
and already holds files only this app reads (`truepeak-core/src/appended_records/file_name.rs:48`,
`:85`).
Add one small file there,
`library-mark`,
holding 16 random bytes as 32 lowercase hex digits and a newline,
written once with create-new semantics so two starts cannot silently replace each other;
a file shorter than that or with another character set is treated as no mark.
A reader takes it as the mark of that hidden folder.
The facts parser ignores names outside its exact pattern already (`appended_records/file_name.rs:85`),
so Android and older desktop builds ignore the new file and nothing else changes.

The mark is worth having for four jobs:

- It is the only lasting name for a folder on a filesystem `fs-id` cannot name stably:
  rclone,
  a network share,
  a FUSE mount,
  and the Flatpak portal folder whose `st_dev` changes at a remount.
- It works inside a Flatpak portal grant,
  where the path is `/run/flatpak/doc/<doc-id>/<name>` and the document id is opaque and can change
  ([the Flatpak record](music-player-desktop-as-a-flatpak.md),
  "What a portal folder grant is").
- It is a second check beside a lasting identity,
  so a drive that copied another's serial or shares a camera's serial does not pass for the saved library when its mark differs.
- It needs no program start and no call to the system,
  so it answers while a sleeping drive or a slow program would still be silent.

## What is stored

The session record (`package/music-player/desktop-app/src/session_record.rs:50-103`) gains an optional `source_volume`:

- `fs_id`:
  the `FsId` text,
  stored only when `is_stable()` was true;
  absent otherwise.
- `cache_folder_below_mount`:
  the hidden folder's parent,
  relative to the volume's mount point,
  in the same `/`-joined raw-bytes form the cache already uses for paths below a root (`music_folder_library_service/worker_paths.rs:56-77`).
- `opened_folder_below_cache_folder`:
  the opened folder relative to that cache folder,
  which the service already calls `opened_prefix` (`music_folder_library_service.rs:203-206`).
- `mark`:
  the 32 hex digits read from `library-mark`,
  when one was read or written.

The old `source_root` stays written for older builds and for display.
A session without `source_volume` is a migration:
the player opens its path as today once,
reads or writes the identity and mark on that open,
and saves them with the next session write.
No drive identity is stored when `fs-id` returns an error or an unstable source;
`mark` then stands alone,
and a later start refuses that folder unless its hidden folder still carries the saved mark.

Two keys that are identities in their own right move onto the same key:

- The own-write state name in the app folder (`music_folder_cache/own_write_state.rs:242-285`) hashes the library key,
  which becomes the stored identity (or mark) plus `cache_folder_below_mount` instead of the canonical cache path.
  A mount at a new path then keeps the same writer number and the same facts file.
- `library_key` in `DesktopAppFolder` (`music_folder_library_service.rs:215`) takes that same value.

## Finding a known drive under another path: the way back in `fs-id`

`fs-id` goes from a path to an identity.
The player also needs the way back:
which mounted volume now has this identity,
and at which mount point(s).
That belongs in `fs-id` as a second public function,
because it is the same question asked the other way,
must use the same mechanisms as the forward call,
and belongs to the owner of "names the filesystem that holds a path".
It is not a player helper.

The sketch:

- `pub fn mount_points_of(identity: &FsId) -> Result<Vec<PathBuf>, FsIdError>` returns every mount point whose volume has that identity.
- A `MountPoints` error variant says the mount table could not be read,
  apart from an empty `Vec` that says the table was read and no volume has that identity.
- An identity whose source is not lasting is refused,
  as `UnsupportedIdentitySource` or the like,
  because a device number or an ephemeral `f-fsid` can belong to another volume by now and matching it would open the wrong drive.
- Inside,
  each platform answers once per call,
  not once per mount:
  Linux reads `/proc/self/mountinfo` and gets filesystem UUIDs with one `findmnt --list --output=TARGET,UUID` call,
  not one `findmnt` per mount,
  and gets ZFS,
  `f-fsid` and device numbers from `statfs`/`stat` on each mount point;
  macOS lists mounts with `df -P` and asks `diskutil info -plist` per device for `VolumeUUID`,
  falling back to the device number read from the mount point;
  Windows enumerates volumes and their mount paths with `FindFirstVolumeW` and `GetVolumePathNamesForVolumeNameW`
  ([Microsoft FindFirstVolumeW][win-findfirstvolume];
  [Microsoft GetVolumePathNamesForVolumeNameW][win-volume-pathnames]),
  and reads the serial from the volume itself,
  with no program.
- The existing `Computer` trait (`asking_this_computer.rs:197-240`) gains the mount-table and mount-list calls,
  so all three systems are played in tests on any one of them,
  exactly as the forward resolution already is.

The way back returns paths,
and the player joins its stored relative folder to each.
A volume can be mounted at more than one path (bind mounts,
a drive letter and a folder mount,
an APFS volume mounted twice);
the result is a list,
and the player checks each candidate's relative folder and stored mark.

Dependencies:
Linux parsing and `statfs` need nothing new (fs-id has `rustix` with `fs`);
macOS uses the `df` and `diskutil` it already runs;
Windows needs `FindFirstVolumeW`/`GetVolumePathNamesForVolumeNameW`,
which `winapi-util` does not wrap,
so add the already-locked `windows-sys` version already in `package/fs-id/core-rust/Cargo.lock` as a Windows-only direct dependency with the Storage feature.
No crate outside the lock is added.

Tests in `package/fs-id/core-rust`:
the `PlayedComputer` of `resolving_an_identity_tests.rs` gains a mount table and a mount list,
and new controls assert that Linux matches `fs-uuid` and `zfs-fsid` without one program per mount,
that macOS matches `volume-uuid` across two devices,
that Windows matches the serial of a volume mounted in a folder,
that an unstable identity is refused,
that two mounts of one identity return both paths in table order,
and that an unreadable table is an error and not an empty answer.
A real-host control on Linux asserts that the identity of the package folder resolves back to a mount point containing that folder.

## The shared mount-list reader

The repository already reads mounted volumes in four places,
each for a different job:

- `package/search-shadow/cli/src/du_total/mount_list.rs:42-165` reads `/proc/self/mountinfo` into mount points and a whole-filesystem flag,
  decodes the kernel's octal escapes into raw bytes so non-UTF-8 paths survive (`:69-110`),
  and is the simplest and byte-exact reader.
- `package/chromapm/cli/src/toolchain/worktrees/the_mounts_this_process_sees.rs:51-180` reads the same file into a set of mount points for a lock-staleness question;
  it decodes through `String::from_utf8_lossy` (`:150-179`),
  so it cannot name a non-UTF-8 mount point exactly.
- `package/cargo-shadow/cli/src/lean_mounts/` is the most complete:
  it keeps the mount point,
  the root inside the filesystem,
  the device and the filesystem type (`where_a_bind_mount_leads.rs:95-113`,
  `:133-220`),
  handles bind mounts and two spellings of one folder (`one_folder_in_two_spellings.rs`),
  and asks the kernel live whether a filesystem is mounted at a folder with `statx` `STATX_ATTR_MOUNT_ROOT` (`is_a_file_system_mounted_there_now.rs:109-124`,
  `:240-280`);
  its escape decoding is still lossy (`declared_and_mounted.rs:145-178`).
- The player's own `package/music-player/desktop-app/src/folder_write_failure_facts.rs:80-224` parses the same lines into filesystem,
  read-only flags and `major:minor` for the write-failure decision,
  also through a lossy `String`.

Best base:
the field model and the live check of cargo-shadow's `lean_mounts`,
with the byte-exact path decoding of search-shadow's `mount_list.rs`.
The shared piece belongs in a package of its own,
not in `fs-id` and not in the player:
call it `package/mounted-volumes/core-rust` (`monochromatic-mounted-volumes`),
holding a mount-table line parser with byte-exact paths,
bind-mount roots,
device and filesystem type,
the Linux `/proc/self/mountinfo` reader,
and the macOS and Windows volume enumerations on the same `Computer`-style trait boundary.
`fs-id` uses it for `mount_points_of`;
search-shadow,
chromapm,
cargo-shadow and the player's write-failure facts move onto it later,
each keeping only its own question on top.
This follows D154:
the job names no player,
no build tool and no lock,
and the repository already has four copies of it.

## How the player asks `fs-id`, and what the person sees meanwhile

`fs-id` can block on the drive itself,
not only on its programs:
`resolve_on` canonicalizes the path (`resolving_an_identity.rs:209-231`),
which stats a sleeping or silent mount,
then Linux starts `findmnt`,
macOS starts `df` and `diskutil`,
and Windows opens the path.
`df` against a cut-off network share can hang for a long time;
the forward call has no timeout.

Therefore the player never asks `fs-id` on the window or engine thread,
and never on the looking thread that gates the first answer (`controller_waiting_for_the_folder.rs:167`,
`waiting_for_a_folder.rs:184`):

- A dedicated identity worker (or the existing music-folder worker,
  which is already a thread with its own event queue:
  `music_folder_library_service.rs:170`) resolves the candidate folders and the mount list.
  Requests carry the generation of the open they belong to;
  a late answer after another open,
  unmount or quit is dropped.
  The thread may block;
  nobody joins it.
- The start's ordinary case does not wait for it.
  When the saved path still exists,
  the cached facts can only be shown after the hidden folder is known to be the saved one.
  That is proved from the mark file inside `.monochromatic-music-player` (one small file read on the worker that already reads the facts),
  so the first list is shown without waiting for `findmnt` or `df`.
  `fs-id` runs beside that read and updates or confirms the stored identity;
  a mismatch withdraws the list if the mark was absent or matched a duplicated serial,
  which is the only case where identity is needed for the same path.
- With a sleeping or silent drive,
  the first `read_dir` or facts read hangs as it does today:
  the window stays in its D150 layout,
  the header and the disabled controls stand without moving,
  and after two seconds the existing sentence "The folder “X” is not answering yet.
  It opens by itself when its drive answers."
  appears (`first_run.rs:283-292`;
  `waiting_for_a_folder.rs:87`).
  A silent `fs-id` adds no new wait because it runs beside that read,
  and once the drive answers the list and identity arrive together.
- The three-second wait loop keeps asking only the mount table and mount events,
  never the drive and never `fs-id` again for a folder it already resolved.
  When an identity must be resolved for a moved volume,
  one background call is started per mount change,
  not per poll.

The mount notice package (below) supplies mount and unmount events,
so the poll becomes a fallback rather than the main trigger.

## What the person sees, case by case

### The same drive under another path

`/Volumes/Music 1` after the suffix rule ([Apple 101248][apple-101248]),
`/run/media/<user>/<label>1`,
a new drive letter,
or a remounted network share:

- The reverse lookup finds the volume by its lasting identity,
  the saved relative folder is joined to the new mount point,
  and the saved mark is confirmed.
  The library opens as if nothing had happened:
  same rows,
  same last track and position,
  same facts and writer number,
  no new facts file.
  Nothing in the window says a path changed.
- With only an unstable identity,
  the player cannot use the reverse lookup.
  At a mount event it checks the new mount point with the saved relative cache folder and looks for `library-mark`;
  the same mark opens the library,
  and a different or missing mark does not.
  Inside Flatpak it also checks each entry under `/run/flatpak/doc` as a candidate grant root for the saved relative folder and mark.
  If no candidate has the mark,
  the folder stays "not there right now" and waits,
  and no other drive is opened.
- If two mounts both match the identity and the mark,
  neither opens (ambiguous);
  the window shows the cannot-recognize state of the owner question,
  not a guess.

### Another drive under the known path

The second `Music` takes `/Volumes/Music`,
or another drive gets the old drive letter:

- The directory answers,
  but the volume's identity is not the saved one,
  or its mark differs or is missing where one was stored.
  The player does not open it,
  does not read its facts,
  does not restore the saved track from it and creates no hidden folder in it.
- The window shows D150's folder-not-there state with the owner-approved words "The folder “Music” is not there right now.
  It opens by itself when its drive is back."
  (`first_run.rs:287-291`).
  The sentence is true in the way the owner approved it:
  the saved library is not there,
  and it will open by itself when its drive returns,
  wherever that mounts.

### A leftover empty folder at the mount point

The empty directory left in `/Volumes/Music` or the `/run/media` mount point after an unclean removal:

- It answers as a directory,
  but its volume identity is the boot volume's,
  not the saved drive's.
  The identity check refuses it before anything else,
  whether or not it is empty.
  The existing empty-folder rule stays as a second guard (`waiting_for_a_folder.rs:290`).
- It is never opened,
  and `.monochromatic-music-player` is never created on the boot disk there.

### No identity can be had

`fs-id` returns `FsIdError::Unresolved`,
or the folder is on a volume with only an unstable identity,
and there is no readable mark either (a read-only share,
a read-only NTFS drive,
or a folder from before the mark existed):

- The first open after the change (or a migration) may open the folder from its path once and write the mark if it can.
- On a later start the player does not compare an unstable identity and does not open the path on its word alone.
  If the hidden folder has the saved mark it opens;
  if not,
  it treats the drive as not recognizable and asks the person to open the folder again.
  It never claims the folder is away when it is merely unrecognized;
  the exact words are owner question Q1.
- A folder on `tmpfs` or another volume whose contents vanish at reboot loses both the hidden folder and the mark,
  so it is unrecognized after reboot,
  which is correct.

## Letting go of the drive

### What the player holds open on the drive today

- **Playing track**:
  `ReadAhead::play` starts a `HeldFile` (`desktop-app/src/read_ahead.rs:291-325`),
  whose reading thread opens the file (`read_ahead.rs:193-211`) and reads it in 128 KiB pieces (`truepeak-core/src/read_ahead_state.rs:66`,
  `read_ahead_fill.rs`).
  When the whole file is in memory the reading thread drops the drive and closes the file:
  `if held.is_whole() { open_drive = None; }` (`truepeak-core/src/read_ahead_fill.rs:136-158`).
  So after the first moments of a track the playing file is no longer open on the drive at all.
- **Next track**:
  `ReadAhead::keep_next` starts the same reader for the following track while the playing one is whole (`desktop-app/src/read_ahead.rs:327-380`),
  so that track's file can be open until it too is whole.
- **Measuring**:
  the background sweep decodes each track through `truepeak.rs:304` (`decode::open`) which opens the file directly with `File::open` (`decode.rs:507-531`) and keeps it open while the whole track is decoded;
  the length probe opens and closes a file per track (`duration_probe.rs:105`),
  and a few cache lookups open a file only to read its content id (`peakcache_service/actor.rs:669`,
  `actor_writes.rs:325`,
  `actor_listing.rs:369`).
  The sweep already has a pause gate,
  `SweepGate` (`sweep_gate.rs:65-190`),
  which stops new claims and parks workers,
  but a track already claimed finishes (`measure.rs:496-508`).
- **Facts and listening state**:
  each write opens a file,
  writes,
  forces it to disk and closes;
  the facts rewrite makes a temporary file,
  renames and deletes the old one (`desktop_cache_folder.rs`).
  The writer-number lock lives in the app folder,
  not on the drive (`music_folder_cache.rs:974-1145`).
- **Decoder child**:
  only for HE-AAC files,
  `ffmpeg` is started with the track path and reads it while decoding (`decode_he_aac.rs:76-178`).
- **Watcher**:
  on Linux inotify,
  on macOS FSEvents,
  on Windows `ReadDirectoryChangesW` through `notify` (`watch.rs:1-20`).
  Whether each keeps the volume from being unmounted is **trial** E1;
  on Linux an inotify watch does not itself hold a file open,
  but this is not assumed for the other systems.
- **No idle file**:
  with nothing playing and nothing measuring,
  the player holds no music file open;
  the hidden folder is read only during opens and writes.

### The notice each system offers before an eject

#### Linux: UDisks and the plain unmount

- A desktop using UDisks2 calls `org.freedesktop.UDisks2.Filesystem.Unmount` or `Drive.Eject`.
  UDisks2 creates a job object with operation `filesystem-unmount` before it calls `bd_fs_unmount`
  ([udiskslinuxfilesystem.c][udisks-fs],
  lines 1751 to 1758).
  A job is exported on the system bus as an object under `/org/freedesktop/UDisks2/jobs/` with `Operation` and `Objects` properties
  ([UDisks2 Job interface][udisks-job];
  [udisksdaemon.c][udisks-daemon]).
  The `InterfacesAdded` signal for that job is the only notice a desktop client can get before the unmount attempt.
- The notice is not an approval and does not wait for the app;
  the unmount call fails at once with `DeviceBusy` if the app still has the file open ([UDisks Filesystem documentation][udisks-fs-doc]).
  The GVfs backend then shows the "Volume is busy" dialog,
  offers "Unmount Anyway" and retries the unmount every two seconds while the dialog stands
  ([gvfsudisks2mount.c][gvfs-mount],
  lines 747 to 768).
  A player that closes its handles when the job appears therefore lets the next retry succeed without force.
  A desktop that calls UDisks Unmount directly without that dialog may still get one busy answer;
  closing the handles is what the notice can do.
- A plain `umount` from a shell or another tool gives no notice to any app:
  the kernel has no pre-unmount notification ("there is no mount notification normally (only on force unmounts)",
  [LKML][lkml-unmount]);
  the only signal is the busy refusal.
- Inside Flatpak,
  the system bus is not reachable by default ("No access to host services like X11,
  system D-Bus,
  or PulseAudio":
  [Flatpak sandbox permissions][flatpak-sandbox]).
  Seeing UDisks2 jobs needs `--system-talk-name=org.freedesktop.UDisks2` in the manifest,
  which then belongs on the Permissions page (D152,
  D153).
  Without it,
  the Flatpak has the plain-unmount case only.

#### macOS: DiskArbitration approval, and NSWorkspace

- `DARegisterDiskUnmountApprovalCallback` registers a callback "called whenever a volume is to be unmounted";
  it returns a dissenter to refuse or NULL to approve ([Apple DiskArbitration][da-unmount-approval]).
  A measured study of the API saw the callback asked before `diskutil unmount` and waited on,
  with dissent refusing a non-force unmount and a force unmount ignoring it
  ([cmdr DiskArbitration measurements][cmdr-da]).
  The same study found `NSWorkspace.willUnmountNotification` posted from AppKit's own approval callback synchronously on the main thread,
  so an observer there blocks the unmount while it runs.
  Apple's own documentation says `willUnmountNotification` is posted "when the Finder is about to unmount a device"
  and does not post when a drive is simply unplugged ([NSWorkspace willUnmountNotification][ns-will-unmount]);
  `didUnmountNotification` posts even when a volume becomes forcibly unavailable ([NSWorkspace didUnmountNotification][ns-did-unmount]).
- The player registers its own approval callback on a DiskArbitration session on its own dispatch queue,
  not on the main thread.
  The callback checks whether the disk is the opened library's volume;
  if not it returns NULL immediately.
  If it is,
  it signals the engine to stop measuring,
  close the playing and next files,
  flush facts and release the decode child,
  waits for the close acknowledgement while the system waits for the callback,
  then returns NULL to approve.
  If the acknowledgement cannot be given in time,
  it lets the system decide with its own approval timeout rather than holding the eject forever.
  An eject (Finder's Eject) also passes the eject-approval callback `DARegisterDiskEjectApprovalCallback`;
  register both.
- `NSWorkspace.didMountNotification` and `didUnmountNotification` ([NSWorkspace didMountNotification][ns-did-mount]) are the mount change events for the watcher and the look;
  they carry `NSDevicePath` as a string.

#### Windows: `WM_DEVICECHANGE`

- A window receives `WM_DEVICECHANGE`;
  `wParam` is `DBT_DEVICEQUERYREMOVE` (0x8001) when "Permission is requested to remove a device or piece of media.
  Any application can deny this request and cancel the removal",
  `DBT_DEVICEREMOVEPENDING` (0x8003) when a device "is about to be removed.
  Cannot be denied",
  `DBT_DEVICEREMOVECOMPLETE` (0x8004) when it is removed,
  `DBT_DEVICEARRIVAL` (0x8000) when one arrives,
  and `DBT_DEVICEQUERYREMOVEFAILED` (0x8002) when a removal is cancelled ([Microsoft WM_DEVICECHANGE][win-devicechange]).
  Microsoft warns that a forcibly removed device may not get `DBT_DEVICEQUERYREMOVE` at all.
- To be asked about an eject,
  the application registers for device notification with a `DBT_DEVTYP_HANDLE` filter on an open handle to the volume,
  closes its file handles on `DBT_DEVICEQUERYREMOVE`,
  reopens on `DBT_DEVICEQUERYREMOVEFAILED` and closes any remainder on `DBT_DEVICEREMOVEPENDING` and `DBT_DEVICEREMOVECOMPLETE`
  ([Microsoft: Processing a Request to Remove a Device][win-queryremove]).
  Volume arrival and removal completion use the `DBT_DEVTYP_VOLUME` filter and its unit mask.
- The player's new package owns a message-only window on its own thread with its own message loop,
  so it needs nothing from the Slint window;
  it registers the library's volume handle with no rights to the contents and with read,
  write and delete sharing so its own open does not block an eject.
  On `DBT_DEVICEQUERYREMOVE` for that volume it signals the player,
  waits for the close acknowledgement and returns TRUE (grant);
  returning `BROADCAST_QUERY_DENY` is never used.
- The `windows` crate already in the desktop app's lock and manifest (`windows` 0.62) carries `RegisterDeviceNotificationW`,
  the `DBT_` constants and `DEV_BROADCAST_*` types;
  no new crate is needed.
  See `package/file-manager/app/src/win_drag.rs:9-52` for the house pattern of a thin `#[cfg(windows)]` module against the `windows` crate.

### What the player closes when the notice arrives

On any of the three notices,
for the volume that holds the opened library:

- Stop the measuring sweep at the pause gate (`sweep_gate.rs`),
  so no new track is claimed;
  drop the decoder of the track in progress and close its file.
  A read already inside the operating system returns or fails on its own and is not waited for.
- Pause playback at the last frame actually heard,
  save the listening position through the existing listening-state path,
  drop the playing `HeldFile` and the next `HeldFile` (`ReadAhead::clear`,
  `desktop-app/src/read_ahead.rs:380-383`),
  which stops their reading threads and closes their files,
  and drop the decoder's `Source`.
- Kill the `ffmpeg` child if one is running for the current track (`decode_he_aac.rs:158-178`),
  so its input handle closes.
- Abort cache lookups that open a file for a content id and let in-flight ones finish;
  they hold a file for one or two short reads.
- Flush pending facts and listening state,
  and wait for the write to finish,
  so no record is cut in half and no file stays open.
- Stop the watcher for that root (`watch.rs` has an unwatch for the previous root in `watch_loop`,
  lines 570 to 578):
  on Linux inotify marks and on macOS FSEvents do not hold the file open,
  but stopping makes the reinsert path deterministic.
- Do not release anything while the notice names another volume.
- On `didUnmount`/`DBT_DEVICEREMOVEPENDING`/`DBT_DEVICEREMOVECOMPLETE`,
  mark the library away and show the D150 not-there state.
  On the paired mount event,
  find the saved drive again by identity (or mark),
  register the watch again and run one look,
  as the macOS record's eject item 1 and watching item 1 propose.
  On `DBT_DEVICEQUERYREMOVEFAILED` (a cancelled eject),
  resume measuring and leave playback paused where it was.

### What the player can do where no notice exists

This is the Linux plain `umount` case,
a forced removal,
and any system where the notice package cannot run:

- Hold no file open while nothing plays and nothing measures.
  This is already true when nothing is loaded;
  the playing file is closed as soon as the track is whole (`read_ahead_fill.rs:136-158`),
  so the playing track mostly holds no drive file after its first seconds.
- Stop holding the next track open longer than it needs:
  `keep_next` already stops when the room is needed;
  on a volume that reports itself removable or on a notice,
  fill it only when room remains and drop it when whole.
- Read each measured track whole into memory first,
  then close it,
  and decode from memory,
  when the file fits the existing transient read-ahead budget (`cache_budget::transient_for_cap`,
  used by `desktop-app/src/read_ahead.rs` room);
  the current measurement holds the decoder's `File` for the whole decode (`decode.rs:529`).
  A track larger than that budget still streams with its file open,
  so even measuring leaves the drive unreferenced between tracks and for most of each track's decode.
- Do not keep the length probe's file open:
  it opens and drops it for one header read already (`duration_probe.rs:105-110`).
- A facts write is already short (append or a temp file renamed and synced),
  and no facts file is held between batches.
- For the decoder child,
  `ffmpeg` is only for HE-AAC files;
  it holds the input for the time it runs.
  Where the system cannot kill it,
  the notice path above kills it.

What the person hears when they eject while a track plays:

- With a notice the player can answer (macOS DiskArbitration,
  Windows with the volume handle registered,
  Linux through UDisks plus a desktop that retries):
  playback pauses at once at the last heard frame,
  the drive is released and the eject succeeds.
  The person hears the track stop in silence;
  the position is saved,
  and when the drive returns the same track and position are restored paused.
- With no notice (plain `umount`,
  forced eject,
  a pull) and the track already read whole into memory:
  the track keeps sounding from memory to its end without touching the drive;
  the next track cannot be opened and the player stops instead of playing from another drive.
- With no notice and the track not yet whole:
  the sound stops at the last buffered piece;
  the read failure ends the track as today (`controller_audio_playback.rs:622-640` treats a decode error as end of track),
  and the next track fails to open.
  On Linux the existing D148 notifications for an unplayable file or a folder that cannot be written apply;
  on macOS and Windows those notifications are still the gap D152 records.
- Ejecting while only measuring is silent anyway;
  measuring pauses and resumes when the drive returns.

### The package that learns a drive is to be ejected

Learning that a drive is about to be let go is not player knowledge:
all three platforms have their own API,
and a file manager or editor would want the same.
It is a package of its own under D154,
`package/drive-unmount-notice/core-rust` (`monochromatic-drive-unmount-notice`):

- The public surface speaks of one watched volume:
  `watch_volume(path, on_request) -> Watch`,
  where `on_request` receives a `RemovalRequest` for a mount the caller named.
  The watcher does not close the caller's files;
  the caller closes them and then acknowledges,
  so the package needs to know nothing about playlists or caches.
  On macOS and Windows `on_request` is called where the system is waiting for an answer,
  and the watcher waits for the acknowledgement before returning approval or grant.
  On Linux it is called from the system-bus thread and there is no answer to give.
- Events:
  `UnmountRequested { mount_point }`,
  `RemovalCancelled`,
  `Removed { mount_point }`,
  `Mounted { mount_point }`.
- Platform modules behind one boundary,
  all compiled with `#[cfg]`:
  Linux reads UDisks2 job objects on the system bus (a fake bus in unit tests,
  a private `dbus-daemon` in one integration test,
  real UDisks2 in a container or guest trial);
  macOS uses DiskArbitration's unmount and eject approval callbacks on its own dispatch queue,
  with the CoreFoundation types from `objc2-core-foundation` and `dispatch2` already in the desktop app's lock,
  and declares the few DiskArbitration C functions in the package's macOS module instead of adding an `objc2-disk-arbitration` crate (a new crate nothing in the lock provides);
  Windows uses the `windows` crate already in the lock for the message-only window and `RegisterDeviceNotificationW`,
  following `mac_drag.rs`/`win_drag.rs` as the pattern for a platform binding.
- Tests:
  fake platform backends play all three systems on Linux (as `fs-id`'s `PlayedComputer` does);
  a Linux test with a private `dbus-daemon` on a socket under the run's scratch exercises the job-object parse and event order with captured D-Bus messages from a real UDisks2 (not hand-written stand-ins);
  platform trials E2 to E4 check the real callbacks with real drives.

## Pieces to build, in order

Each piece has a check that shows it before the next one starts.
The pieces do not change product code in this run.

1. **Mount table package and the way back in `fs-id`**
   - New `package/mounted-volumes/core-rust` built from cargo-shadow's `lean_mounts` field model and live `statx` check with search-shadow's byte-exact mountinfo decoding;
     Linux `/proc/self/mountinfo` first,
     then macOS `df`/`statfs` and Windows volume enumeration.
   - `package/fs-id/core-rust/Cargo.toml`,
     a new `src/mount_points.rs`,
     the `Computer` trait in `asking_this_computer.rs:197-240`,
     and exports in `lib.rs` gain `mount_points_of(identity)` as sketched above.
   - Test:
     the extended `PlayedComputer` controls above,
     plus the real Linux host control that the package folder's identity resolves to its mount point.
   - This is the first piece because every other piece asks "where is this drive now".
2. **The player remembers the drive,
   not the path** (the piece that brings most:
   it alone fixes the wrong drive,
   the wrong library,
   the wrong restored track and the renamed mount point)
   - `session_record.rs:50-103` and `session.rs:125` add `source_volume` and migration.
   - A new module,
     e.g. `music_folder_cache/library_volume.rs`,
     reads and writes `library-mark` beside `CACHE_FOLDER_NAME` (`music_folder_cache.rs:117`,
     `:337-423`).
   - A pure recognition rule module,
     with the volume table and mark reader injected,
     decides for each candidate:
     open,
     refused,
     ambiguous,
     or unrecognized,
     and returns the folder to open.
     It is called from the music-folder worker,
     not from the looking thread (`music_folder_library_service.rs:170-250`,
     `controller_music_folder_start.rs:63-98`,
     `controller_waiting_for_the_folder.rs:146-170`).
   - `own_write_state.rs:242-285` and `music_folder_library_service.rs:215` key on identity plus relative folder.
   - Session writing keeps `source_root` and adds the volume record.
   - Test:
     disposable fixtures from `package/disposable-test-folders/core-rust` (`fixture`,
     `fixture_with_prefix`,
     `remove`:
     `folders_child_processes_and_sinks_a_test_throws_away/disposable_test_folders.rs:296-315`,
     `:449`) with an injected volume table cover:
     moved path opens the same rows and track;
     another drive at the saved path is refused and the folder-not-there state is emitted;
     a leftover empty folder is refused and no `.monochromatic-music-player` is created;
     two identical mounts are ambiguous;
     an unstable portal folder with a matching mark opens and with another mark is refused;
     no identity with a mark opens,
     without a mark asks to open again;
     a session without `source_volume` migrates.
     A test with a saved `library-mark` proves the first list is emitted before a deliberately never-answering injected `fs-id`,
     and the own-write file name is equal across a path change and differs between drives.
3. **The package that learns a drive is to be ejected** (`package/drive-unmount-notice/core-rust`)
   - Public watch and acknowledgement surface,
     Linux UDisks job listener,
     macOS DiskArbitration approval callbacks,
     Windows message-only window with `RegisterDeviceNotificationW`.
   - Test:
     fake backends for the event and approval order on Linux;
     captured D-Bus job messages through a private `dbus-daemon`;
     trials E2 to E4 on real systems.
4. **The player closes its handles and lets go**
   - `read_ahead.rs:291-383` gains a way to drop the playing and next drives without waiting for a blocked read;
     `read_ahead_fill.rs:156` already closes a whole file;
     make the measurement path (`measure/shared_by_sweeps.rs:49`,
     `truepeak.rs:304`,
     `decode.rs:529`) read a track whole into the existing transient budget and close before decoding,
     and stop at `SweepGate` (`measure.rs:496-508`) for a notice.
   - Engine loop (`engine.rs:1249` and its poll list) consumes the notice package's events and pauses playback through `controller_audio_playback.rs`,
     saves the position,
     flushes facts and listening state,
     kills a running `ffmpeg` child (`decode_he_aac.rs:158`),
     unwatches and rewatches (`controller_audio_source_installation.rs:124-143`,
     `watch.rs:550-590`).
   - Test:
     the no-open-handles test on Linux uses `package/starting-and-watching-programs/core-rust`'s `processes_using`/`processes_using_until` (`which_programs_are_running_and_since_when/which_programs_use_a_file_or_folder.rs:331-465`) or `scan_platform_holders` (`programs_holding_a_file_open.rs:86-150`) on a disposable fixture:
     after a track is read whole and while it plays from memory,
     no process holds a file under the fixture except the test's own fixture handle;
     the positive control opens one file in a helper process from `disposable-test-folders` and the scan finds it;
     during measuring the drive directory is unreferenced between tracks.
     The crate does not build on Windows (`programs_holding_a_file_open.rs:134`),
     so macOS uses its `lsof` branch and Windows uses trial E4 with a snapshot tool.
     A fake notice test asserts the order:
     gate paused,
     playing and next dropped,
     flush finished,
     acknowledgement given;
     a cancelled removal resumes.
5. **Flatpak and the portal grant**
   - Manifest permission decision (`--system-talk-name=org.freedesktop.UDisks2`) and the Permissions page entry;
     search `/run/flatpak/doc` candidates for the saved relative folder and mark;
     when `findmnt` inside the sandbox prints no UUID (trial F1),
     the mark path is already the fallback from piece 2,
     so this piece is small.
   - Test:
     the recognition matrix's portal case already runs under the mark-only branch;
     `Trial F1` and `F2` on the built Flatpak are the checks.

The manual read-ahead and holding-nothing test changes in piece 4 also
close the "file is open while measuring" part of the eject problem before any system notice exists,
which is why piece 4 can land before the platform trials of piece 3 are all done,
but the order above keeps the identity in place first so no work is wasted on a wrong drive.

## Questions only the owner can answer

- **Q1.
  What should the window say when a drive cannot be recognized or two drives match?**
  Recommendation:
  a D148 nearly-whole-window state with the header's "Open a folder" button and one short sentence saying the player cannot tell which drive this is and that opening the folder chooses it again;
  no promise that it opens by itself,
  because it will not.
  The alternative is to reuse the D150 "not there right now" words,
  which are false while the drive is attached,
  or to open by path and accept the risk.
- **Q2.
  Should every writable library get the `library-mark` file in its hidden folder,
  even when `fs-id` has a lasting identity?**
  Recommendation:
  yes.
  It is one small extra file in a folder the person already accepted (the cache in the music folder),
  it is ignored by old builds and Android's parser,
  and it is the only thing that separates two drives with the same stored serial and the only identity that works in Flatpak portal folders and over rclone or network shares.
  The alternative,
  writing it only when `fs-id` lacks a lasting identity,
  keeps folders with no mark and cannot catch a duplicated serial.
- **Q3.
  When a track is playing and an eject asks the player to let go,
  should the player pause and approve,
  or refuse the eject until the track ends or is buffered whole?**
  Recommendation:
  pause and approve.
  An eject the person asked for should work;
  the position is saved and the track restores paused when the drive returns.
  Refusing would put the player in the system's "busy" list and surprise the person.
- **Q4.
  Should the Flatpak manifest ask for `--system-talk-name=org.freedesktop.UDisks2` to see UDisks unmount jobs,
  with that shown on the Permissions page?**
  Recommendation:
  yes,
  because without it an eject in the Flatpak has only the no-notice path,
  while with it the player can release its handles before the retried unmount;
  the permission talks only to UDisks2 (whose mount and unmount calls are still gated by polkit) and fits D152's page.
  The alternative is to stay without it and rely on holding no handles while idle and reading ahead.

## Trials

Every trial records the command,
output,
app log lines and cache files made.
Do not keep any trial's output in a committed file.

### Flatpak

- **Trial F1**:
  in the built Flatpak with `--filesystem=xdg-music` and an ext4 home,
  run `findmnt --target "$HOME/Music" --output=UUID --noheadings` and `fs-id "$HOME/Music"` (build `fs-id` into the app or a test module).
  Record whether `findmnt` exists,
  whether it prints a UUID,
  and whether `fs-id` says stable or runtime.
  Also grant a folder through the portal and run `fs-id` on `/run/flatpak/doc/<id>/...`,
  recording `device-number` and whether the mark is found.
- **Trial F2**:
  grant a folder on a vfat USB drive through the portal,
  quit the app,
  unmount and remount it at another mount point,
  start the app.
  Record whether the old `/run/flatpak/doc/<id>` path still opens,
  whether a new doc id appears,
  and whether the mark finds the library under the new path.
- **Trial F3**:
  inside the Flatpak,
  register a UDisks2 job watch,
  eject the drive from the desktop,
  and record whether the job arrives before the unmount attempt and whether the retried unmount succeeds after the app closes its files.
  Run once without `--system-talk-name=org.freedesktop.UDisks2` and once with it.

### Linux

- **Trial L1**:
  on a host with NFS,
  CIFS and an overlay mount (or a loopback file),
  run `findmnt --target <path> --output=UUID,SOURCE,FSTYPE` and `fs-id <path>`.
  Record the identity source,
  stability and whether `f-fsid` is nonzero.
- **Trial L2**:
  with a UDisks-managed USB drive,
  play a track,
  start measuring,
  and try `udisksctl unmount -b /dev/sdX` and eject from the desktop file manager.
  Record whether an UDisks job object appears on the bus,
  its `Operation` and `Objects`,
  the unmount error or success,
  the busy dialog and its retries,
  and what the app closed.
- **Trial L3**:
  the same drive,
  plain `umount /run/media/<user>/<label>` while playing a whole-read-ahead track and while measuring:
  record the busy error,
  who the kernel names as holder if it does,
  and whether the track keeps sounding from memory.

### macOS

- **Trial M1**:
  on the Apple Silicon Mac,
  format one exFAT and one FAT32 drive on Linux and one NTFS drive on Windows (or exFAT/FAT again with a different formatter).
  Run `diskutil info -plist`,
  `fs-id`,
  unmount and remount,
  and reboot;
  record the `Volume UUID` each time for each format,
  whether it is present and whether it stays the same.
  On an SMB share,
  record `df -P`,
  `diskutil` and `fs-id`.
- **Trial E2**:
  with a test build,
  register the unmount and eject approvals,
  play a track,
  measure,
  then run `diskutil unmount` and Finder eject,
  and once `diskutil unmount force`.
  Record whether the approval callback is asked,
  whether the track pauses,
  whether the eject succeeds on the first attempt,
  and what happens after a cancelled eject.
  Repeat with a pulled cable and record `didUnmount` and the sound and messages.
- **Trial E3**:
  with the test build,
  plug the same drive again at `/Volumes/Music 1`;
  record the window,
  the facts and writer-number files,
  and whether the watch is re-registered and one look runs.

### Windows

- **Trial E4**:
  in a Windows virtual machine with a second virtual disk,
  run a test build that registers the volume handle,
  play a track and measure,
  then eject through Explorer and through the taskbar icon;
  record whether `WM_DEVICECHANGE` with `DBT_DEVICEQUERYREMOVE` arrives,
  whether returning TRUE grants the eject,
  whether the app's files close,
  and what the sound does.
  Pull the virtual disk without ejecting,
  record `DBT_DEVICEREMOVEPENDING` or its absence and the app's state.
  Use a snapshot or Restart Manager scan to check what the player holds open.
  Repeat with a folder-mounted volume (no drive letter) for `fs-id` serial reading and reverse lookup.

## What was seen in a Windows guest, 2026-12-25

Written by Claude.
Unapproved and non-final.
The owner has said nothing about it.

- Guest:
  Windows Server 2025 Standard Evaluation with Desktop Experience,
  version 10.0.26100.1742,
  made with `mvm --backend libvirt` from image `windows-desktop` (4 vCPUs,
  8 GiB),
  with Administrator logged on in session 1.
- Player:
  release build of commit `30db2dd2678`,
  cross-built on rented Linux for `x86_64-pc-windows-gnullvm` with llvm-mingw,
  sha256 `efc21cf66bced7c75528cbda975b460572ff087c5cb52b7d61ad960d6887128a`.
  That is not the toolchain of a release.
- Sound output:
  VB-CABLE driver pack 46 was installed in the guest only.
- Songs:
  invented silent WAV files of 300 seconds on a mounted VHDX
  (`C:\mp\music.vhdx`,
  NTFS,
  drive letter D:).
- Which removal asks the question:
  a mounted VHDX does not answer `CM_Request_Device_EjectW`.
  On its disk node (capabilities `0x62`,
  `CM_DEVCAP_EJECTSUPPORTED` set)
  the call returned 23 (`CR_REMOVE_VETOED`) with veto type 8
  (`PNP_VetoIllegalDeviceRequest`,
  "The device does not support the specified operation")
  ([Microsoft `CM_Request_Device_EjectW`][win-eject]).
  Its PnP removal query came from `CM_Query_And_Remove_SubTreeW` with flags 3
  (`CM_REMOVE_UI_NOT_OK | CM_REMOVE_NO_RESTART`),
  which needs `SeLoadDriverPrivilege`:
  a SYSTEM process succeeded,
  a filtered Administrator token in session 1 got 51 (`CR_ACCESS_DENIED`)
  ([Microsoft `CM_Query_And_Remove_SubTreeW`][win-remove-subtree]).
  A `diskpart detach vdisk` sent no query remove,
  only `DBT_DEVICEREMOVECOMPLETE` (0x8004).
  A virtual USB disk was not tried:
  `mvm` offers no way to attach one to its guest.
  Microsoft's page says a driver with `SurpriseRemovalOK` is removed through
  `CM_Request_Device_Eject` instead ([Microsoft `CM_Query_And_Remove_SubTreeW`][win-remove-subtree]).
- Case a,
  a song plays and the drive is ejected:
  while `D:\Music\01 Alpha tide.wav` played,
  `CM_Query_And_Remove_SubTreeW` returned 0 at the first try in 672 ms.
  The player logged `the drive is leaving; letting go of it`,
  `let go of the drive; answering the system clear=true still_open=0 microseconds=230`,
  and `the opened folder is gone; the list and the music in memory stay`.
  The process stayed alive and responding;
  the track was whole in memory
  and kept sounding at 21 seconds.
- Case b,
  measuring:
  with 48 songs and no facts,
  the drive was ejected 50 ms after `warming sweep started` generation 2.
  The query returned 0;
  sweep workers parked at the gate;
  `let go` answered with `still_open=0`;
  the drive went;
  the player stayed alive.
- Case c,
  same letter:
  after attaching the VHDX as D:
  again the watch reported `Mounted`,
  the folder was walked again and every track reported `skip: already exact`,
  so the saved levels came from the hidden folder's facts file.
  Its hash stayed `360AA04798CBAB1505ACDC96D37D0C51791B69E72B3CC4A8A866E677FA299E2D`,
  and the position continued in the track that had sounded from memory.
- Case c,
  another letter:
  not shown cleanly.
  The attach script let Windows assign D:
  first and then changed the letter to N;
  the player saw `Mounted` at D:,
  walked `D:\Music`,
  and did not follow to N:
  before the run ended.
  A retry,
  and whether folder presence misses a letter that moves away,
  is left to a person.
- Case d,
  another program calls the eject off:
  a program holding a file answered `BROADCAST_QUERY_DENY`;
  the query returned 23 with veto type 3 (`PNP_VetoWindowsApp`) naming `HoldTool.exe`.
  The player had logged leaving and let go at once,
  then after about 6.5 seconds logged `the drive stays; going on`.
  The delay was the package's five second quiet deadline:
  neither that program saw a
  `DBT_DEVICEQUERYREMOVEFAILED` (0x8002) nor did the player get an earlier one.
  The drive stayed and the player stayed alive;
  whether playback resumed was not observed
  because the track was already whole in memory.
- Case e,
  control:
  a program holding the file open with no notification made the same query return 23
  with veto type 6 (`PNP_VetoDevice`) naming the volume.
  The drive stayed and that program stayed alive.

Still left for a person:
Windows 11,
a real USB stick through Explorer's and the taskbar's Eject,
and sound through a real output device rather than VB-CABLE.
The runner cases follow.

## Drive letters on a Windows runner, 2026-12-25

Written by Claude.
Unapproved and non-final.
The owner has said nothing about it.

- Release build:
on a `windows-2025` GitHub runner the pinned toolchain of the release workflow built
the MSVC release binary for `x86_64-pc-windows-msvc`,
and the release workflow's linker check passed with `link.exe`.
The first run failed its smoke step because `VERSION` was not set;
that step was removed,
  and the trial binary was not run with `--version` afterward.
- Fault found in the code:
Windows announces a drive letter change only as a `DBT_DEVTYP_VOLUME` broadcast (kind 2).
`package/drive-unmount-notice/core-rust/src/windows.rs` ignored that kind,
so no `Removed` or `Mounted` notice came,
and a paused player never looked at the folder again
(`controller_folder_gone.rs` polls only while playing,
  once a minute).
`windows_change::change_of_message` now treats a volume broadcast as `Change::Look`;
the state then tells `Removed` for the old mount point and `Mounted` for the new one.
- Tests and checks on a rented Linux machine:
`monochromatic-drive-unmount-notice` 18 passed,
including `a_volume_broadcast_is_heard_as_a_look` and
`a_mount_point_that_moves_tells_removed_then_mounted`;
`music-player` 41 passed,
including `a_drive_under_another_path_while_the_old_one_is_gone_is_found_there`;
Clippy passed for both packages;
the new drive-unmount-notice guard was shown failing when its volume branch was removed,
then passed once restored.
- The runner trial of the four cases (back under another letter while running and closed,
letter changed while running,
  and another disk with the same folder names at the old letter)
was started on commits `4999c331d0a` and `aacd6a64c60`,
but its trial step had not finished when this run's wall clock ended.
No result of those cases was read.
  They remain to be shown.

## Closing and drive letters on a Windows runner, 2026-12-25

Written by Claude.
Unapproved and non-final.
The owner has said nothing about it.
Runs `51835144836` and `51838439954` on `windows-2025`,
built with the release workflow's pinned toolchain (`x86_64-pc-windows-msvc`).

### Closing the window

Every scenario listed the same eight top-level windows of the player:

- `Window Class`,
  visible,
  enabled,
  title `Music Player` or the playing song's title:
  the main window.
- `monochromatic-drive-unmount-notice`,
  hidden,
  enabled:
  the drive notice's window.
- `MonochromaticMusicPlayerSystemMotion`,
  hidden,
  enabled:
  the motion setting's window.
- `Winit Thread Event Target`,
  visible (layered),
  enabled:
  winit's own target window.
- `MSCTFIME UI`,
  hidden,
  disabled,
  owned by an IME window.
- three `IME` windows titled `Default IME`,
  hidden,
  disabled,
  owned by the main window,
  the drive notice window and the motion window.

The earlier seven-window count differed by one of the Windows IME windows,
not by a player window.
Opening the runner's `D:\Music` made no difference to this list.

WM_CLOSE to the visible `Window Class` window alone ended the player with code 0 at once in every case:

- fresh config,
  folder,
  `--start-playing` (playing,
  log warning `no default output device`,
  8 windows);
- kept config,
  folder,
  `--start-playing` (same);
- fresh config,
  folder only,
  no song chosen;
- kept config,
  folder only;
- paused restored song from a seeded session,
  no committing argument;
- fresh config,
  no folder.

WM_CLOSE to every window of the process (eight posts) hid the main window (`visible=False`)
and left the process alive after 12 s in both the fresh and kept playing cases;
no quit line was logged.
The player is not at fault:
a script that posts WM_CLOSE to foreign hidden windows,
including winit's own thread target and Windows' IME windows,
does this.
A person's close button and WM_CLOSE to the main window work.
The player was left as it is.

### The letters

The trial used two 1 GB VHDX disks from `New-VHD`,
letters M and N,
checking file existence,
attachment,
partition letter and folder listing at every step.
The runner's own D:
was never used.

- Case 1a,
  disk leaves while the player runs:
  music at M:
  with a saved place and hidden facts;
  music detached,
  the other disk attached at M:
  (its `Music` is the same names,
  with another mark),
  music attached at N:.
  The player refused the other disk,
  logged `the music folder is back under another path before=M:\\Music now=N:\\Music`
  (also passing through an automatic E:
  mount on the way),
  measured nothing again (`measured=0`,
  four `skip: already exact`),
  and its session named `N:\\Music`.
- Case 1b,
  player closed while the letters change,
  started afterwards:
  the same move with the player closed;
  the next start logged `back under another path before=M:\\Music now=N:\\Music`,
  measured nothing again (`measured=0`,
  two skipped) and restored the track.
- Case 3,
  another disk with the same names at the saved letter:
  the other disk at M:
  was not opened (`now playing`,
  `folder walk`,
  `warming sweep` lines:
  0).
- Case 2,
  the letter changed while the player runs (M to N):
  before the volume-broadcast mend (`music-player-before.exe`):
  paused:
  no notice and no look within 70 s,
  stayed at the gone `M:\\Music`;
  playing:
  no notice,
  but the once-a-minute look found `N:\\Music` after about 60 s.
  with the mend (`music-player-after.exe`):
  paused:
  `Removed` at 19:50:58.801,
  `Mounted` at 19:50:58.834,
  `back under another path` at 19:51:01.808,
  about 3 s after the change;
  playing:
  `Removed` at 19:52:20.717,
  `Mounted` at 19:52:20.737,
  `back under another path` at 19:52:23.725.
  In both,
  the track was restored and no track was measured again.
- Sound:
  the runner has no output device;
  `playing` was logged true for the playing cases
  and the saved position stayed 0.0 s,
  so the log is the proof of selection and restoration only.
- Closing:
  main-window WM_CLOSE exited code 0 in every letter scenario too.

Still left for a person:
Windows 11,
a real USB stick through Explorer's and the taskbar's Eject,
and sound through a real output device rather than VB-CABLE.

## Sources and references

[win-eject]: https://learn.microsoft.com/en-us/windows/win32/api/cfgmgr32/nf-cfgmgr32-cm_request_device_ejectw
[win-remove-subtree]: https://learn.microsoft.com/en-us/windows/win32/api/cfgmgr32/nf-cfgmgr32-cm_query_and_remove_subtreew

[apple-101248]: https://support.apple.com/en-ie/101248
[apple-101830]: https://support.apple.com/en-ie/101830
[apple-exfat-uuid]: https://developer.apple.com/forums/thread/128947?answerId=406069022#406069022
[fat-uuid-capture]: https://apple.stackexchange.com/revisions/98f1b444-2f8f-464f-83ad-f8eb5c6da2dc/view-source
[camera-serial]: https://forums.macrumors.com/threads/sd-card-volume-uuid.2481106/
[blkid-exfat]: https://github.com/util-linux/util-linux/blob/v2.42.4/libblkid/src/superblocks/exfat.c#L267-L270
[blkid-vfat]: https://github.com/util-linux/util-linux/blob/v2.42.4/libblkid/src/superblocks/vfat.c#L431-L432
[blkid-ntfs]: https://github.com/util-linux/util-linux/blob/v2.42.4/libblkid/src/superblocks/ntfs.c#L224-L228
[flatpak-sandbox]: https://docs.flatpak.org/en/latest/sandbox-permissions.html
[fdsdk-platform]: https://freedesktop-sdk.gitlab.io/documentation/reference/api-reference/fdsdk/elements/platform.html
[da-unmount-approval]: https://developer.apple.com/documentation/diskarbitration/daregisterdiskunmountapprovalcallback(_:_:_:_:)
[cmdr-da]: https://github.com/getcmdr/cmdr/blob/63c98198a837bed3f89073dfcba6d5b1d0d0eafe/docs/notes/diskarbitration-unmount-evidence-2026-09.md
[ns-will-unmount]: https://developer.apple.com/documentation/appkit/nsworkspace/willunmountnotification
[ns-did-unmount]: https://developer.apple.com/documentation/appkit/nsworkspace/didunmountnotification
[ns-did-mount]: https://developer.apple.com/documentation/appkit/nsworkspace/didmountnotification
[win-devicechange]: https://learn.microsoft.com/en-us/windows/win32/devio/wm-devicechange
[win-queryremove]: https://learn.microsoft.com/en-us/windows/win32/devio/processing-a-request-to-remove-a-device
[win-findfirstvolume]: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-findfirstvolumew
[win-volume-pathnames]: https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getvolumepathnamesforvolumenamew
[udisks-fs]: https://github.com/storaged-project/udisks/blob/3189c93c5c3f04333ba3b096d8e4ca0d79270c1e/src/udiskslinuxfilesystem.c#L1751-L1758
[udisks-daemon]: https://github.com/storaged-project/udisks/blob/3189c93c5c3f04333ba3b096d8e4ca0d79270c1e/src/udisksdaemon.c#L849-L858
[udisks-job]: https://storaged.org/doc/udisks2-api/latest/gdbus-org.freedesktop.UDisks2.Job.html
[udisks-fs-doc]: https://storaged.org/doc/udisks2-api/latest/gdbus-org.freedesktop.UDisks2.Filesystem.html
[gvfs-mount]: https://gitlab.gnome.org/GNOME/gvfs/-/blob/7d620adb12409c0d5bda9557b5b3f51985206c17/monitor/udisks2/gvfsudisks2mount.c#L747-L768
[lkml-unmount]: https://marc.info/?l=linux-kernel&m=172224691332461&q=raw
