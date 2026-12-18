/**
 The readings and words of the command that starts each waiting brief as a place frees, which were the scratch script's own until
 the day-old cleaner removed it mid-session: the queue, started and level files, the ZFS cache target, and the printed words a
 coordinator reads in the unit's log. See `README.md` for the command.

 @module
 */

/**
 The file names in the state folder, as the scratch script wrote and read them.
 */
export const QUEUE_FILE_NAME = 'queue.txt';

/**
 The file a started brief's folder is appended to.
 */
export const STARTED_FILE_NAME = 'started.txt';

/**
 The file holding how many agents may run at once.
 */
export const LEVEL_FILE_NAME = 'level.txt';

/**
 How many seconds pass between two looks at the queue and the running agents.
 */
export const FILLING_PERIOD_SECONDS = 5;

/**
 How many readings of the ZFS file cache target a start waits for: half a minute of readings at the default period.
 */
export const READINGS_BEFORE_A_START = 6;

/**
 The file cache room in GiB a start leaves ZFS, which the scratch script kept as about twice its floor.
 */
export const FREE_GIB = 4;

/**
 The file cache room in GiB one start in flight is counted against before ZFS's room is compared with {@link FREE_GIB}.
 */
export const GIB_FOR_A_START = 2;

/**
 The most starts that may be going at once, kept as the scratch script limited them.
 */
export const AT_ONCE = 4;

/**
 How many seconds the launcher is given for a waiting brief, which is the limit the scratch script passed it.
 */
export const START_SECONDS = 1_800;

/**
 The file whose `c` line says how large ZFS wants its file cache to be.
 */
export const ARCSTATS_FILE = '/proc/spl/kstat/zfs/arcstats';

/**
 The line the waiting-brief starter writes for a brief whose agent never started, which the scratch script read as a failed start
 even when the launcher exited zero.
 */
export const FAILED_AGENT_LINE = 'agent started   -1.0';

/**
 Bytes in one gibibyte, which the ZFS cache target and the room a start takes are counted in.
 */
export const BYTES_PER_GIB = 1_073_741_824;

/**
 Digits in one part of the clock a line begins with.
 */
const DIGITS_PER_CLOCK_PART = 2;

/**
 The prefix of the ZFS target line the cache room is read from.
 */
const CACHE_TARGET_LINE_PREFIX = 'c ';

/**
 Which whitespace-separated field of the ZFS target line holds the target, counting from zero.
 */
const CACHE_TARGET_FIELD_INDEX = 2;

/**
 Reads the queue's lines, each trimmed, with the blank ones left out.

 @param text - the queue file's text

 @returns the folders of briefs, in the order the queue starts them

 @example
 ```ts
 const lines = queueLinesOf({ text: '/w/a\n\n/w/b\n' },);
 ```
 */
export function queueLinesOf({ text, }: { readonly text: string },): readonly string[] {
  return text
    .split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function saysSomething(line,) {
      return line !== '';
    },);
}

/**
 Reads the queue's text after the brief at its head has started, with every line naming that brief left out.

 @param text - the queue file's text

 @param line - the brief's folder as the queue wrote it

 @returns the queue's new text, ready to be renamed into place

 @example
 ```ts
 const rest = queueTextWithoutLine({ text: '/w/a\n/w/b\n', line: '/w/a' },);
 ```
 */
export function queueTextWithoutLine({
  text,
  line,
}: {
  readonly text: string;
  readonly line: string;
},): string {
  return queueLinesOf({ text, },)
    .filter(function isNotThatBrief(queued,) {
      return queued !== line;
    },)
    .map(function withNewline(queued,) {
      return `${queued}\n`;
    },)
    .join('');
}

/**
 Reads the level, which is how many agents the queue may have at work at once.

 @param text - the level file's text

 @returns the level

 @throws Error when the file holds anything but a whole number

 @example
 ```ts
 const level = levelOf({ text: '24\n' },);
 ```
 */
export function levelOf({ text, }: { readonly text: string },): number {
  /**
   The number the file's words name.
   */
  const level = Number(text.trim(),);
  if (!Number.isSafeInteger(level,)) {
    throw new Error(`the level "${text.trim()}" is no whole number of agents`,);
  }
  return level;
}

/**
 Reads the name of a queued brief from its folder, the name the printed lines and the start log use.

 @param folder - the brief's folder, with or without a trailing slash

 @returns the folder's last part

 @example
 ```ts
 const name = basenameOfFolder({ folder: '/w/a-brief/' },);
 ```
 */
export function basenameOfFolder({ folder, }: { readonly folder: string },): string {
  /**
   The folder's parts between its slashes, with the empty ones a trailing slash leaves out.
   */
  const parts = folder
    .split('/',)
    .filter(function isAPart(part,) {
      return part !== '';
    },);
  return parts.at(-1,) ?? '';
}

/**
 Reads how large ZFS wants its file cache to be, in GiB, from the kstat's own text.

 @param text - the arcstats file's text

 @returns the cache target in GiB

 @throws Error when the text holds no `c` line with a number

 @example
 ```ts
 const target = cacheTargetGibOf({ text: 'name type data\nc 1 21474836480\n' },);
 ```
 */
export function cacheTargetGibOf({ text, }: { readonly text: string },): number {
  /**
   The line holding ZFS's current target, when there is one.
   */
  const line = text
    .split('\n',)
    .find(function isTheTargetLine(one,) {
      return one.startsWith(CACHE_TARGET_LINE_PREFIX,);
    },);
  if (line === undefined) {
    throw new Error('the file cache file holds no line beginning with "c ", so its target could not be read',);
  }
  /**
   The fields of that line.
   */
  const fields = line.trim()
    .split(' ',)
    .filter(function isAField(field,) {
      return field !== '';
    },);
  /**
   The target's bytes, as the line writes them.
   */
  const target = Number(fields[CACHE_TARGET_FIELD_INDEX],);
  if (!Number.isFinite(target,)) {
    throw new Error(`the file cache file's target "${fields[CACHE_TARGET_FIELD_INDEX] ?? ''}" is no number`,);
  }
  return target / BYTES_PER_GIB;
}

/**
 Reads the clock a line begins with, as local time.

 @param date - the moment the line is printed at

 @returns the hour, minute and second, each with two digits

 @example
 ```ts
 const clock = clockTextOf({ date: new Date(0) },);
 ```
 */
export function clockTextOf({ date, }: { readonly date: Date },): string {
  return `${clockPartOf(date.getHours(),)}:${clockPartOf(date.getMinutes(),)}:${clockPartOf(date.getSeconds(),)}`;
}

/**
 Reads one part of a clock, padded to two digits.

 @param value - the hour, minute or second

 @returns that part of the clock with two digits

 @example
 ```ts
 const part = clockPartOf(7);
 ```
 */
function clockPartOf(value: number,): string {
  /**
   The part as text.
   */
  const text = String(value,);
  return text.padStart(
    DIGITS_PER_CLOCK_PART,
    '0',
  );
}

/**
 Reads the words printed when a waiting brief's start begins, after the clock.

 @param name - the brief's name

 @param count - which place this start takes, counting this one

 @param level - how many agents the level allows

 @param room - the cache target in GiB

 @returns the words

 @example
 ```ts
 const words = startingWaitingBriefLineOf({ name: 'a', count: 1, level: 4, room: 20 },);
 ```
 */
export function startingWaitingBriefLineOf({
  name,
  count,
  level,
  room,
}: {
  readonly name: string;
  readonly count: number;
  readonly level: number;
  readonly room: number;
},): string {
  return `starting ${name} | ${String(count,)} of ${String(level,)}, cache target ${String(Math.round(room,))} GiB`;
}

/**
 Reads the words printed when a waiting brief's start has ended and its agent started, after the clock.

 @param name - the brief's name

 @param seconds - how long the start took

 @param otherStartsGoing - how many other starts were still going

 @returns the words

 @example
 ```ts
 const words = startedWaitingBriefLineOf({ name: 'a', seconds: 30, otherStartsGoing: 1 },);
 ```
 */
export function startedWaitingBriefLineOf({
  name,
  seconds,
  otherStartsGoing,
}: {
  readonly name: string;
  readonly seconds: number;
  readonly otherStartsGoing: number;
},): string {
  return `started ${name} | after ${String(seconds,)} s, ${String(otherStartsGoing,)} other starts going`;
}

/**
 Reads the words printed when a waiting brief's start has ended and did not start its agent, after the clock.

 @param name - the brief's name

 @param seconds - how long the start took

 @param otherStartsGoing - how many other starts are still going

 @param reason - why the start failed

 @returns the words

 @example
 ```ts
 const words = waitingBriefNotStartedLineOf({ name: 'a', seconds: 30, otherStartsGoing: 1, reason: 'Error: x' },);
 ```
 */
export function waitingBriefNotStartedLineOf({
  name,
  seconds,
  otherStartsGoing,
  reason,
}: {
  readonly name: string;
  readonly seconds: number;
  readonly otherStartsGoing: number;
  readonly reason: string;
},): string {
  return `NOT STARTED ${name} | after ${String(seconds,)} s, ${String(otherStartsGoing,)} other starts going ${reason}`;
}

/**
 Reads the words printed when the level is full, after the clock.

 @param level - how many agents the level allows

 @param waiting - how many briefs wait

 @returns the words

 @example
 ```ts
 const words = agentsAtWorkLineOf({ level: 4, waiting: 2 },);
 ```
 */
export function agentsAtWorkLineOf({
  level,
  waiting,
}: {
  readonly level: number;
  readonly waiting: number;
},): string {
  return `${String(level,)} agents at work or starting, ${String(waiting,)} briefs wait`;
}

/**
 Reads the words printed when as many starts are going as one run allows, after the clock.

 @param atOnce - how many starts may go at once

 @param waiting - how many briefs wait

 @returns the words

 @example
 ```ts
 const words = startsGoingLineOf({ atOnce: 4, waiting: 2 },);
 ```
 */
export function startsGoingLineOf({
  atOnce,
  waiting,
}: {
  readonly atOnce: number;
  readonly waiting: number;
},): string {
  return `${String(atOnce,)} starts going, ${String(waiting,)} briefs wait`;
}

/**
 Reads the words printed when ZFS's file cache wants room a start may not take, after the clock.

 @param waiting - how many briefs wait

 @returns the words

 @example
 ```ts
 const words = memoryShortLineOf({ waiting: 2 },);
 ```
 */
export function memoryShortLineOf({ waiting, }: { readonly waiting: number },): string {
  return `memory is short: ZFS gives its file cache away, ${String(waiting,)} briefs wait`;
}

/**
 Reads the words printed when no brief waits and no start is going, after the clock.

 @returns the words

 @example
 ```ts
 const words = emptyQueueLineOf();
 ```
 */
export function emptyQueueLineOf(): string {
  return 'the queue is empty';
}
