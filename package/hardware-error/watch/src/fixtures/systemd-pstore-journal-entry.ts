// One systemd-pstore journal entry, shaped as journalctl --output=json prints it.
//
// systemd-pstore builds the message `PStore <filename>` followed by ` moved to <path>` for the default
// Storage=external, or by `.` for Storage=journal, and adds a `FILE=<contents>` field when the pstore file
// has any content (`move_file`, src/pstore/pstore.c:113-129 at systemd v262). `sd_journal_sendv` adds
// `SYSLOG_IDENTIFIER=<program_invocation_short_name>` (`src/libsystemd/sd-journal/journal-send.c:276-283` at
// v262), which is `systemd-pstore`, and journald attaches `_SYSTEMD_UNIT=systemd-pstore.service`,
// `_COMM=systemd-pstore`, `_PID`, `_UID`, `_GID` and `_TRANSPORT=journal` to a record a service sends.
//
// A stand-in: this machine has had no pstore record since systemd-pstore was enabled on 2026-12-18, so its
// payload is made up and built in the producer's shape rather than captured from this journal. The boot id
// and process numbers are made up too.

/**
 The journal entry object journalctl --output=json prints for one systemd-pstore record.
 */
export const SYSTEMD_PSTORE_JOURNAL_ENTRY: Readonly<Record<string, string>> = {
  __REALTIME_TIMESTAMP: '1797721560000000',
  __MONOTONIC_TIMESTAMP: '1250000000',
  _BOOT_ID: '0b0b0b0b-1c1c-4d2d-8e3e-4f4f4f4f4f4f',
  _TRANSPORT: 'journal',
  _SYSTEMD_UNIT: 'systemd-pstore.service',
  _SYSTEMD_INVOCATION_ID: '11111111111111111111111111111111',
  _COMM: 'systemd-pstore',
  _EXE: '/usr/lib/systemd/systemd-pstore',
  _PID: '812',
  _UID: '0',
  _GID: '0',
  SYSLOG_IDENTIFIER: 'systemd-pstore',
  PRIORITY: '6',
  MESSAGE: 'PStore dmesg-erst-1797721500 moved to /var/lib/systemd/pstore/1797721500/dmesg-erst-1797721500',
  FILE: 'Kernel panic - not syncing: Fatal machine check\n',
} as const;

/**
 The same entry as one line of journalctl --output=json.
 */
export const SYSTEMD_PSTORE_JOURNAL_LINE: string = JSON.stringify(SYSTEMD_PSTORE_JOURNAL_ENTRY,);
