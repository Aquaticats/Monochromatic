/**
 Starting one Windows dev-tools base bake on a Hyper-V host in a transient user
 unit of its own, beside a create and not in its way.
 */

import { VM_PREFIX, } from '../../config.ts';
import { startImageBakeInItsOwnUnit, } from '../../start-an-image-bake-in-its-own-unit.ts';
import { WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV, } from '../../windows-dev-tools-template-background-bake.ts';

//region Constants

/**
 Environment variable naming the host whose Windows dev-tools base the
 background bake makes.
 */
export const HYPER_V_WINDOWS_BASE_BAKE_HOST_ENV = 'MVM_HYPER_V_WINDOWS_BASE_BAKE_HOST';

/**
 Environment variable set to `0` to start no Windows dev-tools base bake, for
 tests.
 */
export const HYPER_V_WINDOWS_BASE_BAKE_START_ENV = 'MVM_HYPER_V_WINDOWS_BASE_BAKE_START';

/**
 Unit one Windows dev-tools base bake runs in, without `.service`.
 */
export const HYPER_V_WINDOWS_BASE_BAKE_UNIT: string = `${VM_PREFIX}hyper-v-windows-base-bake`;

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
  'MVM_HYPERV_WINDOWS_DIRECT_TIMEOUT_MS',
];

//endregion Constants

//region Starting

/**
 Starts one Windows dev-tools base bake in a transient user unit of its own
 beside a run, answering whether the unit started.

 @param alias - SSH alias of the host whose base is baked

 @param rl - logger the start reports failures through

 @param root - folder holding the lock file the bake reads

 @returns whether the unit started

 @example
 ```ts
 await startHyperVWindowsBaseBake({ alias: 'x13-win', rl, root: '/work/mono' });
 ```
 */
export async function startHyperVWindowsBaseBake({
  alias,
  rl,
  root,
}: {
  readonly alias: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
  readonly root: string;
},): Promise<boolean> {
  if ((process.env[HYPER_V_WINDOWS_BASE_BAKE_START_ENV] ?? '') === '0') {
    rl.debug('MVM_HYPER_V_WINDOWS_BASE_BAKE_START is 0, so no Windows dev-tools base bake was started',);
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
  environment[HYPER_V_WINDOWS_BASE_BAKE_HOST_ENV] = alias;
  environment[WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV] = root;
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
    subject: 'the Windows dev-tools base bake',
    unitName: HYPER_V_WINDOWS_BASE_BAKE_UNIT,
  },);
  if (!outcome.started) {
    rl.debug(`the Windows dev-tools base bake could not start: ${outcome.refusal}`,);
    return false;
  }
  return true;
}

//endregion Starting
