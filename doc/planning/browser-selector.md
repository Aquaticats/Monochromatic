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

The [terminal's Slint build](../../package-paused/terminal/app/build.rs) provides the markup compilation pattern.
The [file manager's Cargo lockfile](../../package-paused/file-manager/app/Cargo.lock) records the `gio` dependency.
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

## Startup budget for issue 6449 2026-12-24T22:20:44-05:00

**Written by Claude**,
from the owner's decisions and measurements on the owner's machine.
The owner accepted the client and server with Slint on 2026-12-24.

### Owner decisions

- "Budget:
  20ms from calling it to everything showing on this machine under everything heavily loaded conditions."
- "I believe spawning a fresh process per link in fact can.
  And I'm setting that in stone."
- On preparing files with a job at login:
  "Use Bazel service architecture.
  We accept first launch lag on a new boot."
- On replacing Slint:
  "What's going on with Slint?
  Investigate that first."
- On installing the picker from current `main` meanwhile:
  "Wait for the new picker".
- On building it with Slint as a client and a server:
  "1,
  and check ways to cut down on Slint overhead more."
- On how long the idle server stays:
  "And follow Bazel's 3h rule."
- On other systems:
  "We're planning to support Win and Mac for the picker too."
- On timing real windows on the desktop:
  "I believe you have nested wayland session?"

### What was measured

All runs used hidden sessions while other work loaded the machine.

- The installed picker was built on 2026-12-02,
  before the color fix of 2026-12-15 was committed.
  Its first frame took 178 to 891 ms over 7 launches.
- The picker built from `main` took 192 to 1096 ms over 7 launches alternated with those.
- Slint's cold start is slow because it waits for system font discovery:
  see [the Slint cold start record](../troubleshooting/slint-cold-start-waits-for-system-font-discovery.md).
  With one supplied font a fresh Slint process took 19 to 148 ms (median 48 ms) over 10 launches,
  against 99 to 479 ms (median 236 ms) with the system fonts.
- Supplying the interface font in the picker was built,
  measured and taken out again on 2026-12-25.
  The picker without a server showed its window in 36 ms at the median in place of 83 ms,
  but the server's first window took 338 ms in place of 307 ms in the one session measured.
  Why reading fontconfig's settings took so much longer in that session is not known.
  The first link after a start or after three idle hours stays slow,
  which the owner accepted for the first one after a boot
  ("We accept first launch lag on a new boot.").
- A Slint process that was already running opened windows in a hidden KWin with a cache folder of its own.
  KWin reported 37 of 38 windows shown within 20 ms of the request (median 6.4 ms,
  slowest 27.4 ms).
  The picker's own work was at most 4.6 ms per window.
  The machine was quieter then:
  the picker waited 0.3 ms at the median for a processor,
  against 49 ms in an earlier run.
  Later the same evening,
  with a load average of 85 on 30 processors,
  it was 30 of 39 (median 11.8 ms,
  slowest 40.4 ms).
  The budget is not shown to hold under heavy load.
- Three earlier runs are withdrawn as evidence about KWin
  (30 of 31,
  15 of 39 and 6 of 33 windows within 20 ms).
  Their hidden KWin shared the owner's cache folder but not the settings folder,
  so KDE's application database was rebuilt on KWin's main thread at most windows.
  A test with a hidden KWin gives it its own `XDG_CACHE_HOME`.
- The runs stood in the cgroup slice for agent work,
  whose processor weight was 100 against 10000 for the slice of the owner's applications.
- A fresh static program with its files in memory reached its own code in about 1 ms at the median.
  After its file was dropped from memory,
  that took about 31 ms at the median,
  at the lowest disk priority.

### Design

- Client:
  a small program,
  started fresh for each link.
  It loads only the C library and the compiler's runtime library.
  It sends the link to the server.
  As Bazel's client does,
  it starts the server when none is running or when the running one has another version.
- Server:
  the picker with Slint,
  kept running after the first link.
  It keeps fonts and the browser list loaded,
  follows changes to browsers,
  profiles and the color scheme,
  and opens one window per link.
- The server stops after 3 idle hours,
  as Bazel's does by default.
  The next link then starts it again and is slow.
- The client starts the chosen browser itself and then exits,
  as `bazel run` leaves starting the program to its client.
  The browser then does not belong to the server,
  so stopping the server never closes it.
- How a server is started (through the service manager where there is one,
  plainly where there is none,
  then waiting until it answers) is one call of the library `starting-and-watching-programs`.
  The Git wrapper starts its commit service through the same call.
- The server keeps in memory what a link needs:
  its own pages and the client's file with the libraries it loads,
  so that neither program waits for the disk,
  also after hours without a link.
  On 2026-12-25T09:49:17Z the client's file is built:
  the release client is 920,984 bytes and the server locks its 921,600 bytes in 4,096-byte pages,
  releasing an old file and taking a new one over when an update replaces it.
  The loader,
  the C library and libgcc_s are not locked.
  The server's own memory is built too:
  after each closed window,
  and after the browser list was read again,
  the server locks its private memory,
  and small helper programs lock the pages of its files,
  because the limit for locked memory counts for each process.
  In the test that takes everything the kernel gives up,
  the next window took at most 8 major faults,
  a bound that allows a page it newly touched,
  against 239 without the server's own lock and 208 without the helpers.
- Other systems:
  Windows and macOS come later and are not built yet.
  What is only for Linux stands behind functions whose names and types do not say Linux:
  the connection,
  finding browsers,
  starting them,
  the color scheme and window focus.
  On Linux the connection is an abstract Unix socket,
  which is gone when its process dies.
  Suggested for macOS is a socket file in a private folder,
  with the Git wrapper's code for replacing a dead server's file moved to the shared library then,
  and for Windows a named pipe.
- An automated test times the whole path from starting the client to the shown frame,
  in a hidden session.

### Limits and unknowns

- The budget holds on the owner's computer for a server in use,
  measured in a hidden KWin.
  On 2026-12-25 between 08:55 and 08:58 -05:00,
  with `some avg10` of `/proc/pressure/io` between 29 and 44,
  60 links to a waiting server were shown after 4.7 ms at the median.
  59 of them took less than 20 ms.
  One took 52.7 ms:
  it was the first link of its hidden KWin,
  and KWin worked 45.6 ms of that.
  Client,
  server and KWin worked about 5 ms for a link at the median.
  The link that starts the server took between 71 and 256 ms.
  Before the browser list was kept in memory,
  the median here was 27.7 and 34.7 ms in two sets of 15 links,
  with the server reading the list from the busy disk for each.
  Those sets,
  and 30 links of the new version with 7.1 and 6.5 ms at the median and 129.4 ms at the slowest,
  had the server's log on the disk too,
  which a desktop has in memory.
- With the helper programs it is the same:
  on 2026-12-25 between 09:47 and 09:50 -05:00,
  with `some avg10` between 33 and 48,
  60 links took 4.8 ms at the median and 25.0 ms at the slowest,
  again the first link of a fresh hidden KWin.
  Three helpers held 22.9 MB of files.
  The server locked 6.5 MB of private memory there,
  against 1.8 to 3.4 MB on rented machines with few fonts,
  and with the client's file 0.9 MB were left of what one process may lock.
- The version that is installed holds it in the middle and not for every link.
  On 2026-12-25 between 12:22 and 12:25 -05:00,
  with `some avg10` between 23 and 51 and a load of about 50,
  60 links took 5.1 ms at the median and 57 took less than 20 ms.
  Three took 27.9 to 32.5 ms.
  Two of them were the first link of a fresh hidden KWin.
  The client and the server worked less than 4 ms for each of the three,
  and KWin took the window's frame 16 to 27 ms after it had been sent.
- **Installed** on the owner's computer on 2026-12-25T12:26-05:00,
  built from the commits that are on `main`.
- **Used on the owner's desktop** since 2026-12-25T16:48-05:00.
  The owner's words:
  "I'm trying it and it feels fine."
  The server's log of the first link shows the window opened,
  a row chosen and its browser started.
  After that window closed the server had locked 6.7 MB of its own memory
  and three helpers held 23.9 MB of files.
- After a quiet spell the server was still in memory.
  At 2026-12-25T19:27-05:00 the owner opened a link after at least 158 minutes without one.
  The same server answered it with 5 major faults,
  within the bound of 8 that the test allows.
  They were counted from at most ten seconds before the window opened to at most ten seconds after,
  so how many of them came before the window was shown is not known.
  112 kB of the server were in swap before the link and after it.
  After the window closed the helpers held 20,480 bytes of files more,
  which are five pages of 4,096 bytes.
  Whether those are the pages of the five faults was not recorded.
  How hard other programs pressed on memory in that time was not recorded either.
- **Issue 6449 is closed** by the owner's answer of 2026-12-25T19:29-05:00.
  The question named what falls short:
  57 of 60 links within 20 ms under load,
  and no times from the desktop's own KWin.
  The owner chose "Close it" over timing links on the desktop first
  and over working on the slow links.
- Not measured yet on the owner's computer:
  how many milliseconds a link takes in the desktop's own KWin,
  the one after the quiet spell included.
  The owner did not say whether a link from a Flatpak app was among those tried.
- How long the picker and KWin wait for a processor at the place the real picker runs has not been measured.
- An idle server does not stay in memory on this machine by itself,
  except the client's file its server now locks.
  On 2026-12-25T03:35-05:00,
  170 of the 300 programs of 8 to 120 MB in the owner's session were more than half swapped out,
  an idle tray program by 89%.
  The control groups of the session protect no memory,
  and a program may lock at most 8 MiB.
  Swapped memory stays in compressed memory first here (zram);
  program files and libraries are dropped and read from the drive again.
  On a rented machine,
  a server whose memory had been taken read 14.4 MB back for one window,
  in 383 page faults at the median,
  against none with its memory in place;
  196 faults and 12.7 MB were left when its private memory could not be swapped,
  and none when other processes also locked the server's files,
  each within its own 8 MiB
  ([what a waiting server reads back](../../package/browser-selector/desktop-app/doc/what-a-waiting-server-reads-back-after-its-memory-was-taken.md)).
  The drives of the owner's computer took 0.27 and 0.29 ms for a read on average since its last start,
  so 196 reads one after another come to about 55 ms.
  That is an estimate:
  the window after a pause has not been timed there.
  A window needs about 9.5 MB of what the server holds,
  not counting the picture buffer,
  which is new for each window.
- A server that takes a link and then hangs leaves the link without a window:
  the client waits for its answer without a limit.
  No run has met this.
- Another user of the same computer could take the server's address,
  which anyone can work out,
  and let its queue run full:
  each client would then wait in `connect`.
  Found by reading,
  met by no run,
  and left as it is,
  because it takes a hostile account on the computer.
- The installed desktop entry starts the client directly when the install path needs no quoting.
  Any other path goes through `/bin/sh`,
  which adds a program start to each link.
- The waiting probe held 24 MB,
  5.6 MB of it private.
  The real server also holds the browser list.
- The nested session of this repository makes programs draw their own title bar,
  which starts helper programs and adds tens of milliseconds or more per window.
  Time the picker in a hidden KWin.
  The programs are `dbus-send`,
  twice,
  and `gsettings`,
  started by the crate `sctk-adwaita`.
  KWin draws the title bar itself,
  and no traced link there started a program.
  A desktop that leaves title bars to programs would pay for them with every link:
  the picker has not been timed on one.

## Relative speed test of a link 2026-12-25T21:41:43-05:00

**Written by Claude**,
from the owner's request of 2026-12-25 for a test that fails when a clicked link takes
more than a bounded multiple of an empty window of the same library.

- The test compares processor time of the client and the server of a link against
the smallest Slint window (`slint-viewer`),
  taken in turns in one hidden KWin,
with `package/speed-comparison-in-turns/core-rust`.
It counts both the first link,
  which starts the server,
  and a link with a server running.
- Five measurements of unchanged code ran on a rented Google Cloud `n4-highcpu-4`
(4 vCPUs,
  8 GiB) in `asia-east2-a` on 2026-12-26:
first link ratios 0.325,
  0.322,
  0.325,
  0.324 and 0.317;
server running ratios 0.044,
  0.050,
  0.050,
  0.053 and 0.046.
Control against itself ranged from 1.010 to 1.061.
- GitHub's machine,
  where the test runs,
  read higher (run 51885606682):
  0.341 for the first link and 0.076 with a running server.
- The bounds were 1.5 times these:
  0.5115 for the first link and 0.114 for a link with a running server.
- Since 2027-01-01 the test is `//package/browser-selector/desktop-app:test.speed`,
  which the release's speed step runs and the ordinary test run does not.
- Processor time leaves out deliberate sleeps;
  those waits are timed by the tests of `package/starting-and-watching-programs/core-rust` and `wayland_boundary.rs`.

## Relative speed test of a link 2026-12-31T20:48:42-05:00

**Written by Claude**,
from the owner's requirement that the Browser Selector release measures how fast a link reaches its window.

- `//package/browser-selector/desktop-app:test.speed` runs the relative link speed test in a hidden KWin on the release programs;
  the release's speed step runs it,
  and it is no longer a step of `test.wayland`.
- Eleven GitHub x64 runs and ten GitHub arm64 runs of the unchanged test on 2027-01-01:
  seven dry-run release workflows (53067670761,
  53067673729,
  53067676557,
  53067679528,
  53067682456,
  53067685055 and 53067688249)
  and earlier release runs 53026477675,
  53029665202,
  53039547919 and 53063375949.
- First link ratios:
  x64 0.322 to 0.358,
  arm64 0.353 to 0.388.
  Link with a running server ratios:
  x64 0.054 to 0.061,
  arm64 0.053 to 0.062.
  The control's two arms differed by at most 1.069 over those runs.
- The bounds are 1.5 times the highest measured ratio:
  0.582 for the first link and 0.093 for a link with a running server.
- An earlier single run (51885606682) measured with the Fastest figure is not in these bounds.
