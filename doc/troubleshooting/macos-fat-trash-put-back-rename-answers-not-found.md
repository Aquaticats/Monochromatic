# macOS 15.8.5 cannot rename a trashed file back on a FAT volume when the names differ in Unicode form

## Symptom

On a FAT volume made with `hdiutil create -fs MS-DOS`,
`NSFileManager`'s `trashItemAtURL:resultingItemURL:error:` moves a file named `Track ü.flac` into `.Trashes/501`
under the decomposed name `Track u\u0308.flac`.

The file is in the trash and `lstat` on that path succeeds,
but putting it back under the precomposed name the person sees fails:

- `renamex_np(..., RENAME_EXCL)` answers `-1`,
  `errno 2` (`ENOENT`,
  Rust `ErrorKind::NotFound`);
- the plain `rename(2)` answers the same `-1`,
  `errno 2`;
- the file stays in `.Trashes/501` and the old folder exists.

It was seen on the Namespace `nscloud-macos-sequoia-arm64-6x14` machine in workflow run `52041179051` (2026-12-27),
and reproduced with diagnostics in run `52047068982`.

## Root cause

The FAT driver is the macOS FSKit FAT module (`msdos`,
`fskit`).
Its source was not read;
this is observed behavior,
not a source trace.

The program on `nscloud-macos-sequoia-arm64-6x14` printed:

```text
ProductVersion: 15.8.5
BuildVersion: 24H350
landed path: .../.Trashes/501/Track u\u0308.flac [ ... 0075 0308 ... ]
input name:  Track ü.flac [ ... 00FC ... ]
PROBE rename_keeping_others err kind=NotFound raw=Some(2)
  place="/Volumes/T2207FAT/.Trashes/501/Track u\u{308}.flac"
  original="/Volumes/T2207FAT/music/Track ü.flac"
PROBE claim create ok to="/Volumes/T2207FAT/music/Track ü.flac"
PROBE claim rename err kind=NotFound raw=Some(2)
  from="/Volumes/T2207FAT/.Trashes/501/Track u\u{308}.flac"
  to="/Volumes/T2207FAT/music/Track ü.flac"
```

The probe was run in workflow run `52046637543` and the diagnostic test in run `52047068982`.
Things that were ruled out in that workflow:

- the folder being removed and made again right before the rename;
- a plain ASCII name (`Plain.flac`);
- a rename across folders on the FAT volume;
- the `.Trashes` folder as the source;
- the same call one second later;
- copying the trashed file's bytes and removing it after.

All those succeeded when source and destination names had the same Unicode form,
and in a direct C probe whose `NSString fileSystemRepresentation` normalized both sides.
Rust passes the source path from the trash as `u` plus `U+0308` and the old path as `U+00FC`,
and the FAT driver answers `NotFound` for the rename with that pair.
None of the other macOS tests adopted for the player failed this way:
APFS,
HFS+ and exFAT put back the same file.

## Verification

Version under test:
macOS 15.8.5,
Build 24H350,
Namespace `nscloud-macos-sequoia-arm64-6x14`.
The probe workflow is in branch `probe/fat-trash-put-back-2026-12-27` (removed after the probe).
Its Objective-C program creates a 40m `MS-DOS` image with `hdiutil`,
calls
`trashItemAtURL:resultingItemURL:error:`,
prints the UTF-16 code units of the input and landed names,
then tries `renamex_np` with `RENAME_EXCL`,
`create(O_EXCL)`,
and plain `rename`.

The failing catalog:

- NFC input name,
  landed NFD in trash,
  destination NFC:
  `renamex_np` `ENOENT` and plain `rename` `ENOENT`.
- `create_new` of the old NFC name succeeds,
  then renaming the NFD trash path onto it answers `ENOENT`.

The working catalog,
same volume:

- ASCII name to ASCII name;
- source and destination both NFD;
- `lstat`,
  `open` and reading the trashed NFD path;
- copying the trashed bytes to the claimed NFC path,
  checking them byte for byte,
  syncing,
  then removing the trashed file.

The repository test is `system::tests::fat_there_and_back` in
`package/trash-and-put-back/core-rust/src/mac_tests.rs`.
It failed in runs `52041179051` and `52043806267` without the copy path and passes with it.

## Verified workarounds

`package/trash-and-put-back/core-rust/src/mac.rs` now treats a `NotFound` from `renamex_np` while the trashed file
still exists like the `ENOTSUP` case,
then in `move_onto_a_claimed_name` treats a `NotFound` from the plain rename
the same way and calls `copy_onto_claimed_name`.
That creates the empty claimed name with `create_new`,
copies into it,
checks length and bytes by reading both files back,
syncs the copy,
and only then removes the trashed file.
If any step fails the incomplete destination is removed and the trashed file stays where it was.
The tradeoff is that this path is a copy rather than a rename,
so it takes twice the I/O on a FAT volume and does not preserve extended attributes.

## What does not work

- Asking `renamex_np` with `RENAME_EXCL` for the NFD to NFC pair:
  `ENOENT`,
  even with the destination absent.
- Following with plain `rename`:
  the same `ENOENT`.
- Retrying after a second:
  the same `ENOENT`.
- Removing and recreating the old folder:
  the same `ENOENT`.

## Upstream filing decision

This is Apple's FAT FSKit driver behavior.
An Apple Feedback Assistant report would need the owner's Apple account and is not filed here;
filing is the owner's decision.
