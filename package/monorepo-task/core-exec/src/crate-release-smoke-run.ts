/**
 Running a release binary to see that it starts and is the release it was built as, on the built binary and on the one
 extracted from its archive.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import { resolve, } from 'node:path';

import {
  failWith,
  runProgram,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  type Leg,
  legText,
} from './crate-release-leg.ts';
import {
  binsOf,
  builtProgram,
} from './crate-release-paths.ts';
import {
  SMOKE_KINDS,
  type SmokeKind,
  versionLineFault,
} from './crate-release-smoke.ts';

/**
 The check kind of the entry.

 @param leg - The matrix entry

 @returns The kind

 @throws {@link StepExitError} With status 1 when the entry names none that this program knows

 @example
 ```ts
 smokeKindOf({ smoke: 'version-line', },);
 ```
 */
export function smokeKindOf(leg: Leg,): SmokeKind {
  /**
   The name the entry holds.
   */
  const name = legText({
    leg,
    key: 'smoke',
  },);
  /**
   The known kind of that name.
   */
  const found = SMOKE_KINDS.find(function isNamed(kind,) {
    return kind === name;
  },);
  if (found === undefined)
    return failWith({
      message: `::error::The matrix entry names the check ${JSON.stringify(name,)}, and this program knows ${SMOKE_KINDS.join(', ',)}. Both lists sit beside each other: package/crate-release/cli/src/constants.ts and package/monorepo-task/core-exec/src/crate-release-smoke.ts.`,
      status: 1,
    },);
  return found;
}

/**
 Runs a binary for its version and ends the step unless it prints the release's line.

 @param leg - The matrix entry, whose kind is one of the version kinds

 @param bin - The binary's name, which its line must hold

 @param program - Path of the binary to run

 @param printed - Lines that report what was printed and wanted, before the verdict

 @throws {@link StepExitError} With the binary's status when it fails, and 1 when it prints another line or the entry's
 check is not a version line

 @example
 ```ts
 await checkVersionLine({ leg, bin: 'a', program: 'dist/a', printed: ({ got, },) => [`extracted binary: ${got}`,], },);
 ```
 */
export async function checkVersionLine(
  {
    leg,
    bin,
    program,
    printed,
  }: {
    readonly leg: Leg;
    readonly bin: string;
    readonly program: string;
    readonly printed: (
      lines: {
        readonly got: string;
        readonly wanted: string;
      },
    ) => readonly string[];
  },
): Promise<void> {
  /**
   The check kind of the entry.
   */
  const kind = smokeKindOf(leg,);
  if (kind === 'git-policy-release-smoke')
    failWith({
      message: `::error::${program} is checked by the Git wrapper's own smoke step, not by its version line.`,
      status: 1,
    },);
  /**
   The release version the line must hold.
   */
  const version = legText({
    leg,
    key: 'version',
  },);
  /**
   What the binary printed.
   */
  const run = await runProgram({
    file: resolve(program,),
    args: ['--version',],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  if (run.status !== 0)
    throw new StepExitError(run.status,);
  /**
   The line without its ending.
   */
  const got = withoutTrailingLineBreaks(run.stdout,);
  /**
   What was wanted when the line is not it, empty when it is.
   */
  const fault = versionLineFault({
    kind: kind as Exclude<SmokeKind, 'git-policy-release-smoke'>,
    bin,
    version,
    line: got,
  },);
  /**
   What the log says was wanted.
   */
  const wanted = kind === 'version-then-shadowed-tools' ? `${bin} ${version}, a shadow of ...` : `${bin} ${version}`;
  for (const text of printed({
    got,
    wanted,
  },))
    say(text,);
  if (fault !== '')
    failWith({
      message: `::error::${program} --version printed ${JSON.stringify(got,)}, and the release of ${bin} ${version} must print ${fault}. The binary starts and is another release, or its version line changed.`,
      status: 1,
    },);
}

/**
 Runs each built binary, which this runner's own architecture can run.

 @param leg - The matrix entry

 @throws {@link StepExitError} With the binary's status, or 1 when it reports another release

 @example
 ```ts
 await smokeRunBuilt(leg,);
 ```
 */
export async function smokeRunBuilt(leg: Leg,): Promise<void> {
  /**
   The check kind, which decides what the log shows.
   */
  const kind = smokeKindOf(leg,);
  for (const bin of binsOf(leg,))
    // oxlint-disable-next-line eslint/no-await-in-loop -- each binary's lines print together, in the entry's order.
    await checkVersionLine({
      leg,
      bin,
      program: builtProgram({
        leg,
        bin,
      },),
      printed: function printedForBuilt({
        got,
        wanted,
      },) {
        // A JSON line is not compared as a whole, so no wanted line is shown beside it.
        if (kind === 'version-json-line')
          return [`got:  ${got}`,];
        return [
          `got:  ${got}`,
          `want: ${wanted}`,
        ];
      },
    },);
}
