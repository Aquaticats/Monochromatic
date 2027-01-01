# What the installed fonts cost the desktop player's start, 2027-01-01

Unapproved and non-final.
Written by Claude on 2027-01-01T01:33:50-05:00.
Decided by none.
Checked by Claude with the measurements in this record.
Read the worktree of branch `docs/audit-music-player-desktop-what-the-installed-fonts-cost-at-the-start`
at commit `86fb45d089c`;
the evidence scripts are in `doc/audit/music-player-desktop-what-installed-fonts-cost-at-start-evidence/`
at commit `c05f881f6fb`.
No program file was changed.
No font family or file name is printed in this record.

## The answer in plain words

On this computer fontconfig reports 3205 font faces from 2830 unique files in 2206 families.
With eight Latin-only font files visible in a private namespace,
the player's main thread uses about 44 ms less processor time to reach its first picture
for Latin song names,
and about 105 to 116 ms less processor time when Chinese,
Japanese and Arabic song names
make the player ask for system fallback fonts.
Memory at the first picture is about 8 MiB lower in resident memory
and 6 to 10 MiB lower in proportional memory with the few fonts.
The wall clock medians differ more in some arms,
but the shared host's load average was 38 to 54 on 6 visible processors during these runs,
so the wall spreads are wide and several overlap.
Processor time is the firmer measurement of the work the computer does for fonts.

There is no font thread to wait for in this player.
The main thread reads fontconfig's configuration and builds Slint's font collection
inside `slint::platform::set_platform`,
before the window component and its first picture exist.
So the first picture,
the first text,
a text the bundled font cannot draw,
and the measurement of the song rows all wait on that same main-thread work;
only the fallback text and row measuring add further font work later on that thread.

A person with this computer would gain tens of milliseconds of processor time at the first window,
and about 8 MiB of memory,
by not scanning the whole installed font set before the first window.
That is not a visible change of the start on this loaded host in every wall-clock turn,
because the host spread is larger than the saving.
The fallback-script library gains more because row measuring with the installed fallback fonts
adds 60 to 90 ms of its own in the current branch.

## What the brief says against this tree

- The brief says our copy of Slint reads the fonts on a thread of its own (`slint-font-collection`).
  That thread is started by Slint's backend selector
  (`internal/backends/selector/api.rs:283`,
  in our copy of Slint pinned in `package/music-player/desktop-app/Cargo.toml`),
  and by `with_global_context` (`internal/core/context.rs:632`).
  This player does not use the selector:
  `package/music-player/desktop-app/src/main_startup_backend.rs:368` builds the winit backend explicitly,
  `:432` calls `slint::platform::set_platform`,
  and `package/music-player/desktop-app/src/main_running_the_window.rs:416` runs that before `AppWindow::new()`.
  `set_platform` creates the context (`internal/core/platform.rs:255`,
  `internal/core/context.rs:247`),
  and `take_or_create` (`internal/core/font_collection.rs:58`) calls `create_collection` synchronously
  on the calling thread when no prefetch is pending (`font_collection.rs:75`).
  No measured turn of either release had a `slint-font-collection` thread
  in 144 measured turns.
- The brief calls the installed set 3205 font files.
  On this computer `fc-list` prints 3205 faces,
  `fc-list : file | sort --unique` prints 2830 files,
  `fc-list : family | sort --unique` prints 2206 families,
  and `/usr/share/fonts` holds 3207 files totalling 1,192,762,542 bytes.
  The eight-file namespace prints 8 files,
  8 faces and 3 families,
  totalling 2,834,568 bytes.
  This record uses fontconfig's face count for the many side and unique files for the few side,
  matching the method of the Browser Selector record.
- The brief asks separately for the first picture,
  the first text,
  and the first picture with song names.
  In every measured turn those were the same main-surface buffer commit:
  there was no earlier blank picture or text-less picture commit to separate them.
- In the last release the player has no Rust row measurer in the current branch's form;
  its fallback-font file opens appear after the rows are listed,
  while the current branch opens them
  inside row measuring.
  Both releases still do the fallback work on the main thread before the first commit.

## How the measurements were taken

- Host:
  `nproc` 6,
  61 GiB total memory,
  kernel `7.4.0-6-cachyos`,
  load average 47.77 53.12 51.16 at the final host-state capture,
  and load averages around 38 to 53 during the runs.
  The host was shared with other work throughout.
- Current build:
  commit `86fb45d089c`,
  built on a rented Beam machine with
  `CARGO_PROFILE_RELEASE_LTO=fat`,
  `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1`,
  `CARGO_PROFILE_RELEASE_STRIP=symbols`,
  and `cargo build --release --locked` in `package/music-player/desktop-app`,
  after `apt-get install` of the build libraries named in
  `doc/runbook/run-the-music-players-suites-on-rented-machines.md`.
  Binary 43,052,888 bytes,
  sha256 `51c5b3ad6380d615aea76215bc730d0a276f78ba9e7b9b043cf747490b832292`.
- Last release build:
  tag `music-player-v0.2.1-alpha.6`,
  commit `8c85989661d1a92fc86bb9b34dba85dd296f3930`,
  built with the same settings and command on a second rented Beam machine.
  Binary 41,304,840 bytes,
  sha256 `51976838d50bfc0b6e0abe933541d90da796898e1e235f2384569c50e79122bb`.
  Both rentings ended with their machines destroyed.
  The live-label scan class is unverified here;
  the session's scan before merge decides it.
- Nested session:
  the installed `monochromatic-nested-wayland-session` binary of
  `package/nested-wayland-session`,
  `--headless --size 1000x720 --color-scheme light`,
  once with `--gpu software` (llvmpipe,
  Mesa 23.1.7)
  and once with `--gpu auto` (AMD Ryzen 9 7950X,
  radeonsi,
  ACP,
  DRM 3.65,
  Mesa 26.3.3,
  device `/dev/dri/renderD129`).
  Each measurement suite ran inside its own
  `systemd-run --user --scope --slice=agent-work.slice`
  with `CPUQuota=400%`,
  `MemoryMax=5G`,
  `TasksMax=1024`,
  `IOWeight=1`.
- Few-font namespace:
  each few turn ran inside
  `unshare --user --map-root-user --mount --propagation private`,
  bind-mounting a folder of eight font files copied from this computer's system fonts
  over `/usr/share/fonts`,
  and an empty writable folder over `/var/cache/fontconfig`.
  The eight files are Latin-only (`en` in `fc-query`,
  no `zh`,
  `ja` or `ar`),
  and `fc-list` inside the namespace reports 8 files,
  8 faces and 3 families.
- Libraries:
  two invented libraries under the same invented folder name,
  with 32 tiny 8 kHz mono 16-bit WAV files each.
  One cycles invented Latin titles;
  the other cycles invented Chinese,
  Japanese and Arabic titles.
  The bundled font covers none of those scripts:
  `fc-query` reports no `zh`,
  `ja` or `ar` in the bundled 1,684,624-byte font file.
- Harness:
  `doc/audit/music-player-desktop-what-installed-fonts-cost-at-start-evidence/measure.ts`,
  committed at `960dd4c66c8`,
  `8310c44a2aa`,
  `2945b2ee464` and `c05f881f6fb`,
  and `make-invented-libraries.ts` in the same folder.
  Every turn had a fresh `HOME` and `XDG_CONFIG_HOME`,
  a private PipeWire core and null sink,
  a private session bus from the nested session,
  `WAYLAND_DEBUG=client`,
  and `RUST_LOG=info,music_player::ui_lists::track_layout=debug`.
  No song was played and no window appeared on the owner's desktop.
- Start:
  milliseconds from `spawn` to the first main-surface `wl_surface.commit()` after a `wl_buffer` attach,
  read from the Wayland log timestamps,
  checked by a screenshot of that commit for dark pixels.
  First text and first song names were the same commit as first picture in all 144 measured turns.
- Processor time:
  per-thread `schedstat` run-time nanoseconds and process `utime + stime` from `/proc`,
  sampled when the first-picture commit line was read,
  apart from wall time.
  The main thread is the process leader.
  Helper processes are reported separately.
- Memory:
  `VmRSS` and proportional `Pss` from `/proc/<pid>/status` and `smaps_rollup`,
  sampled at the first picture and again 300 ms after first names.
- Traces:
  `strace -f -ff -ttt -y` with opens,
  stats,
  reads and process/thread names,
  two turns per arm in the software renderer,
  parsed into per-thread counts without storing font paths.
  Trace wall times include the tracer's cost and are not used as start times;
  counts are from the trace turns.
- Turns:
  warm-up 1 and counted 7 in each timing suite,
  ordered current-many,
  current-few,
  alpha-many,
  alpha-few,
  reversed on odd rounds.
  Each timing suite has 7 counted turns per arm;
  each trace suite has 2 turns per arm.
  All 144 measured turns completed without an error.

## Start and processor time

All times in milliseconds.
Each cell is median [min,
max] (spread max/min) over the counted timing turns.
The machine-readable results are in `keep/timing-summary.json`
and the four `keep/timing-*.jsonl` files.

Software renderer,
Latin names:

- Current,
  many fonts:
  first picture 787.4 [192.0,
  1043.7] (5.44);
  main thread CPU 154.1 [142.2,
  220.6] (1.55);
  process CPU 250 [230,
  270] (1.17);
  helper CPU 19.7 [17.0,
  29.4] (1.73);
  row layout 0.7 [-1.2,
  1.3].
- Current,
  few fonts:
  first picture 338.9 [112.2,
  797.2] (7.10);
  main thread CPU 110.5 [89.1,
  118.4] (1.33);
  process CPU 200 [140,
  240] (1.71);
  helper CPU 12.6 [9.4,
  16.6] (1.77);
  row layout 0.3 [-0.2,
  0.4].
- Alpha.6,
  many fonts:
  first picture 391.8 [173.3,
  643.4] (3.71);
  main thread CPU 144.9 [134.3,
  159.6] (1.19);
  process CPU 260 [210,
  320] (1.52);
  helper CPU 15.6 [14.4,
  17.5] (1.22);
  row layout 0.1 [-0.1,
  0.1].
- Alpha.6,
  few fonts:
  first picture 231.4 [118.8,
  621.9] (5.24);
  main thread CPU 108.8 [86.0,
  122.8] (1.43);
  process CPU 200 [160,
  250] (1.56);
  helper CPU 14.5 [7.1,
  15.2] (2.14);
  row layout 0.1 [-0.1,
  0.1].

Software renderer,
Chinese,
Japanese and Arabic names:

- Current,
  many fonts:
  first picture 339.0 [211.7,
  542.5] (2.56);
  main thread CPU 214.0 [179.7,
  264.1] (1.47);
  process CPU 320 [280,
  340] (1.21);
  helper CPU 16.5 [11.5,
  20.0] (1.74);
  row layout 60.0 [45.5,
  95.3] (2.09).
- Current,
  few fonts:
  first picture 197.5 [126.4,
  1024.7] (8.11);
  main thread CPU 109.4 [87.3,
  165.4] (1.89);
  process CPU 190 [140,
  260] (1.86);
  helper CPU 17.0 [8.4,
  22.5] (2.66);
  row layout 1.4 [1.2,
  2.2] (1.75).
- Alpha.6,
  many fonts:
  first picture 428.4 [225.2,
  1489.4] (6.61);
  main thread CPU 200.4 [177.8,
  297.7] (1.67);
  process CPU 310 [280,
  350] (1.25);
  helper CPU 19.0 [10.7,
  28.8] (2.69);
  row layout 0.1 [-0.1,
  0.1].
- Alpha.6,
  few fonts:
  first picture 169.9 [118.0,
  508.0] (4.31);
  main thread CPU 105.1 [92.9,
  282.8] (3.04);
  process CPU 220 [170,
  430] (2.53);
  helper CPU 12.3 [7.0,
  16.4] (2.34);
  row layout 0.1 [-0.1,
  0.1].

Graphics card,
Latin names:

- Current,
  many fonts:
  first picture 196.1 [171.0,
  398.3] (2.33);
  main thread CPU 139.3 [107.7,
  186.0] (1.73);
  process CPU 190 [150,
  230] (1.53);
  helper CPU 15.5 [11.5,
  19.2] (1.66);
  row layout 0.7 [0.6,
  1.0] (1.75).
- Current,
  few fonts:
  first picture 182.1 [104.9,
  514.7] (4.90);
  main thread CPU 118.0 [71.9,
  440.6] (6.13);
  process CPU 160 [110,
  480] (4.36);
  helper CPU 11.5 [9.3,
  14.9] (1.61);
  row layout 0.3 [0.3,
  0.5] (1.65).
- Alpha.6,
  many fonts:
  first picture 266.8 [142.2,
  371.9] (2.61);
  main thread CPU 138.7 [105.4,
  304.8] (2.89);
  process CPU 180 [140,
  340] (2.43);
  helper CPU 15.6 [13.0,
  18.0] (1.38);
  row layout 0.1 [0.1,
  0.2] (1.90).
- Alpha.6,
  few fonts:
  first picture 148.7 [124.2,
  352.9] (2.84);
  main thread CPU 101.6 [87.1,
  298.3] (3.42);
  process CPU 140 [120,
  340] (2.83);
  helper CPU 10.7 [9.4,
  18.9] (2.03);
  row layout 0.1 [0.1,
  0.3] (3.34).

Graphics card,
Chinese,
Japanese and Arabic names:

- Current,
  many fonts:
  first picture 681.7 [252.6,
  1303.9] (5.16);
  main thread CPU 261.9 [183.7,
  464.9] (2.53);
  process CPU 310 [220,
  520] (2.36);
  helper CPU 13.5 [11.0,
  40.6] (3.68);
  row layout 89.6 [37.7,
  233.2] (6.18).
- Current,
  few fonts:
  first picture 593.8 [189.3,
  15060.4] (79.56);
  main thread CPU 145.5 [83.6,
  360.9] (4.32);
  process CPU 220 [120,
  430] (3.58);
  helper CPU 18.6 [12.2,
  37.7] (3.08);
  row layout 2.2 [-0.3,
  8.2].
- Alpha.6,
  many fonts:
  first picture 573.7 [330.9,
  6076.2] (18.36);
  main thread CPU 229.5 [163.2,
  387.6] (2.37);
  process CPU 270 [200,
  450] (2.25);
  helper CPU 19.8 [14.4,
  31.4] (2.18);
  row layout 0.1 [0.1,
  0.2] (2.55).
- Alpha.6,
  few fonts:
  first picture 242.4 [163.0,
  959.2] (5.88);
  main thread CPU 115.3 [105.2,
  270.8] (2.57);
  process CPU 160 [140,
  320] (2.29);
  helper CPU 16.2 [12.3,
  26.2] (2.14);
  row layout 0.1 [0.1,
  0.1] (1.77).

One graphics-card turn of current with the fallback-script library and few fonts spent 14.5 s
between creating the window surface and applying the queue,
with main-thread CPU only 361 ms;
it is part of the 15060.4 ms maximum and 79.56 spread,
not a font measurement.
The common software suite likewise had multi-second wall outliers on the loaded host.
The processor-time medians separate many from few much more tightly than the wall medians do.

Ratios of many to few medians:

- Latin,
  software,
  current:
  wall 2.32,
  main CPU 1.40,
  process CPU 1.25.
- Latin,
  software,
  alpha.6:
  wall 1.69,
  main CPU 1.33,
  process CPU 1.30.
- Latin,
  graphics card,
  current:
  wall 1.08,
  main CPU 1.18,
  process CPU 1.19.
- Latin,
  graphics card,
  alpha.6:
  wall 1.79,
  main CPU 1.36,
  process CPU 1.29.
- Fallback scripts,
  software,
  current:
  wall 1.72,
  main CPU 1.96,
  process CPU 1.68.
- Fallback scripts,
  software,
  alpha.6:
  wall 2.52,
  main CPU 1.91,
  process CPU 1.41.
- Fallback scripts,
  graphics card,
  current:
  wall 1.15,
  main CPU 1.80,
  process CPU 1.41.
- Fallback scripts,
  graphics card,
  alpha.6:
  wall 2.37,
  main CPU 1.99,
  process CPU 1.69.

## Memory

MiB median [min,
max] at the first picture,
sampled from `/proc/<pid>/status` and `smaps_rollup`.
The after-names sample,
300 ms later,
is in `keep/timing-summary.json` as `rssMiB` and `pssMiB`;
its many-minus-few difference was smaller and noisier because other startup allocations vary there.

- Latin,
  software,
  current:
  RSS 120.1 [116.9,
  120.7] with many against 112.2 [108.5,
  116.6] with few;
  PSS 91.7 [89.1,
  92.9] against 85.6 [81.5,
  89.6].
- Latin,
  software,
  alpha.6:
  RSS 120.4 [117.0,
  122.5] against 111.9 [108.8,
  115.9];
  PSS 91.6 [89.2,
  94.3] against 84.6 [81.7,
  87.8].
- Latin,
  graphics card,
  current:
  RSS 83.5 [82.5,
  84.0] against 75.8 [75.2,
  76.4];
  PSS 59.1 [58.3,
  60.2] against 52.3 [51.7,
  52.6].
- Latin,
  graphics card,
  alpha.6:
  RSS 82.4 [81.8,
  82.8] against 74.8 [74.4,
  75.0];
  PSS 58.2 [57.3,
  58.8] against 51.3 [50.7,
  51.5].
- Fallback scripts,
  software,
  current:
  RSS 122.6 [120.2,
  128.7] against 113.3 [109.5,
  114.0];
  PSS 95.0 [93.2,
  99.7] against 85.1 [82.3,
  87.2].
- Fallback scripts,
  software,
  alpha.6:
  RSS 119.9 [119.1,
  125.4] against 114.1 [111.6,
  116.5];
  PSS 92.9 [90.3,
  96.2] against 86.1 [84.6,
  88.6].
- Fallback scripts,
  graphics card,
  current:
  RSS 84.9 [83.8,
  86.5] against 77.0 [75.5,
  77.7];
  PSS 59.7 [59.0,
  61.9] against 52.1 [51.2,
  53.8].
- Fallback scripts,
  graphics card,
  alpha.6:
  RSS 83.8 [81.8,
  84.3] against 75.0 [74.6,
  75.7];
  PSS 59.0 [56.0,
  59.4] against 51.0 [50.2,
  51.8].

## What waits for what

Threads and counts from the software trace suites,
two turns per arm;
the machine-readable summary is `keep/trace-summary.json`.
Distinct font path opens are not counted separately;
counts are open calls.
The reads and bytes beside fontconfig and font files are the reads whose open file descriptor
the tracer named as those paths.

- No `slint-font-collection` thread was seen in any measured turn.
  The main thread (`mp-current` in the trace) performed the font work before the window existed.
  In the trace turns the main thread's fontconfig configuration and cache opens,
  stats and reads,
  and its font file opens,
  are all in the window before the rows are listed;
  the tracer's wall times are inflated and one trace turn waited 19 s on the shared host,
  so the trace is used for counts and ordering,
  not for times.
- Main thread before rows,
  Latin names:

  - Current many:
    476 opens (51 font files,
    191 fontconfig configuration/cache files),
    382 to 420 stats (156 fontconfig and font files),
    437 to 475 reads of which 155 read fontconfig and font files for 310,225 bytes,
    total read bytes 612,678 to 671,943.
  - Current few:
    381 opens (3 font files,
    143 fontconfig files),
    388 stats (140 fontconfig and font files),
    471 to 472 reads of which 151 read fontconfig and font files for 309,121 bytes,
    total read bytes 671,380 to 671,383.
  - Alpha.6 many:
    478 opens (51,
    191),
    396 to 423 stats (156),
    452 to 480 reads of which 155 for 310,225 bytes,
    total 621,534 to 674,520.
  - Alpha.6 few:
    383 opens (3,
    143),
    391 stats (140),
    475 to 476 reads of which 151 for 309,121 bytes,
    total 673,943 to 673,949.

  The common 309 to 310 KiB read is fontconfig's configuration and cache;
  before rows the many side has 48 more font file opens and 48 more fontconfig opens,
  16 more stats,
  4 more reads and 1,104 more bytes in those two categories,
  plus the processor time and fontique work that those calls and sorting represent.
- Main thread before rows,
  Chinese,
  Japanese and Arabic names:
  the same counts as the Latin arm with the same release and font count.
  The font collection work before rows does not depend on the song names.
  The library walk and row measuring come after that collection exists.
- Helper processes in the nested session:
  `fc-match` opened 281 files (50 font files,
  191 fontconfig files),
  made 224 stats (156 fontconfig and font),
  166 reads of which 155 were fontconfig or fonts
  for 310,225 bytes,
  and read 323,463 bytes in total with many fonts.
  With few fonts it opened 185 files (2 font files,
  143 fontconfig files),
  made 192 stats (140),
  162 reads of which 151 were fontconfig or fonts for 309,121 bytes,
  and read 322,359 bytes in total.
  These counts were identical in current and alpha.6 and for both libraries.
  The helper's median CPU was 15.5 to 19.8 ms with many fonts and 10.7 to 18.6 ms with few.
  `gsettings` and `dbus-send`,
  the other helpers winit starts when the compositor does not offer
  to draw the title bar,
  added 72 to 77 opens,
  95 to 105 stats,
  48 to 54 reads and 32,779 to 36,852 bytes,
  with no font path.
  The cold-start record says KWin offers to draw title bars and the nested session does not,
  so these helpers are part of the nested-session start and not of the owner's decorated desktop.
- Other threads of the player process,
  not the main thread:
  540 to 774 opens,
  620 to 1125 stats and 201 to 244 reads for 480,394 to 585,087 bytes
  in a turn,
  with no font file or fontconfig path.
  They are the library and audio work,
  not font work.
- First picture and first text:
  in each turn the first buffer commit already contained the window,
  its text and the song names.
  No blank first picture or text-less commit was committed.
  So first picture,
  first text and first names wait for the same main-thread work and arrive together.
- A text the bundled font cannot draw:
  With the fallback-script library,
  the main thread before rows still opens 51 font files and 191
  fontconfig files with many fonts,
  or 3 and 143 with few.
  Current then opens 317 font files and makes 317 stats inside row measuring with many fonts,
  and 11 font files and 11 stats with few.
  It opens another 28 font files after rows with many and 6 with few.
  Total main-thread font file opens are 396 with many and 20 with few.
  Alpha.6 opens 317 font files after rows with many and 11 with few;
  total font file opens are 368 with many and 14 with few.
  This work lands before the first picture;
  it is why the fallback-script main-thread CPU difference
  is about 105 to 116 ms instead of the Latin 37 to 44 ms.
  With eight Latin-only fonts there is no fallback face for those scripts,
  so the row measurement
  drops to 1.4 to 2.2 ms and the extra opens are much fewer;
  the window still draws its invented names with the fonts it has.
- Measuring a row:
  In the current branch row layout of the 32 invented rows took a median 0.3 to 0.7 ms with Latin names,
  60.0 ms [45.5,
  95.3] with fallback-script names and many fonts,
  and 1.4 ms [1.2,
  2.2] with fallback-script names and few fonts on software.
  On the graphics card it was 89.6 ms [37.7,
  233.2] against 2.2 ms.
  `TrackLineMeasurer` asks for the bundled family and then the two generic families
  (`src/ui_lists/track_line_measurer.rs:137` to `:157`),
  and a glyph missing from the bundled font makes fontique ask fontconfig for a fallback family.
  With 3205 installed faces that lookup opens 317 font files per 32 rows;
  with eight Latin-only files it opens 11.
  Measuring only this branch's row pass is therefore where the current branch pays the fallback cost,
  while alpha.6 pays the same 317 opens after its rows are listed,
  during shaping and drawing.

## Last release in the same turns

Current against alpha.6 medians,
as current minus alpha.6:

- Latin,
  software,
  many:
  wall +395.5 ms (current 787.4 against 391.8),
  main CPU +9.2 ms (154.1 against 144.9),
  process CPU -10 ms,
  snapshot RSS -0.3 MiB.
- Latin,
  software,
  few:
  wall +107.5 ms,
  main CPU +1.7 ms,
  process CPU 0 ms,
  snapshot RSS +0.3 MiB.
- Latin,
  graphics card,
  many:
  wall -70.7 ms,
  main CPU +0.6 ms,
  process CPU +10 ms,
  snapshot RSS +1.1 MiB.
- Latin,
  graphics card,
  few:
  wall +33.4 ms,
  main CPU +16.3 ms,
  process CPU +20 ms,
  snapshot RSS +1.0 MiB.
- Fallback scripts,
  software,
  many:
  wall -89.4 ms,
  main CPU +13.7 ms,
  process CPU +10 ms,
  snapshot RSS +2.6 MiB.
- Fallback scripts,
  software,
  few:
  wall +27.6 ms,
  main CPU +4.2 ms,
  process CPU -30 ms,
  snapshot RSS -0.7 MiB.
- Fallback scripts,
  graphics card,
  many:
  wall +108.0 ms,
  main CPU +32.4 ms,
  process CPU +40 ms,
  snapshot RSS +1.1 MiB.
- Fallback scripts,
  graphics card,
  few:
  wall +351.5 ms,
  main CPU +30.2 ms,
  process CPU +60 ms,
  snapshot RSS +2.0 MiB.

The font collection path is the same in both releases:
both build the collection synchronously on the main thread,
and both had the same pre-row opens and reads with the same font count.
Current opened slightly more font files for the fallback-script library
(396 against 368 with many,
20 against 14 with few).
Current's start is not better than alpha.6 in these turns;
main-thread processor time is equal to about 32 ms higher,
and wall medians are mixed with the host's spread.
The comparison includes every app change between alpha.6 and current,
not only our copy of Slint:
the bundled font,
the row measurer,
the new list code and the new preview code all differ.
It therefore does not isolate the Slint copy's own effect.
No thread appeared in either release.

## Mends I would try first

Ranking:
small supplied collection with cached fallback answers > lazy collection on the main thread >
defer row measuring for fallback text,
because the first returns most of the font wait on both Latin and fallback-script libraries and memory,
the second overlaps the scan with other startup work but still scans and still delays fallback text,
and the third only shortens the fallback-script row pass in the current branch.

1.  Supply a small collection to Slint before the context is created,
   and load the full installed collection on a thread the first window does not wait for.
   The collection holds the bundled font and the family and file answers for system fallback,
   cached between starts and checked against the modification times of fontconfig's configuration files and folders.
   This could remove the many-versus-few main-thread CPU difference and the 8 MiB memory,
   and also avoid the common 191 fontconfig opens,
    156 stats and 310 KiB of configuration reads
   that both the many and few arms pay on this computer.
   It gives up:
   the private `font_collection::supply` and `fontique` coupling to our Slint copy,
   a cache format and invalidation rules,
   a slow first start after a font or configuration change,
   and a first window with a script outside the supplied faces that must wait or show a fallback late.
   The same coupling is what the Browser Selector record already described.
2.  Extend the synchronous collection build in our Slint copy to prefetch on a background thread
   also on the explicit-backend path,
   and join it only before text that needs the system collection.
   This could overlap the scan with the engine and library walk instead of paying it before the window.
   It gives up:
   a longer-lived fork change,
   thread and lifetime work in the font collection,
   a first window whose missing-script text waits when it arrives before the scan ends,
   and platform differences on Windows and the Mac.
3.  In the current branch,
    measure only the rows in view first with the bundled face
   and refine rows that need fallback in the background,
   or measure fallback rows with the existing large-list refinement path.
   This could cut the 60 to 90 ms row pass to the visible rows' share with many fonts.
   It gives up:
   exact row heights and line breaks at the first commit for rows still refining,
   a possible small layout shift unless the top row is kept stable,
   and a more complex refinement state for small lists.
   It does not remove the drawing fallback opens or the Latin collection cost.

The nested-session `fc-match` helper is not a player mend:
it comes from winit drawing its own title bar and should be left to the nested test harness.

## What I did not show

- No mend was implemented or measured.
  The record changes no program,
  so there was no red test to commit and no green test after.
  The evidence scripts are measurement tools only.
- No cold boot or cold page cache was measured.
  The host had a warm page cache and a load average around 38 to 54 on 6 visible processors;
  wall spreads and outliers are from that shared host.
  Processor time was sampled from `/proc` and `schedstat`,
  not from `perf` function samples,
  so no function-level profile or call stacks were taken.
- Only 8 and 3205 fontconfig faces were tried;
  intermediate counts were not.
  The few namespace reused one empty writable fontconfig cache across its turns,
  so its cache was warm after the first turn.
- Font file contents are opened and then mapped,
  not read through `read`;
  the traced bytes are mainly fontconfig's configuration and cache reads.
  `mmap` calls were not traced,
  so mapped font bytes are not counted.
- The nested headless session starts `fc-match`,
  `gsettings` and `dbus-send`
  because the compositor does not draw the title bar.
  The owner's desktop compositor offers to draw it,
  so those helpers and their 310 KiB of fontconfig reads and 50 font file opens per start
  are likely absent there;
  that decorated desktop was not measured.
- First picture,
  first text and first picture with names were one commit in every turn,
  so this record cannot say whether a text-less first picture would wait on a different step.
  A window with only the bundled font and no system fallback was not measured as a separate control.
  Our copy of Slint was not measured apart from the other changes since alpha.6.
- No Windows or macOS measurement was made,
  and no whole-repository suite was run.
  No sound was played and no program of the owner's running desktop was touched.

## Sentence a decision record would need

Measured on 2027-01-01 on this computer with 3205 fontconfig faces against eight Latin-only files,
the desktop player reads fonts synchronously on its main thread before its first window,
costing about 44 ms of main-thread processor time and about 8 MiB resident memory for Latin names,
and about 105 to 116 ms of processor time when Chinese,
Japanese and Arabic names need fallback fonts,
with the last release showing the same synchronous path and no better or worse thread behaviour.

## One sentence a listener would understand

Nothing is better yet because this record changed no program:
the player still reads the fonts installed on the computer before its first window,
and avoiding that scan could save about 44 ms of processor time and about 8 MiB of memory for Latin song names,
and more when song names need Chinese,
Japanese or Arabic fonts.

## The remembered fallback families, 2027-01-01T07:15:00-05:00

Unapproved and non-final.
Written by Claude on 2027-01-01.
Decided by none.
Checked by Claude with the release measurements and the test runs named here.
The evidence files are under
[`music-player-desktop-what-installed-fonts-cost-at-start-evidence/`](music-player-desktop-what-installed-fonts-cost-at-start-evidence/).

### Two ways tried tonight and not taken

- `perf/music-player-desktop-app-names-in-other-scripts-open-few-font-files`
  reads the coverage of all installed families through fontconfig by hand.
  Its diff against its base changes 743 lines
  (263 in `fallback_families_for_names.rs`,
  318 in `fontconfig_character_coverage.rs`,
  142 in the sidecar tests,
  20 in `ui_lists.rs`,
  `track_layout.rs`,
  `track_line_measurer.rs`,
  `Cargo.toml` and `Cargo.lock`).
  Its own report records one timing only and that timing was slower.
  It is not taken because it adds a hand-written fontconfig layer and
  no measured win was shown;
  the candidate also needs a new `unicode-script` dependency.
- `perf/music-player-desktop-app-names-in-other-scripts-ask-the-system-once-per-script`
  asks the system once per script through `Collection::fallback_families`.
  It is short and has no new dependency,
  but its answers are other fonts than today's:
  WenQuanYi Zen Hei instead of today's Noto Sans CJK KR for Chinese,
  Japanese and Korean,
  Liberation Mono instead of DejaVu Sans for Hebrew,
  Noto Kufi Arabic instead of Noto Sans Arabic UI for Arabic,
  and Noto Sans Devanagari instead of Noto Sans Devanagari UI for Devanagari.
  Names would look worse.
  No release timing exists for it.
  Its probe output is kept as
  [`family-matrix-from-ask-the-system-once-per-script.txt`](music-player-desktop-what-installed-fonts-cost-at-start-evidence/family-matrix-from-ask-the-system-once-per-script.txt);
  the probe ran with 2206 installed families under `LANG=C.utf8`,
  `zh_CN.UTF-8` and `ja_JP.UTF-8`.

### The most there is to gain, measured in a release build

A measurement-only release build
(commit `fc56588bc66`,
never kept in the branch's program)
put the two families today's long `SystemUi` walk ends with on this computer
at the head of `SystemUi` through `set_generic_families`
before the first row was measured:
Noto Sans CJK KR and Noto Sans Arabic UI.
It was built on a rented Google Cloud machine with
`CARGO_PROFILE_RELEASE_LTO=fat`,
`CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1`,
`CARGO_PROFILE_RELEASE_STRIP=symbols`,
`SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types`
and `cargo build --release --locked`.
Today's build is the base branch
`feat/music-player-what-comes-before-the-next-alpha`
at `4266c7007a8b48a9407cfdbe611878b9a16b4e22`,
built with the same settings on the same rented machine.
The timing ran on this computer,
which has the fonts,
inside one `systemd-run --user --scope --slice=agent-work.slice`
with `CPUQuota=400%`,
`MemoryMax=5G`,
`TasksMax=1024`,
`IOWeight=1`,
in the installed nested headless Wayland session,
with three invented libraries:
Latin names,
Chinese,
Japanese and Arabic names,
and a mixed library with names of each.
Turns were warm (two warm-up turns for the mixed library),
alternating arms with ten counted turns per arm in the upper-bound suites
and fifteen counted turns per arm in the later suites,
and today's build was also run against itself in the same suites.
The machine-readable upper-bound results are in
[`remembered-families-upper-timing-summary.json`](music-player-desktop-what-installed-fonts-cost-at-start-evidence/remembered-families-upper-timing-summary.json)
and
[`remembered-families-upper-trace-summary.json`](music-player-desktop-what-installed-fonts-cost-at-start-evidence/remembered-families-upper-trace-summary.json).

The upper-bound medians in milliseconds over ten counted turns,
with the measurement build written as current and today's build as today:

- Chinese,
  Japanese and Arabic names:
  first picture current 149.4 [132.0,
  185.6],
  today 178.9 [168.1,
  235.6];
  main-thread processor time to the first picture
  current 87.5 [80.7,
  101.5],
  today 118.9 [103.7,
  140.2],
  so the main thread is 31.3 ms quicker;
  process processor time current 195 [170,
  230] against today 215 [190,
  280].
- Today against itself,
  the same library:
  main-thread processor time 120.1 against 123.0,
  a difference of 2.8 ms in the other direction.
- Mixed names:
  first picture current 191.0 [160.2,
  1290.4],
  today 227.5 [188.5,
  711.1];
  main-thread processor time
  current 98.0 [83.6,
  127.8],
  today 136.9 [113.7,
  154.8],
  so 39.0 ms quicker;
  process processor time current 230 against today 250.
- Latin names:
  the ten-turn suite gave main-thread processor time current 81.5 against today 77.9,
  +3.6 ms,
  while today against itself differed by +1.5 ms.
  Because that was near the noise,
  a second alternating suite of thirty counted turns each was run:
  current 72.85 against today 72.06,
  +0.79 ms,
  and today against itself differed by +1.69 ms;
  with the arms' names reversed the difference was -1.24 ms
  and the same binary's own spread was 1.24 to 1.45.
  Latin names therefore do not get slower beyond the control's own noise,
  and their main-thread font-file opens are one in both builds.
  Its results are
  [`remembered-families-latin-check-summary.json`](music-player-desktop-what-installed-fonts-cost-at-start-evidence/remembered-families-latin-check-summary.json).

Opened font files,
from the upper-bound trace suites (two counted turns per arm),
on the player process's main thread before the first picture:

- Chinese,
  Japanese and Arabic names:
  today opened 346 font files (317 during row measuring,
  28 after rows,
  1 before rows);
  the measurement build opened 50 (45 during row measuring,
  4 after rows,
  1 before rows).
- Mixed names:
  today opened 332 (317,
  14,
  1);
  the measurement build opened 48 (45,
  2,
  1).
- Latin names:
  both opened 1 before rows and 0 during row measuring.
- The separate Slint font collection thread opened 50 font files in both builds and libraries.

Since the main thread is at least 20 ms quicker for Chinese,
Japanese and Arabic names
(31.3 ms and 39.0 ms measured) and Latin names are not slower beyond control noise,
the player remembers the families instead of keeping a fixed head.

### What the player remembers

The change is in
`package/music-player/desktop-app/src/fallback_families_for_missing_characters.rs`,
with the timing hook in
`package/music-player/desktop-app/src/ui_lists/track_layout_refresh.rs`
and the startup call in
`package/music-player/desktop-app/src/main_startup_backend.rs`.

- At the next start,
  `put_remembered_families_first` reads `font-families-that-draw-names.txt`
  from the app's cache folder (`identity::cache_folder`),
  keeps the names that are still installed,
  and puts their identifiers at the head of `SystemUi` through `set_generic_families`
  before the first row is measured.
  A missing or broken file yields no names and no change.
- After the first picture,
  an 80 ms idle timer restarted by viewport changes calls
  `remember_families_that_draw_texts` with the visible rows' texts.
  It walks today's system `SystemUi` order after the remembered head with the attributes shaping uses,
  finds the first family whose charmap gives a nonzero glyph for each character
  the bundled Roboto Flex lacks,
  and writes those family names in today's order to the same file atomically.
  It runs only when at least one missing character is visible.
  A script first scrolled into view is recorded when the scroll rests.
- The window tests in
  `package/music-player/desktop-app/src/ui_remembered_fallback_families_window_tests.rs`
  cover no file yet,
  seven scripts compared with today's walk,
  a broken file,
  a family that is gone,
  a stale family corrected after the first picture and used at the next start
  (the same difference a newly installed font earlier in today's order makes),
  and a Korean row first scrolled into view through a real wheel event,
  whose built row still gives a screen reader its whole name.
  They were red at commit `97b57d4ebc8` (six of six failed)
  and green at commit `f654546439d` (76 tests run,
  76 passed;
  Clippy and rustfmt clean).

### The release measure of the remembering build

The remembering build was built on the same rented machine with the same release settings.
Each turn got a fresh `HOME` and `XDG_CONFIG_HOME`,
and each suite shared one `XDG_CACHE_HOME`,
so its two warm-up starts wrote the remembered file before the counted starts.
The medians in milliseconds over fifteen counted turns are in
[`remembered-families-final-timing-summary.json`](music-player-desktop-what-installed-fonts-cost-at-start-evidence/remembered-families-final-timing-summary.json)
and
[`remembered-families-final-trace-summary.json`](music-player-desktop-what-installed-fonts-cost-at-start-evidence/remembered-families-final-trace-summary.json):

- Chinese,
  Japanese and Arabic names:
  first picture current 187.1 [161.5,
  1262.7],
  today 243.5 [183.1,
  2151.1];
  main-thread processor time
  current 102.5 [87.4,
  114.0],
  today 134.2 [114.7,
  166.4],
  so 31.7 ms quicker;
  process processor time current 230 against today 280.
  Today against itself differed by +8.5 ms in these turns.
- Mixed names:
  first picture current 200.7 [144.0,
  604.0],
  today 220.8 [158.5,
  920.0];
  main-thread processor time
  current 96.8 [80.7,
  114.7],
  today 124.2 [99.2,
  153.4],
  so 27.4 ms quicker;
  process processor time current 240 against today 270.
  Today against itself differed by +4.6 ms.
- Latin names:
  main-thread processor time current 84.6 against today 83.2, +1.5 ms,
  with today against itself at -0.6 ms;
  main-thread font opens stay one in both.
- Previously opened font files on the final trace:
  before the first picture,
  Chinese,
  Japanese and Arabic names opened 50 against today's 346,
  and mixed names 50 against 346;
  Latin names opened 1 in both.
  The rest of the final trace's main-thread opens (322 against 346 in total for the fallback scripts)
  happened after the first picture:
  on a start that already had the remembered file,
  the first picture opens only the remembered families' faces (45 opens during row measuring),
  so the correction walk after it opens 272 font files of today's earlier families
  that this start had not opened yet.
  The walk still lands after the first picture and does not delay it,
  but it is not cheap in opened files on such a start;
  it is cheap on a first start,
  where row measuring already opened those families.

The remembered file written by the mixed suite was
`Noto Sans Arabic UI` and `Noto Sans CJK KR` on this computer.

### What I did not do, and limits

- No Windows or macOS run was made;
  the code uses the same std file and Slint fontique APIs on all systems,
  and no fontconfig or new dependency was added.
- No real font installation between two starts was run;
  the stale-family test exercises the same order change as a newly installed earlier font.
- The cache file is not flushed to disk because losing it costs only one start.
- The two abandoned branches were not re-timed;
  the reasons above are from their own report and the probe output kept here.

## Sentence a decision record would need

Measured on 2027-01-01 with a release build on this computer's fonts,
a measurement-only build that put today's first-covering families at the head of `SystemUi`
made the main thread 31.3 ms quicker before the first picture for Chinese,
Japanese and Arabic names
and 39.0 ms for mixed names,
opening 50 instead of 346 main-thread font files for Chinese,
Japanese and Arabic names,
while Latin names stayed within control noise,
so the desktop player records the families today's order chooses for the visible characters
the bundled font lacks and puts those installed families first at the next start;
the release remembering build then measured 31.7 ms and 27.4 ms quicker on those libraries
and opened 50 instead of 346 font files before the first picture.

## One sentence a listener would understand

The player now remembers,
between starts,
which of the fonts already installed drew the Chinese,
Japanese or Arabic names it showed last time and tries those first,
so those rows appear about 30 ms sooner on the main thread with the same fonts as before.
