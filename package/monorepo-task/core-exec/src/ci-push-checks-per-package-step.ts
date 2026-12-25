/**
 What the steps that test packages one by one share: the moment a leg stops starting packages, and the state token its
 record step carries.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import {
  encodePackageRecordState,
  PACKAGE_RECORD_STATE_PREFIX,
} from './ci-push-checks-per-package-record-state.ts';
import {
  shardTokenOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';
import {
  appendToRunnerFile,
  failWith,
} from './github-actions-step-support.ts';

/**
 How many milliseconds one minute holds.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 The moment after which this leg starts no further package.

 @param startedAt - when the step started

 @returns the moment, or no limit when `START_LIMIT_MINUTES` is unset

 @throws {@link StepExitError} With status 1 when `START_LIMIT_MINUTES` is no number of minutes

 @example
 ```ts
 startDeadlineOf(Date.now());
 ```
 */
export function startDeadlineOf(startedAt: number,): number {
  /**
   The workflow's limit, as text.
   */
  const text = process.env
    .START_LIMIT_MINUTES
    ?? '';
  if (text === '') return Number.POSITIVE_INFINITY;
  /**
   The limit as a number of minutes.
   */
  const minutes = Number(text,);
  if ((!Number.isFinite(minutes,)) || (minutes <= 0)) {
    failWith({
      message: `::error::START_LIMIT_MINUTES is not a number of minutes: ${text}`,
      status: 1,
    },);
  }
  return startedAt + (minutes * MILLISECONDS_PER_MINUTE);
}

/**
 Writes the state token one leg's record step carries: the packages that are red, and which part of the matrix the leg is,
 and for a manual run the packages the leg looked at.

 @param redPackages - the leg's red packages

 @param shard - the leg

 @param looked - the packages the leg was given, named for a manual run alone

 @example
 ```ts
 await publishRedState({ redPackages: [], shard: { index: 1, total: 1 } });
 ```
 */
export async function publishRedState({
  redPackages,
  shard,
  looked = [],
}: {
  readonly redPackages: readonly string[];
  readonly shard: PackageShard;
  readonly looked?: readonly string[];
},): Promise<void> {
  if ((process.env
    .GITHUB_OUTPUT
    ?? '') === '') return;
  /**
   The token that names this leg's part of the matrix.
   */
  const partToken = shardTokenOf({ shard, },);
  /**
   What a manual run's leg looked at, spelled like the red list, without its prefix.
   */
  const spelled = encodePackageRecordState(looked,)
    .slice(PACKAGE_RECORD_STATE_PREFIX.length,);
  /**
   The token that names it, empty for a run that names nothing.
   */
  const lookedToken = looked.length === 0 ? '' : `looked=${spelled}`;
  /**
   The tokens, the absent ones left out.
   */
  const tokens = [
    encodePackageRecordState(redPackages,),
    partToken,
    lookedToken,
  ].filter(function isPresent(token: string,): boolean {
    return token !== '';
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `record-state=${tokens.join(' ',)}\n`,
  },);
}
