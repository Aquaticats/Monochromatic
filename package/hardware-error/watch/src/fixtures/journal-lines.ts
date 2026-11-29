// Journal entries the tests feed the classifier, as records rather than as text, so each states where
// journald received it.
//
// Every line here was either captured from this machine's journal on 2026-11-29 (the capture is named in
// the case that uses it) or written the way the kernel source named in `src/classify.ts` writes it, which
// the case's name says. A stand-in is marked as one where it is defined.

import type { JournalRecord, } from '../types.ts';

/**
 The boot-info line the running kernel printed, captured from this machine's journal on 2026-11-29.
 It holds the letters `MCE` and no record at all, which is why the classifier's vocabulary rule counts it as
 a lookalike instead of alerting on it.
 */
export const BOOT_INFO_MCE_DECODING: JournalRecord = {
  message: 'MCE: In-kernel MCE decoding enabled.',
  transport: 'kernel',
  at: '2026-11-29T05:19:33-05:00',
};

/**
 The line the first watcher's own positive control wrote, captured from this machine's journal at
 2026-11-29T05:28:58-05:00: a userspace unit printing the kernel's prefix to see whether a pattern fires.
 */
export const USERS_HANDS_MACHINE_CHECK_CLAIM: JournalRecord = {
  message: 'mce: [Hardware Error]: TEST ONLY, the watcher setup checking that it fires; not a real error',
  transport: 'stdout',
  at: '2026-11-29T05:28:58-05:00',
  unit: 'hardware-error-watch-positive-control.service',
};

/**
 A test name from a passing suite, captured from this machine's user journal. The naive pattern the first
 watcher runs matched this line twice by substring: `oops` inside `loops`, and `edac` inside `redacted`.
 */
export const TEST_NAME_HOLDING_FALSE_POSITIVES: JournalRecord = {
  message: '        PASS [   0.010s] ( 5176/12787) monochromatic-git-policy-cli policy::policy_forbidden_strings::tests::matches_are_redacted_and_read_from_what_would_be_staged',
  transport: 'journal',
  at: '2026-11-29T05:40:44-05:00',
  unit: 'gpc-gate-native-SYbzpa-suite.service',
};

/**
 The other captured test name, whose `loops` holds `oops`, with what the naive pattern's `oops` alternative
 matched.
 */
export const TEST_NAME_HOLDING_OOPS: JournalRecord = {
  message: '        PASS [   0.010s] ( 6854/12787) monochromatic-git-policy-cli service::service_server_work_loop_awaiting::tests::a_note_given_no_answer_is_tried_again_after_the_loops_pause',
  transport: 'journal',
  at: '2026-11-29T05:40:44-05:00',
  unit: 'gpc-gate-native-SYbzpa-suite.service',
};

/**
 systemd-coredump's record of a process that died on SIGABRT, captured from this machine's system journal
 at 2026-11-29T05:41:48-05:00: a test container's git-policy binary of user 100999.
 */
export const CONTAINER_ABORT_RECORD: JournalRecord = {
  message: 'Process 217359 (git_policy_cli-) of user 100999 terminated abnormally with signal 6/ABRT, processing...',
  transport: 'journal',
  at: '2026-11-29T05:41:48-05:00',
  unit: 'systemd-coredump@4235-318192-1626976_114808864-0.service',
  comm: 'systemd-coredum',
};

/**
 The companion line systemd-coredump writes beside that record, captured from the same minute.
 */
export const CONTAINER_ABORT_COMPANION: JournalRecord = {
  message: 'Resource limits disable core dumping for process 217359 (git_policy_cli-).',
  transport: 'journal',
  at: '2026-11-29T05:41:48-05:00',
  comm: 'systemd-coredum',
};

/**
 A decoded machine check, written the way `print_mce` in arch/x86/kernel/cpu/mce/core.c writes it. A
 stand-in: this machine has no such capture, because it has had no machine check.
 */
export const DECODED_MACHINE_CHECK: JournalRecord = {
  message: 'mce: [Hardware Error]: CPU 3: Machine Check: 0 Bank 13: be00000000000000',
  transport: 'kernel',
  at: '2026-11-29T06:00:00-05:00',
};

/**
 A corrected-error line, written the way `print_mce` writes the hardware-error prefix for a corrected error.
 A stand-in: this machine has no such capture.
 */
export const CORRECTED_MACHINE_CHECK: JournalRecord = {
  message: 'mce: [Hardware Error]: Corrected error, no action required.',
  transport: 'kernel',
  at: '2026-11-29T06:00:01-05:00',
};

/**
 A memory-failure line, written the way mm/memory-failure.c writes it. A stand-in: this machine has no
 such capture.
 */
export const MEMORY_FAILURE_LINE: JournalRecord = {
  message: 'Memory failure: 0x1f4a3e000: recovery action for dirty LRU page: Recovered',
  transport: 'kernel',
  at: '2026-11-29T06:00:02-05:00',
};

/**
 A bad-page line, written the way the page allocator writes it. A stand-in: this machine has no such
 capture.
 */
export const BAD_PAGE_LINE: JournalRecord = {
  message: 'Bad page state in process node  pfn:1f4a3e',
  transport: 'kernel',
  at: '2026-11-29T06:00:03-05:00',
};

/**
 A Btrfs checksum line, written the way fs/btrfs/bio.c reports a failed checksum. A stand-in: this
 machine's Btrfs file system has caught none.
 */
export const BTRFS_CHECKSUM_LINE: JournalRecord = {
  message: 'BTRFS error (device dm-2): csum failed root 5 ino 42 off 4096 csum 0x9f expected csum 0x00',
  transport: 'kernel',
  at: '2026-11-29T06:00:04-05:00',
};

/**
 A Btrfs line that is not about wrong data: the disk is full. Written the way fs/btrfs/space-info.c writes
 it, as a stand-in.
 */
export const BTRFS_SPACE_LINE: JournalRecord = {
  message: 'BTRFS warning (device dm-2): space_info DATA38 has 0 free, is full',
  transport: 'kernel',
  at: '2026-11-29T06:00:05-05:00',
};

/**
 A segfault line, written the way `show_signal_msg` in arch/x86/mm/fault.c writes it. A stand-in: the
 retained journal of this machine holds none.
 */
export const SEGFAULT_LINE: JournalRecord = {
  message: 'traps: node[12345] segfault at 0 ip 0000000000000000 sp 00007ffd00000000 error 4 in node[400000+1000]',
  transport: 'kernel',
  at: '2026-11-29T06:00:06-05:00',
};

/**
 The clocksource line this machine's kernel printed, captured from the system journal on 2026-11-29:
 `watchdog_handle_remote_timeout` prints it once per boot when a remote CPU does not answer the
 clocksource watchdog's read in time.
 The two stamps are the record's own, read out of `journalctl --output=json` on 2026-11-29:
 `__REALTIME_TIMESTAMP` 1795950085715344 is the time below, and `_SOURCE_MONOTONIC_TIMESTAMP` 2550381148
 is the kernel's own stamp of the record, in microseconds since boot.
 */
export const CLOCKSOURCE_TIMEOUT_LINE: JournalRecord = {
  message: 'clocksource: Watchdog remote CPU 2 read timed out',
  transport: 'kernel',
  at: '2026-11-29T11:01:25.715Z',
  kernelStampUsec: 2_550_381_148,
};

/**
 The same clocksource line as the kernel's ring buffer prints it, built the way `print_time` in
 `kernel/printk/printk.c` formats the record's own stamp (`"[%5lu.%06lu]"`), from that record's
 `_SOURCE_MONOTONIC_TIMESTAMP` 2550381148: 2550 seconds and 381148 microseconds since boot.
 `dmesg` prints that prefix back unchanged in its default time format, which is why the buffer's line and
 the journal's record of it carry one stamp between them.
 */
export const CLOCKSOURCE_TIMEOUT_BUFFER_LINE = '[ 2550.381148] clocksource: Watchdog remote CPU 2 read timed out';

/**
 The same text as `CLOCKSOURCE_TIMEOUT_BUFFER_LINE` at a later moment, for the control that two lines of one
 text at two times stay two findings. A stand-in: this machine's kernel printed that line once per boot.
 */
export const CLOCKSOURCE_TIMEOUT_REPEATED_BUFFER_LINE = '[ 3000.000001] clocksource: Watchdog remote CPU 2 read timed out';

/**
 systemd's record of the transient unit the first watcher's own grep ran in, captured whole from this
 machine's user journal on 2026-11-29: the command line it quotes holds `machine check`, `zfs has detected`
 and `csum failed`.
 */
export const QUOTED_COMMAND_LINE_RECORD: JournalRecord = {
  message: [
    "Started [systemd-run] /usr/bin/bash -c \"journalctl --system --follow --lines=0 --output=short-iso | grep --line-buffered --ignore-case --extended-regexp \\\"mce: |machine check|hardware error|edac|segfault at|general protection fault|traps: |invalid opcode|illegal instruction|i",
    "nternal compiler error|BUG: |oops|kernel panic|soft lockup|hard lockup|rcu.*stall|watchdog: |dumped core|class=(checksum|data|io)|csum failed|btrfs (error|critical)|zfs has detected\\\" | grep --line-buffered --invert-match --extended-regexp \\\" sudo\\\\[[0-9]+\\\\]: | systemd\\\\[[0-",
    "9]+\\\\]: hardware-error-watch\\\" | while IFS= read -r line; do printf \\\"%s\\\\n\\\" \\\"\\$line\\\" >> /home/user/.local/state/hardware-error-watch/matches.log; notify-send --urgency=critical --app-name=\\\"Hardware error watch\\\" \\\"Possible CPU or memory error\\\" \\\"\\${line:0:400}\\\"; done\".",
  ].join('',),
  transport: 'journal',
  at: '2026-11-29T05:28:51.543-05:00',
};

/**
 A PCIe corrected-error line, in the shape `aer_print_source` in drivers/pci/pcie/aer.c writes it
 (`"%s%s Error message%s from %04x:%02x:%02x.%d"` under the driver's `AER: ` prefix). A stand-in: this
 machine has logged none.
 */
export const PCIE_CORRECTED_LINE: JournalRecord = {
  message: 'pcieport 0000:00:01.1: AER: Corrected error message received from 0000:01:00.0',
  transport: 'kernel',
  at: '2026-11-29T06:00:07-05:00',
};
