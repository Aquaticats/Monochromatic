import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { testIfDeclared, } from './package-test-run.ts';
import type { PnprPublishTarget, } from './publish-plan.ts';
import { publishWithForbiddenRetry, } from './publish-retry.ts';
import {
  buildIfDeclared,
  packForPnpr,
  publishTarball,
  requestPublishToken,
} from './publish-steps.ts';
import type { WorkspaceEntry, } from './registry-read.ts';
import { chooseDistTag, } from './version-order.ts';

//region Publishing one planned package version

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
   Registry's current `latest`, absent for a new package.
   */
  readonly latest?: string;
  /**
   Workspace packages installers resolve alongside this one.
   */
  readonly dependencyNames: readonly string[];
};

/**
 Steps of publishing one package, which tests replace with their own.
 */
export type PublishSteps = {
  /**
   Builds the package when it declares a build.
   */
  readonly build: typeof buildIfDeclared;
  /**
   Packs the archive to upload.
   */
  readonly pack: typeof packForPnpr;
  /**
   Runs the package's own tests, throwing when they fail.
   */
  readonly test: (options: { readonly entry: WorkspaceEntry; },) => Promise<void>;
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
const PUBLISH_STEPS: PublishSteps = {
  build: buildIfDeclared,
  pack: packForPnpr,
  test: testIfDeclared,
  requestToken: requestPublishToken,
  upload: publishTarball,
};

/**
 Builds, packs, tests, and publishes one planned package version, or stops after the tests on a dry run.
 The archive is packed before the tests run, so nothing a test writes into the package can reach it.

 @param item - Planned package version to publish.

 @param target - Registry target read from the generated config.

 @param origin - Registry origin to publish to.

 @param deadline - Epoch milliseconds after which no forbidden publish retry starts.

 @param dryRun - Whether to stop after the tests without requesting a token or publishing.

 @param steps - What builds, packs, tests, and uploads.

 @throws Error when the build, pack, archive inspection, tests, token request, or publish fails.

 @example
 ```ts
 await publishPlannedPackage({ item, target, origin, deadline, dryRun: false });
 ```
 */
export async function publishPlannedPackage(
  {
    item,
    target,
    origin,
    deadline,
    dryRun,
    steps = PUBLISH_STEPS,
  }: {
    readonly item: PlannedPublish;
    readonly target: PnprPublishTarget;
    readonly origin: string;
    readonly deadline: number;
    readonly dryRun: boolean;
    readonly steps?: PublishSteps;
  },
): Promise<void> {
  /**
   Package name used in every log line and registry request.
   */
  const { name, } = item.entry;
  await steps.build({ entry: item.entry, },);
  /**
   Rewritten tarball for this package.
   */
  const tarball = await steps.pack({ entry: item.entry, },);
  await steps.test({ entry: item.entry, },);
  if (dryRun) {
    moduleLogger.info(`dry run: packed ${name}@${item.version} at ${tarball}`,);
    return;
  }
  /**
   Dist-tag that keeps `latest` moving forward only.
   */
  const tag = chooseDistTag({
    version: item.version,
    ...(item.latest === undefined ? {} : { currentLatest: item.latest, }),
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
      moduleLogger.warn(`${name}@${item.version}: pnpr refused the publish with E403; retry ${retryNumber} in ${delayMs} ms in case the registry is still loading a new trust list`,);
    },
  },);
  moduleLogger.info(`published ${name}@${item.version} with tag ${tag}`,);
}

//endregion Publishing one planned package version
