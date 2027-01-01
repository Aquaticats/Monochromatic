# monochromatic-drive-unmount-notice

Tells a program when the drive holding a path is about to be unmounted or ejected,
and when it is mounted again or has gone without notice.
It holds no file,
folder or watch on the drive.

## Use

```rust monochromatic-lint-skip-rustdoc
// any caller
use std::path::Path;
use std::time::Duration;
use monochromatic_drive_unmount_notice::{Notice, watch_volume};

let watch = watch_volume(Path::new("/run/media/a/Disk/music"), Duration::from_secs(10));
while let Some(notice) = watch.next_notice() {
    if let Notice::UnmountRequested { answer, .. } = notice {
        close_every_file_on_the_drive();
        answer.closed();
    }
}
```

The duration is how long macOS and Windows are kept waiting for `closed()`.
`next_notice` blocks,
so a program gives it a thread of its own.
Take notices on a thread that does not also do the unmount.
Dropping the `Watch` ends it;
while a question waits for its answer,
the drop waits too,
at most until the deadline.
[`examples/holding_a_file.rs`](examples/holding_a_file.rs) is a whole program.

## The notices

- `UnmountRequested`:
  close everything on the drive,
  then call `answer.closed()`.
  `system_waits` says whether the system holds the unmount meanwhile.
- `LetGoWithoutAnswer`:
  the deadline passed,
  or the answer was dropped,
  and the system was told to go on.
- `RemovalCancelled`:
  the announced removal did not happen,
  so files may be opened again.
- `Removed`:
  the drive is no longer mounted there,
  announced or not.
- `Mounted`:
  the same drive is mounted again,
  possibly elsewhere.
- `CannotTell`:
  no notice can be had,
  with the reason.
  It comes once and nothing follows.

## What each system gives

### Linux

Through UDisks2 on the system bus,
with no permission beyond reading it.

- An unmount or eject through UDisks (a file manager,
  `udisksctl`):
  `UnmountRequested`,
  but UDisks does not wait.
  The first attempt can still answer "busy".
  GNOME's busy dialog retries every two seconds;
  `udisksctl` does not retry.
  Listening to the file manager instead gives no real head start.
  GNOME's file services
  [emit `mount-pre-unmount` and call `Unmount` right after](https://gitlab.gnome.org/GNOME/gvfs/-/blob/master/monitor/udisks2/gvfsudisks2mount.c),
  KDE's Solid
  [broadcasts `teardown` and calls `Unmount` right after](https://invent.kde.org/frameworks/solid/-/blob/master/src/solid/devices/backends/udisks2/udisksstorageaccess.cpp),
  neither waits for an answer,
  and UDisks has
  [no way to ask programs first](https://github.com/storaged-project/udisks/blob/master/src/udiskslinuxfilesystem.c).
  What the player needs is the time of a read already under way on the drive,
  which no earlier notice of a few milliseconds covers.
  A failed attempt that nobody retries becomes `RemovalCancelled` after five seconds.
- A plain `umount` of a drive with an open file:
  no notice at all,
  only the "busy" refusal to whoever ran it.
- A plain `umount` that succeeds,
  `umount --lazy`,
  or a pulled drive:
  `Removed`,
  afterwards.
- No bus,
  no UDisks,
  or a path on a mount UDisks does not list (network shares,
  `tmpfs`):
  `CannotTell`.
- Inside Flatpak the system bus is reachable only with `--system-talk-name=org.freedesktop.UDisks2`.
  The mount table inside the sandbox does not name the drive,
  so the watched drive is the deepest mount point UDisks lists above the folder.
- A folder the desktop's file dialog shared with a program lies below the document portal's folder.
  Its path on the system is asked of the portal (`GetHostPaths`,
  portal version 5,
  `xdg-desktop-portal` 1.20),
  which needs no permission.
  Where the portal does not answer the question,
  the watch cannot tell.

### macOS

Through DiskArbitration's approval call backs.

- `diskutil unmount`,
  Finder's eject:
  `UnmountRequested`,
  and the system waits for the answer or the deadline.
- A forced unmount (`diskutil unmount force`):
  `UnmountRequested` too,
  but the drive goes whatever is held,
  then `Removed`.
- A pulled drive:
  `Removed`,
  afterwards.
- A granted unmount that fails:
  macOS says nothing,
  so `RemovalCancelled` comes after five seconds with the drive still mounted.
- A network share:
  `CannotTell`.

A plain `umount` command and a physically pulled cable were not tried.

### Windows

Through `WM_DEVICECHANGE` on a registered handle to the volume,
in a hidden window on a thread of its own.
The handle is closed as soon as the question comes.

- An eject that asks (PnP query-remove):
  `UnmountRequested`,
  and Windows waits.
- A refused removal:
  `RemovalCancelled`,
  and the handle is taken again.
- A detach or pull that does not ask:
  `Removed`,
  afterwards.
- A drive letter changed while the volume stays mounted:
  Windows announces only a volume broadcast,
  and the watch tells `Removed` for the old mount point and `Mounted` for the new one.
- A network share:
  `CannotTell`.

The watch alone does not keep the volume:
with it and no open file,
a program could still lock the volume (`FSCTL_LOCK_VOLUME`) on a virtual disk.
The trials were on a virtual disk mounted in a folder;
a USB drive and a drive letter were not tried.
A network share was not tried on any system,
and neither was the Flatpak case.
How long macOS and Windows themselves wait for an answer before going on was not measured,
so give a short deadline.

The window is a top-level one that is never shown,
not a "message-only" one,
which gets no announcements of volumes.

## Checks

```text
pants --no-pantsd export-codegen //package/drive-unmount-notice/core-rust:lint.types
pants --no-pantsd export-codegen //package/drive-unmount-notice/core-rust:test
```

The tests play each system's order of events by calling the record of the drive as that system's code does.
On Linux they also run a private `dbus-daemon` (it must be installed) on which the test plays UDisks
with a job shaped as captured from UDisks 2.10.1.
On macOS three more tests make,
unmount and detach disk images of their own:

```sh
# in the package folder, on a Mac
cargo test -- --include-ignored --test-threads=1
```

Windows has no such test:
asking for a removal needs an elevated shell,
so it is tried by hand with the example on a virtual disk.

## Not done

- A drive that is a byte copy of the watched one has the same UUID and may be taken for it after a removal.
- macOS on Intel is not built,
  as everywhere in this repository.
