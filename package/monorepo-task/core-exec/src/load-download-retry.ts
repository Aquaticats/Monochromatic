/**
 Loads the shared download retry policy from its package source.

 `core-exec` programs run from source before any dependency is installed, so a package name resolves to nothing there.
 They load the policy by its relative source path, and a built bundle loads it from its `dist/final/node` folder by the
 corresponding relative path. The source package imports only `node:` modules, so Node reads it by stripping types.
 */

import { stat, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import type * as DownloadRetry from '@monochromatic-dev/download-retry-core/ts';

/**
 Candidate source addresses: from `src`, then from `dist/final/node`.
 */
const CANDIDATE_URLS: readonly URL[] = [
  new URL(
    '../../../download-retry/core/src/index.ts',
    import.meta.url,
  ),
  new URL(
    '../../../../../download-retry/core/src/index.ts',
    import.meta.url,
  ),
];

/**
 Checks that a loaded module is the shared download retry policy.

 @param value - What a dynamic import returned

 @returns Nothing; it narrows the value

 @throws {@link Error} When the module lacks one of the policy's functions

 @example
 ```ts
 assertDownloadRetryModule(loaded);
 ```
 */
function assertDownloadRetryModule(value: unknown,): asserts value is typeof DownloadRetry {
  if (((typeof value) !== 'object') || (value === null)
    || ((typeof Reflect.get(
      value,
      'curlDownloadRetryFlags',
    )) !== 'function')
    || ((typeof Reflect.get(
      value,
      'curlExistenceRetryFlags',
    )) !== 'function')
    || ((typeof Reflect.get(
      value,
      'fetchDownloadWithRetries',
    )) !== 'function')
    || ((typeof Reflect.get(
      value,
      'retryWithGrowingWaits',
    )) !== 'function'))
    throw new Error('the shared download retry policy module lacks one of its functions',);
}

/**
 Loads the shared download retry policy from the first candidate source that exists.

 @returns The policy module, with its flags and retrying fetch

 @throws {@link Error} When no candidate source file exists or the loaded module is not the policy

 @example
 ```ts
 const { curlDownloadRetryFlags, } = await loadDownloadRetry();
 ```
 */
async function loadExistingSource(): Promise<typeof DownloadRetry> {
  for (const url of CANDIDATE_URLS) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- two candidate addresses exist, tried in order.
    if ((await stat(
      fileURLToPath(url,),
      { throwIfNoEntry: false, },
    )) === undefined)
      continue;
    /**
     What the import returned.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- only the address that exists is imported.
    const imported: unknown = await import(url.href,);
    assertDownloadRetryModule(imported,);
    return imported;
  }
  throw new Error(`the shared download retry policy source was not found at ${CANDIDATE_URLS
    .map(function asText(url,) {
      return url.href;
    },)
    .join(', ',)}`,);
}

/**
 Loads the shared download retry policy from its package source.

 @returns The policy module, with its flags and retrying fetch

 @throws {@link Error} When no candidate source file exists or the loaded module is not the policy

 @example
 ```ts
 const { curlDownloadRetryFlags, } = await loadDownloadRetry();
 ```
 */
export async function loadDownloadRetry(): Promise<typeof DownloadRetry> {
  return await loadExistingSource();
}
