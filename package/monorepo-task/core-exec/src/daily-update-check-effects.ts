/**
 The real effects of the daily update's report of GitHub's checks: file texts at a commit, history questions, `gh`, the
 record of the run before and the list of issues kept for the next run.

 @module
 */

import spawn from 'nano-spawn';
import { spawn as spawnChild, } from 'node:child_process';
import { once, } from 'node:events';
import { homedir, } from 'node:os';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { GH_CALL_TIMEOUT_MS, } from './daily-update-check-bounds.ts';
import {
  changedPathsBetweenCommits,
  changedPathsOfOneCommit,
} from './daily-update-check-git.ts';
import { readCommitsBetween, } from './daily-update-effects.ts';
import {
  type CheckState,
  readCheckState,
  writeCheckState,
} from './daily-update-check-state.ts';
import {
  GITHUB_CHECKS_STATE_PATH,
  PENDING_ISSUES_PATH,
} from './cache-folder-paths.ts';
import type {
  CheckEffects,
  GhRequest,
  GhResult,
  RenderedIssue,
} from './daily-update-package-check-types.ts';

/**
 Repository-relative path of the file that keeps the issues an earlier run could not publish.
 */
export { PENDING_ISSUES_PATH, } from './cache-folder-paths.ts';

/**
 Repository-relative path of the file that keeps what the run before read of GitHub's checks.
 */
export { GITHUB_CHECKS_STATE_PATH, } from './cache-folder-paths.ts';

/**
 Environment `gh` runs with: it reads its own credentials, never asks a question, and never looks for an update.
 `GIT_ASKPASS` is set and empty and `GIT_TERMINAL_PROMPT` is zero so no Git credential prompt can appear either.
 */
export const GH_ENVIRONMENT: Readonly<Record<string, string>> = {
  GH_PROMPT_DISABLED: '1',
  GH_NO_UPDATE_NOTIFIER: '1',
  GIT_ASKPASS: '',
  GIT_TERMINAL_PROMPT: '0',
};

/**
 Runs `gh` with a time bound, sending a text on standard input.

 @param request - arguments and standard input

 @param directory - working directory where `gh` resolves the repository if necessary

 @param destination - GitHub repository determined before an independent checkout failure

 @returns what `gh` answered

 @throws Error when `gh` cannot start

 @example
 ```ts
 const answer = await runGh({ request: { args: ['issue', 'list',], stdin: '', }, directory: '/r', },);
 ```
 */
export async function runGh({
  request,
  directory,
  destination = '',
}: {
  readonly request: GhRequest;
  readonly directory: string;
  readonly destination?: string;
},): Promise<GhResult> {
  /**
   The `gh` process.
   */
  const child = spawnChild(
    'gh',
    [...request.args,],
    {
      cwd: directory,
      env: {
        ...process.env,
        ...GH_ENVIRONMENT,
        ...(destination === '' ? {} : { GH_REPO: destination, }),
      },
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
      timeout: GH_CALL_TIMEOUT_MS,
      killSignal: 'SIGKILL',
    },
  );
  /**
   Output collected so far.
   */
  const collected = {
    stdout: '',
    stdoutBytes: [] as Buffer[],
    stderr: '',
  };
  child.stdout
    .on(
    'data',
    function keepOut(chunk: Buffer,) {
      if (request.binary === true) collected.stdoutBytes.push(chunk,);
      else collected.stdout += chunk.toString('utf8',);
    },
    );
  child.stderr
    .on(
    'data',
    function keepErr(chunk: Buffer,) {
      collected.stderr += chunk.toString('utf8',);
    },
    );
  // An error on standard input (gh exited before reading it all) is reported by the exit status; the text is kept.
  child.stdin
    .on(
    'error',
    function keepInputError(error,) {
      collected.stderr += `standard input: ${String(error,)}\n`;
    },
    );
  child.stdin
    .end(request.stdin,);
  await once(
    child,
    'close',
  );
  return {
    exitCode: child.exitCode ?? (-1),
    stdout: collected.stdout,
    ...(request.binary === true ? { stdoutBytes: new Uint8Array(Buffer.concat(collected.stdoutBytes,),), } : {}),
    stderr: child.signalCode === null
      ? collected.stderr
      : `${collected.stderr}gh was stopped by ${child.signalCode} after its time bound`,
  };
}

/**
 Whether a value has every part of a rendered issue.

 @param value - a value from the parsed file

 @returns true when it is a rendered issue

 @example
 ```ts
 isRenderedIssue({ marker: 'm', title: 't', body: 'b', comment: 'c', labels: [], },); // true
 ```
 */
export function isRenderedIssue(value: unknown,): value is RenderedIssue {
  return ((typeof value) === 'object') && (value !== null)
    && ('marker' in value)
    && ((typeof value.marker) === 'string')
    && ('title' in value)
    && ((typeof value.title) === 'string')
    && ('body' in value)
    && ((typeof value.body) === 'string')
    && ('comment' in value)
    && ((typeof value.comment) === 'string')
    && ('labels' in value)
    && Array.isArray(value.labels,);
}

/**
 Reads the issues an earlier run kept.

 @param path - absolute path of the file

 @returns the issues, none when the file does not exist or is not a list

 @example
 ```ts
 const issues = await readPending('/r/.cache/chromapm-daily-update-pending-issues.json',);
 ```
 */
export async function readPending(path: string,): Promise<readonly RenderedIssue[]> {
  try {
    /**
     The parsed file.
     */
    const parsed: unknown = JSON.parse(await readFile(
      path,
      'utf8',
    ),);
    return Array.isArray(parsed,) ? parsed.filter(isRenderedIssue,) : [];
  }
  catch (error) {
    // A missing file is the normal case: no issue is waiting. Any other failure is logged and treated the same.
    if (!((Error.isError(error,)) && ('code' in error)
      && (error.code === 'ENOENT'))) {
      process.stderr
        .write(`daily-update: the pending issues file could not be read, so none is retried: ${String(error,)}\n`,);
    }
    return [];
  }
}

/**
 Reads the text of a repository file at a commit.

 @param repository - absolute repository path

 @param commit - commit

 @param path - repository-relative path

 @returns the text; the empty string when the commit has no such file

 @example
 ```ts
 const lock = await fileAtCommit({ repository: '/r', commit: 'abc', path: 'chromapm.lock.json', },);
 ```
 */
export async function fileAtCommit({
  repository,
  commit,
  path,
}: {
  readonly repository: string;
  readonly commit: string;
  readonly path: string;
},): Promise<string> {
  try {
    return (await spawn(
      'git',
      [
        '-C',
        repository,
        'show',
        `${commit}:${path}`,
      ],
    )).stdout;
  }
  catch (error) {
    // The file does not exist at that commit, which is a normal answer for a path a commit never held.
    process.stderr
      .write(`daily-update: ${path} is not readable at ${commit}: ${String(error,)}\n`,);
    return '';
  }
}

/**
 The status `git merge-base --is-ancestor` exits with for a commit that is not in the history.
 */
const GIT_NOT_AN_ANCESTOR_STATUS = 1;

/**
 The status `git` exits with for a commit the repository does not hold.
 */
const GIT_FATAL_STATUS = 128;

/**
 Whether one commit is in the history of another, or is that commit.

 @param repository - absolute repository path

 @param ancestor - the commit asked about

 @param descendant - the commit whose history is asked

 @param program - the `git` to ask; a test names a stand-in

 @returns true when it is; false when it is not, or the repository holds no such commit

 @throws Error when `git` did not answer the question: it could not start, was ended by a signal or exited otherwise,
 none of which says the commit is not in the history

 @example
 ```ts
 await isAncestorCommit({ repository: '/r', ancestor: 'a', descendant: 'b', },);
 ```
 */
export async function isAncestorCommit({
  repository,
  ancestor,
  descendant,
  program = 'git',
}: {
  readonly repository: string;
  readonly ancestor: string;
  readonly descendant: string;
  readonly program?: string;
},): Promise<boolean> {
  try {
    await spawn(
      program,
      [
        '-C',
        repository,
        'merge-base',
        '--is-ancestor',
        ancestor,
        descendant,
      ],
    );
    return true;
  }
  catch (error) {
    // Git answers "no" with status 1 and an unknown commit with 128; neither is a commit this history holds.
    if (Error.isError(error,) && ('exitCode' in error)
      && ((error.exitCode === GIT_NOT_AN_ANCESTOR_STATUS) || (error.exitCode === GIT_FATAL_STATUS))) {
      process.stderr
        .write(`daily-update: ${ancestor} is not in the history of ${descendant}: ${String(error,)}\n`,);
      return false;
    }
    throw error;
  }
}

/**
 Builds the real effects of the report for a repository.

 @param repository - absolute repository path

 @returns the effects

 @example
 ```ts
 const effects = realCheckEffects('~/Monochromatic',);
 ```
 */
export function realCheckEffects(repository: string,): CheckEffects {
  /**
   Absolute path of the pending issues file.
   */
  const pendingPath = join(
    repository,
    PENDING_ISSUES_PATH,
  );
  /**
   Absolute path of the check state file.
   */
  const statePath = join(
    repository,
    GITHUB_CHECKS_STATE_PATH,
  );
  return {
    fileAt: function fileAt({
      commit,
      path,
    },): Promise<string> {
      return fileAtCommit({
        repository,
        commit,
        path,
      },);
    },
    isAncestor: function isAncestor({
      ancestor,
      descendant,
    },): Promise<boolean> {
      return isAncestorCommit({
        repository,
        ancestor,
        descendant,
      },);
    },
    commitsBetween: function commitsBetween({
      from,
      to,
    },): ReturnType<CheckEffects['commitsBetween']> {
      return readCommitsBetween({
        repository,
        from,
        to,
      },);
    },
    changedPathsBetween: function changedPathsBetween({
      from,
      to,
    },): Promise<readonly string[]> {
      return changedPathsBetweenCommits({
        repository,
        from,
        to,
      },);
    },
    changedPathsOfCommit: function changedPathsOfCommit({ commit, },): Promise<readonly string[]> {
      return changedPathsOfOneCommit({
        repository,
        commit,
      },);
    },
    temporaryRoot: join(
      homedir(),
      'temp',
      'agent',
    ),
    readCheckState: function readCheckStateEffect(): Promise<CheckState> {
      return readCheckState(statePath,);
    },
    writeCheckState: function writeCheckStateEffect(state,): Promise<void> {
      return writeCheckState({
        path: statePath,
        state,
      },);
    },
    gh: function gh(request,): Promise<GhResult> {
      return runGh({
        request,
        directory: repository,
      },);
    },
    readPendingIssues: function readPendingIssues(): Promise<readonly RenderedIssue[]> {
      return readPending(pendingPath,);
    },
    writePendingIssues: async function writePendingIssues(issues,): Promise<void> {
      await mkdir(
        dirname(pendingPath,),
        { recursive: true, },
      );
      await writeFile(
        pendingPath,
        `${JSON.stringify(
          issues,
          undefined,
          2,
        )}\n`,
      );
    },
  };
}
