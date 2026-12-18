// The shapes shared by the watcher, its readers and the command that answers "anything so far?".

import type {
  SCREEN_COUNTED,
  URGENCY_CRITICAL,
  URGENCY_NORMAL,
} from './constants.ts';
import type { Found, } from './found.ts';

/**
 A command the unit may name but that the watcher must not assume: a root-only source it can be handed.
 */
export type OptionalCommands = {
  /**
   Command that prints the kernel's ring buffer, for a machine whose `dmesg_restrict` is 0 or whose unit
   runs with `CAP_SYSLOG`. Unset by default: this account cannot read that buffer.
   */
  readonly kernelBuffer?: readonly string[];
  /**
   Command that prints a drive's own error log. Unset by default: it needs root.
   */
  readonly driveErrorLog?: readonly string[];
  /**
   Command that prints the pool's error counters. Unset by default: the watcher reads only the pool's
   health line, and deeper per-vdev counters go through this optional command.
   */
  readonly poolErrorCounters?: readonly string[];
};

/**
 The sources whose reader is a command the unit may name, unset by default because each needs root.
 */
export type OptionalSourceId = 'kernel-buffer' | 'drive-error-log' | 'zfs-pool-errors';

/**
 What a start's run of one optional command gave: the findings it printed, or why it did not answer.
 */
export type OptionalRead =
  | Readonly<{
    /**
     Whether the command ran to a successful end.
     */
    answered: true;
    /**
     Every finding its output held, in the order the command printed them.
     */
    findings: readonly Finding[];
  }>
    | Readonly<{
      answered: false;
      /**
       Why it did not answer, in the command's own words where it has any.
       */
      why: string;
    }>;

/**
 What a start's run of each optional command gave, keyed by the source it feeds.
 A source whose entry is the absence had no command named for it, which is a different fact from a command
 that ran and failed.
 */
export type OptionalReads = Readonly<Record<OptionalSourceId, Found<OptionalRead>>>;

/**
 Every path and command the watcher uses, resolved from the environment at each start.
 */
export type Paths = {
  /**
   The kernel's interrupt table.
   */
  readonly interrupts: string;
  /**
   The machine-check sysfs root.
   */
  readonly machineCheckRoot: string;
  /**
   The PCI devices root, for the AER counters.
   */
  readonly pciRoot: string;
  /**
   The Btrfs sysfs root, where every filesystem publishes each device's `error_stats`.
   */
  readonly btrfsRoot: string;
  /**
   The command run at every counter pass that prints each pool's health line.
   */
  readonly zpoolStatus: readonly string[];
  /**
   The EDAC memory-controller root, empty on this machine.
   */
  readonly edacRoot: string;
  /**
   The ACPI tables root, where BERT and ERST would be.
   */
  readonly acpiTablesRoot: string;
  /**
   The boot id file.
   */
  readonly bootId: string;
  /**
   `/proc/stat`, for the boot time.
   */
  readonly stat: string;
  /**
   `/proc/uptime`, for the seconds since boot.
   */
  readonly uptime: string;
  /**
   The file that says whether an account may read the kernel's ring buffer.
   */
  readonly dmesgRestrict: string;
  /**
   The folder holding the matches log, the counters log, the state and the heartbeat.
   */
  readonly stateDir: string;
  /**
   The append-only log of classified findings.
   */
  readonly matchesLog: string;
  /**
   The file carrying the boot id and the baselines a restart reuses.
   */
  readonly stateFile: string;
  /**
   The file the next start reads to date the last time this watcher ran.
   */
  readonly heartbeat: string;
  /**
   The journalctl to run.
   */
  readonly journalProgram: string;
  /**
   Commands the unit may name, each unset until it does.
   */
  readonly optional: OptionalCommands;
};

/**
 One journal entry, reduced to the fields the watcher reads.
 */
export type JournalRecord = {
  /**
   Text the producer wrote, without journald's own prefix.
   */
  readonly message: string;
  /**
   Journald's record of where the entry came from: `kernel`, `stdout`, `journal`, `syslog`, `audit`.
   The kernel's own machine-check lines are the only ones a machine check can be read from.
   */
  readonly transport: string;
  /**
   ISO 8601 time journald stamped the entry with.
   */
  readonly at: string;
  /**
   The instant the kernel's own record of this line was stamped, in microseconds on the clock printk counts
   from boot. Only a kernel record carries one: journald copies it from the record's `/dev/kmsg` header.
   A ring-buffer line carries the same number under its `[ seconds.microseconds ]` stamp, which is what makes
   the two sources' copies one line.
   */
  readonly kernelStampUsec?: number;
  /**
   Unit that wrote the entry, when journald knows one.
   */
  readonly unit?: string;
  /**
   Process name, when journald knows one.
   */
  readonly comm?: string;
  /**
   The identifier journald recorded in `SYSLOG_IDENTIFIER`, when it recorded one.
   */
  readonly syslogIdentifier?: string;
  /**
   Process id, when journald knows one.
   */
  readonly pid?: string;
  /**
   Container name or id, when the entry came out of one.
   */
  readonly container?: string;
  /**
   The contents of the pstore file a systemd-pstore entry carried in its `FILE` field, when it had any.
   */
  readonly file?: string;
};

/**
 How much a line says.
 `attested` is the kernel or firmware recording the error itself, `observed` is an effect a faulty CPU
 or memory could cause but another cause explains as well, and `lookalike` is a line that only looks
 like a sign.
 */
export type Verdict = 'attested' | 'observed' | 'lookalike';

/**
 The two urgencies a finding is shown to the owner at.
 */
export type ShownScreen = typeof URGENCY_CRITICAL | typeof URGENCY_NORMAL;

/**
 What a finding does with the owner's screen: shown at an urgency, or counted and shown to nobody.
 A counted finding is still appended to the matches log with its verdict and the reason it was read that
 way; the since-boot answer counts it and prints its line.
 */
export type Screen = ShownScreen | typeof SCREEN_COUNTED;

/**
 What the classifier made of one entry: the verdict, the kind of sign, and why.
 */
export type Classification = {
  /**
   How much the line says.
   */
  readonly verdict: Verdict;
  /**
   Stable name of the kind of sign, used for counts and for the notification title.
   */
  readonly kind: string;
  /**
   Plain sentence a reader can act on: what the line is and why it was read that way.
   */
  readonly reason: string;
};

/**
 One line the watcher counted as a sign, with everything a reader needs to find it again.
 */
export type Finding = {
  /**
   ISO 8601 time the line was stamped with.
   */
  readonly at: string;
  /**
   The line itself, cut to the length the state file allows.
   */
  readonly message: string;
  /**
   The kernel's own stamp of the record, in microseconds since boot, when the source gave one.
   Two sources reading one kernel record carry one value: the journal's `_SOURCE_MONOTONIC_TIMESTAMP` and the
   `[ seconds.microseconds ]` stamp of the ring buffer's line. `findingKey` keys on it, so one record one
   source already recorded is not recorded again by the other.
   */
  readonly kernelStampUsec?: number;
  /**
   Which reader found it: `journal`, `interrupts`, `machine-check-sysfs`, `pool-health`,
   `btrfs-error-stats`, `reset`, or an optional command.
   */
  readonly source: string;
  /**
   Unit that wrote the line, when known.
   */
  readonly unit?: string;
  /**
   Process name, when known.
   */
  readonly comm?: string;
  /**
   Process id, when known.
   */
  readonly pid?: string;
  /**
   Container the line came out of, when known.
   */
  readonly container?: string;
  /**
   What this finding did with the owner's screen when it was written: critical or normal when it was shown
   at that urgency, and `counted` when it was written here and shown to nobody. Absent from a record the
   watcher wrote before it decided this way, which was shown at the urgency its verdict takes.
   */
  readonly screen?: Screen;
  /**
   Why a counted finding was not shown, in words a reader can act on, so the log alone says what the screen
   was spared and for which fact.
   */
  readonly screenWhy?: string;
} & Classification;

/**
 The four interrupt rows that carry machine-check traffic, summed over every CPU.
 */
export type InterruptCounts = {
  /**
   Machine check exceptions.
   */
  readonly MCE: number;
  /**
   Machine check polls, which the kernel raises on its polling timer whether or not an error was found.
   */
  readonly MCP: number;
  /**
   Threshold APIC interrupts, raised when a bank's correctable-error count reaches its limit.
   */
  readonly THR: number;
  /**
   Deferred error APIC interrupts.
   */
  readonly DFR: number;
};

/**
 What one machine-check sysfs folder says about corrected errors.
 */
export type MachineCheckState = {
  /**
   CPUs whose sysfs folder was read.
   */
  readonly cpus: number;
  /**
   Value of `check_interval` in seconds; zero means the kernel does not poll.
   */
  readonly checkIntervalSeconds: number;
  /**
   Banks whose enable mask is zero, which are not reported at all.
   */
  readonly banksFullyDisabled: readonly string[];
  /**
   Whether `ignore_ce` is set, which stops the polling and CMCI that would report corrected errors.
   */
  readonly ignoreCorrected: boolean;
  /**
   Whether `dont_log_ce` is set, which keeps corrected errors out of the log and out of the counter's reach.
   */
  readonly dontLogCorrected: boolean;
  /**
   Whether `print_all` is set, which prints every machine check to the console as well as the log.
   */
  readonly printAll: boolean;
};

/**
 One counter file's value, and where it was read.
 */
export type CounterReading = {
  /**
   Name of the counter as the file spells it, e.g. `0000:01:00.0/aer_dev_correctable`.
   */
  readonly name: string;
  /**
   The counter's value.
   */
  readonly value: number;
};

/**
 One source of signs: what reads it, who may, and what this machine offered when the watcher started.
 */
export type SourceReport = {
  /**
   Stable name of the source.
   */
  readonly id: string;
  /**
   What the source reports, in plain words.
   */
  readonly what: string;
  /**
   What reads it.
   */
  readonly reader: string;
  /**
   Who may read it: `account` for the login account, `root` for root alone.
   */
  readonly privilege: 'account' | 'root';
  /**
   What the start found: `read` when a source was read, `failed` when the command the unit named for it did
   not answer, `absent` when this kernel or machine does not have it, `not-given` when nothing was given to
   the start for it, and `not-permitted` or `not-configured` for a refused read or one with nothing to read.
   */
  readonly state: 'read' | 'failed' | 'absent' | 'not-permitted' | 'not-configured' | 'not-given';
  /**
   One sentence naming how to make it readable, or why it cannot be.
   */
  readonly detail: string;
};

/**
 Every counter's value at one moment: the baseline a poll is compared with, and the reading a pass stores.
 */
export type CounterSnapshot = {
  /**
   The four machine-check interrupt rows, summed over every CPU.
   */
  readonly interrupts: InterruptCounts;
  /**
   The rows this kernel does not print, if any.
   */
  readonly interruptRowsAbsent: readonly string[];
  /**
   Every bank block's error counter, named `<cpu>/<unit>/<block>`.
   */
  readonly blockCounters: Readonly<Record<string, number>>;
  /**
   Every PCIe device's corrected-error total and any non-zero field, named
   `<device>/corrected/<field>`.
   */
  readonly aerCounters: Readonly<Record<string, number>>;
  /**
   Every PCIe device's fatal and nonfatal error totals and any non-zero field, named
   `<device>/<fatal|nonfatal>/<field>`.
   */
  readonly aerUncorrectableCounters: Readonly<Record<string, number>>;
  /**
   The switches that decide whether corrected errors are reported.
   */
  readonly machineCheck: MachineCheckState;
  /**
   The last pool health line read, or why the latest attempt could not read it.
   Absent from a snapshot written before the watcher read pool health, which is the same as no reading yet.
   */
  readonly poolHealth?: PoolHealthSnapshot;
  /**
   The last non-zero Btrfs device error lines read, or why the latest attempt could not read them.
   Absent from a snapshot written before the watcher read Btrfs error counts, which is no reading yet.
   */
  readonly btrfsErrorStats?: BtrfsErrorStatsSnapshot;
  /**
   The last successful kernel-buffer read's time, or why the latest attempt could not read it.
   Absent from a snapshot written before the watcher read the buffer at every counter pass.
   */
  readonly kernelBuffer?: KernelBufferSnapshot;
};

/**
 What the watcher remembers about the kernel's ring buffer between counter passes.
 `lastReadAt` stays when an attempt cannot read the command, so a reader can tell a command that worked
 earlier from one that never did, and `unreadable` holds the latest attempt's reason.
 */
export type KernelBufferSnapshot = {
  /**
   The ISO 8601 time of the last pass whose buffer command answered.
   */
  readonly lastReadAt?: string;
  /**
   Why the latest attempt could not read the buffer command, when it could not.
   */
  readonly unreadable?: string;
};

/**
 What the watcher remembers about the pool health line between passes.
 `lastLine` stays when an attempt cannot read the command, so an unreadable pool is never taken as clean
 and the last readable line remains the baseline for the next readable reading.
 */
export type PoolHealthSnapshot = {
  /**
   The last first line `zpool status -x` printed, once it ever answered.
   */
  readonly lastLine?: string;
  /**
   Why the latest attempt could not read the command, when it could not.
   */
  readonly unreadable?: string;
};

/**
 What the watcher remembers about one Btrfs file system's device error counters between passes.
 `lastNonZero` stays when an attempt cannot read that file system, so a refused folder is never taken as clean.
 */
export type BtrfsFileSystemSnapshot = {
  /**
   An opaque short key derived from the kernel's per-file-system folder name, so the identifier itself is
   never written into a finding, a notice, or the state file.
   */
  readonly key: string;
  /**
   The canonical non-zero error lines from the last readable pass of this file system, empty when every
   count was zero.
   */
  readonly lastNonZero?: string;
  /**
   Why the latest attempt could not read this file system, when it could not.
   */
  readonly unreadable?: string;
};

/**
 What the watcher remembers about every Btrfs file system's device error counters between passes.
 Each file system has its own snapshot, so one that cannot be read never hides another's reading.
 */
export type BtrfsErrorStatsSnapshot = {
  /**
   Why the latest attempt could not list the Btrfs sysfs root, when it could not.
   A failure inside one file system is carried by that file system's snapshot instead.
   */
  readonly unreadable?: string;
  /**
   One snapshot per file system found under the root, keyed by the opaque key.
   */
  readonly fileSystems?: readonly BtrfsFileSystemSnapshot[];
};

/**
 The file the watcher keeps between passes, so a restart neither loses its place nor repeats a finding.
 */
export type WatchState = {
  /**
   Boot the state belongs to.
   */
  readonly bootId: string;
  /**
   Unix seconds the kernel booted, so a start can tell how much of the boot it did not see.
   */
  readonly bootTimeSeconds: number;
  /**
   ISO 8601 time the first pass wrote the state.
   */
  readonly startedAt: string;
  /**
   Every counter at boot, the baseline every later poll is compared with.
   */
  readonly bootCounters: CounterSnapshot;
  /**
   Every counter at the last pass, so a restart compares with what it last saw rather than with boot.
   */
  readonly lastCounters?: CounterSnapshot;
  /**
   Lines that only looked like signs, counted per reason.
   */
  readonly lookalikes: Readonly<Record<string, number>>;
  /**
   What each source of signs was when the watcher started.
   */
  readonly sources: readonly SourceReport[];
  /**
   What this start could say about the boot before it.
   */
  readonly resetVerdict: string;
  /**
   The sentence the reset conclusion logged.
   */
  readonly resetDetail: string;
};
