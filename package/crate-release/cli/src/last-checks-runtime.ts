/**
 The real programs behind the last-checks report: `gh` for GitHub, `gh run download` for artifact logs, and `git` to
 count the package's commits after a checked commit. Every failure becomes a miss or a failed result, so no release
 preparation stops on this report.

 @module
 */

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  defaultLastChecksGithubSeconds,
  ghProgram,
  gitProgram,
  millisecondsPerSecond,
  scratchSegments,
} from './constants.ts';
import {
  oneLine,
} from './last-check-github-answers.ts';
import {
  reportLastChecks,
} from './last-checks-report.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import type { ReleaseCheckSpec, } from './release-checks.ts';
import {
  type ProgramCall,
  type ProgramResult,
  spawnProgram,
} from './run-program.ts';

/**
 Permission bits of the scratch directory: the owner only, as trust checks require.
 */
const privateDirectoryMode = 0o700;

/**
 Run one program call and capture its output.

 @param call - program, arguments and working directory

 @returns how the call ended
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

/**
 Remove a download's scratch folder.

 @param path - absolute path of the scratch folder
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

/**
 Read one file from an artifact by downloading the artifact to a private scratch folder and removing it again.

 @param runId - the run

 @param artifact - artifact name

 @param file - file inside the artifact

 @param root - repository root

 @param repo - optional repository

 @param timeoutMilliseconds - time bound for the download

 @returns the file's text, or why it is gone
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
  readonly repo?: string;
  readonly timeoutMilliseconds: number;
}): Promise<Lookup<string>> {
  try {
    /**
     Parent scratch folder under the home directory.
     */
    const scratch = join(
      homedir(),
      ...scratchSegments,
    );
    await mkdir(
      scratch,
      {
        recursive: true,
        mode: privateDirectoryMode,
      },
    );
    /**
     Scratch folder of this download.
     */
    const temporary = await mkdtemp(join(
      scratch,
      'crate-release-check-',
    ));
    try {
      /**
       How `gh run download` ended.
       */
      const result = await spawnProgram({
        program: ghProgram,
        args: [
          'run',
          'download',
          runId,
          `--name=${artifact}`,
          `--dir=${temporary}`,
          ...(repo === undefined ? [] : [`--repo=${repo}`]),
        ],
        cwd: root,
        capture: true,
        timeoutMilliseconds,
      });
      if (result.status !== 0) {
        await removeScratchFolder(temporary);
        return missingValue(`artifact ${JSON.stringify(artifact)} could not be downloaded: ${
          oneLine(result.stderr) === '' ? `gh exited with status ${String(result.status)}` : oneLine(result.stderr)
        }`);
      }
      /**
       The file's text.
       */
      const text = await readFile(
        join(
          temporary,
          file,
        ),
        'utf8',
      );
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

/**
 Count commits of the crate that came after a commit, up to the target commit.

 @param commit - commit the check looked at

 @param target - release target commit

 @param crateDirectory - repository-relative crate directory

 @param root - repository root

 @param timeoutMilliseconds - time bound for git

 @returns the count, or why git could not give it
 */
async function countCommitsInHistory({
  commit,
  target,
  crateDirectory,
  root,
  timeoutMilliseconds,
}: {
  readonly commit: string;
  readonly target: string;
  readonly crateDirectory: string;
  readonly root: string;
  readonly timeoutMilliseconds: number;
}): Promise<Lookup<number>> {
  try {
    /**
     How `git rev-list --count` ended.
     */
    const result = await spawnProgram({
      program: gitProgram,
      args: [
        'rev-list',
        '--count',
        `${commit}..${target}`,
        '--',
        crateDirectory,
      ],
      cwd: root,
      capture: true,
      timeoutMilliseconds,
    });
    if (result.status !== 0)
      return missingValue(`git could not count the commits after ${commit}: ${
        oneLine(result.stderr) === '' ? `git exited with status ${String(result.status)}` : oneLine(result.stderr)
      }`);
    /**
     What git printed on standard output.
     */
    const output = result.stdout;
    /**
     The count git printed.
     */
    const trimmed = output.trim();
    /**
     The count as a number.
     */
    const count = Number(trimmed);
    if ((!Number.isInteger(count)) || (count < 0))
      return missingValue(`git printed no commit count for ${commit}..${target}`);
    return foundValue(count);
  }
  catch (error) {
    return missingValue(`git could not count the commits after ${commit}: ${oneLine(caughtValueText(error))}`);
  }
}

/**
 Run the report for one crate's checks against the real repository and GitHub.

 @param root - repository root

 @param repo - optional repository

 @param targetCommit - commit whose history counts commits after the check

 @param crateDirectory - repository-relative crate directory

 @param checks - the crate's release checks

 @param print - line printer

 @example
 ```ts
 reportLastChecksForCrate();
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
   Milliseconds of this report's GitHub time bound.
   */
  const timeoutMilliseconds = defaultLastChecksGithubSeconds * millisecondsPerSecond;
  await reportLastChecks({
    checks,
    root,
    ...(repo === undefined ? {} : { repo }),
    ...(targetCommit === undefined ? {} : { targetCommit }),
    run: runProgram,
    readArtifact: async function readArtifact(input) {
      return await readArtifactFile({
        ...input,
        root,
        ...(repo === undefined ? {} : { repo }),
        timeoutMilliseconds,
      });
    },
    countCommitsAfter: async function countCommitsAfter(input) {
      return await countCommitsInHistory({
        ...input,
        crateDirectory,
        root,
        timeoutMilliseconds,
      });
    },
    print,
  });
}
