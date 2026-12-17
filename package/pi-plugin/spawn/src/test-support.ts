/**
 Unit-test helpers for spawn-pi.
 
 @module
 */

import { withEnvironmentVariable, } from '@monochromatic-dev/test-harness-core/ts/process-state.ts';
import {
  type TemporaryDirectory,
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Disposable helpers

/**
 Sentinel value requesting environment variable removal.
 
 @example
 ```typescript
 envVar({ name: 'X', value: CLEAR_ENV });
 ```
 */
const CLEAR_ENV: unique symbol = Symbol('spawn pi test environment variable cleared',);

/**
 Async-disposable temporary directory handle.
 */
type TempDirHandle = TemporaryDirectory;

/**
 Creates temporary directory removed on async disposal.
 
 @param prefix - filename prefix under OS temp directory.
 
 @returns async-disposable temp directory handle.
 
 @example
 ```typescript
 await using dir = await tempDir({ prefix: 'spawn-pi-' });
 ```
 */
function tempDir(
  {
    prefix,
  }: {
    readonly prefix: string;
  },
): Promise<TempDirHandle> {
  return usingTempDirectory({ prefix, },);
}

/**
 Temporarily sets or clears an environment variable.
 
 @param name - environment variable name.
 
 @param value - replacement value, or {@link CLEAR_ENV} to delete.
 
 @returns disposable environment override.
 
 @example
 ```typescript
 using env = envVar({ name: 'PI_CODING_AGENT_DIR', value: '/tmp/pi' });
 ```
 */
function envVar(
  {
    name,
    value,
  }: {
    readonly name: string;
    readonly value: string | typeof CLEAR_ENV;
  },
): Disposable {
  return value === CLEAR_ENV
    ? withEnvironmentVariable({ name, },)
    : withEnvironmentVariable({
      name,
      value,
    },);
}

//endregion Disposable helpers

export {
  CLEAR_ENV,
  envVar,
  tempDir,
};
export type { TempDirHandle, };
