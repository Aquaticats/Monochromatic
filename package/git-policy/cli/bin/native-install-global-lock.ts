/**
 The machine-global lock an install reads and, when its row for the wrapper is older than the release installed, the
 one-row chromapm command it plans.

 Chromapm is the only writer and checker of either scope's lock, and its nightly machine-global group owns every row:
 this module reads the wrapper's row, picks the command chromapm's older-lock warning names when that row is older than
 the installed release, and leaves a row equal to or newer than the release alone.
 */
import { join, } from 'node:path';

import { NativeGateError, } from './native-gate-error.ts';
import {
  type InstallStep,
  compareReleases,
  wrapperToolName,
} from './native-install-steps-the-release-version.ts';
import { readOrEmpty, } from './native-install-steps.ts';

/**
 The value the machine-global lock's reader answers when the lock or its wrapper row is absent.
 */
export const NO_GLOBAL_LOCK_ROW: unique symbol = Symbol(
  'machine-global lock holds no row for cargo:monochromatic-git-policy-cli',
);

/**
 The environment folders the machine-global lock path reads.
 */
export type MachineGlobalEnvironment = {
  /**
   The config home, when the process names a non-empty one.
   */
  readonly XDG_CONFIG_HOME?: string;
  /**
   The home folder, when the process names a non-empty one.
   */
  readonly HOME?: string;
};

/**
 The environment folders this process names, as the lock path reader takes them.

 @returns the two folder names that are set
 */
function machineGlobalEnvironment(): MachineGlobalEnvironment {
  /**
   The config home the process names.
   */
  const configHome = process.env
    .XDG_CONFIG_HOME;
  /**
   The home folder the process names.
   */
  const home = process.env
    .HOME;
  if ((configHome !== undefined) && (configHome !== '')) {
    if ((home !== undefined) && (home !== '')) {
      return {
        XDG_CONFIG_HOME: configHome,
        HOME: home,
      };
    }
    return { XDG_CONFIG_HOME: configHome, };
  }
  if ((home !== undefined) && (home !== ''))
    return { HOME: home, };
  return {};
}

/**
 The repair an install plans for an older machine-global lock row.
 */
export type MachineGlobalLockRepair = {
  /**
   The one-row chromapm update to run.
   */
  readonly step: InstallStep;
  /**
   The release the machine-global lock row named before the repair.
   */
  readonly lockedVersion: string;
};

/**
 The value the repair planner answers when the machine-global lock needs no repair.
 */
export const NO_MACHINE_GLOBAL_LOCK_REPAIR: unique symbol = Symbol(
  'machine-global lock row is absent or not older than the installed release',
);

/**
 The machine-global toolchain lock a person's machine keeps, from `XDG_CONFIG_HOME` or the home folder.

 @param environment - the process environment naming the account's config and home folders

 @returns the absolute lock path

 @throws NativeGateError when neither config nor home folder is named

 @example
 ```ts
 globalLockPath({ environment: { HOME: '/home/me' } });
 ```
 */
export function globalLockPath({
  environment,
}: {
  readonly environment: MachineGlobalEnvironment;
}): string {
  /**
   The config home the environment names, when it names one.
   */
  const configHome = environment.XDG_CONFIG_HOME;
  if ((configHome !== undefined) && (configHome !== '')) {
    return join(
      configHome,
      'monochromatic-dev',
      'toolchain',
      'chromapm.lock.json',
    );
  }
  /**
   The home folder the environment names.
   */
  const home = environment.HOME;
  if ((home === undefined) || (home === '')) {
    throw new NativeGateError('neither XDG_CONFIG_HOME nor HOME names the machine-global toolchain folder, so this install cannot read its lock.');
  }
  return join(
    home,
    '.config',
    'monochromatic-dev',
    'toolchain',
    'chromapm.lock.json',
  );
}

/**
 Parses lock text, naming the lock file when it is not JSON.

 @param lockPath - the lock file the text came from

 @param lockText - the lock file's text

 @returns the parsed JSON value

 @throws NativeGateError when the text is not JSON
 */
function parsedLockJson({
  lockPath,
  lockText,
}: {
  readonly lockPath: string;
  readonly lockText: string;
}): unknown {
  try {
    return JSON.parse(lockText,);
  }
  catch (error) {
    throw new NativeGateError(
      `the machine-global lock ${lockPath} is not JSON this install can read: ${String(error)}`,
      { cause: error, },
    );
  }
}

/**
 The version the machine-global lock's row for one tool names, or {@link NO_GLOBAL_LOCK_ROW} when absent.

 @param lockPath - the lock file the text came from, named in a refusal

 @param lockText - the lock file's text, empty when the file is not there

 @param toolName - the tool id whose row to read

 @returns the row's version, or {@link NO_GLOBAL_LOCK_ROW} when there is no row

 @throws NativeGateError when the lock text is not JSON

 @example
 ```ts
 globalLockVersion({ lockPath: '/global/chromapm.lock.json', lockText: '{"tools":{"cargo:x":{"version":"1.0.0"}}}', toolName: 'cargo:x' });
 ```
 */
export function globalLockVersion({
  lockPath,
  lockText,
  toolName,
}: {
  readonly lockPath: string;
  readonly lockText: string;
  readonly toolName: string;
}): string | typeof NO_GLOBAL_LOCK_ROW {
  if (lockText.trim() === '')
    return NO_GLOBAL_LOCK_ROW;
  /**
   The lock's parsed JSON value.
   */
  const parsed: unknown = parsedLockJson({
    lockPath,
    lockText,
  },);
  if (((typeof parsed) !== 'object') || (parsed === null))
    return NO_GLOBAL_LOCK_ROW;
  /**
   The lock's tools map.
   */
  const tools: unknown = Reflect.get(
    parsed,
    'tools',
  );
  if (((typeof tools) !== 'object') || (tools === null))
    return NO_GLOBAL_LOCK_ROW;
  /**
   One tool's row of the lock.
   */
  const row: unknown = Reflect.get(
    tools,
    toolName,
  );
  if (((typeof row) !== 'object') || (row === null))
    return NO_GLOBAL_LOCK_ROW;
  /**
   The row's version field.
   */
  const version: unknown = Reflect.get(
    row,
    'version',
  );
  return ((typeof version) === 'string') ? version : NO_GLOBAL_LOCK_ROW;
}

/**
 The one-row machine-global lock repair this install plans, when the installed release makes the existing row old.

 @param repository - the checkout the install writes in

 @param version - the release installed

 @returns the repair to run, or {@link NO_MACHINE_GLOBAL_LOCK_REPAIR} when no repair is needed

 @throws NativeGateError when the machine-global lock cannot be read as JSON

 @example
 ```ts
 await machineGlobalLockRepair({ repository: '/repo', version: '0.6.1-alpha.46' });
 ```
 */
export async function machineGlobalLockRepair({
  repository,
  version,
}: {
  readonly repository: string;
  readonly version: string;
}): Promise<MachineGlobalLockRepair | typeof NO_MACHINE_GLOBAL_LOCK_REPAIR> {
  /**
   The machine-global lock path.
   */
  const lockPath: string = globalLockPath({ environment: machineGlobalEnvironment(), });
  /**
   The release the machine-global lock row names, or {@link NO_GLOBAL_LOCK_ROW}.
   */
  const lockedVersion: string | typeof NO_GLOBAL_LOCK_ROW = globalLockVersion({
    lockPath,
    lockText: await readOrEmpty({ path: lockPath, }),
    toolName: wrapperToolName,
  },);
  if (lockedVersion === NO_GLOBAL_LOCK_ROW)
    return NO_MACHINE_GLOBAL_LOCK_REPAIR;
  if (compareReleases({
    left: lockedVersion,
    right: version,
  },) >= 0)
    return NO_MACHINE_GLOBAL_LOCK_REPAIR;
  /**
   The one-row machine-global update, whose command the older-lock warning names.
   */
  const step: InstallStep = {
    program: 'chromapm',
    args: [
      'update',
      '--global',
      wrapperToolName,
    ],
    repository,
    markers: [
      'moved',
      'wrote',
    ],
  };
  return {
    step,
    lockedVersion,
  };
}
