/**
 Starting one local Podman dev-tools image build in a transient user unit of its
 own, so it survives the create that started it and never holds that create up.
 One fixed unit name with `--collect` keeps one build per backend at a time.
 */

import { VM_PREFIX, } from '../../config.ts';
import { DEV_TOOLS_LOCK_ROOT_ENV, } from '../../dev-tools-image.ts';
import {
  imageBakeUnitCouldNotStartLine,
  startImageBakeInItsOwnUnit,
} from '../../start-an-image-bake-in-its-own-unit.ts';
import { PODMAN_BASE_IMAGE, } from './config.ts';

//region Constants

/**
 Name of the transient user unit one local Podman dev-tools image build runs in,
 without `.service`.
 */
export const PODMAN_DEV_TOOLS_BAKE_UNIT: string = `${VM_PREFIX}podman-dev-tools-image-bake`;

/**
 Environment keys the create passes into the unit's process, because a user unit
 inherits the user manager's environment rather than this process's own.
 */
const PASSED_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'PATH',
  'XDG_CACHE_HOME',
  'XDG_RUNTIME_DIR',
  'DBUS_SESSION_BUS_ADDRESS',
  'MVM_PODMAN_COMMAND',
  'MVM_FAKE_PODMAN_DIR',
];

/**
 What could not start, in the sentence a start failure logs.
 */
const SUBJECT = 'the Podman dev-tools image build';

//endregion Constants

//region Lines

/**
 One line a create logs when no dev-tools Podman image stands, naming the plain
 image it uses and whether the background build started.

 @param root - folder holding the caller's lock

 @param started - whether the background build unit started

 @returns one line with no newline

 @example
 ```ts
 podmanImagePlainFallbackLine({ root: '/work', started: true });
 ```
 */
export function podmanImagePlainFallbackLine({
  root,
  started,
}: {
  readonly root: string;
  readonly started: boolean;
},): string {
  /**
   What the line says about the plain image.
   */
  const head = `no dev-tools Podman image stands for ${root}, so this create uses the plain image ${PODMAN_BASE_IMAGE}`;
  return started
    ? `${head} and started a dev-tools image build in the background unit ${PODMAN_DEV_TOOLS_BAKE_UNIT}.service`
    : `${head}; the dev-tools image build could not start`;
}

//endregion Lines

//region Starting

/**
 Starts one Podman dev-tools image build as a transient user unit and answers at
 once, never waiting for the build or for `systemd-run`.

 @param root - folder holding the caller's lock; the built image is named for its recipe

 @param rl - logger the start reports failures through at debug level

 @returns whether a unit start was spawned; false when `systemd-run` or the entry path is missing

 @example
 ```ts
 await startPodmanDevToolsImageBake({ rl, root: '/work/monochromatic' });
 ```
 */
export async function startPodmanDevToolsImageBake({
  rl,
  root,
}: {
  readonly rl: {
    readonly debug: (message: string,) => void;
  };
  readonly root: string;
},): Promise<boolean> {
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
  environment[DEV_TOOLS_LOCK_ROOT_ENV] = root;
  /**
   What starting the background build answered.
   */
  const outcome = await startImageBakeInItsOwnUnit({
    entryArgs: [
      '--backend',
      'podman',
      'bake-dev-tools-image',
    ],
    environment,
    rl,
    subject: SUBJECT,
    unitName: PODMAN_DEV_TOOLS_BAKE_UNIT,
  },);
  if (!outcome.started) {
    rl.debug(imageBakeUnitCouldNotStartLine({
      refusal: outcome.refusal,
      subject: SUBJECT,
    },),);
    return false;
  }
  return true;
}

//endregion Starting
