# Whether the kernel's synchronized-clock flag shows a clock stepped by hand

**Unapproved and non-final.**
Measured on 2026-12-01 on one rented machine,
by the round that answered the open question of [how a pass tells its own clock](how-a-pass-tells-its-own-clock.md).
The owner declares anything final.
This page decides nothing about what the tool does with the flag:
that is a design question for the project after these numbers.

## The question

`cargo-shadow`'s lean pass weighs every age against the wall clock,
and it can only tell a step by comparing two clocks across two passes of the same boot ([how a pass tells its own clock](how-a-pass-tells-its-own-clock.md)).
In three states it has no earlier reading to compare with:
the first pass on an account,
the first pass after a reboot,
and a machine with no state folder.
In those three it trusts the clock the machine reports.

The gate read of four shadow-tool items of the 2026-12-01 merge owner's digest suggested,
and did not measure,
that the kernel's own flag for a wall clock that is not synchronized to a time server could tell such a pass that the clock is not to be trusted,
and that an ordinary user can read it with `adjtimex(2)`.

This page answers what that flag actually reads,
without privilege,
in each of those states,
and how long each state lasted.

## The method

### The machine, and the clock it boots on

One rented OVHcloud machine at a time,
size `b3-8-flex` (2 vCPUs,
8000 MiB,
50 GB of disk),
public image `Ubuntu 26.04 LTS`,
kernel `7.0.0-28-generic`,
systemd `259.5-0ubuntu3`,
upgraded in place to `259.5-0ubuntu3.4` by the image's own unattended upgrade during the first hour,
and `chrony 4.8-2ubuntu1` as the time service,
its image configuration holding `makestep 1 3` and `rtcsync` (`/etc/chrony/chrony.conf`).
`systemd-timesyncd` was not installed on the image as it arrived;
it arrived with the systemd upgrade,
and this page says where it appears.

The clocksource is `kvm-clock`,
and the kernel's own line says what clock the machine boots on:

```text
# dmesg of the boot with the hardware clock five days ahead
rtc_cmos PNP0B00:00: setting system clock to 2026-12-06T16:24:30 UTC (1796574270)
```

So the machine booted on its own hardware clock,
not on the provider's,
which is why the state "a reboot with the clock ahead" could be produced at all.

Both machines this round held were destroyed by it,
and each log that named one was committed only after the machine was gone.

### What a reading is

One program,
`read-clock-flag.py`,
whose whole text is in "The program" below.
Run with no privilege (every reading prints its own `uid=1000 euid=1000`),
it prints one line per reading:

- `wall` and `epoch`:
  `CLOCK_REALTIME`,
  the clock the tool weighs ages against,
  as an ISO 8601 reading with nanoseconds and as the epoch second;
- `boottime`:
  `CLOCK_BOOTTIME`,
  the same reading in microseconds,
  which no step of the wall clock moves;
- `proc_uptime`:
  the first word of `/proc/uptime`,
  the file the tool itself reads,
  so the two clocks can be seen to be the same clock;
- `adjtimex`:
  the state the kernel returns,
  one of `TIME_OK`,
  `TIME_INS`,
  `TIME_DEL`,
  `TIME_OOP`,
  `TIME_WAIT` or `TIME_ERROR`;
- `status` and `bits`:
  the kernel's status mask in hexadecimal and the names of the bits that are set,
  `STA_UNSYNC` being the one this page is about;
- `maxerror` and `esterror`:
  the kernel's own error bound and estimate,
  in microseconds;
- `freq`,
  `offset`,
  `tick`:
  the kernel's frequency offset,
  phase offset and tick length;
- `uid`,
  `euid`,
  `errno`:
  which user read it,
  and whether the call failed.

The program also carries one arm that asks the kernel for a change it must refuse,
which is how the privilege boundary was measured:

```text
# /usr/local/bin/read-clock-flag --try-a-write, run as `ubuntu`
try-a-write: adjtimex=-1 errno=1 errno_name=EPERM uid=1000 euid=1000
```

### How each state was produced

Each state is one script kept on the machine and started in a systemd unit of its own,
as the ordinary user `ubuntu`,
so a dropped connection lost nothing and no reading was taken with privilege.
The one exception is a state whose first reading must be earlier than any login:
a oneshot unit at `sysinit.target`,
`wa-clock-flag.service`,
which runs the program for 1200 readings 500 ms apart into `/var/log/wa-clock-flag-boot.log`,
its first reading at 6.6 s of boot.

- State A,
  a boot with the time service running:
  a reboot of an idle machine,
  read from the first moment a user's program can run.
- State B,
  the clock stepped forward by five days by hand with the service running:
  60 control readings one second apart with no step taken,
  then `date --set=@$(( $(date +%s) + 432000 ))`,
  1200 readings 100 ms apart across the step,
  then 120 readings ten seconds apart for twenty minutes,
  each beside `chronyc tracking`.
- State C,
  the same step with the time service stopped:
  20 readings,
  `systemctl stop chrony`,
  20 readings,
  the same step,
  600 readings 100 ms apart,
  60 readings ten seconds apart for ten minutes,
  then `systemctl start chrony` and 180 readings one second apart.
- State D,
  a reboot with the clock ahead and no reachable time source:
  every source taken out of the service's configuration (one `server 192.0.2.1`,
  an address in RFC 5737's TEST-NET-1,
  which no time server answers on),
  the service restarted and checked to have no source answering,
  the clock stepped forward by five days by hand,
  `hwclock --systohc`,
  then a reboot,
  read from the first moment a user's program can run.
- State E,
  a machine whose time service is not installed at all:
  `chrony` removed with `apt-get purge`,
  `systemd-timesyncd` masked,
  then a reboot,
  read from the first moment a user's program can run.
- State G,
  a step small enough that the service still puts it right inside the measurement:
  29.26 s by hand with the service running,
  1200 readings 500 ms apart.
- State H,
  a clock put right by hand with no time service:
  the clock stepped forward five days,
  then put back by hand,
  read throughout.

### The logs the readings are cut from

The readings this page quotes are rows of [the clock flag readings of the rented machine](the-clock-flag-readings-of-the-rented-machine-2026-12-01.tsv),
one row per reading the page relies on,
copied from these logs of the run by a script and never retyped:

- `state-a-boot-with-the-time-service-running.log`,
  and the same boot's block of `/var/log/wa-clock-flag-boot.log`,
  125 readings of a clean window;
- `state-b-checks-plus-five-days-with-chrony-running-journal.txt`,
  1380 readings,
  the unit's own output read back from the machine's journal because the log file's folder was still root-owned when the run started and the script's redirect failed;
- `state-c-time-service-stopped-then-started.log`,
  880 readings;
- the same boot file for states D and E,
  blocks 3 and 4 of four;
- `state-g-thirty-seconds-with-chrony-running.log`,
  1200 readings;
- `state-h-a-clock-put-back-by-hand-with-no-time-service.log`,
  9 readings.

The run's first attempt at state B was cut short by the image's own unattended upgrade,
which upgraded systemd and restarted the time service in the middle of it;
its log is kept for the record and no number on this page comes from it.

## What the kernel says, with the lines read

Read at `torvalds/linux` tag `v6.8`,
whose files are beside this page's run only and are not committed;
the guest measured below ran `7.0.0-28-generic`,
and its readings are the check that these statements still hold there.

### Set

- At boot,
  once,
  by the kernel's own start:
  `kernel/time/ntp.c:60` is `static int time_status = STA_UNSYNC;`,
  and `kernel/time/ntp.c:1092` to `1096` is `void __init ntp_init(void) { ntp_clear(); ntp_init_cmos_sync(); }`,
  with `ntp_clear` at `kernel/time/ntp.c:351` to `355` doing `time_status |= STA_UNSYNC;` and `time_maxerror = NTP_PHASE_LIMIT;`.
  `kernel/time/timekeeping.c:1659` calls `ntp_init()` from `timekeeping_init`.
- By every write of the wall clock,
  whoever makes it:
  `clock_settime` and `settimeofday` reach `do_sys_settimeofday64` (`kernel/time/time.c:195`),
  which calls `timekeeping_update(tk, TK_CLEAR_NTP | TK_MIRROR | TK_CLOCK_WAS_SET)` (`kernel/time/timekeeping.c:1339`),
  and `timekeeping_update` clears the NTP state at `kernel/time/timekeeping.c:757` to `761`:
  `if (action & TK_CLEAR_NTP) { tk->ntp_error = 0; ntp_clear(); }`.
  A step asked for as an offset,
  which is what `clock_adjtime` callers use,
  reaches `timekeeping_inject_offset` (`kernel/time/timekeeping.c:1362`) and the same call at line 1389.
- About nine hours after the last discipline update,
  with nobody touching the clock:
  `kernel/time/ntp.c:457` to `462` adds 500 microseconds to `time_maxerror` every second,
  and sets `STA_UNSYNC` once `time_maxerror` passes `NTP_PHASE_LIMIT`,
  which is 16 000 000 microseconds (`include/linux/timex.h:140`),
  32000 s or 8 h 53 min of growth.
- When a caller turns the phase-locked loop off:
  `kernel/time/ntp.c:688` to `692` sets `time_status = STA_UNSYNC;`.

### Cleared

- Only by a privileged caller of `ADJ_STATUS` that does not ask for it:
  `kernel/time/ntp.c:704` and `705` are `time_status &= STA_RONLY;` and `time_status |= txc->status & ~STA_RONLY;`,
  and `STA_RONLY` is the read-only bits alone (`include/uapi/linux/timex.h:192` and `193`),
  so `STA_UNSYNC` is a bit the caller writes.
  Nothing else clears it:
  not a correct clock,
  not a time server,
  not a step put back by hand.
- The state the call returns follows the bits:
  `is_error_status` is `status & (STA_UNSYNC|STA_CLOCKERR)` (`kernel/time/ntp.c:219` to `222`),
  and `kernel/time/ntp.c:804` to `806` answers `TIME_ERROR` when it is nonzero.

### Who writes those bits in practice

- `chrony`,
  which the measured image runs,
  writes them through `clock_adjtime`.
  Its image configuration's `makestep 1 3` lets it step the clock only for the first three clock updates after it starts;
  after that it slews at `maxslewrate`.
- `systemd-timesyncd`,
  the other service this image can run (`src/timesync/timesyncd-manager.c` at tag `v259`,
  lines 249,
  250 and 258):
  a slew is `ADJ_STATUS | ADJ_NANO | ADJ_OFFSET | ADJ_TIMECONST | ADJ_MAXERROR | ADJ_ESTERROR` with `.status = STA_PLL`,
  and a jump is the same modes with `ADJ_SETOFFSET` and no `STA_UNSYNC`,
  so both clear the flag.
  `manager_clock_watch` sends a new request as soon as anyone else changes the clock:
  `log_debug("System time changed. Resyncing."); m->poll_resync = true;`.
- `systemd-timedated`,
  which `timedatectl set-time` asks,
  calls `clock_settime(CLOCK_REALTIME, &ts)` (`src/timedate/timedated.c:920`),
  so it is the step above.
  Its own `NTPSynchronized` property,
  the "System clock synchronized" line of `timedatectl`,
  is not this flag:
  `ntp_synced()` (`src/timedate/timedated.c:568` to `577`) answers `return txc.maxerror < 16000000;` with the comment "Ignore the STA_UNSYNC flag as it may have been set to prevent the kernel from touching the RTC."
- The kernel writes the hardware clock only while the flag is clear:
  `sync_hw_clock` in `kernel/time/ntp.c` returns at once `if (!ntp_synced() || hrtimer_is_queued(&sync_hrtimer))`,
  and `ntp_notify_cmos_timer` queues that work whenever a caller leaves the flag clear.

## The program

The whole text of the program that took every reading on this page,
as it ran,
comment blocks and all:

````python
#!/usr/bin/env python3
"""Read the kernel's flag for an unsynchronized wall clock, with the clocks
beside it, as an ordinary user.

One line per reading, key=value, so a log of readings reads without a parser.
Built for, and run only on, a rented machine.
"""

# What:     `argparse` is the standard library's command-line reader: it
#           turns `--label x --count 3` into named values and prints `--help`
#           from the same declarations.
# Why:      The four options are declared once and the help text follows.
#
# In TS you'd write (pseudocode):
# ```ts
# import { parseArgs } from 'node:util';
# ```
import argparse

# What:     `ctypes` loads a shared library and lets Python call a function
#           in it as if it were a Python function; `ctypes.util` finds a
#           library's file name by name.
# Why:      `adjtimex` is a C function in the C library and has no Python
#           wrapper, so it must be called this way.
# Gotcha:   `ctypes` passes and returns C-sized integers: a `long` is 64 bits
#           here, not Python's arbitrary-precision `int`.
#
# In TS you'd write (pseudocode):
# ```ts
# import { dlopen } from 'node:process'; // Node has no typed C interop at all
# ```
import ctypes
import ctypes.util

# What:     `errno` is the module that names the C library's error numbers
#           (`errno.EPERM` is 1).
# Why:      The refused-write arm prints the number, and the name beside it
#           makes the number readable.
#
# In TS you'd write (pseudocode):
# ```ts
# const EPERM = 1;
# ```
import errno

# What:     `os` gives `getuid` and `geteuid`.
# Why:      Every line says which user read it, so a root run cannot be
#           mistaken for an ordinary one.
#
# In TS you'd write (pseudocode):
# ```ts
# import { getuid } from 'node:process';
# ```
import os

# What:     `time` gives `clock_gettime_ns`, which reads a clock the kernel
#           keeps and answers whole nanoseconds.
# Why:      The wall clock and the boot clock are both read through it, at
#           the finest step either offers.
#
# In TS you'd write (pseudocode):
# ```ts
# const wallNs = process.hrtime.bigint(); // monotonic only, not the wall clock
# ```
import time

# What:     `sys` gives `sys.stderr`, the error stream.
# Why:      The refused-write arm's refusal is an error stream line, so a log
#           of standard output holds only readings.
#
# In TS you'd write (pseudocode):
# ```ts
# console.error('refused');
# ```
import sys

# What:     `__kernel_long_t` is 8 bytes and `int` is 4 bytes on the 64-bit
#           machine this ran on; `ctypes.c_long` and `ctypes.c_int` are the
#           same two widths.
# Why:      `struct timex` mixes them, and a wrong width puts every later
#           field at the wrong offset.
#
# In TS you'd write (pseudocode):
# ```ts
# type CLong = bigint; // 8 bytes; Int32 would be 4
# ```
C_LONG = ctypes.c_long
C_INT = ctypes.c_int


class Timex(ctypes.Structure):
    """`struct timex`, the block the kernel fills in when asked about its
    clock, field for field in the order `sys/timex.h` declares it.

    Only a few fields are printed; the rest are here because the kernel
    writes the whole block and a shorter one would be overrun.
    """

    # What:     `_fields_` is the list ctypes reads to lay the block out: one
    #           pair per field, the C name first and the C type second.
    # Why:      The kernel's own header declares this order, and the order is
    #           what makes the offsets right.
    # Gotcha:   `_fields_` is not a dataclass's fields: it is read by ctypes
    #           when the class is created, and the attribute is spelled with
    #           leading and trailing underscores.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const FIELDS: Array<[string, Type]> = [ ['modes', Int32], ... ];
    # ```
    _fields_ = [
        # What:     `modes` names what the caller wants changed; 0 makes the
        #           call a plain read.
        # Why:      An ordinary user may pass 0, and only 0 or
        #           `ADJ_OFFSET_SS_READ`.
        ("modes", C_INT),
        # What:     `offset` is the time offset in nanoseconds (microseconds
        #           when `STA_NANO` is clear).
        # Why:      It is printed, and it is what the refused-write arm tries
        #           to set.
        ("offset", C_LONG),
        # What:     `freq` is the frequency offset, scaled parts per million.
        # Why:      It shows a disciplined clock from an undisciplined one.
        ("freq", C_LONG),
        # What:     `maxerror` is the kernel's own bound on how wrong the
        #           clock may be, in microseconds.
        # Why:      It is the number `timedatectl`'s "synchronized" line is
        #           built from, so printing it shows what that line means.
        ("maxerror", C_LONG),
        # What:     `esterror` is the kernel's estimate of its error.
        # Why:      It is printed beside `maxerror`.
        ("esterror", C_LONG),
        # What:     `status` is the bit mask this measurement is about; one of
        #           its bits is `STA_UNSYNC`.
        # Why:      The whole point of the program is this number.
        ("status", C_INT),
        # What:     `constant` is the phase-locked loop's time constant.
        # Why:      It is here only for the block's shape.
        ("constant", C_LONG),
        # What:     `precision` is the clock's precision in microseconds.
        # Why:      Shape only.
        ("precision", C_LONG),
        # What:     `tolerance` is the clock's frequency tolerance in ppm.
        # Why:      Shape only.
        ("tolerance", C_LONG),
        # What:     `time` is a `struct timeval`: two 8-byte numbers, second
        #           and microsecond, that the kernel fills with the wall clock
        #           at the moment of the call.
        # Why:      Reading it back proves the block's offsets are right, since
        #           its value must agree with the wall clock read beside it.
        ("time", ctypes.c_long * 2),
        # What:     `tick` is the microseconds between clock ticks (10000 on a
        #           100 Hz kernel).
        # Why:      Its known value is a second check on the offsets.
        ("tick", C_LONG),
        # What:     The pulse-per-second block and the leap-second TAI offset
        #           follow, declared so the block is the kernel's own size.
        # Why:      Shape only; this machine has no pulse-per-second source.
        ("ppsfreq", C_LONG),
        ("jitter", C_LONG),
        ("shift", C_INT),
        ("stabil", C_LONG),
        ("jitcnt", C_LONG),
        ("calcnt", C_LONG),
        ("errcnt", C_LONG),
        ("stbcnt", C_LONG),
        ("tai", C_INT),
        # What:     `__pad` is the eleven further 4-byte integers the header
        #           keeps in reserve at the end.
        # Why:      Without them the block is shorter than the kernel's and the
        #           kernel would write past its end.
        ("__pad", ctypes.c_int * 11),
    ]


# What:     `STATUS_BITS` maps each status bit this program can name to the
#           manual's word for it (`man 2 adjtimex`).
# Why:      A line that names the set bits reads without a hexadecimal
#           decoder at hand.
# Gotcha:   The numbers are the C header's; ctypes does not export them.
#
# In TS you'd write (pseudocode):
# ```ts
# const STATUS_BITS: Array<[number, string]> = [ [0x1, 'STA_PLL'], ... ];
# ```
STATUS_BITS = [
    (0x0001, "STA_PLL"),
    (0x0002, "STA_PPSFREQ"),
    (0x0004, "STA_PPSTIME"),
    (0x0008, "STA_FLL"),
    (0x0010, "STA_INS"),
    (0x0020, "STA_DEL"),
    (0x0040, "STA_UNSYNC"),
    (0x0080, "STA_FREQHOLD"),
    (0x0100, "STA_PPSSIGNAL"),
    (0x0200, "STA_PPSJITTER"),
    (0x0400, "STA_PPSWANDER"),
    (0x0800, "STA_PPSERROR"),
    (0x1000, "STA_CLOCKERR"),
    (0x2000, "STA_NANO"),
    (0x4000, "STA_MODE"),
    (0x8000, "STA_CLK"),
]

# What:     `STATE_NAMES` maps the number `adjtimex` returns to the manual's
#           word: 0 is `TIME_OK`, 5 is `TIME_ERROR`.
# Why:      `TIME_ERROR` is the manual's own summary of "not synchronized to a
#           reliable server", so it is printed beside the bits.
#
# In TS you'd write (pseudocode):
# ```ts
# const STATE_NAMES: Record<number, string> = { 0: 'TIME_OK', 5: 'TIME_ERROR' };
# ```
STATE_NAMES = {
    0: "TIME_OK",
    1: "TIME_INS",
    2: "TIME_DEL",
    3: "TIME_OOP",
    4: "TIME_WAIT",
    5: "TIME_ERROR",
}

# What:     `ADJ_STATUS` and `ADJ_OFFSET` are the two modes the refused-write
#           arm asks for; `STA_PLL` is the one status bit it asks to set.
# Why:      Together they are a real change to the kernel's clock discipline,
#           which an ordinary user may not make.
#
# In TS you'd write (pseudocode):
# ```ts
# const ADJ_STATUS = 0x0010, ADJ_OFFSET = 0x0001, STA_PLL = 0x0001;
# ```
ADJ_OFFSET = 0x0001
ADJ_STATUS = 0x0010
STA_PLL = 0x0001


def bits_text(status):
    """Name the status bits that are set, or `-` when none is.

    @param status - the block's `status` field

    @returns names joined by commas
    """
    names = []
    for value, name in STATUS_BITS:
        # What:     `status & value` is a bitwise AND: nonzero exactly when
        #           that bit is set.
        # Why:      Only set bits are named.
        # Gotcha:   In Python `&` binds looser than `==`, so the comparison
        #           needs its own parentheses.
        #
        # In TS you'd write (pseudocode):
        # ```ts
        # if ((status & value) !== 0) names.push(name);
        # ```
        if (status & value) != 0:
            names.append(name)
    if len(names) == 0:
        return "-"
    # What:     `",".join(names)` puts one comma between the names.
    # Why:      The line stays one line whatever is set.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # return names.join(',');
    # ```
    return ",".join(names)


def iso8601(nanoseconds_since_epoch):
    """Format an epoch reading as `2026-12-01T14:05:33.123456789+00:00`.

    @param nanoseconds_since_epoch - a wall clock reading in nanoseconds

    @returns the text, with the machine's zone offset
    """
    seconds = nanoseconds_since_epoch // 1_000_000_000
    nanoseconds = nanoseconds_since_epoch % 1_000_000_000
    # What:     `time.localtime` breaks the second count into calendar fields
    #           in this machine's zone, and `time.strftime` writes them with
    #           `%z` for the zone offset.
    # Why:      The zone the reading was taken in is part of the reading.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const fields = new Date(seconds * 1000).toLocaleString();
    # ```
    fields = time.localtime(seconds)
    head = time.strftime("%Y-%m-%dT%H:%M:%S", fields)
    zone = time.strftime("%z", fields)
    return f"{head}.{nanoseconds:09d}{zone}"


def libc():
    """Load the C library and declare the two functions used.

    @returns the loaded library
    """
    # What:     `ctypes.CDLL(None)` opens the program's own already-loaded C
    #           library, which every Python build has; `use_errno=True` keeps
    #           the C library's error number readable as `ctypes.get_errno()`.
    # Why:      `adjtimex` lives there, and its refusals are reported through
    #           that error number.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const library = dlopen(null);
    # ```
    library = ctypes.CDLL(None, use_errno=True)

    # What:     `ctypes.sizeof` is the C compiler's `sizeof`: how many bytes the
    #           block occupies.
    # Why:      A block shorter or longer than the kernel's would be written
    #           past its end or misaligned, so its size is checked before any
    #           call.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # if (sizeof(Timex) !== 208) throw new Error('layout');
    # ```
    if ctypes.sizeof(Timex) != 208:
        raise SystemExit(f"Timex is {ctypes.sizeof(Timex)} bytes, not the kernel's 208")

    # What:     `argtypes` and `restype` declare the C signature so ctypes
    #           converts the arguments correctly: a pointer to the block in,
    #           and an `int` out.
    # Why:      Without them ctypes guesses, and a guess on a 64-bit pointer
    #           can crash the process.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # declare function adjtimex(tx: Timex): number;
    # ```
    library.adjtimex.argtypes = [ctypes.POINTER(Timex)]
    library.adjtimex.restype = C_INT
    return library


def print_one_reading(library, label, seq):
    """Take one reading and print it as one line.

    @param library - the loaded C library
    @param label - the state this reading belongs to
    @param seq - the reading's number in its series
    """
    # What:     `Timex()` builds the block with every byte zero, so `modes`
    #           is 0 and the call only reads.
    # Why:      A read is the one thing an ordinary user may do.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const block: Timex = new Timex();
    # ```
    block = Timex()
    block.modes = 0

    # What:     `ctypes.set_errno(0)` clears the C library's error number, then
    #           `library.adjtimex(ctypes.byref(block))` passes a pointer to the
    #           block and answers the clock's state.
    # Why:      The state and the block are both part of the reading, and the
    #           error number says why a failure failed.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # errnoValue = 0;
    # const state = adjtimex(block);
    # const failure = errnoValue;
    # ```
    ctypes.set_errno(0)
    state = library.adjtimex(ctypes.byref(block))
    failure = ctypes.get_errno()

    # What:     `time.clock_gettime_ns(time.CLOCK_REALTIME)` is the wall clock,
    #           and `time.clock_gettime_ns(time.CLOCK_BOOTTIME)` the machine's
    #           own clock since boot, which counts time spent suspended and
    #           that no step of the wall clock moves.
    # Why:      The two side by side show where a step landed.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const wallNs = clockGettimeNs(CLOCK_REALTIME);
    # const bootNs = clockGettimeNs(CLOCK_BOOTTIME);
    # ```
    wall_ns = time.clock_gettime_ns(time.CLOCK_REALTIME)
    boot_ns = time.clock_gettime_ns(time.CLOCK_BOOTTIME)

    # What:     `/proc/uptime` holds the same boot second as two decimals; the
    #           first word is read and printed beside the boot clock.
    # Why:      The cleanup tool reads `/proc/uptime`, so the column says this
    #           reading is that same clock.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const up = readFileSync('/proc/uptime', 'utf8').split(' ')[0];
    # ```
    try:
        with open("/proc/uptime", encoding="utf-8") as handle:
            proc_uptime = handle.read().split()[0]
    except OSError:
        proc_uptime = "-"

    # What:     `STATE_NAMES.get(state, ...)` is the manual's word for the
    #           state, and `bits_text` the names of the set bits.
    # Why:      Both are printed as columns.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const stateName = STATE_NAMES[state] ?? 'TIME_UNKNOWN';
    # ```
    state_name = STATE_NAMES.get(state, "TIME_UNKNOWN")
    names = bits_text(block.status)

    # What:     `block.time[0]` is the second the kernel itself filled in for
    #           the call, and `block.tick` its tick length.
    # Why:      Printing both lets a reader check the block's layout against
    #           the wall clock and a known tick length.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const kernelSecond = block.time[0];
    # ```
    kernel_second = block.time[0]
    tick = block.tick

    # What:     One f-string prints every field as `key=value`; the format
    #           specifiers (`:09d`, `:04x`) say how wide and in which base.
    # Why:      A log of such lines is read by `grep` and by eye.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # console.log(`seq=${seq} label=${label} wall=${iso8601(wallNs)} ...`);
    # ```
    print(
        f"seq={seq}"
        f" label={label}"
        f" wall={iso8601(wall_ns)}"
        f" epoch={wall_ns // 1_000_000_000}.{wall_ns % 1_000_000_000:09d}"
        f" boottime={boot_ns // 1_000_000_000}.{boot_ns % 1_000_000_000:09d}"
        f" proc_uptime={proc_uptime}"
        f" adjtimex={state_name}"
        f" status=0x{block.status:04x}"
        f" bits={names}"
        f" maxerror={block.maxerror}"
        f" esterror={block.esterror}"
        f" freq={block.freq}"
        f" offset={block.offset}"
        f" tick={tick}"
        f" kernel_second={kernel_second}"
        f" uid={os.getuid()}"
        f" euid={os.geteuid()}"
        f" errno={failure}",
        flush=True,
    )


def try_a_write(library):
    """Ask the kernel for a change it must refuse an ordinary user.

    @param library - the loaded C library

    @returns nothing; the answer is printed
    """
    if os.geteuid() == 0:
        # What:     A root run would change the very state being measured, so
        #           it refuses and says so on the error stream.
        # Why:      This arm is the proof of the privilege boundary, and a root
        #           run would prove nothing.
        #
        # In TS you'd write (pseudocode):
        # ```ts
        # if (geteuid() === 0) { console.error('refused'); return; }
        # ```
        print("try-a-write: refused, this arm runs as an ordinary user only", file=sys.stderr)
        return

    block = Timex()
    block.modes = ADJ_STATUS | ADJ_OFFSET
    block.status = STA_PLL
    block.offset = 0
    ctypes.set_errno(0)
    answer = library.adjtimex(ctypes.byref(block))
    failure = ctypes.get_errno()

    # What:     `errno.errorcode` gives the C library's own name for an error
    #           number, such as `EPERM`.
    # Why:      A reader recognises the name where the number needs a table.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const name = ERROR_CODE[failure] ?? '?';
    # ```
    failure_name = errno.errorcode.get(failure, "?")
    print(
        f"try-a-write: adjtimex={answer} errno={failure} errno_name={failure_name}"
        f" uid={os.getuid()} euid={os.geteuid()}",
        flush=True,
    )


def main():
    """Read the arguments and take one reading or a counted series."""
    # What:     `argparse.ArgumentParser` builds the reader from the calls
    #           below; each `add_argument` names one option.
    # Why:      The same program serves every state with a label, an interval
    #           and a count.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const parser = new ArgumentParser({ description: '...' });
    # ```
    parser = argparse.ArgumentParser(description="Read the kernel's synchronized-clock flag.")
    parser.add_argument("--label", default="reading", help="the state this series belongs to")
    parser.add_argument("--every-ms", type=int, default=0, help="milliseconds between readings")
    parser.add_argument("--count", type=int, default=1, help="how many readings to take")
    parser.add_argument("--try-a-write", action="store_true", help="ask for a change that must be refused")
    arguments = parser.parse_args()

    library = libc()

    if arguments.try_a_write:
        try_a_write(library)
        return

    # What:     The header line begins with `#`, the comment marker a reader of
    #           such a log skips.
    # Why:      The columns are named in the file itself.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # console.log('# seq label wall ...');
    # ```
    print(
        "# seq label wall epoch boottime proc_uptime adjtimex status bits"
        " maxerror esterror freq offset tick kernel_second uid euid errno",
        flush=True,
    )

    for taken in range(arguments.count):
        print_one_reading(library, arguments.label, taken + 1)
        if taken + 1 < arguments.count and arguments.every_ms > 0:
            # What:     `time.sleep` waits the given number of seconds on the
            #           machine's own monotonic clock.
            # Why:      A step of the wall clock between two readings must not
            #           shorten the wait and hide the interval.
            #
            # In TS you'd write (pseudocode):
            # ```ts
            # await new Promise((r) => setTimeout(r, everyMs));
            # ```
            time.sleep(arguments.every_ms / 1000)


# What:     `if __name__ == "__main__"` runs `main` only when the file is
#           started as a program, not when it is imported.
# Why:      The measurement arm imports nothing, and this keeps that choice
#           open.
#
# In TS you'd write (pseudocode):
# ```ts
# main();
# ```
if __name__ == "__main__":
    main()
````
## The readings

Each state below gives its readings' counts and the readings at its edges,
quoted from the rows of the readings file with the notes left off.

### State A: a boot with the time service running

That boot's block of the boot file holds 679 readings.
The first 125 are the quiet window this page uses;
the rest of the block holds the minutes after it,
including the preparation of state D.
Of the 125,
17 read unsynchronized (every reading up to 14.64 s of boot) and 108 read synchronized.

```text
seq=1 label=boot wall=2026-12-01T16:14:08.367216714+0000 boottime=6.629823695 proc_uptime=6.62 adjtimex=TIME_ERROR status=0x0040 bits=STA_UNSYNC maxerror=16000000 esterror=16000000 freq=0 offset=0 tick=10000 kernel_second=1796141648 uid=1000 euid=1000 errno=0
seq=17 label=boot wall=2026-12-01T16:14:16.378285915+0000 boottime=14.640892486 proc_uptime=14.64 adjtimex=TIME_ERROR status=0x0040 bits=STA_UNSYNC maxerror=16000000 esterror=16000000 freq=-1299758 offset=0 tick=10000 kernel_second=1796141656 uid=1000 euid=1000 errno=0
seq=18 label=boot wall=2026-12-01T16:14:16.878570359+0000 boottime=15.141177202 proc_uptime=15.14 adjtimex=TIME_OK status=0x0000 bits=- maxerror=396285 esterror=320999 freq=1223136 offset=0 tick=9998 kernel_second=1796141656 uid=1000 euid=1000 errno=0
seq=125 label=boot wall=2026-12-01T16:15:10.412476108+0000 boottime=68.675082719 proc_uptime=68.67 adjtimex=TIME_OK status=0x0000 bits=- maxerror=356618 esterror=321459 freq=-1307629 offset=0 tick=10000 kernel_second=1796141710 uid=1000 euid=1000 errno=0
```

The clock did not move at the clear:
the wall clock less the boot clock is 1796141641.737393 in the first reading and 1796141641.737393 in the reading after the clear,
the same to less than a microsecond.
So this boot's clock was right the whole time,
and the flag read unsynchronized in every reading up to 14.64 s of that boot,
and synchronized from 15.14 s.

### State B: five days by hand, the time service running

- The control series,
  60 readings one second apart with no step taken:
  all 60 synchronized.
  The first read `maxerror=20038` and the last `maxerror=17648`.
- The step,
  between two readings 100 ms apart:

```text
seq=50 label=state-b-fast wall=2026-12-01T15:16:33.894026999+0000 boottime=3163.146721015 proc_uptime=3163.14 adjtimex=TIME_OK status=0x2000 bits=STA_NANO maxerror=20148 esterror=51 freq=-1299758 offset=0 tick=10000 kernel_second=1796138193 uid=1000 euid=1000 errno=0
seq=51 label=state-b-fast wall=2026-12-06T15:16:33.042185947+0000 boottime=3163.254105559 proc_uptime=3163.25 adjtimex=TIME_ERROR status=0x2040 bits=STA_UNSYNC,STA_NANO maxerror=16000000 esterror=16000000 freq=-1299758 offset=0 tick=10000 kernel_second=1796570193 uid=1000 euid=1000 errno=0
```

- So the flag changed in the same 108 ms as the clock,
  and the clock read five days ahead from that reading on.
- Of the fast series' 1200 readings,
  50 read synchronized (the five seconds before the step) and 1150 read unsynchronized.
- The twenty-minute series,
  120 readings ten seconds apart,
  read unsynchronized in all 120:

```text
seq=1 label=state-b-slow wall=2026-12-06T15:18:28.355990547+0000 boottime=3278.567909999 proc_uptime=3278.56 adjtimex=TIME_ERROR status=0x2040 bits=STA_UNSYNC,STA_NANO maxerror=16000000 esterror=16000000 freq=-1335942 offset=0 tick=10000 kernel_second=1796570308 uid=1000 euid=1000 errno=0
seq=120 label=state-b-slow wall=2026-12-06T15:38:25.024584020+0000 boottime=4475.236503338 proc_uptime=4475.23 adjtimex=TIME_ERROR status=0x2040 bits=STA_UNSYNC,STA_NANO maxerror=16000000 esterror=16000000 freq=-1335583 offset=0 tick=10000 kernel_second=1796571505 uid=1000 euid=1000 errno=0
```

- The clock was still five days ahead at the end of the twenty minutes:
  the wall clock less the boot clock is 1796567029.788 in the first of those readings and 1796567029.788 in the last,
  so nothing put it back.
- The service was slewing it,
  not stepping it,
  because `makestep 1 3` allows steps only for the first three clock updates after the service starts.
  Its own view of the clock,
  from `chronyc tracking` beside the same series:
  `System time : 431995.687500000 seconds fast of NTP time` at 15:19:58 and `431895.156250000` at 15:38:25,
  which is 100.5 s of a 432000 s error put right in 1107 s,
  about 9 per cent of real time.
  At that rate the step would take about two months to correct,
  which is arithmetic from the measured rate and not a measurement.

### State C: the same step with the time service stopped

- 20 readings with the service running:
  all 20 synchronized.
- `systemctl stop chrony` at `2026-12-01T15:56:23.527793452+00:00`.
  20 readings over the next 19 s,
  with no time service running:
  all 20 synchronized:

```text
seq=1 label=state-c-stopped wall=2026-12-01T15:56:23.565691815+0000 boottime=5436.560769140 proc_uptime=5436.56 adjtimex=TIME_OK status=0x0000 bits=- maxerror=29563 esterror=53 freq=-1308998 offset=0 tick=10000 kernel_second=1796142983 uid=1000 euid=1000 errno=0
seq=20 label=state-c-stopped wall=2026-12-01T15:56:42.571303157+0000 boottime=5455.566381432 proc_uptime=5455.56 adjtimex=TIME_OK status=0x0000 bits=- maxerror=39063 esterror=53 freq=-1308994 offset=0 tick=10000 kernel_second=1796143002 uid=1000 euid=1000 errno=0
```

- The step,
  then,
  between two readings 100 ms apart:

```text
seq=50 label=state-c-fast wall=2026-12-01T15:56:47.533480251+0000 boottime=5460.528558246 proc_uptime=5460.52 adjtimex=TIME_OK status=0x0000 bits=- maxerror=41563 esterror=53 freq=-1308994 offset=0 tick=10000 kernel_second=1796143007 uid=1000 euid=1000 errno=0
seq=51 label=state-c-fast wall=2026-12-06T15:56:47.037079768+0000 boottime=5460.629081456 proc_uptime=5460.62 adjtimex=TIME_ERROR status=0x2040 bits=STA_UNSYNC,STA_NANO maxerror=16000000 esterror=16000000 freq=-1308994 offset=0 tick=10000 kernel_second=1796570207 uid=1000 euid=1000 errno=0
```

- Of the 600 fast readings,
  50 read synchronized and 550 unsynchronized.
- The ten minutes with no time service,
  60 readings ten seconds apart,
  all unsynchronized:

```text
seq=1 label=state-c-slow wall=2026-12-06T15:57:42.165580179+0000 boottime=5515.757581517 proc_uptime=5515.75 adjtimex=TIME_ERROR status=0x2040 bits=STA_UNSYNC,STA_NANO maxerror=16000000 esterror=16000000 freq=-1310650 offset=0 tick=10000 kernel_second=1796570262 uid=1000 euid=1000 errno=0
seq=60 label=state-c-slow wall=2026-12-06T16:07:35.764236899+0000 boottime=6109.356238007 proc_uptime=6109.35 adjtimex=TIME_ERROR status=0x2040 bits=STA_UNSYNC,STA_NANO maxerror=16000000 esterror=16000000 freq=-1317269 offset=0 tick=10000 kernel_second=1796573255 uid=1000 euid=1000 errno=0
```

- `systemctl start chrony` at `2026-12-06T16:07:45.785054340+00:00`.
  Of the 180 readings after it,
  8 read unsynchronized and 172 synchronized,
  and the clock and the flag changed in the same reading:
  the reading before the clear carries the five-days-ahead clock and `TIME_ERROR`,
  and the next one carries the right clock and `TIME_OK`:

```text
seq=1 label=state-c-restart wall=2026-12-06T16:07:45.875961273+0000 boottime=6119.467962471 proc_uptime=6119.46 adjtimex=TIME_ERROR status=0x2040 bits=STA_UNSYNC,STA_NANO maxerror=16000000 esterror=16000000 freq=-1308998 offset=0 tick=10000 kernel_second=1796573265 uid=1000 euid=1000 errno=0
seq=9 label=state-c-restart wall=2026-12-01T16:07:54.475428633+0000 boottime=6127.470717441 proc_uptime=6127.47 adjtimex=TIME_OK status=0x2000 bits=STA_NANO maxerror=15551 esterror=21 freq=-1307667 offset=0 tick=10000 kernel_second=1796141274 uid=1000 euid=1000 errno=0
seq=180 label=state-c-restart wall=2026-12-01T16:10:45.532860267+0000 boottime=6298.528148655 proc_uptime=6298.52 adjtimex=TIME_OK status=0x2000 bits=STA_NANO maxerror=28301 esterror=21 freq=-1307667 offset=0 tick=10000 kernel_second=1796141445 uid=1000 euid=1000 errno=0
```

- So the clock was wrong from `15:56:47.0` to `16:07:54.5`,
  11 min 7 s of the machine's own clock (`boottime` 5460.6 s to 6127.5 s),
  and the flag read unsynchronized for all of it and synchronized from the moment it was right.

### State D: a reboot with the clock five days ahead and no reachable time source

The preparation read the service with no source answering.
Two lines of its log,
quoted as the script wrote them (its own line ends are the `|` marks):

```text
=== chronyc sources: MS Name/IP address         Stratum Poll Reach LastRx Last sample               |===============================================================================|^? 192.0.2.1                     0   7     0     -     +0ns[   +0ns] +/-    0ns|
=== chronyc tracking: Reference ID    : 00000000 ()|Stratum         : 0|Ref time (UTC)  : Thu Jan 01 00:00:00 1970|System time     : 0.000000000 seconds fast of NTP time|Last offset     : +0.000000000 seconds|RMS offset      : 0.000000000 seconds|Frequency       : 20.284 ppm fast|Residual freq   : +0.000 ppm|Skew            : 0.000 ppm|Root delay      : 1.000000000 seconds|Root dispersion : 1.000000000 seconds|Update interval : 0.0 seconds|Leap status     : Not synchronised|
```

The machine was then stepped five days forward,
its hardware clock written with `hwclock --systohc` (`2026-12-06 16:19:45`),
and rebooted.

That boot's own block of the boot file holds 935 readings,
of which 924 read unsynchronized and the last 11 read synchronized.
The kernel set the clock from the hardware clock at boot,
and the first reading a user's program could take came 6.60 s later,
with the clock five days ahead:

```text
seq=1 label=boot wall=2026-12-06T16:24:36.278427676+0000 boottime=6.602416251 proc_uptime=6.60 adjtimex=TIME_ERROR status=0x0040 bits=STA_UNSYNC maxerror=16000000 esterror=16000000 freq=0 offset=0 tick=10000 kernel_second=1796574276 uid=1000 euid=1000 errno=0
```

The last unsynchronized reading,
461.8 s into the boot,
and then the reading in which `systemd-timesyncd` put the clock right and cleared the flag:

```text
seq=924 label=boot wall=2026-12-06T16:32:18.102421193+0000 boottime=468.426410128 proc_uptime=468.43 adjtimex=TIME_ERROR status=0x0040 bits=STA_UNSYNC maxerror=16000000 esterror=16000000 freq=-1297785 offset=0 tick=10000 kernel_second=1796574738 uid=1000 euid=1000 errno=0
seq=925 label=boot wall=2026-12-01T16:32:18.762452566+0000 boottime=468.926780606 proc_uptime=468.93 adjtimex=TIME_OK status=0x0000 bits=- maxerror=0 esterror=0 freq=-1297785 offset=0 tick=10000 kernel_second=1796142738 uid=1000 euid=1000 errno=0
seq=935 label=boot wall=2026-12-01T16:32:23.765467635+0000 boottime=473.929795605 proc_uptime=473.93 adjtimex=TIME_OK status=0x0000 bits=- maxerror=2500 esterror=0 freq=-1297785 offset=0 tick=10000 kernel_second=1796142743 uid=1000 euid=1000 errno=0
```

Two facts about that clear,
both measured.
The wall clock less the boot clock is 1796574269.676 in the unsynchronized readings and 1796142269.836 in the synchronized ones,
a difference of 431999.84 s,
five days to within a second:
the clock really was five days ahead for those 461.8 s,
and it was put right in the same reading as the flag.
And the service that did it was not the one the image shipped:
this boot's arm had removed `chrony`'s sources,
and the clear came when the round removed `chrony` altogether at `16:32:15` and the `systemd-timesyncd` that the systemd upgrade had installed started in its place.
The 11 synchronized readings at the end of that block are its work.

### State E: a machine whose time service is not installed and whose other one is masked

That boot's block holds 1200 readings over 600 s,
and all 1200 read unsynchronized,
the last of them quoted here:

```text
seq=1 label=boot wall=2026-12-01T16:32:34.320476544+0000 boottime=6.605062042 proc_uptime=6.60 adjtimex=TIME_ERROR status=0x0040 bits=STA_UNSYNC maxerror=16000000 esterror=16000000 freq=0 offset=0 tick=10000 kernel_second=1796142754 uid=1000 euid=1000 errno=0
seq=1200 label=boot wall=2026-12-01T16:42:34.226725178+0000 boottime=606.511311036 proc_uptime=606.51 adjtimex=TIME_ERROR status=0x0040 bits=STA_UNSYNC maxerror=16000000 esterror=16000000 freq=-1296049 offset=0 tick=10000 kernel_second=1796143354 uid=1000 euid=1000 errno=0
```

The wall clock less the boot clock is 1796142747.715 in both,
so the clock was right and stayed right,
drifting by less than the millisecond those three decimals can show,
over ten minutes.
Readings taken 11 minutes into that boot still read unsynchronized,
and the machine's own report said the same:

```text
# timedatectl, 662 s into that boot
System clock synchronized: no
              NTP service: n/a
```

### State G: 29.26 s by hand with the time service running

Of 1200 readings 500 ms apart,
8 read synchronized before the step,
383 read unsynchronized after it,
and 809 read synchronized after the service put it back:

```text
seq=8 label=state-g-fast wall=2026-12-01T15:42:48.259443615+0000 boottime=4621.254634927 proc_uptime=4621.25 adjtimex=TIME_OK status=0x2000 bits=STA_NANO maxerror=11635 esterror=204 freq=-7815769 offset=0 tick=10000 kernel_second=1796139768 uid=1000 euid=1000 errno=0
seq=9 label=state-g-fast wall=2026-12-01T15:43:18.023954218+0000 boottime=4621.754920890 proc_uptime=4621.75 adjtimex=TIME_ERROR status=0x2040 bits=STA_UNSYNC,STA_NANO maxerror=16000000 esterror=16000000 freq=-7815769 offset=0 tick=10000 kernel_second=1796140998 uid=1000 euid=1000 errno=0
seq=392 label=state-g-fast wall=2026-12-01T15:46:00.382315005+0000 boottime=4813.377392850 proc_uptime=4813.37 adjtimex=TIME_OK status=0x2000 bits=STA_NANO maxerror=9124 esterror=103 freq=-7888716 offset=0 tick=10000 kernel_second=1796141160 uid=1000 euid=1000 errno=0
```

The clock was 29.26 s ahead from that reading until `15:46:00.38`,
191.6 s of the machine's own clock (`boottime` 4621.75 s to 4813.38 s),
the service stepped it back by 29.26 s at that reading,
and the flag changed in the same reading as the clock.
The whole of that 191.6 s read unsynchronized.

### State H: a clock put right by hand with no time service

The flag read unsynchronized before the step,
after it,
and after the clock was put back by hand to the time it had held,
in all five readings:

```text
seq=2 label=state-h-correct wall=2026-12-01T16:47:44.242249605+0000 boottime=916.526836193 proc_uptime=916.52 adjtimex=TIME_ERROR status=0x0040 bits=STA_UNSYNC maxerror=16000000 esterror=16000000 freq=-1302611 offset=0 tick=10000 kernel_second=1796143664 uid=1000 euid=1000 errno=0
seq=1 label=state-h-ahead wall=2026-12-06T16:47:44.063725946+0000 boottime=916.621078552 proc_uptime=916.62 adjtimex=TIME_ERROR status=0x0040 bits=STA_UNSYNC maxerror=16000000 esterror=16000000 freq=-1302611 offset=0 tick=10000 kernel_second=1796575664 uid=1000 euid=1000 errno=0
seq=1 label=state-h-put-back-by-hand wall=2026-12-01T16:47:45.043038318+0000 boottime=917.683133335 proc_uptime=917.68 adjtimex=TIME_ERROR status=0x0040 bits=STA_UNSYNC maxerror=16000000 esterror=16000000 freq=-1302611 offset=0 tick=10000 kernel_second=1796143665 uid=1000 euid=1000 errno=0
seq=5 label=state-h-put-back-by-hand wall=2026-12-01T16:47:49.044315534+0000 boottime=921.684411051 proc_uptime=921.68 adjtimex=TIME_ERROR status=0x0040 bits=STA_UNSYNC maxerror=16000000 esterror=16000000 freq=-1302611 offset=0 tick=10000 kernel_second=1796143669 uid=1000 euid=1000 errno=0
```

## What the readings show

- A step of the wall clock by a privileged caller sets `STA_UNSYNC` in the same kernel update as the step,
  and never later than the next reading could see it:
  108 ms in state B,
  under 500 ms in states C,
  G and H.
- The flag is set at every boot,
  before any user's program can run:
  6.63 s in state A,
  5.93 s in the first boot of state D,
  6.60 s in its second,
  6.61 s in state E.
- Only a time service's own write clears it,
  and the clear comes in the same reading as the clock being put right:
  state C's restart,
  state D's `systemd-timesyncd`,
  state G's step back.
- Stopping the time service does not set the flag:
  state C's 20 readings over 19 s with no service running all read synchronized.
- Putting the clock right by hand does not clear it:
  state H read unsynchronized through the correction and after it.
- So in every state measured,
  the flag read unsynchronized for the whole time the clock was wrong,
  and synchronized only while a time service had just measured the clock:
  except state A's first 15.1 s of boot,
  where the clock was right and the flag read unsynchronized anyway.
- With the service running and its `makestep` window spent,
  a five-day step is not stepped back but slewed at about 9 per cent of real time,
  so the clock stays five days wrong for weeks and the flag stays unsynchronized with it.

## What the readings do not show

- No case of a clock that is ahead while the flag reads synchronized was produced.
  Every write of the clock by any caller goes through the kernel's own `ntp_clear`,
  so producing one needs a time service that is itself given a wrong time,
  by a bad server or a bad measurement,
  which this run did not test.
- One provider,
  one image,
  one kernel,
  one time service.
  `chrony` was the running service in every state but state D's last 11 readings and state E,
  where `systemd-timesyncd` was the service or absent;
  `ntpd`,
  `openntpd` and a bare metal machine were not measured.
- Nothing was measured about a time namespace:
  a container that offsets `CLOCK_MONOTONIC` or `CLOCK_BOOTTIME` does not offset `CLOCK_REALTIME`,
  and a pass inside such a container reads this same flag,
  which is read from the source and not measured here.
- The 8 h 53 min at which `time_maxerror` alone would set the flag is arithmetic from `kernel/time/ntp.c` and `include/linux/timex.h`;
  the run lasted hours,
  not nine.
- Suspend and resume,
  the kernel's own `hwclock` write under `rtcsync`,
  and `timedatectl set-time` were not measured;
  the first two are read from `kernel/time/timekeeping.c` and `kernel/time/ntp.c`.
- These numbers say nothing about a machine whose clock was already wrong when its time service started and whose service then *slewed* it instead of stepping it:
  that window was not produced.

## What a pass could conclude in the three states the cleanup cannot tell

The three states are the first pass on an account,
the first pass after a reboot,
and a machine with no state folder.
In all three the tool has nothing to compare with,
and the flag is all a pass could read.

- **The first pass,
  on a machine whose clock was stepped by hand since boot:**
  the flag reads unsynchronized (states B and C),
  so a pass that keeps everything when the flag says unsynchronized keeps everything in exactly the state the tool cannot otherwise see.
  This is the state the gate read asked about,
  and the flag does answer it.
- **The first pass after a reboot:**
  the flag reads unsynchronized from before any program can run (states A,
  D and E),
  and stays so until a time service syncs (15.1 s into state A's boot) or forever (states D and E).
  So the same reading protects this state too,
  at the cost of keeping everything for the first seconds of every boot even when the boot clock is right.
- **A machine with no state folder:**
  the same reading holds,
  and it is the only signal such a machine has,
  since no record can be kept there.

Where the flag is silent,
measured:

- it says nothing about a time service that has stopped:
  state C's 20 readings read synchronized with no service running,
  and the kernel's own `time_maxerror` does not reach its ceiling for 8 h 53 min.
  A pass on such a machine reads "synchronized" for hours after the service died.
- it says nothing about how wrong the clock is,
  only that nobody has vouched for it:
  state D's clock was five days off and state G's 29 s off,
  and both read the same bit.
- it reads "not synchronized" for a clock a person has just put right by hand (state H),
  so a pass that keeps everything when the flag says unsynchronized would keep everything on a machine whose clock is right,
  until a time service next syncs.
  In state B's shape,
  with `makestep` spent and the service slewing,
  that is weeks.

Where the flag would be wrong,
and was not measured here:
a time service that is itself told a wrong time clears the flag as readily as one that is told the right one.
That is the case the crate's own page names as the one that matters,
and it is the one case this page cannot speak to.

## What this page does not decide

Whether a pass keeps everything when the flag reads unsynchronized,
whether it reads the flag at all,
and what a machine with no time service should do,
are design questions for the project.
This page measures what the flag reads and how long each state lasts.

The owner has since answered the question these states raise:
on 2026-12-01 they became stated limits of the bar for turning the cleanup service on,
with the mount-point state and in the same way,
by the answer recorded in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "One answer of 2026-12-01T09:11:48-05:00".
That answer says closing the states later,
if a measurement shows a way,
stays open and would narrow it and not undo it,
and this page is the measurement it names.
