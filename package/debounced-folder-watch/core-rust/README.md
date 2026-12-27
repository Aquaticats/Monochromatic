# monochromatic-debounced-folder-watch

Watches one folder with all its subfolders
and reports a burst of changes as one:
the paths that changed,
or "everything" when it cannot say what changed.

It is for a program that keeps a picture of a folder
and looks again only at what changed.
It is not published to a registry.
The desktop music player uses it by path.

## Use

```rust monochromatic-lint-skip-rustdoc
// any caller
use monochromatic_debounced_folder_watch::{Change, FolderWatcher, IgnoredFolders};

let mut watcher = FolderWatcher::new(IgnoredFolders::NONE, |change| match change {
    Change::Everything => println!("look at the whole folder"),
    Change::Paths(paths) => {
        for (path, structural) in paths.sorted() {
            println!("{} {structural}", path.display());
        }
    }
});
if let Some(watcher) = watcher.as_mut() {
    watcher.watch(std::path::Path::new("/home/me/pictures"));
}
```

## A folder the program reads itself

A program that walks the whole folder anyway calls `watch_as_read` instead of `watch`,
and tells the `KnownFolders` it gets back of each folder before it lists it:

- on Linux each told folder is watched by itself,
  so the watcher reads no folder,
  and a folder that appears later is watched with everything below it;
- on macOS and Windows the tree is registered in one request (FSEvents and `ReadDirectoryChangesW`),
  so a folder below the watched root is watched already and `about_to_list` answers true while that watch stands;
  when the root watch was refused,
  `about_to_list` answers false and asks nothing more per folder:
  the one answer is kept for the whole walk;
- on Linux a refused root only covers the root's own line:
  a folder in its own watch table,
  or below a tree watched after it appeared,
  answers true also when the root watch was refused;
- no "everything" report follows the registration,
  because every listing is made under a watch that already stands.

A folder that is never told is not watched on Linux.
A program that follows single folders and nothing below them calls `watch_as_read_only_named_folders` instead:
then a folder that appears later adds no watch at all,
and the program's next walk watches it by naming it in `about_to_list`.

## What it reports

- A report comes after half a second without a further change,
  and after five seconds at the latest while changes keep arriving.
- `Change::Paths` is the union of the named paths.
  Each has a flag:
  true when an entry appeared,
  disappeared or was renamed there,
  so a folder's contents have to be read again;
  false when a file was only written.
  On macOS a write to a file made moments earlier reads as "appeared".
- `Change::Everything` comes once after each successful `watch`,
  because a change made while the watch was still being registered is not seen,
  and whenever events were lost:
  the system's queue overflowed,
  the watcher reported an error,
  or more than `MAX_DIRTY_PATHS` paths were named.
- Reads are never changes,
  so a program that walks the folder after a report causes no further report.
- A watch that fails is logged and reports nothing.

## Threads

`watch` and `unwatch` only send a request and return.
Registering a watch walks every folder,
which takes tens of seconds for a million files,
and happens on a thread of the watcher's own.
The callback runs on another thread of its own.
Dropping the watcher asks the threads to stop and does not wait for them.
`wait_until_handled` waits until so many `watch` and `unwatch` requests have been handled.
`new` answers `None` when the system gives no watcher.

## Ignored folders

`IgnoredFolders` asks the program about folder names:

- `anywhere`:
  a path holding such a name is not reported,
  also when the name stands above the watched folder.
- `below_the_watched_folder`:
  only the part below the watched folder counts,
  so a folder of that name that is watched itself is reported like any other.

`lies_in_a_folder_below` answers the second question for a program's own walk of the folder.

## Systems

The raw events come from the `notify` crate:
inotify on Linux,
FSEvents on macOS,
`ReadDirectoryChangesW` on Windows.
