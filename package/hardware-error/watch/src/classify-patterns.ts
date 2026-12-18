// Every regular expression the watcher uses, in one file, so each scoped disable carries its rationale
// once.
//
// Why a regular expression is right here, for every pattern below: a pattern reads one line of a kernel
// log or one field of a sysfs file, never a whole file and never across lines. Each opens with a fixed
// prefix or an anchor, none nests one quantifier inside another, and each is matched against one line at
// a time, so a line is scanned a bounded number of times and a corrupted line cannot make the scan
// superlinear. A parser for the kernel's printk dialects would have to know more formats than the six the
// watcher reads, and a string scan for `mce: [Hardware Error]` in three places is the same code written
// worse.
//
// The kernel wordings these encode are collected from the sources each pattern's rule names in
// `src/classify.ts`; the specimens the tests feed them are in `src/fixtures/`.

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed literal text with two escaped brackets, one anchored scan of one line, no quantifier at all. */
/**
 The kernel's hardware-error prefix, `HW_ERR` in arch/x86/kernel/cpu/mce/core.c.
 */
export const MACHINE_CHECK_PREFIX: RegExp = /mce: \[Hardware Error\]/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Anchored at the line start with one bounded digit run and fixed text, one scan of one line. */
/**
 The opening line of a decoded machine check record.
 */
export const DECODED_MACHINE_CHECK: RegExp = /^CPU \d+: Machine Check Exception/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed text, one scan of one line, no quantifier. */
/**
 The line `print_mce` writes after it has logged a record.
 */
export const MACHINE_CHECK_LOGGED: RegExp = /Machine check events logged/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed text inside brackets, written as two escaped brackets, one scan of one line. */
/**
 Any decoder's hardware-error record, not only the machine-check one.
 */
export const HARDWARE_ERROR_RECORD: RegExp = /\[Hardware Error\]/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Anchored at the line start with one optional literal word and a case class, one scan of one line. */
/**
 A kernel panic whose cause is a machine check.
 */
export const MACHINE_CHECK_PANIC: RegExp = /^Kernel panic - not syncing: (?:Fatal )?[Mm]achine [Cc]heck/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed text with a trailing space, one scan of one line, no quantifier. */
/**
 The memory-failure reporter's line.
 */
export const MEMORY_FAILURE: RegExp = /Memory failure: /u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed text, one scan of one line, no quantifier. */
/**
 The page allocator's line about a page in an impossible state.
 */
export const BAD_PAGE_STATE: RegExp = /Bad page state/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed prefix and one bounded digit run, one scan of one line. */
/**
 An EDAC memory-controller record.
 */
export const EDAC_RECORD: RegExp = /EDAC MC\d+/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Three fixed alternative prefixes, one scan of one line. */
/**
 A firmware error record from APEI.
 */
export const FIRMWARE_RECORD: RegExp = /(?:GHES|BERT|ERST): /u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed text with a three-way alternative severity, one scan of one line. */
/**
 The AER driver's per-error line, with its severity.
 */
export const PCIE_BUS_ERROR: RegExp = /PCIe Bus Error: severity=(?:Corrected|Uncorrected|Fatal)/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed prefix, a three-way alternative severity, fixed suffix, one scan of one line. */
/**
 The AER driver's shorter report line.
 */
export const AER_ERROR: RegExp = /AER: (?:Corrected|Uncorrected|Fatal) error/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed prefix and a three-way alternative word, one scan of one line. */
/**
 The first half of a Btrfs error line; the second half is `BTRFS_FAILURE_WORDS`.
 */
export const BTRFS_ERROR: RegExp = /BTRFS (?:error|critical|warning)/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Four fixed words at most, case-insensitive, one scan of one line. */
/**
 The words that make a Btrfs line evidence of wrong data rather than of a full disk.
 */
export const BTRFS_FAILURE_WORDS: RegExp = /csum|checksum|corrupt|bad tree block/iu;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed text, case-insensitive, one scan of one line. */
/**
 The ZFS event daemon's report line.
 */
export const ZFS_DETECTED: RegExp = /ZFS has detected/iu;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed prefix and a two-way alternative, one scan of one line. */
/**
 The block layer's failed-request line.
 */
export const BLOCK_REQUEST_ERROR: RegExp = /blk_update_request: (?:I\/O error|critical)/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed prefix and bounded digits with a two-way alternative, one scan of one line. */
/**
 A SATA link's failed-command or reset line.
 */
export const ATA_LINK_ERROR: RegExp = /ata\d+(?:\.\d+)?: (?:failed command|hard resetting link)/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed text, one scan of one line, no quantifier. */
/**
 The page-fault reporter's line for a process.
 */
export const SEGFAULT: RegExp = /segfault at /u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed text, one scan of one line, no quantifier. */
/**
 A general-protection fault, in a process or in the kernel.
 */
export const GENERAL_PROTECTION: RegExp = /general protection fault/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Two fixed alternatives, one scan of one line. */
/**
 The CPU's report that it met an instruction it cannot run.
 */
export const BAD_INSTRUCTION: RegExp = /invalid opcode|illegal instruction/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Anchored at the line start with two bounded digit runs, one optional signal number and its name, and fixed text, one scan of one line. */
/**
 systemd-coredump's record of a process that died on a signal, with the user number and, when the record
 says it, the signal that ended the process and the name it spells for that signal.

The groups are what the screen's rule reads: which signal ended the process, and which account it ran
under. The signal number and name stay optional, because the record has a form that names neither, and the
screen shows such a record rather than guess which signal it was.
 */
export const FATAL_SIGNAL: RegExp =
  /^Process \d+ \((?<comm>[^)]*)\) of user (?<uid>\d+) (?:terminated abnormally with signal(?: (?<signal>\d+)\/(?<signalName>[^,\s]+))?|dumped core)/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed text, case-insensitive, one scan of one line. */
/**
 A compiler's report that it gave up on its own internal state.
 */
export const COMPILER_INTERNAL_ERROR: RegExp = /internal compiler error/iu;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Anchored at the line start with a two-way alternative, one scan of one line. */
/**
 A kernel bug or oops report.
 */
export const KERNEL_FAULT: RegExp = /^(?:BUG: |Oops)/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed words with a two-way alternative and one space, one scan of one line. */
/**
 The lockup detector's report.
 */
export const LOCKUP: RegExp = /(?:soft|hard) lockup/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- One fixed prefix, a `.*` with a fixed suffix, case-insensitive, one scan of one line with no nested quantifier. */
/**
 RCU's report of a grace period that never ended.
 */
export const RCU_STALL: RegExp = /rcu.*stall/iu;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed text, one scan of one line, no quantifier. */
/**
 The hard-lockup watchdog's report.
 */
export const WATCHDOG_STALL: RegExp = /watchdog: BUG/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Fixed text, one digit run and fixed text, one scan of one line with no nested quantifier. */
/**
 The clocksource watchdog's report that a remote CPU did not answer its read in time.
 `watchdog_handle_remote_timeout` prints it with `pr_info_once`, so a boot shows it at most once.
 */
export const CLOCKSOURCE_TIMEOUT: RegExp = /clocksource: Watchdog remote CPU \d+ read timed out/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Anchored at the line start, two fixed alternatives and fixed brackets, one scan of one line. */
/**
 systemd's record that a transient unit started or stopped, whose text from there on is the command line
 the caller asked to run: every word in it is quoted, not produced.
 */
export const QUOTED_COMMAND_LINE: RegExp = /^(?:Start|Stop)(?:ed|ing) \[systemd-run\] /u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Anchored at the line start with fixed text, one scan of one line. */
/**
 The prefix systemd-pstore writes at the start of every journal record it makes for a pstore file,
 `MESSAGE=PStore <filename>` (`src/pstore/pstore.c:114-115` at systemd v262).
 */
export const PSTORE_RECORD: RegExp = /^PStore /u;

/* oxlint-disable no-restricted-syntax/no-regex -- Anchored at the line start with fixed text, one scan of one line. */
/**
 A kernel panic that is not a machine check.
 */
export const KERNEL_PANIC: RegExp = /^Kernel panic - not syncing/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Anchored at the line start with fixed text, one scan of one line. */
/**
 The line systemd-coredump writes beside a fatal-signal record.
 */
export const COREDUMP_COMPANION: RegExp = /^Resource limits disable core dumping/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Four fixed words, each word-bounded and case-insensitive, one scan of one line. */
/**
 Machine-check vocabulary in a line that is not a record.
 The word boundaries matter: on this machine the naive unbounded pattern matched `edac` inside `redacted`
 and `oops` inside `loops`, both in passing test names, and neither is a sign of anything.
 */
export const MACHINE_CHECK_VOCABULARY: RegExp = /\bmce\b|\bmachine check\b|\bhardware error\b|\bedac\b/iu;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Four fixed alternatives, each word-bounded, one scan of one line. */
/**
 Crash vocabulary in a line that is not a kernel record.
 The boundaries keep `loops` and `segfaulted` out; the measured false positive on this machine was `loops` in
 a passing test name.
 */
export const CRASH_VOCABULARY: RegExp = /\bsegfault\b|\btraps: |\bBUG: |\boops\b/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Anchored at the line start with one optional sign and a fixed digit class, one scan of one token. */
/**
 A whole token that is a hexadecimal or decimal number, which is what a sysfs file holds.
 */
export const NUMBER_TOKEN: RegExp = /^-?[0-9a-fA-F]+$/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Anchored at the line start, one bounded digit run on each side of a fixed dot, one scan of one line. */
/**
 The stamp the kernel puts at the start of a line it read from its ring buffer: the record's own time, in
 seconds and microseconds since boot, which `print_time` in `kernel/printk/printk.c` writes as
 `"[%5lu.%06lu]"` and util-linux's `dmesg` prints back unchanged in its default time format.
 */
export const KERNEL_BUFFER_STAMP: RegExp = /^\[\s*(?<seconds>\d+)\.(?<microseconds>\d{6})\]\s?/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- Anchored at the token start with one digit run, one scan of one token. */
/**
 A whole token that is a decimal count, which is what one column of `/proc/interrupts` holds.
 */
export const DECIMAL_TOKEN: RegExp = /^\d+$/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- One or more whitespace characters, one scan of one field separator. */
/**
 Runs of whitespace, the field separator of proc and sysfs text.
 */
export const WHITESPACE: RegExp = /\s+/u;
/* oxlint-enable no-restricted-syntax/no-regex */
