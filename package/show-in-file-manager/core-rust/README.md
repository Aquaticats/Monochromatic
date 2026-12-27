# Show in file manager

Opens the folder holding a file in the system file manager with the file selected where the file manager can be told which file it is.
The library is `monochromatic_show_in_file_manager`.

The call returns at once.
The file manager that has to start and the session bus that may not answer wait on a worker thread of this crate's.
The answer goes to the caller's callback when it is known:
`Shown::Selected` when the file manager selected the file,
`Shown::FolderOpened` when only the folder opened,
or a `ShowError` when nothing opened.
A file manager that is already open is reused where it wants to be;
that is its own decision.

```rust
//! Opens the folder with the file selected (`src/example.rs`).
monochromatic_show_in_file_manager::show_in_file_manager(
    path,
    None,
    |answer| {
        let _ = answer;
    },
)?;
```

## Linux

Outside a Flatpak the crate calls `org.freedesktop.FileManager1.ShowItems` on the session bus
with the file as a `file:` address and the activation token as `startUpId`.
Every byte of the path outside the unreserved URI characters and `/` is written as `%XX`,
so spaces,
commas,
`#`,
`%`,
quotes and Japanese letters arrive unchanged.
Dolphin,
Nautilus,
Nemo,
Thunar,
Caja and other file managers serve that interface,
and the file manager decides whether to reuse an open window.
When more than one file manager offers this name (for example Strata and Dolphin beside one another),
the one that already owns the name on the session bus answers,
and when none does the session bus's activation picks among the installed `.service` files,
so the player never chooses.

Nautilus 1:46.4-0ubuntu0.2 on a private session bus under a headless Wayland compositor,
with a folder of two hundred files and one chosen whose name has spaces,
commas,
`#` and Japanese signs,
opened the folder with that hundred-and-first file selected and in view when it was not running.
With a Nautilus window already open on another folder,
the same `ShowItems` call opened the song's folder in a focused window with the same file selected and in view.

Inside a Flatpak (`/.flatpak-info` exists) the sandbox may not call `org.freedesktop.FileManager1`.
The crate instead calls `org.freedesktop.portal.OpenURI.OpenDirectory` on `org.freedesktop.portal.Desktop` with a descriptor to the file,
the empty parent-window string,
a unique `handle_token`,
and the activation token in `activation_token`,
then waits for the portal's `org.freedesktop.portal.Request.Response` signal.
What xdg-desktop-portal does with the descriptor was read in its source:
outside a Flatpak it resolves `/proc/self/fd` to the host path,
resolves a document-portal path to its host file,
and calls the host's `FileManager1.ShowItems` with the file URI and the activation token;
if no `FileManager1` service is there it falls back to opening the folder.
Inside a Flatpak it remaps the sandbox path through `/proc/<pid>/root/.flatpak-info`,
resolves a document-portal path to its host file,
and makes the same `ShowItems` call on the host.
The portal is therefore the only route from a Flatpak,
and the direct call is the shorter route outside one.

Where the call is missing or answers with an error (`STEP_BOUND` is twenty-five seconds,
D-Bus's own default call timeout),
`xdg-open` opens the folder as it did before with the activation token in `XDG_ACTIVATION_TOKEN`,
and the answer is `Shown::FolderOpened` or a `ShowError::CouldNotStart` when its exit status is not zero.
The message the player shows then says the folder opened,
not that the song was shown.
When the time runs out before the file manager answers,
nothing else opens and the answer is `ShowError::NoAnswer`,
which says the file manager did not answer.
The crate waits for the programs it starts and answers from their exit status;
one that still runs after two seconds (`XDG_OPEN_FOREGROUND_BOUND`,
for desktops whose `xdg-open` stays in the foreground) counts as opened,
and a detached thread keeps waiting for it only to reap it.

## macOS

macOS uses `open -R <path>`,
which asks Finder for the folder with the file selected and raises Finder.
It stays as it was:
it is already the system's selection call and shorter than reaching
`NSWorkspace`'s `activateFileViewerSelectingURLs` through the Objective-C runtime.
The crate waits for `open` to end and answers `Shown::Selected` only on a zero exit status;
any other status answers `ShowError::CouldNotStart` with the exit status and what `open` printed on its error output,
and a missing `open` answers `ShowError::CouldNotStart` with the start error.

On macOS 15.8.5 on `nscloud-macos-sequoia-arm64-6x14` (run 52062821630),
`open -R` answered `Shown::Selected` and Finder selected exactly the song for an ordinary name,
a space,
a comma,
`#`,
`%`,
an accented letter,
Japanese letters and a name starting with a hyphen.
On a FAT volume made with `hdiutil create -fs MS-DOS`,
`read_dir` gave the song name decomposed (`Track u\u{308}.flac`),
and `open -R` with that path answered `Shown::Selected` and Finder selected that song;
no retry with a composed name was needed.
A file that is gone and a folder that is gone answered `ShowError::CouldNotStart`
with `open`'s exit status and its complaint that the path does not exist,
never `Shown::Selected`.

## Windows

Windows starts `explorer.exe` with one raw `/select,"<path>"` argument through `Command::raw_arg`,
so the double quotes sit around the path alone and every name stays one argument:
spaces,
commas,
equals signs,
`&`,
`%`,
`#`,
apostrophes,
`(1)` and Japanese letters.
The crate waits for `explorer.exe` to end,
though it exits with status 1 even when the selection worked.
A file that is no longer there opens its folder instead,
and the answer is `Shown::FolderOpened`;
the file system is asked before Explorer starts,
because Explorer opens Documents for a missing path.

## Other systems

A system with none of these routes answers `ShowError::CouldNotStart` with
`no file manager is known for this platform`.

## Tests

`cargo nextest run` in this folder.
The Linux tests play `FileManager1` and the portal on a private `dbus-daemon` of their own
and record the folder opener instead of starting a real file manager;
they need `dbus-daemon` and `XDG_RUNTIME_DIR`.
No test touches the person's session bus.
The Windows tests check the raw command line text for the invented names
and,
on an interactive desktop,
ask a PowerShell process of their own which item Explorer selected
after opening the folder with and without another Explorer window open.
The macOS tests run only when `GITHUB_ACTIONS` is `true`,
because a Finder window or a permission question must never appear on a person's Mac;
otherwise the test prints that it was left out and returns.
On a runner they call the public function for every naming case,
ask Finder through `osascript` which files it selected and compare each selected path with the song
by device and inode,
make a FAT disk image with `hdiutil create -fs MS-DOS` and call the path `read_dir` gives on it,
and check that a gone file and a gone folder answer `ShowError::CouldNotStart`.

## Speed

`src/linux_tests.rs` times the `file:` address writer at two lengths of an all-escaped name with
`monochromatic-time-growth-with-input-size`,
so a writer that scans the path more than once fails the test.
The worker call returns before a held file manager answers,
which is checked by ordering,
not a clock.

Measured on a rented Google Cloud `c3-standard-8` (8 vCPUs,
32 GiB) on 2026-12-27,
in one run:
how many times as long the larger input took for four times the input:

- the file address writer:
  4.09 times

At four thousand escapes the writer took 343.64 to 372.696 µs;
at sixteen thousand escapes,
1.431957 to 1.483297 ms.

## Licence

LGPL-3.0-or-later.
The two texts a dependent of this crate needs are in `LICENSES/`.
