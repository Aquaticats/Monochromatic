import {
  crateNamePlaceholder,
  secondsPerMinute,
  versionPlaceholder,
} from './constants.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import {
  decidingJobsPassedAndOnlyChecksOpen,
  describeRunFailures,
  describeRunOutcome,
  isRunCompleted,
  releaseJobsThatDidNotPass,
  type RunOutcome,
} from './run-outcome.ts';

/**
 Check that a listed workflow run was built from a commit.

 @param run - one entry of the run listing

 @param sha - lower-case commit hash or prefix of it

 @returns true when the entry has a numeric `databaseId` and a `head_sha` that starts with `sha`

 @example
 ```ts
 isRunOfCommit({ run: { databaseId: 7, headSha: 'abc' }, sha: 'ab' });
 ```
 */
function isRunOfCommit({
  run,
  sha,
}: {
  readonly run: unknown;
  readonly sha: string;
}): boolean {
  return isRecord(run)
    && ((typeof run.head_sha) === 'string')
    && ((typeof run.id) === 'number')
    && (run.head_sha as string).toLowerCase()
      .startsWith(sha);
}

/**
 Pick the workflow run that was built from a commit.

 @param listing - JSON text of `repos/<repository>/actions/workflows/<workflow>/runs`, newest run first

 @param sha - lower-case commit hash or prefix of it

 @returns the run identifier of the first listed run whose hash starts with `sha`, or a miss when the listing is not
 JSON, not a list, or holds no such run

 @example
 ```ts
 selectRunId({ listing: '{"workflow_runs":[{"id":7,"head_sha":"abc"}]}', sha: 'abc' });
 ```
 */
export function selectRunId({
  listing,
  sha,
}: {
  readonly listing: string;
  readonly sha: string;
}): Lookup<string> {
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
   Every listed run, read or not.
   */
  const listed = runs.value
    .workflow_runs as readonly unknown[];
  /**
   The first run of the commit, when the listing holds one.
   */
  const run: unknown = listed.find(function isWanted(entry) {
    return isRunOfCommit({
      run: entry,
      sha
    });
  });
  return isRecord(run)
    ? foundValue(String(run.id))
    : missingValue(`No listed run was built from ${sha}.`);
}

/**
 Read when crates.io created a version from its API answer.

 @param body - JSON text printed by the crates.io version endpoint

 @returns the `created_at` of the `version` object, or a miss when the answer is an error, not JSON, or lacks it

 @example
 ```ts
 parseCratesIoCreatedAt('{"version":{"created_at":"2026-10-29T12:00:00+00:00"}}');
 ```
 */
export function parseCratesIoCreatedAt(body: string): Lookup<string> {
  /**
   Parsed answer.
   */
  const answer = parseJson(body);
  if (!answer.found)
    return answer;
  if (!isRecord(answer.value))
    return missingValue('The answer is not an object.');
  /**
   Error entries the crates.io API prints for a missing version, whose details name what it answered.
   */
  const errors: unknown = answer.value
    .errors;
  if (Array.isArray(errors)) {
    /**
     Details of the error entries, in answer order.
     */
    const details = (errors as readonly unknown[]).flatMap(function detailOf(entry) {
      return isRecord(entry) && ((typeof entry.detail) === 'string') ? [entry.detail as string] : [];
    });
    return missingValue(details.length === 0 ? 'crates.io answered with errors and no version.' : details.join('; '));
  }
  if (!isRecord(answer.value
    .version))
    return missingValue('The answer has no version object.');
  /**
   Creation time.
   */
  const createdAt = answer.value
    .version
    .created_at;
  return (typeof createdAt) === 'string'
    ? foundValue(createdAt as string)
    : missingValue('The version has no created_at text.');
}

/**
 How a crates.io lookup stands: the version's creation time, a confirmed absence, an unavailable check, or a skipped lookup.
 */
export type CratesIoCheck =
  | {
    readonly state: 'published';
    readonly createdAt: string;
  }
    | {
      readonly state: 'missing';
    /**
     What crates.io answered, or why its answer looked like an absence.
     */
      readonly reason: string;
    }
    | {
      readonly state: 'unavailable';
    /**
     Why the check could not be trusted, such as curl's error text or an unreadable answer.
     */
      readonly reason: string;
    }
    | {
      readonly state: 'skipped';
      readonly reason: string;
    };

/**
 Read how a crates.io lookup stands from the finished curl call, telling an unpublished version from a failed check.

 A non-zero curl status means the check did not happen, whatever stderr said; a successful answer whose body is not the
 API's expected shapes is also a failed check, while the API's own error answer is a confirmed absence.

 @param status - exit status of the finished `curl` call

 @param stdout - text the call printed on standard output

 @param stderr - text the call printed on standard error

 @returns the published time, a confirmed absence, or why the check could not be trusted

 @example
 ```ts
 parseCratesIoCheck({ status: 0, stdout: '{"version":{"created_at":"x"}}', stderr: '' });
 ```
 */
export function parseCratesIoCheck({
  status,
  stdout,
  stderr,
}: {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}): CratesIoCheck {
  if (status !== 0) {
    /**
     Error text curl printed, which names the network or protocol failure.
     */
    const errorText = stderr.trim();
    return {
      state: 'unavailable',
      reason: errorText === '' ? `curl exited with status ${String(status)}` : errorText,
    };
  }
  /**
   Creation time or the miss reason of a readable crates.io answer.
   */
  const createdAt = parseCratesIoCreatedAt(stdout);
  if (createdAt.found)
    return {
      state: 'published',
      createdAt: createdAt.value,
    };
  /**
   Parsed body, to tell the API's error answer from an answer that could not be read.
   */
  const answer = parseJson(stdout);
  if ((!answer.found) || (!isRecord(answer.value)))
    return {
      state: 'unavailable',
      reason: createdAt.reason,
    };
  /**
   Error entries of the API's answer, which a confirmed absence carries.
   */
  const errors: unknown = answer.value
    .errors;
  return Array.isArray(errors)
    ? {
      state: 'missing',
      reason: createdAt.reason,
    }
    : {
      state: 'unavailable',
      reason: createdAt.reason,
    };
}

/**
 List the asset names of a GitHub release from its JSON.

 @param body - JSON text printed by the GitHub API for one release

 @returns the asset names in order; empty when the text is not JSON or holds no assets

 @example
 ```ts
 parseAssetNames('{"assets":[{"name":"a.tar.gz"}]}');
 ```
 */
export function parseAssetNames(body: string): readonly string[] {
  /**
   Parsed answer.
   */
  const answer = parseJson(body);
  if ((!answer.found) || (!isRecord(answer.value))
    || (!Array.isArray(answer.value
      .assets)))
    return [];
  return (answer.value
    .assets as readonly unknown[])
    .flatMap(function nameOf(asset) {
      return isRecord(asset) && ((typeof asset.name) === 'string') ? [asset.name as string] : [];
    });
}

/**
 Fill the crate and version placeholders of a name template.

 @param template - text with `{crate}` and `{version}` placeholders

 @param crateName - crate name

 @param version - release version

 @returns the filled text; characters of the values that look like replacement patterns or placeholders stay literal

 @example
 ```ts
 expandTemplate({ template: '{crate}-v{version}', crateName: 'c', version: '1.0.0' });
 ```
 */
export function expandTemplate({
  template,
  crateName,
  version,
}: {
  readonly template: string;
  readonly crateName: string;
  readonly version: string;
}): string {
  // One pass over the template: a value is never searched for placeholders again, so it stays literal.
  return template.split(crateNamePlaceholder)
    .map(function fillVersion(part) {
      return part.split(versionPlaceholder)
        .join(version);
    })
    .join(crateName);
}

/**
 Find the expected assets a release lacks.

 @param expected - asset names the release must hold

 @param actual - asset names it holds

 @returns the expected names that are absent, in expected order; names compare whole

 @example
 ```ts
 findMissingAssets({ expected: ['a', 'b'], actual: ['a'] });
 ```
 */
export function findMissingAssets({
  expected,
  actual,
}: {
  readonly expected: readonly string[];
  readonly actual: readonly string[];
}): readonly string[] {
  /**
   Names the release holds, for constant-time lookup.
   */
  const held = new Set(actual);
  return expected.filter(function isAbsent(name) {
    return !held.has(name);
  });
}

/**
 Write a number of seconds in words, in whole minutes and seconds.

 @param totalSeconds - non-negative whole number of seconds

 @returns text such as `15 minutes`, `1 minute 30 seconds` or `45 seconds`

 @example
 ```ts
 describeDuration(900);
 ```
 */
export function describeDuration(totalSeconds: number): string {
  /**
   Whole minutes.
   */
  const minutes = Math.floor(totalSeconds / secondsPerMinute);
  /**
   Seconds left after the minutes.
   */
  const seconds = totalSeconds % secondsPerMinute;
  return [
    minutes === 0 ? '' : `${String(minutes)} ${minutes === 1 ? 'minute' : 'minutes'}`,
    seconds === 0 ? '' : `${String(seconds)} ${seconds === 1 ? 'second' : 'seconds'}`,
  ].filter(function isPresent(part) {
    return part !== '';
  })
    .join(' ');
}

/**
 Outcome of the publish check, ready to print.
 */
export type PublishReport = {
  readonly lines: readonly string[];
  /**
   True when the workflow run ended with success, crates.io has the version, and the release holds every expected
   asset.
   */
  readonly ok: boolean;
};

/**
 List why a workflow run is not a pass.

 @param workflow - workflow file of the run

 @param runId - numeric identifier of the run

 @param outcome - what the run says about itself, or a miss that says why it could not be followed to its end

 @returns one reason per named release job that did not pass; empty when every release job passed, whatever the run's conclusion is

 @example
 ```ts
 problemsOfRun({ workflow: 'cargo-publish.yml', runId: '42', outcome });
 ```
 */
function problemsOfRun({
  workflow,
  runId,
  outcome,
}: {
  readonly workflow: string;
  readonly runId: string;
  readonly outcome: Lookup<RunOutcome>;
}): readonly string[] {
  if (!outcome.found)
    return [`${workflow} run ${runId} did not finish: ${outcome.reason}`];
  return releaseJobsThatDidNotPass(outcome.value)
    .map(function describeJob(job) {
      return `${workflow} run ${runId}: job ${job.name} concluded ${job.conclusion}`;
    });
}

/**
 Format what was found after a publish and decide whether it is complete.

 The verdict on the workflow run comes from the run's own answer (see `RunOutcome`), never from the exit status of a
 watcher: a watcher fails for its own reasons too, and a run that passed must not be reported as failed.

 @param workflow - workflow file of the run that built the crate and its archives

 @param runId - numeric identifier of that run

 @param outcome - what the run says about itself, or a miss that says why it could not be followed to its end

 @param version - released version

 @param cratesIo - how the crates.io check stands: published, missing, unavailable or skipped

 @param tag - release tag

 @param expectedAssets - asset names the release must hold

 @param release - asset names the release holds, or a miss that carries the `gh` error when the release could not be read

 @param shipsReleaseArchives - false for a crate whose registry entry names no GitHub release

 @returns the lines to print and whether everything is in place

 @example
 ```ts
 formatPublishResult({ workflow: 'cargo-publish.yml', runId: '42', outcome, version: '1.0.0', cratesIo: { state: 'published', createdAt: 'x' }, tag: 't', expectedAssets: [], release: foundValue([]), shipsReleaseArchives: true });
 ```
 */
export function formatPublishResult({
  workflow,
  runId,
  outcome,
  version,
  cratesIo,
  tag,
  expectedAssets,
  release,
  shipsReleaseArchives,
}: {
  readonly workflow: string;
  readonly runId: string;
  readonly outcome: Lookup<RunOutcome>;
  readonly version: string;
  readonly cratesIo: CratesIoCheck;
  readonly tag: string;
  readonly expectedAssets: readonly string[];
  readonly release: Lookup<readonly string[]>;
  readonly shipsReleaseArchives: boolean;
}): PublishReport {
  /**
   Expected assets the release lacks.
   */
  const missing = shipsReleaseArchives
    ? findMissingAssets({
      expected: expectedAssets,
      actual: release.found ? release.value : []
    })
    : [];
  /**
   Line about crates.io: its creation time, confirmed absence, failed check, or why it was skipped.
   */
  const cratesIoLine = cratesIo.state === 'published'
    ? `crates.io ${version}: ${cratesIo.createdAt}`
    : cratesIo.state === 'missing'
      ? `crates.io ${version}: not found`
      : cratesIo.state === 'unavailable'
        ? `crates.io ${version}: could not be checked: ${cratesIo.reason}`
        : `crates.io ${version}: skipped, ${cratesIo.reason}`;
  /**
   Reason the crates.io check keeps the publish from being complete, when it does.
   */
  const cratesIoProblem = (cratesIo.state === 'published') || (cratesIo.state === 'skipped')
    ? []
    : cratesIo.state === 'missing'
      ? [`${version} is not on crates.io: ${cratesIo.reason}`]
      : [`could not check crates.io for ${version}: ${cratesIo.reason}`];
  /**
   Reasons the check failed, in report order.
   */
  const problems = [
    ...problemsOfRun({
      workflow,
      runId,
      outcome
    }),
    ...cratesIoProblem,
    ...(missing.length === 0 ? [] : [`missing release assets: ${missing.join(', ')}`]),
  ];
  /**
   What to show after `assets:`.
   */
  const assetText = release.found ? (release.value
    .length
    === 0 ? 'none' : release.value
      .join(', ')) : release.reason;
  return {
    lines: [
      outcome.found
        ? ((!isRunCompleted(outcome.value)) && decidingJobsPassedAndOnlyChecksOpen(outcome.value)
          ? `${workflow} run ${runId}: deciding jobs passed, checks still running`
          : describeRunOutcome({
            workflow,
            runId,
            outcome: outcome.value
          }))
        : `${workflow} run ${runId}: ${outcome.reason}`,
      ...(outcome.found ? describeRunFailures(outcome.value) : []),
      cratesIoLine,
      shipsReleaseArchives
        ? `release ${tag} assets: ${assetText}`
        : `release ${tag}: none, the registry names no GitHub release for the crate`,
      problems.length === 0 ? `PUBLISHED ${tag}` : `PUBLISH CHECK FAILED: ${problems.join('; ')}`,
    ],
    ok: problems.length === 0,
  };
}
