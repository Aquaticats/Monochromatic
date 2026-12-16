/**
 Measuring one AVIF candidate of a capture: encoding it, decoding it back, and scoring it against the PNG.

 @example
 ```ts
 import { measureCandidate, } from './avif-measure.ts';

 const measured = await measureCandidate({ input, settings, tools, workDirectory, },);
 ```

 @packageDocumentation
 */

import { stat, } from 'node:fs/promises';
import { join, } from 'node:path';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import {
  type AvifSettings,
  avifencArguments,
  type Measurement,
  settingsName,
} from './avif-settings.ts';
import { PROGRAMS, } from './programs.ts';

/**
 Milliseconds after which one `avifenc` run is killed. A 3600 by 6400 capture encodes in a few seconds on this machine
 at any speed the search uses.
 */
export const AVIFENC_TIMEOUT_MS = 600_000;

/**
 Milliseconds after which one `avifdec` run is killed.
 */
export const AVIFDEC_TIMEOUT_MS = 600_000;

/**
 Milliseconds after which one scoring run is killed. SSIMULACRA 2 is single-threaded and reads both images whole: a
 3000 by 2400 pair took about four seconds on this machine, and the largest capture of the gallery is sixteen
 megapixels.
 */
export const SSIMULACRA2_TIMEOUT_MS = 900_000;

/**
 The programs one search runs, by name or path. A test passes stand-ins here.
 */
export type AvifTools = {
  readonly avifdec: string;
  readonly avifenc: string;
  readonly ssimulacra2: string;
};

/**
 The tools a run uses when it is given none.
 */
export const DEFAULT_AVIF_TOOLS: AvifTools = {
  avifdec: PROGRAMS.avifdec,
  avifenc: PROGRAMS.avifenc,
  ssimulacra2: PROGRAMS.ssimulacra2,
};

/**
 Characters of the program's output a refusal quotes, which is enough to name what it printed without pasting a
 megabyte of it.
 */
const TAIL_CHARS = 400;

/**
 Reads the score out of what `ssimulacra2_rs image` printed.

 @param stdout - the program's output, which ends with a line such as `Score: 88.75211238`

 @returns the score

 @throws CheckFailureError when no score line is there

 @example
 ```ts
 parseScore('Score: 100.00000000\n',); // 100
 ```
 */
export function parseScore(stdout: string,): number {
  /**
   The score line, which is the last one the program prints.
   */
  const line = stdout.trim()
    .split('\n',)
    .findLast(function isScoreLine(candidate,): boolean {
      return candidate.trim()
        .startsWith('Score:',);
    },);
  if (line === undefined)
    throw new CheckFailureError(`ssimulacra2_rs printed no score line: ${stdout.slice(-TAIL_CHARS,)}`,);
  /**
   The number after the label.
   */
  const value = Number(line.split(':',)
    .at(1,)
    ?.trim()
    ?? '',);
  if (!Number.isFinite(value,))
    throw new CheckFailureError(`ssimulacra2_rs printed an unreadable score: ${line}`,);
  return value;
}

/**
 Encodes one candidate, decodes it back, and scores it against the capture.

 @param input - PNG capture

 @param settings - the candidate's settings

 @param tools - the programs to run

 @param workDirectory - directory the candidate and its decoded copy are written in

 @returns the candidate's size in bytes and its score

 @throws CheckFailureError when an encoder, the decoder or the scorer fails

 @example
 ```ts
 const measured = await measureCandidate({ input, settings, tools, workDirectory, },);
 ```
 */
export async function measureCandidate(
  {
    input,
    settings,
    tools,
    workDirectory,
  }: {
    readonly input: string;
    readonly settings: AvifSettings;
    readonly tools: AvifTools;
    readonly workDirectory: string;
  },
): Promise<Measurement> {
  /**
   The candidate file and its decoded copy, both inside the work directory.
   */
  const candidate = join(
    workDirectory,
    `${settingsName(settings,)
      .replaceAll(
        ' ',
        '-',
      )}.avif`,
  );
  /**
   The decoded copy the scorer reads.
   */
  const decoded = join(
    workDirectory,
    `${settingsName(settings,)
      .replaceAll(
        ' ',
        '-',
      )}.png`,
  );

  /**
   The encoder's result.
   */
  const encoded = await runCommand({
    command: tools.avifenc,
    args: avifencArguments({
      settings,
      input,
      output: candidate,
    },),
    timeoutMs: AVIFENC_TIMEOUT_MS,
  },);
  if (encoded.status !== 0)
    throw new CheckFailureError(
      `${tools.avifenc} failed with status ${String(encoded.status,)} for ${settingsName(settings,)}: ${encoded.stderr}`,
    );

  /**
   The candidate's size, which is what the search minimises.
   */
  const { size, } = await stat(candidate,);

  /**
   The decoder's result.
   */
  const decodedResult = await runCommand({
    command: tools.avifdec,
    args: [
      candidate,
      decoded,
    ],
    timeoutMs: AVIFDEC_TIMEOUT_MS,
  },);
  if (decodedResult.status !== 0)
    throw new CheckFailureError(
      `${tools.avifdec} failed with status ${String(decodedResult.status,)} for ${settingsName(settings,)}: ${
        decodedResult.stderr
      }`,
    );

  /**
   The scorer's result.
   */
  const scored = await runCommand({
    command: tools.ssimulacra2,
    args: [
      'image',
      input,
      decoded,
    ],
    timeoutMs: SSIMULACRA2_TIMEOUT_MS,
  },);
  if (scored.status !== 0)
    throw new CheckFailureError(
      `${tools.ssimulacra2} failed with status ${String(scored.status,)} for ${settingsName(settings,)}: ${
        scored.stderr
      }`,
    );

  return {
    bytes: size,
    score: parseScore(scored.stdout,),
    settings,
  };
}
