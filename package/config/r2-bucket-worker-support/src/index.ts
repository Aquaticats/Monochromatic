/**
 The parts the Workers in front of this repository's R2 buckets share: the
 bucket binding's structural contract and its in-memory stand-in for tests, the
 HTTP Basic write-secret comparison, and the console logger lifecycle.

 @module
 */

export {
  BASIC_PREFIX,
  type BasicCredentialResult,
  type ConstantTimeEqualParams,
  constantTimeEqual,
  type DescribeMissingCredentialParams,
  describeMissingCredential,
  type ParseBasicCredentialParams,
  parseBasicCredential,
  type SharedSecretDecision,
  sharedSecretDecision,
} from './basic-credential.ts';
export {
  createMemoryObjectStore,
  type MemoryObjectStore,
} from './memory-object-store.ts';
export {
  type ExecutionContextLike,
  type ObjectStore,
  type ObjectStorePutOptions,
  R2_BAD_DIGEST_CODE,
  type StoredObject,
  type StoredObjectHead,
} from './object-store.ts';
export {
  type ConsoleWorkerLoggerParams,
  consoleWorkerLogger,
  type CreateWorkerFetchParams,
  createWorkerFetch,
  type FlushOnExitParams,
  flushOnExit,
  type WorkerFetchHandler,
} from './worker-lifecycle.ts';
