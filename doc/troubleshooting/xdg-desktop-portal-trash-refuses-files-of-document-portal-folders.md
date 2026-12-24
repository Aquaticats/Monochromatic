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
The permalinks were not loaded in a browser.

## Verification

Real invocation on 2026-12-24 in a throwaway guest:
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

## Workarounds

None verified.
The player tells the person that the file could not be moved to the trash and leaves it.

A candidate,
not built:
for a refused file below the document portal,
move it into the person's trash from the app (the permission `xdg-data/Trash` is already there),
writing the note's `Path=` from the file's `user.document-portal.host-path` attribute.
Tradeoffs:
the player then implements the trash specification itself,
the move is a copy and a delete,
and a track of another drive lands in the home trash.

## What does not work

Passing another descriptor:
every descriptor the sandbox can open for the file has the `by-app` inode
(read from the source,
not tried).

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
