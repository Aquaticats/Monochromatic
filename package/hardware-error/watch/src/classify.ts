// Reads one journal entry and says how much it is worth: a record of a hardware error, the effect one
// could cause, or only a line that looks like one.
//
// The transport journald stamps on every entry is the first cut. A machine check is a kernel report, so
// text that claims a hardware error but did not come out of /dev/kmsg (a build script's output, a test
// fixture, the first watcher's own command line) is not a machine check, however it is spelled. The second
// cut is the wording: the kernel's own prefixes and record forms, each with the source that prints it named
// in its rule. A bare word is never enough, because the words this watcher looks for are ordinary English
// ("loops" holds "oops", and "hardware error" is a phrase any program can print).

import { MAX_KEPT_LINE_CHARS, } from './constants.ts';
import {
  AER_ERROR,
  ATA_LINK_ERROR,
  BAD_INSTRUCTION,
  BAD_PAGE_STATE,
  BLOCK_REQUEST_ERROR,
  BTRFS_ERROR,
  BTRFS_FAILURE_WORDS,
  CLOCKSOURCE_TIMEOUT,
  COMPILER_INTERNAL_ERROR,
  COREDUMP_COMPANION,
  CRASH_VOCABULARY,
  DECODED_MACHINE_CHECK,
  EDAC_RECORD,
  FATAL_SIGNAL,
  FIRMWARE_RECORD,
  GENERAL_PROTECTION,
  HARDWARE_ERROR_RECORD,
  KERNEL_FAULT,
  KERNEL_PANIC,
  LOCKUP,
  MACHINE_CHECK_LOGGED,
  MACHINE_CHECK_PANIC,
  MACHINE_CHECK_PREFIX,
  MACHINE_CHECK_VOCABULARY,
  MEMORY_FAILURE,
  PCIE_BUS_ERROR,
  QUOTED_COMMAND_LINE,
  RCU_STALL,
  SEGFAULT,
  WATCHDOG_STALL,
  ZFS_DETECTED,
} from './classify-patterns.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type {
  Classification,
  JournalRecord,
  Verdict,
} from './types.ts';

/**
 The answer for a line that names nothing the watcher reads.
 */
const NOT_A_SIGN: Found<Classification> = NOT_FOUND;

/**
 Which producer a rule is written for.
 `kernel` rules only read journald's kernel transport; `any` rules also read a userspace producer's
 records (systemd-coredump's fatal-signal report, a compiler's internal error).
 */
type Producer = 'kernel' | 'any';

/**
 One way a line can read, and what to say about it.
 */
type Rule = {
  /**
   Text the line must hold.
   */
  readonly pattern: RegExp;
  /**
   Second text the line must also hold, when one pattern alone would be too broad: a filesystem's error
   line is only evidence when it names a checksum or a tree block.
   */
  readonly and?: RegExp;
  /**
   Who may write it.
   */
  readonly from: Producer;
  /**
   How much it says.
   */
  readonly verdict: Verdict;
  /**
   Stable name of the kind of sign.
   */
  readonly kind: string;
  /**
   What the line is, in words a reader can act on.
   */
  readonly reason: string;
};

/**
 Every rule, most specific first.
 */
const RULES: readonly Rule[] = [
  //region Machine check records: the kernel's own hardware-error prefix and decoded form

  {
    pattern: MACHINE_CHECK_PREFIX,
    from: 'kernel',
    verdict: 'attested',
    kind: 'machine-check',
    reason: 'The kernel wrote its hardware-error prefix (`HW_ERR`, which prints `mce: [Hardware Error]: `) for a machine check it decoded.',
  },
  {
    pattern: DECODED_MACHINE_CHECK,
    from: 'kernel',
    verdict: 'attested',
    kind: 'machine-check',
    reason: 'A decoded machine check record: `print_mce` in arch/x86/kernel/cpu/mce/core.c prints `CPU %d: Machine Check Exception: ... Bank %d: ...`.',
  },
  {
    pattern: MACHINE_CHECK_LOGGED,
    from: 'kernel',
    verdict: 'attested',
    kind: 'machine-check',
    reason: 'The kernel logged a machine check record; `print_mce` prints this line after the decoded record.',
  },
  {
    pattern: HARDWARE_ERROR_RECORD,
    from: 'kernel',
    verdict: 'attested',
    kind: 'hardware-error-record',
    reason: 'A hardware-error record from a kernel decoder (AER, APEI or a driver using the same prefix), which is a record of the fault, not a symptom of it.',
  },
  {
    pattern: MACHINE_CHECK_PANIC,
    from: 'kernel',
    verdict: 'attested',
    kind: 'machine-check-panic',
    reason: 'The kernel panicked because of a machine check; the decoded record is in the lines before it and in the next journal read.',
  },

  //endregion Machine check records

  //region Memory the kernel refused to trust, and firmware error records

  {
    pattern: MEMORY_FAILURE,
    from: 'kernel',
    verdict: 'attested',
    kind: 'memory-failure',
    reason: 'mm/memory-failure.c reports a page it could not keep using: the kernel has decided memory returned wrong data.',
  },
  {
    pattern: BAD_PAGE_STATE,
    from: 'kernel',
    verdict: 'attested',
    kind: 'bad-page-state',
    reason: 'The page allocator found a page in a state no correct kernel leaves it in, which wrong memory produces and a kernel bug can too.',
  },
  {
    pattern: EDAC_RECORD,
    from: 'kernel',
    verdict: 'attested',
    kind: 'edac-record',
    reason: 'The EDAC memory-controller driver reported error counts. This machine registers no memory controller, so this line would mean the memory changed.',
  },
  {
    pattern: FIRMWARE_RECORD,
    from: 'kernel',
    verdict: 'attested',
    kind: 'firmware-error-record',
    reason: 'An ACPI firmware error record (APEI) reported a fault the firmware found; it needs a GHES, BERT or ERST table, which this machine does not publish.',
  },

  //endregion Memory and firmware records

  //region Buses and storage

  {
    pattern: PCIE_BUS_ERROR,
    from: 'kernel',
    verdict: 'attested',
    kind: 'pcie-aer-record',
    reason: 'The PCIe advanced error reporting driver reported a link error; corrected errors are the bus recovering, uncorrected and fatal ones are data the bus did not deliver.',
  },
  {
    pattern: AER_ERROR,
    from: 'kernel',
    verdict: 'attested',
    kind: 'pcie-aer-record',
    reason: 'The AER driver reported a corrected, uncorrected or fatal PCIe error.',
  },
  {
    pattern: BTRFS_ERROR,
    and: BTRFS_FAILURE_WORDS,
    from: 'kernel',
    verdict: 'attested',
    kind: 'filesystem-checksum',
    reason: 'Btrfs caught a checksum or tree-block failure: data the disk returned did not match what was written, which a faulty CPU or memory produces and a failing disk does too.',
  },
  {
    pattern: ZFS_DETECTED,
    from: 'any',
    verdict: 'attested',
    kind: 'filesystem-checksum',
    reason: 'The ZFS event daemon reported an event it classifies as a fault; on this host zed is not running, so this line would come from somewhere new.',
  },
  {
    pattern: BLOCK_REQUEST_ERROR,
    from: 'kernel',
    verdict: 'observed',
    kind: 'storage-io-error',
    reason: 'The block layer could not complete a request. A drive, its cable or the controller explains this as well as a wrong clock or a bad memory path does.',
  },
  {
    pattern: ATA_LINK_ERROR,
    from: 'kernel',
    verdict: 'observed',
    kind: 'storage-io-error',
    reason: 'A SATA link failed a command or was reset; the drive or its cable explains this as well as a wrong CPU or memory setting does.',
  },

  //endregion Buses and storage

  //region Faults in a process, and kernel faults that are not machine checks

  {
    pattern: SEGFAULT,
    from: 'kernel',
    verdict: 'observed',
    kind: 'process-fault',
    reason: 'A process took a page fault on an address it could not reach (`show_signal_msg` in arch/x86/mm/fault.c). Wrong memory produces this and so does an ordinary bug.',
  },
  {
    pattern: GENERAL_PROTECTION,
    from: 'kernel',
    verdict: 'observed',
    kind: 'process-fault',
    reason: 'A process or the kernel used an address outside the segments it owns; wrong memory produces this and so does an ordinary bug.',
  },
  {
    pattern: BAD_INSTRUCTION,
    from: 'kernel',
    verdict: 'observed',
    kind: 'process-fault',
    reason: 'The CPU met an instruction it cannot run where the code believed it could; a corrupted instruction stream looks exactly like this.',
  },
  {
    pattern: FATAL_SIGNAL,
    from: 'any',
    verdict: 'observed',
    kind: 'fatal-signal',
    reason: 'systemd-coredump recorded a process ending on a fatal signal. Repository tests abort on purpose, so this is counted, never sent as a critical notification.',
  },
  {
    pattern: COMPILER_INTERNAL_ERROR,
    from: 'any',
    verdict: 'observed',
    kind: 'compiler-internal-error',
    reason: 'A compiler gave up on its own internal state; wrong memory makes compilers do this and so do compiler bugs.',
  },
  {
    pattern: KERNEL_FAULT,
    from: 'kernel',
    verdict: 'observed',
    kind: 'kernel-fault',
    reason: 'The kernel hit a condition it treats as a bug (`report_bug`); memory returning wrong data produces this and so does a kernel bug. `Bad page state` is read above as the stronger sign it is.',
  },
  {
    pattern: LOCKUP,
    from: 'kernel',
    verdict: 'observed',
    kind: 'stall',
    reason: 'The lockup detector found a CPU that stopped making progress; a wrong clock or bad memory stalls a core this way and so does a driver bug.',
  },
  {
    pattern: RCU_STALL,
    from: 'kernel',
    verdict: 'observed',
    kind: 'stall',
    reason: 'RCU found a grace period that never ended, which is a CPU that stopped reporting; a hardware stall looks like this and so does a kernel bug.',
  },
  {
    pattern: WATCHDOG_STALL,
    from: 'kernel',
    verdict: 'observed',
    kind: 'stall',
    reason: 'The hard-lockup watchdog fired: a CPU took no interrupt for its whole window.',
  },
  {
    pattern: CLOCKSOURCE_TIMEOUT,
    from: 'kernel',
    verdict: 'observed',
    kind: 'stall',
    reason: 'A remote CPU did not finish the clocksource watchdog\'s handshake with the boot CPU within its budget, 50 microseconds on a machine with one NUMA node (`kernel/time/clocksource.c`): a core that answered late, which load alone can cause. The kernel logs it at info level, once per boot whatever happens later, and tries again.',
  },
  {
    pattern: KERNEL_PANIC,
    from: 'kernel',
    verdict: 'observed',
    kind: 'kernel-panic',
    reason: 'The kernel panicked for a reason other than a machine check; the lines before it say which, and a panic on this machine is a sign the next start reports as a reset.',
  },

  //endregion Faults

  //region Lines that only look like signs

  {
    pattern: COREDUMP_COMPANION,
    from: 'any',
    verdict: 'lookalike',
    kind: 'coredump-companion',
    reason: 'This line belongs to the same systemd-coredump record as the fatal-signal line above; counting it again would double the count.',
  },
  {
    pattern: MACHINE_CHECK_VOCABULARY,
    from: 'any',
    verdict: 'lookalike',
    kind: 'machine-check-vocabulary',
    reason: 'The line uses machine-check vocabulary without being a record the kernel wrote; a boot-info line, a program\'s own words, or a test fixture reads this way.',
  },
  {
    pattern: CRASH_VOCABULARY,
    from: 'any',
    verdict: 'lookalike',
    kind: 'crash-vocabulary',
    reason: 'The line uses crash vocabulary without being a kernel crash record; a test name or a program\'s own error text reads this way.',
  },

  //endregion Lookalikes
];

/**
 Cuts a message to the length the state file keeps, so a corrupted line cannot fill the disk.
 
 @param message - text as the producer wrote it
 
 @returns the text, or its first `MAX_KEPT_LINE_CHARS` characters

 @example
 ```ts
 keptLine('short',); // 'short'
 ```
 */
export function keptLine(message: string,): string {
  return message.length <= MAX_KEPT_LINE_CHARS ? message : message.slice(
    0,
    MAX_KEPT_LINE_CHARS,
  );
}

/**
 Decides what one journal entry is worth.
 
 Two questions, in order. Can this line be evidence at all, which a kernel-written record alone can be? And
 which of the rules above does its wording hold? A line that holds a kernel record's wording without the
 kernel's transport is counted as a near miss, naming the record it imitates and the transport it arrived
 on, so the count says why the watcher did not act on it.
 
 @param record - the entry, reduced to the fields the watcher reads
 
 @returns the classification, or the absence when the line names nothing the watcher reads

 @example
 ```ts
 classifyRecord({ message: 'mce: [Hardware Error]: x', transport: 'kernel', at: '', },).value.verdict; // 'attested'
 ```
 */
export function classifyRecord(record: JournalRecord,): Found<Classification> {
  // The third cut, before any vocabulary is read: systemd logs the whole command line of every transient
  // unit it starts, and a session that greps the journal for these very words writes one. On this machine
  // two such lines in one day held `machine check`, `zfs has detected` and `csum failed` at once. They are
  // answered as nothing rather than as lookalikes: an agent session starts thousands of transient units a
  // day here, so counting them would bury the lookalikes worth a person's attention.
  if (QUOTED_COMMAND_LINE.test(record.message,)) return NOT_A_SIGN;
  /**
   Rules whose wording this line holds, in rule order.
   */
  const matching = RULES.filter(function holds(rule,) {
    if (!rule.pattern
      .test(record.message,)) return false;
    return (rule.and === undefined)
      || rule.and
        .test(record.message,);
  },);
  if (matching.length === 0) return NOT_A_SIGN;
  /**
   Whether the kernel itself wrote this line, which every hard evidence rule requires.
   */
  const fromKernel = record.transport === 'kernel';
  /**
   The first rule this line may be judged by: a kernel rule needs the kernel's transport.
   */
  const usable = matching.find(function applies(rule,) {
    return (rule.from === 'any') || fromKernel;
  },);
  if ((usable !== undefined) && (usable.verdict !== 'lookalike')) {
    return found({
      verdict: usable.verdict,
      kind: usable.kind,
      reason: usable.reason,
    },);
  }
  /**
   The kernel record this line imitates, when its wording is one.
   */
  const imitated = matching.find(function isKernelRule(rule,) {
    return (rule.from === 'kernel') && (rule.verdict !== 'lookalike');
  },);
  if ((imitated !== undefined) && (!fromKernel)) {
    return found({
      verdict: 'lookalike',
      kind: `${imitated.kind}-from-${record.transport === '' ? 'unknown' : record.transport}`,
      reason: `${imitated.reason} Journald received this one from ${transportName(record.transport,)}, not from the kernel, so it imitates a record it cannot be.`,
    },);
  }
  /**
   The rule whose wording the line nearly met, which says what it looked like.
   */
  const nearMiss = usable ?? matching[0];
  if (nearMiss === undefined) return NOT_A_SIGN;
  return found({
    verdict: 'lookalike',
    kind: nearMiss.kind,
    reason: fromKernel
      ? `${nearMiss.reason} The kernel wrote this line, and it is not a record of an error: it uses the words without reporting a fault.`
      : `${nearMiss.reason} Journald received this one from ${transportName(record.transport,)}, not from the kernel, so it cannot be a record.`,
  },);
}

/**
 Names journald's transport in the sentence a near miss logs.
 
 @param transport - journald's `_TRANSPORT` field, or an empty string when it held none
 
 @returns the transport's name

 @example
 ```ts
 transportName('stdout',); // 'stdout'
 ```
 */
function transportName(transport: string,): string {
  return transport === '' ? 'an unnamed transport' : transport;
}
