# Trash and put back

Moves a file to the system's trash and puts it back under its old name.
The library is `monochromatic_trash_and_put_back`.

```rust
//! Moves a file to the trash and puts it back (`src/example.rs`).
let trashed = monochromatic_trash_and_put_back::move_to_trash(path)?;
monochromatic_trash_and_put_back::put_back(&trashed)?;
```

## What each system does

- Linux:
  the freedesktop.org trash,
  through the `trash` crate.
  Putting back takes the newest item that came from the old path.
- Linux inside a Flatpak
  (the program finds `/.flatpak-info`):
  the desktop portal `org.freedesktop.portal.Trash`,
  because the sandbox's own data folder would hide the trash from the file manager.
  The portal has no way back,
  so putting back reads the person's trash,
  which needs the permission `xdg-data/Trash`:
  it takes the entry that appeared with the move,
  copies the file to its old name with its date and permissions,
  and removes the entry.
  Extended attributes are not copied.
  When that entry is not in the person's trash
  (another drive has its own),
  `Trashed::can_put_back` answers false.
  The portal answers only whether it moved the file,
  so a drive with no trash reads as any other failure.
  It takes no symbolic link and no file the program may not write.
  xdg-desktop-portal 1.21.1 of Ubuntu 26.04 also refuses every file below the document portal
  ([why](../../../doc/troubleshooting/xdg-desktop-portal-trash-refuses-files-of-document-portal-folders.md)).
- Linux inside a Flatpak,
  a file the portal answers it did not take,
  whose folder may be changed,
  the package puts into the person's home trash itself,
  by the freedesktop.org trash specification.
  That is one below the document portal,
  whose path outside the sandbox the portal writes on the file,
  or one a permission of the Flatpak shows under the path it has outside
  (`~/Music`,
  which
  [xdg-desktop-portal 1.20.4 refuses](../../../doc/troubleshooting/xdg-desktop-portal-1-20-4-refuses-to-trash-a-file-a-flatpak-holds-by-a-permission.md)).
  For the second kind the note records the path with no link in it,
  and a file on the sandbox's own file system,
  or below `/app`,
  `/etc`,
  `/run`,
  `/tmp`,
  `/usr` or `/var`,
  is not taken,
  except below `/run/media`,
  `/var/home`,
  `/var/media`,
  `/var/mnt` and `/var/run/media`.
  It makes the note first,
  under a name no other entry has,
  copies the file,
  forces the copy to the drive,
  and only then removes the original;
  whatever fails before that leaves the original where it was.
  A file of another drive goes into the home trash this way,
  not into that drive's.
  A full drive or a used-up quota answers `MoveFailure::TrashFull`.
  This is not done when the sandbox was not given the person's trash,
  or when the portal gave no answer in time,
  since it may still move the file.
- Windows:
  the Recycle Bin,
  through the `trash` crate,
  the same way.
- macOS:
  `NSFileManager`'s `trashItemAtURL:resultingItemURL:error:`.
  It needs no permission to control the Finder and says where the file went,
  so putting back moves exactly that file.
  The `trash` crate has a method for the same call but drops the place,
  which is why this package calls it itself.

A file that has taken the old name is never replaced:
Linux and Windows refuse through the crate,
macOS through `renamex_np` with `RENAME_EXCL`.
When the exclusive rename cannot do it (`ENOTSUP`,
or on FAT a `NotFound` while the file is still in the trash),
macOS asks again with both paths written through `NSString`'s `fileSystemRepresentation`,
and if the driver still refuses the exclusive rename,
makes an empty file under the old name,
which fails when the name is taken,
and renames the trashed file over that empty file of its own.
On macOS 15.8.5 a FAT volume gives every name decomposed from `read_dir`,
reading works with that name,
and both `NSFileManager`'s trash call and `rename(2)` answer "no such file" for it;
`mv` in a shell fails the same way
([why](../../../doc/troubleshooting/macos-fat-trash-put-back-rename-answers-not-found.md)).
The package makes the call with the path as it came,
and only when the answer is "no such file" while `symlink_metadata` says the file is there,
it makes the same call once more with the composed Unicode form
(`NSString precomposedStringWithCanonicalMapping`).
The same retry is used for the trash call and for the way back with both paths composed;
no other volume reaches it because its first call succeeds,
a file that is really gone also fails `symlink_metadata` and stays an error,
and nothing is copied or checked about the volume kind.
The old folder is made again when it is gone.

Should macOS move a file and not say where to,
the move still counts:
`Trashed::can_put_back` answers false,
and `put_back` answers `PlaceUnknown`.

Against the Finder's own delete,
a person may not get "Put Back" in the Finder's menu for the file
(the `trash` crate's documentation of its `NsFileManager` method says so of some systems),
and hears no sound.
The file can still be dragged out of the trash.

## What is not known

Putting a file back out of `~/.Trash`,
the trash of the start-up volume,
was not tried:
macOS guards that folder,
and the trials used other volumes,
whose trash is `.Trashes`.

## Tests

`cargo nextest run` in this folder.
The macOS tests make disk images of their own and touch no other trash.
The Linux and Windows tests touch no trash of the person's:
those of the Flatpak way play the portal on a `dbus-daemon` of their own,
need `XDG_RUNTIME_DIR`,
and need a build folder whose file system takes user extended attributes.
