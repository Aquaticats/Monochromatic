# Why the first link costs more on this computer, 2027-01-01

Unapproved and non-final.
Written by Claude on 2027-01-01T00:55:00-05:00.
Decided by none.
Checked by Claude with the measurements in this record.
Read the worktree of branch `docs/audit-browser-selector-why-the-first-link-costs-more-on-the-owners-computer`
at commit `24f778e60e5`.
No program file was changed.

## The answer in plain words

On this computer the first link after a server starts cost 43.53 ms of processor time at the quickest turn,
while the empty Slint window it is compared with cost 45.94 ms:
ratio 0.948 against the allowed 0.5115.
Starting the same build with only eight font files visible to fontconfig lowered the first link to 19.67 ms
and the ratio to 0.433,
inside the bound.
The same build on a nearly idle rented machine with eight font files ran the first link in 11.72 ms at ratio 0.394.
Font count therefore accounts for 23.86 ms of the 31.81 ms difference between this computer and the rented machine.
The remaining 7.95 ms is the loaded host being about 1.5 to 1.7 times slower for the same work:
with eight fonts the first link was 19.67 ms here against 11.72 ms there,
and the control was 45.38 ms here against 29.77 ms there.
A person meets this cost once per login or after the server has ended,
so 24 ms is what a mend that avoided font discovery would return to that first link.

At the function level,
74% of the first-link server's user-space processor samples on this computer sit in font discovery:
65.98% in the fontconfig library,
3.73% in its XML parser,
and 4.22% in fontique's own family-name map and hashing.
On the rented machine the fontconfig library and its XML parser are 16.07% of the same samples.
The rest of the first link is spread over libc,
the picker's window and browser code,
libxkbcommon,
the dynamic loader and glib.

## What the brief says against this tree

The bound 0.5115 and the two cases are in
[`link_speed.rs`][link-speed].
The hidden KWin test and its control window are in
[`link_to_window_in_a_hidden_kwin`][link-test]
and [`empty_slint_window.rs`][empty-control].
The client starts the server when none answers,
as the code and [the README][readme] say.

On this branch the control window does not yet force Mesa's software renderer:
[the control window file][empty-control] has no `LIBGL_ALWAYS_SOFTWARE`.
That setting and the reported split between a graphics-card control at 1.284 and a processor control at 0.989
are on branch `docs/browser-selector-a-links-time-before-and-after-wayland-only` at commit `ae9144da58d`.
The test on this branch measured 0.948 and 0.953 in two runs;
that is the same failure state as the brief's 0.989.
The 1.284 belongs to the older control on a graphics card.
The newer test that draws the control on the processor everywhere does not produce it.

## How the measurements were taken

All runs used the same commit `24f778e60e5` and release builds.
The hidden KWin test `a_link_is_answered_within_times_of_an_empty_window`
ran on this computer and on a rented Beam machine.
The rented machine was Ubuntu 24.04 with 4 vCPUs,
8 GiB of memory,
kernel 6.18.64,
KWin 5.27.11 and eight font files in three families.
This computer had 3205 font files,
six exposed processors,
KWin 6.8.4,
and load averages between 24 and 45 during the runs.
The rented machine's processors averaged between 0.1 and 1.3 of four over its runs.

The few-font run on this computer was the same test binary and build in a private user and mount namespace.
`/usr/share/fonts` was bind-mounted over with eight font files copied from this computer's own system fonts,
and `/var/cache/fontconfig` with an empty writable folder.
`fc-list` inside the namespace showed 8 files and 3 families.
No host file or running program was changed.

`perf record -e cpu-clock:u -F 4000` sampled user-space processor time during the test.
The host's `perf_event_paranoid` is 2,
so kernel samples are excluded;
the shares are shares of user-space samples.
`strace -f -ff -ttt` recorded opens,
stats,
reads,
read byte counts,
mmaps and mlocks per thread.

## Measured first link against the empty Slint window

On this computer with all 3205 font files:

- first link:
  judged 43.53 ms against the control's 45.94 ms,
  ratio 0.948,
  control against itself 1.024,
  over the bound 0.5115;
- the same test under `perf record` gave 57.37 ms against 60.19 ms,
  ratio 0.953;
- the test failed at the first case before it reached the running-server case.

On this computer with eight font files:

- first link:
  19.67 ms against 45.38 ms,
  ratio 0.433,
  within the bound,
  control spread 1.082;
- link with a running server:
  2.39 ms against 57.04 ms,
  ratio 0.042,
  within 0.114,
  control spread 1.115;
- the test passed.

On the rented machine with eight font files:

- first link:
  11.72 ms against 29.77 ms,
  ratio 0.394,
  within the bound,
  control spread 1.088;
- link with a running server:
  1.87 ms against 29.69 ms,
  ratio 0.063,
  within 0.114,
  control spread 1.010;
- the test passed.
- A second run under `perf record` passed with 11.73 ms against 28.35 ms,
  ratio 0.414,
  and 1.72 ms against 27.94 ms,
  ratio 0.062.

## Where the first-link server's user-space time goes

The host `perf` run failed at its first case,
so its `first_server` role holds 16 fresh first-link servers and nothing else.
Its 3486 user-space samples fall into these shared objects and functions:

- `libfontconfig.so.1.17.0`:
  65.98% (2300 samples);
- `libexpat.so.1.14.0`,
  fontconfig's XML parser:
  3.73% (130 samples);
- fontique's own Rust family-name map and hashing in the server binary:
  4.22% (147 samples);
- `libc.so.6`:
  15.81% (551 samples),
  among them `malloc` 1.00%,
  `cfree` 0.98% and `__libc_calloc` 0.37%;
- the picker server's other Rust code:
  4.70% (164 samples);
- `libxkbcommon.so`:
  2.18% (76 samples);
- the dynamic loader:
  2.12% (74 samples);
- glib and gio:
  0.98% (34 samples);
- libsqlite3,
  libwayland-client,
  libgcc_s and the vdso:
  0.29% together.

The largest resolved function names among the server samples are
`fontique::family_name::NameKey::from_str` (2.09%),
`FcPatternReference` (0.95%),
`FcPatternDestroy` (0.89%),
`FcFontRenderPrepare` (0.80%),
`FcLangSetHasLang` (0.80%),
`FcStrCmpIgnoreCase` (0.77%),
the Unicode lowercase iterator (0.66%),
`FcCharSetMerge` (0.37%) and
`FcFontSetSort` (0.23%).
80.09% of the server's self samples have no symbol,
almost all of them inside the stripped `libfontconfig` library;
the shared-object shares above are the firm part of the profile.

On the rented machine the same `perf` run passed,
so its `first_server` role holds the fresh servers of the first case and the server of the running-server case,
224 user-space samples in all.
The fresh servers dominate the samples.
Their shared objects were:

- `libc.so.6`:
  27.68%;
- the picker server binary:
  23.21%;
- `libxkbcommon.so`:
  15.62%;
- `libfontconfig.so.1.12.1`:
  9.82%;
- the dynamic loader:
  8.93%;
- `libexpat.so.1.9.1`:
  6.25%;
- glib,
  gio and gobject:
  4.90%;
- libwayland-client,
  libsqlite3,
  libgcc_s and the vdso:
  3.59%.

Thus the fontconfig library and its XML parser fall from 69.71% of the server's user samples here to 16.07% there,
and fontique's own Rust map from 4.22% here to one sample there.

## The control side of the ratio

The test adds the processor time of the control's threads after KWin takes the window's first frame,
using `threads_of` in
[`scheduler_times.rs`][scheduler-times],
which walks `/proc/<pid>/task`.
A thread that has already exited is invisible to that walk.

`slint-viewer` does its font discovery on a thread named `slint-font-collection`;
Slint's font collection code joins that thread while it creates its context,
before the window exists
(described in
[the Slint cold-start record][cold-start]).
On this computer 61.89% of the control window's user-space samples were on that thread;
on the rented machine 10.98% were.
The test therefore leaves most of the control's font discovery out of its figure here.
The measured control barely moved when fonts were reduced,
from 45.94 ms to 45.38 ms at the quickest turn,
while the picker's first link fell from 43.53 ms to 19.67 ms.
The ratio is raised by the picker's own real font cost and also biased upward by this missing control cost.

## Opens, stats, reads and bytes by thread

On this computer `strace -f -ff -ttt` ran the test `print_the_times_of_links`;
its first link was shown after 210.14 ms under the tracer,
and the first-link server was cut at that frame.

- Server main thread:
  342 opens,
  294 stats,
  406 reads,
  364,439 bytes read and 169 mmaps.
  Its opens were 174 fontconfig configuration or cache files,
  72 font files,
  24 libraries,
  26 fixture application and MIME files,
  40 others,
  4 picker programs and 2 `/proc` or `/dev` files.
- `client file` thread:
  1 open,
  1 stat,
  1 read,
  3 mmaps and 1 `mlock` of 930,376 bytes.
  The `mlock` call took 0.144 ms,
  from its timestamp to the next syscall's timestamp.
- `pages in memory` thread:
  no opens,
  stats,
  reads or mlocks before the first frame;
  it only mapped its stack.
- Other server threads:
  no opens or stats and small reads of 32 to 384 bytes each.
- Server total:
  344 opens,
  295 stats,
  473 reads,
  364,924 bytes read,
  204 mmaps and 1 mlock.
- Client:
  6 opens,
  5 stats,
  7 reads,
  5,312 bytes read,
  13 mmaps and no mlock.
- No server open or stat in the first link named `/usr/share/mime`,
  `/usr/share/icons` or `/usr/share/applications`.
  The fixture application and MIME files were the only ones of that kind.

On the rented machine the same trace cut the first-link server at its frame,
87.34 ms after the client started under the tracer.

- Server main thread:
  169 opens,
  166 stats,
  245 reads,
  198,917 bytes read and 138 mmaps.
  Its opens were 68 fontconfig configuration or cache files,
  16 font files,
  26 libraries,
  26 fixture application and MIME files,
  27 others,
  4 picker programs and 2 `/proc` or `/dev` files.
- `client file` thread:
  1 open,
  1 stat,
  1 read,
  3 mmaps and 1 `mlock` of the client program file.
- `pages in memory` thread:
  2 opens,
  1 stat,
  166 reads,
  198,006 bytes read,
  2 mmaps and no mlock.
  This is the keeper's pass after the first window closed,
  which the server triggers when a window closes in
  [`picker_server_open_requests.rs`][picker-open-requests],
  not work before the frame;
  the host cutoff ended before that pass.
- Other server threads:
  no opens or stats and small reads of 32 to 384 bytes each.
- Server total:
  173 opens,
  168 stats,
  477 reads,
  397,407 bytes read,
  175 mmaps and 1 mlock.
- Client:
  6 opens,
  2 stats,
  8 reads,
  6,308 bytes read,
  13 mmaps and no mlock.
- No server open or stat named `/usr/share/mime`,
  `/usr/share/icons` or `/usr/share/applications`.

The server main thread opened 84 fontconfig configuration,
cache and font files on the rented machine
against 246 on this computer,
and read 198,917 bytes on its thread there against 364,439 on this computer.

## Reasons checked, and the ones taken away

### System font count: counts

This computer has 3205 font files in fontconfig's view;
the rented machine has 8 font files in three families.
Taking fonts away on this computer was the private-namespace run with eight font files.
It lowered the first link from 43.53 ms to 19.67 ms,
lowered the ratio from 0.948 to 0.433 and made the test pass.
The rented machine with the same count gives 11.72 ms and ratio 0.394.
The 24 ms saved here is the largest single part of the first link.

### Desktop entries, browsers, MIME and icon tables: do not count

The hidden test gives every run a disposable home with the same fixture browsers on both machines,
and sets `XDG_DATA_DIRS` to an empty folder.
The first-link server's trace opened no system desktop entry,
MIME table or icon table;
only fixture files were read.
Both machines therefore see the same browser rows and no system tables,
so there is no difference here to take away.
A real desktop could add some entry reading,
but the test isolates it out.

### Libraries and loader: small

The dynamic loader is 2.12% of the first-link server's user samples here and 8.93% on the rented machine.
The build is the same on both;
the system libraries differ by distribution and are part of the host-speed difference shown by the eight-font runs.
No library cost accounts for the 23.86 ms taken away by fonts.

### Memory locking: does not count

On the first link the only `mlock` is the 930,376 bytes of the client program file,
and its call took 0.144 ms.
The private-page keeper thread did no lock before the first frame;
its locking work happens after a window closes.
Taking this away cannot save a measurable part of the first link.

### A processor that runs slower under load: accounts for the remaining absolute gap

This computer's load average was 24 to 45 on six processors;
the rented machine's four vCPUs averaged between 0.1 and 1.3 busy.
With eight fonts the first link is 19.67 ms here against 11.72 ms there,
a factor of 1.68,
and the control is 45.38 ms here against 29.77 ms there,
a factor of 1.52.
With eight fonts the ratio is 0.433 and passes.
A slower processor scales both arms of the ratio,
so it does not explain the ratio crossing 0.5115;
it explains the 7.95 ms of absolute difference left after the fonts are removed.

## Mends I would try first

- **Cache the interface-font answer and supply a small font collection.**
  Load the system collection behind the first window.
  Ask fontconfig for the family and files behind `system-ui`,
  build a collection without system fonts from those files,
  and hand it to Slint before its context exists;
  load the full system collection on a thread the first window does not wait for.
  Keep the answer between starts and check it against the modification times
  of fontconfig's configuration files and folders.
  The font work is 74% of the server's user samples,
  so this is the mend that could recover most of the 24 ms.
  It gives up:
  a cache format and invalidation rules,
  the first start after a font or configuration change is still slow,
  a first window with a character outside the supplied face must wait for the background load,
  a dependency on Slint's private context API and the unstable `fontique` feature tied to Slint 1.19.1,
  and Linux-only code.
  The earlier interface-font trial in
  [the Slint cold-start record][cold-start]
  still read fontconfig's configuration on its main thread and did not speed the server's first window,
  so this mend must also avoid or cache that query.
- **Bring back the reverted interface-font-first code as it stood.**
  The code is the parent of commit `f99e1583e63`,
  with its tests,
  and it supplied the interface font before loading the rest in the background.
  It gives up the same private API coupling,
  reads fontconfig's configuration twice,
  opens more files before the first window,
  and its earlier server measurement was slower rather than faster:
  307.3 ms without it and 337.8 ms with it at the median in one session.
  It did speed the picker on its own from 83.2 ms to 36.3 ms.
- **Make the test's control count the processor time of threads that ended before the first frame.**
  For example,
  read the process's total processor time from `/proc/<pid>/stat` or from the child's exit accounting
  instead of walking only `/proc/<pid>/task`.
  This gives up the present control figure:
  the control's total would rise,
  the bounds 0.5115 and 0.114 would have to be measured again,
  and the test would judge the same real 43.53 ms first link.
  It fixes the verdict rather than the wait.
- **Start the picker server at login instead of at the first link.**
  This moves the font scan off the first link and costs the same processor time at login and idle memory after it.
  It gives up the accepted first-launch lag on a new boot and the Bazel-style start on first use,
  so it needs the owner's yes.

Ranking:
cache and supply > bring back the reverted code > fix the control measurement > warm the server at login,
because the first avoids the main-thread configuration query that made the earlier trial fail to speed the server,
the second was already tried and did not speed the server's first window,
the third makes the verdict truthful without returning any waiting time to a person,
and the fourth moves the same cost to login and conflicts with the owner's accepted start behaviour.

## What I did not show

- Kernel-time function shares are not shown:
  `perf_event_paranoid` is 2 and the event was `cpu-clock:u`,
  so the function shares cover user-space time only.
  Total processor time from the scheduler statistics includes system time.
  The strace counts show system calls and bytes but not their kernel processor time.
- No call stacks or instruction counts were taken.
  The profile is flat self-symbol time,
  and most of `libfontconfig`'s internal symbols are stripped;
  the library share is firmer than the names inside it.
- No mend was implemented or measured after this record.
  The 19.67 ms figure is the eight-font take-away,
  the upper bound of what avoiding font discovery could return,
  not a measurement of any mend;
  the earlier interface-font figures are from the existing troubleshooting record,
  not rerun here.
- Only two font counts were measured,
  8 and 3205.
  Intermediate counts were not tried.
- The hidden KWin session has a warm page cache,
  a disposable home and no system application data;
  it is not the owner's real desktop or a cold first link after a boot.
  Disk waits from a cold first link and real desktop tables were not measured.
- The host uses KWin 6.8.4 and the rented machine KWin 5.27.11,
  with different distribution library versions.
  KWin's own processor time is not part of the judged subject,
  but it can affect how the two sessions behave.
- Memory locking was not tried by taking it away;
  its only first-link call was timed at 0.144 ms and the keeper did no first-link lock.
- No valgrind or callgrind run was made.

[link-speed]: ../../package/browser-selector/desktop-app/tests/link_to_window_in_a_hidden_kwin/link_speed.rs
[link-test]: ../../package/browser-selector/desktop-app/tests/link_to_window_in_a_hidden_kwin/main.rs
[empty-control]: ../../package/browser-selector/desktop-app/tests/link_to_window_in_a_hidden_kwin/empty_slint_window.rs
[readme]: ../../package/browser-selector/desktop-app/README.md
[cold-start]: ../troubleshooting/slint-cold-start-waits-for-system-font-discovery.md
[scheduler-times]: ../../package/hidden-kwin-session/starting-a-program-in-a-test-rust/src/scheduler_times.rs
[picker-open-requests]: ../../package/browser-selector/desktop-app/src/picker_server_open_requests.rs
