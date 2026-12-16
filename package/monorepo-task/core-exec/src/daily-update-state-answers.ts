/**
 Reading one program's answer into the daily update's state: the properties `systemctl --user show` prints for the timer
 and for the service, the microseconds `systemd-analyze timespan` prints, and the one commit `git log` prints for the
 lock.

 No regular expression reads any of it: each answer is scanned with `indexOf`, `startsWith`, `split` and `slice`, so a
 malformed answer fails to parse into an unread reason instead of backtracking over input the check does not control.

 @module
 */

import {
  HOURS_PER_DAY,
  MICROSECONDS_PER_MINUTE,
  MINUTES_PER_HOUR,
  type DelayRead,
  type LastUpdate,
  type ProgramAnswer,
  type ServiceLastRun,
  type TimerAnswer,
  type TimerRead,
  type TimerSchedule,
  type TimerState,
} from './daily-update-state.ts';

//region Constants

/**
 Marker `systemd-analyze timespan` prints the microseconds after.
 */
const MICROSECONDS_MARKER = 'μs: ';

/**
 Property name the calendar schedules are read from.
 */
const CALENDAR_MARKER = 'OnCalendar=';

/**
 Characters that end one `OnCalendar` spec inside the `TimersCalendar` property.
 */
const CALENDAR_SPEC_ENDS = [
  ';',
  '}',
] as const;

/**
 Prefix every whole-unit calendar spec starts with, as systemd normalizes it.
 */
const EVERY_UNIT_PREFIX = '*-*-* ';

/**
 The minutes field systemd prints for a schedule that repeats every hour.
 */
const EVERY_HOUR_FIELD = '*';

/**
 Separator between the fields of a normalized time of day.
 */
const TIME_FIELD_SEPARATOR = ':';

/**
 One day in microseconds, the period of a fixed time of day.
 */
const MICROSECONDS_PER_DAY = HOURS_PER_DAY * MINUTES_PER_HOUR
  * MICROSECONDS_PER_MINUTE;

/**
 One hour in microseconds, the period of a fixed minute of every hour.
 */
const MICROSECONDS_PER_HOUR = MINUTES_PER_HOUR * MICROSECONDS_PER_MINUTE;

/**
 Fields a normalized time of day holds: minutes, hours, seconds.
 */
const TIME_FIELD_COUNT = 3;

//endregion

//region Scanning helpers

/**
 Takes the first non-empty line of a program's standard error, so a sentence stays readable.

 @param text - the program's standard error

 @returns its first non-empty line, trimmed, or the empty string

 @example
 ```ts
 firstLine('\nFailed to connect\n'); // 'Failed to connect'
 ```
 */
export function firstLine(text: string,): string {
  /**
   Every line the program printed, in order.
   */
  const lines = text.split('\n',);
  for (const line of lines) {
    /**
     The line without the spaces a program may pad it with.
     */
    const trimmed = line.trim();
    if (trimmed !== '')
      return trimmed;
  }
  return '';
}

/**
 Tells whether a string is one or more decimal digits and nothing else.

 @param text - the string to test

 @returns true when every character is a digit and there is at least one

 @example
 ```ts
 isAllDigits('7200000000'); // true
 isAllDigits('2h'); // false
 ```
 */
export function isAllDigits(text: string,): boolean {
  if (text === '')
    return false;
  for (const character of text) {
    if ((character < '0') || (character > '9'))
      return false;
  }
  return true;
}

/**
 Reads `Name=Value` lines the way `systemctl show` prints them.

 @param text - the program's standard output

 @returns each property's value, the empty string for a property printed empty
 */
function propertiesOf(text: string,): ReadonlyMap<string, string> {
  /**
   Property values by name, as the answer printed them.
   */
  const properties = new Map<string, string>();
  /**
   Every line of the answer, in order.
   */
  const lines = text.split('\n',);
  for (const line of lines) {
    /**
     Where the property name ends and its value begins.
     */
    const separator = line.indexOf('=',);
    if (separator <= 0)
      continue;
    properties.set(
      line.slice(
        0,
        separator,
      ),
      line.slice(separator + 1,),
    );
  }
  return properties;
}

//endregion

//region The service manager's answer

/**
 Reads what `systemctl --user show` said about the timer unit.

 @param answer - the service manager's answer

 @returns the state its properties add up to, with the calendar and delay text the period comes from

 @example
 ```ts
 timerAnswerFrom({ succeeded: true, stdout: 'LoadState=loaded\nUnitFileState=disabled\n', stderr: '' });
 ```
 */
export function timerAnswerFrom(answer: ProgramAnswer,): TimerAnswer {
  if (!answer.succeeded) {
    return {
      read: {
        kind: 'unread',
        reason: firstLine(answer.stderr,)
          || 'the service manager gave no answer',
      },
      calendar: '',
      delayText: '',
    };
  }
  /**
   The properties the answer printed, by name.
   */
  const properties = propertiesOf(answer.stdout,);
  /**
   Whether the manager has a unit of that name at all.
   */
  const loadState = properties.get('LoadState',)
    ?? '';
  /**
   Whether the unit file is enabled, disabled, static or masked.
   */
  const unitFileState = properties.get('UnitFileState',)
    ?? '';
  /**
   Whether the timer is running, idle or failed, in the manager's own word.
   */
  const activeState = properties.get('ActiveState',)
    ?? '';
  /**
   The state those three properties add up to.
   */
  const state: TimerState = (loadState === 'not-found')
    ? 'not-installed'
    : ((unitFileState === 'enabled')
      ? ((activeState === 'active') ? 'enabled' : 'inactive')
      : 'off');
  /**
   The answer as the sentence reads it.
   */
  const read: TimerRead = {
    kind: 'state',
    state,
    activeState,
    unitFileState,
  };
  return {
    read,
    calendar: properties.get('TimersCalendar',)
      ?? '',
    delayText: properties.get('RandomizedDelayUSec',)
      ?? '',
  };
}

//endregion

//region The service's last run, as the manager reports it

/**
 Reads what `systemctl --user show` said about the service's last run.

 The manager's own failed state is what tells the last run failed: the installed `org.freedesktop.systemd1` manual says
 `Result` "encodes the execution result of the last run" and is useful "if it is in the failed state", so a run in
 progress is not read as a failure from a result word that still describes the run before it.

 @param answer - the service manager's answer about the service

 @returns the last run as the manager recorded it, or why there is none to read

 @example
 ```ts
 serviceRunFrom({
   succeeded: true,
   stdout: 'LoadState=loaded\nActiveState=failed\nResult=exit-code\nExecMainStatus=1\nExecMainExitTimestamp=Sat 2026-11-28 18:02:22 EST\nInvocationID=50ebf7304ee743409a4f43d9a56cd821\n',
   stderr: '',
 });
 ```
 */
export function serviceRunFrom(answer: ProgramAnswer,): ServiceLastRun {
  if (!answer.succeeded) {
    return {
      kind: 'unread',
      reason: firstLine(answer.stderr,)
        || 'the service manager gave no answer',
    };
  }
  /**
   The properties the answer printed, by name.
   */
  const properties = propertiesOf(answer.stdout,);
  if ((properties.get('LoadState',)
    ?? '') === 'not-found') {
    return { kind: 'not-installed', };
  }
  /**
   Whether the unit is running, failed, or neither, in the manager's own word.
   */
  const activeState = properties.get('ActiveState',)
    ?? '';
  /**
   The manager's own word for why the last run ended as it did.
   */
  const result = properties.get('Result',)
    ?? '';
  /**
   The exit code or signal number the manager recorded for the last run's main process, when it recorded one.
   */
  const status = properties.get('ExecMainStatus',)
    ?? '';
  /**
   When the manager detected the last run's main process exit, when it detected one.
   */
  const endedAt = properties.get('ExecMainExitTimestamp',)
    ?? '';
  /**
   The invocation the journal holds that run under.
   */
  const invocation = properties.get('InvocationID',)
    ?? '';
  if (activeState === 'failed') {
    if (result === '') {
      return {
        kind: 'unread',
        reason: 'the service manager printed no result for the last run',
      };
    }
    if (invocation === '') {
      return {
        kind: 'unread',
        reason: 'the service manager printed no invocation for the last run, so the journal of that run cannot be read',
      };
    }
    return {
      kind: 'failed',
      result,
      status,
      endedAt,
      invocation,
    };
  }
  if (endedAt !== '')
    return { kind: 'succeeded', };
  if ((activeState === 'activating') || (activeState === 'active'))
    return { kind: 'in-progress', };
  return { kind: 'never-ran', };
}

//endregion

//region The unit's delay, and the calendar period it adds to

/**
 Reads the microseconds `systemd-analyze timespan` prints for a time span.

 @param text - the program's standard output

 @returns the microseconds it printed, or why it printed none

 @example
 ```ts
 microsecondsOfTimespan('Original: 2h\n      μs: 7200000000\n'); // { kind: 'delay', microseconds: 7200000000 }
 ```
 */
export function microsecondsOfTimespan(text: string,): DelayRead {
  /**
   Every line of the answer, in order.
   */
  const lines = text.split('\n',);
  for (const line of lines) {
    /**
     The line without the spaces systemd pads the number with.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith(MICROSECONDS_MARKER,))
      continue;
    /**
     The digits after the marker.
     */
    const digits = trimmed.slice(MICROSECONDS_MARKER.length,);
    if (!isAllDigits(digits,)) {
      return {
        kind: 'unread',
        reason: `systemd printed a time span this check cannot read: ${trimmed}`,
      };
    }
    return {
      kind: 'delay',
      microseconds: Number(digits,),
    };
  }
  return {
    kind: 'unread',
    reason: 'systemd printed no microseconds for the timer delay',
  };
}

/**
 Finds the first of several characters in a string.

 @param text - the text to scan

 @param characters - the characters to look for

 @returns the earliest index a character stands at, or -1 when none is there
 */
function firstIndexOfAny({
  text,
  characters,
}: {
  readonly text: string;
  readonly characters: readonly string[];
},): number {
  /**
   Where each character stands in the text, or -1 where it is absent.
   */
  const positions = characters.map(function positionOf(character,) {
    return text.indexOf(character,);
  },);
  /**
   The positions that were found.
   */
  const found = positions.filter(function found(position,) {
    return position >= 0;
  },);
  return (found.length === 0) ? -1 : Math.min(...found,);
}

/**
 Reads the calendar schedules out of a `TimersCalendar` property.

 @param calendar - the property value as the manager printed it

 @returns every `OnCalendar` spec it holds, trimmed

 @example
 ```ts
 calendarSpecsOf('{ OnCalendar=*-*-* 00:00:00 ; next_elapse=(null) }'); // ['*-*-* 00:00:00']
 ```
 */
export function calendarSpecsOf(calendar: string,): readonly string[] {
  /**
   Everything after the first marker is one spec and the text that follows it, so the first piece is dropped.
   */
  const [, ...afterMarker] = calendar.split(CALENDAR_MARKER,);
  /**
   One trimmed spec per marker, empty pieces dropped.
   */
  const specs = afterMarker.map(function specOf(piece,) {
    /**
     Where this spec ends inside the property.
     */
    const end = firstIndexOfAny({
      text: piece,
      characters: CALENDAR_SPEC_ENDS,
    },);
    return ((end < 0) ? piece : piece.slice(
      0,
      end,
    )).trim();
  },);
  return specs.filter(function present(spec,) {
    return spec !== '';
  },);
}

/**
 Reads the repeat period of one normalized calendar spec.

 Only the two whole-unit forms systemd normalizes a schedule to are read: a fixed time of day repeats after a day, and a
 fixed minute of every hour repeats after an hour. Anything else is refused rather than guessed, because a period this
 check invented would turn a healthy timer into a false alarm.

 @param spec - one `OnCalendar` spec as systemd normalized it

 @returns the period, or why this check cannot read that form

 @example
 ```ts
 periodOfCalendarSpec('*-*-* 00:00:00'); // { kind: 'period', microseconds: 86400000000 }
 ```
 */
export function periodOfCalendarSpec(spec: string,): TimerSchedule {
  /**
   The refusal every form this check does not read comes back as.
   */
  const unread: TimerSchedule = {
    kind: 'unread',
    reason: `the timer's calendar schedule (${spec}) is not one this check reads as a period`,
  };
  if (!spec.startsWith(EVERY_UNIT_PREFIX,))
    return unread;
  /**
   The time of day the schedule names, with the day fields removed.
   */
  const time = spec.slice(EVERY_UNIT_PREFIX.length,)
    .trim();
  /**
   Its three fields: minutes, hours of the day, seconds.
   */
  const fields = time.split(TIME_FIELD_SEPARATOR,);
  if (fields.length !== TIME_FIELD_COUNT)
    return unread;
  /**
   The minutes field, `*` for every hour.
   */
  const minutes = fields[0]
    ?? '';
  if (minutes === EVERY_HOUR_FIELD) {
    /**
     The seconds field of an hourly schedule.
     */
    const seconds = fields[2]
      ?? '';
    if (isAllDigits(fields[1] ?? '',) && isAllDigits(seconds,)) {
      return {
        kind: 'period',
        microseconds: MICROSECONDS_PER_HOUR,
      };
    }
    return unread;
  }
  if (!fields.every(isAllDigits,)) {
    return unread;
  }
  return {
    kind: 'period',
    microseconds: MICROSECONDS_PER_DAY,
  };
}

/**
 Reads the period the timer's own settings allow between two runs: its calendar period plus `RandomizedDelaySec`.

 @param calendar - `TimersCalendar` as the manager printed it

 @param delay - the unit's randomized delay, converted by systemd

 @returns the allowed period, or why it could not be read

 @example
 ```ts
 periodMicrosecondsFrom({
   calendar: '{ OnCalendar=*-*-* 00:00:00 ; next_elapse=(null) }',
   delay: { kind: 'delay', microseconds: 7_200_000_000 },
 }); // { kind: 'period', microseconds: 93_600_000_000 }
 ```
 */
export function periodMicrosecondsFrom({
  calendar,
  delay,
}: {
  /**
   `TimersCalendar` as the manager printed it.
   */
  readonly calendar: string;
  /**
   The unit's randomized delay, converted by systemd.
   */
  readonly delay: DelayRead;
},): TimerSchedule {
  /**
   Every calendar schedule the property holds.
   */
  const specs = calendarSpecsOf(calendar,);
  if (specs.length === 0) {
    return {
      kind: 'unread',
      reason: 'the timer holds no calendar schedule to read a period from',
    };
  }
  if (specs.length > 1) {
    return {
      kind: 'unread',
      reason: `the timer holds ${String(specs.length,)} calendar schedules, not one period`,
    };
  }
  /**
   The calendar period alone, before the delay is added.
   */
  const period = periodOfCalendarSpec(specs[0]
    ?? '',);
  if (period.kind === 'unread')
    return period;
  if (delay.kind === 'unread')
    return delay;
  return {
    kind: 'period',
    microseconds: period.microseconds + delay.microseconds,
  };
}

//endregion

//region The history's answer

/**
 Reads the history's record of the last daily update of the toolchain lock.

 @param answer - `git log`'s answer for the daily update's subject and the lock file

 @returns the commit and its own time, or why the history gave none

 @example
 ```ts
 lastUpdateFrom({ succeeded: true, stdout: '8b6e9c6a33 2026-11-16T12:05:09-05:00\n', stderr: '' });
 ```
 */
export function lastUpdateFrom(answer: ProgramAnswer,): LastUpdate {
  if (!answer.succeeded) {
    return {
      kind: 'unread',
      reason: firstLine(answer.stderr,)
        || 'the history gave no answer',
    };
  }
  /**
   The one line `git log --max-count=1` printed, without its newline.
   */
  const text = answer.stdout
    .trim();
  if (text === '') {
    return {
      kind: 'unread',
      reason: 'the history holds no commit whose subject is a daily update of the toolchain lock',
    };
  }
  /**
   The object name and the commit's own time, the two fields `--format=%H %cI` prints.
   */
  const [commit, at] = text.split(' ',);
  if ((commit === undefined) || (at === undefined)) {
    return {
      kind: 'unread',
      reason: `the history's answer is not a commit and its time: ${text}`,
    };
  }
  /**
   That time as a clock reading, or NaN when git printed something else.
   */
  const at_ = Date.parse(at,);
  if (Number.isNaN(at_,)) {
    return {
      kind: 'unread',
      reason: `the history's answer is not a commit and its time: ${text}`,
    };
  }
  return {
    kind: 'record',
    commit,
    at: new Date(at_,),
  };
}

//endregion
