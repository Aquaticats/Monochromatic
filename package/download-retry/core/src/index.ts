/**
 The shared download retry policy: how many times and how long a retry waits, the `curl` flags for a byte-checked
 download and for an existence question, the retrying `fetch`, and a retry with growing waits within a bound.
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
} from './download-retry.ts';
