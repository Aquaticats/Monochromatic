# macOS 15.8.5 cannot rename a trashed file back on a FAT volume when the names differ in Unicode form

## Symptom

On a FAT volume made with `hdiutil create -fs MS-DOS`,
`NSFileManager`'s `trashItemAtURL:resultingItemURL:error:` moves a file named `Track ü.flac` into `.Trashes/501`
under the decomposed name `Track u\u0308.flac`.

The file is in the trash and `lstat` on that path succeeds,
but putting it back with the raw path bytes fails:

- `renamex_np(..., RENAME_EXCL)` answers `-1`,
  `errno 2` (`ENOENT`,
  Rust `ErrorKind::NotFound`);
- the plain `rename(2)` with the same raw pair answers the same `-1`,
  `errno 2`;
- the file stays in `.Trashes/501` and the old folder exists.

It was first seen on the Namespace `nscloud-macos-sequoia-arm64-6x14` machine in workflow run `52041179051` (2026-12-27),
reproduced with diagnostics in runs `52047068982` and `52052803193`,
and confirmed again in run `52053322806`.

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
and the FAT driver answers `NotFound` for the rename with that raw pair.
None of the other macOS tests adopted for the player failed this way:
APFS,
HFS+ and exFAT put back the same file.

The FAT driver's `read_dir` returns the decomposed form `Track u\u{308}.flac` even for a file written under the
composed name `Track ü.flac` (printed in run `52053322806`,
bytes `54 72 61 63 6b 20 75 cc 88 ...`).
The player takes its paths from `read_dir`,
so a person playing songs from the player met the decomposed form everywhere and did not trigger this
composed-to-decomposed mismatch;
it showed in tests and callers that keep a composed path.

## Verification

Version under test:
macOS 15.8.5,
Build 24H350,
Namespace `nscloud-macos-sequoia-arm64-6x14`.
The probe workflow was on branch `probe/fat-trash-normalized-2026-12-27` (removed after the probe).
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
  `renamex_np` `ENOENT` and plain `rename` `ENOENT` for the raw byte paths.
- `create_new` of the old NFC name succeeds,
  then renaming the NFD trash path onto it answers `ENOENT`.
- `NSFileManager::fileSystemRepresentationWithPath` of the NSString leaves the two different forms unchanged.

The working catalog,
same volume:

- ASCII name to ASCII name;
- source and destination both NFD;
- `lstat`,
  `open` and reading the trashed NFD path.

The package test runs found that the normalized retry does not work from the trashed `.Trashes/501` source into
the recreated `music` folder:
`NSString fileSystemRepresentation` gave the same decomposed bytes `u cc 88` on both sides,
yet `renamex_np(RENAME_EXCL)`,
plain `rename` over a freshly claimed empty file,
and Foundation's
`moveItemAtURL:toURL:error:` all answered "no such file or directory" (runs `52053322806`,
`52053691346`,
`52054130628` and `52054716247`).

The repository test is `system::tests::fat_there_and_back` in
`package/trash-and-put-back/core-rust/src/mac_tests.rs`.
It failed without a copy path in runs `52041179051` and `52043806267`,
and fails with the normalized rename in runs `52052803193` and later probe runs.

## Verified workaround

`package/trash-and-put-back/core-rust/src/mac.rs` now tries the exclusive rename,
then the same exclusive rename with both paths rewritten through `NSString fileSystemRepresentation`,
then the claimed empty name and plain rename with the rewritten paths.
The copy fallback was removed.
On this volume all three still answer `NotFound`,
so `fat_there_and_back` fails and the rename-only way back is unfinished.

## What does not work

- Asking `renamex_np` with `RENAME_EXCL` for the raw NFD to NFC pair:
  `ENOENT`,
  even with the destination absent.
- Following with plain `rename` on the raw pair:
  the same `ENOENT`.
- Retrying after a second:
  the same `ENOENT`.
- Removing and recreating the old folder:
  the same `ENOENT`.

## Upstream filing decision

This is Apple's FAT FSKit driver behavior.
An Apple Feedback Assistant report would need the owner's Apple account and is not filed here;
filing is the owner's decision.
