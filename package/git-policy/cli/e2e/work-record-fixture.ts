/**
 Observation of the after-commit work records a landed commit leaves for the service.

 The wrapper writes a `push-<oid>-<branch digest>` record under `monochromatic-git-policy-cli/work/pending` once a commit has landed and before it wakes the
 service, so the record is the earliest durable trace of a landing that a harness can watch from outside.
 It moves through `claimed` to `done` or `failed` as the service works.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setInterval as ticks, } from 'node:timers/promises';

import type { RunningProcess, } from './process-fixture.ts';
import type { ScenarioRepository, } from './repository-fixture.ts';

//region Constants

/**
 Longest wait for a record, in milliseconds.
 */
export const RECORD_TIMEOUT_MS = 60_000;

/**
 Pause between two polls, in milliseconds.
 */
const POLL_MILLISECONDS = 1;

/**
 Every state a record passes through, in order.
 */
const STATES: readonly string[] = [
  'pending',
  'claimed',
  'done',
  'failed',
];

//endregion Constants

/**
 Lowercase hex characters in the service's branch suffix.
 Matches `BRANCH_DIGEST_LENGTH` in `work_item_ids_and_names.rs`.
 */
const BRANCH_DIGEST_LENGTH = 16;

/**
 Build the suffix of a push job for this scenario's local branch.
 The service hashes the full reference name including its namespace.

 @param branch - local branch name from scenario setup

 @returns suffix distinguishing two pushes of the same object

 @example
 ```ts
 pushBranchSuffix('main');
 ```
 */
export function pushBranchSuffix(branch: string,): string {
  /**
   Full digest before applying the service's filename limit.
   */
  const digest = createHash('sha256',)
    .update(`refs/heads/${branch}`,)
    .digest('hex',);
  return `-${digest.slice(
    0,
    BRANCH_DIGEST_LENGTH,
  )}`;
}

/**
 Identify the exact push whose claim the service must recover.

 @param branch - determines which destination owns the work

 @param commit - landed object to observe

 @returns work item ID without the temporary claim holder

 @example
 ```ts
 pushRecordId({ branch: 'work', commit });
 ```
 */
export function pushRecordId({
  branch,
  commit,
}: Readonly<{
  branch: string;
  commit: string;
}>,): string {
  return `push-${commit}${pushBranchSuffix(branch,)}`;
}


//region Observation

/**
 Lists the push records in the given states.

 @param repository - scenario repository

 @param states - work directories to list, every state by default

 @returns record names,
 empty before any commit landed

 @example
 ```ts
 await pushRecordNames({ repository });
 ```
 */
export async function pushRecordNames({
  repository,
  states = STATES,
}: Readonly<{
  repository: Pick<ScenarioRepository, 'branch' | 'gitDir'>;
  states?: readonly string[];
}>,): Promise<readonly string[]> {
  /**
   Keep another branch's push of the same object separate.
   */
  const suffix = pushBranchSuffix(repository.branch,);
  return (await Promise.all(states.map(async function listState(state,) {
    try {
      return await readdir(join(
        repository.gitDir,
        'monochromatic-git-policy-cli',
        'work',
        state,
      ),);
    }
    catch (error: unknown) {
      // The work directory appears with the first landing.
      if (Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT'))
        return [];
      throw error;
    }
  },),)).flat()
    .filter(function isPush(name,) {
      /**
       Claimed names append the holder after a tilde.
       */
      const [id,] = name.split(
        '~',
        1,
      );
      return (id !== undefined) && id.startsWith('push-',)
        && id.endsWith(suffix,);
    },);
}

/**
 Waits for the landing or a live service claim.
 A committed client's exit tells us nothing about whether the service has claimed a pending job.

 @param repository - scenario repository

 @param observation - client lifetime for landing or service state for a claim

 @returns `record` when one appeared,
 `settled` when the client finished before a landing or the service finished before a claim was observed,
 `timeout` otherwise

 @example
 ```ts
 await waitForPushRecord({ repository, running: victim.running });
 ```
 */
export async function waitForPushRecord(observation: Readonly<{
  repository: Pick<ScenarioRepository, 'branch' | 'gitDir'>;
}> & (Readonly<{ running: Pick<RunningProcess, 'isSettled'>; }> | Readonly<{ until: 'claimed'; }>),): Promise<'record' | 'settled' | 'timeout'> {
  /** Only the claim observation can outlive its client. */
  const { repository, } = observation;
  /** Any landing state is enough for a client kill. */
  const states = 'until' in observation ? ['claimed',] : STATES;
  /**
   When the wait ends.
   */
  const deadline = Date.now() + RECORD_TIMEOUT_MS;
  for await (const _tick of ticks(POLL_MILLISECONDS,)) {
    /**
     Whether a record is there, read after the wrapper's state was read:
     the wrapper can exit between a look at the records and a look at the process,
     and a record the service claimed in that gap exists by the time the process is seen to have ended.
     */
    const settled = 'running' in observation ? observation.running.isSettled() : (await pushRecordNames({
      repository,
      states: ['done', 'failed',],
    },)).length > 0;
    if ((await pushRecordNames({
      repository,
      states,
    },)).length > 0)
      return 'record';
    if (settled)
      return 'settled';
    if (Date.now() >= deadline)
      return 'timeout';
  }
  return 'timeout';
}

/**
 Reads the tip of the scenario's branch from its loose reference file.
 The service moves the branch with `update-ref`, which writes the loose file,
 so a read of the file is far quicker than starting Git and sees the move as soon as it happens.

 @param repository - scenario repository

 @returns the commit ID the branch names

 @example
 ```ts
 await readBranchTip(repository);
 ```
 */
export async function readBranchTip(repository: ScenarioRepository,): Promise<string> {
  return (await readFile(
    join(
      repository.commonDir,
      'refs',
      'heads',
      repository.branch,
    ),
    'utf8',
  )).trim();
}

/**
 Waits until the branch moved off a commit or the wrapper settled.

 @param repository - scenario repository

 @param from - the tip before the commit started

 @param running - the wrapper process

 @returns `moved` when the branch names another commit,
 `settled` when the wrapper ended first,
 `timeout` otherwise

 @example
 ```ts
 await waitForBranchMove({ repository, from: head, running: victim.running });
 ```
 */
export async function waitForBranchMove({
  repository,
  from,
  running,
}: Readonly<{
  repository: ScenarioRepository;
  from: string;
  running: Pick<RunningProcess, 'isSettled'>;
}>,): Promise<'moved' | 'settled' | 'timeout'> {
  /**
   When the wait ends.
   */
  const deadline = Date.now() + RECORD_TIMEOUT_MS;
  for await (const _tick of ticks(POLL_MILLISECONDS,)) {
    if (await readBranchTip(repository,) !== from)
      return 'moved';
    if (running.isSettled())
      return 'settled';
    if (Date.now() >= deadline)
      return 'timeout';
  }
  return 'timeout';
}

/**
 Where one work item is in the work directories.
 */
export type WorkRecordPlacement = Readonly<{
  /**
   Work directory holding the record.
   */
  state: string;
  /**
   File name, which a claim extends with the claiming service's token and clock reading.
   */
  name: string;
  /**
   How many times the service took the item back from a holder that did not renew its claim,
   which the service writes into the record each time;
   absent when the file holds no such count.
   */
  tries?: number;
}>;

/**
 Reads the `tries` count of a work record's text.

 @param text - the record, one JSON line

 @returns `{ tries }` when the record holds a numeric count, an empty object otherwise, ready to spread into a placement

 @throws the parser's error for any failure other than text that is not JSON

 @example
 ```ts
 triesOf('{"tries":1}\n'); // => { tries: 1 }
 ```
 */
function triesOf(text: string,): Readonly<{ tries?: number; }> {
  try {
    /**
     The parsed record.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) === 'object') && (parsed !== null)
      && ('tries' in parsed)
      && ((typeof parsed.tries) === 'number'))
      return { tries: parsed.tries, };
    return {};
  }
  catch (error: unknown) {
    // A record that is not JSON has no count; the caller reports the placement without it.
    if (error instanceof SyntaxError)
      return {};
    throw error;
  }
}

/**
 Finds every file of one work item in every work directory.

 @param repository - scenario repository

 @param id - the item's id, its kind and the landed commit joined by a hyphen

 @returns one placement per file; a claim's file name starts with the id and a tilde

 @example
 ```ts
 await workRecordPlacements({ repository, id: pushRecordId({ branch: repository.branch, commit: oid }) });
 ```
 */
export async function workRecordPlacements({
  repository,
  id,
}: Readonly<{
  repository: Pick<ScenarioRepository, 'gitDir'>;
  id: string;
}>,): Promise<readonly WorkRecordPlacement[]> {
  return (await Promise.all(STATES.map(async function placementsIn(state,) {
    /**
     Work directory of the state.
     */
    const directory = join(
      repository.gitDir,
      'monochromatic-git-policy-cli',
      'work',
      state,
    );
    try {
      return await Promise.all((await readdir(directory,))
        .filter(function isItem(name,) {
          return (name === id) || name.startsWith(`${id}~`,);
        },)
        .map(async function placement(name,) {
          /**
           The count the record holds, as a `tries` property, or no property when it holds none.
           */
          const tries = triesOf(await readFile(
            join(
              directory,
              name,
            ),
            'utf8',
          ),);
          return {
            state,
            name,
            ...tries,
          };
        },),);
    }
    catch (error: unknown) {
      // The work directory appears with the first landing.
      if (Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT'))
        return [];
      throw error;
    }
  },),)).flat();
}

//endregion Observation
