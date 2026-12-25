// Every number, name and duration the watcher uses, in one place, so a limit is read where it is chosen.

import type { NotificationChannel, } from '@monochromatic-dev/desktop-notification-core/ts';

/**
 How often the interrupt rows and the machine-check sysfs are polled.
 A counter does not depend on what a log kept, so the poll is the pass that still sees an error the
 journal's retention dropped; one minute is short next to the retention of a 50 MB journal on this host.
 */
export const COUNTER_INTERVAL_MS = 60_000;

/**
 How long `zpool status -x` may run before the pass ends it and reports that the pool did not answer.
 Measured on this workstation on 2026-12-15, ten consecutive runs of `zpool status -x` printed
 `all pools are healthy`, exited 0, and took 6, 6, 7, 7, 7, 7, 7, 7, 7, 7 ms (worst 7 ms).
 10 seconds is about 1,400 times that worst measured time: far more than a real pool read needs, and well
 under the 60 second counter interval, so a pool whose I/O is suspended cannot hold a pass past the next one.
 */
export const POOL_COMMAND_DEADLINE_MS = 10_000;

/**
 How long the kernel-buffer command may run at a start or a counter pass before the pass ends it and says
 that the buffer did not answer.
 Measured with the tests' stand-in command on 2026-12-15, ten consecutive runs printing one recorded ring
 line (65 bytes) and exiting 0 took 67.6, 43.1, 53.8, 48.4, 59.4, 46.5, 54.0, 47.4, 58.4 and 41.1 ms
 (worst 67.6 ms). The workstation's real `sudo --non-interactive dmesg --color=never` took 10 to 36 ms in
 the installed watcher's first four reads that day, by the times sudo logs. 10 seconds is well under the
 60 second counter interval, so a buffer command that never returns cannot hold the counter pass past the
 next one.
 */
export const KERNEL_BUFFER_COMMAND_DEADLINE_MS = 10_000;

/**
 How long after a command's deadline its end and its output are waited for, once it has been told to die. A
 command that had already ended hands its answer over in this time, and one that cannot die, or that left
 something holding its output open, is given up when it runs out.
 Measured on this workstation on 2026-12-24 at a load average of 127 to 130, from `SIGKILL` to the child's
 `close` over 100 runs each: `sh` 3.8 ms median and 204.8 ms worst, `node` 7.4 ms median and 190.8 ms worst.
 1 second is about five times the worst of them.
 */
export const COMMAND_DRAIN_AFTER_DEADLINE_MS = 1_000;

/**
 How often the heartbeat file is rewritten.
 The next start reads it to say whether the machine went down without a clean shutdown, so the file
 must be newer than the last thing the watcher did: half a minute bounds the window it cannot explain,
 against a counter interval of a minute.
 */
export const HEARTBEAT_INTERVAL_MS = 30_000;

/**
 How far back the first journal read of a start reaches.
 Two days covers a crash the machine took a day to come back from, and stops a first run on a long
 retention from reading the whole journal.
 */
export const START_LOOKBACK_HOURS = 48;

/**
 Lines one journal read may take.
 journalctl's own default page is smaller; this bound keeps a large burst (a recursive fault, a boot
 storm) from costing the pass more than a few seconds.
 */
export const MAX_LINES_PER_READ = 5_000;

/**
 Characters of a finding kept on the notification body. A notification holds no more of a long finding than
 this; the log keeps the whole line.
 */
export const MAX_NOTIFY_BODY_CHARS = 400;

/**
 Characters of a journal message kept in the matches log.
 The kernel's decoded MCE record is shorter than this; a corrupted line with a megabyte of garbage
 is cut instead of filling the state folder.
 */
export const MAX_KEPT_LINE_CHARS = 4_000;

/**
 Microseconds in a millisecond, which turns journald's microsecond stamp into the milliseconds a date takes.
 */
export const MICROSECONDS_PER_MILLISECOND = 1_000;

/**
 Microseconds in a second, which turns the kernel's own stamp of a buffer line into microseconds since boot.
 */
export const MICROSECONDS_PER_SECOND = 1_000_000;

/**
 The journal field that carries the kernel's own stamp of a record, in microseconds since boot.
 systemd's `dev_kmsg_record` (`src/journal/journald-kmsg.c`) copies it from the record's `/dev/kmsg` header,
 whose third field is the monotonic timestamp in microseconds (`Documentation/ABI/testing/dev-kmsg`).
 It is the same number the kernel prints as a buffer line's `[ seconds.microseconds ]` stamp, so a journal
 record and the ring buffer's copy of one line carry one stamp between them.
 */
export const KERNEL_STAMP_FIELD = '_SOURCE_MONOTONIC_TIMESTAMP';

/**
 Milliseconds in a second, which turns a clock reading into the stamp journald prints.
 */
export const MILLISECONDS_PER_SECOND = 1_000;

/**
 Minutes in an hour, which the start lookback multiplies with seconds and milliseconds.
 */
export const MINUTES_PER_HOUR = 60;

/**
 Milliseconds in an hour, which turns the start lookback's hours into a moment.
 */
export const MILLISECONDS_PER_HOUR: number = MINUTES_PER_HOUR * MINUTES_PER_HOUR
  * MILLISECONDS_PER_SECOND;

/**
 Characters of a finding's line the since-boot answer shows before cutting it.
 */
export const MAX_SHOWN_LINE_CHARS = 200;

/**
 Bytes in a kibibyte, which the command-output cap is counted in.
 */
export const BYTES_PER_KIBIBYTE = 1_024;

/**
 Bytes of a command's output one read keeps, which covers a decoded machine-check record many times over.
 */
export const MAX_COMMAND_OUTPUT_BYTES: number = BYTES_PER_KIBIBYTE * BYTES_PER_KIBIBYTE;

/**
 Journalctl's exit status is not read for its own sake: a follower that ends is restarted, and this
 pause keeps a failing journalctl from starting in a tight loop.
 */
export const FOLLOWER_RESTART_MS = 5_000;

/**
 Exit status the since-boot command returns: 0 when nothing was found, 1 when a finding was recorded.
 */
export const EXIT_FINDINGS = 1;

/**
 A finding that is a record of the error itself.
 */
export const VERDICT_ATTESTED = 'attested';

/**
 A finding that is the effect of an error the machine cannot name.
 */
export const VERDICT_OBSERVED = 'observed';

/**
 A line that only looks like a sign.
 */
export const VERDICT_LOOKALIKE = 'lookalike';

/**
 Fabric name of the state folder under `$XDG_STATE_HOME`.
 */
export const STATE_APP_NAME = 'hardware-error-watch';

/**
 Mode of the state folder and everything the watcher creates in it: the owner's alone.
 An MCE record names addresses and a container's name names the work being done, so neither is world-readable.
 */
export const STATE_DIR_MODE = 0o700;

/**
 File the classified findings are appended to, one JSON object per line.
 */
export const MATCHES_LOG_FILE = 'matches.jsonl';

/**
 File every counter poll that changed something is appended to.
 */
export const COUNTERS_LOG_FILE = 'counters.jsonl';

/**
 File holding the boot id, the wall clock and the journal point of the last pass.
 */
export const STATE_FILE = 'state.json';

/**
 Name every desktop notification of the watcher shows in its header.
 */
export const NOTIFY_TITLE = 'Hardware error watch';

/**
 Channel of hard evidence that the CPU or memory fails, or that the computer reset by itself. The person meets it
 by this title in System Settings, and its notifications pop up.
 */
export const HARDWARE_ERRORS_CHANNEL: NotificationChannel = {
  name: 'monochromatic-hardware-errors',
  title: 'Hardware errors',
  description: 'Evidence that the CPU or memory fails, or that the computer reset by itself',
  icon: 'dialog-error',
  startsWithoutPopUp: false,
};

/**
 Channel of a symptom any bug can cause too. Its notifications go to the history without a pop-up until the
 person switches the pop-up on, which is the owner's answer
 (`doc/decision/plain-notify-send-is-deprecated-everywhere.md`).
 */
export const PROGRAM_CRASHES_CHANNEL: NotificationChannel = {
  name: 'monochromatic-program-crashes',
  title: 'Program crashes',
  description: 'A crash, stall or failed read that an ordinary bug can cause as well as failing hardware',
  icon: 'dialog-warning',
  startsWithoutPopUp: true,
};

/**
 Notifications of one urgency that may wait for the one being posted; a further one is not posted and is said on
 the watcher's log. The most shown findings within any minute of the owner's finding log on 2026-12-25 was 180
 (5,785 findings), so no burst on record loses one while the desktop answers.
 */
export const MAX_WAITING_NOTIFICATIONS = 200;

/**
 Urgency for hard evidence: the desktop keeps a critical notification on screen until it is dismissed.
 */
export const URGENCY_CRITICAL = 'critical';

/**
 Urgency for a symptom: a normal notification goes by itself, and the desktop keeps it in its history.
 */
export const URGENCY_NORMAL = 'normal';

/**
 What a recorded finding did on the owner's screen when it was written and shown to nobody.
 The other two values a record's screen takes are the two urgencies above, which it was shown at.
 */
export const SCREEN_COUNTED = 'counted';

/**
 The kind the classifier gives a process the kernel or systemd-coredump reports ended on a signal.
 The classifier spells the same word in its own rule (`src/classify.ts`), and the controls here build their
 findings through that classifier, so the two spellings cannot drift apart without a test failing.
 */
export const KIND_FATAL_SIGNAL = 'fatal-signal';

/**
 The signals a hardware exception can deliver to a process, with the number x86_64 gives each and what the
 kernel reports with it.

 `signal(7)` names the whole set in its BUGS section: "There are six signals that can be delivered as a
 consequence of a hardware exception: SIGBUS, SIGEMT, SIGFPE, SIGILL, SIGSEGV, and SIGTRAP", and its own
 numbering table leaves SIGEMT out on x86 and ARM, so these five are the set on this machine. Every other
 signal arrives because a program asked for it (`abort(3)` raises SIGABRT) or because something sent it.
 */
export const FAULT_SIGNALS: readonly Readonly<{
  number: number;
  name: string;
  /**
   What the CPU did, in words a reader can act on.
   */
  what: string;
}>[] = [
  {
    number: 4,
    name: 'SIGILL',
    what: 'the CPU met an instruction it cannot run',
  },
  {
    number: 5,
    name: 'SIGTRAP',
    what: 'the CPU met a trap or breakpoint instruction',
  },
  {
    number: 7,
    name: 'SIGBUS',
    what: 'the CPU could not complete a memory access',
  },
  {
    number: 8,
    name: 'SIGFPE',
    what: 'the CPU reported an error in arithmetic',
  },
  {
    number: 11,
    name: 'SIGSEGV',
    what: 'the process used memory the hardware refuses it',
  },
];

/**
 The first user number a subordinate range starts at on this machine: `/etc/subuid` reads
 `user:100000:65536`, which is the range a rootless container's processes are mapped into, so a process of
 the owner's own account and of every system account runs below it, and one inside a rootless container at
 or above it. The measurement of 2026-11-29 found the Git wrapper's gate aborting test processes as user
 100999 inside exactly that range, and the owner's own browser aborting as user 1000 below it.
 */
export const FIRST_SUBORDINATE_UID = 100_000;

/**
 Binary that reads the journal.
 */
export const JOURNALCTL = 'journalctl';

/**
 The kernel's interrupt counter table.
 */
export const INTERRUPTS_FILE = '/proc/interrupts';

/**
 The machine-check sysfs root, one `machinecheck<CPU>` folder per CPU.
 */
export const MACHINE_CHECK_ROOT = '/sys/devices/system/machinecheck';

/**
 The PCI devices sysfs root, one folder per device holding its AER counters.
 */
export const PCI_DEVICES_ROOT = '/sys/bus/pci/devices';

/**
 The Btrfs sysfs root, one folder per mounted filesystem, each carrying every device's error counters
 under `devinfo/<device>/error_stats`.
 */
export const BTRFS_SYSFS_ROOT = '/sys/fs/btrfs';

/**
 The command that reads every pool's health, whose first line says `all pools are healthy` only when no
 pool is degraded, faulted or unavailable.
 */
export const ZPOOL_STATUS_COMMAND: readonly string[] = [
  'zpool',
  'status',
  '-x',
];

/**
 The first line `zpool status -x` prints when every pool is healthy.
 */
export const POOL_HEALTHY_LINE = 'all pools are healthy';

/**
 The ACPI tables the firmware writes error records into: BERT for the previous boot's errors, ERST for a
 persistent error log, HEST for the hardware error sources, EINJ for injection.
 */
export const FIRMWARE_ERROR_TABLES: readonly string[] = [
  'BERT',
  'ERST',
  'HEST',
  'EINJ',
];

/**
 The three files an AER-capable PCIe device publishes under its sysfs folder, each with the word its
 counters are named with: the transfers a link recovered from, and the two kinds of transfer it could not
 deliver.
 */
export const AER_CORRECTED_FILE: Readonly<{
  name: string;
  kind: string;
}> = {
  name: 'aer_dev_correctable',
  kind: 'corrected',
};

/**
 The readings a link could not deliver: the fatal file and the nonfatal one.
 */
export const AER_UNCORRECTABLE_FILES: readonly Readonly<{
  name: string;
  kind: string;
}>[] = [
  {
    name: 'aer_dev_fatal',
    kind: 'fatal',
  },
  {
    name: 'aer_dev_nonfatal',
    kind: 'nonfatal',
  },
];

/**
 The interrupt rows that carry machine-check traffic, with what each counts.
 The labels and their meanings are `irq_stat_info` in `arch/x86/kernel/irq.c` (fetched 2026-11-29).
 */
export const MACHINE_CHECK_INTERRUPTS = [
  [
    'MCE',
    'Machine check exceptions'
  ],
  [
    'MCP',
    'Machine check polls'
  ],
  [
    'THR',
    'Threshold APIC interrupts'
  ],
  [
    'DFR',
    'Deferred Error APIC interrupts'
  ],
] as const;

/**
 Folder name prefix of one CPU's machine-check attributes.
 */
export const MACHINE_CHECK_CPU_PREFIX = 'machinecheck';

/**
 Folder name prefix of one bank's enable mask.
 */
export const MACHINE_CHECK_BANK_PREFIX = 'bank';

/**
 The mask a bank attribute holds when every subevent of that bank is reported.
 `sysfs-mce` gives `bank<Y>` as a 64-bit hex bitmask; a zero bit means that subevent is not reported.
 */
export const BANK_ALL_SUBEVENTS_HEX = 'ffffffffffffffff';

/**
 Base of the decimal counts `/proc/interrupts` prints.
 */
export const DECIMAL_RADIX = 10;

/**
 Base of the numbers `bank<Y>` holds, and of `check_interval`, whose ABI file notes the output is hex.
 */
export const SYSFS_MCE_NUMBER_BASE = 16;

/**
 Seconds the kernel polls corrected errors between passes when `check_interval` is unset.
 */
export const MACHINE_CHECK_DEFAULT_INTERVAL_SECONDS = 0x3_00;

/**
 The boot id file: every start compares it with the one the heartbeat holds.
 */
export const BOOT_ID_FILE = '/proc/sys/kernel/random/boot_id';

/**
 The kernel's boot time in seconds since the epoch, as `/proc/stat` reports it in its `btime` line.
 */
export const PROC_STAT_FILE = '/proc/stat';

/**
 Field name of the boot time line in `/proc/stat`.
 */
export const BTIME_FIELD = 'btime';

/**
 The unit systemd-pstore.service runs as, which journald records in `_SYSTEMD_UNIT` on every pstore record
 it writes.
 */
export const SYSTEMD_PSTORE_UNIT = 'systemd-pstore.service';

/**
 The identifier `sd_journal_sendv` gives a systemd-pstore record in `SYSLOG_IDENTIFIER`, from the program's
 own short name (`src/libsystemd/sd-journal/journal-send.c:276-283` at systemd v262).
 */
export const SYSTEMD_PSTORE_IDENTIFIER = 'systemd-pstore';

/**
 The clock file that turns a boot's monotonic seconds into a wall-clock time.
 */
export const UPTIME_FILE = '/proc/uptime';

/**
 Lines of the previous boot's journal read to decide whether it ended cleanly.
 The terminal lines are the last thing systemd writes; anything else means the machine did not run
 them, so it went down without a clean shutdown.
 */
export const SHUTDOWN_TAIL_LINES = 40;

/**
 Text systemd's shutdown path writes as its last record of a boot.
 Written by `systemd-shutdown`, which the journal records as these two lines before `Journal stopped`.
 */
export const CLEAN_SHUTDOWN_MARKERS = [
  'systemd-shutdown[1]:',
  'Journal stopped',
] as const;

/**
 Kind of a finding that says the previous boot's journal tail holds no shutdown marker, so whether it ended
 cleanly could not be judged. It is a symptom and never hard evidence: journald can return a short tail of a
 boot that ended in order.
 */
export const PREVIOUS_BOOT_TAIL_UNJUDGED_KIND = 'previous-boot-tail-without-shutdown-writer';

/**
 Kinds a reset record can carry: the unjudged one this watcher writes now, and the attested one an earlier
 watcher wrote before a shortened tail was known to be possible. `since-boot` rechecks both against the
 previous boot's journal once it shows the clean ending.
 */
export const RESET_TAIL_FINDING_KINDS: readonly string[] = [
  PREVIOUS_BOOT_TAIL_UNJUDGED_KIND,
  'reset-without-clean-shutdown',
];
