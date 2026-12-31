# monochromatic-disk-stored-names

Gives each named path the spelling its folders store on disk.

A file manager may hand a program a path spelled differently from the name on disk:
macOS Finder hands `u` with two dots where the volume stores `ü` as one letter,
and both Windows and default macOS volumes find `Music` under `MUSIC`.
The music player compares paths byte for byte with the names a folder listing gave it,
so the path it was handed has to become the names the disk stores first.

Symbolic links stay as they were named:
each part of the path is asked alone with `FSOPT_NOFOLLOW` on macOS,
so a linked folder keeps the name the link has.
On Linux a volume can resolve distinct Unicode spellings to the same file.
The listing supplies the spelling the music player will see.

## Use

```rust monochromatic-lint-skip-rustdoc
// any caller
use std::path::Path;
use monochromatic_disk_stored_names::stored_names;

let as_named = Path::new("/music/Trial One/Lied fu\u{308}r Tokyo.flac");
let on_disk = stored_names(as_named);
assert_eq!(on_disk.file_name().unwrap(), "Lied f\u{fc}r Tokyo.flac");
```

## What holds

`StoredNames` keeps the last parent folder's answer,
so the songs of one folder ask that folder's parts once and only each song's own part after that.

- A path part that answers is replaced by the name the folder stores.
- A part that does not answer keeps the spelling it was named with,
  and the rest of the path is still asked with the parts already answered.
- Symbolic links,
  also a link as the last part,
  keep the name they were named with.
- On macOS a part in plain ASCII is asked with `getattrlist` (`ATTR_CMN_NAME`,
  `FSOPT_NOFOLLOW`),
  which answers the case the volume stores.
  A part with any other letter takes the spelling of its folder's listing,
  read once for each folder,
  because exFAT stores every such name decomposed whatever it was named.
  Where two entries differ only in case (a case-sensitive volume),
  the exact name wins.
- On Windows `FindFirstFileW` answers the stored name of one part at a time.
- On Linux a non-ASCII UTF-8 name takes the spelling in the directory listing
  when one entry matches the requested device and inode.
  This handles ZFS volumes with Unicode normalization enabled.
  The original spelling stays if the lookup fails or several hard links share an inode.
  ASCII and non-UTF-8 names stay unchanged.
  ASCII case aliases on case-insensitive Linux mounts are outside this lookup.
- Other systems keep the supplied path.
