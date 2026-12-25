import {
  decimalDigits,
  usesOnly,
} from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';

import {
  cratesIoApiBase,
  releaseWorkflow,
  releaseWorkflowInputs,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import {
  parseBranchName,
  parseCrateName,
  parseManifestPath,
  parseRepository,
  parseRepositoryPath,
  parseSha,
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
 Arguments of `gh run list` for the latest runs of a workflow, as JSON.

 The list is filtered by the caller in code, never by a query program, so no commit hash is interpolated into a query.

 @param workflow - workflow file name

 @param limit - how many recent runs to list

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`; each option carries its value after `=`, so a value that starts with a hyphen
 stays inside its option

 @example
 ```ts
 buildRunListArguments({ workflow: 'cargo-publish.yml', limit: 10 });
 ```
 */
export function buildRunListArguments({
  workflow,
  limit,
  repo,
}: {
  readonly workflow: string;
  readonly limit: number;
  readonly repo?: string;
}): readonly string[] {
  return [
    'run',
    'list',
    `--workflow=${workflow}`,
    `--limit=${String(limit)}`,
    '--json=databaseId,headSha',
    ...repoArguments(repo),
  ];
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
  commit,
  ref,
  repo,
}: {
  readonly crate: string;
  readonly from: string;
  readonly to: string;
  readonly note: string;
  readonly dryRun: boolean;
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
 Arguments of `gh run view` that read which workflow a run belongs to, when it was created, how it stands and what each
 of its jobs concluded, as JSON.

The answer of this call is the only verdict a wait accepts about a run: `gh run watch --exit-status` exits 1 both for a
run that concluded otherwise than success and for a failure of the watcher itself, so its status cannot be read as the
run's.

 @param runId - numeric run identifier

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the run identifier is not all digits

 @example
 ```ts
 buildRunViewArguments({ runId: '123' });
 ```
 */
export function buildRunViewArguments({
  runId,
  repo,
}: {
  readonly runId: string;
  readonly repo?: string;
}): readonly string[] {
  if (!usesOnly({
    text: runId,
    allowed: decimalDigits
  }))
    throw new CrateReleaseError(`A run identifier must be all digits, got ${JSON.stringify(runId)}.`);
  return [
    'run',
    'view',
    runId,
    '--json=attempt,createdAt,status,conclusion,jobs,workflowName',
    ...repoArguments(repo),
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
 Arguments of `gh run rerun` that start the jobs of a run that did not pass again, with the jobs that depend on them.

 @param runId - numeric run identifier

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the run identifier is not all digits

 @example
 ```ts
 buildRerunFailedArguments({ runId: '123' });
 ```
 */
export function buildRerunFailedArguments({
  runId,
  repo,
}: {
  readonly runId: string;
  readonly repo?: string;
}): readonly string[] {
  if ((runId === '') || (!usesOnly({
    text: runId,
    allowed: decimalDigits
  })))
    throw new CrateReleaseError(`A run identifier must be all digits, got ${JSON.stringify(runId)}.`);
  return [
    'run',
    'rerun',
    runId,
    '--failed',
    ...repoArguments(repo),
  ];
}

/**
 Arguments of `gh run list` for the latest manually started runs of a workflow on one branch, as JSON with their creation
 times.

 The list is filtered by the caller in code, so no time or hash is interpolated into a query.

 @param workflow - workflow file name

 @param branch - branch whose runs are listed

 @param limit - how many recent runs to list

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @example
 ```ts
 buildDispatchedRunListArguments({ workflow: 'cargo-publish.yml', branch: 'release/a-1.0.0', limit: 10 });
 ```
 */
export function buildDispatchedRunListArguments({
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
    '--event=workflow_dispatch',
    `--limit=${String(limit)}`,
    '--json=databaseId,headSha,createdAt',
    ...repoArguments(repo),
  ];
}

/**
 Placeholder pair that `gh api` replaces with the owner and name of the repository of its working directory.
 */
const workingDirectoryRepository = '{owner}/{repo}';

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
    cratesIoUrl({
      crateName,
      version
    }),
  ];
}

/**
 Media type that makes the contents endpoint of the GitHub API answer with the file's bytes instead of JSON.
 */
const rawContentsMediaType = 'application/vnd.github.raw+json';

/**
 Arguments of `gh api` that read one file as it was at one commit, answering with the file's text.

 `gh api` has no repository option, so a named repository is written into the endpoint, and an unnamed one leaves the
 `{owner}/{repo}` placeholders for `gh` to fill from its working directory. The path is percent-encoded segment by
 segment and the commit must be hexadecimal, so neither can add a query parameter or leave the endpoint.

 @param manifestPath - repository-relative path of the file, which must be a `Cargo.toml`

 @param sha - commit to read the file at, as a hexadecimal hash

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the path is not a manifest path inside the repository, the commit is not a hexadecimal
 hash, or the repository is not of the form `owner/name`

 @example
 ```ts
 buildManifestContentsArguments({ manifestPath: 'package/a/Cargo.toml', sha: 'abc1234' });
 ```
 */
export function buildManifestContentsArguments({
  manifestPath,
  sha,
  repo,
}: {
  readonly manifestPath: string;
  readonly sha: string;
  readonly repo?: string;
}): readonly string[] {
  parseManifestPath({
    option: 'the manifest path',
    value: manifestPath
  });
  return buildFileContentsArguments({
    path: manifestPath,
    sha,
    ...(repo === undefined ? {} : { repo })
  });
}

/**
 Arguments of `gh api` that read any file of the repository as it was at one commit, answering with the file's text.

 @param path - repository-relative path of the file

 @param sha - commit to read the file at, as a hexadecimal hash

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the path leaves the repository, the commit is not a hexadecimal hash, or the repository
 is not of the form `owner/name`

 @example
 ```ts
 buildFileContentsArguments({ path: 'package/a/a.json', sha: 'abc1234' });
 ```
 */
export function buildFileContentsArguments({
  path,
  sha,
  repo,
}: {
  readonly path: string;
  readonly sha: string;
  readonly repo?: string;
}): readonly string[] {
  parseRepositoryPath({
    option: 'the path',
    value: path
  });
  return [
    'api',
    `repos/${
      repo === undefined
        ? workingDirectoryRepository
        : parseRepository({
          option: 'the repository',
          value: repo
        })
    }/contents/${
      path.split('/')
        .map(function encodeSegment(segment) {
          return encodeURIComponent(segment);
        })
        .join('/')
    }?ref=${
      parseSha({
        option: 'the commit',
        value: sha
      })
    }`,
    `--header=Accept: ${rawContentsMediaType}`,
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
