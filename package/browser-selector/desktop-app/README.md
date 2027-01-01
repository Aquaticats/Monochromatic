# Browser Selector

Browser Selector asks which browser or browser profile should open a link or a local web page.
It is for Linux computers with more than one browser or profile.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://monochromatic-lfs.aquaticat.workers.dev/451be1deeb2f53fb4f8f3bf62bb6780d436e27e26abf9462911b7aa680222085/package/browser-selector/desktop-app/asset/readme/picker-dark.avif">
  <img src="https://monochromatic-lfs.aquaticat.workers.dev/6f5cbe78cf1ccea0a0140b9d5360876dc5e5707ef868e585b3ab3e3f1fbf1509/package/browser-selector/desktop-app/asset/readme/picker-light.avif" width="560" alt="The picker window showing https://example.test/reading and four browser rows: Alder Browser, Birch Browser, Cedar Browser and Dune Browser">
</picture>

## Releases

[Every release](https://github.com/Aquaticats/Monochromatic/releases?q=browser-selector-v&expanded=true)
has an archive for Linux on x86_64 (Intel and AMD) and one for ARM64.
Each one is tested,
built and published by
[a workflow](https://github.com/Aquaticats/Monochromatic/actions/workflows/browser-selector-release.yml).
All of them are marked as pre-releases,
because the program is still changing,
so GitHub never shows one as the latest release.

## Install

Download the archive for your computer from [the releases](https://github.com/Aquaticats/Monochromatic/releases?q=browser-selector-v&expanded=true):
`linux-x64` for x86_64 and `linux-arm64` for aarch64.
It needs Linux on x86_64 or aarch64 with glibc 2.39 or newer,
a Wayland desktop and not X11,
a browser registered with it to choose from,
GIO 2.66 or newer,
`libsqlite3.so.0`,
`libfontconfig.so.1`,
`gio` and `update-desktop-database`.

```sh
# in the folder of the download
tar --extract --gzip --file browser-selector-<version>-linux-x64.tar.gz
cd browser-selector-<version>-linux-x64
install --directory --mode=755 "$HOME/.local/bin" "$HOME/.local/share/applications"
install --mode=755 monochromatic-browser-selector-file-pages-holder "$HOME/.local/bin"
install --mode=755 monochromatic-browser-selector-server "$HOME/.local/bin"
install --mode=755 monochromatic-browser-selector "$HOME/.local/bin"
install --mode=644 monochromatic.browser-selector.desktop "$HOME/.local/share/applications"
sed --in-place "s|Exec=monochromatic-browser-selector %u|Exec=$HOME/.local/bin/monochromatic-browser-selector %u|" "$HOME/.local/share/applications/monochromatic.browser-selector.desktop"
update-desktop-database "$HOME/.local/share/applications"
gio mime x-scheme-handler/http monochromatic.browser-selector.desktop
gio mime x-scheme-handler/https monochromatic.browser-selector.desktop
gio mime text/html monochromatic.browser-selector.desktop
gio mime application/xhtml+xml monochromatic.browser-selector.desktop
```

The archive's `INSTALL.txt` lists the same steps,
what to do when `$HOME/.local/share` is not your data folder,
and what to do when the install path holds a character a desktop entry gives a meaning;
its text is [`browser-selector-release-install-text.ts`](../../../package/monorepo-task/core-exec/src/browser-selector-release-install-text.ts).
To run without installing,
run `./monochromatic-browser-selector /path/to/page.html` in the unpacked folder;
the three programs must stay side by side.

A Slint picker for links and local web pages on Linux.
It opens one window per request.
The window waits for the desktop portal's color-scheme answer before it opens,
so a slow portal delays the picker instead of showing a white default frame.
Click a browser or profile to open the target.
Use the arrow keys and Enter to choose with the keyboard,
or Escape to close.

## How a link travels

The desktop starts `monochromatic-browser-selector`,
a small client that loads nothing beyond the C library.

1. The client sends the picker server its arguments,
   its current folder,
   the desktop session
   and the permission to take the focus (`XDG_ACTIVATION_TOKEN`).
2. When no server answers,
   the client starts `monochromatic-browser-selector-server`,
   the program beside its own file,
   through the session's service manager where there is one,
   and waits until it listens.
3. The server opens a window.
   When the user chooses,
   it tells the client what to start.
4. The client starts it with its own environment and folder,
   without `XDG_ACTIVATION_TOKEN`,
   which the picker's window used up,
   so the browser belongs to the call that opened the link and never to the server:
   a profile row's browser is left running,
   and a plain row is opened by the server program's `--open-with-registered-application`,
   which the client waits for.
   What cannot be started is shown in the window,
   where the user can choose again.
5. A cancelled window ends the client with success,
   and a client that ends takes its window with it.

A link always opens a picker.
The client makes the server program the picker on its own (`--picker-on-its-own`,
followed by the arguments) in its own place,
and says why in one line on standard error,
when:

- the server belongs to another desktop session:
  another display,
  or a home,
  settings or data folder of its own,
  and with it other browsers and profiles;
- the server on the address belongs to another user;
- no server can be started,
  or a started one does not answer within 10 seconds;
- the server ends the conversation three times before it answers.

The first link after a login,
or after the server ended,
waits for the server to start.

## Picker server

The server is the same picker as a program that stays running,
so that a later link does not pay for starting Slint and loading fonts.
The design and the owner's decisions are under "Startup budget for issue 6449"
in [the browser selector plan](../../../doc/planning/browser-selector.md).

The server reads each request's argument on the connection's own thread,
including asking the disk whether a local path is a file,
and hands only that finished reading to the thread of the event loop,
which opens every window.
A mount that does not answer therefore holds up only the link whose file is on it;
a web link asks the disk nothing.
The connection also peeks for the client's end before handing a window over,
so a client that left while its file was looked at leaves no window behind.

The server keeps the pages its next window needs in memory while it waits,
by two ways that each fit their own process's lock limit:

- The server locks its own private pages.
  After the last window closes it locks every present page that `/proc/self/pagemap` marks as anonymous or
  privately written:
  the heap,
  the stacks,
  and the written pages of its program file and of its libraries.
  It remembers no address:
  every pass locks every present private range,
  and `mlock` on already locked pages costs nothing against the limit because Linux subtracts them
  (`count_mm_mlocked_page_nr` in `mm/mlock.c`).
  A page mapped again at a reused address is therefore locked too,
  and the limit is learned from the kernel's refusal.
  The lowest page of the unbroken run of private mappings that ends in `[stack]` is left unlocked:
  after a pass splits the stack mapping,
  `/proc` names only the mapping that holds the stack's start (`vma_is_initial_stack` in `fs/proc/task_mmu.c`),
  so each pass walks down from `[stack]` while a mapping ends exactly where the run begins.
  The stack guard gap (`stack_guard_gap`,
  256 pages in `mm/mmap.c`,
  enforced in `expand_downwards` in `mm/vma.c`) keeps any other mapping from standing directly below it.
  Linux's `acct_stack_growth` (`mm/vma.c`) asks `mlock_future_ok` (`mm/mmap.c`)
  whether a growing locked stack would pass `RLIMIT_MEMLOCK`,
  and a refusal ends the process with SIGSEGV.
  Leaving that lowest page unlocked keeps the growing part unlocked and at most one page not held.
  On a rented machine with eight fonts these pages came to 1,816 kB after the first window.
  On the owner's computer on 2026-12-25 the first pass locked 6,266,880 private bytes and the second 282,624 more,
  beside the client's 921,600:
  917,504 bytes were left of the 8,388,608-byte lock limit.
  When private memory outgrows the limit the server writes the shortfall once and holds what it may.
- A helper holds file pages.
  The server starts small helper programs of its own,
  `monochromatic-browser-selector-file-pages-holder`,
  beside the client and the server.
  After each closed window the server tells a helper over a pipe which parts of which files to lock by device,
  inode,
  path,
  offset and length.
  The helper opens the file,
  checks that device and inode match the server's mapping,
  maps the range read-only and shared,
  and locks it with plain `mlock`.
  It answers with the bytes it holds or why it holds less.
  A range that a helper with room cannot hold at all is left out and named once in the log,
  and a refused range does not restart the helpers,
  so ranges they already hold stay held.
  Each helper holds up to its process's `RLIMIT_MEMLOCK` (8 MiB on the measured machine),
  and the server starts at most eight helpers (64 MiB in total).
  The order is the program file first,
  then fonts and caches,
  then other files,
  and libraries last.
  Only present file pages in mappings that are not writable are asked for:
  never shared memory,
  the window's picture buffer or a memfd.
  The client's 921,600 bytes are left out because the server already locks them.
- The client's program file.
  The server maps the file beside its own (`monochromatic-browser-selector`),
  read-only and shared,
  and locks the mapping for the server's life.
  The release client is 920,984 bytes,
  and the server logs `picker server: keeping the client file in memory (921600 bytes locked)`:
  921,600 bytes are the file's pages rounded up to 4,096-byte pages.
  The loader,
  the C library and libgcc_s are not locked:
  every program on the desktop maps them.
  When an install replaces the client's file,
  the server releases the old mapping and takes the new file over without a failed request.

After the first window on the rented machine with eight fonts the measured server held 22,260 kB:
12,480 kB of its program file,
7,140 kB of libraries,
1,816 kB of private memory,
492 kB of font files and 344 kB of caches.
Its file pages other than the client's came to about 20.4 MB in about 160 ranges,
so three helpers of 8 MiB hold them;
the cap of eight helpers leaves room for another computer's more fonts.
The private memory and the helpers' file pages together took the next window,
after its memory was reclaimed until nothing more went,
from 383 major faults to none on the measured machine.

The helper sleeps in a read on its pipe,
whose writing end only the server holds,
so it ends when the server ends,
however the server ends.
It starts no thread,
sets no timer,
and inherits no other file:
its open files are its two pipes and `/dev/null`,
not the listening socket and not the Wayland connection.
Its program links as few libraries as it can.
The server finds its own program file through `/proc/<server>/exe`,
and a library replaced on disk since the server mapped it is left out and named in its log.

After each closed window the server looks again on a thread of its own,
starts a helper or tells one only when file pages came that none holds,
and writes a summary line when the pass held new pages or lost held pages:
`picker server: keeping the pages a window needs in memory (N private bytes locked, M new file bytes held, T file bytes held by H helpers, X ms)`.
A pass that held nothing new and lost nothing writes no line,
so the in-memory log does not grow with every browser file change.
The pass runs off the event loop,
so a link arriving meanwhile is answered without waiting for it;
the log line states the pass's time.
When the system refuses a lock or allows fewer pages or helpers than the window needs,
or the helper program is missing,
the server holds what it may,
runs on,
and writes one line about it in its log.

The server keeps the browser list in memory too,
and reads it again in the background only after a source of the list changes.
The sources are `profiles.ini` in each Firefox root,
the SQLite databases in a root's `Profile Groups` folder,
`compatibility.ini` in each profile,
and Helium's `Local State`.
A source or folder that does not exist yet is followed through its nearest existing ancestor,
so a first browser start reaches the list.
Only the folders the list names are watched:
a folder that appears in the home folder,
with everything below it,
adds no watch,
and a named folder that is replaced gets its watch again on the next reading.
A reading holds the followed folders,
so a change made while it runs is judged against what that reading found and reads the list once more.
A burst of changes to a source is one reading after half a second without another change,
at most after five seconds.
GIO's change also waits half a second after its last firing,
so one reading sees every desktop folder a burst changed.
A path that is not one of these sources,
such as a Firefox profile's `places.sqlite-wal` or a file made in the home or configuration folder,
reads nothing;
the server logs `browser list change ignored`.

Registered applications come from GIO.
The server listens to `GAppInfoMonitor` in a GLib main context on a dedicated thread,
because GIO delivers the monitor's `changed` signal only where that context runs.
GIO's file monitors run on GLib's worker thread and wake on any change in their watched configuration
and application folders,
also one that leaves the browser list unchanged;
GIO empties its cached list and fires `changed` once,
and its next `g_app_info` lookup,
which the server makes,
recreates its monitor before it fires again.
A GIO firing whose browser map matches the last one logs `browser list change ignored` and reads no file;
a desktop entry or `mimeapps.list` change reads the list again.
With no change in its watched folders the server makes no wake-up of its own;
GIO's worker thread and the monitor thread sleep until a file event or a signal arrives.
The log says once when something cannot be followed;
then the server reads the list for each link as before.

The socket is an abstract Unix socket named from `XDG_RUNTIME_DIR`,
so each login has its own server and nothing is left behind when a server dies.
Both ends refuse a peer of another user.
A second server in the same runtime folder ends at once with success.

### Where the log is

`$XDG_RUNTIME_DIR/monochromatic-browser-selector/picker-server.log`,
in a folder only this user can open,
removed with the login's runtime folder.
It holds what the server says about each request,
and why a server ended.
The client's own lines go where the desktop keeps the output of the programs it starts.

### How the server ends

The server ends on its own:

- after `--idle-seconds` without a window,
  10800 by default (three hours,
  as Bazel's `--max_idle_secs`),
  and never with `0`;
- after a client of another build,
  once its open windows are closed
  (an install of a newer build is met this way);
- when its compositor goes away.

Ending it never ends a browser.

### What the two programs say to each other

[The messages](../shared-by-client-and-server/src/messages_between_client_and_server.rs) are lists of byte fields,
and [the requests and answers](../shared-by-client-and-server/src/requests_and_answers_of_client_and_server.rs)
name each field and answer;
both programs use them through [the crate they share](../shared-by-client-and-server/README.md).

- The server compares the build identity,
  which the build script makes from the sources,
  and the desktop session,
  which on Linux is the full path of the Wayland socket.
  A program started without `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` takes the socket `wayland-0` in
  `XDG_RUNTIME_DIR` as its display when a socket stands there,
  as libwayland does,
  and the picker hands that name to winit before it starts a thread;
  without such a socket it says that it needs a Wayland desktop.
- A connection that ends before the first answer means the server left.
- "done" can arrive after "start",
  when the user cancels while the client is still starting.
- The client waits for the program of a "wait" answer to exit,
  not for its error output to close:
  the browser it starts would keep that output open.
  The open mode therefore gives the browser its standard output in the place of its standard error,
  which the client reads as the words of a failure.
  Status 0 means the desktop accepted the launch.
  Where AppArmor does not let GIO's launch helper run the browser's program,
  nothing starts and the status is still 0,
  as with the picker on its own
  ([the record](../../../doc/troubleshooting/glib-2-90-launch-succeeds-while-apparmor-refuses-the-application-program.md)).

## Install and set the defaults

Released archives are built by [the Browser Selector release workflow](https://github.com/Aquaticats/Monochromatic/blob/main/.github/workflows/browser-selector-release.yml) and listed at [the Browser Selector releases](https://github.com/Aquaticats/Monochromatic/releases?q=browser-selector).
Builds use the system GIO 2.66 or newer and SQLite development libraries,
Rust,
and `pkg-config`.
Installation uses `update-desktop-database` from `desktop-file-utils`.

```sh
# From the repository root.
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:install
```

The install task copies the helper program,
then the server program,
and then the client to `~/.local/bin`,
each replaced in one step,
and registers `monochromatic.browser-selector.desktop` under the XDG applications directory.
An ordinary path needs no quoting or escaping in a desktop entry's `Exec` value,
so the entry names the client directly (`Exec=<path> %u`) and each link starts the client without a shell.
A path with a space,
a percent sign,
a quote,
or another character the desktop entry rules give a meaning keeps the shell form.
A server of the previous build that still runs is replaced by the next link.
The client accepts one HTTP URL,
HTTPS URL,
native file URI,
or local path,
or prints how to use it for `--help`.
`--version` prints a program's name and the package's version,
for the client,
the server and the helper alike.

The install task also makes **Browser Selector** the default handler for every type its desktop entry declares
(`x-scheme-handler/http`,
`x-scheme-handler/https`,
`text/html` and `application/xhtml+xml`),
through `gio mime`,
which writes the `[Default Applications]` group of `~/.config/mimeapps.list` that KDE also reads.
Without a default for `text/html`,
KDE opened a local `.html` file in Calibre,
which declares that type too.
Uninstalling leaves those defaults in place;
pick another handler in KDE System Settings (**Default Applications** and **File Associations**) afterwards.

## Browser profiles

Plain browser entries use the launchers registered with the desktop.
Automatic profile discovery covers the native Firefox,
Firefox ESR,
Firefox Developer Edition,
and Helium desktop launchers.
Profile choices use standard native desktop commands with a single URL field.
Firefox profiles come from `profiles.ini` and read-only SQLite group databases,
including groups outside the legacy index.
A browser is started with the folder name it recorded itself,
and links in that name are kept,
because [Firefox writes the name it is started with into `profiles.ini`](
../../../doc/troubleshooting/firefox-profile-missing-after-a-start-with-the-path-behind-a-link.md).
When several Firefox channels are installed,
a profile's compatibility metadata or its group's last-used installation determines which browser can open it.
Helium profiles come from `Local State`.
For Helium wrappers,
the picker keeps the launcher's fixed arguments before the profile flags and target.

## Other systems

Only Linux is built.
What a macOS or Windows version has to provide stands in the files named for Linux or Unix,
each behind a module name that names no system:

- in [the shared crate](../shared-by-client-and-server/README.md):
  the connection (an address for one login,
  listening,
  accepting,
  connecting and the check of the other end's user),
  the desktop session,
  and paths and arguments as bytes,
  which macOS can use as it is;
- in the client:
  the permission to take the focus as the desktop hands it over,
  starting the chosen program (the file of memory for a failure's words),
  and the server program (its log's folder,
  the service manager and becoming the picker on its own);
- in the server:
  finding browsers and profiles (`browser_discovery_on_linux.rs`;
  the readers of profile lists,
  `profiles.rs` and `helium_profiles.rs`,
  are shared),
  opening with a registered application (`registered_applications_through_gio_on_linux.rs`),
  the color scheme (`color_scheme_from_the_desktop_portal_on_linux.rs`;
  following later changes is Slint's own on Linux),
  the permission to take the focus (`focus_permission_through_winit_on_linux.rs`),
  the client's file kept in memory (`client_file_kept_in_memory_on_linux.rs`),
  the server's private pages (`server_private_pages_on_linux.rs`),
  the helper program (`file_pages_holder.rs` and `holding_file_pages_on_linux.rs`),
  the file pages it holds (`held_file_pages_on_linux.rs`),
  the mappings and present pages they read (`mapped_pages_on_linux.rs`),
  and the keeper thread after each closed window (`server_pages_kept_in_memory_on_linux.rs`).

The message format and the request fields are the same everywhere:
a request names the desktop session it came from and the permission to take the focus,
and both may be empty on a system that has none.

## Build and test

```sh
# From the repository root.
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test.wayland
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test.memory-taken
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test.speed
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test.link-timing
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:measure.link-timing
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:measure.link-speed
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:lint
```

`test` runs the unit tests and the tests of what the programs do without a window,
among them that the built client names no library beyond the C library's own,
and that the helper alone leaves out a wrong inode and a missing file,
holds less when its lock is refused,
and ends when its pipe closes.
`test.memory-taken` runs the real server and its helpers in a control group of their own,
reclaims the group's memory until nothing more goes,
and judges the major page faults of the next window against a small bound set from the measurement (8,
allowing a page a later window newly touched;
the remainder is named in the test);
it needs root,
active swap and a writable cgroup2 memory controller,
and fails naming which is missing.
`test` also runs the link length growth test:
writing and reading a web page's long link through the request and message format
must take time that grows no faster than the link's length,
timed with `package/time-growth-with-input-size/core-rust`.
The test writes and reads each link 64 times,
so that short links take long enough to be timed.
The links one pass would need,
of 4 and 16 MiB,
lie outside the processor's cache,
where copying memory alone takes 9 to 12 times as long at 16 MiB as at 4.
`test.wayland` builds the repository's nested compositor and runs both programs inside it,
headless,
each test with a home,
a runtime folder and a cache folder of its own,
and no service manager.
`test.speed` runs the relative link speed test in a hidden KWin,
on the release programs;
the release's speed step runs it,
and the ordinary test run does not.
It needs what that compositor needs,
`dbus-daemon`,
`/usr/bin/ln` as a fixture browser,
`at-spi2-registryd` for reading a window's text,
`strace` for the test that delays one page's `statx` while a web link opens,
`kwin_wayland`,
`fc-cache`,
and `slint-viewer` on `PATH` for the control window.

## The time a link takes

The owner's budget for a link (issue 6449;
[the plan](../../../doc/planning/browser-selector.md),
"Startup budget for issue 6449") is:
"20ms from calling it to everything showing on this machine under everything heavily loaded conditions".
`test.link-timing` holds the release programs against it,
in a KWin with no screen
([the crate for that](../../hidden-kwin-session/starting-a-program-in-a-test-rust/README.md)),
and `measure.link-timing` prints the same numbers and judges nothing,
for a machine under its real load.
Both need `kwin_wayland`,
`dbus-daemon`,
`fc-cache` and `strace`,
a kernel with scheduler statistics
(`/proc/<process>/task/<thread>/schedstat`;
gVisor has none),
and a KWin that can draw:
KWin 6 needs a graphics render node or `/dev/udmabuf`.
`test.link-timing` needs KWin 6 or later,
because KWin 5 gives every new window the keyboard
and so cannot tell whether the picker used its permission;
on a KWin 5 it fails saying so.
`XDG_RUNTIME_DIR` has to be in memory,
as it is on a desktop:
the server writes its log there,
with every Wayland message while it is timed.
The holding window of this test writes the same kind of log to the disk,
and one of its lines was seen to wait 124 ms on a busy one.

A link is timed from just before the client's process is started
until KWin has drawn the window's first picture into its output,
when it answers the frame callback of that commit.
The fixtures' picker shows seven rows,
among them Firefox profiles from both of Firefox's lists.
The window before the links holds the keyboard,
so a new window has it only when KWin lets it take it,
under the strictest focus rule KWin has.

The judged test fails when:

- the middle of 15 links with a running server took more than 20 ms,
  without the time the programs waited for a processor:
  that of the client's thread,
  of the server's main,
  accepting and request threads,
  of KWin's main thread,
  and of the test while it started the client;
  the figure is never taken as less than the time the three programs ran
  (or than the whole time,
  where they ran in parallel for longer than that);
- a window lacks KWin's title bar,
  changes its size after its first picture,
  does not use the permission KWin gave or does not get the keyboard with it,
  or gets the keyboard without one;
- a link with a running server has the client or the server open a file the test's short list does not have,
  or any program but the two is run
  (three links traced with `strace`,
  which are not timed).

The first link,
which starts the server,
is timed and printed but not judged.
A session that fails keeps KWin's,
the server's and the holding window's logs under `target/tmp/evidence-of-<test>` of this package.

What the figure does not hold,
and why:

- the wait for the screen's next refresh:
  the links stand far enough apart that KWin draws each window at once,
  and a real screen shows it at its next refresh,
  up to 16.7 ms later at 60 frames a second;
- what a real desktop adds that the session does not have:
  the graphics card,
  the number of installed applications and fonts,
  and whatever else KWin draws.

It can also miss time:

- waits of threads that wait at the same moment are added up,
  so on a busy machine more can be taken off than passed,
  and a program slowed by a wait for a disk,
  a lock or another program can hide behind that,
  down to the time the three programs ran;
- what KWin does after the first picture:
  KWin 6.8.4 brings a new window in with an animation of 200 ms by default
  (its Scale effect),
  which is not counted.

A busy machine can still make it fail:
waits for the disk,
a page fault of a program swapped out,
and work that runs slower on a busy processor,
as on a shared core or at a lower clock,
are not waits for a processor.

### A link against an empty Slint window

`test.speed` runs the judged test in a hidden KWin on the release programs,
the release's speed step runs it,
and `measure.link-speed` runs it alone and prints its numbers.
It compares the processor time of the client and the server of a link
with the processor time of the smallest Slint window,
shown by `slint-viewer` in the same session,
taken in turns with the shared comparison of `package/speed-comparison-in-turns/core-rust`.
Both cases count:
the first link,
whose client starts the server,
and a link to a server already running.
The control runs against itself and a spread over 1.25 says nothing.
The figure adds the processor time of the threads that still exist when the first picture is shown,
so it leaves out Slint's font thread that has ended by then and says how little processor work
the link's threads still do,
not how long a person waits;
the count test `the_server_reads_fonts_off_its_main_thread` holds the font work off the main thread,
and [the wait](../../../doc/audit/browser-selector-how-long-a-person-waits-for-the-first-link-2027-01-01.md) gives wall times.

The bounds are 1.5 times the highest ratio measured on GitHub's runners,
where the test runs,
over 11 runs on x64 and 10 on arm64 on 2027-01-01:
dry-run release workflows 53067670761,
53067673729,
53067676557,
53067679528,
53067682456,
53067685055 and 53067688249,
and earlier release runs 53026477675,
53029665202,
53039547919 and 53063375949;
0.582 for the first link:
x64 0.322 to 0.358,
arm64 0.353 to 0.388;
and 0.093 for a link with a running server:
x64 0.054 to 0.061,
arm64 0.053 to 0.062.
The control's two arms differed by at most 1.069 over those runs.
Work planted in the client turns the release red on both machines:
with 100 ms more a first link took 2.08 times (x64) and 2.30 times (arm64) what the window takes
(run 53128689595),
and with 20 ms more 0.75 times and 0.87 times (run 53128696628).
An earlier single measurement (run 51885606682) used the Fastest figure and is not in these bounds.
The test needs `slint-viewer` and the libraries it links (`libgbm1`,
`libinput10`);
it also needs KWin 5 or later,
because it uses no permission check.
The processor time leaves out any deliberate sleep;
the picker's deliberate waits are timed by the tests of
`package/starting-and-watching-programs/core-rust` and `wayland_boundary.rs`.

## Uninstall

Choose replacement defaults in KDE System Settings,
then remove the installed files,
all three programs among them.

```sh
# From the repository root.
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:uninstall
```

## Moved from the old handover

From lines 41510 to 41515 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- **Dependency bumps in `package/browser-selector/desktop-app`** on the owner's "Look into the alert",
  "Bump windows too",
  "Bump rustix" and "Bump slint":
  `tar` 0.4.46 for Dependabot alert 85 (`d6809fccfa`),
  `windows-sys` back to 0.61.2 for five dependents and to 0.59.0 for `rustix` 0.38 (`7f3248ebcd`),
  `slint` and `slint-build` 1.19.0 with 45 packages (`7760586f8a`);
  `rustix` is already at its newest (1.1.6;
  0.38.44 is held by `winit` 0.30.13 under `slint` 1.19,
  and `winit` 0.31 is in beta).
  The package's `lint` task (clippy with `--deny warnings`,
  then `desktop-file-validate`) passes on `7760586f8a`.
