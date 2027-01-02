/**
 Starting one local Podman dev-tools image build in a transient user unit of its
 own, so it survives the create that started it and never holds that create up.
 One fixed unit name with `--collect` keeps one build per backend at a time.
 */

import { VM_PREFIX, } from '../../config.ts';
import { DEV_TOOLS_LOCK_ROOT_ENV, } from '../../dev-tools-image.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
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
 Name of the transient user unit one local CachyOS dev-tools image build runs
 in, without `.service`, beside the Ubuntu unit so the two never share one
 `--unit` name.
 */
export const PODMAN_DEV_TOOLS_CACHYOS_BAKE_UNIT: string = `${PODMAN_DEV_TOOLS_BAKE_UNIT}-cachyos`;

/**
 The unit name one system's local Podman dev-tools image build runs in.

 @param system - system the image prepares

 @returns transient user unit name without `.service`

 @example
 ```ts
 podmanDevToolsBakeUnitOf('cachyos'); // 'mvm-podman-dev-tools-image-bake-cachyos'
 ```
 */
export function podmanDevToolsBakeUnitOf(system: DevToolsSystem,): string {
  return system === 'cachyos'
    ? PODMAN_DEV_TOOLS_CACHYOS_BAKE_UNIT
    : PODMAN_DEV_TOOLS_BAKE_UNIT;
}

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

 @param plainImage - plain image the create uses while no dev-tools image stands

 @param unitName - unit name of the background build, the Ubuntu one when absent

 @returns one line with no newline

 @example
 ```ts
 podmanImagePlainFallbackLine({ root: '/work', started: true });
 ```
 */
export function podmanImagePlainFallbackLine({
  plainImage = PODMAN_BASE_IMAGE,
  root,
  started,
  unitName = PODMAN_DEV_TOOLS_BAKE_UNIT,
}: {
  readonly root: string;
  readonly started: boolean;
  readonly plainImage?: string;
  readonly unitName?: string;
},): string {
  /**
   What the line says about the plain image.
   */
  const head = `no dev-tools Podman image stands for ${root}, so this create uses the plain image ${plainImage}`;
  return started
    ? `${head} and started a dev-tools image build in the background unit ${unitName}.service`
    : `${head}; the dev-tools image build could not start`;
}

/**
 One line a create logs when it uses a dev-tools Podman image older than a day,
 saying how old it is and whether a fresh build started beside it.

 @param ageWords - how old the image is, such as "1 day old"

 @param image - image reference the create uses

 @param started - whether the background build unit started

 @param unitName - unit name of the background build, the Ubuntu one when absent

 @returns one line with no newline

 @example
 ```ts
 podmanImageAgedLine({ ageWords: '1 day old', image: 'localhost/mvm-dev-tools:abc', started: true });
 ```
 */
export function podmanImageAgedLine({
  ageWords,
  image,
  started,
  unitName = PODMAN_DEV_TOOLS_BAKE_UNIT,
}: {
  readonly ageWords: string;
  readonly image: string;
  readonly started: boolean;
  readonly unitName?: string;
},): string {
  /**
   What the line says about the image.
   */
  const head = `the dev-tools Podman image ${image} is ${ageWords}`;
  return started
    ? `${head}, so a new dev-tools image is being built in the background unit ${unitName}.service`
    : `${head}; the dev-tools image build could not start`;
}

//endregion Lines

//region Starting

/**
 Starts one Podman dev-tools image build for one system as a transient user unit
 and answers at once, never waiting for the build or for `systemd-run`.

 @param root - folder holding the caller's lock; the built image is named for its recipe

 @param rl - logger the start reports failures through at debug level

 @param system - system the image prepares, Ubuntu when omitted

 @returns whether a unit start was spawned; false when `systemd-run` or the entry path is missing

 @example
 ```ts
 await startPodmanDevToolsImageBake({ rl, root: '/work/monochromatic', system: 'cachyos' });
 ```
 */
export async function startPodmanDevToolsImageBake({
  rl,
  root,
  system = 'ubuntu',
}: {
  readonly rl: {
    readonly debug: (message: string,) => void;
  };
  readonly root: string;
  readonly system?: DevToolsSystem;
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
      '--system',
      system,
    ],
    environment,
    rl,
    subject: SUBJECT,
    unitName: podmanDevToolsBakeUnitOf(system,),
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
