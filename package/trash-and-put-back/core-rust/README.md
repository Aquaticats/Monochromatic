# Trash and put back

Moves a file to the system's trash and puts it back under its old name.
The library is `monochromatic_trash_and_put_back`.

```rust
// src/example.rs
let trashed = monochromatic_trash_and_put_back::move_to_trash(path)?;
monochromatic_trash_and_put_back::put_back(&trashed)?;
```

## What each system does

- Linux:
  the freedesktop.org trash,
  through the `trash` crate.
  Putting back takes the newest item that came from the old path.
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
On a volume without that rename (`ENOTSUP`,
FAT for one),
macOS first makes an empty file under the old name,
which fails when the name is taken,
and renames the trashed file over that empty file.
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
The Linux and Windows tests touch no trash at all.
