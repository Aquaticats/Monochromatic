/**
 The Git questions one forbidden-strings CI scan asks to find its baseline: which commits the checkout holds, which of
 them this run descends from, how far each sits from its head, and what one commit's own copy of the workflow says.

 These four questions are the whole of what a baseline candidate is judged by, and they are asked through
 {@link BaselineCandidateSource} in `forbidden-strings-scan-baseline.ts`, so the round that reads per-check records
 through the jobs API reuses them unchanged.

 Every answer comes from a `git` this program starts, never from a Git library: the checkout is the runner's, and the
 question is what Git itself answers about it.

 @module
 */

import { runChild, } from './forbidden-strings-scan-child-processes.ts';

/**
 The program name every Git call uses, found on `PATH` as the runner's own Git.
 */
const GIT_PROGRAM = 'git';

/**
 A Git command the scan needed and Git refused, with Git's own words kept beside it.

 The message names the command line and its status, so a failing step says what it asked and what answered, which is what
 `set -euo pipefail` left in the log before.
 */
export class GitCommandError extends Error {
  /**
   The arguments the command was given.
   */
  readonly args: readonly string[];
  /**
   The status Git ended with.
   */
  readonly status: number;

  /**
   Creates the failure.

   @param args - The arguments the command was given

   @param status - The status Git ended with

   @param stderr - What Git printed on standard error
   */
  public constructor(
    {
      args,
      status,
      stderr,
    }: {
      readonly args: readonly string[];
      readonly status: number;
      readonly stderr: string;
    },
  ) {
    super(
      `\`${GIT_PROGRAM} ${args.join(' ',)}\` ended with status ${String(status,)}${stderr === '' ? '' : `: ${stderr.trimEnd()}`}`,
    );
    this.name = 'GitCommandError';
    this.args = args;
    this.status = status;
  }
}

/**
 Runs one Git command and keeps both streams as bytes and text.

 @param args - The arguments, each arriving as one argument whatever bytes it holds

 @param cwd - The checkout the command reads

 @returns The status and the captured streams

 @example
 ```ts
 const outcome = await gitOutcome({ args: ['rev-parse', 'HEAD',], cwd, });
 ```
 */
export async function gitOutcome(
  {
    args,
    cwd,
  }: {
    readonly args: readonly string[];
    readonly cwd: string;
  },
): Promise<GitOutcome> {
  /**
   What the command left behind, both streams captured so a caller can keep a byte-exact listing.
   */
  const outcome = await runChild({
    file: GIT_PROGRAM,
    args,
    cwd,
    stdout: 'capture',
    stderr: 'capture',
  },);
  return {
    status: outcome.status,
    stdout: outcome.stdout,
    stderr: outcome.stderr,
  };
}

/**
 What one Git command left behind.
 */
export type GitOutcome = {
  /**
   The command's exit status.
   */
  readonly status: number;
  /**
   Standard output as bytes, for the record shapes a scan reads and a link's stored target text.
   */
  readonly stdout: Buffer;
  /**
   Standard error as text, for the message a failing command printed.
   */
  readonly stderr: string;
};

/**
 Whether the checkout holds one commit object at all.

 @param commit - The object name to look for

 @param cwd - The checkout

 @returns True when `git cat-file -e <commit>^{commit}` answers 0

 @example
 ```ts
 const present = await commitPresent({ commit: head, cwd, });
 ```
 */
export async function commitPresent(
  {
    commit,
    cwd,
  }: {
    readonly commit: string;
    readonly cwd: string;
  },
): Promise<boolean> {
  /**
   What the lookup left behind; both streams are silent because a missing commit is an ordinary answer here.
   */
  const outcome = await runChild({
    file: GIT_PROGRAM,
    args: [
      'cat-file',
      '-e',
      `${commit}^{commit}`,
    ],
    cwd,
    stdout: 'silence',
    stderr: 'silence',
  },);
  return outcome.status === 0;
}

/**
 Whether one commit is reachable from another, following parents.

 @param ancestor - The commit that may sit in the other's history

 @param descendant - The commit that may descend from it

 @param cwd - The checkout

 @returns True when `git merge-base --is-ancestor` answers 0; its own no-answer of 1 is false

 @example
 ```ts
 const reachable = await commitDescends({ ancestor: candidate, descendant: head, cwd, });
 ```
 */
export async function commitDescends(
  {
    ancestor,
    descendant,
    cwd,
  }: {
    readonly ancestor: string;
    readonly descendant: string;
    readonly cwd: string;
  },
): Promise<boolean> {
  /**
   What the ancestry test left behind, its streams silent because 1 is an answer and not a failure.
   */
  const outcome = await runChild({
    file: GIT_PROGRAM,
    args: [
      'merge-base',
      '--is-ancestor',
      ancestor,
      descendant,
    ],
    cwd,
    stdout: 'silence',
    stderr: 'silence',
  },);
  return outcome.status === 0;
}

/**
 Reads one commit's own copy of a file, without asking the working tree.

 @param commit - The commit whose copy is read

 @param path - The file's path in that commit

 @param cwd - The checkout

 @returns The file's text, or nothing when that commit holds no such file

 @throws {@link GitCommandError} When Git fails for any reason other than the file being absent from that commit

 @example
 ```ts
 const revision = await committedFileText({ commit: candidate, path: '.github/workflows/forbidden-strings.yml', cwd, });
 ```
 */
export async function committedFileText(
  {
    commit,
    path,
    cwd,
  }: {
    readonly commit: string;
    readonly path: string;
    readonly cwd: string;
  },
): Promise<CommittedFile> {
  /**
   The revision to read, as one object name.
   */
  const revision = `${commit}:${path}`;
  /**
   What the read left behind.
   */
  const outcome = await runChild({
    file: GIT_PROGRAM,
    args: [
      'show',
      revision,
    ],
    cwd,
    stdout: 'capture',
    stderr: 'capture',
  },);
  // A commit that predates the file answers `fatal: path '...' does not exist in '<commit>'`, which is the ordinary case
  // for a revision older than the workflow itself: it wrote no workflow, so its push runs certainly did not scan a delta.
  if ((outcome.status !== 0) && (outcome.stderr
    .includes('does not exist in',)
    || outcome.stderr
      .includes('exists on disk, but not in',)))
    return { text: '', };
  if (outcome.status !== 0) {
    throw new GitCommandError({
      args: [
        'show',
        revision,
      ],
      status: outcome.status,
      stderr: outcome.stderr,
    },);
  }
  return { text: outcome.stdout
    .toString('utf8',), };
}

/**
 One commit's copy of a file.
 */
export type CommittedFile = {
  /**
   The file's text; empty when that commit holds no such file.
   */
  readonly text: string;
};

/**
 Counts the commits that separate two commits.

 @param from - The earlier commit

 @param to - The later one

 @param cwd - The checkout

 @returns How many commits `git rev-list --count <from>..<to>` counts

 @throws {@link GitCommandError} When Git cannot count them, or prints something that is not a count

 @example
 ```ts
 const distance = await commitDistance({ from: watermark, to: head, cwd, });
 ```
 */
export async function commitDistance(
  {
    from,
    to,
    cwd,
  }: {
    readonly from: string;
    readonly to: string;
    readonly cwd: string;
  },
): Promise<number> {
  /**
   The arguments of the count, named once so a failure message repeats them exactly.
   */
  const args = [
    'rev-list',
    '--count',
    `${from}..${to}`,
  ] as const;
  /**
   What the count printed.
   */
  const outcome = await gitOutcome({
    args,
    cwd,
  },);
  if (outcome.status !== 0) {
    throw new GitCommandError({
      args,
      status: outcome.status,
      stderr: outcome.stderr,
    },);
  }
  /**
   The number Git printed, and nothing else.
   */
  const printed = outcome.stdout
    .toString('utf8',)
    .trim();
  /**
   The same text read as a number, or `NaN` when Git printed something unexpected.
   */
  const distance = Math.trunc(Number(printed,),);
  if (Number.isNaN(distance,)) {
    throw new GitCommandError({
      args,
      status: outcome.status,
      stderr: `expected a count of commits, and Git printed "${printed}"`,
    },);
  }
  return distance;
}
