/**
 Stand-in programs for the AVIF search tests: a fake `avifenc`, `avifdec` and `ssimulacra2_rs`.

 **Each of these is a stand-in.** None of them is a real encoder, decoder or scorer, and no claim about what the real
 programs print rests on them: the tests that use them check the search's own arithmetic and its command lines, not an
 encoder's output. The real programs are exercised by the capture and AVIF tasks of this package, and the round's report
 records what they printed.

 The sizes and scores are a fixed function of the settings, so a test can say which candidate must win:

 - `avifenc` writes a file whose size is the quality times ten, or a million bytes for the lossless setting,
 - `avifdec` writes a one-byte file, since the score never comes from the pixels,
 - `ssimulacra2_rs` prints the quality as the score, so a threshold is reached at the quality of the same number and
   above, and prints 100 for any candidate decoded from a file the lossless setting wrote.

 @module
 */

import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Mode bits of a program a test starts.
 */
const EXECUTABLE_MODE = 0o755;

/**
 The stand-in encoder's source: its output size is the quality times ten, or a hundred times ten for the lossless
 setting, which the stand-in scorer reads as a score of 100.
 */
const AVIFENC_SOURCE = `#!/usr/bin/env node
// Stand-in, written by src/fixtures/stand-in-tools.ts. Not a real encoder: it writes the bytes a test expects.
import { writeFileSync } from 'node:fs'
const args = process.argv.slice(2)
const output = args.at(-1)
const quality = Number.parseInt(args[args.indexOf('--qcolor') + 1] ?? '0', 10)
const size = args.includes('--lossless') ? 1000 : quality * 10
writeFileSync(output, Buffer.alloc(size, 7))
process.stdout.write('Encoded successfully.\\n')
`;

/**
 The stand-in decoder's source: it copies the candidate's length, which is how the stand-in scorer learns the quality.
 */
const AVIFDEC_SOURCE = `#!/usr/bin/env node
// Stand-in, written by src/fixtures/stand-in-tools.ts. Not a real decoder: it copies its input's length.
import { readFileSync, writeFileSync } from 'node:fs'
const [ input, output ] = process.argv.slice(2)
writeFileSync(output, Buffer.alloc(readFileSync(input).length, 3))
`;

/**
 The stand-in scorer's source: it prints a tenth of the decoded file's length as the score, capped at 100, which is the
 quality of the candidate the stand-in encoder wrote.
 */
const SSIMULACRA2_SOURCE = `#!/usr/bin/env node
// Stand-in, written by src/fixtures/stand-in-tools.ts. Not a real scorer: it prints a score a test can predict.
import { readFileSync } from 'node:fs'
const decoded = process.argv.at(-1)
const score = Math.min(100, readFileSync(decoded).length / 10)
process.stdout.write('Score: ' + score.toFixed(8) + '\\n')
`;

/**
 The three stand-in programs a search test runs.
 */
export type StandInTools = {
  readonly avifdec: string;
  readonly avifenc: string;
  readonly ssimulacra2: string;
};

/**
 Writes the stand-in programs into a directory and returns their paths.

 @param directory - directory the stand-ins are written into

 @returns the three paths

 @example
 ```ts
 const tools = await writeStandInTools({ directory: scratch, },);
 ```
 */
export async function writeStandInTools({ directory, }: { readonly directory: string },): Promise<StandInTools> {
  /**
   The three program files, one per stand-in.
   */
  const files = {
    avifenc: join(
      directory,
      'stand-in-avifenc.ts',
    ),
    avifdec: join(
      directory,
      'stand-in-avifdec.ts',
    ),
    ssimulacra2: join(
      directory,
      'stand-in-ssimulacra2.ts',
    ),
  };
  await mkdir(directory, { recursive: true, },);
  await Promise.all([
    writeFile(
      files.avifenc,
      AVIFENC_SOURCE,
    ),
    writeFile(
      files.avifdec,
      AVIFDEC_SOURCE,
    ),
    writeFile(
      files.ssimulacra2,
      SSIMULACRA2_SOURCE,
    ),
  ],);
  await Promise.all(Object.values(files,)
    .map(function makeExecutable(path,) {
      return chmod(
        path,
        EXECUTABLE_MODE,
      );
    },),);
  return files;
}
