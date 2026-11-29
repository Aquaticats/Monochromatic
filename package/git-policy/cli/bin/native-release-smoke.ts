#!/usr/bin/env node
/**
 The wrapper's release smoke step, as one command the workflow runs.

 `.github/workflows/cargo-publish.yml`'s `gpc-build-binary` job is the wrapper's release build: the archive it makes is
 what a release publishes, so the step that runs the built executable before it is packaged is a release gate. It used to
 be eleven lines of shell whose three pipes broke the file's `shell/no-pipe` ratchet (issue 6706), and this program is
 where those checks live now: one command in the step, and the checks and their controls in the package that has them.

 Two ways in, one set of checks:

 - `--binary <path>` is the step in the release build, and it names the executable the build just made,
 - `--archive <path>` unpacks a release's own archive and checks the executable it carries, which is how this was proved
   against release `0.6.1-alpha.55` before a release depended on it.

 The exit status is `0` when all three routes answered what they must, `1` when a build was refused, and `2` when the
 command itself was called wrongly.
 */
import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, } from 'node:path';

import type { GateCommandOutcome, } from './native-gate-run.ts';
import {
  extractReleaseArchive,
  type ExtractedArchive,
} from './native-release-smoke-archive.ts';
import {
  commandLine,
  type SmokeInput,
} from './native-release-smoke-arguments.ts';
import { runReleaseSmokeChecks, } from './native-release-smoke-checks.ts';
import {
  NativeReleaseSmokeError,
  NativeReleaseSmokeUsageError,
} from './native-release-smoke-error.ts';
import { runReleaseSmokeCommand, } from './native-release-smoke-run.ts';

//region How the command is called

/**
 Milliseconds one route may take.

 The three routes start the wrapper without a repository and print a line, which a release build answers far inside a
 second; two minutes bounds a build whose start hangs on a runner rather than leaving the release waiting.
 */
const routeDeadlineMilliseconds = 120_000;

/**
 Status this command exits with when a build was refused.
 */
const refusedExitCode = 1;

/**
 Status this command exits with when it was called wrongly, which is no answer about a build.
 */
const misuseExitCode = 2;

/**
 Permission bits that give the owner alone access, for the folder this command keeps its own work in.
 */
const ownerOnlyMode = 0o700;

/**
 The folder this command keeps its own work in: one folder below wherever the runner says scratch belongs.

 The runner names its temporary folder in `RUNNER_TEMP`, and this machine names `${HOME}/temp/agent`, so a run of this
 program writes inside one of those and never in the system temporary directory, whose backing device is unknowable
 (`AGENTS.md`, rule `XTD`).
 */
const scratchParent = process.env.RUNNER_TEMP ?? process.env.TMPDIR ?? tmpdir();

/**
 Runs one route of the smoke step, found by path and never through a shell.

 @param program - the executable, or the link one route needs

 @param args - the words it is started with

 @returns how it ended and what it printed

 @example
 ```ts
 await routeCommand({ program: '/w/bin/monochromatic-git-policy-cli', args: ['monochromatic-git-policy-cli', '--help'] });
 ```
 */
async function routeCommand({
  program,
  args,
}: {
  readonly program: string;
  readonly args: readonly string[];
},): Promise<GateCommandOutcome> {
  return runReleaseSmokeCommand({
    program,
    args,
    deadlineMilliseconds: routeDeadlineMilliseconds,
  },);
}

//endregion

//region Running the checks

/**
 Runs the smoke step over the path the command named, printing every refusal it found.

 @param argv - the words after the program's name

 @returns the status to exit with

 @example
 ```ts
 process.exitCode = await smokeStep(process.argv.slice(2));
 ```
 */
async function smokeStep(argv: readonly string[],): Promise<number> {
  /**
   The one path the command named.
   */
  const input: SmokeInput = commandLine(argv,);
  /**
   The archive this run unpacked, when it named one, whose folder goes however the checks end.
   */
  const extracted: ExtractedArchive | undefined = input.kind === 'archive'
    ? await extractReleaseArchive({
      archivePath: input.path,
      parentFolder: scratchParent,
    },)
    : undefined;
  try {
    /**
     A folder for the one route that needs a link, which is removed however the checks end.
     */
    await mkdir(
      scratchParent,
      {
        recursive: true,
        mode: ownerOnlyMode,
      },
    );
    const linkDirectory = await mkdtemp(join(
      scratchParent,
      'native-release-smoke-links-',
    ),);
    try {
      /**
       What each of the three routes answered.
       */
      const verdict = await runReleaseSmokeChecks({
        binaryPath: input.kind === 'archive' ? nonNullish(extracted,).executablePath : input.path,
        linkDirectory,
        runCommand: routeCommand,
      },);
      // One line per route, so a release's log says what the gate checked as well as what it refused.
      for (const check of verdict.answered)
        console.log(`ok: ${check.name}`,);
      for (const finding of verdict.refused)
        console.error(`${finding.name}: ${finding.reason}`,);
      return verdict.refused.length === 0 ? 0 : refusedExitCode;
    }
    finally {
      await rm(
        linkDirectory,
        {
          recursive: true,
          force: true,
        },
      );
    }
  }
  finally {
    if (extracted !== undefined)
      await extracted[Symbol.asyncDispose]();
  }
}

/**
 The extraction an archive's way in always made.

 @param extracted - the extraction, absent only for the other way in

 @returns the extraction

 @throws Error when it is absent, which the archive's way in never leaves it

 @example
 ```ts
 nonNullish(extracted).executablePath;
 ```
 */
function nonNullish(extracted: ExtractedArchive | undefined,): ExtractedArchive {
  if (extracted === undefined)
    throw new Error('an archive was named and this run extracted nothing: a defect of this command');
  return extracted;
}

try {
  process.exitCode = await smokeStep(process.argv.slice(2,),);
}
catch (error) {
  if (!(error instanceof NativeReleaseSmokeError))
    throw error;
  console.error(error.message,);
  process.exitCode = error instanceof NativeReleaseSmokeUsageError ? misuseExitCode : refusedExitCode;
}

//endregion
