/**
 Reads a check's matrix for the shard numbers of its Namespace legs, for the status job.

 Imports only sibling modules that import `node:` builtins, because the status job runs it with the runner's own Node.

 @module
 */

import { MOST_NAMESPACE_LEGS, } from './ci-push-checks-where-the-rust-jobs-run.ts';

//region The words the matrix is read with

/**
 The key the plan's answers name one check's decision under.
 */
export const RUNS_KEY_LEAD = 'check-';

/**
 The key the plan's answers name a sharded check's matrix under, as its last part.
 */
export const MATRIX_KEY_TAIL = '-matrix';

//endregion The words the matrix is read with

//region Reading the Namespace legs

/**
 What reading a check's matrix answered: the shard numbers of its Namespace legs, or what could not be read.
 */
export type NamespaceLegsRead =
  | {
    readonly read: true;
    readonly shards: readonly number[];
  }
    | {
      readonly read: false;
      readonly problem: string;
    };

/**
 The shard numbers the plan's matrix marks as Namespace legs for a check.

 @param plan - the plan's answers

 @param id - the check's id

 @returns each Namespace leg's shard number, or what could not be read

 @example
 ```ts
 legShardsOf({ plan, id: 'rust-tests' }); // { read: true, shards: [1, 2] }
 ```
 */
export function legShardsOf({
  plan,
  id,
}: {
  readonly plan: Readonly<Record<string, string>>;
  readonly id: string;
},): NamespaceLegsRead {
  /**
   The plan's matrix text for this check.
   */
  const text = plan[`${RUNS_KEY_LEAD}${id}${MATRIX_KEY_TAIL}`];
  if (text === undefined) return {
    read: false,
    problem: `the plan wrote no check-${id}-matrix`,
  };
  try {
    /**
     The matrix as the plan wrote it.
     */
    const parsed: unknown = JSON.parse(text,);
    if (!Array.isArray(parsed,)) return {
      read: false,
      problem: `the plan's check-${id}-matrix is not a JSON list`,
    };
    /**
     The Namespace legs' shard numbers read so far.
     */
    const shards: number[] = [];
    for (const leg of parsed as readonly unknown[]) {
      if (((typeof leg) !== 'object')
        || (leg === null)
        || (!('namespace' in leg))
        || (!('shard' in leg))) continue;
      /**
       Whether this leg runs on a Namespace machine, as the matrix wrote it.
       */
      const namespace: unknown = leg.namespace;
      if (namespace !== true) continue;
      /**
       The shard number this leg names, as the matrix wrote it.
       */
      const shard: unknown = leg.shard;
      if (((typeof shard) !== 'number')
        || (!Number.isSafeInteger(shard,))
        || (shard < 1)) {
        return {
          read: false,
          problem: `a Namespace leg of check-${id}-matrix names no shard number`,
        };
      }
      shards.push(shard,);
    }
    if (shards.length > MOST_NAMESPACE_LEGS) return {
      read: false,
      problem: `its matrix names ${String(shards.length,)} Namespace legs, more than the ${String(MOST_NAMESPACE_LEGS,)} the workflow publishes outcomes for`,
    };
    return {
      read: true,
      shards,
    };
  }
  catch (error) {
    return {
      read: false,
      problem: `the plan's check-${id}-matrix could not be read: ${String(error,)}`,
    };
  }
}

//endregion Reading the Namespace legs
