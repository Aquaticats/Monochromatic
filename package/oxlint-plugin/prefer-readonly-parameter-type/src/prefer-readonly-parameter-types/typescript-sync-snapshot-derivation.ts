/**
 Snapshot derivation chain for the TypeScript 7 synchronous semantic bridge.

 Split out of `typescript-sync-adapter.ts` so the chain advancing snapshots keeps its own home.

 @module
 */

import type {
  API,
  CreateSnapshotParams,
  Snapshot,
} from 'typescript/sync';

import { NO_SNAPSHOT, } from './semantic-bridge-lifecycle.ts';

//region Snapshot derivation
// The chain that starts from the snapshot the service answers and advances it
// per open, built once and walked.

/**
 Builds the snapshot derivation chain for one source open.

 The chain head starts from the snapshot the service answers and advances with
 every derived snapshot. Keeping the head inside this helper contains its mutation
 at one boundary instead of leaking a function-scope cursor.

 @param api - Live native API client.

 @param first - Snapshot the service answers, or its absence sentinel.

 @returns deriveSnapshot applying opens, closes, and file notifications.
 
 @example
 ```ts
 const derive = snapshotDerivationChain({ api, first: NO_SNAPSHOT });
 ```
 */
export function snapshotDerivationChain({
  api,
  first,
}: {
  readonly api: API;
  readonly first: Snapshot | typeof NO_SNAPSHOT;
},): (params: CreateSnapshotParams) => Snapshot {
  /**
   Newest derived snapshot every later update chains from, starting from the one the service answers.
   */
  let chainedSnapshot: Snapshot | typeof NO_SNAPSHOT = first;
  /**
   Derives the next immutable snapshot from the chained one and keeps it as the new chain head.

   TypeScript 7.1 scopes updates to a snapshot handle (`snapshot.update`) and creates the first one with
   `api.createSnapshot`, where 7.0 rebuilt the shared session on every `api.updateSnapshot` call. Chaining
   reproduces the 7.0 order: each call sees the previous one's opens, closes, and file notifications.

   `ensurePrograms: true` keeps 7.0's eager program rebuilds. 7.1 updates programs lazily by default, and this
   bridge reads `program.getSourceFile` text straight from the snapshot it keeps.

   @param params - Opens, closes, and file notifications to apply.

   @returns derived snapshot holding the applied changes.
   */
  function deriveSnapshot(params: CreateSnapshotParams,): Snapshot {
    /**
     Derived snapshot with program updates forced, chained from the current head.
     */
    const next = chainedSnapshot === NO_SNAPSHOT
      ? api
        .createSnapshot({
          ...params,
          ensurePrograms: true,
        },)
      : chainedSnapshot
        .update({
          ...params,
          ensurePrograms: true,
        },);
    chainedSnapshot = next;
    return next;
  }
  return deriveSnapshot;
}

//endregion Snapshot derivation
