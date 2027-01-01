/**
 What a viewer reads in a recording.

 A prompt draws itself again when a late part arrives, and when that happens
 differs from run to run, so the raw output of two equal runs differs. What the
 terminal shows does not. asciinema writes that as text, and the replay check
 compares it in place of the raw output.
 */

import { spawn, } from 'node:child_process';
import { text, } from 'node:stream/consumers';

import { containerLimitArguments, } from '@monochromatic-dev/container-limit-core/ts';

import { parseCast, } from './cast.ts';
import { DEFAULT_CONTAINER_LIMITS, } from './environment-arguments.ts';
import { RecordingEnvironmentError, } from './errors.ts';

/**
 Returns what the terminal shows over a whole recording, as text.
 */
export type ShownTextReader = (castText: string,) => Promise<string>;

/**
 Creates the reader that asks asciinema in the recording image.

 @param image - recording image that holds asciinema

 @returns reader of shown text

 @example
 ```ts
 const readShownText = createShownTextReader({ image });
 ```
 */
export function createShownTextReader({ image, }: {
  readonly image: string;
},): ShownTextReader {
  return async function readShownText(castText,): Promise<string> {
    /**
     Container converting the cast from its standard input.
     */
    const child = spawn(
      'podman',
      [
        'run',
        '--rm',
        '--interactive',
        '--network=none',
        '--read-only',
        '--tmpfs',
        '/tmp',
        ...containerLimitArguments(DEFAULT_CONTAINER_LIMITS,),
        image,
        'asciinema',
        'convert',
        '--output-format',
        'txt',
        '-',
        '-',
      ],
      { stdio: 'pipe', },
    );
    /**
     Exit status in words, once the container ended.
     */
    const ended = Promise.withResolvers<string>();
    child.once(
      'error',
      ended.reject,
    );
    child.once(
      'close',
      function onClose(status,): void {
        ended.resolve(String(status,),);
      },
    );
    child.stdin
      .end(castText,);
    /**
     Shown text, diagnostics and how the container ended.
     */
    const [output, message, status,] = await Promise.all([
      text(child.stdout,),
      text(child.stderr,),
      ended.promise,
    ],);
    if (status !== '0') {
      throw new RecordingEnvironmentError(
        `asciinema could not turn a cast into text (status ${status}): ${message.trim()}`,
      );
    }
    return output;
  };
}

/**
 Run time that `async-prompt` shows for a command of two seconds or more, with
 the blanks before the clock at the right edge.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed shape at the end of one row; each repetition has its own last character, so the scan is linear.
const RUN_TIME_BEFORE_CLOCK = /(?: (?:\d+d)?(?:\d+h)?(?:\d+m)?\d+s)? {2,}(?=\d{2}:\d{2}:\d{2}$)/u;

/**
 Takes the run time of the last command out of each prompt row. The prompt shows
 it from two seconds on, so on a slower computer more rows have one.

 @param shownText - what a terminal shows

 @returns text with two blanks before each clock at the right edge

 @example
 ```ts
 withoutRunTimes('~ 2s      12:00:00'); // '~  12:00:00'
 ```
 */
export function withoutRunTimes(shownText: string,): string {
  return shownText.split('\n',)
    .map(function withoutRunTime(row,): string {
      return row.replace(
        RUN_TIME_BEFORE_CLOCK,
        '  ',
      );
    },)
    .join('\n',);
}

/**
 Moves each row back to the first column that starts exactly where the row
 before it ended. While `sudo` holds the terminal, a line end only moves the
 cursor down, so whether the next row starts at the first column depends on
 which program was faster.

 @param shownText - what a terminal shows

 @param columns - width of the terminal

 @returns text whose rows start at the first column

 @example
 ```ts
 rowsFromTheFirstColumn({ shownText: 'abc\n   next', columns: 80 }); // 'abc\nnext'
 ```
 */
export function rowsFromTheFirstColumn({
  shownText,
  columns,
}: {
  readonly shownText: string;
  readonly columns: number;
},): string {
  /**
   Column where the row before ended.
   */
  const before = { column: 0, };
  return shownText.split('\n',)
    .map(function fromTheFirstColumn(row,): string {
      /**
       Row without the blanks before its first word.
       */
      const words = row.trimStart();
      /**
       Whether the row continues at the column the cursor was left in.
       */
      const isMoved = (before.column > 0) && ((row.length - words.length) === before.column);
      before.column = Array.from(row,)
        .length
        % columns;
      return isMoved ? words : row;
    },)
    .join('\n',);
}

/**
 Builds a cast that shows its text at once, for comparing.

 @param castText - recorded cast

 @param shownText - what its terminal shows

 @returns cast with the same header and exit status and one output event

 @example
 ```ts
 const comparable = castOfShownText({ castText, shownText: await readShownText(castText) });
 ```
 */
export function castOfShownText({
  castText,
  shownText,
}: {
  readonly castText: string;
  readonly shownText: string;
},): string {
  /**
   Recorded cast.
   */
  const cast = parseCast(castText,);
  /**
   Width of the recorded terminal.
   */
  const columns = cast.header
    .term
    ?.cols;
  /**
   Events that are no output, such as the exit status.
   */
  const others = cast.events
    .filter(function isNoOutput({ code, },): boolean {
      return code !== 'o';
    },);
  return [
    castText.slice(
      0,
      castText.indexOf('\n',),
    ),
    JSON.stringify([
      0,
      'o',
      withoutRunTimes(
        columns === undefined ? shownText : rowsFromTheFirstColumn({
          shownText,
          columns,
        },),
      ),
    ],),
    ...others.map(function eventLine({
      time,
      code,
      data,
    },): string {
      return JSON.stringify([
        time,
        code,
        data,
      ],);
    },),
    '',
  ].join('\n',);
}
