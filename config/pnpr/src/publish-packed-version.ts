import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import spawn from 'nano-spawn';

import {
  fieldOf,
  isJsonRecord,
} from './json-shape.ts';
import {
  type PackResult,
  type PlannedVersion,
  readPackResults,
} from './publish-plan-file.ts';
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

//region Uploading one packed tarball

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
   What the plan job said of it.
   */
  readonly planned: PlannedVersion;
  /**
   Workspace packages installers resolve alongside this one.
   */
  readonly dependencyNames: readonly string[];
};

/**
 Error for a package the push checks failed, or one that could not be packed: nothing of it is uploaded.
 */
export class HeldBackError extends Error {
  /**
   Creates the error saying why.

   @param reason - Why the package is held back.

   @example
   ```ts
   throw new HeldBackError('its type check, build or tests failed in the push checks');
   ```
   */
  constructor(reason: string,) {
    super(`held back: ${reason}`,);
    this.name = 'HeldBackError';
  }
}

/**
 Error for a package the push checks have no passed result of yet: a later run publishes it once they pass.
 */
export class NotYetPassedError extends Error {
  /**
   Creates the error saying what is missing.

   @param reason - What the push checks lack.

   @example
   ```ts
   throw new NotYetPassedError('no passed result of unit-logger-core');
   ```
   */
  constructor(reason: string,) {
    super(`waits for the push checks: ${reason}`,);
    this.name = 'NotYetPassedError';
  }
}

/**
 Refuses a package for a reason of its own: what the plan said of it, or a failure to build and pack it. A package the
 pack job left out because a dependency holds it back is not refused here.

 @param item - Planned package version.

 @param packed - What the pack job made, by package folder.

 @throws {@link HeldBackError} when the push checks failed it or it could not be packed.

 @throws {@link NotYetPassedError} when the push checks have no passed result of it.

 @example
 ```ts
 refuseForItself({ item, packed });
 ```
 */
export function refuseForItself(
  {
    item,
    packed,
  }: {
    readonly item: PlannedPublish;
    readonly packed: ReadonlyMap<string, PackResult>;
  },
): void {
  /**
   How the plan holds it, why, and its folder.
   */
  const {
    hold,
    reason,
    folder,
  } = item.planned;
  if (hold === 'red')
    throw new HeldBackError(reason,);
  if (hold === 'waiting')
    throw new NotYetPassedError(reason,);
  /**
   Why the pack job could not make it, or an empty string.
   */
  const unpackable = packed.get(folder,)
    ?.reason
    ?? '';
  if (unpackable !== '')
    throw new HeldBackError(unpackable,);
}

/**
 Reads what the pack job made.

 @param directory - Folder its artifact was downloaded into.

 @returns Results by package folder, none when the job uploaded nothing.

 @throws Error when the results file holds something else.

 @example
 ```ts
 await readPackedDirectory({ directory: '/tmp/pnpr-packed' });
 ```
 */
export async function readPackedDirectory(
  { directory, }: { readonly directory: string; },
): Promise<ReadonlyMap<string, PackResult>> {
  try {
    return readPackResults(await readFile(
      join(
        directory,
        'results.json',
      ),
      'utf8',
    ),);
  }
  catch (error) {
    if ((!isJsonRecord(error,)) || (error.code !== 'ENOENT'))
      throw error;
    moduleLogger.warn(`${directory} holds no results: the pack job uploaded none`,);
    return new Map();
  }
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
 What publishing one packed package calls, which tests replace with their own.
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
 Uploads one package's packed tarball, or stops before the upload on a dry run.

 @param item - Planned package version.

 @param packed - What the pack job made, by package folder.

 @param directory - Folder holding the tarballs.

 @param target - Registry target read from the generated config.

 @param origin - Registry origin to publish to.

 @param deadline - Epoch milliseconds after which no forbidden publish retry starts.

 @param dryRun - Whether to stop before the registry is asked anything.

 @param steps - What reads the tarball and the registry, requests the token, and uploads.

 @throws {@link HeldBackError} when the pack job reported nothing of the package.

 @throws Error when the tarball holds another release, or the token request or upload fails.

 @example
 ```ts
 await publishPackedVersion({ item, packed, directory, target, origin, deadline, dryRun: true });
 ```
 */
export async function publishPackedVersion(
  {
    item,
    packed,
    directory,
    target,
    origin,
    deadline,
    dryRun,
    steps = UPLOAD_STEPS,
  }: {
    readonly item: PlannedPublish;
    readonly packed: ReadonlyMap<string, PackResult>;
    readonly directory: string;
    readonly target: PnprPublishTarget;
    readonly origin: string;
    readonly deadline: number;
    readonly dryRun: boolean;
    readonly steps?: UploadSteps;
  },
): Promise<void> {
  refuseForItself({
    item,
    packed,
  },);
  /**
   Package name used in every log line and registry request.
   */
  const { name, } = item.entry;
  /**
   Manifest version to publish.
   */
  const {
    version,
    untested,
    folder,
  } = item.planned;
  /**
   What the pack job made of it.
   */
  const made = packed.get(folder,);
  if (made === undefined)
    throw new HeldBackError('the pack job reported nothing of it, so it did not finish',);
  if (untested !== '')
    moduleLogger.warn(`${name}: untested: ${untested}`,);
  /**
   The packed tarball.
   */
  const tarball = join(
    directory,
    made.tarball,
  );
  /**
   What it holds.
   */
  const release = await steps.release({ tarball, },);
  if (release !== `${name}@${version}`)
    throw new Error(`${made.tarball} holds ${release}, not ${name}@${version}`,);
  if (dryRun) {
    moduleLogger.info(`dry run: would publish ${release} from ${made.tarball}`,);
    return;
  }
  /**
   What the registry holds now: the plan is as old as the packing took, and a job run again finds its own earlier uploads.
   */
  const published = await steps.published({
    origin,
    name,
  },);
  if (published.versions
    .has(version,)) {
    moduleLogger.info(`${release} is already in the registry`,);
    return;
  }
  /**
   Dist-tag that keeps `latest` moving forward only.
   */
  const tag = chooseDistTag({
    version,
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

//endregion Uploading one packed tarball
