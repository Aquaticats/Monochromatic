import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import spawn from 'nano-spawn';

import {
  fieldOf,
  isJsonRecord,
  isStringArray,
} from './json-shape.ts';
import type { PnprPublishTarget, } from './publish-plan.ts';
import { publishWithForbiddenRetry, } from './publish-retry.ts';
import {
  publishTarball,
  requestPublishToken,
} from './publish-steps.ts';
import {
  fetchPublishedVersions,
  type WorkspaceEntry,
} from './registry-read.ts';
import { chooseDistTag, } from './version-order.ts';

//region Uploading one tested tarball

/**
 Logger used for one package's publish outcome.
 */
const moduleLogger = tagged({ tag: 'pnpr-publish', },);

/**
 One package version waiting to publish.
 */
export type PlannedPublish = {
  /**
   Workspace package.
   */
  readonly entry: WorkspaceEntry;
  /**
   Manifest version to publish.
   */
  readonly version: string;
  /**
   Workspace packages installers resolve alongside this one.
   */
  readonly dependencyNames: readonly string[];
};

/**
 What a test shard reported of one package, as `ci-pnpr-publish-package-tests-run.ts` of
 `package/monorepo-task/core-exec` writes it.
 */
export type TestedResult = {
  /**
   Package folder.
   */
  readonly folder: string;
  /**
   Whether it may be uploaded.
   */
  readonly verdict: 'green' | 'red';
  /**
   Why it is red, or an empty string.
   */
  readonly reason: string;
  /**
   Output lines that say what failed.
   */
  readonly failingLines: readonly string[];
  /**
   File name of its tarball beside the results, or an empty string.
   */
  readonly tarball: string;
  /**
   Why no test of it ran, or an empty string.
   */
  readonly untested: string;
};

/**
 Error for a package no test job reported green, so nothing of it is uploaded.
 */
export class NotTestedGreenError extends Error {
  /**
   Creates the error saying why.

   @param reason - Why the package is held back.

   @param failingLines - Output lines that say what failed.

   @example
   ```ts
   throw new NotTestedGreenError({ reason: 'its test task ended with exit status 1', failingLines: [] });
   ```
   */
  constructor(
    {
      reason,
      failingLines,
    }: {
      readonly reason: string;
      readonly failingLines: readonly string[];
    },
  ) {
    super([
      `held back: ${reason}`,
      ...failingLines.map(function indented(line,) {
        return `    ${line}`;
      },),
    ].join('\n',),);
    this.name = 'NotTestedGreenError';
  }
}

/**
 A package's result, when a shard reported it green.

 @param results - What the test shards reported, by package folder.

 @param folder - The package's folder.

 @returns The result.

 @throws {@link NotTestedGreenError} when no shard reported the package green.

 @example
 ```ts
 greenResultOf({ results, folder: 'package/a/core' });
 ```
 */
export function greenResultOf(
  {
    results,
    folder,
  }: {
    readonly results: ReadonlyMap<string, TestedResult>;
    readonly folder: string;
  },
): TestedResult {
  /**
   What its shard reported, absent when no shard did.
   */
  const result = results.get(folder,);
  if (result === undefined)
    throw new NotTestedGreenError({
      reason: 'no test job reported it, so its shard did not finish',
      failingLines: [],
    },);
  if (result.verdict === 'red')
    throw new NotTestedGreenError({
      reason: result.reason,
      failingLines: result.failingLines,
    },);
  return result;
}

/**
 Reads every shard's results.

 @param directory - Folder the shards' artifacts were downloaded into.

 @returns Results by package folder.

 @throws Error when a results file holds something else.

 @example
 ```ts
 await readTestedResults({ directory: '/tmp/pnpr-tested' });
 ```
 */
export async function readTestedResults(
  { directory, }: { readonly directory: string; },
): Promise<ReadonlyMap<string, TestedResult>> {
  /**
   What the download left, nothing when no shard uploaded anything.
   */
  const names: string[] = [];
  try {
    names.push(...await readdir(directory,),);
  }
  catch (error) {
    if ((!isJsonRecord(error,)) || (error.code !== 'ENOENT'))
      throw error;
    moduleLogger.warn(`${directory} is absent: no test shard uploaded a result`,);
  }
  /**
   One file per shard.
   */
  const files = names.filter(function isResults(name,) {
    return name.startsWith('results-',) && name.endsWith('.json',);
  },);
  /**
   Every shard's entries.
   */
  const entries = (await Promise.all(files.map(async function readOne(name,): Promise<readonly TestedResult[]> {
    /**
     Parsed file, untrusted until narrowed.
     */
    const value: unknown = JSON.parse(await readFile(
      join(
        directory,
        name,
      ),
      'utf8',
    ),);
    if (!Array.isArray(value,))
      throw new Error(`${name} holds no list of test results`,);
    return value.map(function toResult(item: unknown,): TestedResult {
      if (!isJsonRecord(item,))
        throw new Error(`${name} holds an entry that is no object`,);
      /**
       The text fields of one entry.
       */
      const [
        folder,
        verdict,
        reason,
        tarball,
        untested,
      ] = [
        'folder',
        'verdict',
        'reason',
        'tarball',
        'untested',
      ].map(function read(key,) {
        return fieldOf({
          value: item,
          key,
        },);
      },);
      /**
       The entry's lines, checked to be text below.
       */
      const { failingLines, } = item;
      if (((typeof folder) !== 'string') || ((verdict !== 'green') && (verdict !== 'red'))
        || ((typeof reason) !== 'string')
        || ((typeof tarball) !== 'string')
        || ((typeof untested) !== 'string')
        || (!isStringArray(failingLines,)))
        throw new Error(`${name} holds an entry of another shape: ${JSON.stringify(item,)}`,);
      return {
        folder,
        verdict,
        reason,
        failingLines,
        tarball,
        untested,
      };
    },);
  },),)).flat();
  return new Map(entries.map(function toPair(result,) {
    return [
      result.folder,
      result,
    ] as const;
  },),);
}

/**
 Name and version the manifest inside a tarball declares.

 @param tarball - Tarball path.

 @returns `name@version`.

 @example
 ```ts
 await tarballRelease({ tarball: '/tmp/a.tgz' });
 ```
 */
export async function tarballRelease({ tarball, }: { readonly tarball: string; },): Promise<string> {
  /**
   The packed manifest's text.
   */
  const { stdout, } = await spawn(
    'tar',
    [
      '--extract',
      '--gzip',
      '--to-stdout',
      '--file',
      tarball,
      'package/package.json',
    ],
  );
  /**
   Parsed manifest, untrusted until narrowed.
   */
  const manifest: unknown = JSON.parse(stdout,);
  return `${String(fieldOf({
    value: manifest,
    key: 'name',
  },),)}@${String(fieldOf({
    value: manifest,
    key: 'version',
  },),)}`;
}

/**
 What publishing one tested package calls, which tests replace with their own.
 */
export type UploadSteps = {
  /**
   Reads what a tarball holds.
   */
  readonly release: typeof tarballRelease;
  /**
   Reads what the registry holds now.
   */
  readonly published: typeof fetchPublishedVersions;
  /**
   Requests the workload credential.
   */
  readonly requestToken: typeof requestPublishToken;
  /**
   Uploads the archive.
   */
  readonly upload: typeof publishTarball;
};

/**
 The steps a real run takes.
 */
const UPLOAD_STEPS: UploadSteps = {
  release: tarballRelease,
  published: fetchPublishedVersions,
  requestToken: requestPublishToken,
  upload: publishTarball,
};

/**
 Uploads one package's tested tarball, or stops before the upload on a dry run.

 @param item - Planned package version.

 @param results - What the test shards reported, by package folder.

 @param directory - Folder holding the tarballs.

 @param target - Registry target read from the generated config.

 @param origin - Registry origin to publish to.

 @param deadline - Epoch milliseconds after which no forbidden publish retry starts.

 @param dryRun - Whether to stop before the registry is asked anything.

 @param steps - What reads the tarball and the registry, requests the token, and uploads.

 @throws {@link NotTestedGreenError} when no shard reported the package green.

 @throws Error when the tarball holds another release, or the token request or upload fails.

 @example
 ```ts
 await publishTestedPackage({ item, results, directory, target, origin, deadline, dryRun: true });
 ```
 */
export async function publishTestedPackage(
  {
    item,
    results,
    directory,
    target,
    origin,
    deadline,
    dryRun,
    steps = UPLOAD_STEPS,
  }: {
    readonly item: PlannedPublish;
    readonly results: ReadonlyMap<string, TestedResult>;
    readonly directory: string;
    readonly target: PnprPublishTarget;
    readonly origin: string;
    readonly deadline: number;
    readonly dryRun: boolean;
    readonly steps?: UploadSteps;
  },
): Promise<void> {
  /**
   Package name used in every log line and registry request.
   */
  const { name, } = item.entry;
  /**
   What the package's shard reported, checked to be green.
   */
  const tested = greenResultOf({
    results,
    folder: item.entry
      .directory,
  },);
  if (tested.untested !== '')
    moduleLogger.warn(`${name}: untested: ${tested.untested}`,);
  /**
   The tested tarball.
   */
  const tarball = join(
    directory,
    tested.tarball,
  );
  /**
   What it holds.
   */
  const release = await steps.release({ tarball, },);
  if (release !== `${name}@${item.version}`)
    throw new Error(`${tested.tarball} holds ${release}, not ${name}@${item.version}`,);
  if (dryRun) {
    moduleLogger.info(`dry run: would publish ${release} from ${tested.tarball}`,);
    return;
  }
  /**
   What the registry holds now: the plan is as old as the tests took, and a job run again finds its own earlier uploads.
   */
  const published = await steps.published({
    origin,
    name,
  },);
  if (published.versions
    .has(item.version,)) {
    moduleLogger.info(`${release} is already in the registry`,);
    return;
  }
  /**
   Dist-tag that keeps `latest` moving forward only.
   */
  const tag = chooseDistTag({
    version: item.version,
    ...(published.latest === undefined ? {} : { currentLatest: published.latest, }),
  },);
  await publishWithForbiddenRetry({
    attempt: async function publishOnce() {
      /**
       Workload credential requested right before use, since it is short-lived.
       */
      const token = await steps.requestToken({ audience: target.origin, },);
      await steps.upload({
        tarball,
        target,
        origin,
        tag,
        token,
      },);
    },
    deadline,
    now: Date.now,
    sleep: wait,
    onRetry: function reportRetry({
      retryNumber,
      delayMs,
    },) {
      moduleLogger.warn(`${release}: pnpr refused the publish with E403; retry ${retryNumber} in ${delayMs} ms in case the registry is still loading a new trust list`,);
    },
  },);
  moduleLogger.info(`published ${release} with tag ${tag}`,);
}

//endregion Uploading one tested tarball
