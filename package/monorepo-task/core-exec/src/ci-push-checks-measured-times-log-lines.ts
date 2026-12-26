/**
 Reading one line of a GitHub Actions job log into its job name, time stamp and message.

 A log written by `gh run view --log` prefixes each line with the job's display name, the step's name and a UTC time
 stamp, separated by tabs. A raw job log carries only the time stamp. A line without either is still read, so a fixture
 written as the step's own output works too. ANSI sequences and a leading byte-order mark are removed.
 */

import { stripAnsi, } from './oxlint-augment.ts';

/**
 One line of a job log, split into what it belongs to and what it says.
 */
export type LogEntry = {
  /**
   The job's display name as the log prefixes it, or an empty string for a line without one.
   */
  readonly job: string;
  /**
   The moment the runner wrote the line, when it wrote one, in milliseconds since the epoch.
   */
  readonly timestampMilliseconds?: number;
  /**
   The line's own text, without its prefix, time stamp or terminal color.
   */
  readonly message: string;
};

/**
 Whether text looks like an ISO 8601 moment in UTC.

 @param text - the candidate text

 @returns whether Date can read it as a moment

 @example
 ```ts
 isMomentText('2026-12-26T05:00:37Z'); // true
 ```
 */
function isMomentText(text: string,): boolean {
  if (!text.endsWith('Z',)) return false;
  if (!text.includes('T',)) return false;
  return !Number.isNaN(Date.parse(text,),);
}

/**
 One job log line as its job, moment and message.

 @param raw - the line as it came from the log

 @returns the parts of the line

 @example
 ```ts
 logEntryOfLine('Rust crate tests (1/2)\tUNKNOWN STEP\t2026-12-25T17:50:11.0000000Z package-time package/a/core 1000');
 ```
 */
export function logEntryOfLine(raw: string,): LogEntry {
  /**
   The line without terminal colors and its trailing carriage return.
   */
  const withoutColors = stripAnsi(raw,);
  /**
   The line without a leading byte-order mark, which a saved log can carry on its first line.
   */
  const line = withoutColors.startsWith('\uFEFF',) ? withoutColors.slice(1,) : withoutColors;
  /**
   The line without its trailing carriage return.
   */
  const clean = line.endsWith('\r',) ? line.slice(0, -1,) : line;
  /**
   The job's display name before the first tab, empty when the line has none.
   */
  let job = '';
  /**
   What follows the job name and step name.
   */
  let rest = clean;
  /**
   Where the first tab stands.
   */
  const firstTab = clean.indexOf('\t',);
  if (firstTab !== (-1)) {
    job = clean.slice(
      0,
      firstTab,
    );
    /**
     Where the second tab, after the step name, stands.
     */
    const secondTab = clean.indexOf(
      '\t',
      firstTab + 1,
    );
    rest = secondTab === (-1) ? clean.slice(firstTab + 1,) : clean.slice(secondTab + 1,);
  }
  /**
   Where the leading moment ends before a space.
   */
  const space = rest.indexOf(' ',);
  if (space > 0) {
    /**
     The candidate moment.
     */
    const candidate = rest.slice(
      0,
      space,
    );
    if (isMomentText(candidate,)) return {
      job,
      timestampMilliseconds: Date.parse(candidate,),
      message: rest.slice(space + 1,),
    };
  }
  return {
    job,
    message: rest,
  };
}

/**
 Every line of a job log, split into its job, moment and message.

 @param text - the log's text

 @returns the lines that have text

 @example
 ```ts
 logEntriesOfText({ text: 'job\tstep\t2026-12-25T17:50:11Z Passed package/a/core in 1.0 s' });
 ```
 */
export function logEntriesOfText({ text, }: { readonly text: string; },): readonly LogEntry[] {
  return text.split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line !== '';
    },)
    .map(logEntryOfLine,);
}

/**
 What follows an error annotation's mark, whether the workflow command or GitHub's stored form.

 @param message - the line's message

 @returns the message after the mark, or nothing when the line is no error annotation

 @example
 ```ts
 errorTextOf('##[error]package/a/core is red: broken'); // 'package/a/core is red: broken'
 ```
 */
export function errorTextOf(message: string,): string | undefined {
  if (message.startsWith('::error::',)) return message.slice('::error::'.length,);
  if (message.startsWith('##[error]',)) return message.slice('##[error]'.length,);
  return undefined;
}

/**
 A non-negative whole number written in decimal digits, or nothing.

 @param text - the text

 @returns the number, or nothing when any character is no digit

 @example
 ```ts
 wholeNumberTextOf('830'); // 830
 ```
 */
export function wholeNumberTextOf(text: string,): number | undefined {
  if (text === '') return undefined;
  for (let at = 0; at < text.length; at += 1) {
    /**
     The character at this position.
     */
    const character = text.charAt(at,);
    if ((character < '0') || (character > '9')) return undefined;
  }
  /**
   The number the digits spell.
   */
  const value = Number(text,);
  return Number.isSafeInteger(value,) ? value : undefined;
}

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How many seconds one minute holds.
 */
const SECONDS_PER_MINUTE = 60;

/**
 How many minutes one hour holds.
 */
const MINUTES_PER_HOUR = 60;

/**
 One Pants duration such as `1m 14.2s`, `0.6s` or `1h 2m 3.4s` in milliseconds.

 @param text - the duration's text

 @returns the duration, rounded to milliseconds, or nothing when the text cannot be read

 @example
 ```ts
 pantsDurationMillisecondsOf('1m 14.2s'); // 74200
 ```
 */
export function pantsDurationMillisecondsOf(text: string,): number | undefined {
  /**
   The duration so far, in seconds.
   */
  let seconds = 0;
  for (const token of text.split(' ',)) {
    if (token === '') continue;
    /**
     The unit letter at the end of the token.
     */
    const unit = token.charAt(token.length - 1,);
    /**
     The number before that letter.
     */
    const amountText = token.slice(
      0,
      -1,
    );
    /**
     The parsed amount.
     */
    const amount = Number(amountText,);
    if (!Number.isFinite(amount,) || (amount < 0)) return undefined;
    if (unit === 'h') seconds += amount * MINUTES_PER_HOUR * SECONDS_PER_MINUTE;
    else if (unit === 'm') seconds += amount * SECONDS_PER_MINUTE;
    else if (unit === 's') seconds += amount;
    else return undefined;
  }
  return Math.round(seconds * MILLISECONDS_PER_SECOND,);
}
