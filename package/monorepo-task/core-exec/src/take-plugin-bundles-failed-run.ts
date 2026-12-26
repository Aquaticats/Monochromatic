/**
 Looking up the newest failed `push-checks` run of a checked out branch.

 Imports only `node:` modules and sibling files that do, because the command may run on a runner's own Node.

 @module
 */

import {
  EVENTS_ONLY_WRITERS_START,
  isRecord,
  parsedAnswerOf,
  PUSH_CHECKS_WORKFLOW,
  runIdentifierOf,
  textFieldOf,
  type TakePluginBundlesProgramRunner,
} from './take-plugin-bundles-programs.ts';

/**
 How many runs the branch's failed-run lookup asks for.
 */
const FAILED_RUN_LIMIT = '20';

/**
 What looking for the newest failed run of a branch answered.
 */
export type NewestFailedRun = {
  /**
   Whether a failed run was found.
   */
  readonly found: boolean;
  /**
   The run number, when one was found.
   */
  readonly runIdentifier: string;
  /**
   Its head commit, when one was found.
   */
  readonly headSha: string;
  /**
   Why the lookup failed, when it did.
   */
  readonly reason: string;
};

/**
 The newest failed `push-checks` run of the checked out branch.

 @param run - program runner

 @param cwd - checkout root

 @param branch - branch name checked out

 @returns the run, no run, or why the lookup failed

 @example
 ```ts
 await newestFailedRunOf({ run, cwd, branch: 'main' });
 ```
 */
export async function newestFailedRunOf({
  run,
  cwd,
  branch,
}: {
  readonly run: TakePluginBundlesProgramRunner;
  readonly cwd: string;
  readonly branch: string;
},): Promise<NewestFailedRun> {
  /**
   The run list answer, newest run first.
   */
  const answer = await run({
    file: 'gh',
    args: [
      'run',
      'list',
      '--workflow',
      PUSH_CHECKS_WORKFLOW,
      '--branch',
      branch,
      '--status',
      'failure',
      '--limit',
      FAILED_RUN_LIMIT,
      '--json',
      'databaseId,event,headSha',
    ],
    cwd,
  },);
  if (answer.status !== 0) {
    /**
     GitHub's own last words, when it wrote any.
     */
    const stderrText = answer.stderr;
    /**
     GitHub's own last words, trimmed.
     */
    const reason = stderrText.trim();
    /**
     The reason after the status, with a colon when GitHub wrote one.
     */
    const detail = reason === '' ? '' : `: ${reason}`;
    return {
      found: false,
      runIdentifier: '',
      headSha: '',
      reason: `gh run list ended with status ${String(answer.status,)}${detail}`,
    };
  }
  /**
   The parsed JSON list.
   */
  const parsed = parsedAnswerOf(answer.stdout,);
  if (!parsed.parsed) {
    return {
      found: false,
      runIdentifier: '',
      headSha: '',
      reason: 'gh run list did not answer JSON',
    };
  }
  /**
   The parsed JSON value.
   */
  const { value, } = parsed;
  if (!Array.isArray(value,)) {
    return {
      found: false,
      runIdentifier: '',
      headSha: '',
      reason: 'gh run list did not answer a JSON list',
    };
  }
  /**
   The newest run that a writer of this repository started, or the first row that is no object.
   */
  const first: unknown = value.find(function mayBeTaken(row: unknown,): boolean {
    if (!isRecord(row,)) return true;
    return EVENTS_ONLY_WRITERS_START.includes(textFieldOf({
      record: row,
      field: 'event',
    },),);
  },);
  if (first === undefined) {
    return {
      found: false,
      runIdentifier: '',
      headSha: '',
      reason: '',
    };
  }
  if (!isRecord(first,)) {
    return {
      found: false,
      runIdentifier: '',
      headSha: '',
      reason: 'gh run list answered a row that was not an object',
    };
  }
  /**
   Its run number.
   */
  const runIdentifier = runIdentifierOf(first,);
  /**
   Its head commit.
   */
  const headSha = textFieldOf({
    record: first,
    field: 'headSha',
  },);
  if ((runIdentifier === '') || (headSha === '')) {
    return {
      found: false,
      runIdentifier: '',
      headSha: '',
      reason: 'gh run list answered a run without its number or head commit',
    };
  }
  return {
    found: true,
    runIdentifier,
    headSha,
    reason: '',
  };
}
