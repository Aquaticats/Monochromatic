# Sources of a CPU or memory error sign on this machine

Every source a machine can use to tell its owner about a CPU or memory error,
what reads it,
who may read it,
and what this machine offered on 2026-11-29.
The watcher in this package reads what an account may read and names the rest at every start.

## How this was gathered

- Kernel documentation and source were fetched on 2026-11-29,
  never recalled:
  `https://docs.kernel.org/arch/x86/x86_64/machinecheck.html`;
  `https://elixir.bootlin.com/linux/latest/source/Documentation/ABI/testing/sysfs-mce`;
  `https://elixir.bootlin.com/linux/latest/source/arch/x86/kernel/irq.c`;
  `https://www.kernel.org/doc/Documentation/ABI/testing/sysfs-bus-pci-devices-aer_stats`;
  `https://elixir.bootlin.com/linux/latest/source/Documentation/mm/hwpoison.rst`;
  `https://elixir.bootlin.com/linux/latest/source/Documentation/ABI/testing/pstore`;
  `https://elixir.bootlin.com/linux/latest/source/kernel/time/clocksource.c`;
  `https://elixir.bootlin.com/linux/latest/source/kernel/watchdog.c`;
  `https://elixir.bootlin.com/linux/latest/source/arch/x86/kernel/cpu/mce/core.c`;
  `https://elixir.bootlin.com/linux/latest/source/drivers/pci/pcie/aer.c`;
  `https://www.freedesktop.org/software/systemd/man/latest/systemctl.html`.
- `man systemd-pstore` and `man pstore.conf` from systemd 262.2 on this machine,
  plus systemd v262's `src/pstore/pstore.c` (`move_file` at lines 113 to 129),
  and `src/libsystemd/sd-journal/journal-send.c` (`sd_journal_sendv` at lines 276 to 283),
  were read on 2026-12-18 for what systemd-pstore writes to the journal and under which identifier and fields.
- Kernel source pages were read as their rendered text,
  so a format string quoted below is the string the page showed.
  `git.kernel.org` and some Elixir pages answer a bot challenge instead of the file;
  where a page could not be read,
  the entry below says so.
- Every machine fact below comes from a command named beside it,
  run on this machine as an account,
  never as root.
  The running kernel is `7.3.6-3-cachyos` on an AMD Ryzen 9 7950X with 32 threads.

## What reports a machine check

### The decoded record in the kernel log

`__print_mce` in `arch/x86/kernel/cpu/mce/core.c` prints,
at emergency level:

```text
pr_emerg(HW_ERR "CPU %d: Machine Check%s: %Lx Bank %d: %016Lx\n",
         m->extcpu, (m->mcgstatus & MCG_STATUS_MCIP ? " Exception" : ""), m->mcgstatus, m->bank, m->status)
```

with the CPU,
the bank and the status word of the machine check,
and then more lines for `RIP`,
`TSC`,
`ADDR` and `MISC` when the record carries them.
The `[Hardware Error]: ` prefix is the `HW_ERR` macro,
whose own definition was not read in a clean rendering of `arch/x86/include/asm/mce.h`;
the watcher matches `Machine Check` inside a kernel record as well as the prefix,
so a prefix that differs cannot hide the record.
The machine's journal shows the kernel's module prefix on a boot line,
`MCE: In-kernel MCE decoding enabled.`,
which is not an error and is counted as a lookalike.

Reader:
`journalctl --system`,
which reaches the kernel's records through journald.
Account,
and this machine allows it:
`journalctl --system --boot=0` answers (2529 records on 2026-11-29).

### The interrupt rows

`irq_stat_info` in `arch/x86/kernel/irq.c` labels the four rows this watcher reads:

- `MCE`:
  `Machine check exceptions`,
  the CPU raising the exception vector,
  the strongest sign the machine can show;
- `MCP`:
  `Machine check polls`,
  the kernel's own polling timer,
  which rises while the machine is healthy;
- `THR`:
  `Threshold APIC interrupts`,
  raised when a bank's corrected-error count reaches its limit;
- `DFR`:
  `Deferred Error APIC interrupts`,
  which AMD raises for an error a core reports later.

Measured on this machine on 2026-11-29 with `grep -n "MCE\|MCP\|THR\|DFR" /proc/interrupts`:
`THR` 0 on all 32 CPUs,
`DFR` 0,
`MCE` 0,
`MCP` 17 per CPU (544 summed,
one poll each so far this boot).
The same file also prints `NMI`,
`TRM`,
`PIN`,
`NPI`,
`PIW` and `VPMI`,
which this watcher does not read.

Reader:
a read of `/proc/interrupts`.
Account,
and present.

### The machine-check sysfs tree

`Documentation/arch/x86/x86_64/machinecheck` describes the per-CPU folders under `/sys/devices/system/machinecheck/`,
the `check_interval` switch that decides how often a CPU polls its banks,
`ignore_ce` and `dont_log_ce` for corrected errors,
`print_all` for the full report,
and the `bank<N>` folders whose contents are the MCA banks.
`Documentation/ABI/testing/sysfs-mce` is the ABI file for the same tree.

Measured on this machine:
32 folders,
`machinecheck0` holding `bank0` to `bank28` with `bank4` absent,
`check_interval` reading `300`,
which is hex,
so 768 seconds,
`ignore_ce` 0,
`dont_log_ce` 0,
`print_all` 0,
`cmci_disabled` 0.
The banks this machine reports as fully masked read `ffffffffffffffff`:
`bank0` to `bank3` and `bank5` to `bank28`.

The AMD threshold tree sits beside the banks,
not in the ABI file:
`machinecheck0/umc_0/dram_ecc/` holds `error_count`,
`threshold_limit` 4095 and `interrupt_enable` 1,
and `machinecheck0/load_store/`,
`l2_cache/`,
`l3_cache_0/` and the rest hold their own `error_count`.
A walk of those counters on 2026-11-29 found 228 files,
every one reading 0,
and the since-boot command prints all 228.
The kernel built this in:
`X86_MCE_AMD=y` and `X86_MCE_THRESHOLD=y` in the running kernel's `.config`.

Reader:
a walk of `/sys/devices/system/machinecheck/`.
Account,
and present.

## What reports a boot-time error from the run before

### The firmware error tables

`ACPI_APEI=y` and `GHES=y` in the running kernel's `.config` mean the kernel can read the firmware's error tables.
BERT holds the errors of the previous boot;
ERST is a persistent error log.
The watcher matches the `GHES: `,
`BERT: ` and `ERST: ` record prefixes APEI prints.

Measured on this machine:
`ls /sys/firmware/acpi/tables/` lists 33 tables,
`APIC`,
`DSDT`,
`FACP`,
`SSDT1` to `SSDT15`,
`IVRS`,
`MCFG`,
`TPM2`,
`UEFI`,
`WDDT` and others,
and none of them is BERT,
ERST,
HEST or EINJ.
The folder is `drwxr-xr-x root`,
so an account can list it,
and there is nothing to read as root either:
this board publishes no firmware error record.

Reader:
the ACPI tables folder,
then the journal for the records the kernel decodes from them.
Account for the listing,
root for the table contents,
and this machine has no table worth the root read.

### pstore

`Documentation/ABI/testing/pstore` documents `/sys/fs/pstore/`,
whose file names begin `dmesg-` for a saved console log and `mce-` for architecture data from a fatal hardware error,
and says the kernel saves them across a reboot and expects userspace to remove them after reading.

Measured on 2026-11-29:
`/sys/fs/pstore` is `drwxr-x--- root`,
so an account gets `Permission denied`.
The kernel keeps pstore in RAM only (`PSTORE_RAM=m`,
and `EFI_VARS_PSTORE_DEFAULT_DISABLE=y` stops the EFI variable backend),
so a reset that loses the RAM loses the record with it.

On 2026-12-18 at 14:46 the owner chose to enable `systemd-pstore.service` instead of giving the watcher root,
and the coordinating session enabled it.
At each boot `systemd-pstore` reads `/etc/systemd/pstore.conf` and its drop-ins.
From `pstore.conf(5)` at systemd 262.2:
`Storage=external` (the default) archives each pstore file under `/var/lib/systemd/pstore/`
and logs it to the journal;
`Storage=journal` logs it to the journal alone;
and `Unlink=yes` (the default) removes the pstore file after archiving.
For each file `move_file` in `src/pstore/pstore.c` at systemd v262 (lines 113 to 129) writes a journal record
whose message begins `PStore <filename>`,
followed by ` moved to <path>` for `Storage=external` or by `.` for `Storage=journal`,
and a `FILE=<contents>` field when the file has content.
`sd_journal_sendv` adds `SYSLOG_IDENTIFIER=systemd-pstore`
(from `src/libsystemd/sd-journal/journal-send.c` at lines 276 to 283),
and journald attaches `_SYSTEMD_UNIT=systemd-pstore.service` and `_TRANSPORT=journal`.
An account in the `wheel` group reads the system journal,
so the record is now read there.

Reader:
the system journal's `systemd-pstore.service` records,
at every start and in the live follower.
The watcher reports each as an observed `pstore-record` finding with the message and the `FILE` contents;
it no longer reads `/sys/fs/pstore/`,
and its source inventory names `pstore` as read by this account.

### The previous boot's journal

The kernel's own lines from the boot before are in the journal,
which reaches across reboots.
This is the source the watcher's reset verdict reads:
a boot that ended cleanly ends with `systemd-shutdown[1]:` lines and finally `Journal stopped`.

Measured on this machine on 2026-11-29:
`journalctl --list-boots` shows boot -2 (04:19:19 to 04:45:13),
boot -1 (04:56:24 to 05:18:34) and boot 0 (from 05:19:17).
Boot -1's last four records are `Shutting down.`,
`Syncing filesystems and block devices.`,
`Sending SIGTERM to remaining processes...` and `Journal stopped`.

Reader:
`journalctl --system --boot=-1`.
Account,
and present.

## Lining the journal's kernel lines up with the ring buffer's

The journal keeps a record of a kernel line and the ring buffer still holds it,
so a start reads the same line twice.
The two copies carry one stamp,
which is what makes them one line;
how each is stamped comes from the producer's source,
read on 2026-11-29.

- The kernel stamps a record once:
  `vprintk_store` takes `ts_nsec = local_clock()` before it writes the record (`kernel/printk/printk.c`).
- The buffer's reader gets that number as text:
  `print_time` writes `"[%5lu.%06lu]"` from `ts_nsec`,
  and util-linux's `dmesg` prints the prefix back in its default time format
  (`parse_syslog_timestamp` and `DMESG_TIMEFTM_TIME` in `sys-utils/dmesg.c`).
- journald gets the same number in the record's `/dev/kmsg` header,
  whose third field is the monotonic timestamp in microseconds,
  as `Documentation/ABI/testing/dev-kmsg` says,
  and `dev_kmsg_record` in `src/journal/journald-kmsg.c` stores it as `_SOURCE_MONOTONIC_TIMESTAMP`.
- `btime` in `/proc/stat` is "the time the system booted,
  in seconds since the Unix Epoch" (`proc(5)`).
  So that whole second plus the kernel's stamp names the wall-clock moment the line was printed at.

Measured on this machine on 2026-11-29 for the one stall line,
read out of `journalctl --output=json`:
`_SOURCE_MONOTONIC_TIMESTAMP` is 2550381148,
`__MONOTONIC_TIMESTAMP` 2550371014,
and `__REALTIME_TIMESTAMP` 1795950085715344.
The kernel's own stamp is 2550.381148 seconds after boot;
journald's own monotonic stamp is when journald processed the record,
10 ms later,
so only the source stamp lines a buffer line up with the journal's record.
`btime` is 1795947535,
and that second plus 2550.381148 s is 2026-11-29T11:01:25.381Z,
334 ms before the record's realtime stamp,
because `btime` is whole seconds and journald's realtime stamp is its own receive time.

What this cannot tell apart:
two records of one text stamped in the same microsecond,
and a later boot that stamps a line of that text at the same microsecond of its own uptime.
The key holds the kernel's stamp and the text,
and the stamp counts from the boot,
so the key carries no boot id;
the first case needs one text printed twice inside one microsecond.

## What a memory error without ECC looks like

This machine has no ECC count to read.
Measured:
`/sys/devices/system/edac/mc/` holds `power`,
`subsystem` and `uevent` and no `mc<N>` controller,
so the kernel exposes no corrected or uncorrected count at all;
`EDAC=m` is built,
and no module registered a controller.

`Documentation/mm/hwpoison.rst` describes what the kernel does when it does find a poisoned page:
it declares the page poisoned,
kills the processes using it,
and either panics (`vm.memory_failure_recovery` 0) or sends `SIGBUS`,
early at detection or late when the process touches the page.
The document is Intel-oriented (`MCA recovery`) and says the main target is KVM guests.
None of it starts without a machine check the firmware reported,
which is why the effects below are the whole of what this machine can show.

The effects this watcher reads as evidence or as symptoms:

- a process fault:
  `traps: ... segfault at ...`,
  a general protection fault,
  or a bad instruction,
  all printed by the kernel's fault handlers;
- a kernel `BUG:` or `Oops`,
  and `Bad page state in process ...`,
  printed by the page allocator;
- a compiler's `internal compiler error`,
  which wrong memory produces and compiler bugs do too;
- a filesystem checksum failure:
  `BTRFS error (device ...): csum failed ...` from Btrfs,
  and the ZFS event daemon's fault events,
  which this host does not have running;
- a machine check the memory controller raised,
  which is the only path that would give a memory error a decoded record here.

Measured for the checksum source:
`/var/mnt/encrypted` is Btrfs on `/dev/mapper/crypt_sda`,
and its kernel log lines are in the journal.
`zed` is not running (`zfs-zed.service` exists,
no process),
and `/proc/spl/kstat/zfs/zpcachyos/` is readable by an account.

## What else a wrong CPU or memory setting produces

### PCIe AER

`Documentation/ABI/testing/sysfs-bus-pci-devices-aer_stats` documents `aer_dev_correctable`,
`aer_dev_fatal` and `aer_dev_nonfatal` under every AER-capable device,
each a list of field names with counts and a `TOTAL_ERR_COR`,
`TOTAL_ERR_FATAL` or `TOTAL_ERR_NONFATAL` last.
The same page warns that the counters are what the device saw,
so a link partner may be the one that counted an error.
`drivers/pci/pcie/aer.c` defines `pr_fmt(fmt) "AER: " fmt`,
and `aer_print_source` prints `"%s%s Error message%s from %04x:%02x:%02x.%d"`,
so a real record reads `pcieport 0000:00:01.1: AER: Corrected error message received from 0000:01:00.0`.

Measured on this machine on 2026-11-29:
18 devices publish all three files,
every field and all three totals read 0,
and the journal over three boots holds no `AER` line at all.

Reader:
a read of the three files under every device in `/sys/bus/pci/devices`.
Account,
and present.

### A drive's own error log

The kernel logs block-layer failures and SATA link resets,
which the watcher reads as symptoms.
A drive's private error log and media-error count are the other half,
and `smartctl` needs root to open the device.
Measured:
`smartctl` is installed,
and the two NVMe devices (`nvme0`,
`nvme1`) are not readable by an account for that purpose.

Reader:
an optional command the unit names (`HARDWARE_ERROR_WATCH_DRIVE_ERROR_LOG_COMMAND`).
Root.

### An unclean reset

Covered above:
the heartbeat and the previous boot's tail.
A machine that froze or lost power shows a heartbeat older than the boot's start and a previous boot with no shutdown writer.

### A stall

`kernel/watchdog.c` defines `pr_fmt(fmt) "watchdog: " fmt` and prints `pr_emerg("BUG: soft lockup - CPU#%d stuck for %us! [%s:%d]\n", ...)`,
so the record reads `watchdog: BUG: soft lockup - CPU#N stuck for Ns!`.
`watchdog_handle_remote_timeout` in `kernel/time/clocksource.c` prints `pr_info_once("Watchdog remote CPU %u read timed out\n", ...)`,
which the `clocksource:` module prefix turns into the line this machine has:
`clocksource: Watchdog remote CPU 2 read timed out`,
once per boot,
at 11:01:25 UTC on 2026-11-29.

Reader:
the journal's kernel records.
Account,
and present.

## The inventory the watcher prints at every start

Every source is named in one of the states a start can find it in:
read,
failed when the command the unit named for it did not answer,
not given when nothing was given to the start for it,
absent when this kernel or this machine does not have it,
and refused or empty for the two rare cases.
Only a source nothing was given for is not given;
a command that answered is read,
whatever an account's own privileges would have allowed,
and a command that failed is named with what it printed.

Measured state on this machine on 2026-11-29,
as the since-boot command prints it:

- `journal-kernel`:
  the kernel's own lines.
  Account,
  read.
  The journal is capped at 50 MB,
  and this boot's kernel records begin about twenty seconds after userspace.
- `journal-coredump`:
  systemd-coredump's fatal-signal records.
  Account,
  read,
  always a symptom.
- `interrupts`:
  the four rows above.
  Account,
  read.
- `machine-check-sysfs`:
  228 block counters and the switches.
  Account,
  read.
- `pcie-aer`:
  18 devices,
  corrected and uncorrectable.
  Account,
  read.
- `reset-heartbeat`:
  the heartbeat,
  the boot id and the previous boot's tail.
  Account,
  read.
- `acpi-error-tables`:
  the folder lists 33 tables,
  none of them an error table.
  Account for the listing.
- `edac`:
  absent,
  no controller registered.
- `mcelog-device`:
  absent,
  this kernel is built without `CONFIG_X86_MCELOG_LEGACY`.
- `rasdaemon`:
  absent,
  neither `rasdaemon` nor `mcelog` is installed.
- `pstore`:
  account,
  read from the system journal's `systemd-pstore.service` records,
  after the owner enabled the service on 2026-12-18;
  `/sys/fs/pstore` itself stays root-only and the watcher no longer reads it.
- `kernel-buffer`:
  root only,
  `dmesg_restrict` is 1.
- `drive-error-log`:
  root only,
  `smartctl` needs the device.
- `zfs-pool-errors`:
  root only,
  `libzfs` needs `/dev/zfs`.

## What a naive pattern would have matched on this machine

The comparison runs this machine's journal through the watcher's reader and through the pattern a person would grep for,
side by side.
The program is a scratch script,
not part of the package;
it reads `journalctl --output=json` on standard input and answers with counts and examples.

The pattern,
case-insensitive:

```text
mce|machine check|hardware error|hardware failure|edac|dumped core|segfault|segmentation fault|BUG:|Oops|bad page|memory failure|watchdog|AER
```

This boot's system journal,
2529 records:

```bash
# The three lines the pattern matches in this boot's system journal.
journalctl --system --boot=0 --output=json | node measure-naive.ts
```

- the pattern matched 3 lines:
  `mce: [Hardware Error]: TEST ONLY, the watcher setup checking that it fires; not a real error` from a userspace unit (transport `syslog`),
  the first watcher's own `mce: TEST LINE of the hardware watch ...` (transport `syslog`),
  and `clocksource: Watchdog remote CPU 2 read timed out` (transport `kernel`);
- the watcher recorded no hard evidence and one symptom,
  the clocksource timeout;
- the first watcher's positive control would have fired a critical notification on its own test line.

The user journal since 2026-11-28,
217692 records:

- the pattern matched 57 lines across transports `journal` (41),
  `stdout` (14) and `syslog` (2);
- none was hard evidence:
  six were chrome processes dumping core,
  counted as symptoms;
- three quoted the vocabulary:
  two `mce: ` lines from `syslog`,
  one `stall` line from `stdout`;
- 49 were not signs at all:
  libinput's `client bug: timer button-debounce ... is in the past (-34ms)`,
  a passing suite's `PASS ... policy::policy_forbidden_strings::tests::matches_are_redacted_and_read_from_what_would_be_staged` (`edac` inside `redacted`),
  and `... a_note_given_no_answer_is_tried_again_after_the_loops_pause` (`oops` inside `loops`).

An earlier pass of the same measurement,
before the quoted-command line cut,
also matched two systemd `Started [systemd-run] ...` records:
the first watcher's own command line,
which quotes `machine check`,
`zfs has detected` and `csum failed` at once.
Those are now answered as nothing.

The positive control for the comparison itself:
a pattern matching the single letter `e` matched 2488 of the 2529 records in the same run,
so the reader was reaching the text.
