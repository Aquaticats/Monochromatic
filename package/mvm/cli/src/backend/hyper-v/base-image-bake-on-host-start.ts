/**
 Starting one Hyper-V dev-tools base bake in a transient user unit of its own,
 beside a run and not in its way.
 */

import { VM_PREFIX, } from '../../config.ts';
import { startImageBakeInItsOwnUnit, } from '../../start-an-image-bake-in-its-own-unit.ts';

//region Constants

/**
 Environment variable naming the host whose base the background bake makes.
 */
export const HYPER_V_BASE_BAKE_HOST_ENV = 'MVM_HYPER_V_BASE_BAKE_HOST';

/**
 Environment variable set to `0` to start no Hyper-V base bake, for tests.
 */
export const HYPER_V_BASE_BAKE_START_ENV = 'MVM_HYPER_V_BASE_BAKE_START';

/**
 Unit one Hyper-V base bake runs in, without `.service`.
 */
export const HYPER_V_BASE_BAKE_UNIT: string = `${VM_PREFIX}hyper-v-dev-tools-base-bake`;

/**
 Environment keys the background bake unit receives.
 */
const PASSED_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'PATH',
  'XDG_CACHE_HOME',
  'XDG_CONFIG_HOME',
  'XDG_RUNTIME_DIR',
  'MVM_HOSTS_FILE',
  'MVM_HOST_ROOT_FOLDER',
  'MVM_HOST_SSH_COMMAND',
  'MVM_HOST_SCP_COMMAND',
  'MVM_HOST_COMMAND_TIMEOUT_MS',
  'MVM_HOST_HOLD_WAIT_MS',
  'MVM_HYPER_V_DATA_DIR',
  'MVM_HYPER_V_BASE_DISK',
  'MVM_HYPER_V_GUEST_SSH_COMMAND',
  'MVM_HYPERV_BASE_IMAGE_URL',
  'MVM_QEMU_IMG_COMMAND',
  'MVM_DEV_TOOLS_LOCK_ROOT',
  'MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR',
  'MVM_DEV_TOOLS_COMPILED_BUILDER',
];

//endregion Constants

//region Starting

/**
 Starts one dev-tools base bake in a transient user unit of its own beside a
 run, answering whether the unit started.

 @param alias - SSH alias of the host whose base is baked

 @param rl - logger the start reports failures through

 @returns whether the unit started

 @example
 ```ts
 await startHyperVDevToolsBaseBake({ alias: 'x13-win', rl });
 ```
 */
export async function startHyperVDevToolsBaseBake({
  alias,
  rl,
}: {
  readonly alias: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<boolean> {
  if ((process.env[HYPER_V_BASE_BAKE_START_ENV] ?? '') === '0') {
    rl.debug('MVM_HYPER_V_BASE_BAKE_START is 0, so no Hyper-V base bake was started',);
    return false;
  }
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
  environment[HYPER_V_BASE_BAKE_HOST_ENV] = alias;
  /**
   What starting the unit answered.
   */
  const outcome = await startImageBakeInItsOwnUnit({
    entryArgs: [
      '--backend',
      'hyper-v',
      'bake-dev-tools-template',
    ],
    environment,
    rl,
    subject: 'the Hyper-V dev-tools base bake',
    unitName: HYPER_V_BASE_BAKE_UNIT,
  },);
  if (!outcome.started) {
    rl.debug(`the Hyper-V dev-tools base bake could not start: ${outcome.refusal}`,);
    return false;
  }
  return true;
}

//endregion Starting
