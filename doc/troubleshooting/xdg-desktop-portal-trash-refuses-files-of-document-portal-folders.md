# xdg-desktop-portal 1.21.1 (Ubuntu 26.04) refuses to trash a file of a folder chosen through the document portal

## Symptom

A Flatpak app calls `org.freedesktop.portal.Trash.TrashFile` with a file below `/run/user/<uid>/doc/`,
that is a file of a folder the person chose in the system's dialog.
The method answers `0`,
the file stays,
and the portal's debug log says:

```text
# journal of xdg-desktop-portal.service with G_MESSAGES_DEBUG=all
Trying to trash file at '/run/user/1000/doc/<document>/sticktunes/21 stick.flac' on host
Failed trashing file: Cannot determine path on the host
```

A file of a folder the app holds by a static permission (`xdg-music`) is trashed.

## Root cause

Read in upstream `main`,
not in Ubuntu's patched package source.

The portal accepts a document portal file by comparing the caller's descriptor with the same file under
`by-app/<app id>`,
and then hands back the other path,
the one without `by-app`
([`shared/xdp-app-info.c`](https://github.com/flatpak/xdg-desktop-portal/blob/383383e02538af1487e14b9e2acda7a3684bc410/shared/xdp-app-info.c#L865-L891)):

```c
// shared/xdp-app-info.c
if (!check_same_file (alt_path, st_buf, error))
  return NULL;
// ...
return g_steal_pointer (&path);
```

The trash code opens that returned path and demands the inode of the caller's descriptor
([`desktop-portal/trash.c`](https://github.com/flatpak/xdg-desktop-portal/blob/383383e02538af1487e14b9e2acda7a3684bc410/desktop-portal/trash.c#L586-L614)):

```c
// desktop-portal/trash.c
|| stx.stx_ino != stx_in.stx_ino ||
// ...
"Cannot determine path on the host");
```

The document portal gives the two views different inodes,
which is why the first function needs `alt_path` at all,
so the comparison cannot succeed.
Both permalinks were loaded in a browser on 2026-12-24 and show the quoted lines.

## Verification

Real invocation on 2026-12-24 in throwaway guests:
Ubuntu 26.04.1,
`xdg-desktop-portal` `1.21.1+ds-1ubuntu3.2`,
Flatpak 1.16.6,
the player built from this repository.

Refused:
a folder below the home folder and a folder on a second ext4 drive,
both chosen in the dialog.

Worked:
a track of `~/Music` (`xdg-music`),
moved,
shown by Nautilus 50 in its trash,
and put back.

Not run:
xdg-desktop-portal 1.20 and older,
KDE,
and a drive the app holds by a static permission.
Upstream's tag `1.21.1` holds no "Cannot determine path on the host" in `src/trash.c`,
so the check in Ubuntu's build probably came with a patch of Ubuntu's;
its patch was not read.

## Workaround

[`package/trash-and-put-back/core-rust`](../../package/trash-and-put-back/core-rust/README.md) puts such a file into
the person's home trash itself,
with the permission `xdg-data/Trash`,
taking the path on the host from the file's `user.document-portal.host-path` attribute.

Seen in the guest for both refused folders:
the track in Nautilus' trash,
and put back by the player;
for the folder below the home folder also put back by Nautilus' "Restore From Trash".
A trash on a 200 KiB file system gave "there is no room left for it" and left the track.
With the permission taken away by `flatpak override`,
the track stayed.

Tradeoffs:
the player carries its own writing of the trash specification;
the move is a copy and a delete,
not a rename;
a track of another drive takes room in the home trash instead of going to that drive's;
extended attributes are not copied.

## What does not work

Passing another descriptor:
every descriptor the sandbox can open for the file has the `by-app` inode
(read from the source,
not tried).

Trashing without the permission `xdg-data/Trash`:
inside the sandbox `~/.local/share/Trash` can still be written,
and what is written there is gone when the program ends,
so the package compares the folder's file system with the sandbox's root and does nothing when they are the same.

## Upstream filing decision

Nothing filed and no draft fileable:
unfinished.
`gh search issues` and `gh search prs` on flatpak/xdg-desktop-portal for
"Cannot determine path on the host" and "trash document portal" printed no hit on 2026-12-24.
Of the six constraints,
the fault is upstream's and looks fixable (1,
2),
and the trash portal is meant for sandboxed apps (3);
contribution policy,
likely response and a prototype (4 to 6) were not checked,
and the failure was not reproduced on an unpatched upstream build.

## Ubuntu 24.04 refuses them too, and tells no host path

Seen on 2026-12-24 in a throwaway Ubuntu 24.04.5 machine with
`xdg-desktop-portal` `1.18.4-1ubuntu2.24.04.3`,
the Flatpak built from commit `abd4cbdc850`:
a track of a folder chosen in the dialog is not trashed,
the portal logs "Cannot determine path on the host",
and the player says "… could not be moved to the trash."
The track stays.
A track of `~/Music` is trashed by the portal.

The player's own way cannot take it either.
The document portal there is version 4 of its interface,
it writes no `user.document-portal.host-path` attribute on the file (`os.listxattr` answered an empty list),
and `org.freedesktop.portal.Documents.Info` answers "Not allowed in sandbox".
A trash note needs the path outside the sandbox,
so nothing is moved.
Not tried:
whether the file manager of a desktop on that system trashes such a file for the person,
which needs no portal.

For the person:
move the file in the file manager.
