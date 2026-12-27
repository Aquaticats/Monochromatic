# macOS 15.8.5 FAT volumes answer "no such file" for a decomposed path from read_dir

## Symptom

On a FAT volume made with `hdiutil create -fs MS-DOS`,
`read_dir` gives every song name decomposed:
for `Track ü.flac` it returns `Track u\u{308}.flac` (bytes `54 72 61 63 6b 20 75 cc 88 ...`).
Reading the song through that path works,
but on macOS 15.8.5 (build 24H350,
Namespace `nscloud-macos-sequoia-arm64-6x14`):

- `NSFileManager`'s `trashItemAtURL:resultingItemURL:error:` answers
  `NSCocoaErrorDomain 4: The file “Track ü.flac” doesn’t exist.`;
- `mv` in a shell on the same path fails with
  `mv: rename /Volumes/T2206AA/music/Track u\u{308}.flac to /Volumes/T2206AA/music/moved-by-mv.flac: No such file or directory`;
- `renamex_np(..., RENAME_EXCL)` and plain `rename(2)` answer `ENOENT` (`NotFound`).

The same name written in composed form `Track ü.flac` (bytes `c3 bc`) moves to the trash and back.

## Root cause

The FAT driver is the macOS FSKit FAT module (`msdos`,
`fskit`).
Its source was not read;
this is observed behavior.
It stores and lists names decomposed,
but path operations that look up a name by the raw decomposed bytes answer "no such file";
looking up or creating the same name in composed form works.
`NSString fileSystemRepresentation` decomposes names,
so it gives the same failing bytes;
`NSString precomposedStringWithCanonicalMapping` composes them.

## Verification

Probe run `52056370823` tested the path from `read_dir` in `music`:
`move_to_trash` answered `Other("NSCocoaErrorDomain 4: The file “Track ü.flac” doesn’t exist.")`
for the decomposed path in all four cases,
plain `mv` failed with status `1` and the message shown in "Symptom",
and the composed path moved to `.Trashes/501/Track u\u{308}.flac`.
`read_to_string` on the decomposed path returned `first`.

Probe run `52057537470` tested fresh FAT volumes for all four cases
(a:
at once;
b:
another file took the name,
put back was `NameTaken`,
the other file was removed;
c:
the folder was removed and made again;
d:
both) in three scenarios:
`Track ü.flac` in `music`,
`Track ü.flac` in an accented folder `Albüm ü`,
and `Track ü q\u{308}.flac` where one letter composes and another cannot.
Every case returned `back=Ok(())`,
`place_exists=false`,
the composed track present with `text=Some("first")`,
and the folder listing held exactly the one entry again.
Cases b and d returned `Err(NameTaken)` while the other file held the name.

## What the package does

`package/trash-and-put-back/core-rust/src/mac.rs` calls Foundation and rename with the path as it came.
Only when the answer is "no such file" while `symlink_metadata` succeeds,
it tries once more with the composed paths
(`NSString precomposedStringWithCanonicalMapping`):
for `move_to_trash` with the composed song path,
and for `put_back` with both the place in `.Trashes` and the old path composed.
No other volume reaches the retry because its first call succeeds,
a file that is really gone fails `symlink_metadata` and stays an error,
and nothing is copied and no volume kind is checked.
The FAT test `system::tests::fat_there_and_back` takes its path from `read_dir`
and checks the whole way:
to the trash,
back,
a taken name,
and a folder made again.

## Upstream filing decision

This is Apple's FAT FSKit driver behavior.
An Apple Feedback Assistant report would need the owner's Apple account and is not filed here;
filing is the owner's decision.
