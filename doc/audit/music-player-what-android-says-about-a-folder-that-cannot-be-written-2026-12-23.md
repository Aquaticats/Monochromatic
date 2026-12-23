# What Android says about a folder that cannot be written, produced on 2026-12-23

Written by a Pi writer run on DeepSeek V4.1 Flash,
read by the coordinating session,
checked by nobody else.
It used small apps of its own on an emulator with Android 37.2,
and changed no product code.
Its scratch folder named here (`keep/`) expires;
what the design needs from it stands in
[the design](../planning/music-player-cache-in-the-music-folder.md).

## Answers

**1.
Card mounted read-only or write-protected device.**
This could **not be produced**.
The 64 MB vfat card mounted normally;
`adb root` answered `adbd cannot run as root in production builds` with `ro.debuggable=0`,
no rootable image is installed,
and `sm` has no read-only mount option.
The app's volume signs on the mounted card were `SV_LIST state=mounted primary=false removable=true emulated=false uuid=311E-2D01 mediaStoreName=311e-2d01 dir=/storage/311E-2D01 desc=[PROBECARD]` and `FOLDER_DOC id=311E-2D01:Music ... flags=0x4414c DIR_SUPPORTS_CREATE=true ... size=512 ...`.
`StorageManager.getStorageVolume(treeUri)` threw `java.lang.IllegalArgumentException: Missing volume name: content://com.android.externalstorage.documents/tree/311E-2D01%3AMusic`;
mapping by `File("/storage/311E-2D01")` returned the `StorageVolume`.
Public `StorageVolume` in API 37 has no `isReadOnly()` method;
`getState()` returns the state string,
and the installed source (`StorageVolume.java:390-394`) documents `MEDIA_MOUNTED_READ_ONLY` (`mounted_ro`) as possible,
but `mounted_ro` was never observed.
The provider's roots table (`/root`) threw `SecurityException: Permission Denial ... requires that you obtain access using ACTION_OPEN_DOCUMENT or related APIs` for an app holding only a tree grant,
so `Root.COLUMN_FLAGS` was not readable by the app.
Whether a read-only card is distinguishable from another refusal,
and whether the design's read-only-card text fits Android,
is **not known**;
`getState()` suggests `mounted_ro` could identify it,
but this was not measured.

**2.
Another app's provider.**
The picker **allowed choosing a folder whose document flags lack `FLAG_DIR_SUPPORTS_CREATE`**,
and the grant still came with read and write:
`GRANT uri=content://dev.probe.docprovider.docs/tree/root%3Anocreate read=true write=true ...`,
`FOLDER_DOC id=root:nocreate name=No-create tree mime=vnd.android.document/directory flags=0x0 DIR_SUPPORTS_CREATE=false ...`,
`CREATE_EX ex[0]=java.io.FileNotFoundException msg=Probe provider takes no new files`.
The app name and authority the notice can show were `PROVIDER package=dev.probe.docprovider name=dev.probe.docprovider.ProbeDocsProvider label=[Probe Docs Provider] ... readPermission=android.permission.MANAGE_DOCUMENTS writePermission=android.permission.MANAGE_DOCUMENTS uid=10231` and `INFO authority=dev.probe.docprovider.docs`.
DocumentsUI's own confirmation dialog showed the root title (`Allow access for "No-create tree".`),
not the app label;
the label comes from `PackageManager.resolveContentProvider(authority, 0)` and its `ApplicationInfo`.
A provider that **sets `FLAG_DIR_SUPPORTS_CREATE` and refuses** looked writable in flags and still failed:
`FOLDER_DOC id=root:refuse ... flags=0x8 DIR_SUPPORTS_CREATE=true ...`,
`CREATE_EX ex[0]=java.lang.UnsupportedOperationException msg=Probe provider refuses to create files`.
When the provider returned `null` from `createDocument`,
`DocumentsContract` produced `content://dev.probe.docprovider.docs/tree/root%3Arefuse/document/null` and then `SecurityException: Document null is not a descendant of root:refuse`;
it did not translate `null` into a clear create error.
The **network-looking root** appeared in the picker with its files,
using the same authority and app label:
`Files from Network drive (probe) / Remote files from the network`,
`remote-song.mp3 4.10 kB`,
`FOLDER_DOC id=root:network ... flags=0x8 DIR_SUPPORTS_CREATE=true ...`,
`CHILD id=file:network:remote-song.mp3 name=remote-song.mp3 mime=audio/mpeg ... size=4096`.
Nothing in the folder flags,
tree grant,
or `StorageManager` (`Missing volume name`) told this provider's tree apart from a local other-app provider;
only the authority and its resolved app label did.
Thus the design's "A folder of an app that takes no files" is recognized with certainty by folder flags `0x0` (or absence of `DIR_SUPPORTS_CREATE`) **only when the provider reports the flag honestly**;
a provider that sets the flag and refuses is **indistinguishable by flags** and falls to the last text.
The design's statement that Android's read-only storage or another app's provider "both show in what the folder says it supports (`FLAG_DIR_SUPPORTS_CREATE`)" was not confirmed for read-only storage and was contradicted for a provider that sets the flag and refuses.

**3.
A full drive.**
**Small card:**
after filling the 64 MB card (`df` showed `63M 63M 2.0K 100%`),
creating a document and writing 19,660,800 bytes **succeeded at `write()` and `flush()`**;
the only failure was at `fsync()`:
`CREATE result=content://com.android.externalstorage.documents/tree/311E-2D01%3AMusic/document/311E-2D01%3AMusic%2Ffull3.bin`,
`WRITE_SYNC_EX ex[0]=java.io.SyncFailedException msg=sync failed`,
`WRITE_CLOSE ok total=19660800`,
`WRITE_DONE failed=true total=19660800`,
`AFTER_WRITE_DOC id=311E-2D01:Music/full3.bin ... size=19660800`,
`READBACK firstRead=-1`.
`du` showed `0` blocks for `full3.bin`;
after remount its listed size was `0`.
There was **no ENOSPC message** in the Java exception (only `SyncFailedException: sync failed`).
A file remains listed after the failure,
but with no bytes readable;
after remount it is a 0-byte file.
**Internal storage full could not be produced** (93 GB available and filling it would consume host storage;
no quota mechanism was found).
Therefore the design's recognition "by the system's error for no space or an exceeded quota,
which comes with the first bytes" does **not** match what this emulator's FUSE card reported:
the write itself raised nothing,
and only fsync failed with a generic message,
unless the app checks fsync/read-back size.
Whether internal storage gives ENOSPC is **not known**.

**4.
Card turning read-only or pulled while writing.**
Turning read-only could not be produced (see question 1).
Pulling the card during a 400-chunk write (`sm unmount public:253,80`) **killed the app process before Java saw an exception**:
`vold: Found symlink /proc/24271/fd/99 referencing /storage/311E-2D01/Music/pulled.bin`,
`vold: Sending Interrupt to pid 24271 (robe.writeprobe, /system/bin/app_process64)`,
`ActivityManager: Process dev.probe.writeprobe (pid 24271) has died: fg TOP`,
`Zygote: Process 24271 exited due to signal 2 (Interrupt)`.
After the system restarted the activity with the same intent,
creation failed with `CREATE_EX ex[0]=java.io.FileNotFoundException msg=No root for 311E-2D01`.
After remounting the card,
the half-written file remained listed:
`CHILD id=311E-2D01:Music/pulled.bin name=pulled.bin ... size=2752512 ...`.
So an app writing when the card is pulled gets no exception at all (process death),
and a half-written file stays.
A card that turns read-only mid-write would,
by contrast,
be expected to raise a caught error,
but that was not measured.
The design's "A drive that turned read-only while in use" text (recognized by `read-only` or I/O error after earlier writes) does **not fit the unmount case on Android**,
where the process is killed;
the unmount/absent-volume error (`FileNotFoundException: No root for ...`) looks like the drive is gone,
not turned read-only.

**5.
Folder that could be written before,
now cannot,
with a cache file in it.**
Produced with the probe provider:
first a file was created and written (`probeok.bin`,
size 1024,
`READBACK firstRead=64`),
then the provider switched to refusing writes while still listing the folder:
`CHILD count=2`,
`CHILD id=file:writable:probeok.bin name=probeok.bin ... flags=0x46 SUPPORTS_WRITE=true ...`,
`CREATE_EX ex[0]=java.io.FileNotFoundException msg=Probe provider is now read-only`,
`WRITE_OPEN_EX ex[0]=java.io.FileNotFoundException msg=Probe provider became read-only: probeok.bin`.
The folder remained listable,
its flags still advertised create/write support,
and the cache file was still there.
This case is **certainly distinguishable** from a provider that never offered create (folder flags `0x0` in question 2),
from an unmounted card (children `null` / `No root` / process death),
and from a renamed folder (grant revoked);
from a full card it depends on the exception text,
because our provider's refusal message is app-controlled,
not a system errno.
The design's recognition "by a refused write where this installation has a cache file" matches what the app can see,
with the caveat that the refused-write exception may be any provider message.

**6.
Media library without a chosen folder versus a folder taken away.**
After releasing all persisted grants,
the media-library state was `GRANTS count=0`,
`MEDIA count=0` (`MEDIA` was an empty MediaStore audio query,
which succeeded with no folder grant;
the library had no tracks).
Taking the card away gave `GRANTS count=1`,
`GRANT uri=content://com.android.externalstorage.documents/tree/311E-2D01%3AMusic read=true write=true ...`,
`LIST ... CHILD cursor=null`,
`CREATE_EX ex[0]=java.io.FileNotFoundException msg=No root for 311E-2D01`.
Renaming the card folder while mounted **revoked its grant** (`GRANTS count=5`,
card grant gone;
before rename it was 6).
So media library (no grant) versus an unmounted card (grant still listed,
children `null`,
`No root`) is **certainly distinguishable**;
media library versus a folder that was renamed/deleted (grant revoked as well,
leaving no grant) is **indistinguishable from Android's grant list alone**.
An app that stores its own chosen tree URI can tell by remembering it,
and by trying the saved URI;
an app relying only on `getPersistedUriPermissions()` cannot.
The design's "Recognized by no folder being chosen" is sound only if the app remembers its own choice separately from the grant list.

## How it was measured

- Private reflink copy of the owned Pixel 9 Pro Fold AVD (`ProbeAVD.avd`) under the run's scratch,
  with private `HOME`/`ANDROID_AVD_HOME`/`ANDROID_USER_HOME` and copied adb key.
- Headful host-GPU emulator as `systemd-run --user --unit=agent-musicprobe-20261223 --slice=agent-work.slice --property=MemoryMax=12G --property=TasksMax=4096 --property=CPUQuota=600% --property=RuntimeMaxSec=3300`,
  ports `5672,5673`,
  `ANDROID_ADB_SERVER_PORT=5072`,
  own adb server started with `adb -P 5072 --one-device emulator-5672 start-server`;
  the screen was checked with a screenshot and `uiautomator dump`,
  and no USB-debugging dialog appeared.
- Two APKs built in scratch with `aapt2`,
  `javac`,
  `d8`,
  `zipalign`,
  `apksigner`:
  `dev.probe.writeprobe` (flags,
  StorageManager,
  grants,
  MediaStore,
  create/write/list/read-back,
  picker result) and `dev.probe.docprovider` (no-create,
  refuse-create,
  writable/later-refusing,
  network roots),
  installed on the emulator.
- Grants came from the real `ACTION_OPEN_DOCUMENT_TREE` picker,
  driven by `input touchscreen tap` after `uiautomator dump`;
  `takePersistableUriPermission` ran in `onActivityResult`.
- Logs are the raw `logcat -d -s WriteProbe:I` captures in `keep/q1-*.txt` through `keep/q6-*.txt`;
  full proof of the full card,
  fsync failure,
  vold SIGINT,
  remount and media query is in those files.
- No product code changed;
  no commit made;
  worktree untouched.
  Emulator shut down with `sync`,
  8 s,
  `sync`,
  `adb emu kill`;
  adb server stopped;
  AVD copy removed;
  unit `agent-musicprobe-20261223` is gone from `systemctl --user list-units`;
  no emulator/adb process remains.

## What could not be found out

- Read-only card / write-protected device (`sm`,
  read-only image,
  rootable blockdev):
  not produced (`sm` has no read-only mount,
  `ro.debuggable=0`,
  `adb root` refused,
  no rootable image installed).
  `mounted_ro` is documented in installed `StorageVolume` source but was not observed.
- Card turning read-only while in use:
  not produced.
- Internal storage full:
  not produced (93 GB free;
  filling it would consume host storage;
  no quota mechanism found).
- Messaging for a real third-party DocumentsProvider:
  only our own probe provider was built;
  its refusal messages are app-chosen strings,
  not system errno text.
- Whether an app can read `Root.COLUMN_FLAGS` at runtime from a tree grant:
  the probe got `SecurityException` on the provider's roots URI;
  only shell `content query` (with higher privilege) printed the roots table.
