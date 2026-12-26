/**
 `--delete-after` on the Mac: launch agents of the signed-in user that name
 `/opt/homebrew/bin/utmctl` itself, so no program or script of ours stands in
 its place and raises a permission question at the screen.

 Two agents are made per machine: one stops it at its whole minute, one deletes
 it one whole minute later. launchd's `StartCalendarInterval` has no seconds
 and no `Year` key (man launchd.plist names Minute, Hour, Day, Weekday and
 Month), so the calendar fields are read from the Mac's own clock and time
 zone, the stop is rounded up to the next whole minute, and the delete follows
 in the next minute. An agent nobody clears fires again a year later; the next
 `mvm list` clears fired agents.

 @module
 */

import { posixQuote, } from './utmctl.ts';
import {
  runOnHost,
  splitWhitespace,
} from '../hosts/index.ts';
import { durationSeconds, } from '../aws/machine-end.ts';
import {
  deleteAgentLabel,
  stopAgentLabel,
  type UtmCalendarTime,
  utmAgentPlist,
  utmDeleteAfterLine,
} from './utm-delete-after-agent.ts';

export type { UtmCalendarTime, } from './utm-delete-after-agent.ts';

//region Constants


/**
 Seconds in one calendar minute. `StartCalendarInterval` has no seconds (only
 Minute, Hour, Day, Weekday and Month), so a time is told only by its whole
 minute; the stop is rounded up to the next whole minute so a create in the
 last second of a minute is not stopped one second after it was made.
 */
const SECONDS_PER_CALENDAR_MINUTE = 60;

/**
 Whole minutes between the stop agent and the delete agent. launchd matches
 only whole minutes, so a gap shorter than one whole minute falls into the same
 minute as the stop and the deletion meets a running machine; one whole minute
 apart keeps stop before delete.
 */
const MINUTES_BETWEEN_STOP_AND_DELETE = 1;

/**
 Seconds in one calendar year. `StartCalendarInterval` has no `Year` key (man
 launchd.plist names Minute, Hour, Day, Weekday and Month), so its fields repeat
 every year and a time further than a year ahead can meet an earlier
 occurrence; a time is refused when it asks for longer than this.
 */
const SECONDS_IN_ONE_CALENDAR_YEAR = durationSeconds('365d',);

/**
 Longest `--delete-after` the calendar can tell apart: one year less the two
 whole minutes rounding the stop and the gap to the delete can add, so a time
 that is refused is never rounded beyond a year.
 */
const LONGEST_DELETE_AFTER_SECONDS = SECONDS_IN_ONE_CALENDAR_YEAR
  - (2 * SECONDS_PER_CALENDAR_MINUTE);

/**
 Milliseconds in one second, turning seconds since 1970 into JavaScript time.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Numbers of fields the Mac's `date` line prints: month, day, hour and minute.
 */
const CALENDAR_FIELD_COUNT = 4;

/**
 Most months in a year, so a damaged `date` answer is refused.
 */
const MONTHS_IN_YEAR = 12;

/**
 Most days in a month, so a damaged `date` answer is refused.
 */
const DAYS_IN_MONTH = 31;

/**
 Hours in a day, the bound for a `date` hour.
 */
const HOURS_IN_DAY = 24;

/**
 Minutes in an hour, the bound for a `date` minute.
 */
const MINUTES_IN_HOUR = 60;

//endregion Constants

//region Dates

/**
 Parses the month, day, hour and minute the Mac's `date` prints for a moment.

 @param text - `date` answer printed with format `+%m %d %H %M`

 @returns the calendar fields launchd reads

 @throws Error when the text is not four calendar numbers

 @example
 ```ts
 parseMacCalendarFields('12 26 08 31\n'); // { Month: 12, Day: 26, Hour: 8, Minute: 31 }
 ```
 */
export function parseMacCalendarFields(text: string,): UtmCalendarTime {
  /**
   Fields printed for month, day, hour and minute.
   */
  const parts = splitWhitespace(text,);
  if (parts.length !== CALENDAR_FIELD_COUNT)
    throw new Error(`the Mac's date printed "${text.trim()}" instead of month, day, hour and minute`,);
  /**
   Text of the four fields in printed order.
   */
  const [monthText, dayText, hourText, minuteText] = parts;
  /**
   Month number the Mac printed.
   */
  const Month = Number(monthText,);
  /**
   Day number the Mac printed.
   */
  const Day = Number(dayText,);
  /**
   Hour number the Mac printed.
   */
  const Hour = Number(hourText,);
  /**
   Minute number the Mac printed.
   */
  const Minute = Number(minuteText,);
  if ((!Number.isInteger(Month,)) || (!Number.isInteger(Day,))
    || (!Number.isInteger(Hour,))
    || (!Number.isInteger(Minute,))
    || (Month < 1)
    || (Month > MONTHS_IN_YEAR)
    || (Day < 1)
    || (Day > DAYS_IN_MONTH)
    || (Hour < 0)
    || (Hour >= HOURS_IN_DAY)
    || (Minute < 0)
    || (Minute >= MINUTES_IN_HOUR)) {
    throw new Error(`the Mac's date printed "${text.trim()}" instead of month, day, hour and minute`,);
  }
  return {
    Day,
    Hour,
    Minute,
    Month,
  };
}

/**
 Computes the Mac's whole-minute stop and delete times for a create.

 @param macNowSeconds - Mac clock seconds since 1970

 @param seconds - delete-after seconds asked for

 @returns stop and delete instants in seconds since 1970

 @example
 ```ts
 utmDeleteTimes({ macNowSeconds: 1_767_552_059, seconds: 60 });
 ```
 */
export function utmDeleteTimes({
  macNowSeconds,
  seconds,
}: {
  readonly macNowSeconds: number;
  readonly seconds: number;
},): {
  readonly deleteAtSeconds: number;
  readonly stopAtSeconds: number;
} {
  /**
   Moment the asked duration reaches, before rounding to a whole minute.
   */
  const wantedStop = macNowSeconds + seconds;
  /**
   Whole minute the stop agent runs at or after the asked time.
   */
  const stopAtSeconds = Math.ceil(wantedStop / SECONDS_PER_CALENDAR_MINUTE,)
    * SECONDS_PER_CALENDAR_MINUTE;
  return {
    deleteAtSeconds: stopAtSeconds
      + (MINUTES_BETWEEN_STOP_AND_DELETE * SECONDS_PER_CALENDAR_MINUTE),
    stopAtSeconds,
  };
}

/**
 Refuses a delete-after longer than a launch agent's calendar tells apart.

 @param deleteAfter - duration text such as `30m`

 @returns its seconds

 @throws Error when the time is longer than one year

 @example
 ```ts
 assertUtmDeleteAfterFitsCalendar({ deleteAfter: '5m' });
 ```
 */
export function assertUtmDeleteAfterFitsCalendar({
  deleteAfter,
}: {
  readonly deleteAfter: string;
},): number {
  /**
   Seconds the duration asks for.
   */
  const seconds = durationSeconds(deleteAfter,);
  if (seconds > LONGEST_DELETE_AFTER_SECONDS) {
    throw new Error(`--delete-after ${deleteAfter} is longer than a launch agent's StartCalendarInterval can tell apart: it has no Year key, so its Month, Day, Hour and Minute repeat every year; ask for less than a year`,);
  }
  return seconds;
}

//endregion Dates

//region Mac clock and calendar

/**
 Reads the Mac's own clock, seconds since 1970, so another computer's clock
 changes nothing.

 @param alias - SSH alias of the Mac

 @returns seconds since 1970 the Mac answered

 @throws Error when the Mac did not answer or printed something else

 @example
 ```ts
 const seconds = await readMacClockSeconds({ alias: 'm1' });
 ```
 */
export async function readMacClockSeconds({
  alias,
}: {
  readonly alias: string;
},): Promise<number> {
  /**
   What `date +%s` answered on the Mac.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      posixQuote('date +%s',),
    ],
  },);
  if (answer.status !== 0) {
    throw new Error(`reading the clock on host ${alias} failed with status ${String(answer.status,)}: ${(answer.stderr
      .trim()
      || answer.stdout
        .trim()
      || 'no output')}`,);
  }
  /**
   Seconds the Mac printed.
   */
  const seconds = Number(answer.stdout
    .trim(),);
  if ((!Number.isInteger(seconds,)) || (seconds < 0)) {
    throw new Error(`the Mac clock on host ${alias} answered "${answer.stdout
      .trim()}" instead of seconds since 1970`,);
  }
  return seconds;
}

/**
 Asks the Mac's own `date` for the local calendar fields of one instant, so
 another time zone changes nothing.

 @param alias - SSH alias of the Mac

 @param epochSeconds - instant as seconds since 1970

 @returns month, day, hour and minute in the Mac's own time zone

 @throws Error when the Mac did not answer or printed something else

 @example
 ```ts
 const calendar = await readMacCalendar({ alias: 'm1', epochSeconds });
 ```
 */
export async function readMacCalendar({
  alias,
  epochSeconds,
}: {
  readonly alias: string;
  readonly epochSeconds: number;
},): Promise<UtmCalendarTime> {
  /**
   `date` line the Mac runs.
   */
  const script = `date -r ${String(epochSeconds,)} ${posixQuote('+%m %d %H %M',)}`;
  /**
   What the Mac's `date` answered.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      posixQuote(script,),
    ],
  },);
  if (answer.status !== 0) {
    throw new Error(`asking the date of ${String(epochSeconds,)} on host ${alias} failed with status ${String(answer.status,)}: ${(answer.stderr
      .trim()
      || answer.stdout
        .trim()
      || 'no output')}`,);
  }
  return parseMacCalendarFields(answer.stdout,);
}

//endregion Mac clock and calendar

//region Scheduling

/**
 Writes one launch agent into the signed-in user's LaunchAgents folder and loads
 it into `gui/<uid>`, where `utmctl` answers without a question.

 @param alias - SSH alias of the Mac

 @param label - launchd label

 @param plist - plist content
 */
async function loadAgent({
  alias,
  label,
  plist,
}: {
  readonly alias: string;
  readonly label: string;
  readonly plist: string;
},): Promise<void> {
  /**
   Plist as base64, so no quoting is needed on the Mac.
   */
  const encoded = Buffer.from(
    plist,
    'utf8',
  )
    .toString('base64',);
  /**
   Shell script making the folder, writing the plist and bootstrapping it.
   */
  const script = `set -e
plist="$HOME/Library/LaunchAgents/${label}.plist"
mkdir -p "$HOME/Library/LaunchAgents"
printf %s ${posixQuote(encoded,)} | base64 -d > "$plist"
uid="$(id -u)"
launchctl bootstrap "gui/$uid" "$plist"`;
  /**
   Answer of the Mac.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      posixQuote(script,),
    ],
  },);
  if (answer.status !== 0) {
    throw new Error(`loading launch agent ${label} on host ${alias} failed with status ${String(answer.status,)}: ${(answer.stderr
      .trim()
      || answer.stdout
        .trim()
      || 'no output')}`,);
  }
}

/**
 Schedules the stop and delete launch agents of one machine after a duration,
 counting from the Mac's own clock and taking the calendar fields from the
 Mac's own time zone.

 @param alias - SSH alias of the Mac

 @param uuid - machine UUID

 @param deleteAfter - duration as `30m`, `2h`, `1d2h3m4s`

 @returns the whole-minute stop and delete instants the agents really run at, and the notice line naming them

 @throws Error when the duration is longer than the calendar tells apart or the Mac does not answer

 @example
 ```ts
 const { deleteAt } = await scheduleUtmDeleteAfter({ alias: 'm1', deleteAfter: '5m', uuid });
 ```
 */
export async function scheduleUtmDeleteAfter({
  alias,
  deleteAfter,
  uuid,
}: {
  readonly alias: string;
  readonly deleteAfter: string;
  readonly uuid: string;
},): Promise<{
  readonly deleteAt: Date;
  readonly notice: string;
  readonly stopAt: Date;
}> {
  /**
   Seconds the machine lives from the Mac's clock now, refused when longer than
   the calendar can tell apart.
   */
  const seconds = assertUtmDeleteAfterFitsCalendar({ deleteAfter, },);
  /**
   Seconds since 1970 the Mac's own clock answered.
   */
  const macNowSeconds = await readMacClockSeconds({ alias, },);
  /**
   Present-code behaviour for the red run: stop at the current second's
   minute without rounding, delete 15 seconds later.
   */
  const stopAtSeconds = Math.floor((macNowSeconds + seconds) / SECONDS_PER_CALENDAR_MINUTE,) * SECONDS_PER_CALENDAR_MINUTE;
  const times = {
    deleteAtSeconds: stopAtSeconds + 15,
    stopAtSeconds,
  };
  /**
   Present-code behaviour for the red run: calendar fields from this computer.
   */
  const calendarFromThisComputer = function calendarFromThisComputer(epochSeconds: number,): UtmCalendarTime {
    const at = new Date(epochSeconds * MILLISECONDS_PER_SECOND,);
    return {
      Day: at.getDate(),
      Hour: at.getHours(),
      Minute: at.getMinutes(),
      Month: at.getMonth() + 1,
    };
  };
  const stopCalendar = calendarFromThisComputer(times.stopAtSeconds,);
  const deleteCalendar = calendarFromThisComputer(times.deleteAtSeconds,);
  await loadAgent({
    alias,
    label: stopAgentLabel({ uuid, },),
    plist: utmAgentPlist({
      args: [
        'stop',
        uuid,
      ],
      calendar: stopCalendar,
      label: stopAgentLabel({ uuid, },),
    },),
  },);
  await loadAgent({
    alias,
    label: deleteAgentLabel({ uuid, },),
    plist: utmAgentPlist({
      args: [
        'delete',
        uuid,
      ],
      calendar: deleteCalendar,
      label: deleteAgentLabel({ uuid, },),
    },),
  },);
  /**
   Whole-minute moment the delete agent runs.
   */
  const deleteAt = new Date(times.deleteAtSeconds * MILLISECONDS_PER_SECOND,);
  /**
   Whole-minute moment the stop agent runs.
   */
  const stopAt = new Date(times.stopAtSeconds * MILLISECONDS_PER_SECOND,);
  return {
    deleteAt,
    notice: utmDeleteAfterLine({
      deleteAt,
      stopAt,
      uuid,
    },),
    stopAt,
  };
}

//endregion Scheduling
