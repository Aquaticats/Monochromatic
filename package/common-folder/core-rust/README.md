# monochromatic-common-folder

Says which one folder holds all the named files and folders,
and says that no folder does when they are on different drives.
It reads no disk:
the caller gives the paths,
says which of them are folders,
and gives the mount points.

## Use

```rust monochromatic-lint-skip-rustdoc
// any caller
use std::path::{Path, PathBuf};
use monochromatic_common_folder::{Named, common_folder};

let named = [
    Named { path: Path::new("/home/x/Music/a/1.flac"), is_folder: false },
    Named { path: Path::new("/home/x/Music/b"), is_folder: true },
];
let mount_points = [PathBuf::from("/")];
assert_eq!(common_folder(&named, &mount_points), Some(PathBuf::from("/home/x/Music")));
```

## The rule

- A file counts as the folder it is in;
  a folder counts as itself.
- The answer is the deepest folder that holds all of those,
  compared folder name by folder name:
  `Music` and `Musicals` share nothing but their parent.
- The drive of a folder is the longest mount point that holds it.
  Folders on different drives have no common folder,
  also when the file system has a folder above both.
- Paths are absolute and hold no `..`;
  links are not followed.
- Nothing named:
  no folder.

## The table of cases

[`src/cases.json`](src/cases.json) holds the cases,
so that another program that follows the same rule
(the Android app,
over its own document ids) runs the same table.
Each case has a `name`,
the `mounts`,
the `named` entries as `{"file": …}` or `{"folder": …}`,
and `opened`:
the answer,
or `null` for no folder.
