# xdg-desktop-portal 1.20.4 (Fedora 43) refuses to trash a file a Flatpak holds by a filesystem permission

## Symptom

A Flatpak calls `org.freedesktop.portal.Trash.TrashFile` with a file it reaches by a static permission
(`xdg-music` here).
The method answers `0` and the file stays.
The player says "… could not be moved to the trash."
and logs:

```text
# the player's log
failure=not moved to the trash: Other("the trash portal answered 0")
```

With `G_MESSAGES_DEBUG=all` the portal logs:

```text
# journal of xdg-desktop-portal.service
Handling TrashFile
Failed trashing file: Failed getting the parent fd
```

## Root cause

Upstream's [`open_parent` in 1.20.4](https://github.com/flatpak/xdg-desktop-portal/blob/f5aec228c9eb0c9a70eadd6424d92c0ca8a78247/src/trash.c#L545-L558)
opens the file again by its path on the host
and demands the same inode **and the same mount** as the descriptor the sandbox passed:

```c
// src/trash.c
if (stx.stx_ino != verify_stx.stx_ino ||
    stx.stx_mnt_id != verify_stx.stx_mnt_id)
  {
    g_set_error_literal (error, G_IO_ERROR, G_IO_ERROR_FAILED,
                         "Failed getting the parent fd");
    return -1;
  }
```

A file in a sandbox lies on the sandbox's own bind mount,
whose mount ID is never the host's.
Upstream describes this in [issue 1972](https://github.com/flatpak/xdg-desktop-portal/issues/1972)
(a regression of the fix of GHSA-rqr9-jwwf-wxgj)
and fixed it in [pull request 1982](https://github.com/flatpak/xdg-desktop-portal/pull/1982),
merged 2026-05-05 and released in 1.21.2.
The 1.20 line has no release after 1.20.4.
Fedora's package source and patches were not read.

## Verification

Real invocation on 2026-12-24 in a throwaway Fedora 43 guest,
SELinux enforcing,
`xdg-desktop-portal-1.20.4-1.fc43`,
`flatpak-1.16.6-2.fc43`,
the player built from commit `3a7febb3c0b`.

Fails:

- the Flatpak,
  a track of `~/Music`,
  Delete.

Works on the same guest:

- the native player,
  the same track,
  trash and Undo;
- the Flatpak,
  a track of a folder chosen in the system's dialog,
  trash and Undo (the player's own second way).

Works elsewhere:
the Flatpak and a track of `~/Music` on Ubuntu 24.04 with `xdg-desktop-portal` `1.18.4-1ubuntu2.24.04.3`,
a package that carries Ubuntu's own fix of the same regression
(reported in issue 1972).

SELinux logged no denial of the portal or the player.

## Workarounds

- For the person:
  move the file in the file manager.
  The player's list follows the folder.
  Tradeoff:
  no "Undo" in the player.
- For the system:
  a portal of 1.21.2 or newer.
  Not tried here.
- In the player,
  made on 2026-12-24:
  [`package/trash-and-put-back/core-rust`](../../package/trash-and-put-back/core-rust/README.md)
  puts the file into the person's home trash itself once the portal has answered that it did not.
  Tradeoff:
  a file of another drive then goes to the home trash,
  not that drive's.
  Seen on the same guest setup with the Flatpak built from commit `abd4cbdc850`:
  a track of `~/Music` trashed,
  put back by Undo,
  and put back by `gio trash --restore`,
  also with `~/Music` a mount of its own and a link to another drive.

## What does not work

No permission of the manifest helps:
the check compares mounts,
and every permission is a mount of the sandbox.
This is read from the code;
no other permission was tried.

## Upstream filing decision

Nothing to file or add.
Upstream has the issue,
closed and fixed;
a comment would repeat it.
Fedora's tracker was not searched,
and no report to Fedora is drafted:
whether to ask Fedora for a backport is open.
The 6-constraint check therefore stops at its first item:
the fault is upstream's and is already fixed there.
No prototype of an upstream change was made for the same reason.
