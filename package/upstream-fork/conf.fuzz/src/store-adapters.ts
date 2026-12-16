/**
 Store adapter facade exposing one uniform operation surface over this package's
 fork and upstream `conf`,
 so the same generated operation sequence can drive both.
 
 @module
 */

export {
  type ErrorBase,
  type OperationOutcome,
  type StoreObservation,
  createTempStoreDir,
  jsonClone,
} from './store-adapter-runner.ts';
export { runOnFork, } from './store-adapter-fork.ts';
export { runOnUpstream, } from './store-adapter-upstream.ts';
