/**
 A commit on main in the main checkout, under the same lock a landing takes: the named paths only, with the given subject, then
 the commit's hash and subject. The printed words are the scratch script's.

 @module
 */

import {
  type Report,
  withoutTerminalColors,
} from './landing-report.ts';
import {
  type GitRunner,
  WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
} from './worktree-of-a-run.ts';

/**
 How many trailing characters of a failed commit's output the line shows.
 */
const COMMIT_FAILURE_CHARACTERS = 600;

/**
 Commits named paths in the main checkout.

 @param subject - the commit's subject

 @param paths - the paths to commit, named explicitly

 @param checkoutFolder - the main checkout

 @param git - how one git question is run

 @param report - where the lines go

 @returns the status the commit exited with

 @example
 ```ts
 const status = await commitOnMain({ subject: 'docs(x): a line', paths: ['README.md'], checkoutFolder: '/repo', git, report, });
 ```
 */
export async function commitOnMain({
  subject,
  paths,
  checkoutFolder,
  git,
  report,
}: {
  readonly subject: string;
  readonly paths: readonly string[];
  readonly checkoutFolder: string;
  readonly git: GitRunner;
  readonly report: Report;
},): Promise<number> {
  /**
   What `git commit` answered.
   */
  const committed = await git({
    folder: checkoutFolder,
    words: [
      'commit',
      '--quiet',
      '--message',
      subject,
      '--',
      ...paths,
    ],
    timeoutMilliseconds: WORKTREE_CLEAR_TIMEOUT_MILLISECONDS,
  },);
  /**
   What it printed, without terminal colour codes.
   */
  const output = withoutTerminalColors(`${committed.stdout}${committed.stderr}`,);
  report(`commit exit ${String(committed.status,)} ${(committed.status === 0) ? '' : output.slice(-COMMIT_FAILURE_CHARACTERS,)}\n`,);
  /**
   What `git log` printed for the newest commit.
   */
  const logged = await git({
    folder: checkoutFolder,
    words: [
      'log',
      '--max-count=1',
      '--format=%h %s',
    ],
  },);
  report(`${logged.stdout
    .trim()}\n`,);
  return committed.status;
}
