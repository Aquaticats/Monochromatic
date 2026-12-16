// What a finding does with the owner's screen: is shown at an urgency, or is counted and shown to nobody.
//
// The screen carries what could be a sign of a CPU or memory error. Hard evidence is always shown, and the
// desktop keeps it on screen until it is dismissed. A symptom is shown at normal urgency, which fades, with
// one exception: a process's fatal signal.
//
// A fatal signal is the weakest thing the machine reports and the loudest thing a test suite leaves behind.
// systemd-coredump writes one record per process it is handed, and the record reads the same whether the
// process ended itself, a debugger ended it, or the CPU raised an exception in it. Two facts in that record
// decide which of them it can be, and each is a fact about the line alone:
//
// - which signal ended the process. The kernel delivers SIGILL, SIGTRAP, SIGBUS, SIGFPE and SIGSEGV for a
//   hardware exception (`signal(7)`, BUGS); every other signal arrives because a program asked for it
//   (`abort(3)` raises SIGABRT) or because something sent it.
// - whose account it ran under. This machine maps a rootless container's processes into the subordinate
//   range `/etc/subuid` declares (`user:100000:65536`), and a container's account is where the repository's
//   tests abort processes on purpose.
//
// Neither fact is read as proof, and neither is extended past what it says: a record that names no signal is
// shown, because hiding a sign costs the owner more than one notification. A record that is hidden is not
// dropped, and the reason it was hidden is written beside it in the matches log, where the since-boot
// answer counts it.

import {
  FAULT_SIGNALS,
  FIRST_SUBORDINATE_UID,
  KIND_FATAL_SIGNAL,
  SCREEN_COUNTED,
  URGENCY_CRITICAL,
  URGENCY_NORMAL,
} from './constants.ts';
import { FATAL_SIGNAL, } from './classify-patterns.ts';
import {
  found,
  NOT_FOUND,
  type Found,
} from './found.ts';
import type {
  Finding,
  Screen,
  ShownScreen,
} from './types.ts';

/**
 What one finding does with the screen, and the sentence saying why.
 */
export type ScreenDecision = Readonly<{
  /**
   The urgency the finding is shown at, or `counted` when it is shown to nobody.
   */
  readonly screen: Screen;
  /**
   Why this finding is shown, or why it is counted and shown to nobody.
   */
  readonly why: string;
}>;

/**
 The signals a hardware exception delivers, named the way the sentences below read them.
 */
const FAULT_SIGNAL_NAMES = FAULT_SIGNALS
  .map(function toName(signal,) {
    return `${signal.name} (${String(signal.number,)})`;
  },)
  .join(', ',);

/**
 The two facts one fatal-signal record names about the process it describes.
 */
type FatalSignalFacts = Readonly<{
  /**
   The user number the record names for the process that ended.
   */
  readonly uid: number;
  /**
   The signal that ended the process, when the record says which one.
   */
  readonly signal?: number;
  /**
   The name the record spells for that signal, when it says which one.
   */
  readonly name?: string;
}>;

/**
 Reads the user number and the signal one fatal-signal record names.
 
 A record whose number is too long to read as a count answers the absence, which the caller shows: the
 watcher shows what it cannot read rather than guess that it is harmless.
 
 @param message - the record's line
 
 @returns the two facts, or the absence when the line names them in no form the pattern reads

 @example
 ```ts
 factsIn('Process 1 (node) of user 1000 terminated abnormally with signal 11/SEGV, processing...',).value.uid; // 1000
 ```
 */
function factsIn(message: string,): Found<FatalSignalFacts> {
  /**
   The record's own line, split by the pattern into the fields it names.
   */
  const record = FATAL_SIGNAL.exec(message,);
  if (record === null) return NOT_FOUND;
  /**
   The named fields, which a pattern with groups always fills.
   */
  const fields = record.groups ?? {};
  /**
   The user number the record names.
   */
  const uid = Number(fields.uid,);
  if (!Number.isSafeInteger(uid,)) return NOT_FOUND;
  /**
   The signal's number, when the record names one.
   */
  const signal = fields.signal === undefined ? undefined : Number(fields.signal,);
  return found({
    uid,
    ...(signal === undefined ? {} : { signal }),
    ...(fields.signalName === undefined ? {} : { name: fields.signalName, }),
  },);
}

/**
 What the screen does with a finding, decided from the line itself.
 
 Hard evidence takes a critical notification. A symptom takes a normal one, except a process's fatal signal,
 which is counted and shown to nobody when the record says the signal cannot have come from a hardware
 exception, or that the process ran under an account in this machine's subordinate range.
 
 @param finding - the finding as it would be recorded
 
 @returns the urgency it is shown at, or `counted` with the reason it is not shown

 @example
 ```ts
 screenFor({ verdict: 'observed', kind: 'fatal-signal', ... },).screen; // 'counted' for a container's abort
 ```
 */
export function screenFor(finding: Finding,): ScreenDecision {
  if (finding.verdict === 'attested') {
    return {
      screen: URGENCY_CRITICAL,
      why: 'hard evidence is always shown, and the desktop keeps a critical notification on screen until it is dismissed',
    };
  }
  if (finding.kind !== KIND_FATAL_SIGNAL) {
    return {
      screen: URGENCY_NORMAL,
      why: 'a symptom other than a process\'s fatal signal is shown, and a normal notification fades',
    };
  }
  /**
   The two facts the record's own line names: the user number the process ran under, and the signal that
   ended it when the line says which one.
   */
  const facts = factsIn(finding.message,);
  if (!facts.found) {
    return {
      screen: URGENCY_NORMAL,
      why: 'the record\'s signal and user number are not both in the form this watcher reads, so it is shown rather than risk hiding a signal a hardware exception raised',
    };
  }
  /**
   The user number the process ran under, the signal that ended it when the record names one, and the name
   the record spells for that signal so the reason quotes what a reader can grep for.
   */
  const {
    uid,
    signal,
    name: signalName,
  } = facts.value;
  /**
   The signal a hardware exception delivers, when this one is.
   */
  const fault = FAULT_SIGNALS.find(function isNumber(candidate,) {
    return candidate.number === signal;
  },);
  /**
   Every fact in the record that keeps the screen, each said in words a reader can check against the record.
   */
  const holding: string[] = [];
  if ((signal !== undefined) && (fault === undefined)) {
    holding.push(
      `the record names signal ${String(signal,)}${signalName === undefined ? '' : `/${signalName}`}, which no hardware exception delivers: the kernel delivers ${FAULT_SIGNAL_NAMES} for one (signal(7), BUGS), and every other signal arrives because a program asked for it (abort(3) raises SIGABRT) or because something sent it`,
    );
  }
  if (uid >= FIRST_SUBORDINATE_UID) {
    holding.push(
      `the record names user ${String(uid,)} at or above ${String(FIRST_SUBORDINATE_UID,)}, where this machine's subordinate user range begins (/etc/subuid), so the process ran under a rootless container's account, and a container's account is where this repository's tests abort processes on purpose`,
    );
  }
  if (holding.length > 0) {
    return {
      screen: SCREEN_COUNTED,
      why: holding.join(' and ',),
    };
  }
  return {
    screen: URGENCY_NORMAL,
    why: (fault === undefined)
      ? `the record names no signal, so nothing rules out one a hardware exception delivered, and user ${String(uid,)} is below this machine's subordinate range`
      : `the record names ${fault.name} (${String(fault.number,)}), which ${fault.what}, and user ${String(uid,)} is below this machine's subordinate range`,
  };
}

/**
 What a recorded finding did with the screen, as the log holds it.
 
 A record the watcher wrote before it kept this answer carries none, and was shown at the urgency its
 verdict takes: critical for hard evidence, normal for a symptom. Reading it that way keeps the answer true
 about the past instead of describing records already shown as if they had been counted.
 
 @param finding - the finding as the log holds it
 
 @returns the urgency it was shown at, or `counted`

 @example
 ```ts
 screenOf({ verdict: 'observed', ... },); // 'normal'
 ```
 */
export function screenOf(finding: Finding,): Screen {
  return finding.screen
    ?? (finding.verdict === 'attested' ? URGENCY_CRITICAL : URGENCY_NORMAL);
}

/**
 The urgency a decision shows a finding at, so a caller narrows once.
 
 @param screen - a decision's screen
 
 @returns the urgency, or the absence when the finding is counted and shown to nobody

 @example
 ```ts
 shownAt('normal',).value; // 'normal'
 ```
 */
export function shownAt(screen: Screen,): Found<ShownScreen> {
  return screen === SCREEN_COUNTED ? NOT_FOUND : found(screen,);
}
