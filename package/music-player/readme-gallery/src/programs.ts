/**
 The external programs this package runs, and the probe that says which of them a machine has.

 Three of them are the system packages the owner named (`ffmpeg` for the tones, ImageMagick for stripping and the
 page's own checks, and `avifenc` with `avifdec` from the system `libavif`), and one is the repository's toolchain
 (`ssimulacra2_rs`, added to `toolchain.plan.jsonc` as a cargo tool).

 @example
 ```ts
 import { missingPrograms, } from './programs.ts';

 await missingPrograms([PROGRAMS.avifenc, PROGRAMS.ssimulacra2,],);
 ```

 @packageDocumentation
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';

/**
 The programs, by the name they are found under on the search path.
 */
export const PROGRAMS = {
  /**
   Writes the generated FLAC tones.
   */
  ffmpeg: 'ffmpeg',
  /**
   Encodes one candidate AVIF from a PNG capture.
   */
  avifenc: 'avifenc',
  /**
   Decodes a candidate AVIF back to PNG, which is the form the scorer reads.
   */
  avifdec: 'avifdec',
  /**
   Scores a decoded candidate against the PNG capture, from the repository's toolchain.
   */
  ssimulacra2: 'ssimulacra2_rs',
  /**
   Strips metadata from the captured PNG and reports the file's size and chunks.
   */
  magick: 'magick',
} as const;

/**
 Milliseconds after which a `--version` probe is killed. A probe that has not answered in this long is a program that
 will not start.
 */
export const VERSION_PROBE_TIMEOUT_MS = 20_000;

/**
 Says whether one program starts and answers.

 @param program - name or path of the program

 @param args - the arguments that make it print its version; `--version` when absent

 @returns true when the program ran and exited zero

 @example
 ```ts
 await isAvailable({ program: PROGRAMS.avifenc, },); // true
 ```
 */
export async function isAvailable(
  {
    program,
    args = ['--version',],
  }: {
    readonly args?: readonly string[];
    readonly program: string;
  },
): Promise<boolean> {
  /**
   Tagged logger naming the probe.
   */
  const rl = tagged({
    tag: isAvailable.name,
    l: logger,
  },);
  /**
   What the program answered. A program that cannot start is a result, not an exception: `runCommand` reports it.
   */
  const result = await runCommand({
    command: program,
    args,
    timeoutMs: VERSION_PROBE_TIMEOUT_MS,
  },);
  if (result.status === 0)
    return true;
  rl.debug(`${program} did not answer ${args.join(' ',)}: ${caughtValueText(result.stderr,)}`,);
  return false;
}

/**
 The programs of a list that this machine cannot start, in the order given.

 @param programs - names or paths of the programs

 @returns the missing ones; empty when every one answered

 @example
 ```ts
 await missingPrograms([PROGRAMS.avifenc,],); // []
 ```
 */
export async function missingPrograms(programs: readonly string[],): Promise<readonly string[]> {
  /**
   Whether each program answered, in the order of the list; the probes run together.
   */
  const available = await Promise.all(programs.map(function probe(program,) {
    return isAvailable({ program, },);
  },),);
  return programs.filter(function missing(
    _program,
    index,
  ) {
    return available[index] !== true;
  },);
}
