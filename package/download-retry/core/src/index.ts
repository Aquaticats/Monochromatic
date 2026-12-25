/**
 The shared download retry policy: how many times and how long a retry waits, the `curl` flags for a byte-checked
 download and for an existence question, and the retrying `fetch`.
 */

export {
  DOWNLOAD_RETRY_COUNT,
  DOWNLOAD_RETRY_DELAY_SECONDS,
  curlDownloadRetryFlags,
  curlExistenceRetryFlags,
  fetchDownloadWithRetries,
  type CurlRetryOptions,
  type FetchDownloadOptions,
} from './download-retry.ts';
