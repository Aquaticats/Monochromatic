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

Seen on 2026-12-24 in a throwaway Ubuntu 24.04.5 machine with `xdg-desktop-portal` `1.18.4-1ubuntu2.24.04.3`,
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

### What version 1.18.4 offers a sandboxed program

Read in `flatpak/xdg-desktop-portal` tag `1.18.4`
(commit `11c8a96b147aeae70e3f770313f93b367d53fedd`)
and in Ubuntu's 24.04 patches of 1.18.4 from Launchpad.

The document interface says the three calls that name a host path are not available in a sandbox,
and its code refuses each one with "Not allowed in sandbox" when the caller is not on the host
([`data/org.freedesktop.portal.Documents.xml#L234-L276`](https://github.com/flatpak/xdg-desktop-portal/blob/11c8a96b147aeae70e3f770313f93b367d53fedd/data/org.freedesktop.portal.Documents.xml#L234-L276),
[`document-portal/document-portal.c#L1234-L1240`](https://github.com/flatpak/xdg-desktop-portal/blob/11c8a96b147aeae70e3f770313f93b367d53fedd/document-portal/document-portal.c#L1234-L1240),
[`#L1345-L1351`](https://github.com/flatpak/xdg-desktop-portal/blob/11c8a96b147aeae70e3f770313f93b367d53fedd/document-portal/document-portal.c#L1345-L1351),
[`#L1385-L1391`](https://github.com/flatpak/xdg-desktop-portal/blob/11c8a96b147aeae70e3f770313f93b367d53fedd/document-portal/document-portal.c#L1385-L1391)):

```c
// document-portal/document-portal.c
if (!xdp_app_info_is_host (app_info))
  {
    g_dbus_method_invocation_return_error (invocation,
                                           XDG_DESKTOP_PORTAL_ERROR, XDG_DESKTOP_PORTAL_ERROR_NOT_ALLOWED,
                                           "Not allowed in sandbox");
    return TRUE;
  }
```

The file chooser response carries only `uris`.
With directory chosen it registers the folder through `register_document`
([`src/file-chooser.c#L111-L133`](https://github.com/flatpak/xdg-desktop-portal/blob/11c8a96b147aeae70e3f770313f93b367d53fedd/src/file-chooser.c#L111-L133))
and answers the mount path,
not the host path:

```c
// src/documents.c lines 200-201 of tag 1.18.4
doc_path = g_build_filename (documents_mountpoint, doc_id, basename, NULL);
return g_filename_to_uri (doc_path, NULL, NULL);
```

No code of 1.18.4 writes `user.document-portal.host-path`.
The document FUSE only forwards `getxattr` and `listxattr` to the backing file
([`document-portal/document-portal-fuse.c#L3033-L3113`](https://github.com/flatpak/xdg-desktop-portal/blob/11c8a96b147aeae70e3f770313f93b367d53fedd/document-portal/document-portal-fuse.c#L3033-L3113)),
and a search of the tag's tree for `document-portal.host-path` finds nothing that sets it.
The paths the portal returns still name the document portal:
`xdp_app_info_remap_path` turns `/run/flatpak/doc/` into `$XDG_RUNTIME_DIR/doc/`
([`src/xdp-utils.c#L527-L529`](https://github.com/flatpak/xdg-desktop-portal/blob/11c8a96b147aeae70e3f770313f93b367d53fedd/src/xdp-utils.c#L527-L529)),
not the folder's host path.

Ubuntu's [source package of 24.04's 1.18.4](https://launchpad.net/ubuntu/+source/xdg-desktop-portal)
backports CVE-2026-40354's secure trash code
(upstream commit `5852f32292d5979ae0782fc63cef7f9ad2cc8206`)
and its follow-up that reopens the file by the path the portal knows
(upstream commit `b5a23431ab148e44d7751428a0e07a10776b1c99`,
`debian/patches/CVE-2026-40354-post1.patch` in the Ubuntu source package).
That follow-up logs the path and compares the reopened file's inode and device
with the descriptor the app passed:

```c
// src/trash.c of upstream commit b5a23431ab148e44d7751428a0e07a10776b1c99
// https://github.com/flatpak/xdg-desktop-portal/blob/b5a23431ab148e44d7751428a0e07a10776b1c99/src/trash.c#L575-L615
target_path = xdp_app_info_get_path_for_fd (app_info,
                                            target_fd_in,
                                            0, NULL,
                                            NULL,
                                            error);
// ...
g_debug ("Trying to trash file at '%s' on host", target_path);
// ...
if (!(stx.stx_mask & GLNX_STATX_INO) || !(stx_in.stx_mask & GLNX_STATX_INO) ||
    stx.stx_ino != stx_in.stx_ino ||
    stx.stx_dev_major != stx_in.stx_dev_major ||
    stx.stx_dev_minor != stx_in.stx_dev_minor)
  {
    g_set_error_literal (error, G_IO_ERROR, G_IO_ERROR_INVALID_ARGUMENT,
                         "Cannot determine path on the host");
    return FALSE;
  }
```

The descriptor is on the document portal's FUSE view,
whose `st_ino` is replaced with the
FUSE virtual inode ([`document-portal/document-portal-fuse.c#L1264-L1277`](https://github.com/flatpak/xdg-desktop-portal/blob/11c8a96b147aeae70e3f770313f93b367d53fedd/document-portal/document-portal-fuse.c#L1264-L1277)),
and `target_path` names the same FUSE mount with another inode domain.
So every open form the sandbox can pass (regular writable fd or `O_PATH`) reaches this comparison
and fails there.
A static Flatpak permission narrow enough for one arbitrary chosen folder does not exist:
`xdg-music` with `~/Music` already covers the Music folder,
while another arbitrary folder would need `home` or `host`,
which open more of the home folder than the
player needs.
That is the owner's decision and no wider permission was added.

### Seen on 2026-12-31 with the code of that day

A new throwaway Ubuntu 24.04.5 machine through `mvm`
(`flatpak` 1.14.6,
`xdg-desktop-portal` 1.18.4 (Ubuntu 24.04's update),
`xdg-desktop-portal-gtk` 1.15.1-1build2)
built the Flatpak with `bin/build-flatpak-from-the-commit.ts` from commit `8bd9b5340e5`.
A folder chosen through the real GTK file dialog opened below the document portal
as `/run/user/0/doc/4b89a05/Chosen Tunes`.
Pressing Delete on its song did nothing:
the log showed `shortcut used key=Delete action="row-trash"` and no move and no message.
The cause was `named_paths::has_lent_song`,
which treated every path below `$XDG_RUNTIME_DIR/doc/`
as a lent song,
so the track menu hid Move to trash for a chosen folder as well.
That means the 2026-12-24 sentence "could not be moved to the trash" no longer holds on today's code;
it was hidden instead of refused.

The fix of 2026-12-31 does two things.
`has_lent_song` recognises only a song directly in its own document folder (`<doc-id>/<song>`),
so a chosen folder remains an ordinary folder with Move to trash in its menu.
Before asking the trash portal,
`move_to_trash` sees a document portal path with no host path
and answers `MoveFailure::ChosenFolder`.
The player then shows two sentences,
worded anew after the run:
"01 Morning.wav could not be moved to the trash:
this system does not tell the player where the folder you chose is.
Move the song in the file manager,
or keep your songs in the Music folder and open that."
The rebuilt Flatpak of commit `6a74fe0a2e5` (with `05581d370a9`)
left the song where it was,
showed the first wording in a window picture,
and logged `not moved to the trash: ChosenFolder`.
The portal log showed `GETXATTR ... user.document-portal.host-path` -> error 61 (no attribute)
and `OPEN ... RDWR`,
and no `TrashFile` call,
so the portal was not asked.

For the person:
move the file in the file manager,
or put it in `~/Music` and open that folder in the player.
