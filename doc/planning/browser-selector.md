# Browser selector

The implementation is in `package/browser-selector/desktop-app`.
The package builds and passes its tests.

## First release scope 2026-11-17T16:35:12-05:00

Build a minimal Slint browser and profile picker for Linux and verify it on KDE.
Use the repository's Rust and Slint build pattern and system GIO for desktop application integration.
The user selects the installed chooser as the default web browser for HTTP and HTTPS in KDE.
Set `text/html` and `application/xhtml+xml` for the chooser in KDE's File Associations settings.
Show the picker for every open request,
including when there is only one eligible browser.

The desktop entry should advertise `x-scheme-handler/http`,
`x-scheme-handler/https`,
`text/html`,
and `application/xhtml+xml`.
The last association includes `.xhtml` and `.xht` files.

## Desktop evidence 2026-11-17T16:35:12-05:00

On the KDE Wayland test machine,
`gio mime` reported Firefox ESR as the HTTP and HTTPS default
and Firefox ESR Safe Mode as the HTML default.
The file association list also included editors.
The chooser needs browser discovery even when the input is a local file.
The browser setting in Plasma 6.8.3 writes the two URL scheme associations.
[Plasma default browser component][plasma]

Codex probed ordinary HTML and XHTML content under both `.html` and `.htm` in a disposable fixture.
`xdg-mime query filetype`,
`gio info`,
and `file --mime-type` returned `text/html` for ordinary HTML
and `application/xhtml+xml` for XHTML.
KDE verification will exercise both kinds of file associations
and both URL schemes in a disposable profile.

The [terminal's Slint build](../../package/terminal/app/build.rs) provides the markup compilation pattern.
The [file manager's Cargo lockfile](../../package/file-manager/app/Cargo.lock) records the `gio` dependency.
`pkg-config --modversion gio-2.0 gio-unix-2.0` reported `2.90.1` for both on the test machine.

## Browser and profile choices 2026-11-17T16:40:02-05:00

Discover installed browsers through GIO.
Show a plain choice for each browser and separate choices
for named profiles discovered in Firefox,
Firefox ESR,
Firefox Developer Edition,
and Helium.
The plain choice uses the browser's registered desktop entry.
A named choice opens the same target with explicit profile arguments.

Firefox provides legacy profile names and paths in `profiles.ini`.
Its current profile manager also stores named profiles in SQLite group databases.
Include both kinds of profiles in the picker.
Use system SQLite in read-only mode for profile names and paths.
`pkg-config --modversion sqlite3` reported `3.54.1` on the test machine.
The installed Firefox variants have distinct remoting names
and can share a profile inventory.
Use evidence from Firefox's per-install defaults and profile
compatibility metadata to determine which Firefox can open a profile.
[Mozilla profile architecture](https://firefox-source-docs.mozilla.org/toolkit/profile/index.html)

All three installed Firefox variants accept `--profile PATH --new-tab URI` according to `--help` in a disposable home.
Codex checked each installed revision's startup code for path-based forwarding to an already running instance.

Helium uses Chromium's profile storage.
The installed wrapper forwards arguments to Helium.
In a disposable headless run,
Helium opened an HTML file whose name contained spaces and `#`.
It stored the requested profile directory in `Local State` under `profile.info_cache`.
[Chromium user data directory](https://chromium.googlesource.com/chromium/src/+/HEAD/docs/user_data_dir.md)

## Picker behavior 2026-11-17T16:40:02-05:00

Use one window with the incoming target and a list of browser and profile choices.
Open the selected target on click or Enter.
Support the arrow keys for selection and Escape to close.
Show an error when there are no available browsers,
or when the selected launch fails.
Use the desktop entry's `%u` argument for a single URL or file per invocation.

The package will live at `package/browser-selector/desktop-app` and follow the existing desktop packages' `mise` tasks.
Install its binary and desktop entry under the user's local install directories.
The desktop environment owns default application changes.
Test registration and removal in a disposable KDE profile.

## Verification before delivery 2026-11-17T16:44:59-05:00

Check that each selected browser receives the exact target in the selected profile.
Use disposable profiles to verify both Firefox storage formats and Helium with cold and running browser instances.
Run the Slint picker in a nested desktop to exercise keyboard and pointer input.
Use separate fixtures for the default applications so verification preserves the desktop's active associations.

[plasma]: https://github.com/KDE/plasma-workspace/blob/v6.8.3/kcms/componentchooser/components/componentchooserbrowser.cpp

## Cargo trust approval 2026-11-17T17:33:49-05:00

The user approved exact-version trust exceptions after `cargo-shadow` refused the new lockfile.
All five versions were already present in `package/terminal/app/Cargo.lock`.
The published source files and original manifests matched the Git blobs at the commits recorded by Cargo.
The package manifests generated by Cargo and generated lockfiles were outside the source comparison.

- `dlib@0.5.3` changed publisher.
  Its source matches the upstream version bump.
  [Release commit][dlib]
- `icu_locale_fallback@2.4.0` and `icu_locale_fallback_data@2.4.0` changed publisher.
  Both match a verified commit in the Unicode ICU4X repository.
  [Release source][icu]
- `tiny-skia@0.12.0` and `tiny-skia-path@0.12.0` changed repository URLs.
  GitHub redirects the prior URL to the Linebender repository,
  and both packages match the version tag.
  [Release source][tiny-skia]

[dlib]: https://github.com/elinorbgr/dlib/commit/ab1a79fd8b92a331a5f123be9e1dcbbcbd48dbf8
[icu]: https://github.com/unicode-org/icu4x/commit/031d9e89f6a3fd26a14491e090729d46094328fd
[tiny-skia]: https://github.com/linebender/tiny-skia/tree/v0.12.0

## Verification results 2026-11-17T17:43:00-05:00

Codex ran the package's `lint`,
`test`,
`build`,
`install`,
and `uninstall` tasks under the repository toolchain.
All four nextest cases passed.
File Enforcer found no generated-file drift.
On a nested Wayland session hosted by KDE,
the installed release showed the chooser in light and dark,
launched the exact escaped URL with the selected Firefox profile,
handed a local HTML path through GIO,
and closed on Escape without dispatch.
`gio mime` set and restored all four defaults in disposable XDG data.
Activation in KDE System Settings remains a user action.

Firefox,
Firefox ESR,
Firefox Developer Edition,
and Helium opened the cold and warm loopback HTTP targets in the selected disposable profiles.
Developer Edition's default fixture failed with `Failed to launch tab subprocess @FSC::SFNS::Recv (Error:0)`.
The passing run set
`dom.ipc.forkserver.enable` to `false` in the fixture profile and waited for startup before choosing the second target.
Some content subprocesses still exited on signal 11 during the passing run.
The selector does not change browser preferences.

## Helium wrapper discovery 2026-11-18T11:25:50-05:00

Codex reproduced the missing profiles with the user's `helium.desktop` override and with a disposable launcher.
Both had fixed arguments before `%U`.
The installed picker showed the plain Helium row and omitted both named profiles.
The updated release showed both profiles from the user's `Local State`.
A disposable click test confirmed that the wrapper received its fixed argument,
selected profile key,
data root,
and exact URL.
Firefox channel detection still derives the installation from its executable.

## Startup budget for issue 6449 2026-12-24T22:04:21-05:00

**Written by Claude**,
from the owner's decisions and measurements on the owner's machine.
The design under "Proposed design" has no owner acceptance yet.

### Owner decisions

- "Budget:
  20ms from calling it to everything showing on this machine under everything heavily loaded conditions."
- "I believe spawning a fresh process per link in fact can.
  And I'm setting that in stone."

### What was measured

All runs used a hidden nested Wayland session while other work loaded the machine.
"Handed over" means the compositor confirmed that it processed the complete first frame.

- The installed picker was built on 2026-12-02,
  before the color fix of 2026-12-15 was committed.
  Its first frame took 178 to 891 ms over 7 launches.
- The picker built from `main` took 192 to 1096 ms over 7 launches alternated with those.
  The color fix does not make it faster.
- A trace of the installed picker counted 707 `openat` calls before its first frame.
  Font files and font settings account for most of its file lookups.
  It also starts `dbus-send`,
  `gsettings` and `fc-match` after its window object exists and before the first frame.
- A throwaway static program copied a saved picture of the list,
  drew a link-sized strip from saved glyphs and handed the frame over.
  With the program and its data in `$XDG_RUNTIME_DIR`,
  80 of 80 launches took 20 ms or less (median 3.0 ms,
  slowest 9.6 ms).
- The same program started from the home file system,
  after its file was dropped from memory,
  made 20 ms in 0 of 40 launches (median 42.0 ms).
  The probe ran at the lowest disk priority,
  so a real launch may wait less.

### Proposed design

- One small static program per link,
  with no Slint,
  winit,
  font lookup or helper program before the first frame.
- The program,
  the browser list and a ready-drawn picture in dark and light live in `$XDG_RUNTIME_DIR`.
- A short job prepares those files at login and when browsers,
  profiles or the color scheme change,
  then exits.
- The first frame is the saved picture plus the link.
  Accessibility and a check of the browser list follow after it.
- An automated test times the complete first frame and fails over budget.

### Limits and unknowns

- The displays refresh at 60 Hz without variable refresh,
  so a finished frame can wait up to 16.7 ms for the next refresh.
  Time to the visible screen has not been measured.
- The probe does not discover browsers,
  handle input or expose accessibility.
- Files in `$XDG_RUNTIME_DIR` can be swapped out under memory pressure.
- When the preparation job has not run,
  links still have to open from the copy on disk.
