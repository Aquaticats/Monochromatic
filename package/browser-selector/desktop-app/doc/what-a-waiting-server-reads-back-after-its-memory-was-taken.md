# What a waiting picker server reads back after its memory was taken

Status:
unapproved and non-final.
Written on 2026-12-25T04:37:04-05:00 by an agent run through Pi,
from a measurement run on a rented machine.
Claude read it on the same day and corrected what it says about touching the pages.
What is done:
the real picker server ran in the headless nested Wayland session,
alone in a cgroup of its own,
for three trials of each of five arms.
What is checked:
the page sizes and fault counts below came from `/proc/<pid>/smaps`,
`/proc/<pid>/stat` and `/proc/<pid>/io` around a second window,
repeated three times per arm;
the measuring scripts are in the appendix.
What is open:
nothing here was measured on the owner's machine,
on the owner's kernel or fonts,
or under real desktop load;
the recommendation is unapproved.
What the server does since 2026-12-25:
it locks its private memory,
and helper programs lock the pages of its files
(the section "Another process locks the server's files",
and the README's part on the server).
The target `test.memory-taken` repeats the measurement as a test:
at most 8 major faults for the second and the fourth window,
a bound that allows a page a later window newly touched.

## The question

A link asks a waiting picker server for one window.
The server has waited up to three hours,
and on the owner's machine an idle program's pages can be more than half swapped out,
so the server's pages may have left memory before the link arrives.
This page measures what the next window needs,
what comes back from disk or swap when the server's memory has been taken,
and how each proposed way of holding that memory behaves.

## The machine and the run

The run used a rented Beam machine at commit `bc335014aa3`,
whose product source equals the branch's merge commit `6437875a545`.
The machine had 4 vCPUs and 16 GiB of memory,
Ubuntu 24.04.5 LTS on kernel 6.18.64 x86_64.

The root filesystem was overlayfs.
A direct `swapon` of a file on it failed with `Invalid argument`,
so the 2 GiB swap file was attached through a loop device,
`/dev/loop0`,
over the same file.
The guest had eight DejaVu font files from `fonts-dejavu-core`.
`RLIMIT_MEMLOCK` was 8,388,608 bytes soft and hard,
and `ulimit -l` printed `8192` (KiB).

`/sys/fs/cgroup` was mounted as cgroup2 with options
`rw,nosuid,nodev,noexec,relatime,nsdelegate`:
it has no `memory_recursiveprot`.
The memory controller was enabled in the root and in the
`/sys/fs/cgroup/wq-picker-parent` group.
The parent's `memory.low` was `0`.

The runner built both release binaries with
`cargo build --release --locked`:
the server and client from `package/browser-selector/desktop-app`,
and the compositor from `package/nested-wayland-session/cli`.
It started the real server inside the compositor with
`--headless --gpu software --color-scheme light --accessibility`,
as the Wayland tests do,
with a disposable home holding the same fixture browsers,
a private runtime folder,
and an empty `XDG_DATA_DIRS`.
A wrapper script wrote the server's own process number into
`cgroup.procs` before `exec`,
so only the server belonged to the trial's cgroup,
not the compositor,
the client or the measuring script.
The real client `monochromatic-browser-selector` opened each window.
The script closed a window by sending `key esc` to the compositor's control socket.

Before each trial the script ran `sync` and wrote `3` to
`/proc/sys/vm/drop_caches`,
so the first window loaded and charged the server's file pages to the trial's cgroup.
Without that,
later trials found the binary and libraries in another cgroup's page cache,
and `memory.reclaim` of the server's cgroup could not evict them.
This is a limit of the method as well as a control:
on the owner's machine some library pages may already be in a page cache charged elsewhere.

Each trial did this:
1. Start the compositor and server,
   with a fresh cgroup and empty page cache.
2. Open the first link,
   let its window show,
   close it,
   and wait 3.0 s without a window.
3. For the control arm,
   take no memory.
   For the reclaim arm,
   write `memory.current` to `memory.reclaim` until two writes
   changed it by less than 32 kB.
   The kernel answered `EAGAIN` after each partial reclaim,
   so the loop counted that write as progress and repeated it;
   every reclaim trial took three writes.
   The `swapmax0` arm set `memory.swap.max` to `0` before the server started.
   The `memlow` arm set `memory.low` to `1G` on the server's cgroup before reclaim.
   The `touch_reclaim` arm touched every present page of the server through
   `/proc/<pid>/pagemap` and `/proc/<pid>/mem` before reclaim.
4. Write `1` to `/proc/<pid>/clear_refs`,
   read `smaps`,
   `stat` and `io`.
5. Open the second link,
   let its window show,
   and read `smaps`,
   `stat` and `io` while
   that window is still open.
6. Close the second window and stop the server and compositor.

There were three trials per arm,
fifteen trials together,
with the arm order reversed in the middle round.
Every size below is in kB as `smaps` reports them (1024 bytes each),
or in bytes where `/proc/<pid>/io` reports bytes.
Where a number is a median,
the range in parentheses is the lowest to highest of its three trials.

## What the second window touches

The control arm opened the second window with no memory taken.
Before it opened,
all referenced bits were cleared;
the sizes below are the `Referenced` sizes in `smaps` read while the window was open.

- `shared_memory`:
  7,200 kB (7,200 to 7,200).
  This is the window's shared memory buffer,
  newly created for the second window.
  It was zero-filled and needed no disk read:
  the control arm's
  `read_bytes` was 0 and its major faults were 0.
  The buffer is allocated when a window opens,
  so it is not memory the idle server
  must hold between links.
- `program_file`:
  4,528 kB (4,528 to 4,588).
- `libraries`:
  4,164 kB (4,020 to 4,172),
  of which the separately measured files were:
  - `/usr/lib/x86_64-linux-gnu/libc.so.6`:
    1,600 kB (1,524 to 1,608)
  - `/usr/lib/x86_64-linux-gnu/libglib-2.0.so.0.8000.0`:
    828 kB (788 to 856)
  - `/usr/lib/x86_64-linux-gnu/libgio-2.0.so.0.8000.0`:
    592 kB (568 to 600)
  - `/usr/lib/x86_64-linux-gnu/libgobject-2.0.so.0.8000.0`:
    352 kB (348 to 352)
  - `/usr/lib/x86_64-linux-gnu/libm.so.6`:
    284 kB (264 to 296)
  - `/usr/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2`:
    228 kB (228 to 228)
  - `/usr/lib/x86_64-linux-gnu/libz.so.1.3`:
    72 kB (72 to 72)
  - `/usr/lib/x86_64-linux-gnu/libpcre2-8.so.0.11.2`:
    64 kB (48 to 64)
  - `/usr/lib/x86_64-linux-gnu/libwayland-client.so.0.22.0`:
    40 kB (40 to 40)
  - `/usr/lib/x86_64-linux-gnu/libffi.so.8.1.4`:
    36 kB (36 to 36)
  - `/usr/lib/x86_64-linux-gnu/gconv/gconv-modules.cache`:
    28 kB (28 to 28)
  - `/usr/lib/x86_64-linux-gnu/libgmodule-2.0.so.0.8000.0`:
    16 kB (16 to 16)
  - `/usr/lib/x86_64-linux-gnu/libxkbcommon.so.0.0.0`:
    12 kB (12 to 12)
  - `/usr/lib/x86_64-linux-gnu/libgcc_s.so.1`:
    4 kB (4 to 4)
  - `/usr/lib/x86_64-linux-gnu/libselinux.so.1`:
    4 kB (4 to 4)
- `private_memory`:
  940 kB (936 to 984).
- `font_files`:
  104 kB (104 to 104).
- `caches`:
  0 kB (0 to 0).
- `kernel_special`:
  4 kB (4 to 4).
- `other_files`:
  0 kB (0 to 0).
- Total touched:
  16,944 kB (16,796 to 17,044).
- Total touched other than the new shared memory buffer:
  9,744 kB (9,596 to 9,844).

After the first window closed and before the second opened,
the server held a median of 22,260 kB of resident memory (22,024 to 22,544):
12,480 kB program file,
7,140 kB libraries,
1,816 kB private memory,
492 kB font files,
344 kB caches,
and 4 kB kernel special.
So the second window's hot old pages were about 9.5 MiB of a 22.3 MB resident set;
the other pages were held from startup and the first window but not referenced by the second window.

## What comes back after its memory was taken

In the reclaim arm,
`memory.current` began around 26.7 MB and ended around 1.1 to 1.4 MB,
with `memory.swap.current` rising to 2.87 to 2.89 MB.

The second window then did this,
against the control arm:

- Touched 22,116 kB (21,948 to 22,276),
  which includes the same 7,200 kB new shared buffer.
- Restored 18,272 kB (18,244 to 18,520) of resident memory,
  of which 7,200 kB was the new shared buffer.
  Restored other than the shared buffer:
  11,072 kB (11,044 to 11,320).
  By kind,
  restored excluding the 7,200 kB shared buffer:
  - `program_file`:
    9,392 kB (9,312 to 9,576)
  - `private_memory`:
    944 kB (928 to 948)
  - `font_files`:
    480 kB (460 to 484)
  - `libraries`:
    316 kB (272 to 324)
- Swapped in 1,288 kB (1,272 to 1,288):
  - `private_memory`:
    936 kB (920 to 936)
  - `program_file`:
    280 kB (280 to 280)
  - `libraries`:
    72 kB (72 to 72)
- Took 383 major faults (376 to 390) and 2,042 minor faults (2,038 to 2,048).
- Read 14,393,344 bytes from storage through `/proc/<pid>/io` `read_bytes`
  (14,385,152 to 14,393,344 bytes).

The control arm took 0 major faults and 0 `read_bytes` bytes,
with 1,805 minor faults (1,805 to 1,807).
Its restored memory was 7,212 kB (7,212 to 7,276),
almost all the new 7,200 kB shared buffer.

Major faults count fault events,
not pages fetched:
one fault can map a readahead cluster,
so 383 major faults went with 14.39 MB of `read_bytes` and about 10.3 MB of restored
file-backed and swapped pages.
The cold second window also referenced 22,116 kB rather than the warm 16,944 kB:
page faults mapped readahead pages into the program file and fonts that the warm window
did not reference.

The methods arms,
each three trials,
changed the result as follows:

- `swapmax0`,
  with `memory.swap.max` set to `0` before the server started:
  - restored 17,044 kB (16,976 to 17,096),
    of which 7,200 kB was the new shared buffer;
  - swapped in 0 kB;
  - `private_memory` restored 8 kB (8 to 12),
    so private pages stayed resident;
  - `program_file` restored 9,220 kB (9,116 to 9,220),
    `libraries` 236 kB (208 to 284),
    `font_files` 408 kB (384 to 412);
  - took 196 major faults (196 to 196) and 1,910 minor faults (1,908 to 1,912);
  - read 12,693,504 bytes (12,693,504 to 12,693,504).
- `memlow`,
  with `memory.low` set to `1G` on the server's own cgroup:
  - restored 18,348 kB (18,280 to 18,416),
    swapped in 1,292 kB (1,264 to 1,344);
  - took 388 major faults (378 to 394) and 2,041 minor faults (2,036 to 2,049);
  - read 14,385,152 bytes (14,381,056 to 14,458,880).
- `touch_reclaim`,
  after touching every present page through `/proc/<pid>/mem`:
  - touched 5,618,
    5,505 and 5,550 present pages (22.5 to 23.0 MB)
    in 4.2,
    3.9 and 3.8 ms;
  - restored 18,284 kB (18,256 to 18,344),
    swapped in 1,276 kB (1,272 to 1,276);
  - took 378 major faults (365 to 391) and 2,048 minor faults (2,030 to 2,056);
  - read 14,389,248 bytes (14,360,576 to 14,393,344).

While idle for 3.0 s after the first window,
the server had one voluntary context switch in every trial
and no involuntary switch,
so the waiting server itself wakes about once in 3 s at most.

## Comparing the ways

### mlock the needed pages

Tried with a throwaway child process that dropped to uid 65534,
set `RLIMIT_MEMLOCK` to 8 MiB soft and hard,
allocated and touched memory,
and called `mlock`:

- 4 MiB locked successfully.
- 8 MiB locked successfully.
- 9 MiB failed with `ENOMEM`.
- 32 MiB failed with `ENOMEM`.
- 17,350,656 bytes failed with `ENOMEM`.
  That last size was the measured warm touched set of the control arm.

It covers any chosen 8 MiB of the 9,744 kB old working set,
so about 84% of the pages the second window used before its new buffer.
File-backed pages are a good choice for the lock,
because the program file,
libraries and fonts account for most of the 14.39 MB disk read.
It costs no processor time while waiting,
only 8 MiB of memory that cannot be swapped or reclaimed,
which adds to pressure and can make out-of-memory situations worse.
What rules out mlock alone is the 8 MiB limit:
the measured old working set is 9.5 MiB,
and the missing 1.5 MiB still comes from disk or swap.
Nothing here needs an administrator at 8 MiB;
locking more would need a higher limit or a privileged process.

### Choosing single pages inside the server was tried

A run through Pi built this on the branch
`perf/browser-selector-desktop-app-the-waiting-server-holds-what-a-window-needs`
on 2026-12-25,
and the branch is not merged.
The server marked its pages as unreferenced,
let a window open and close,
and locked the pages the kernel had marked since,
ordered by how much another program would hold them anyway.

It stayed far from the goal:

- Each run found more than one process may lock:
  a window needed between 10,051,584 and 15,056,896 bytes,
  and 7,467,008 bytes are left beside the client's file.
- After the server's memory was taken,
  the second window took between 181 and 260 major faults,
  where the test allowed 64.
- The order in which pages were chosen changed from run to run and did not change that.

So no choice of pages inside one process holds what a window needs here.
The limit counts for each process,
and the pages of a file are shared by every process that maps it:
several processes that each lock a part of the files can hold all of them.

### Another process locks the server's files

Measured by Claude on 2026-12-25 at commit `2b3812e8`,
on a rented machine of the same kind and kernel,
with the script of this page and one addition:
processes of an ordinary user,
each within its own 8 MiB,
locked every page the server had present in file mappings it cannot write.
There were three trials for each case,
in turns.
The numbers are the server's major faults for the second window,
after `memory.reclaim` had taken everything it could:

- nothing held:
  358,
  366 and 371;
- only the private memory held,
  with `memory.swap.max` at 0:
  186 in each;
- only the files held by the other processes:
  166,
  169 and 180,
  for about 920 kB of private memory,
  272 kB of written pages of the program file and 72 kB of written pages of libraries;
- both held:
  0 in each.

Three processes locked between 20,779,008 and 21,327,872 bytes,
in about 160 ranges,
and none was refused.
The client's file was among them,
which the server holds by itself.
With both held about 242 kB were still read for the window with ordinary reads,
which cause no page fault.
A second run on the same day traced them.
Apart from `/proc/filesystems` and less than 1 kB of the fixture's browser list,
they were the starts of three programs,
which load their libraries:
`sctk-adwaita` draws the title bar in this nested session and asks `dbus-send` twice and `gsettings` once how.
Where the desktop draws the title bar,
as KWin does,
these programs are not started.

So a page of a file that another process locked stays in memory for the server too,
and the limit for each process does not stop that.
The server's own written pages need its own lock.

### memory.swap.max of 0 on the server's own scope

Tried on the server under test for three trials.
It kept private pages resident:
private restore fell from 944 kB to 8 kB,
swap-in fell from 1,288 kB to 0,
and disk read fell from 14,393,344 bytes to 12,693,504 bytes,
which is about 12% less.
It covers the private anonymous memory and private dirty file pages,
about 1.3 MB of what came back in the reclaim arm.
It costs no processor time while waiting,
but pins the server's anonymous memory in memory,
and does not cover clean file-backed pages:
the program file,
libraries and fonts still restored 9,864 kB and still read 12.69 MB from disk.
So it is not enough alone,
but it is a cheap companion for the private pages that do not fit under an 8 MiB lock.

### memory.low on the server's own scope

Tried on the server under test for three trials,
with `memory.low` set to `1G`.
The result was identical to the reclaim arm within the spread:
14,385,152 bytes read,
388 major faults,
1,292 kB swapped in.
Here every group above had `memory.low` at `0`
and the cgroup mount lacked `memory_recursiveprot`.
It costs no processor time while waiting,
but it covered nothing in the measured setting and is ruled out here.

### Touching the needed pages at long intervals

Tried by touching every present page of the server through `/proc/<pid>/mem`
just before reclaim,
which is a superset of the pages the next window needs.
The touch pass took 3.8 to 4.2 ms for 5,505 to 5,618 pages (22.5 to 23.0 MB),
and the following reclaim still read 14,389,248 bytes and restored 18,284 kB,
the same as the reclaim arm.
That says nothing about touching under ordinary memory pressure:
the run wrote to `memory.reclaim` until nothing more could be taken,
which takes recently used pages too,
while a kernel short of memory takes the least recently used pages first.
Whether a touch at long intervals keeps the pages on a computer that is short of memory has not been measured.
Its cost is known:
about 4 ms of work and one wake-up for each pass.

### Drawing a window's content into memory without showing it

Not tried:
the server has no mode that draws without showing a window,
and this run changed no product code.
From the measured kinds,
the window's own buffer is the 7,200 kB shared memory allocation,
which the control arm shows is new for each window and is not read from disk (control `read_bytes` 0).
Drawing it without showing it would not cover the 9,744 kB old working set of program,
libraries,
fonts and private memory,
and would still need either a held offscreen window or periodic redraws,
which wakes the processor.
It is ruled out as the main answer,
because it targets the part that is not read back and leaves the part that is.

### Giving memory up after the first window

Measured by comparing the resident set after the first window with the pages the second window used.
After the first window the server held 22,260 kB resident (22,024 to 22,544),
while the second window's old pages were 9,744 kB (9,596 to 9,844);
about 12.5 MB of the resident set was not referenced by the second window.
So a server that could identify and give up first-window-only pages
would have to hold only about 9.5 MB between links instead of 22.3 MB.
But this does not hold the needed 9.5 MB by itself;
giving up the pages the next window does need costs the measured reclaim arm:
14.39 MB of disk read and 1.29 MB from swap on the next link.
It needs product code to know which pages to give up.
It is useful as a way to shrink the set that another way holds,
not as the holding way itself.

## Ranking and recommendation

1. **mlock of the needed pages,
   with `memory.swap.max` set to 0 for the private remainder.**
   It reaches the file-backed pages that dominate the 14.39 MB disk read,
   holds 8 MiB without processor wakeups,
   and its companion keeps the 940 kB private page from swap.
   Together they cover about 9,140 of the 9,744 kB old working set,
   leaving around 604 kB of library pages to read back.
2. **`memory.swap.max` of 0 alone.**
   It is simpler and keeps all private pages,
   but it saves only about 1.3 MB of the 14.39 MB read,
   leaving about 12.69 MB on disk.
   So it ranks below mlock for the job of avoiding the disk wait.
3. **Giving memory up after the first window.**
   It can shrink what must be held from 22.3 MB to 9.5 MB without wakeups,
   but on its own it holds nothing and pays the full reclaim cost on the next link.
   It ranks below `memory.swap.max` 0 because that way actually keeps memory across the wait.
4. **Touching the needed pages at long intervals.**
   It costs little for each pass,
   but whether it keeps the pages is unknown,
   because the run could only show that it does not survive a forced reclaim.
   It ranks below giving pages up because that way has a measured gain.
5. **Drawing a window's content without showing it.**
   It could at best hold the window buffer and renderer path,
   not the 9.5 MB old working set,
   and it needs new code and either a held window or redraw wakeups.
   It ranks below touching because touching at least tries to protect the real pages.
6. **`memory.low` on the server's own scope.**
   It had no measurable effect here,
   with `0` on every group above and no `memory_recursiveprot`,
   and it costs nothing while waiting.
   It ranks last because it holds nothing in the measured setting.

Recommendation:
have the server `mlock` the hot file-backed pages it can,
choosing program file,
libraries and fonts first up to the 8 MiB limit,
and set `memory.swap.max` to 0 on the server's scope for the private remainder.
This is the only measured combination within the rules
that keeps almost all of the measured old working set without waking the processor,
leaving only the small library remainder and the new per-window shared buffer.

## Limits and what the run did not cover

- Another kernel and other fonts:
  the rented machine ran kernel 6.18.64 with eight DejaVu fonts,
  while the owner's machine has another kernel and many more fonts
  (the earlier [Slint cold start record](../../../../doc/troubleshooting/slint-cold-start-waits-for-system-font-discovery.md)
  names 3,205 fonts).
  Kernel version changes readahead and fault-around sizing,
  so the number of major faults per byte read and the touched readahead pages will differ.
  More fonts can enlarge the font config cache and font discovery pages,
  though the second window's warm font touch here was only 104 kB.
  The program file,
  libraries and private working set sizes come from the same sources and version.
- The guest root was overlayfs and swap was a loop device over a file there,
  because direct `swapon` on overlayfs was refused.
  The owner's machine has its own swap and filesystem,
  so disk read timing and block-layer behavior differ;
  byte counts from `read_bytes` and `smaps` do not depend on the device's speed.
- The run read `smaps` while the second window was open,
  which includes the 7,200 kB new shared memory buffer.
  That buffer is not old memory the idle server must keep.
- `memory.reclaim` was an explicit reclaim of the server's own cgroup,
  not natural global memory pressure and not an ancestor's reclaim.
  Pages of shared libraries charged to other cgroups may not be reclaimed this way on the owner's machine;
  global pressure can evict them.
  The run dropped the guest page cache before each trial to make the server charge its own file pages.
- The measured idle wait was 3.0 s in each trial,
  not the full three idle hours.
- The run did not measure end-to-end link latency or the time from client call to shown frame;
  it measured page touches,
  major and minor faults,
  and bytes read.
- mlock was tested on a throwaway process,
  not on the server's own mappings.
  The lock cap was measured at 8 MiB,
  but not tried on the real server binary.
- `memory.low` was tested with reclaim of the server's own cgroup,
  not with pressure from a sibling or an ancestor.
- Drawing a window without showing it was not tried,
  and no product change was made.
- Only the headless nested compositor with software rendering was used,
  not the owner's real compositor or a real desktop session.

## Measuring scripts

The runner and the Python program below were committed temporarily to run on the
rented machine,
then removed from the tree and their text kept here,
because they are longer than a short script a test can reuse.

```sh
# package/browser-selector/desktop-app/doc/run_waiting_server_measurement.sh
#!/bin/sh
# Temporary runner for the waiting picker server measurement on a rented Ubuntu machine.
set -eu

echo "=== setup: apt packages"
export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get --option Acquire::Retries=2 --yes --no-install-recommends install \
  libwayland-dev libxkbcommon-dev libdrm-dev libglvnd-dev libegl-dev libgles-dev \
  libglib2.0-dev libfontconfig1-dev libfreetype-dev libsqlite3-dev \
  dbus dbus-daemon at-spi2-core fonts-dejavu-core clang libclang-dev pkg-config util-linux procps

echo "=== setup: build nested compositor and browser selector"
(cd package/nested-wayland-session/cli && cargo build --release --locked)
(cd package/browser-selector/desktop-app && cargo build --release --locked)

echo "=== setup: filesystems"
findmnt --noheadings --output FSTYPE,OPTIONS / || true
lsblk --output NAME,SIZE,TYPE,FSTYPE,MOUNTPOINTS || true
cat /proc/swaps

echo "=== setup: swap"
if [ -z "$(swapon --show --noheadings)" ]; then
  rm --force /root/wq-swapfile
  fallocate --length 2G /root/wq-swapfile
  chmod 600 /root/wq-swapfile
  mkswap /root/wq-swapfile
  if ! swapon /root/wq-swapfile; then
    echo "swapfile refused; trying a dd-written file"
    rm --force /root/wq-swapfile
    dd if=/dev/zero of=/root/wq-swapfile bs=1M count=2048 status=none
    chmod 600 /root/wq-swapfile
    mkswap /root/wq-swapfile
    if ! swapon /root/wq-swapfile; then
      echo "swapfile still refused; trying a loop device over it"
      modprobe loop || true
      loop_device=$(losetup --find --show /root/wq-swapfile)
      mkswap "$loop_device"
      swapon "$loop_device"
    fi
  fi
fi
swapon --show
cat /proc/swaps

echo "=== measure"
python3 package/browser-selector/desktop-app/doc/measure_waiting_server.py --repo "$(pwd)"
```

```python
# package/browser-selector/desktop-app/doc/measure_waiting_server.py
#!/usr/bin/env python3
"""Measure what a waiting picker server reads back after its memory was taken.

Runs on a rented Ubuntu machine as root. Starts the real server in the
repository's headless nested Wayland compositor, alone in a cgroup of its own.
Each trial shows one window, closes it, waits, optionally takes memory from the
cgroup, then shows a second window and reads /proc/<pid>/smaps and fault
counters around it.
"""

import argparse
import ctypes
import errno
import hashlib
import json
import math
import mmap
import os
import re
import resource
import shutil
import signal
import socket
import statistics
import struct
import subprocess
import sys
import time

PAGE_SIZE = os.sysconf("SC_PAGESIZE")
IDLE_WAIT_SECONDS = 3.0
SHOW_SETTLE_SECONDS = 0.5
SECOND_SETTLE_SECONDS = 0.5
CGROUP_ROOT = "/sys/fs/cgroup"
WORK_ROOT = "/root/wq-measure"
CGROUP_PARENT = os.path.join(CGROUP_ROOT, "wq-picker-parent")
ARMS = ["control", "reclaim", "swapmax0", "memlow", "touch_reclaim"]
ROUNDS = 3


def run_command(argv, timeout=60, env=None, cwd=None):
    proc = subprocess.run(
        argv, timeout=timeout, env=env, cwd=cwd,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
    )
    if proc.returncode != 0:
        raise RuntimeError(
            f"command {argv!r} failed with {proc.returncode}\nstdout:\n{proc.stdout}\nstderr:\n{proc.stderr}"
        )
    return proc.stdout


def read_text(path):
    with open(path, "r", encoding="utf-8") as handle:
        return handle.read()


def write_text(path, text):
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def cg_path(child, name):
    return os.path.join(child, name)


def cg_read(child, name):
    return read_text(cg_path(child, name)).strip()


def cg_write(child, name, text):
    write_text(cg_path(child, name), text)


def cgroup_setup():
    os.makedirs(CGROUP_ROOT, exist_ok=True)
    controllers = read_text(os.path.join(CGROUP_ROOT, "cgroup.subtree_control")).split()
    if "memory" not in controllers:
        write_text(os.path.join(CGROUP_ROOT, "cgroup.subtree_control"), "+memory\n")
    if os.path.isdir(CGROUP_PARENT):
        shutil.rmtree(CGROUP_PARENT, ignore_errors=True)
    os.makedirs(CGROUP_PARENT, exist_ok=True)
    parent_sub = os.path.join(CGROUP_PARENT, "cgroup.subtree_control")
    parent_controllers = read_text(parent_sub).split()
    if "memory" not in parent_controllers:
        write_text(parent_sub, "+memory\n")
    result = {
        "root_subtree_control": read_text(os.path.join(CGROUP_ROOT, "cgroup.subtree_control")).strip(),
        "parent_subtree_control": read_text(parent_sub).strip(),
        "parent_memory_low": read_text(os.path.join(CGROUP_PARENT, "memory.low")).strip(),
    }
    memory_low = os.path.join(CGROUP_ROOT, "memory.low")
    if os.path.exists(memory_low):
        result["root_memory_low"] = read_text(memory_low).strip()
    mounts = []
    for line in read_text("/proc/mounts").splitlines():
        fields = line.split()
        if len(fields) >= 4 and fields[2] == "cgroup2":
            mounts.append({"mountpoint": fields[1], "options": fields[3]})
    result["cgroup2_mounts"] = mounts
    return result


def cgroup_make_trial(name):
    path = os.path.join(CGROUP_PARENT, name)
    if os.path.isdir(path):
        shutil.rmtree(path, ignore_errors=True)
    os.makedirs(path, exist_ok=True)
    return path


def cgroup_remove_trial(path):
    for _ in range(10):
        try:
            os.rmdir(path)
            return
        except OSError:
            time.sleep(0.05)


def mark_server_cgroup(path):
    # Write our own pid into the cgroup before exec; the shell's pid is kept by exec.
    return f"printf '%s' \"$$\" > '{path}/cgroup.procs'"


def parse_smaps(pid):
    vm_list = []
    current = None
    with open(f"/proc/{pid}/smaps", "r", encoding="utf-8", errors="replace") as handle:
        for line in handle:
            if re.match(r"^[0-9a-f]+-[0-9a-f]+ ", line):
                parts = line.rstrip("\n").split(None, 5)
                current = {
                    "start": int(parts[0].split("-")[0], 16),
                    "end": int(parts[0].split("-")[1], 16),
                    "perms": parts[1],
                    "path": parts[5] if len(parts) > 5 else "",
                }
                vm_list.append(current)
            elif current is not None and ":" in line:
                key, _, rest = line.partition(":")
                rest = rest.strip()
                if rest.endswith("kB"):
                    value = rest[:-2].strip()
                    try:
                        current[key.strip()] = int(value)
                    except ValueError:
                        pass
                else:
                    current[key.strip()] = rest
    return vm_list


def is_font_path(path):
    return (
        "/share/fonts/" in path
        or path.startswith("/usr/share/fonts")
        or path.startswith("/usr/local/share/fonts")
        or "/.local/share/fonts/" in path
        or path.lower().endswith((".ttf", ".otf", ".ttc", ".pfb", ".pcf", ".pcf.gz"))
    )


def is_cache_path(path):
    return "/cache/" in path or "/.cache/" in path or "fontconfig" in path


def is_library_path(path):
    base = os.path.basename(path)
    return (
        path.startswith("/lib/")
        or path.startswith("/lib64/")
        or path.startswith("/usr/lib/")
        or ".so" in base
    )


def kind_of(vma, program_realpath, home):
    path = vma.get("path", "")
    shared = vma.get("Shared_Clean", 0) + vma.get("Shared_Dirty", 0)
    if not path or path.startswith("[anon") or path in ("[heap]", "[stack]"):
        if shared > 0:
            return "shared_memory"
        return "private_memory"
    if path.startswith("[vdso]") or path.startswith("[vvar]") or path.startswith("[vsyscall]") or path.startswith("[uprobes]"):
        return "kernel_special"
    if path.startswith("/memfd:") or path.startswith("memfd:") or path.startswith("/dev/shm/") or "/SYSV" in path:
        return "shared_memory"
    if path == program_realpath or os.path.basename(path) == "monochromatic-browser-selector-server":
        return "program_file"
    if is_font_path(path):
        return "font_files"
    if is_cache_path(path) or path.startswith(os.path.join(home, ".cache")):
        return "caches"
    if is_library_path(path):
        return "library:" + path
    return "other_files"


def is_library_kind(kind):
    return kind.startswith("library:")


def aggregate(vm_list, program_realpath, home):
    kind_fields = ["Size", "Rss", "Swap", "Referenced", "Pss", "Locked"]
    by_kind = {}
    libraries = {}
    font_paths = {}
    other_paths = {}
    for vma in vm_list:
        kind = kind_of(vma, program_realpath, home)
        bucket = by_kind.setdefault(kind, {field: 0 for field in kind_fields})
        for field in kind_fields:
            bucket[field] = bucket.get(field, 0) + vma.get(field, 0)
        if is_library_kind(kind):
            path = vma.get("path", "")
            lib = libraries.setdefault(path, {field: 0 for field in kind_fields})
            for field in kind_fields:
                lib[field] = lib.get(field, 0) + vma.get(field, 0)
        elif kind == "font_files":
            path = vma.get("path", "")
            font = font_paths.setdefault(path, {field: 0 for field in kind_fields})
            for field in kind_fields:
                font[field] = font.get(field, 0) + vma.get(field, 0)
        elif kind == "other_files":
            path = vma.get("path", "")
            other = other_paths.setdefault(path, {field: 0 for field in kind_fields})
            for field in kind_fields:
                other[field] = other.get(field, 0) + vma.get(field, 0)
    total = {field: sum(v.get(field, 0) for v in vm_list) for field in kind_fields}
    # Fold each library kind into the by_kind summary while keeping the per-library table.
    by_kind_out = {}
    for kind, bucket in by_kind.items():
        if is_library_kind(kind):
            library_total = by_kind_out.setdefault("libraries", {field: 0 for field in kind_fields})
            for field in kind_fields:
                library_total[field] += bucket[field]
        else:
            by_kind_out[kind] = bucket
    return {
        "total": total,
        "by_kind": by_kind_out,
        "libraries": libraries,
        "font_paths": font_paths,
        "other_paths": other_paths,
    }


def summarize_diff(before, after):
    functions = ["libraries"]
    kinds = set(before["by_kind"]) | set(after["by_kind"])
    touched = {}
    restored = {}
    swapped_in = {}
    for kind in sorted(kinds):
        b = before["by_kind"].get(kind, {})
        a = after["by_kind"].get(kind, {})
        touched[kind] = a.get("Referenced", 0)
        restored[kind] = a.get("Rss", 0) - b.get("Rss", 0)
        swapped_in[kind] = max(0, b.get("Swap", 0) - a.get("Swap", 0))
    lib_touched = {}
    lib_restored = {}
    lib_swapped = {}
    lib_paths = set(before["libraries"]) | set(after["libraries"])
    for path in sorted(lib_paths):
        b = before["libraries"].get(path, {})
        a = after["libraries"].get(path, {})
        if a.get("Referenced", 0) or a.get("Rss", 0) or b.get("Rss", 0):
            lib_touched[path] = a.get("Referenced", 0)
            lib_restored[path] = a.get("Rss", 0) - b.get("Rss", 0)
            lib_swapped[path] = max(0, b.get("Swap", 0) - a.get("Swap", 0))
    return {
        "touched_kB": touched,
        "touched_total_kB": sum(touched.values()),
        "restored_kB": restored,
        "restored_total_kB": sum(restored.values()),
        "swapped_in_kB": swapped_in,
        "swapped_in_total_kB": sum(swapped_in.values()),
        "library_touched_kB": lib_touched,
        "library_restored_kB": lib_restored,
        "library_swapped_in_kB": lib_swapped,
    }


def parse_stat(pid):
    text = read_text(f"/proc/{pid}/stat")
    after_name = text.rsplit(")", 1)[1].split()
    # after_name[0] is field 3 (state); minflt is field 10 (index 7), majflt field 12 (index 9).
    return {
        "state": after_name[0],
        "minflt": int(after_name[7]),
        "majflt": int(after_name[9]),
        "utime": int(after_name[11]),
        "stime": int(after_name[12]),
    }


def parse_io(pid):
    values = {}
    for line in read_text(f"/proc/{pid}/io").splitlines():
        key, _, value = line.partition(":")
        values[key.strip()] = int(value.strip())
    return values


def parse_status_switches(pid):
    voluntary = None
    nonvoluntary = None
    for line in read_text(f"/proc/{pid}/status").splitlines():
        if line.startswith("voluntary_ctxt_switches:"):
            voluntary = int(line.split()[1])
        elif line.startswith("nonvoluntary_ctxt_switches:"):
            nonvoluntary = int(line.split()[1])
    return {"voluntary": voluntary, "nonvoluntary": nonvoluntary}


def setup_fixtures(home):
    os.makedirs(os.path.join(home, ".local/share/applications"), exist_ok=True)
    os.makedirs(os.path.join(home, ".config/net.imput.helium/Profile 7"), exist_ok=True)
    plain_record = os.path.join(home, "alpha-browser.opened")
    applications = os.path.join(home, ".local/share/applications")
    alpha_entry = (
        "[Desktop Entry]\nType=Application\nName=Alpha Browser\n"
        f'Exec=/usr/bin/ln --symbolic --force --no-dereference -- %u "{plain_record}"\n'
        "MimeType=x-scheme-handler/http;x-scheme-handler/https;\n"
    )
    write_text(os.path.join(applications, "alpha-browser.desktop"), alpha_entry)
    helium_wrapper = os.path.join(home, "helium-wrapper")
    write_text(
        helium_wrapper,
        "#!/bin/sh\n"
        "printf '%s\\0' \"$@\" > \"$0.writing\" && mv \"$0.writing\" \"$0.arguments\"\n",
    )
    os.chmod(helium_wrapper, 0o755)
    helium_entry = (
        "[Desktop Entry]\nType=Application\nName=Helium\n"
        f'Exec="{helium_wrapper}" "fixed argument" %U\n'
        "MimeType=x-scheme-handler/http;x-scheme-handler/https;\n"
    )
    write_text(os.path.join(applications, "helium.desktop"), helium_entry)
    write_text(
        os.path.join(home, ".config/net.imput.helium/Local State"),
        r'{"profile":{"info_cache":{"Profile 7":{"name":"Work"}}}}',
    )
    write_text(
        os.path.join(home, ".config/mimeapps.list"),
        "[Added Associations]\n"
        "x-scheme-handler/http=alpha-browser.desktop;helium.desktop;\n"
        "x-scheme-handler/https=alpha-browser.desktop;helium.desktop;\n",
    )
    os.makedirs(os.path.join(home, ".cache"), exist_ok=True)
    return plain_record


def control(sock_path, command, timeout=10.0):
    sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    sock.settimeout(timeout)
    try:
        sock.connect(sock_path)
        sock.sendall((command + "\n").encode())
        data = b""
        while not data.endswith(b"\n"):
            chunk = sock.recv(4096)
            if not chunk:
                break
            data += chunk
        return data.decode("utf-8", errors="replace").strip()
    finally:
        sock.close()


def windows_count(sock_path):
    reply = control(sock_path, "windows")
    parts = reply.split()
    if len(parts) >= 2 and parts[0] == "ok":
        try:
            return int(parts[1])
        except ValueError:
            return None
    return None


def wait_for(predicate, what, timeout, alive_check=None):
    began = time.monotonic()
    while True:
        if alive_check is not None:
            alive_check()
        value = predicate()
        if value:
            return value
        if time.monotonic() - began > timeout:
            raise RuntimeError(f"timed out waiting for {what}")
        time.sleep(0.02)


def server_address(runtime):
    digest = hashlib.sha256(runtime.encode()).hexdigest()
    return b"\0" + ("monochromatic-browser-selector-server-" + digest).encode()


def probe_server_listening(runtime):
    sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    sock.settimeout(0.5)
    try:
        sock.connect(server_address(runtime))
        return True
    except OSError:
        return False
    finally:
        sock.close()


def start_server(repo, trial_dir, runtime, home, cgroup, compositor_bin, server_bin):
    no_system_data = os.path.join(trial_dir, "no-system-data")
    os.makedirs(no_system_data, exist_ok=True)
    control_socket = os.path.join(runtime, "control")
    runtime_record = os.path.join(trial_dir, "runtime-folder")
    program_log = os.path.join(trial_dir, "program.log")
    compositor_log = os.path.join(trial_dir, "compositor.log")
    wrapper = os.path.join(trial_dir, "picker-server-with-its-environment")
    wrapper_text = (
        "#!/bin/sh\n"
        f"printf '%s' \"$AT_SPI_BUS_ADDRESS\" > \"{runtime_record}.accessibility\"\n"
        f"printf '%s' \"$DBUS_SESSION_BUS_ADDRESS\" > \"{runtime_record}.session\"\n"
        f"printf '%s' \"$$\" > \"{runtime_record}.process\"\n"
        f"{mark_server_cgroup(cgroup)}\n"
        f"export XDG_DATA_DIRS=\"{no_system_data}\"\n"
        f"exec \"{server_bin}\" --idle-seconds 10800\n"
    )
    write_text(wrapper, wrapper_text)
    os.chmod(wrapper, 0o755)

    log_file = open(compositor_log, "w", encoding="utf-8")
    env = {
        "PATH": os.environ.get("PATH", "/usr/local/bin:/usr/bin:/bin"),
        "HOME": home,
        "XDG_RUNTIME_DIR": runtime,
        "LANG": "C.UTF-8",
        "NO_COLOR": "1",
    }
    argv = [
        compositor_bin,
        "--headless", "--gpu", "software", "--color-scheme", "light", "--accessibility",
        "--socket", control_socket,
        "--", "/bin/sh", "-c", 'exec "$0" >"$1" 2>&1', wrapper, program_log,
    ]
    compositor = subprocess.Popen(argv, env=env, cwd=home, stdin=subprocess.DEVNULL, stdout=log_file, stderr=log_file)
    log_file.close()

    def check_alive():
        if compositor.poll() is not None:
            raise RuntimeError(
                f"compositor ended with {compositor.returncode}\nprogram log:\n{read_text(program_log) if os.path.exists(program_log) else ''}\ncompositor log:\n{read_text(compositor_log) if os.path.exists(compositor_log) else ''}"
            )

    wait_for(lambda: os.path.exists(runtime_record + ".session"), "the server's session record", 30, check_alive)
    wait_for(lambda: os.path.exists(runtime_record + ".process"), "the server's process record", 30, check_alive)
    server_pid = int(read_text(runtime_record + ".process").strip())
    wait_for(
        lambda: os.path.isfile(f"/proc/{server_pid}/exe") and os.readlink(f"/proc/{server_pid}/exe") == os.path.realpath(server_bin),
        "the server program to exec", 30, check_alive,
    )
    wait_for(lambda: probe_server_listening(runtime), "the server to listen", 30, check_alive)
    display_reply = wait_for(
        lambda: (lambda r: r if r.startswith("ok ") else None)(control(control_socket, "display")),
        "the compositor's display", 30, check_alive,
    )
    display = display_reply[len("ok "):]
    session_bus = read_text(runtime_record + ".session")
    accessibility_bus = read_text(runtime_record + ".accessibility")
    return {
        "compositor": compositor,
        "server_pid": server_pid,
        "control_socket": control_socket,
        "display": display,
        "session_bus": session_bus,
        "accessibility_bus": accessibility_bus,
        "program_log": program_log,
        "compositor_log": compositor_log,
        "no_system_data": no_system_data,
        "runtime_record": runtime_record,
    }


def client_env(info, home, runtime):
    env = {
        "PATH": os.environ.get("PATH", "/usr/local/bin:/usr/bin:/bin"),
        "LANG": "C.UTF-8",
        "NO_COLOR": "1",
        "HOME": home,
        "XDG_CACHE_HOME": os.path.join(home, ".cache"),
        "XDG_DATA_DIRS": info["no_system_data"],
        "XDG_RUNTIME_DIR": runtime,
        "WAYLAND_DISPLAY": info["display"],
        "DBUS_SESSION_BUS_ADDRESS": info["session_bus"],
        "AT_SPI_BUS_ADDRESS": info["accessibility_bus"],
        "GNOME_ACCESSIBILITY": "1",
        "ACCESSIBILITY_ENABLED": "1",
    }
    return env


def open_window(info, home, runtime, client_bin, link, errors_path):
    env = client_env(info, home, runtime)
    errors = open(errors_path, "w", encoding="utf-8")
    client = subprocess.Popen(
        [client_bin, link], env=env, cwd=home, stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL, stderr=errors,
    )
    errors.close()

    def check_alive():
        if info["compositor"].poll() is not None:
            raise RuntimeError("compositor ended")
        if client.poll() is not None and client.returncode != 0:
            raise RuntimeError(f"client ended early with {client.returncode}: {read_text(errors_path)}")

    wait_for(lambda: windows_count(info["control_socket"]) == 1, "one window", 30, check_alive)
    time.sleep(SHOW_SETTLE_SECONDS)
    return client


def close_window(info, client, errors_path):
    try:
        reply = control(info["control_socket"], "key esc")
        if not reply.startswith("ok"):
            raise RuntimeError(f"key esc answered {reply!r}")
        wait_for(lambda: windows_count(info["control_socket"]) == 0, "no window", 30)
        began = time.monotonic()
        while client.poll() is None:
            if time.monotonic() - began > 10:
                raise RuntimeError("client did not end after closing its window")
            time.sleep(0.02)
        if client.returncode != 0:
            raise RuntimeError(f"client ended with {client.returncode}: {read_text(errors_path)}")
    finally:
        if client.poll() is None:
            client.kill()
            client.wait()


def open_and_close_window(info, home, runtime, client_bin, link, errors_path):
    client = open_window(info, home, runtime, client_bin, link, errors_path)
    close_window(info, client, errors_path)


def touch_present_pages(pid):
    page_size = PAGE_SIZE
    maps = []
    for line in read_text(f"/proc/{pid}/maps").splitlines():
        parts = line.split(None, 5)
        if len(parts) < 2:
            continue
        start_text, end_text = parts[0].split("-")
        start = int(start_text, 16)
        end = int(end_text, 16)
        perms = parts[1]
        path = parts[5] if len(parts) > 5 else ""
        if "r" not in perms:
            continue
        if path.startswith("[vvar]") or path.startswith("[vsyscall]") or path.startswith("[vdso]"):
            continue
        if start >= 0x7ffffffff000:
            continue
        maps.append((start, end))
    present_pages = 0
    touched_bytes = 0
    began = time.monotonic()
    pagemap_fd = os.open(f"/proc/{pid}/pagemap", os.O_RDONLY)
    mem_fd = os.open(f"/proc/{pid}/mem", os.O_RDONLY)
    try:
        for start, end in maps:
            first_page = start // page_size
            page_count = (end - start) // page_size
            if page_count <= 0:
                continue
            chunk_pages = 1 << 14
            base_index = 0
            while base_index < page_count:
                want = min(chunk_pages, page_count - base_index)
                os.lseek(pagemap_fd, (first_page + base_index) * 8, os.SEEK_SET)
                raw = b""
                while len(raw) < want * 8:
                    piece = os.read(pagemap_fd, want * 8 - len(raw))
                    if not piece:
                        break
                    raw += piece
                count = len(raw) // 8
                for index in range(count):
                    entry = struct.unpack_from("<Q", raw, index * 8)[0]
                    if entry & (1 << 63):
                        address = (first_page + base_index + index) * page_size
                        try:
                            os.pread(mem_fd, 1, address)
                            present_pages += 1
                            touched_bytes += page_size
                        except OSError:
                            pass
                base_index += count
                if count < want:
                    break
    finally:
        os.close(pagemap_fd)
        os.close(mem_fd)
    elapsed_ms = (time.monotonic() - began) * 1000.0
    return {"present_pages": present_pages, "touched_bytes": touched_bytes, "elapsed_ms": round(elapsed_ms, 3)}


def reclaim_until_stable(cgroup, max_iterations=16):
    history = []
    stable = 0
    for iteration in range(max_iterations):
        before = int(cg_read(cgroup, "memory.current"))
        swap_before = int(cg_read(cgroup, "memory.swap.current"))
        error_text = None
        try:
            cg_write(cgroup, "memory.reclaim", f"{before}\n")
        except OSError as error:
            # A shortfall answers EAGAIN after reclaiming what it could; that is progress, not a stop.
            error_text = f"{error.errno}: {error.strerror}"
            if error.errno == errno.EINVAL:
                try:
                    cg_write(cgroup, "memory.reclaim", "1G\n")
                    error_text = None
                except OSError as error2:
                    error_text += f"; second try {error2.errno}: {error2.strerror}"
        time.sleep(0.05)
        after = int(cg_read(cgroup, "memory.current"))
        swap_after = int(cg_read(cgroup, "memory.swap.current"))
        entry = {"before": before, "after": after, "swap_before": swap_before, "swap_after": swap_after}
        if error_text is not None:
            entry["error"] = error_text
        history.append(entry)
        if before - after < 32 * 1024:
            stable += 1
        else:
            stable = 0
        if stable >= 2:
            break
    return {
        "iterations": len(history),
        "history": history,
        "memory_current": int(cg_read(cgroup, "memory.current")),
        "memory_swap_current": int(cg_read(cgroup, "memory.swap.current")),
        "memory_events": cg_read(cgroup, "memory.events"),
    }


def cleanup_server(info, cgroup, trial_dir):
    compositor = info["compositor"]
    server_pid = info["server_pid"]
    if compositor.poll() is None:
        compositor.terminate()
        try:
            compositor.wait(timeout=5)
        except subprocess.TimeoutExpired:
            compositor.kill()
            compositor.wait(timeout=5)
    deadline = time.monotonic() + 5
    while os.path.exists(f"/proc/{server_pid}") and time.monotonic() < deadline:
        time.sleep(0.05)
    if os.path.exists(f"/proc/{server_pid}"):
        try:
            os.kill(server_pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        time.sleep(0.1)
    cgroup_remove_trial(cgroup)


def drop_page_cache():
    os.sync()
    write_text("/proc/sys/vm/drop_caches", "3\n")


def run_trial(repo, round_number, arm, trial_index):
    drop_page_cache()
    compositor_bin = os.path.join(repo, "package/nested-wayland-session/cli/target/release/monochromatic-nested-wayland-session")
    server_bin = os.path.join(repo, "package/browser-selector/desktop-app/target/release/monochromatic-browser-selector-server")
    client_bin = os.path.join(repo, "package/browser-selector/desktop-app/target/release/monochromatic-browser-selector")
    trial_dir = os.path.join(WORK_ROOT, f"trial-{trial_index:02d}")
    runtime = os.path.join(WORK_ROOT, f"rt{trial_index:02d}")
    home = os.path.join(WORK_ROOT, f"home{trial_index:02d}")
    for folder in (trial_dir, runtime, home):
        shutil.rmtree(folder, ignore_errors=True)
        os.makedirs(folder, exist_ok=True)
    os.chmod(runtime, 0o700)
    setup_fixtures(home)
    program_realpath = os.path.realpath(server_bin)

    cgroup = cgroup_make_trial(f"picker-{trial_index:02d}")
    result = {
        "arm": arm,
        "round": round_number,
        "trial": trial_index,
        "server_program": program_realpath,
        "cgroup_path": cgroup,
        "started": False,
    }
    info = None
    try:
        if arm == "swapmax0":
            cg_write(cgroup, "memory.swap.max", "0\n")
        else:
            try:
                cg_write(cgroup, "memory.swap.max", "max\n")
            except OSError:
                pass
        info = start_server(repo, trial_dir, runtime, home, cgroup, compositor_bin, server_bin)
        result["started"] = True
        result["server_pid"] = info["server_pid"]
        result["cgroup_memory_current_after_start"] = int(cg_read(cgroup, "memory.current"))
        result["cgroup_memory_swap_max"] = cg_read(cgroup, "memory.swap.max")

        open_and_close_window(info, home, runtime, client_bin, "https://example.test/first", os.path.join(trial_dir, "client-first.errors"))
        switches_before = parse_status_switches(info["server_pid"])
        stat_before_idle = parse_stat(info["server_pid"])
        idle_began = time.monotonic()
        time.sleep(IDLE_WAIT_SECONDS)
        idle_elapsed = time.monotonic() - idle_began
        switches_after = parse_status_switches(info["server_pid"])
        stat_after_idle = parse_stat(info["server_pid"])
        result["idle"] = {
            "seconds": round(idle_elapsed, 3),
            "voluntary_ctxt_switches": switches_after["voluntary"] - switches_before["voluntary"],
            "nonvoluntary_ctxt_switches": switches_after["nonvoluntary"] - switches_before["nonvoluntary"],
            "utime_ticks": stat_after_idle["utime"] - stat_before_idle["utime"],
            "stime_ticks": stat_after_idle["stime"] - stat_before_idle["stime"],
        }
        result["after_first_seconds"] = round(time.monotonic() - idle_began, 3)
        result["after_first"] = aggregate(parse_smaps(info["server_pid"]), program_realpath, home)
        result["memory_before_arm"] = {
            "current": int(cg_read(cgroup, "memory.current")),
            "swap_current": int(cg_read(cgroup, "memory.swap.current")),
        }
        if arm == "memlow":
            cg_write(cgroup, "memory.low", "1G\n")
            result["memory_low_set"] = cg_read(cgroup, "memory.low")
            result["parent_memory_low"] = read_text(os.path.join(CGROUP_PARENT, "memory.low")).strip()

        if arm == "touch_reclaim":
            result["touch_pass"] = touch_present_pages(info["server_pid"])
            result["memory_after_touch"] = {
                "current": int(cg_read(cgroup, "memory.current")),
                "swap_current": int(cg_read(cgroup, "memory.swap.current")),
            }

        if arm in ("reclaim", "swapmax0", "memlow", "touch_reclaim"):
            result["reclaim"] = reclaim_until_stable(cgroup)

        write_text(f"/proc/{info['server_pid']}/clear_refs", "1\n")
        smaps_before = parse_smaps(info["server_pid"])
        result["before_second"] = aggregate(smaps_before, program_realpath, home)
        stat_before = parse_stat(info["server_pid"])
        io_before = parse_io(info["server_pid"])
        result["memory_before_second"] = {
            "current": int(cg_read(cgroup, "memory.current")),
            "swap_current": int(cg_read(cgroup, "memory.swap.current")),
        }
        second_began = time.monotonic()
        second_client = open_window(info, home, runtime, client_bin, "https://example.test/second", os.path.join(trial_dir, "client-second.errors"))
        second_elapsed = time.monotonic() - second_began
        stat_after = parse_stat(info["server_pid"])
        io_after = parse_io(info["server_pid"])
        smaps_after = parse_smaps(info["server_pid"])
        result["second_seconds"] = round(second_elapsed, 3)
        result["after_second"] = aggregate(smaps_after, program_realpath, home)
        result["second_diff"] = summarize_diff(result["before_second"], result["after_second"])
        result["faults"] = {
            "minflt": stat_after["minflt"] - stat_before["minflt"],
            "majflt": stat_after["majflt"] - stat_before["majflt"],
            "major_fault_bytes_assuming_4k": (stat_after["majflt"] - stat_before["majflt"]) * PAGE_SIZE,
            "rchar": io_after.get("rchar", 0) - io_before.get("rchar", 0),
            "read_bytes": io_after.get("read_bytes", 0) - io_before.get("read_bytes", 0),
            "syscr": io_after.get("syscr", 0) - io_before.get("syscr", 0),
            "syscw": io_after.get("syscw", 0) - io_before.get("syscw", 0),
        }
        result["memory_after_second_open"] = {
            "current": int(cg_read(cgroup, "memory.current")),
            "swap_current": int(cg_read(cgroup, "memory.swap.current")),
        }
        close_window(info, second_client, os.path.join(trial_dir, "client-second.errors"))
    except Exception as error:
        result["error"] = f"{type(error).__name__}: {error}"
        if info is not None:
            result["program_log_tail"] = read_text(info["program_log"])[-2000:] if os.path.exists(info["program_log"]) else ""
            result["compositor_log_tail"] = read_text(info["compositor_log"])[-2000:] if os.path.exists(info["compositor_log"]) else ""
        raise
    finally:
        if info is not None:
            cleanup_server(info, cgroup, trial_dir)
        else:
            cgroup_remove_trial(cgroup)
        # Keep the trial folder's logs for diagnosis but clean home/runtime to save space.
        shutil.rmtree(home, ignore_errors=True)
        shutil.rmtree(runtime, ignore_errors=True)
    return result


def mlock_probe_captured(size_list):
    # Run in a child with captured stdout so results come back as data rather than interleaved prints.
    script = r"""
import ctypes, json, os, resource, sys
libc = ctypes.CDLL("libc.so.6", use_errno=True)
libc.mmap.restype = ctypes.c_void_p
libc.mmap.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_long]
libc.munmap.restype = ctypes.c_int
libc.munmap.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
libc.mlock.restype = ctypes.c_int
libc.mlock.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
libc.memset.restype = ctypes.c_void_p
libc.memset.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_size_t]
sizes = json.loads(sys.argv[1])
out = []
for size in sizes:
    pid = os.fork()
    if pid == 0:
        try:
            resource.setrlimit(resource.RLIMIT_MEMLOCK, (8 * 1024 * 1024, 8 * 1024 * 1024))
            os.setgroups([])
            os.setgid(65534)
            os.setuid(65534)
            address = libc.mmap(None, size, 3, 2 | 0x20, -1, 0)
            if address == ctypes.c_void_p(-1).value or address is None:
                result = {"bytes": size, "ok": False, "errno": ctypes.get_errno(), "stage": "mmap"}
            else:
                libc.memset(address, 0x5A, size)
                rc = libc.mlock(address, size)
                err = ctypes.get_errno()
                result = {"bytes": size, "ok": rc == 0, "errno": 0 if rc == 0 else err, "errno_name": os.strerror(err) if rc != 0 else "", "stage": "mlock"}
                libc.munmap(address, size)
            sys.stdout.write(json.dumps(result) + "\n")
        except Exception as error:
            sys.stdout.write(json.dumps({"bytes": size, "error": str(error)}) + "\n")
        sys.stdout.flush()
        os._exit(0)
    else:
        os.waitpid(pid, 0)
"""
    proc = subprocess.run(
        [sys.executable, "-c", script, json.dumps(size_list)],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, timeout=60,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"mlock probe failed: {proc.stderr}")
    parsed = []
    for line in proc.stdout.splitlines():
        line = line.strip()
        if line:
            parsed.append(json.loads(line))
    return parsed


def probe_environment(repo):
    uname = run_command(["uname", "-a"]).strip()
    os_release = read_text("/etc/os-release")
    meminfo = {}
    for line in read_text("/proc/meminfo").splitlines():
        key, _, value = line.partition(":")
        meminfo[key] = value.strip()
    swapinfo = read_text("/proc/swaps")
    fonts = []
    for root in ("/usr/share/fonts", "/usr/local/share/fonts"):
        if os.path.isdir(root):
            for dirpath, _, filenames in os.walk(root):
                for filename in filenames:
                    fonts.append(os.path.join(dirpath, filename))
    rlimit = resource.getrlimit(resource.RLIMIT_MEMLOCK)
    return {
        "uname": uname,
        "os_release": os_release.strip(),
        "cpu_count": os.cpu_count(),
        "page_size": PAGE_SIZE,
        "mem_total": meminfo.get("MemTotal"),
        "swap_total": meminfo.get("SwapTotal"),
        "swaps": swapinfo.strip(),
        "memlock_limit": list(rlimit),
        "limits_text": [line for line in read_text("/proc/self/limits").splitlines() if "locked memory" in line],
        "fonts": fonts,
        "font_count": len(fonts),
        "cgroup": cgroup_setup(),
        "ulimit_l": run_command(["sh", "-c", "ulimit -l"]).strip(),
    }


def median_range(values):
    if not values:
        return None
    ordered = sorted(values)
    return {
        "median": statistics.median(ordered),
        "min": ordered[0],
        "max": ordered[-1],
        "all": ordered,
        "count": len(ordered),
    }


def summarize(results):
    summary = {"by_arm": {}}
    for arm in ARMS:
        trials = [r for r in results if r.get("arm") == arm and "error" not in r]
        if not trials:
            continue
        touched_total = [t["second_diff"]["touched_total_kB"] for t in trials]
        restored_total = [t["second_diff"]["restored_total_kB"] for t in trials]
        swapped_total = [t["second_diff"]["swapped_in_total_kB"] for t in trials]
        majflt = [t["faults"]["majflt"] for t in trials]
        minflt = [t["faults"]["minflt"] for t in trials]
        read_bytes = [t["faults"]["read_bytes"] for t in trials]
        kinds = set()
        for t in trials:
            kinds.update(t["second_diff"]["touched_kB"])
        kind_summary = {}
        for kind in sorted(kinds):
            kind_summary[kind] = {
                "touched_kB": median_range([t["second_diff"]["touched_kB"].get(kind, 0) for t in trials]),
                "restored_kB": median_range([t["second_diff"]["restored_kB"].get(kind, 0) for t in trials]),
                "swapped_in_kB": median_range([t["second_diff"]["swapped_in_kB"].get(kind, 0) for t in trials]),
            }
        library_summary = {}
        lib_paths = set()
        for t in trials:
            lib_paths.update(t["second_diff"]["library_touched_kB"])
        for path in sorted(lib_paths):
            vals = [t["second_diff"]["library_touched_kB"].get(path, 0) for t in trials]
            if max(vals) > 0:
                library_summary[path] = median_range(vals)
        summary["by_arm"][arm] = {
            "trials": len(trials),
            "touched_total_kB": median_range(touched_total),
            "restored_total_kB": median_range(restored_total),
            "swapped_in_total_kB": median_range(swapped_total),
            "majflt": median_range(majflt),
            "minflt": median_range(minflt),
            "read_bytes": median_range(read_bytes),
            "kinds": kind_summary,
            "libraries_touched_kB": library_summary,
            "idle_voluntary_ctxt_switches": median_range([t["idle"]["voluntary_ctxt_switches"] for t in trials]),
            "idle_nonvoluntary_ctxt_switches": median_range([t["idle"]["nonvoluntary_ctxt_switches"] for t in trials]),
            "idle_seconds": median_range([t["idle"]["seconds"] for t in trials]),
        }
    return summary


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", required=True)
    args = parser.parse_args()
    os.makedirs(WORK_ROOT, exist_ok=True)
    environment = probe_environment(args.repo)
    environment["mlock_probe"] = mlock_probe_captured([4 * 1024 * 1024, 8 * 1024 * 1024, 9 * 1024 * 1024, 32 * 1024 * 1024])
    print("ENVIRONMENT_JSON " + json.dumps(environment), flush=True)

    results = []
    trial_index = 0
    for round_number in range(1, ROUNDS + 1):
        order = ARMS if round_number % 2 == 1 else list(reversed(ARMS))
        for arm in order:
            trial_index += 1
            print(f"=== trial {trial_index} round {round_number} arm {arm}", flush=True)
            result = run_trial(args.repo, round_number, arm, trial_index)
            results.append(result)
            print("RESULT_JSON " + json.dumps(result), flush=True)

    summary = summarize(results)
    # Add an mlock probe sized to the measured touched set as well.
    control_trials = [r for r in results if r.get("arm") == "control" and "error" not in r]
    if control_trials:
        touched = int(statistics.median([t["second_diff"]["touched_total_kB"] * 1024 for t in control_trials]))
        environment["mlock_probe_sized_to_touched"] = mlock_probe_captured([touched])
    summary["environment"] = environment
    print("SUMMARY_JSON " + json.dumps(summary), flush=True)
    cgroup_remove_trial(CGROUP_PARENT)


if __name__ == "__main__":
    main()
```

The addition for the section "Another process locks the server's files".
Its cases are `reclaim`,
`held`,
`held_swapmax0` and `swapmax0`;
the two whose names begin with `held` call `hold_files` before the memory is taken,
and `release_files` when the trial ends.

```python
# package/browser-selector/desktop-app/doc/measure_waiting_server.py
HOLDER_LIMIT = 8 * 1024 * 1024


def present_file_ranges(pid):
    """Page ranges the server has present in file mappings it cannot write, without shared memory."""
    ranges = []
    skipped = {}
    with open(f"/proc/{pid}/maps") as maps, open(f"/proc/{pid}/pagemap", "rb", buffering=0) as pagemap:
        for line in maps:
            fields = line.rstrip("\n").split(None, 5)
            path = fields[5] if len(fields) == 6 else ""
            if not path.startswith("/") or fields[4] == "0":
                continue
            if "w" in fields[1] or path.startswith("/memfd:") or path.startswith("/dev/") or path.endswith(" (deleted)"):
                skipped[path] = skipped.get(path, 0) + 1
                continue
            start, end = (int(part, 16) for part in fields[0].split("-"))
            offset = int(fields[2], 16)
            pagemap.seek(start // PAGE_SIZE * 8)
            count = (end - start) // PAGE_SIZE
            entries = pagemap.read(count * 8)
            run = None
            for index in range(len(entries) // 8):
                entry = int.from_bytes(entries[index * 8:index * 8 + 8], "little")
                if entry >> 63 & 1 and entry >> 61 & 1:
                    if run is None:
                        run = index
                elif run is not None:
                    ranges.append((path, offset + run * PAGE_SIZE, (index - run) * PAGE_SIZE))
                    run = None
            if run is not None:
                ranges.append((path, offset + run * PAGE_SIZE, (len(entries) // 8 - run) * PAGE_SIZE))
    return ranges, skipped


def hold_files(pid):
    """Locks those pages in processes of an ordinary user, each within 8 MiB, as a helper of the server would."""
    ranges, skipped = present_file_ranges(pid)
    parts = [[]]
    room = HOLDER_LIMIT
    for path, offset, length in ranges:
        while length > 0:
            if room == 0:
                parts.append([])
                room = HOLDER_LIMIT
            taken = min(room, length)
            parts[-1].append((path, offset, taken))
            offset += taken
            length -= taken
            room -= taken
    fds = {path: os.open(path, os.O_RDONLY) for path in {part[0] for part in ranges}}
    children = []
    for part in parts:
        go_read, go_write = os.pipe()
        answer_read, answer_write = os.pipe()
        child = os.fork()
        if child == 0:
            try:
                os.close(go_write)
                os.close(answer_read)
                for _, other_go, other_answer in children:
                    os.close(other_go)
                    os.close(other_answer)
                libc = ctypes.CDLL("libc.so.6", use_errno=True)
                libc.mmap.restype = ctypes.c_void_p
                libc.mmap.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_long]
                libc.mlock.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
                resource.setrlimit(resource.RLIMIT_MEMLOCK, (HOLDER_LIMIT, HOLDER_LIMIT))
                os.setgroups([])
                os.setgid(65534)
                os.setuid(65534)
                locked = 0
                failed = []
                for path, offset, length in part:
                    address = libc.mmap(None, length, 1, 1, fds[path], offset)
                    if address is None or address == ctypes.c_void_p(-1).value:
                        failed.append(["mmap", path, length, ctypes.get_errno()])
                    elif libc.mlock(address, length) != 0:
                        failed.append(["mlock", path, length, ctypes.get_errno()])
                    else:
                        locked += length
                os.write(answer_write, json.dumps({"locked": locked, "ranges": len(part), "failed": failed[:5], "failures": len(failed)}).encode())
                os.close(answer_write)
                os.read(go_read, 1)
            finally:
                os._exit(0)
        os.close(go_read)
        os.close(answer_write)
        children.append((child, go_write, answer_read))
    answers = []
    for child, _, answer_read in children:
        answer = b""
        while True:
            piece = os.read(answer_read, 65536)
            if not piece:
                break
            answer += piece
        answers.append(json.loads(answer) if answer else {"locked": 0, "failed": ["no answer"]})
    by_file = {}
    for path, _, length in ranges:
        by_file[path] = by_file.get(path, 0) + length
    for fd in fds.values():
        os.close(fd)
    report = {
        "processes": len(children),
        "locked": sum(answer["locked"] for answer in answers),
        "wanted": sum(by_file.values()),
        "ranges": len(ranges),
        "answers": answers,
        "by_file": dict(sorted(by_file.items(), key=lambda item: -item[1])[:12]),
        "skipped": skipped,
    }
    return {"children": children, "report": report}


def release_files(holders):
    for child, go_write, answer_read in holders["children"]:
        os.close(go_write)
        os.close(answer_read)
        os.waitpid(child, 0)
```
