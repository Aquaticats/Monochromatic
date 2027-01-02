/**
 Starting one Google Cloud dev-tools image bake in a transient user unit of its
 own, so it survives the end of the create that started it and never holds that
 create up.

 The unit is started the way the libvirt session daemon is started
 (`package/mvm/cli/src/session-daemon.ts`): `systemd-run --user --unit=...`,
 which puts the bake outside the caller's cgroup, so a caller that is itself
 inside a guarded `systemd-run --scope` does not take the bake down with it. A
 fixed unit name per system and `--collect` give one bake of each at a time. The
 command is spawned detached and never awaited: a create pays no wait for it.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import {
  imageBakeUnitCouldNotStartLine,
  startImageBakeInItsOwnUnit,
} from '../../start-an-image-bake-in-its-own-unit.ts';
import {
  GCLOUD_BAKE_ROOT_ENV,
  GCLOUD_BAKE_ZONE_ENV,
} from './stored-image-bake.ts';
import { repositoryRootFrom, } from '../../repository-root.ts';
import { DEV_TOOLS_SYSTEM_ENV, } from '../../dev-tools-image.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';

//region Constants

/**
 Name of the transient user unit one bake runs in, without `.service`.
 */
export const GCLOUD_BAKE_UNIT: string = `${VM_PREFIX}gcloud-stored-image-bake`;

/**
 Name of the unit the CachyOS dev-tools bake runs in, without `.service`.
 */
export const GCLOUD_CACHYOS_BAKE_UNIT: string = `${GCLOUD_BAKE_UNIT}-cachyos`;

/**
 Environment keys of the create that the bake needs, passed with `--setenv=`
 because a user unit inherits the user manager's environment, not this
 process's own.
 */
const PASSED_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'PATH',
  'MVM_GCLOUD_COMMAND',
  'MVM_GCLOUD_DATA_DIR',
  'MVM_GCLOUD_NETWORK',
  'MVM_GCLOUD_PROJECT',
  'MVM_GCLOUD_ZONES',
];

/**
 What could not start, in the sentence a start failure logs.
 */
const SUBJECT = 'the Google Cloud dev-tools image bake';

//endregion Constants

//region Starting

/**
 Starts one dev-tools image bake as a transient user unit and answers at once,
 never waiting for the bake or for `systemd-run`.

 @param zone - zone of the machine the create made, whose region has passed the router and NAT gate

 @param rl - logger the start reports through

 @param system - system the image holds, Ubuntu when omitted

 @returns whether a unit start was spawned; false when `systemd-run` is not on `PATH`

 @example
 ```ts
 await startGcloudDevToolsImageBake({ rl, zone: 'us-central1-a' });
 ```
 */
export async function startGcloudDevToolsImageBake({
  rl,
  system = 'ubuntu',
  zone,
}: {
  readonly system?: DevToolsSystem;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
  readonly zone: string;
},): Promise<boolean> {
  /**
   Repository root the bake reads its recipe from.
   */
  const root = await repositoryRootFrom(process.cwd(),);
  /**
   Environment settings the unit receives.
   */
  const environment: Record<string, string> = {};
  for (const key of PASSED_ENVIRONMENT_KEYS) {
    /**
     Value this process holds for the key, when any.
     */
    const value = process.env[key];
    if ((value === undefined) || (value === ''))
      continue;
    environment[key] = value;
  }
  environment[GCLOUD_BAKE_ROOT_ENV] = root;
  environment[GCLOUD_BAKE_ZONE_ENV] = zone;
  if (system === 'cachyos')
    environment[DEV_TOOLS_SYSTEM_ENV] = system;
  /**
   Unit this system's bake runs in.
   */
  const unitName = (system === 'cachyos') ? GCLOUD_CACHYOS_BAKE_UNIT : GCLOUD_BAKE_UNIT;
  /**
   What starting the background bake answered.
   */
  const outcome = await startImageBakeInItsOwnUnit({
    entryArgs: [
      '--backend',
      'gcloud',
      'bake-stored-image',
    ],
    environment,
    rl,
    subject: SUBJECT,
    unitName,
  },);
  if (!outcome.started) {
    rl.info(imageBakeUnitCouldNotStartLine({
      refusal: outcome.refusal,
      subject: SUBJECT,
    },),);
    return false;
  }
  rl.info(`started a dev-tools image bake in the background unit ${unitName}.service`,);
  return true;
}

//endregion Starting
