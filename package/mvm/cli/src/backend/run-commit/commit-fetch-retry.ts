/**
 The bounded fetch of one pushed commit on a guest machine: a transfer far
 slower than a healthy one on that kind of machine ends, the same machine tries
 it again a few times, and each try prints one line on standard error.

 @module
 */

//region Constants

/**
 The bounds of one guest checkout fetch, shared by the POSIX scripts and the
 Windows PowerShell script.
 */
export const RUN_COMMIT_FETCH_BOUNDS = {
  /**
   Attempts one machine gives the fetch before the run ends as not started.
   */
  attempts: 3,
  /**
   Bytes per second below which Git's HTTP transfer on a rented data-centre
   machine counts as stalled.

   A healthy Beam run whose setup took 63.64 s fetched this repository's
   282,790,912 byte pack (doc/where-the-checkout-on-a-rented-machine-spends-its-time.md),
   so the fetch moved over 4,400,000 bytes a second on average. On
   2026-12-28, 14 of 15 fetches at Beam, each on a fresh connection, took 5 to
   40 seconds, two healthy ones carried nothing for their first 20 seconds while
   GitHub prepared the pack, and one crawled at 65 kilobytes a second. A
   crawl was seen from a GitHub runner to
   GitHub (run 51904811099, 674 seconds for 228 MB while nine others took at
   most 39 seconds; the comment above env in .github/workflows/push-checks.yml)
   and from Beam to Cloudflare once, so it is not Beam alone. This is the
   value the repository's GitHub workflows use: 1,000,000 bytes a second for
   60 seconds ends the crawls seen and none of the quick fetches. See
   doc/troubleshooting/beam-git-fetch-trickles-on-one-connection.md.
   */
  rentedLowSpeedLimitBytesPerSecond: 1_000_000,
  /**
   Bytes per second below which Git's HTTP transfer on a machine behind the
   owner's own line counts as stalled.

   A fetch behind the owner's own line took about 200 s for this repository,
   about 1,400,000 bytes a second on average, so the rented value could end a
   healthy local fetch. Below 100,000 bytes a second is about one fourteenth
   of that healthy rate and still ends a trickle that is far below it.
   */
  localLowSpeedLimitBytesPerSecond: 100_000,
  /**
   Seconds the transfer must stay below the low-speed limit to be ended.

   The same minute the repository's GitHub workflows use. Read in Git's
   `http.c` (`get_curl_handle` and `http_init`), Git passes both values to
   libcurl as `CURLOPT_LOW_SPEED_LIMIT` and `CURLOPT_LOW_SPEED_TIME` only when
   both are positive, and libcurl checks the speed of an active transfer, not
   the time `index-pack` later spends after the last byte arrived.
   */
  lowSpeedTimeSeconds: 60,
} as const;

/**
 Environment variable a test sets to shorten the low-speed time the guest
 script gives Git; production leaves it unset and uses the constant value.
 */
export const RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV = 'MVM_RUN_COMMIT_FETCH_LOW_SPEED_TIME_SECONDS';

//endregion Constants

//region Lines

/**
 The POSIX shell lines that bound and retry one guest fetch of the pushed
 commit.

 They give each fetch Git's low-speed settings, remove a half-written shallow lock
 before each attempt, try the fetch the configured number of times, print one
 line for each failed attempt and for a success after a failure, and exit
 nonzero when every attempt failed so the script's own trap turns the run into
 the command-not-started status.

 @param dir - quoted repository folder

 @param git - Git command words with any `-c safe.directory=<dir>` prefix

 @param commit - quoted full commit hash

 @param lowSpeedLimitBytesPerSecond - bytes per second below which Git ends
 the HTTP transfer, the rented value when omitted

 @returns the shell lines, one per step

 @example
 ```ts
 runCommitFetchLinesOf({ dir: `'/root/work/repository'`, git: 'git', commit: `'${'a'.repeat(40)}'` });
 ```
 */
export function runCommitFetchLinesOf({
  commit,
  dir,
  git,
  lowSpeedLimitBytesPerSecond = RUN_COMMIT_FETCH_BOUNDS.rentedLowSpeedLimitBytesPerSecond,
}: {
  readonly commit: string;
  readonly dir: string;
  readonly git: string;
  readonly lowSpeedLimitBytesPerSecond?: number;
},): readonly string[] {
  /**
   Quoted path of the shallow lock Git may leave half written when a fetch is ended.
   */
  const shallowLock = `${dir}/.git/shallow.lock`;
  /**
   Number of attempts, as shell text.
   */
  const attempts = String(RUN_COMMIT_FETCH_BOUNDS.attempts,);
  return [
    // The bound stands before the fetch alone: exported, it would end a slow transfer of the caller's own command too.
    `fetch_low_speed_time="\${${RUN_COMMIT_FETCH_LOW_SPEED_TIME_ENV}:-${String(RUN_COMMIT_FETCH_BOUNDS.lowSpeedTimeSeconds,)}}"`,
    'fetch_attempt=1',
    'fetch_succeeded=0',
    `while [ "$fetch_attempt" -le ${attempts} ]; do`,
    `  rm --force ${shallowLock}`,
    `  if GIT_HTTP_LOW_SPEED_LIMIT=${String(lowSpeedLimitBytesPerSecond,)} GIT_HTTP_LOW_SPEED_TIME="$fetch_low_speed_time" ${git} -C ${dir} fetch --quiet --depth=1 origin ${commit}; then`,
    '    if [ "$fetch_attempt" -gt 1 ]; then',
    `      printf '%s\\n' "mvm run-commit: fetch attempt $fetch_attempt of ${attempts} succeeded" >&2`,
    '    fi',
    '    fetch_succeeded=1',
    '    break',
    '  else',
    '    fetch_status=$?',
    `    if [ "$fetch_attempt" -lt ${attempts} ]; then`,
    `      printf '%s\\n' "mvm run-commit: fetch attempt $fetch_attempt of ${attempts} failed with exit status $fetch_status; trying again" >&2`,
    '    else',
    `      printf '%s\\n' "mvm run-commit: fetch attempt $fetch_attempt of ${attempts} failed with exit status $fetch_status; giving up" >&2`,
    '    fi',
    '  fi',
    '  fetch_attempt=$((fetch_attempt + 1))',
    'done',
    'if [ "$fetch_succeeded" -ne 1 ]; then',
    '  exit 1',
    'fi',
  ];
}

//endregion Lines
