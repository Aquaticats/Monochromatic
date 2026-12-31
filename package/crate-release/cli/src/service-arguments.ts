import {
  curlDownloadRetryFlags,
  curlExistenceRetryFlags,
} from '@monochromatic-dev/download-retry-core/ts';
import {
  decimalDigits,
  usesOnly,
} from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';

import {
  buildAndTestOnlyInput,
  cratesIoApiBase,
  cratesIoIndexBase,
  releaseWorkflow,
  releaseWorkflowInputs,
  workingDirectoryRepository,
} from './constants.ts';
import { indexPathOf } from './detect-publish-state-names.ts';
import { CrateReleaseError } from './error.ts';
import {
  parseBranchName,
  parseCrateName,
  parseRepository,
} from './validate.ts';
import { assertReleaseVersion } from './version.ts';

/**
 The `--repo` argument of a `gh` call, when a repository is named.

 @param repo - `owner/name`; absent to let `gh` read it from the working directory

 @returns zero or one argument

 @example
 ```ts
 repoArguments('owner/name');
 ```
 */
function repoArguments(repo?: string): readonly string[] {
  return repo === undefined ? [] : [`--repo=${repo}`];
}

/**
 Arguments of `gh workflow run` that start the release workflow for a crate.

 Each input travels as one `--raw-field=<name>=<value>` argument, so a note that starts with a hyphen or holds shell
 syntax stays inside its value, and the workflow receives it as text.

 @param crate - crate name, which is also the workflow's `crate` choice

 @param from - version the crate holds now

 @param to - version to release

 @param note - one-line summary that ends the commit subject

 @param dryRun - true to add the `dry-run` input, with which the workflow publishes nothing and changes no default
 branch; false leaves the input out, so the workflow's own default applies

 @param buildAndTestOnly - true to add the `build-and-test-only` input, with which a rehearsal starts only the archive
 builds and crate tests

 @param commit - full object name of the commit to release

 @param ref - branch whose workflow is started; absent to leave it to `gh`, which uses the default branch

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @example
 ```ts
 buildReleaseDispatchArguments({ crate: 'c', from: '0.1.0', to: '0.1.1', note: 'n', dryRun: false, commit: 'a'.repeat(40) });
 ```
 */
export function buildReleaseDispatchArguments({
  crate,
  from,
  to,
  note,
  dryRun,
  buildAndTestOnly = false,
  commit,
  ref,
  repo,
}: {
  readonly crate: string;
  readonly from: string;
  readonly to: string;
  readonly note: string;
  readonly dryRun: boolean;
  readonly buildAndTestOnly?: boolean;
  readonly commit: string;
  readonly ref?: string;
  readonly repo?: string;
}): readonly string[] {
  return [
    'workflow',
    'run',
    releaseWorkflow,
    ...(ref === undefined ? [] : [`--ref=${parseBranchName({
      option: 'the branch',
      value: ref
    })}`]),
    `--raw-field=${releaseWorkflowInputs.crate}=${crate}`,
    `--raw-field=${releaseWorkflowInputs.from}=${from}`,
    `--raw-field=${releaseWorkflowInputs.to}=${to}`,
    `--raw-field=${releaseWorkflowInputs.commit}=${commit}`,
    `--raw-field=${releaseWorkflowInputs.note}=${note}`,
    ...(dryRun ? [`--raw-field=${releaseWorkflowInputs.dryRun}=true`] : []),
    ...(buildAndTestOnly ? [`--raw-field=${buildAndTestOnlyInput}=true`] : []),
    ...repoArguments(repo),
  ];
}

/**
 Arguments of `gh api graphql` that send a request body kept in a file.

 @param requestFile - absolute path of the file that holds the JSON request

 @returns the arguments after `gh`

 @throws CrateReleaseError when the path is not absolute or starts with a hyphen that `gh` would read as an option

 @example
 ```ts
 buildGraphqlInputArguments('/runner/temp/request.json');
 ```
 */
export function buildGraphqlInputArguments(requestFile: string): readonly string[] {
  if ((!requestFile.startsWith('/')) || requestFile.includes('\0'))
    throw new CrateReleaseError(
      `The request file must be an absolute path without NUL, got ${JSON.stringify(requestFile)}.`,
    );
  return [
    'api',
    'graphql',
    `--input=${requestFile}`,
  ];
}

/**
 Arguments of `gh api` that read the annotations GitHub put on one job, as JSON.

 A job's identifier is also the identifier of its check run, whose annotations say why GitHub ended a job that never
 ran a step (run 51442259610, attempt 1, job 158963612852).

 @param jobId - numeric job identifier

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the job identifier is not all digits

 @example
 ```ts
 buildJobAnnotationsArguments({ jobId: '123' });
 ```
 */
export function buildJobAnnotationsArguments({
  jobId,
  repo,
}: {
  readonly jobId: string;
  readonly repo?: string;
}): readonly string[] {
  if ((jobId === '') || (!usesOnly({
    text: jobId,
    allowed: decimalDigits
  })))
    throw new CrateReleaseError(`A job identifier must be all digits, got ${JSON.stringify(jobId)}.`);
  return [
    'api',
    `repos/${
      repo === undefined
        ? workingDirectoryRepository
        : parseRepository({
          option: 'the repository',
          value: repo
        })
    }/check-runs/${jobId}/annotations`,
  ];
}

/**
 Arguments of `gh api` that read one job's log as text.

 @param jobId - numeric job identifier

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the job identifier is not all digits

 @example
 ```ts
 buildJobLogArguments({ jobId: '123' });
 ```
 */
export function buildJobLogArguments({
  jobId,
  repo,
}: {
  readonly jobId: string;
  readonly repo?: string;
}): readonly string[] {
  if ((jobId === '') || (!usesOnly({
    text: jobId,
    allowed: decimalDigits,
  })))
    throw new CrateReleaseError(`A job identifier must be all digits, got ${JSON.stringify(jobId)}.`);
  return [
    'api',
    `repos/${
      repo === undefined
        ? workingDirectoryRepository
        : parseRepository({
          option: 'the repository',
          value: repo,
        })
    }/actions/jobs/${jobId}/logs`,
    '--allow-escape-sequences',
  ];
}

/**
 Arguments of `gh api` that read one release's assets as JSON.

 `gh release view` is not used: it reports a quota or server failure of its published-release lookup as
 `release not found` when its draft lookup also finds no draft, so a spent GitHub quota reads as an absent release
 (`doc/troubleshooting/github-release-transfer-quota.md`). `gh api` answers the REST route's own HTTP status.

 @param tag - release tag

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the tag is empty, holds NUL, or starts with a hyphen

 @example
 ```ts
 buildReleaseAssetsArguments({ tag: 'c-v1.0.0' });
 ```
 */
export function buildReleaseAssetsArguments({
  tag,
  repo,
}: {
  readonly tag: string;
  readonly repo?: string;
}): readonly string[] {
  if ((tag === '') || tag.includes('\0')
    || tag.startsWith('-'))
    throw new CrateReleaseError(
      `A release tag must be non-empty, free of NUL and not start with a hyphen, got ${JSON.stringify(tag)}.`,
    );
  return [
    'api',
    `repos/${
      repo === undefined
        ? workingDirectoryRepository
        : parseRepository({
          option: 'the repository',
          value: repo
        })
    }/releases/tags/${encodeURIComponent(tag)}`,
  ];
}

/**
 Command line that goes on waiting for one release run.

 @param crate - crate name

 @param version - version being released

 @param runId - numeric run identifier, or a placeholder when it is not known

 @param repo - `owner/name` of the repository, when one was named

 @param buildAndTestOnly - true when the rehearsal started only the archive builds and crate tests

 @returns the command a person can paste to wait for the run

 @example
 ```ts
 buildAwaitCommandLine({ crate: 'c', version: '1.0.0', runId: '123' });
 ```
 */
export function buildAwaitCommandLine({
  crate,
  version,
  runId,
  repo,
  dryRun,
  buildAndTestOnly,
}: {
  readonly crate: string;
  readonly version: string;
  readonly runId: string;
  readonly repo?: string;
  readonly dryRun?: boolean;
  readonly buildAndTestOnly?: boolean;
}): string {
  return [
    'crate-release-await',
    '--crate',
    crate,
    ...(repo === undefined ? [] : [
      '--repo',
      repo,
    ]),
    ...(dryRun === true ? ['--dry-run'] : []),
    ...(buildAndTestOnly === true ? ['--build-and-test-only'] : []),
    runId,
    version,
  ].join(' ');
}

/**
 Address of one version of a crate in the crates.io API.

 @param crateName - crate name

 @param version - release version

 @returns the URL, with each part percent-encoded

 @throws CrateReleaseError when the crate name or version has characters that could change the path

 @example
 ```ts
 cratesIoUrl({ crateName: 'c', version: '1.0.0' });
 ```
 */
export function cratesIoUrl({
  crateName,
  version,
}: {
  readonly crateName: string;
  readonly version: string;
}): string {
  parseCrateName({
    option: 'the crate name',
    value: crateName
  });
  assertReleaseVersion({
    option: 'the version',
    value: version
  });
  return `${cratesIoApiBase}/${encodeURIComponent(crateName)}/${encodeURIComponent(version)}`;
}

/**
 Arguments of the `curl` call that asks crates.io about one version.

 @param crateName - crate name

 @param version - release version

 @param userAgent - caller name, which crates.io requires

 @param maxTimeSeconds - seconds before `curl` gives up

 @returns the arguments after `curl`

 @throws CrateReleaseError when the crate name or version has characters that could change the path

 @example
 ```ts
 buildCratesIoArguments({ crateName: 'c', version: '1.0.0', userAgent: 'check', maxTimeSeconds: 30 });
 ```
 */
export function buildCratesIoArguments({
  crateName,
  version,
  userAgent,
  maxTimeSeconds,
}: {
  readonly crateName: string;
  readonly version: string;
  readonly userAgent: string;
  readonly maxTimeSeconds: number;
}): readonly string[] {
  return [
    '--silent',
    '--show-error',
    '--max-time',
    String(maxTimeSeconds),
    '--user-agent',
    userAgent,
    ...curlDownloadRetryFlags(),
    cratesIoUrl({
      crateName,
      version
    }),
  ];
}

/**
 Arguments of the `curl` call that asks the crates.io index for every version of a crate. A crate the index does not hold
 fails the call, with the HTTP status in its message.

 @param crateName - crate name

 @param userAgent - caller name, which crates.io requires

 @param maxTimeSeconds - seconds before `curl` gives up

 @returns the arguments after `curl`

 @throws CrateReleaseError when the crate name has characters that could change the path

 @example
 ```ts
 buildCratesIoIndexArguments({ crateName: 'c', userAgent: 'check', maxTimeSeconds: 30 });
 ```
 */
export function buildCratesIoIndexArguments({
  crateName,
  userAgent,
  maxTimeSeconds,
}: {
  readonly crateName: string;
  readonly userAgent: string;
  readonly maxTimeSeconds: number;
}): readonly string[] {
  return [
    '--silent',
    '--show-error',
    '--fail',
    '--max-time',
    String(maxTimeSeconds),
    '--user-agent',
    userAgent,
    ...curlExistenceRetryFlags(),
    `${cratesIoIndexBase}/${indexPathOf(parseCrateName({
      option: 'the crate name',
      value: crateName,
    }))}`,
  ];
}

/**
 Arguments of `gh run list` for the latest runs of a workflow on one branch, with how each stands.

 @param workflow - workflow file name

 @param branch - branch whose runs are listed

 @param limit - how many recent runs to list

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @example
 ```ts
 buildBranchRunsArguments({ workflow: 'cargo-publish.yml', branch: 'release/a-1.0.0', limit: 20 });
 ```
 */
export function buildBranchRunsArguments({
  workflow,
  branch,
  limit,
  repo,
}: {
  readonly workflow: string;
  readonly branch: string;
  readonly limit: number;
  readonly repo?: string;
}): readonly string[] {
  return [
    'run',
    'list',
    `--workflow=${workflow}`,
    `--branch=${parseBranchName({
      option: 'the branch',
      value: branch
    })}`,
    `--limit=${String(limit)}`,
    '--json=databaseId,status',
    ...repoArguments(repo),
  ];
}
