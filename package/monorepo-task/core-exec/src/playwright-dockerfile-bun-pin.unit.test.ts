/**
 Checks that the daily update writes `playwright.Dockerfile`'s three bun arguments from `chromapm.lock.json`'s `bun`
 row, into the same commit as the lock, and that a file it cannot write whole is refused rather than half written.

 Why this file exists: the nightly update moves the lock, and `ARG BUN_VERSION`, `ARG BUN_SHA256_LINUX_X64` and
 `ARG BUN_SHA256_LINUX_ARM64` restate that row because a Docker build of a repository-root file has no `COPY` step to
 read the lock from. A file left behind names last night's bun, and the image would fetch an archive the lock no longer
 records. The owner chose that each update which moves bun rewrites the three lines itself
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, section
 "The owner's answers on `playwright.Dockerfile`").

 The cases drive the program the root Pants target runs, over a folder of their own, so what is checked is the command
 the nightly update starts and not a second copy of its logic. On a tree without that program they all fail by name.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { spawnSync, } from 'node:child_process';
import {
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  dailyUpdateGroups,
  selects,
} from '../dist/final/node/testing.mjs';

//region The file, the lock, the program and the task

/**
 The repository root, which the task runner does not leave as the working directory: a test file runs from its package
 folder, so a relative path would name no file at all.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Repo-relative path of the file the Playwright image builds, which the update rewrites.
 */
const DOCKERFILE_NAME = 'playwright.Dockerfile';

/**
 Repo-relative path of the lock whose `bun` row the file restates.
 */
const LOCK_NAME = 'chromapm.lock.json';

/**
 The three arguments the file restates the lock's bun row in, with the key of the row's `artifacts` each digest comes
 from. The version comes from the row's own `version`, which has no artifact key.
 */
const DIGEST_ARGUMENTS = [
  { argument: 'BUN_SHA256_LINUX_X64', artifact: 'linux-x64', },
  { argument: 'BUN_SHA256_LINUX_ARM64', artifact: 'linux-arm64', },
] as const;

/**
 The argument the file names the locked bun version in.
 */
const VERSION_ARGUMENT = 'BUN_VERSION';

/**
 The root task the daily update runs, which the root `BUILD` declares and which starts the program below.
 */
const PIN_TASK = 'chromapm:playwright-dockerfile-bun-pin';

/**
 The program's own entry name, spelled as the root `BUILD` dispatch passes it to `runWorkspaceNode`.
 */
const CLI_NAME = 'playwright-dockerfile-bun-pin-cli';

/**
 Absolute path of that program, run as the task runs it: the TypeScript source through `node`, which strips the types.
 */
const cliPath = join(repositoryRoot, 'package/monorepo-task/core-exec/src', `${CLI_NAME}.ts`,);

/**
 The committed file's whole text: the state the lock below already agrees with, and the base of each case.
 */
const committedText = await readFile(join(repositoryRoot, DOCKERFILE_NAME,), 'utf8',);

/**
 The committed lock's whole text.
 */
const committedLockText = await readFile(join(repositoryRoot, LOCK_NAME,), 'utf8',);

/**
 The repository's root `BUILD`, whose target is what the update starts.
 */
const rootBuild = await readFile(join(repositoryRoot, 'BUILD',), 'utf8',);

//endregion

//region Fixtures

/**
 One file a case puts in its folder.
 */
type FixtureFile = {
  /**
   File name in the folder, which is also the path the program reads it from.
   */
  readonly name: string;
  /**
   The file's whole text.
   */
  readonly text: string;
};

/**
 What one run of the program left.
 */
type ProgramOutcome = {
  /**
   Whether the program ended by itself with the success status, which is the only ending the writing cases accept.
   */
  readonly succeeded: boolean;
  /**
   Everything the program wrote to standard output.
   */
  readonly stdout: string;
  /**
   Everything it wrote to standard error, where a throw's sentence lands.
   */
  readonly stderr: string;
  /**
   The Dockerfile's exact bytes after the run, read before the folder is removed.
   */
  readonly dockerfileBytes: Buffer;
};

/**
 A digest no archive has, and no case may read as a real one: 64 lowercase hex digits, made up here and distinct from the
 other, so a swap between the two arguments fails a case.
 */
const X64_DIGEST_STAND_IN = '0f'.repeat(32,);

/**
 The second such digest, distinct from {@link X64_DIGEST_STAND_IN}.
 */
const ARM64_DIGEST_STAND_IN = 'f0'.repeat(32,);

/**
 The version a moved row names, made up for these cases: the committed row's version is not what a move produces.
 */
const MOVED_VERSION = '1.4.6';

/**
 A lock written for these cases, not a capture: it carries only what the reader reads (the version and the two artifact
 rows the image's two machine branches fetch), and its version and digests are the made-up values above. Its shape is the
 lock's, so a case reads the state a nightly move leaves.

 @returns the lock's whole text

 @example
 ```ts
 const lock = standInLock();
 ```
 */
function standInLock(): string {
  return `${JSON.stringify({
    tools: {
      bun: {
        version: MOVED_VERSION,
        artifacts: {
          'linux-x64': { sha256: X64_DIGEST_STAND_IN, },
          'linux-arm64': { sha256: ARM64_DIGEST_STAND_IN, },
        },
      },
    },
  }, null, 2,)}\n`;
}

/**
 The committed file's text with one argument's line left out, which is the state a forgotten edit leaves.

 @param argument - the argument whose line is removed

 @returns the file's text, one line shorter

 @example
 ```ts
 const text = withoutArgumentLine('BUN_VERSION');
 ```
 */
function withoutArgumentLine(argument: string,): string {
  return committedText.split('\n',)
    .filter(function isNotThatLine(line,) {
      return !line.startsWith(`ARG ${argument}=`,);
    },)
    .join('\n',);
}

/**
 The committed file's text with one argument's line doubled, which is the state a careless paste leaves.

 @param argument - the argument whose line is repeated

 @returns the file's text, one line longer

 @example
 ```ts
 const text = withDoubledArgumentLine('BUN_VERSION');
 ```
 */
function withDoubledArgumentLine(argument: string,): string {
  return committedText.split('\n',)
    .flatMap(function doublesThatLine(line,) {
      return line.startsWith(`ARG ${argument}=`,) ? [line, line,] : [line,];
    },)
    .join('\n',);
}

/**
 Runs the program in a folder of its own, as the mise task runs it, and reports what it left.

 The folder holds the files the case gives and is removed before this returns, so a case leaks nothing and no two cases
 share a folder. The program runs with the case folder as its working directory, so it reads and writes the case's files and
 never the checkout's.

 @param files - the files the folder starts with, named as the program reads them

 @returns the program's status, both its streams, and the Dockerfile's bytes afterwards

 @example
 ```ts
 const outcome = await runProgramInFolder({ files: [{ name: LOCK_NAME, text: lock, }, { name: DOCKERFILE_NAME, text, },], },);
 ```
 */
async function runProgramInFolder({
  files,
}: {
  readonly files: readonly FixtureFile[];
},): Promise<ProgramOutcome> {
  /**
   The folder this case owns, removed when this returns however it returns.
   */
  await using folder = await mkdtempDisposable(join(scratchRoot(), 'playwright-bun-pin-',),);
  await Promise.all(files.map(async function write(file,) {
    await writeFile(join(folder.path, file.name,), file.text, 'utf8',);
  },),);
  /**
   The program's own run, bounded so a program that never ends fails this case instead of the suite.
   */
  const run = spawnSync(process.execPath, [cliPath,], {
    cwd: folder.path,
    encoding: 'utf8',
    env: { ...process.env, },
    timeout: 60_000,
  },);
  return {
    succeeded: run.status === 0,
    stdout: run.stdout,
    stderr: run.stderr,
    dockerfileBytes: await readFile(join(folder.path, DOCKERFILE_NAME,),),
  };
}

/**
 Counts the lines up to which two versions of one file differ, so a case can say that exactly three lines moved.

 @param before - the file's lines before the run

 @param after - the file's lines afterwards

 @returns how many positions hold another text

 @example
 ```ts
 const changed = countDifferingLines(before.split('\n',), after.split('\n',),);
 ```
 */
function countDifferingLines(before: readonly string[], after: readonly string[],): number {
  return before.filter(function differsAt(line, index,) {
    return line !== after[index];
  },).length;
}

/**
 Says whether a line is one of the three arguments this writer owns, which are the only lines a run may change.

 @param line - one line of the file

 @returns true for an `ARG` line of the version argument or of one digest argument

 @example
 ```ts
 isBunArgumentLine('ARG BUN_VERSION=1.4.5'); // true
 ```
 */
function isBunArgumentLine(line: string,): boolean {
  if (line.startsWith(`ARG ${VERSION_ARGUMENT}=`,)) return true;
  return DIGEST_ARGUMENTS.some(function isDigest(entry,) {
    return line.startsWith(`ARG ${entry.argument}=`,);
  },);
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: 'the bun pin of playwright.Dockerfile',
      children: [
        it({
          name: 'writes the moved row\'s version and its two digests into the file, in the same three lines and no others',
          fn: async function writesTheMovedRow() {
            const outcome = await runProgramInFolder({
              files: [
                { name: LOCK_NAME, text: standInLock(), },
                { name: DOCKERFILE_NAME, text: committedText, },
              ],
            },);
            expect(outcome.succeeded,).toBe(true,);
            expect(outcome.stdout,).toContain(`wrote ${DOCKERFILE_NAME}`,);
            expect(outcome.stdout,).toContain(`bun ${MOVED_VERSION}`,);
            const after = outcome.dockerfileBytes.toString('utf8',);
            expect(after,).toContain(`ARG ${VERSION_ARGUMENT}=${MOVED_VERSION}`,);
            expect(after,).toContain(`ARG ${DIGEST_ARGUMENTS[0].argument}=${X64_DIGEST_STAND_IN}`,);
            expect(after,).toContain(`ARG ${DIGEST_ARGUMENTS[1].argument}=${ARM64_DIGEST_STAND_IN}`,);
            // Exactly three lines change, which is what keeps the `FROM` line and the build's own steps out of this write.
            const before = committedText.split('\n',);
            const written = after.split('\n',);
            expect(written.length,).toBe(before.length,);
            expect(countDifferingLines(before, written,),).toBe(3,);
            for (const [index, line] of before.entries()) {
              if (isBunArgumentLine(line,)) continue;
              expect(written[index],).toBe(line,);
            }
          },
        },),
        it({
          name: 'leaves the file byte for byte when the lock\'s bun row has not moved, which is every night bun stands still',
          fn: async function leavesAnUnmovedRowAlone() {
            const outcome = await runProgramInFolder({
              files: [
                { name: LOCK_NAME, text: committedLockText, },
                { name: DOCKERFILE_NAME, text: committedText, },
              ],
            },);
            expect(outcome.succeeded,).toBe(true,);
            expect(outcome.stdout,).toContain(`unchanged ${DOCKERFILE_NAME}`,);
            expect(
              outcome.dockerfileBytes.equals(Buffer.from(committedText, 'utf8',),),
            ).toBe(true,);
          },
        },),
        it({
          name: 'refuses a file with no `ARG BUN_VERSION` line, naming the file and the line, and leaves its bytes as they were',
          fn: async function refusesAMissingVersionLine() {
            const withoutVersion = withoutArgumentLine(VERSION_ARGUMENT,);
            expect(withoutVersion,).not.toBe(committedText,);
            const outcome = await runProgramInFolder({
              files: [
                { name: LOCK_NAME, text: standInLock(), },
                { name: DOCKERFILE_NAME, text: withoutVersion, },
              ],
            },);
            expect(outcome.succeeded,).toBe(false,);
            expect(outcome.stderr,).toContain(DOCKERFILE_NAME,);
            expect(outcome.stderr,).toContain(`ARG ${VERSION_ARGUMENT}=`,);
            expect(outcome.stderr,).toContain('holds no',);
            expect(
              outcome.dockerfileBytes.equals(Buffer.from(withoutVersion, 'utf8',),),
            ).toBe(true,);
          },
        },),
        it({
          name: 'refuses a file with a doubled digest line, naming the file and the line, and leaves its bytes as they were',
          fn: async function refusesADoubledDigestLine() {
            const arm64Argument = DIGEST_ARGUMENTS[1].argument;
            const doubled = withDoubledArgumentLine(arm64Argument,);
            expect(doubled,).not.toBe(committedText,);
            const outcome = await runProgramInFolder({
              files: [
                { name: LOCK_NAME, text: standInLock(), },
                { name: DOCKERFILE_NAME, text: doubled, },
              ],
            },);
            expect(outcome.succeeded,).toBe(false,);
            expect(outcome.stderr,).toContain(DOCKERFILE_NAME,);
            expect(outcome.stderr,).toContain(`ARG ${arm64Argument}=`,);
            expect(outcome.stderr,).toContain('2',);
            expect(
              outcome.dockerfileBytes.equals(Buffer.from(doubled, 'utf8',),),
            ).toBe(true,);
          },
        },),
        ...([
          {
            what: 'a lock with no `tools.bun` row',
            lock: { tools: { rust: { version: 'nightly-2026-11-29', }, }, },
            names: ['tools.bun',],
          },
          {
            what: 'a bun row with no version',
            lock: { tools: { bun: { artifacts: { 'linux-x64': { sha256: X64_DIGEST_STAND_IN, }, }, }, }, },
            names: ['tools.bun', 'version',],
          },
          {
            what: 'an empty bun version',
            lock: { tools: { bun: { version: '', artifacts: { 'linux-x64': { sha256: X64_DIGEST_STAND_IN, }, }, }, }, },
            names: ['tools.bun', 'version',],
          },
          {
            what: 'a bun row with no linux-x64 artifact',
            lock: { tools: { bun: { version: MOVED_VERSION, artifacts: {}, }, }, },
            names: ['tools.bun', 'linux-x64', DIGEST_ARGUMENTS[0].argument,],
          },
          {
            what: 'a linux-arm64 artifact with no sha256',
            lock: {
              tools: {
                bun: {
                  version: MOVED_VERSION,
                  artifacts: {
                    'linux-x64': { sha256: X64_DIGEST_STAND_IN, },
                    'linux-arm64': {},
                  },
                },
              },
            },
            names: ['tools.bun', 'linux-arm64', DIGEST_ARGUMENTS[1].argument,],
          },
        ]).map(function toRefusalCase(refusal,) {
          return it({
            name: `refuses ${refusal.what}, naming the row and the value it cannot supply, and leaves the file alone`,
            fn: async function refusesALockWithoutAValue() {
              const outcome = await runProgramInFolder({
                files: [
                  { name: LOCK_NAME, text: `${JSON.stringify(refusal.lock, null, 2,)}\n`, },
                  { name: DOCKERFILE_NAME, text: committedText, },
                ],
              },);
              expect(outcome.succeeded,).toBe(false,);
              for (const name of refusal.names) expect(outcome.stderr,).toContain(name,);
              expect(
                outcome.dockerfileBytes.equals(Buffer.from(committedText, 'utf8',),),
              ).toBe(true,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: 'the daily update\'s plan for the bun pin',
      children: [
        it({
          name: `runs \`pants --no-pantsd export-codegen //:chromapm.playwright-dockerfile-bun-pin\`, starting ${CLI_NAME}`,
          fn: async function hasATaskTheUpdateStarts() {
            expect(rootBuild,).toContain(`# task //:${PIN_TASK}\n`,);
            expect(rootBuild,).toContain(`    name="${PIN_TASK.replaceAll(':', '.')}",`);
            expect(rootBuild,)
              .toContain(`runWorkspaceNode('package/monorepo-task/core-exec', '${CLI_NAME}', [])`,);
          },
        },),
        it({
          name: 'lands playwright.Dockerfile in the commit that lands the lock, so the two never move apart',
          fn: async function landsTheFileWithTheLock() {
            const lockGroup = dailyUpdateGroups({
              globalLockPath: join(scratchRoot(), 'toolchain', 'chromapm.lock.json',),
            },)
              .find(function landsTheLock(group,) {
                return selects({ selector: group.owns, repositoryPath: LOCK_NAME, },);
              },);
            expect(lockGroup,).toBeDefined();
            if (lockGroup === undefined) return;
            expect(selects({ selector: lockGroup.owns, repositoryPath: DOCKERFILE_NAME, },),).toBe(true,);
          },
        },),
        it({
          name: 'runs the pin writer in the same step as the lock update, and restores the file when that step fails',
          fn: async function runsInTheLockSteps() {
            const lockGroup = dailyUpdateGroups({
              globalLockPath: join(scratchRoot(), 'toolchain', 'chromapm.lock.json',),
            },)
              .find(function landsTheLock(group,) {
                return selects({ selector: group.owns, repositoryPath: LOCK_NAME, },);
              },);
            expect(lockGroup,).toBeDefined();
            if (lockGroup === undefined) return;
            const updateSteps = lockGroup.steps.filter(function updatesTheLock(step,) {
              return step.commands.some(function isTheUpdate(command,) {
                return command.argv.includes('//:chromapm.update',);
              },);
            },);
            expect(updateSteps,).toHaveLength(1,);
            const [step] = updateSteps;
            if (step === undefined) return;
            expect(
              step.commands.some(function writesThePin(command,) {
                return command.argv.includes('//:chromapm.playwright-dockerfile-bun-pin',);
              },),
            ).toBe(true,);
            expect(selects({ selector: step.touches, repositoryPath: DOCKERFILE_NAME, },),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
