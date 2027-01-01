# `@monochromatic-dev/download-retry-core`

The one retry policy every CI download and every existence request shares when a connection fails.

The incident of 2026-12-25 turned a commit of `main` red after three seconds without `ziglang.org`;
every download of `package/monorepo-task/core-exec` has tried a failed connection again since that day.
This package holds the policy those programs share,
so the other packages that download or ask whether a version exists take it from here instead of each keeping a copy.

The source imports only `node:` modules,
so `package/monorepo-task/core-exec` programs that run before any dependency is installed load it from source by path.

## Exports

Import the TypeScript source with the `/ts` subpath,
such as `@monochromatic-dev/download-retry-core/ts`.
- `DOWNLOAD_RETRY_COUNT` (`3`) and `DOWNLOAD_RETRY_DELAY_SECONDS` (`2`):
  how many times a failed transfer is tried again and the seconds waited between attempts.
- `curlDownloadRetryFlags(options?)`:
  `--retry`,
  the count,
  `--retry-delay`,
  the delay and `--retry-all-errors`,
  for a download whose bytes are checked afterwards,
  so a failed connection,
  a timeout or a broken transfer is tried again.
- `curlExistenceRetryFlags(options?)`:
  `--retry`,
  the count,
  `--retry-delay` and `--retry-connrefused`,
  for a request that asks a question whose answer can change what a program does,
  so a refused connection is tried again while a clear answer such as an HTTP 404 under `--fail` still ends at once.
- `fetchDownloadWithRetries(options)`:
  requests one address with `fetch`,
  trying again only when `fetch` rejects with a failed connection or an aborted transfer,
  never when it resolves with an HTTP error answer such as a 404.
- `retryWithGrowingWaits(options)`:
  asks a question again after pauses that grow by a factor,
  until the total pause bound is reached,
  then throws the last failure.
- `CurlRetryOptions`,
  `FetchDownloadOptions` and `GrowingWaitRetryOptions`:
  the options these functions take,
  including a test's shorter count or wait.

## Verification

`pants --no-pantsd export-codegen //package/download-retry/core:test.unit` runs the unit tests.
`pants --no-pantsd export-codegen //package/download-retry/core:lint.types` type-checks them.
`pants --no-pantsd export-codegen //package/download-retry/core:lint.oxlint` lints them.
