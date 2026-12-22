/**
 Input validation and absolute target paths for settings installation and rollback.
 */

import {
  isAbsolute,
  join,
  resolve,
} from 'node:path';

import { SettingsInstallationError, } from './install-settings-error.ts';

//region Constants

/**
 The settings file name inside the Pi agent directory.
 */
const SETTINGS_FILE_NAME = 'settings.json';

/**
 The processes extension configuration path parts under the agent directory.
 */
const PROCESSES_FILE_PARTS: readonly string[] = [
  'extensions',
  'processes.json',
];

/**
 The private directory holding rollback evidence inside the agent directory.
 */
const STATE_DIRECTORY_NAME = '.pi-resource-limit-install';

/**
 The rollback record file name inside the private directory.
 */
const STATE_FILE_NAME = 'transaction.json';

/**
 Permission bits compared and preserved on ordinary files.
 */
export const FILE_MODE_MASK = 0o777;

/**
 Permission mode of a newly written configuration file.
 */
export const NEW_CONFIG_MODE = 0o600;

/**
 Permission mode of the private rollback directory.
 */
export const PRIVATE_DIRECTORY_MODE = 0o700;

/**
 Permission mode of the private rollback record.
 */
export const PRIVATE_FILE_MODE = 0o600;

//endregion Constants

//region Types

/**
 The absolute paths of every input and managed target of one operation.
 */
export type SettingsInstallOptions = {
  /**
   Absolute Pi agent directory holding settings and extensions.
   */
  readonly agentDirectory: string;

  /**
   Absolute directory of this package.
   */
  readonly packageDirectory: string;

  /**
   Absolute path of the built process shell adapter.
   */
  readonly processShellPath: string;
};

/**
 Resolved absolute paths of every managed target derived from one input.
 */
export type SettingsPaths = {
  /**
   Normalized Pi agent directory.
   */
  readonly agentDirectory: string;

  /**
   Normalized package directory.
   */
  readonly packageDirectory: string;

  /**
   Normalized process shell artifact path.
   */
  readonly processShellPath: string;

  /**
   Absolute Pi settings file path.
   */
  readonly settingsFile: string;

  /**
   Absolute processes configuration file path.
   */
  readonly processesFile: string;

  /**
   Absolute private rollback directory path.
   */
  readonly stateDirectory: string;

  /**
   Absolute private rollback record path.
   */
  readonly stateFile: string;

};

/**
 A file as found before mutation.
 */
export type FileSnapshot =
  | { readonly kind: 'absent' }
    | {
      readonly kind: 'present';
      readonly text: string;
      readonly mode: number;
    };

//endregion Types

//region Paths

/**
 Requires an absolute path and resolves its normalized spelling.

 @param value - supplied path

 @param name - argument name named in a refusal

 @returns the absolute normalized path

 @throws SettingsInstallationError when the value is not absolute
 */
function requireAbsolutePath({
  value,
  name,
}: {
  readonly value: string;
  readonly name: string;
},): string {
  if (!isAbsolute(value,)) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${name} path must be absolute, but received "${value}"; nothing was changed.`,
    },);
  }
  return resolve(value,);
}

/**
 Validates all three inputs and builds their absolute target paths.

 @param agentDirectory - Pi agent directory

 @param packageDirectory - this package's directory

 @param processShellPath - built process shell adapter

 @returns normalized managed target paths

 @throws SettingsInstallationError when any supplied path is not absolute

 @example
 ```ts
 const paths = settingsPathsOf({
   agentDirectory: '/fixture/user/.pi/agent',
   packageDirectory: '/repo/package/pi-plugin/resource-limit',
   processShellPath: '/repo/package/pi-plugin/resource-limit/bin/pi-resource-process-shell',
 });
 ```
 */
export function settingsPathsOf({
  agentDirectory,
  packageDirectory,
  processShellPath,
}: SettingsInstallOptions,): SettingsPaths {
  /**
   Normalized Pi agent directory.
   */
  const agent = requireAbsolutePath({
    value: agentDirectory,
    name: 'agentDirectory',
  },);
  /**
   Normalized package directory.
   */
  const packageDirectoryPath = requireAbsolutePath({
    value: packageDirectory,
    name: 'packageDirectory',
  },);
  /**
   Normalized process shell artifact path.
   */
  const processShellPathValue = requireAbsolutePath({
    value: processShellPath,
    name: 'processShellPath',
  },);
  /**
   Absolute Pi settings file path.
   */
  const settingsFile = join(
    agent,
    SETTINGS_FILE_NAME,
  );
  /**
   Absolute processes configuration path.
   */
  const processesFile = join(
    agent,
    ...PROCESSES_FILE_PARTS,
  );
  /**
   Absolute private rollback directory path.
   */
  const stateDirectory = join(
    agent,
    STATE_DIRECTORY_NAME,
  );
  return {
    agentDirectory: agent,
    packageDirectory: packageDirectoryPath,
    processShellPath: processShellPathValue,
    settingsFile,
    processesFile,
    stateDirectory,
    stateFile: join(
      stateDirectory,
      STATE_FILE_NAME,
    ),
  };
}

//endregion Paths
