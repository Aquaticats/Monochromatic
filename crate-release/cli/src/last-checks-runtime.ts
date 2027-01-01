/* oxlint-disable stylistic/chain-per-line, stylistic/no-mixed-operators, stylistic/argument-per-line -- compact runtime wiring of the report. */
/**
 The real programs behind the last-checks report: `gh` for GitHub through the package's rate-limit waiter, `gh run
 download` for artifact logs, and `git rev-parse` only for the local target commit when none is given.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

import { askGithubWithinItsRateLimit, } from './ask-github-within-its-rate-limit.ts';
import { isObjectName, } from './commit-request.ts';
import {
  defaultLastChecksGithubSeconds,
  ghProgram,
  gitProgram,
  millisecondsPerSecond,
  scratchSegments,
} from './constants.ts';
import { reportLastChecks, } from './last-checks-report.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import type { ReleaseCheckSpec, } from './release-checks.ts';
import { oneLine, } from './release-check-logs.ts';
import {
  type ProgramCall,
  type ProgramResult,
  spawnProgram,
} from './run-program.ts';

/**

 Permission bits of the scratch directory.

 */
const privateDirectoryMode = 0o700;

/** Wait the given time.

 @param milliseconds - how long to wait

 @example
 ```ts
 await sleepFor(10);
 ```
 */
async function sleepFor(milliseconds: number): Promise<void> {
  await sleep(milliseconds);
}

/** Run one program call capturing output.

 @param call - program call

 @returns how the call ended

 @example
 ```ts
 await runProgram({ program: 'gh', args: ['--version'], cwd: '/r' });
 ```
 */
async function runProgram(call: ProgramCall): Promise<ProgramResult> {
  try {
    return await spawnProgram({
      ...call,
      capture: true,
    });
  }
  catch (error) {
    return {
      status: 1,
      stdout: '',
      stderr: caughtValueText(error),
    };
  }
}

/** Remove a scratch folder.

 @param path - absolute path

 @example
 ```ts
 await removeScratchFolder('/tmp/x');
 ```
 */
async function removeScratchFolder(path: string): Promise<void> {
  await rm(
    path,
    {
      recursive: true,
      force: true,
    },
  );
}

/** Read one artifact file through gh run download.

 @param runId - run identifier

 @param artifact - artifact name

 @param file - file inside the artifact

 @param root - repository root

 @param repo - repository owner/name

 @param timeoutMilliseconds - time bound

 @returns the file text, or why it is gone

 @example
 ```ts
 await readArtifactFile({ runId: '1', artifact: 'logs', file: 'a.log', root: '/r', repo: 'o/r', timeoutMilliseconds: 1000 });
 ```
 */
async function readArtifactFile({
  runId,
  artifact,
  file,
  root,
  repo,
  timeoutMilliseconds,
}: {
  readonly runId: string;
  readonly artifact: string;
  readonly file: string;
  readonly root: string;
  readonly repo: string;
  readonly timeoutMilliseconds: number;
}): Promise<Lookup<string>> {
  try {
    /**
     scratch.
     */
    const scratch = join(homedir(), ...scratchSegments);
    await mkdir(scratch, {
      recursive: true,
      mode: privateDirectoryMode,
    });
    /**
     temporary.
     */
    const temporary = await mkdtemp(join(scratch, 'crate-release-check-'));
    try {
      /**
       result.
       */
      const result = await spawnProgram({
        program: ghProgram,
        args: [
          'run',
          'download',
          runId,
          `--name=${artifact}`,
          `--dir=${temporary}`,
          `--repo=${repo}`,
        ],
        cwd: root,
        capture: true,
        timeoutMilliseconds,
      });
      if (result.status !== 0) {
        await removeScratchFolder(temporary);
        return missingValue(`artifact ${JSON.stringify(artifact)} is gone: ${oneLine(result.stderr) === '' ? `gh exited with status ${String(result.status)}` : oneLine(result.stderr)}`);
      }
      /**
       text.
       */
      const text = await readFile(join(temporary, file), 'utf8');
      await removeScratchFolder(temporary);
      return foundValue(text);
    }
    catch (error) {
      await removeScratchFolder(temporary);
      return missingValue(`artifact ${JSON.stringify(artifact)} could not be read: ${oneLine(caughtValueText(error))}`);
    }
  }
  catch (error) {
    return missingValue(`artifact ${JSON.stringify(artifact)} could not be read: ${oneLine(caughtValueText(error))}`);
  }
}

/** Resolve the repository with gh when absent.

 @param root - repository root

 @param repo - optional repository

 @param run - GitHub runner

 @returns the repository, or why gh could not name it

 @example
 ```ts
 await resolveRepo({ root: '/r', run });
 ```
 */
async function resolveRepo({
  root,
  repo,
  run,
}: {
  readonly root: string;
  readonly repo?: string;
  readonly run: (call: ProgramCall) => Promise<ProgramResult>;
}): Promise<Lookup<string>> {
  if (repo !== undefined && repo !== '')
    return foundValue(repo);
  /**
   result.
   */
  const result = await run({
    program: ghProgram,
    args: [
      'repo',
      'view',
      '--json=nameWithOwner',
      '--jq=.nameWithOwner',
    ],
    cwd: root,
  });
  if (result.status !== 0)
    return missingValue(oneLine(result.stderr) === '' ? 'gh could not name the repository' : oneLine(result.stderr));
  /**
   named.
   */
  const named = result.stdout.trim();
  return named === '' ? missingValue('gh named no repository') : foundValue(named);
}

/** Resolve HEAD as the target commit when absent.

 @param root - repository root

 @param targetCommit - optional commit

 @returns the full commit, or why git could not name it

 @example
 ```ts
 await resolveTargetCommit({ root: '/r' });
 ```
 */
async function resolveTargetCommit({
  root,
  targetCommit,
}: {
  readonly root: string;
  readonly targetCommit?: string;
}): Promise<Lookup<string>> {
  if (targetCommit !== undefined && targetCommit !== '')
    return foundValue(targetCommit);
  /**
   result.
   */
  const result = await runProgram({
    program: gitProgram,
    args: [
      'rev-parse',
      'HEAD',
    ],
    cwd: root,
  });
  if (result.status !== 0)
    return missingValue(oneLine(result.stderr) === '' ? 'git rev-parse HEAD failed' : oneLine(result.stderr));
  /**
   commit.
   */
  const commit = result.stdout.trim();
  return isObjectName(commit) ? foundValue(commit) : missingValue('git printed no full commit');
}

/** Run the report for one crate's checks against GitHub and the real checkout.

 @param root - repository root

 @param repo - optional repository

 @param targetCommit - release commit; defaults to HEAD

 @param crateDirectory - crate path in the repository

 @param checks - release checks

 @param print - line printer

 @example
 ```ts
 await reportLastChecksForCrate({ root: '/r', targetCommit, crateDirectory: 'package/a', checks, print: console.log });
 ```
 */
export async function reportLastChecksForCrate({
  root,
  repo,
  targetCommit,
  crateDirectory,
  checks,
  print,
}: {
  readonly root: string;
  readonly repo?: string;
  readonly targetCommit?: string;
  readonly crateDirectory: string;
  readonly checks: readonly ReleaseCheckSpec[];
  readonly print: (line: string) => void;
}): Promise<void> {
  if (checks.length === 0)
    return;
  /**
   deadline.
   */
  const deadline = Date.now() + (defaultLastChecksGithubSeconds * millisecondsPerSecond);
  /**
   boundedRun.

   @param call - input

   @returns the result
   */
  async function boundedRun(call: ProgramCall): Promise<ProgramResult> {
    /**
     remaining.
     */
    const remaining = deadline - Date.now();
    if (remaining <= 0)
      return {
        status: 1,
        stdout: '',
        stderr: `GitHub was not asked past the report's ${String(defaultLastChecksGithubSeconds)} second bound`,
      };
    return await runProgram({
      ...call,
      timeoutMilliseconds: Math.min(call.timeoutMilliseconds ?? remaining, remaining),
    });
  }
  /**
   ask.
   */
  const ask = askGithubWithinItsRateLimit({
    run: boundedRun,
    sleep: sleepFor,
    print,
    retryNoAnswer: false,
  });
  try {
    /**
     resolvedRepo.
     */
    const resolvedRepo = await resolveRepo({
      root,
      ...(repo === undefined ? {} : { repo }),
      run: ask,
    });
    if (!resolvedRepo.found) {
      for (const check of checks)
        print(`last ${check.name}: could not ask GitHub: ${oneLine(resolvedRepo.reason)}`);
      return;
    }
    /**
     resolvedTarget.
     */
    const resolvedTarget = await resolveTargetCommit({
      root,
      ...(targetCommit === undefined ? {} : { targetCommit }),
    });
    if (!resolvedTarget.found) {
      for (const check of checks)
        print(`last ${check.name}: could not ask GitHub: ${oneLine(resolvedTarget.reason)}`);
      return;
    }
    await reportLastChecks({
      checks,
      root,
      repo: resolvedRepo.value,
      targetCommit: resolvedTarget.value,
      crateDirectory,
      run: ask,
      readArtifact: async function readArtifact(input) {
        /**
         remaining.
         */
        const remaining = deadline - Date.now();
        if (remaining <= 0)
          return missingValue(`artifact ${JSON.stringify(input.artifact)} was not read past the report's bound`);
        return await readArtifactFile({
          ...input,
          root,
          repo: resolvedRepo.value,
          timeoutMilliseconds: remaining,
        });
      },
      print,
    });
  }
  catch (error) {
    for (const check of checks)
      print(`last ${check.name}: could not ask GitHub: ${oneLine(caughtValueText(error))}`);
  }
}
