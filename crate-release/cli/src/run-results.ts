import {
  decimalDigits,
  usesOnly,
} from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';

import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { hasControlCharacter } from './validate.ts';

/**
 Read the run identifier out of a run address.

 The address must be an `https` address of the form `<host>/<owner>/<repo>/actions/runs/<digits>`, optionally followed by
 a job path, a query or a fragment, and must hold no space or control character, which URL parsing would otherwise
 quietly drop.

 @param address - text under test

 @returns the identifier, or a miss when the text is not such an address

 @example
 ```ts
 runIdOfAddress('https://github.com/o/r/actions/runs/123');
 ```
 */
function runIdOfAddress(address: string): Lookup<string> {
  if (hasControlCharacter(address) || address.includes(' '))
    return missingValue('The address holds a space or control character.');
  /**
   The parsed address, when the text parses.
   */
  const url = URL.parse(address);
  if ((url === null) || (url.protocol !== 'https:'))
    return missingValue('The address is not an https address.');
  /**
   Path segments: an empty one for the leading slash, owner, repository, `actions`, `runs`, the identifier, then
   whatever follows.
   */
  const [, owner, repository, actions, runs, runId] = url.pathname
    .split('/');
  if ((owner === undefined) || (owner === '')
    || (repository === undefined)
    || (repository === '')
    || (actions !== 'actions')
    || (runs !== 'runs')
    || (runId === undefined)
    || (!usesOnly({
      text: runId,
      allowed: decimalDigits
    })))
    return missingValue('The address is not of the form <host>/<owner>/<repo>/actions/runs/<digits>.');
  return foundValue(runId);
}

/**
 Read the numeric identifier of a workflow run from what a person gives: the identifier itself, or the run's address.

 @param reference - all digits, or an `https://<host>/<owner>/<repo>/actions/runs/<digits>` address

 @returns the identifier, or a miss that says which forms are accepted

 @example
 ```ts
 parseRunReference('https://github.com/o/r/actions/runs/123');
 ```
 */
export function parseRunReference(reference: string): Lookup<string> {
  if (usesOnly({
    text: reference,
    allowed: decimalDigits
  }))
    return foundValue(reference);
  /**
   The identifier, when the reference is an address.
   */
  const fromAddress = runIdOfAddress(reference);
  return fromAddress.found
    ? fromAddress
    : missingValue(
      `${JSON.stringify(reference)} is neither a run identifier (digits) nor a run address such as https://github.com/owner/name/actions/runs/123.`,
    );
}

/**
 Find the address of the created run in what `gh workflow run` printed.

 @param output - standard output of `gh workflow run`

 @returns the first line that is a run address, or a miss when `gh` did not print one

 @example
 ```ts
 findRunAddress('Created workflow_dispatch event\nhttps://github.com/o/r/actions/runs/9\n');
 ```
 */
export function findRunAddress(output: string): Lookup<string> {
  /**
   The first line that is a run address, trimmed.
   */
  const address = output.split('\n')
    .map(function trimmed(line) {
      return line.trim();
    })
    .find(function isRunAddress(line) {
      return line.startsWith('https://')
        && runIdOfAddress(line)
          .found;
    });
  return address === undefined ? missingValue('gh did not print the address of the created run.') : foundValue(address);
}

/**
 Read when a run was created from GitHub's answer about it.

 @param body - JSON text of `repos/<repository>/actions/runs/<run>`

 @returns the creation time as the API wrote it, or a miss when the answer is not JSON or lacks a time

 @example
 ```ts
 parseRunCreatedAt('{"created_at":"2026-11-01T10:00:00Z"}');
 ```
 */
export function parseRunCreatedAt(body: string): Lookup<string> {
  /**
   Parsed answer.
   */
  const answer = parseJson(body);
  if (!answer.found)
    return answer;
  if ((!isRecord(answer.value)) || ((typeof answer.value
    .created_at) !== 'string')
    || Number.isNaN(Date.parse(answer.value
      .created_at as string)))
    return missingValue('The run answer holds no created_at time.');
  return foundValue(answer.value
    .created_at as string);
}


/**
 A run the publish workflow started: its identifier, the commit it was built from and when it was created.
 */
export type DispatchedRun = {
  readonly runId: string;
  readonly headSha: string;
  readonly createdAt: string;
  readonly status?: string;
  readonly conclusion?: string;
  readonly htmlUrl?: string;
  readonly headBranch?: string;
};

/**
 The manually started runs of a listing, oldest first, and how many entries could not be read as runs.
 */
export type DispatchedRuns = {
  readonly runs: readonly DispatchedRun[];
  readonly unreadableEntries: number;
};

/**
 Check that a listed run has the three fields the selection reads.

 @param entry - one entry of the run listing

 @returns true when it has a numeric `id`, a text `head_sha` and a `created_at` that is a time

 @example
 ```ts
 isListedRun({ id: 1, head_sha: 'a', created_at: '2026-11-01T10:00:00Z' });
 ```
 */
function isListedRun(entry: unknown): entry is {
  readonly id: number;
  readonly head_sha: string;
  readonly created_at: string;
  readonly status?: string;
  readonly conclusion?: string;
  readonly html_url?: string;
  readonly head_branch?: string;
} {
  return isRecord(entry)
    && ((typeof entry.id) === 'number')
    && ((typeof entry.head_sha) === 'string')
    && ((typeof entry.created_at) === 'string')
    && (!Number.isNaN(Date.parse(entry.created_at as string)));
}

/**
 Read the runs out of GitHub's listing of a workflow's runs, oldest first.

 Which of them belongs to a release is decided elsewhere: the list holds every manually started run of the publish
 workflow, whoever started it, so the order and the creation times are all this step reports.

 @param listing - JSON text of `repos/<repository>/actions/workflows/<workflow>/runs`

 @returns the runs oldest first with the number of entries that were not runs, or a miss when the listing is not JSON
 or holds no list of runs

 @example
 ```ts
 parseDispatchedRuns('{"workflow_runs":[]}');
 ```
 */
export function parseDispatchedRuns(listing: string): Lookup<DispatchedRuns> {
  /**
   Parsed listing.
   */
  const runs = parseJson(listing);
  if (!runs.found)
    return runs;
  if ((!isRecord(runs.value)) || (!Array.isArray(runs.value
    .workflow_runs)))
    return missingValue('The answer holds no list of runs.');
  /**
   Every entry of the list, read or not.
   */
  const entries = runs.value
    .workflow_runs as readonly unknown[];
  /**
   Entries that have the fields of a run, oldest first.
   */
  const readable = entries
    .filter(isListedRun)
    .toSorted(function oldestFirst(
      first,
      second
    ) {
      return Date.parse(first.created_at) - Date.parse(second.created_at);
    });
  return foundValue({
    runs: readable.map(function toRun(entry) {
      return {
        runId: String(entry.id),
        headSha: entry.head_sha,
        createdAt: entry.created_at,
        ...(entry.status === undefined ? {} : { status: entry.status }),
        ...(entry.conclusion === undefined ? {} : { conclusion: entry.conclusion }),
        ...(entry.html_url === undefined ? {} : { htmlUrl: entry.html_url }),
        ...(entry.head_branch === undefined ? {} : { headBranch: entry.head_branch }),
      };
    }),
    unreadableEntries: entries.length - readable.length
  });
}


/**
 Pick the newest run out of GitHub's listing of a workflow's manually started runs.

 @param listing - JSON text of the workflow's run listing

 @returns the newest listed run, or a miss when the listing holds none or cannot be read

 @example
 ```ts
 newestDispatchedRun('{"workflow_runs":[{"id":1,"head_sha":"a","created_at":"2026-11-01T10:00:00Z"}]}');
 ```
 */
export function newestDispatchedRun(listing: string): Lookup<DispatchedRun> {
  return newestFreshDispatchedRun({
    listing,
    knownRunIds: new Set<string>(),
  });
}

/**
 Pick the newest run out of GitHub's listing of a workflow's manually started runs that an earlier listing did not
 hold.

 @param listing - JSON text of the workflow's run listing

 @param knownRunIds - runs an earlier listing held, which are not returned as newest

 @returns the newest fresh listed run, or a miss when the listing holds none or cannot be read

 @example
 ```ts
 newestFreshDispatchedRun({ listing: '{"workflow_runs":[]}', knownRunIds: new Set(['1']) });
 ```
 */
export function newestFreshDispatchedRun({
  listing,
  knownRunIds,
}: {
  readonly listing: string;
  readonly knownRunIds: ReadonlySet<string>;
}): Lookup<DispatchedRun> {
  /**
   The runs the listing holds, oldest first.
   */
  const parsed = parseDispatchedRuns(listing);
  if (!parsed.found)
    return parsed;
  /**
   The runs listed, oldest first.
   */
  const { runs } = parsed.value;
  /**
   The listed runs that the earlier listing did not hold.
   */
  const fresh = runs.filter(function isFresh(run) {
    return !knownRunIds.has(run.runId);
  });
  /**
   The newest fresh run, when one is there.
   */
  const newest = fresh.at(-1);
  if (newest !== undefined)
    return foundValue(newest);
  return missingValue(knownRunIds.size === 0
    ? 'The listing holds no run.'
    : 'The listing holds no run that the earlier listing did not hold.');
}
