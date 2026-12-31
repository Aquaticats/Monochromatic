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
   Events that are no output, such as the exit status.
   */
  const others = parseCast(castText,)
    .events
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
      shownText,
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
