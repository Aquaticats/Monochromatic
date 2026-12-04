/**
 The external programs this package runs, and the probe that says which of them a machine has.

 Some are the system packages the owner named (`ffmpeg` for the tones, ImageMagick for stripping and the page's own
 checks, and `avifenc` with `avifdec` from the system `libavif`), and the rest come from the repository's toolchain
 (`ssimulacra2_rs`, added to `toolchain.plan.jsonc` as a cargo tool, and `monochromatic-lint`, which wraps the written
 list of captures at its semantic line breaks).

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
  /**
   Sends every Android capture command to the emulator the run started.
   */
  adb: 'adb',
  /**
   Wraps the written list of captures at its semantic line breaks, from the repository's toolchain.
   */
  monochromaticLint: 'monochromatic-lint',
} as const;

/**
 The flag each program prints its version with, by the name it is found under.

 `ffmpeg` reads `-version` alone: handed `--version` it prints the same text and then exits 8, which a probe that reads
 only the exit status reports as a program that cannot start. Measured on this machine 2026-12-03 with `ffmpeg n9.1`:
 `ffmpeg --version >/dev/null` ended 8, `ffmpeg -version >/dev/null` ended 0.
 */
export const VERSION_ARGS: Readonly<Record<string, readonly string[]>> = {
  [PROGRAMS.ffmpeg]: ['-version',],
};

/**
 The arguments a probe of one program uses when the caller names none.
 */
export const DEFAULT_VERSION_ARGS: readonly string[] = ['--version',];

/**
 Milliseconds after which a version probe is killed. A probe that has not answered in this long is a program that
 will not start.
 */
export const VERSION_PROBE_TIMEOUT_MS = 20_000;

/**
 Says whether one program starts and answers.

 @param program - name or path of the program

 @param args - the arguments that make it print its version; the program's own flag when absent, `--version` for a
 program that has none listed

 @returns true when the program ran and exited zero

 @example
 ```ts
 await isAvailable({ program: PROGRAMS.avifenc, },); // true
 ```
 */
export async function isAvailable(
  {
    program,
    args = VERSION_ARGS[program] ?? DEFAULT_VERSION_ARGS,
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
