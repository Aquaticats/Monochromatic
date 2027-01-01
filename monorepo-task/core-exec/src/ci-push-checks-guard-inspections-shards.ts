/**
 Sharding for the guard inspections check: how many matrix legs a night starts and which cases each one runs.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { GUARD_INSPECTIONS_CASES_PER_LEG, } from './ci-push-checks-guard-inspections-cases.ts';
import {
  listedFoldersOf,
  shardMatrixOf,
  type PackageShard,
} from './ci-push-checks-per-package-shards.ts';

/**
 The matrix a workflow's `fromJSON` reads for the guard inspections legs.

 @param packages - the plan's case list, or empty when nothing is selected

 @returns one JSON line holding the matrix's legs

 @example
 ```ts
 guardInspectionsShardMatrixOf({ packages: '' }); // '[{"shard":1,"shards":1}]'
 ```
 */
export function guardInspectionsShardMatrixOf({ packages, }: { readonly packages: string; },): string {
  /**
   The selected case tokens.
   */
  const tokens = listedFoldersOf({ packages, },);
  return shardMatrixOf({
    shards: Math.max(
      1,
      Math.ceil(tokens.length / GUARD_INSPECTIONS_CASES_PER_LEG,),
    ),
  },);
}

/**
 The cases one matrix leg runs.

 @param packages - the plan's case list

 @param shard - the matrix leg

 @returns this leg's case tokens

 @example
 ```ts
 guardInspectionsShardTasksOf({ packages: 'a', shard: { index: 1, total: 1 } }); // ['a']
 ```
 */
export function guardInspectionsShardTasksOf({
  packages,
  shard,
}: {
  readonly packages: string;
  readonly shard: PackageShard;
},): readonly string[] {
  /**
   The selected case tokens, in the plan's order.
   */
  const tokens = listedFoldersOf({ packages, },);
  /**
   Where this leg's first case stands.
   */
  const start = (shard.index - 1) * GUARD_INSPECTIONS_CASES_PER_LEG;
  return tokens.slice(
    start,
    start + GUARD_INSPECTIONS_CASES_PER_LEG,
  );
}
