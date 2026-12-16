// Recording what one rebuild did in pacman's output and in the log a person can read later.

import {
  appendFile,
  mkdir,
} from 'node:fs/promises';
import {
  dirname,
} from 'node:path';

import {
  CONFIG_PATH,
  EXIT_FAILED,
  EXIT_OK,
  LOG_PATH,
  MINUTES_PER_HOUR,
  MODULES_DIR,
  OBJECT_DIR,
  PASSWD_PATH,
  PROGRAM_NAME,
  TEMPORARY_ROOT,
} from './limit.ts';

/**
 Every path this program reads or writes, so a test can place them under a temporary root.
 */
export type Paths = Readonly<{
  configPath: string;
  logPath: string;
  passwdPath: string;
  modulesDir: string;
  objectDir: string;
  temporaryRoot: string;
}>;

/**
 The machine paths the hook and a manual run use.
 */
export const DEFAULT_PATHS: Paths = {
  configPath: CONFIG_PATH,
  logPath: LOG_PATH,
  passwdPath: PASSWD_PATH,
  modulesDir: MODULES_DIR,
  objectDir: OBJECT_DIR,
  temporaryRoot: TEMPORARY_ROOT,
};

/**
 What one rebuild call did.
 */
export type Outcome = Readonly<{
  kind: 'built' | 'already-built' | 'failed' | 'nothing-targeted';
  message: string;
  exitCode: number;
}>;

/**
 Pads one number to two digits for a timestamp.

 @param value - the number

 @returns its two-digit text
 */
function padTwoDigits(value: number,): string {
  return String(value,)
    .padStart(
    2,
    '0',
    );
}

/**
 The local time with its numeric UTC offset, so two log entries can be ordered across a timezone change.

 @returns a second-precise ISO 8601 timestamp with offset

 @example
 ```ts
 localTimestamp();
 ```
 */
export function localTimestamp(): string {
  /**
   The current date and time.
   */
  const date = new Date();
  /**
   The local UTC offset in minutes, positive east of UTC.
   */
  const offsetMinutes = -date.getTimezoneOffset();
  /**
   The sign of the UTC offset.
   */
  const sign = offsetMinutes >= 0 ? '+' : '-';
  /**
   The absolute UTC offset in minutes.
   */
  const absolute = Math.abs(offsetMinutes,);
  /**
   The offset's hours, two digits.
   */
  const hours = String(Math.floor(absolute / MINUTES_PER_HOUR,),)
    .padStart(
    2,
    '0',
    );
  /**
   The offset's minutes, two digits.
   */
  const minutes = String(absolute % MINUTES_PER_HOUR,)
    .padStart(
    2,
    '0',
    );
  return `${date.getFullYear()}-${padTwoDigits(date.getMonth() + 1,)}-${padTwoDigits(date.getDate(),)}T${padTwoDigits(date.getHours(),)}:${padTwoDigits(date.getMinutes(),)}:${padTwoDigits(date.getSeconds(),)}${sign}${hours}:${minutes}`;
}

/**
 Appends one entry to the log beside the facts it records.

 @param paths - where the log lives

 @param timestamp - the entry's time

 @param headline - the one-line summary

 @param lines - the sentences a person reads

 @param details - technical output, when there is any

 @example
 ```ts
 appendLog();
 ```
 */
export async function appendLog({
  paths,
  timestamp,
  headline,
  lines,
  details = '',
}: Readonly<{
  paths: Paths;
  timestamp: string;
  headline: string;
  lines: readonly string[];
  details?: string;
}>): Promise<void> {
  await mkdir(
    dirname(paths.logPath,),
    {
      recursive: true,
    },
  );
  /**
   The lines of one log entry, headline first.
   */
  const textLines = [
    `${timestamp} ${PROGRAM_NAME}: ${headline}`,
    ...lines.map(function indents(line: string,): string {
      return `  ${line}`;
    },),
  ];
  if (details !== '') textLines.push(
    '--- details ---',
    details.endsWith('\n',) ? details.slice(
      0,
      -1,
    ) : details,
  );
  await appendFile(
    paths.logPath,
    `${textLines.join('\n',)}\n`,
    'utf8',
  );
}

/**
 Records a failure in pacman's output and in the log, and returns the caller's exit status.

 @param paths - where the log lives

 @param say - where the person-facing message goes

 @param now - the timestamp function

 @param headline - the log entry's one-line summary

 @param message - the plain message, one sentence per line

 @param details - technical output for the log

 @param manual - whether a failure exits non-zero for a person running the program by hand

 @returns the failed outcome

 @example
 ```ts
 recordFailure();
 ```
 */
export async function recordFailure({
  paths,
  say,
  now,
  headline,
  message,
  details,
  manual,
}: Readonly<{
  paths: Paths;
  say: (line: string,) => void;
  now: () => string;
  headline: string;
  message: string;
  details: string;
  manual: boolean;
}>): Promise<Outcome> {
  say(message,);
  try {
    await appendLog({
      paths,
      timestamp: now(),
      headline,
      lines: message.split('\n',),
      details,
    },);
  }
  catch (_error) {
    // The message in pacman's output already names the failure and the log path.
  }
  return {
    kind: 'failed',
    message,
    exitCode: manual ? EXIT_FAILED : EXIT_OK,
  };
}

/**
 Whether a build's output is `makepkg`'s missing-dependency refusal for `bc`.

 @param output - what `makepkg` printed

 @returns whether the output says `Missing dependencies:` and lists `bc`

 @example
 ```ts
 missingBcInOutput();
 ```
 */
export function missingBcInOutput({
  output,
}: Readonly<{
  output: string;
}>): boolean {
  /**
   The trimmed lines of the command output.
   */
  const lines = output.split('\n',)
    .map(function trims(line: string,): string {
      return line.trim();
    },);
  /**
   Where the missing-dependency list begins.
   */
  const marker = lines.findIndex(function namesMissing(line: string,): boolean {
    return (line === 'Missing dependencies:') || (line === '==> Missing dependencies:');
  },);
  if (marker === (-1)) return false;
  return lines.slice(marker + 1,)
    .some(function namesBc(line: string,): boolean {
      if (!line.startsWith('->',)) return false;
      /**
       The dependency name after the arrow.
       */
      const dependency = line.slice(2,)
        .trim();
      return (dependency === 'bc') || dependency.startsWith('bc ',);
    },);
}
