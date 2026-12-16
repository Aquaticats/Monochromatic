#!/usr/bin/env node
/**
 The wrapper's release smoke step, as one command the workflow runs.

 `.github/workflows/cargo-publish.yml`'s `gpc-build-binary` job is the wrapper's release build: the archive it makes is
 what a release publishes, so the step that runs the built executable before it is packaged is a release gate. It used to
 be eight code lines of shell whose three pipes broke the file's `shell/no-pipe` ratchet (issue 6706), and this program is
 where those checks live now: one command in the step, and the checks and their controls in the package that has them.

 Two ways in, one set of checks:

 - `--binary <path>` is the step in the release build, and it names the executable the build just made,
 - `--archive <path>` unpacks a release's own archive and checks the executable it carries, which is how this was proved
   against release `0.6.1-alpha.55` before a release depended on it.

 Every folder this command makes is a disposable, so a refusal or a passing run leaves no folder behind. The exit status
 is `0` when all three routes answered what they must, `1` when a build was refused, and `2` when the command itself was
 called wrongly.
 */
import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  join,
  resolve,
} from 'node:path';

import type { GateCommandOutcome, } from './native-gate-run.ts';
import { extractReleaseArchive, } from './native-release-smoke-archive.ts';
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
 Permission bits that give the owner alone access, for the folders this command makes.
 */
const ownerOnlyMode = 0o700;

/**
 The folder this command keeps its own work in.

 A runner names its scratch folder in `RUNNER_TEMP`; a run on this machine keeps it under `${HOME}/temp/agent`, because
 the system temporary directory's backing device is unknowable (`AGENTS.md`, rule `XTD`).
 */
const scratchParent = process.env
  .RUNNER_TEMP
  ?? join(
    homedir(),
    'temp',
    'agent',
  );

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
  return await runReleaseSmokeCommand({
    program,
    args,
    deadlineMilliseconds: routeDeadlineMilliseconds,
  },);
}

//endregion

//region The folders one run makes

/**
 A folder this command made for its own work, and the link the ZED history event's name is made in.

 Disposing it removes the folder however the run ends, which is what keeps a refused release from leaving scratch behind.
 */
type RunFolders = AsyncDisposable & {
  /**
   The folder this run made, which holds the link.
   */
  readonly path: string;
};

/**
 Makes a folder of this run's own under the scratch parent.

 @param parent - the folder it is made in

 @returns the folder, ready to be disposed

 @example
 ```ts
 await using folders = await createRunFolders({ parent: scratchParent });
 ```
 */
async function createRunFolders({ parent, }: { readonly parent: string; },): Promise<RunFolders> {
  await mkdir(
    parent,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   The folder this run made.
   */
  const path = await mkdtemp(join(
    parent,
    'native-release-smoke-links-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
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
  if (input.kind === 'binary') {
    return await smokeExecutable({
      binaryPath: input.path,
      ...(input.expectedVersion === undefined ? {} : { expectedVersion: input.expectedVersion, }),
    },);
  }
  /**
   The release archive this run unpacked, whose folder goes however the checks end.
   */
  await using unpacked = await extractReleaseArchive({
    archivePath: input.path,
    parentFolder: scratchParent,
  },);
  return await smokeExecutable({
    binaryPath: unpacked.executablePath,
    ...(input.expectedVersion === undefined ? {} : { expectedVersion: input.expectedVersion, }),
  },);
}

/**
 Runs the three routes of one executable, printing each answer.

 @param binaryPath - the executable this run checks

 @param expectedVersion - the release the build must report, absent only when the call named none

 @returns zero when all three routes answered what they must, and the refused status otherwise

 @example
 ```ts
 await smokeExecutable({ binaryPath: '/w/bin/monochromatic-git-policy-cli', expectedVersion: '0.6.1-alpha.55' });
 ```
 */
async function smokeExecutable({
  binaryPath,
  expectedVersion,
}: {
  readonly binaryPath: string;
  readonly expectedVersion?: string;
},): Promise<number> {
  /**
   The folder the ZED history event's name is linked into, which goes however the checks end.
   */
  await using folders = await createRunFolders({ parent: scratchParent, },);
  /**
   What each of the three routes answered.
   */
  const verdict = await runReleaseSmokeChecks({
    binaryPath,
    linkDirectory: folders.path,
    runCommand: routeCommand,
    ...(expectedVersion === undefined ? {} : { expectedVersion, }),
  },);
  // One line per route, so a release's log says what the gate checked as well as what it refused.
  for (const check of verdict.answered)
    console.log(`ok: ${check.name}`,);
  for (const finding of verdict.refused)
    console.error(`${finding.name}: ${finding.reason}`,);
  return verdict.refused
    .length
    === 0 ? 0 : refusedExitCode;
}

try {
  process.exitCode = await smokeStep(process.argv
    .slice(2,),);
}
catch (error) {
  if (!(error instanceof NativeReleaseSmokeError))
    throw error;
  console.error(error.message,);
  process.exitCode = error instanceof NativeReleaseSmokeUsageError ? misuseExitCode : refusedExitCode;
}

//endregion
