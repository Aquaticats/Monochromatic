/**
 What `mvm --backend podman update` renews: the Ubuntu dev-tools image, then
 the CachyOS one when one of its images stands, so that a failed renewal of one
 system does not keep the other one from its turn.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import { oneLineOf, } from '../../renew-image-only-what-changed-steps.ts';
import { updatePodmanDevToolsImage, } from './default-image.ts';
import { listPodmanDevToolsImages, } from './dev-tools-image-listing.ts';

/**
 Logger root of this module.
 */
const l = tagged({ tag: 'mvm', },);

/**
 One system's renewal that failed, with what it threw.
 */
type FailedRenewal = {
  readonly cause: unknown;
  readonly system: DevToolsSystem;
};

/**
 The failure of an update in which at least one system's dev-tools image could
 not be renewed. Its message names every such system and why.
 */
export class PodmanDevToolsRenewalError extends Error {
  /**
   @param failures - every renewal that failed, in the order they ran
   */
  constructor(failures: readonly FailedRenewal[],) {
    super(
      failures
        .map(function sentence({
          cause,
          system,
        },) {
          return `renewing the ${system} dev-tools image failed: ${oneLineOf(caughtValueText(cause,))}`;
        },)
        .join('\n',),
      {
        cause: new AggregateError(
          failures.map(function thrown({ cause, },) {
            return cause;
          },),
          'the dev-tools image renewals of this update that failed',
        ),
      },
    );
    this.name = 'PodmanDevToolsRenewalError';
  }
}

/**
 Renews the CachyOS dev-tools image only on a computer that holds one, so nobody
 who never asked for CachyOS gets its build; the first `create` makes it.

 @throws Error when listing, reading the lock or the build fails
 */
async function renewCachyosImageWhenOneStands(): Promise<void> {
  /**
   Logger scoped to this step.
   */
  const rl = tagged({
    tag: renewCachyosImageWhenOneStands.name,
    l,
  },);
  if ((await listPodmanDevToolsImages('cachyos',)).length === 0) {
    rl.info('no CachyOS dev-tools image stands, so none is built',);
    return;
  }
  await updatePodmanDevToolsImage({ system: 'cachyos', },);
}

/**
 Renews the Ubuntu dev-tools image, then the CachyOS one when one stands, one
 build at a time.

 @throws {@link PodmanDevToolsRenewalError} after both had their turn, when
 either failed

 @example
 ```ts
 await renewTheImagesOfAPodmanUpdate();
 ```
 */
export async function renewTheImagesOfAPodmanUpdate(): Promise<void> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    tag: renewTheImagesOfAPodmanUpdate.name,
    l,
  },);
  /**
   Renewals that failed so far.
   */
  const failures: FailedRenewal[] = [];
  try {
    await updatePodmanDevToolsImage({ system: 'ubuntu', },);
  }
  catch (error: unknown) {
    rl.debug(`the ubuntu renewal failed, and the cachyos one still has its turn: ${caughtValueText(error,)}`,);
    failures.push({
      cause: error,
      system: 'ubuntu',
    },);
  }
  try {
    await renewCachyosImageWhenOneStands();
  }
  catch (error: unknown) {
    rl.debug(`the cachyos renewal failed: ${caughtValueText(error,)}`,);
    failures.push({
      cause: error,
      system: 'cachyos',
    },);
  }
  if (failures.length > 0)
    throw new PodmanDevToolsRenewalError(failures,);
}
