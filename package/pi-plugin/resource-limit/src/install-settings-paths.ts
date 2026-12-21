/**
 Input validation and absolute target paths for settings installation and rollback.
 */

import {
  dirname,
  isAbsolute,
  join,
  relative,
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
 The launcher link path parts under the agent directory.
 */
const LAUNCHER_LINK_PARTS: readonly string[] = [
  'bin',
  'pi',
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
 The suffix of temporary files written before atomic publication.
 */
const TEMPORARY_SUFFIX = '.pi-resource-limit.tmp';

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
   Absolute Pi agent directory holding settings, extensions, and bin.
   */
  readonly agentDirectory: string;

  /**
   Absolute directory of this package.
   */
  readonly packageDirectory: string;

  /**
   Absolute path of the built launcher artifact.
   */
  readonly launcherPath: string;

  /**
   Absolute path of the built process shell adapter.
   */
  readonly processShellPath: string;
};

/**
 Resolved absolute paths and deterministic temporary paths derived from one input.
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
   Normalized launcher artifact path.
   */
  readonly launcherPath: string;

  /**
   Normalized process shell artifact path.
   */
  readonly processShellPath: string;

  /**
   Absolute Pi settings file path.
   */
  readonly settingsFile: string;

  /**
   Temporary sibling path for the settings file.
   */
  readonly settingsTemp: string;

  /**
   Absolute processes configuration file path.
   */
  readonly processesFile: string;

  /**
   Temporary sibling path for the processes configuration.
   */
  readonly processesTemp: string;

  /**
   Absolute launcher link path.
   */
  readonly launcherLink: string;

  /**
   Temporary sibling path for the launcher link.
   */
  readonly launcherTemp: string;

  /**
   Absolute private rollback directory path.
   */
  readonly stateDirectory: string;

  /**
   Absolute private rollback record path.
   */
  readonly stateFile: string;

  /**
   Temporary sibling path for the rollback record.
   */
  readonly stateTemp: string;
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

/**
 A launcher target as found before mutation.
 */
export type LinkSnapshot =
  | { readonly kind: 'absent' }
    | {
      readonly kind: 'symlink';
      readonly target: string;
    };

/**
 What exists at the launcher link path.
 */
export type LinkObservation =
  | { readonly kind: 'absent' }
    | {
      readonly kind: 'symlink';
      readonly target: string;
      readonly userId: number;
    }
    | { readonly kind: 'other' };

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
 Validates all four inputs and builds their absolute target paths.

 @param agentDirectory - Pi agent directory

 @param packageDirectory - this package's directory

 @param launcherPath - built launcher artifact

 @param processShellPath - built process shell adapter

 @returns normalized paths and their temporary siblings

 @throws SettingsInstallationError when any supplied path is not absolute

 @example
 ```ts
 const paths = settingsPathsOf({
   agentDirectory: '/home/user/.pi/agent',
   packageDirectory: '/repo/package/pi-plugin/resource-limit',
   launcherPath: '/repo/package/pi-plugin/resource-limit/bin/pi',
   processShellPath: '/repo/package/pi-plugin/resource-limit/bin/pi-resource-process-shell',
 });
 ```
 */
export function settingsPathsOf({
  agentDirectory,
  packageDirectory,
  launcherPath,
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
   Normalized launcher artifact path.
   */
  const launcherPathValue = requireAbsolutePath({
    value: launcherPath,
    name: 'launcherPath',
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
   Absolute launcher link path.
   */
  const launcherLink = join(
    agent,
    ...LAUNCHER_LINK_PARTS,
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
    launcherPath: launcherPathValue,
    processShellPath: processShellPathValue,
    settingsFile,
    settingsTemp: join(
      dirname(settingsFile,),
      `.${SETTINGS_FILE_NAME}${TEMPORARY_SUFFIX}`,
    ),
    processesFile,
    processesTemp: join(
      dirname(processesFile,),
      `.processes.json${TEMPORARY_SUFFIX}`,
    ),
    launcherLink,
    launcherTemp: join(
      dirname(launcherLink,),
      `.pi${TEMPORARY_SUFFIX}`,
    ),
    stateDirectory,
    stateFile: join(
      stateDirectory,
      STATE_FILE_NAME,
    ),
    stateTemp: join(
      stateDirectory,
      `.${STATE_FILE_NAME}${TEMPORARY_SUFFIX}`,
    ),
  };
}

/**
 Says whether a path sits strictly inside a directory.

 @param child - path to test

 @param parent - enclosing directory

 @returns whether the child is strictly below the parent

 @example
 ```ts
 const inside = isPathInsideDirectory({ child: '/a/b', parent: '/a' });
 ```
 */
export function isPathInsideDirectory({
  child,
  parent,
}: {
  readonly child: string;
  readonly parent: string;
},): boolean {
  /**
   Relative path from parent to child.
   */
  const relativePath = relative(
    parent,
    child,
  );
  if (relativePath === '') {
    return false;
  }
  return (!relativePath.startsWith('..',)) && (!isAbsolute(relativePath,));
}

/**
 Resolves a symlink target text relative to the link's directory.

 @param linkPath - path of the symlink

 @param target - target text as stored in the link

 @returns the normalized absolute target path

 @example
 ```ts
 const target = resolvedLinkTarget({ linkPath: '/a/bin/pi', target: '../launcher.mjs' });
 ```
 */
export function resolvedLinkTarget({
  linkPath,
  target,
}: {
  readonly linkPath: string;
  readonly target: string;
},): string {
  return isAbsolute(target,)
    ? resolve(target,)
    : resolve(
      dirname(linkPath,),
      target,
    );
}

//endregion Paths
