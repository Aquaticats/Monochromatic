/**
 The defaults a plan falls back to when a caller hands it no test targets, container tasks or file reader.

 @module
 */

import type { TestableContainerTasks, } from './ci-push-checks-container-tests-targets.ts';
import type { TestablePackages, } from './ci-push-checks-package-tests-targets.ts';

/**
 Nothing to test, for a plan that was given no test targets.

 @returns no target and no folder

 @example
 ```ts
 nothingTestable();
 ```
 */
export function nothingTestable(): TestablePackages {
  return {
    tested: new Map(),
    leftOut: new Set(),
    present: new Set(),
    sharedInputs: [],
    jobFiles: [],
  };
}

/**
 No container task, for a plan that was given none.

 @returns no task

 @example
 ```ts
 noContainerTasks();
 ```
 */
export function noContainerTasks(): TestableContainerTasks {
  return { tested: new Map(), };
}

/**
 Reads no file, for a plan that was given no reader.

 @returns an empty text

 @example
 ```ts
 await nothingToRead();
 ```
 */
export function nothingToRead(): Promise<string> {
  return Promise.resolve('',);
}
