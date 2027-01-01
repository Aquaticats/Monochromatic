/**
 Passes on the exports of `@monochromatic-dev/download-retry-core`.

 The files of `core-exec` that use the shared download retry policy import this file. The policy lives in a package of
 its own so that a change to it starts only the tests of the part that uses it. Programs of `core-exec` run in a job
 before any dependency is installed, so the package is imported by path rather than by its name, and the package's
 sources import only `node:` modules.

 @module
 */

export {
  DOWNLOAD_RETRY_COUNT,
  DOWNLOAD_RETRY_DELAY_SECONDS,
  curlDownloadRetryFlags,
  curlExistenceRetryFlags,
  fetchDownloadWithRetries,
  retryWithGrowingWaits,
  type CurlRetryOptions,
  type FetchDownloadOptions,
  type GrowingWaitRetryOptions,
} from '../../../download-retry/core/src/index.ts';
