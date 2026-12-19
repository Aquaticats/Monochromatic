/**
 `publish:verify`: ask every named base which build it serves, and print one line
 per assertion.

 Two modes, and the difference is the network:

 - with `--base` (one or more) the task asks every base for the build manifest,
   the sample routes, one fingerprinted asset and the not-found page, and asks the
   origin for its own error class, then fails if any answer differs;
 - with `--only-content` it makes no request at all and asserts the content tree
   alone, which is the pairing rule an update of the pages must keep.

 The origin is `--origin` when given and the first base otherwise, because
 `no-store` and the compressed control are asserted on the origin alone: the
 mirrors set headers per object and compress on their own. `--mirrors-only` says
 no base is the origin, so a run against mirrors alone makes every assertion a
 mirror can pass and neither of those two; it refuses to be given beside
 `--origin`.

 Run through
`pants --no-pantsd export-codegen //package/ssg/aquati.cat:publish.verify -- --build <id> --base <url> ...`,
and against mirrors alone with
`pants --no-pantsd export-codegen //package/ssg/aquati.cat:publish.verify -- --build <id> --base <url> --mirrors-only`.
 */

import { resolve, } from 'node:path';

import {
  optionValues,
  parseOptions,
  requireOption,
  switchGiven,
} from './options.ts';
import { contentTreeLines, } from './verify-content.ts';
import { remoteLines, } from './verify-remote.ts';
import {
  assertVerifyLines,
  type VerifyLine,
} from './verify-lines.ts';

//region Names

/**
 Default content directory, relative to this package.
 */
const DEFAULT_CONTENT_DIR = 'src/content';

/**
 The options this task accepts.
 */
const VERIFY_OPTIONS: ReadonlyMap<string, 'value' | 'repeat' | 'switch'> = new Map([
  [
    '--build',
    'value',
  ],
  [
    '--base',
    'repeat',
  ],
  [
    '--origin',
    'value',
  ],
  [
    '--content',
    'value',
  ],
  [
    '--timeout',
    'value',
  ],
  [
    '--only-content',
    'switch',
  ],
  [
    '--mirrors-only',
    'switch',
  ],
],);

/**
 The package directory, which every default path is resolved against.
 */
const PACKAGE_ROOT = resolve(
  import.meta.dirname,
  '..',
);

//endregion Names

//region The two modes

/**
 The parsed command line.
 */
const parsed = parseOptions({
  argv: process.argv
    .slice(2,),
  spec: VERIFY_OPTIONS,
},);

/**
 Declare one line per assertion, so a reader of a failing publish sees what was
 compared rather than only that something differed.

 @param lines - the assertions this run made, printed here in order
 */
function printLines(lines: readonly VerifyLine[],): void {
  for (const line of lines) {
    console.log(line.message,);
  }
}

/**
 The content-tree assertions, which make no request.

 @returns one line per assertion

 @throws UsageError when the content directory is absent, through the read below
 */
async function contentAssertions(): Promise<readonly VerifyLine[]> {
  return await contentTreeLines({
    contentDir: resolve(
      PACKAGE_ROOT,
      optionValues({
        parsed,
        flag: '--content',
      },)[0] ?? DEFAULT_CONTENT_DIR,
    ),
  },);
}

/**
 The network assertions against every base the command line named.

 @returns one line per assertion

 @throws UsageError when `--build` or `--base` is absent, when `--mirrors-only`
   and `--origin` are both given, or when the origin is not one of the bases
 */
async function remoteAssertions(): Promise<readonly VerifyLine[]> {
  /**
   Every base the command line named, in the order it named them.
   */
  const bases = optionValues({
    parsed,
    flag: '--base',
  },);
  /**
   Whether the command line says no base is the origin.
   */
  const mirrorsOnly = switchGiven({
    parsed,
    flag: '--mirrors-only',
  },);
  /**
   The base an error response's `no-store` is asserted on: `--origin` as written,
   or the first base, which no run in mirrors-only mode has.
   */
  const origin = optionValues({
    parsed,
    flag: '--origin',
  },)[0] ?? (mirrorsOnly ? undefined : bases[0]);
  return await remoteLines({
    build: requireOption({
      parsed,
      flag: '--build',
    },),
    bases,
    ...(mirrorsOnly ? { mirrorsOnly: true, } : {}),
    ...(origin === undefined ? {} : { origin, }),
    ...(optionValues({
      parsed,
      flag: '--timeout',
    },)[0] === undefined
      ? {}
      : { timeoutMs: Number(optionValues({
        parsed,
        flag: '--timeout',
      },)[0],), }),
  },);
}

/**
 The assertions this run made, in the mode its own switches chose.
 */
const lines = switchGiven({
  parsed,
  flag: '--only-content',
},)
  ? await contentAssertions()
  : await remoteAssertions();

printLines(lines,);
assertVerifyLines(lines,);

//endregion The two modes
