# The desktop music player on a real Windows laptop

## What was tried

The player of the branch `feat/music-player-cache-in-the-music-folder`,
at commit `5b41a06523c`,
on the laptop reached with `ssh x13-win`
(Windows 11 IoT Enterprise LTSC,
version 10.0.26100.10251,
x86_64),
on 2026-12-23 in the laptop's local time.
It is built with `nightly-2026-12-23` for `x86_64-pc-windows-msvc`,
the MSVC linker,
CMake and Ninja of the installed Visual Studio Community 2026,
and the installed cargo-nextest 0.9.140.
The release workflow names cargo-nextest 0.9.148.

Every file the player was given is invented:
sine tones at about -84 dBFS,
so that nothing could be heard.

## Build

The release build works:
`cargo build --release --locked` finished in 11 min 22 s
(the test build ran beside it) and made one `music-player.exe` of 28,703,232 bytes.

## Test suite

### The test suite does not compile on Windows

`cargo nextest run --locked --no-fail-fast` ran no test:
`music-player (lib test)` stops with nine compile errors.
Every one is test code that uses Unix-only parts of the standard library without `#[cfg(unix)]`.
All paths are below `package/music-player/desktop-app/src/`.

- `drive_answer_tests.rs:16`:
  `use std::os::unix::fs::PermissionsExt`.
- `drive_answer_tests.rs:29` and `:38`:
  `Permissions::from_mode`.
- `drive_answer_tests.rs:78` and `:79`:
  `std::os::unix::fs::symlink`.
- `drive_answer_controller_tests.rs:199` and `:209`:
  the same.
- `controller_restore_tests.rs:901`:
  the same.
- `controller_music_folder_tests.rs:1430`:
  the same.

A person using the player meets none of this.
The release workflow runs these tests before it builds the Windows programs,
so a release from this branch would stop there.

### With those nine places changed on the laptop only

To learn what the rest does,
the clone on the laptop,
and nothing in this repository,
was changed:
the Unix symlink calls became `std::os::windows::fs::symlink_file`,
and the two permission changes became `icacls` deny and remove.
Then 1970 tests ran:
1950 passed,
20 failed,
6 were skipped.
That run was in the `ssh` session.
The tests that depend on a locked folder or on timing were run again in the logged-in session,
on their own,
by a task without administrator rights.

#### Failures that stand, and their causes

None of these is something a person meets as such.

- Ten tests of `music_folder_cache_tests.rs` (lines 155 to 304):
  `cache_folder_for` (`music_folder_cache.rs`) returns the canonical path,
  which on Windows begins with `\\?\`,
  and the tests expect the path without it.
- `folder_write_failure_tests.rs:458` and `:612`,
  and `music_folder_library_service_tests.rs:425`:
  they make errors from Linux error numbers (13 and 28),
  which mean something else on Windows.
  Behind the third one is a real difference:
  outside Linux `gather_folder_write_failure_facts` (`folder_write_failure_facts.rs:772`) always says `Other`,
  so on a full drive a person on Windows gets the general text with the system's reason,
  not the full-drive text.
  The package's README says so.
- `drive_answer_tests.rs:50`:
  Linux error number 5 is "access denied" on Windows.
- `drive_answer_controller_tests.rs:129`,
  `:174` and `:184`:
  the test renames the library folder while its controller plays a file in it,
  and Windows answers "Access is denied".
- `controller_music_folder_tests.rs:186`:
  the test makes the folder read-only only under `#[cfg(unix)]` (lines 1076 to 1089),
  so on Windows the write works and the failure it waits for never comes.
- `controller_flow_tests.rs:646`:
  one unplayable report where none is expected.
  My reading,
  not proven,
  is the mixed separators of `root.join("A/2.wav")` on line 645.

#### Failures that came from how the tests were run

- `drive_answer` tests with a locked folder failed over `ssh` and passed in the logged-in session:
  the administrator's `ssh` session reads past the deny rule.
- `search_scale_tests` for 100,000 and 1,000,000 names went over their time bar with the release build beside them,
  and passed on their own.

## What a person on Windows meets

Ranked by how much it gets in the way.

1. The open folder is renamed while the player runs,
   and the player does not notice.
   The list stays as it was for the fifteen seconds and more that were watched,
   and nothing says the folder is gone.
   A press on a track then answers `01 - Lantern Tide.flac can't be played.`
   and marks the row `Can't be played`.
   The same folder missing at a start is told well:
   `The folder “library” is not there right now.`,
   and it opened by itself when the folder was put back.
2. The drive is detached while a track plays,
   and the window does not say so.
   The playing track went on,
   and `Next` played the following one too,
   from what had been read ahead.
   The rows lost their length and peak,
   and more than ten seconds after the drive came back under its letter they had not returned.
   The log records that the listening state could not be written
   and that the folder could not be read.
   The Settings line for this was not looked at.
3. The window can be made so short that controls are cut off.
   At 556 by 640 pixels (150 % scaling) no track row is left,
   and the last playback mode,
   `Shuffle all`,
   is outside the window.
   `ui/app_window.slint` sets a smallest width (360px,
   line 34) and no smallest height.
4. A full drive is told with the general text,
   not the full-drive text
   (read from the code and its test,
   not produced on a drive;
   see the test failures).
5. Small things seen in the pictures:
   - With a long title,
     the playing track's folder name breaks into two short lines,
     `Amber` over `Harbour`.
   - The menu says `Move to trash`,
     and the message `to the trash`,
     where Windows says Recycle Bin.
   - A folder the account may not read is left out of the folder list without a word.
     The log says `Access is denied`.

The Permissions page shows its title and nothing else.
That is what `ui/permissions_page.slint` draws (decision D152),
so it is no fault.

## What works

- The window in its states:
  with tracks,
  the folder list,
  without a folder,
  with the folder gone at a start,
  Settings and Permissions,
  narrow and wide.
  Letters and spacing are clean at 150 % scaling.
  A long title is cut with an ellipsis in its row.
  At a width of 200 pixels,
  forced by the test and below the window's stated smallest width,
  everything is cut off;
  this is not a state a person is meant to reach.
- A library on an NTFS and on an exFAT virtual disk.
- `Move to trash` moves the file into the `$RECYCLE.BIN` of that disk,
  on both file systems,
  and `Undo` brings it back.
  On exFAT the small `$I` record stayed in the bin after `Undo`.
- The same disk under another letter (`T:` then `V:`,
  the folder given at the start):
  the lengths and peaks were there,
  and the track and position that had been playing were taken up again,
  paused.
  They travel in the folder's own `.monochromatic-music-player`.

## How the desktop part was done

The release build ran in the logged-in session,
started by scheduled tasks,
with `USERPROFILE` pointing into the audit's own folder.
That moved the player's settings and the Music folder it falls back to,
so it never saw the person's library or settings.
Pictures are of the player's window alone (`PrintWindow`).
Buttons were pressed through UI Automation,
and rows through mouse messages posted to the player's window.
No system-wide key or mouse input was sent.

## Not tried

- Titles with accents and Chinese or Japanese characters were in the library
  but were never on screen in a picture.
- A drive made with `subst`.
- A start with a saved folder on a letter that is no longer there
  (left out on purpose while a fault about missing paths is being mended elsewhere).
- Listening to the output,
  real removable hardware,
  and the GNU and arm64 builds.
