// Reads one journal entry and says how much it is worth: a record of a hardware error, the effect one
// could cause, or only a line that looks like one.
//
// The transport journald stamps on every entry is the first cut. A machine check is a kernel report, so
// text that claims a hardware error but did not come out of /dev/kmsg (a build script's output, a test
// fixture, the first watcher's own command line) is not a machine check, however it is spelled. The second
// cut is the wording: the kernel's own prefixes and record forms, each with the source that prints it named
// in its rule. A bare word is never enough, because the words this watcher looks for are ordinary English
// ("loops" holds "oops", and "hardware error" is a phrase any program can print).

import {
  MAX_KEPT_LINE_CHARS,
  SYSTEMD_PSTORE_IDENTIFIER,
  SYSTEMD_PSTORE_UNIT,
} from './constants.ts';
import {
  PSTORE_RECORD,
  QUOTED_COMMAND_LINE,
} from './classify-patterns.ts';
import { RULES, } from './classify-rules.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type {
  Classification,
  JournalRecord,
} from './types.ts';

/**
 The answer for a line that names nothing the watcher reads.
 */
const NOT_A_SIGN: Found<Classification> = NOT_FOUND;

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
  /**
   Whether systemd-pstore.service wrote this record, which journald names by its unit and identifier.
   */
  const fromPstore = (record.unit === SYSTEMD_PSTORE_UNIT)
    || (record.syslogIdentifier === SYSTEMD_PSTORE_IDENTIFIER);
  if (fromPstore && PSTORE_RECORD.test(record.message,)) {
    return found({
      verdict: 'observed',
      kind: 'pstore-record',
      reason: 'systemd-pstore copied a pstore file the kernel kept across a reset into the journal and cleared pstore; the record is a possible sign of a crash or fatal hardware error, and its contents are shown for a person to read.',
    },);
  }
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
