/**
 Resolves where one tool of this repository keeps its configuration, state, data and cache folders on Linux, macOS and
 Windows.

 Linux and macOS use the XDG Base Directory Specification folders below the home folder, with `monochromatic-dev/<tool>`
 below each one. Windows uses `%APPDATA%\monochromatic-dev\<tool>` for configuration and
 `%LOCALAPPDATA%\monochromatic-dev\<tool>` for state, data and caches. An absolute XDG variable wins on Windows too.
 The system, environment and home folder are inputs so every system is tested on Linux.

 @module
 */

import { homedir, } from 'node:os';
import {
  posix,
  win32,
} from 'node:path';

//region Constants

/**
 Vendor folder every tool of this repository keeps its files below.
 */
const VENDOR_FOLDER_NAME = 'monochromatic-dev';

/**
 Folders a tool may keep files in.
 */
const TOOL_FOLDER_KINDS = [
  'config',
  'state',
  'data',
  'cache',
] as const;

/**
 One folder kind a tool may keep files in.
 */
export type ToolFolderKind = typeof TOOL_FOLDER_KINDS[number];

/**
 XDG variable naming each folder's base on Linux and macOS.
 */
const XDG_ENVIRONMENT_NAMES: Readonly<Record<ToolFolderKind, string>> = {
  config: 'XDG_CONFIG_HOME',
  state: 'XDG_STATE_HOME',
  data: 'XDG_DATA_HOME',
  cache: 'XDG_CACHE_HOME',
};

/**
 Folder below the home folder each kind uses when its XDG variable is unset or empty.
 */
const UNIX_HOME_FALLBACKS: Readonly<Record<ToolFolderKind, string>> = {
  config: '.config',
  state: posix.join(
    '.local',
    'state',
  ),
  data: posix.join(
    '.local',
    'share',
  ),
  cache: '.cache',
};

/**
 Windows variable naming each folder's base.
 */
const WINDOWS_ENVIRONMENT_NAMES: Readonly<Record<ToolFolderKind, string>> = {
  config: 'APPDATA',
  state: 'LOCALAPPDATA',
  data: 'LOCALAPPDATA',
  cache: 'LOCALAPPDATA',
};

/**
 Sentinel for an environment value or home folder that is absent or empty.
 */
const NO_ENVIRONMENT_VALUE: unique symbol = Symbol('environment value is absent or empty',);

/**
 Sentinel for a system whose variables name no usable folder base.
 */
const NO_FOLDER: unique symbol = Symbol('system has no usable folder base',);

//endregion Constants

//region Types

/**
 The folders one tool keeps its files in, each absent when its system has no usable base folder.
 */
export type ToolFolders = {
  /**
   Configuration folder of the tool.
   */
  readonly config?: string;
  /**
   State folder of the tool.
   */
  readonly state?: string;
  /**
   Data folder of the tool.
   */
  readonly data?: string;
  /**
   Cache folder of the tool.
   */
  readonly cache?: string;
};

/**
 Inputs that decide the folders of one tool.
 */
export type ToolFoldersOptions = {
  /**
   Name of the tool inside the vendor folder.
   */
  readonly tool: string;
  /**
   System whose folder and path rules apply, defaulting to the running process's system.
   */
  readonly platform?: NodeJS.Platform;
  /**
   Environment holding the XDG or Windows folder variables, defaulting to the process environment.
   */
  readonly environment?: Readonly<NodeJS.ProcessEnv>;
  /**
   Owner's home folder, defaulting to the runtime's home folder.
   */
  readonly home?: string;
};

//endregion Types

//region Helpers

/**
 Reads an environment value, returning a sentinel for an absent or empty variable.

 @param value - raw environment value

 @returns the value when it is non-empty, otherwise the absent sentinel

 @example
 ```ts
 nonEmptyEnvironmentValue(''); // NO_ENVIRONMENT_VALUE
 ```
 */
function nonEmptyEnvironmentValue(
  value: NodeJS.ProcessEnv[string],
): string | typeof NO_ENVIRONMENT_VALUE {
  if ((value === undefined) || (value === ''))
    return NO_ENVIRONMENT_VALUE;
  return value;
}

/**
 Joins a tool's folder below one base using one system's separator.

 @param system - system deciding the separator

 @param base - base folder the vendor folder lies under

 @param tool - tool folder inside the vendor folder

 @returns the tool's folder path

 @example
 ```ts
 toolFolderBelow({ system: 'win32', base: 'C:\\Users\\example\\AppData\\Local', tool: 'advisor' });
 ```
 */
function toolFolderBelow(
  {
    system,
    base,
    tool,
  }: {
    readonly system: 'unix' | 'win32';
    readonly base: string;
    readonly tool: string;
  },
): string {
  if (system === 'win32')
    return win32.join(
      base,
      VENDOR_FOLDER_NAME,
      tool,
    );
  return posix.join(
    base,
    VENDOR_FOLDER_NAME,
    tool,
  );
}

/**
 Resolves the base folder of one kind on Linux and macOS.

 @param kind - folder kind to resolve

 @param environment - environment holding XDG overrides

 @param home - owner's home folder

 @returns XDG or home fallback base folder, or the no-folder sentinel

 @example
 ```ts
 unixBaseFolder({ kind: 'config', environment: {}, home: '/home/owner' });
 ```
 */
function unixBaseFolder(
  {
    kind,
    environment,
    home,
  }: {
    readonly kind: ToolFolderKind;
    readonly environment: Readonly<NodeJS.ProcessEnv>;
    readonly home: string;
  },
): string | typeof NO_FOLDER {
  /**
   Configured XDG base folder, or the absent sentinel when unset or empty.
   */
  const configured = nonEmptyEnvironmentValue(environment[XDG_ENVIRONMENT_NAMES[kind]],);
  if (configured !== NO_ENVIRONMENT_VALUE)
    return configured;
  /**
   Home folder, or the absent sentinel when the caller gave none or an empty string.
   */
  const homeFolder = nonEmptyEnvironmentValue(home,);
  if (homeFolder === NO_ENVIRONMENT_VALUE)
    return NO_FOLDER;
  return posix.join(
    homeFolder,
    UNIX_HOME_FALLBACKS[kind],
  );
}

/**
 Resolves one folder kind on Linux and macOS.

 @param kind - folder kind to resolve

 @param environment - environment holding XDG overrides

 @param home - owner's home folder

 @param tool - tool folder inside the vendor folder

 @returns XDG or home fallback tool folder, or the no-folder sentinel

 @example
 ```ts
 unixToolFolder({ kind: 'config', environment: {}, home: '/home/owner', tool: 'advisor' });
 ```
 */
function unixToolFolder(
  {
    kind,
    environment,
    home,
    tool,
  }: {
    readonly kind: ToolFolderKind;
    readonly environment: Readonly<NodeJS.ProcessEnv>;
    readonly home: string;
    readonly tool: string;
  },
): string | typeof NO_FOLDER {
  /**
   Base folder the XDG variable or the home fallback names.
   */
  const base = unixBaseFolder({
    kind,
    environment,
    home,
  },);
  if (base === NO_FOLDER)
    return NO_FOLDER;
  return toolFolderBelow({
    system: 'unix',
    base,
    tool,
  },);
}

/**
 Resolves one folder kind on Windows.

 @param kind - folder kind to resolve

 @param environment - environment holding the Windows and XDG overrides

 @param tool - tool folder inside the vendor folder

 @returns Windows tool folder, or the no-folder sentinel when neither the XDG variable nor the Windows variable is usable

 @example
 ```ts
 windowsToolFolder({
   kind: 'config',
   environment: { APPDATA: 'C:\\Users\\example\\AppData\\Roaming' },
   tool: 'advisor',
 });
 ```
 */
function windowsToolFolder(
  {
    kind,
    environment,
    tool,
  }: {
    readonly kind: ToolFolderKind;
    readonly environment: Readonly<NodeJS.ProcessEnv>;
    readonly tool: string;
  },
): string | typeof NO_FOLDER {
  /**
   Configured Windows base folder, or the absent sentinel when its variable is unset or empty.
   */
  const configuredWindows = nonEmptyEnvironmentValue(environment[WINDOWS_ENVIRONMENT_NAMES[kind]],);
  /**
   Configured XDG base folder, or the absent sentinel when its variable is unset or empty.
   */
  const configuredXdg = nonEmptyEnvironmentValue(environment[XDG_ENVIRONMENT_NAMES[kind]],);
  /**
   Base folder the Windows variable or the absolute XDG variable names.
   */
  const base = ((configuredXdg !== NO_ENVIRONMENT_VALUE) && win32.isAbsolute(configuredXdg,))
    ? configuredXdg
    : configuredWindows;
  if (base === NO_ENVIRONMENT_VALUE)
    return NO_FOLDER;
  return toolFolderBelow({
    system: 'win32',
    base,
    tool,
  },);
}

/**
 Resolves one folder kind on the given system.

 @param kind - folder kind to resolve

 @param platform - system deciding the folder rule

 @param environment - environment holding folder overrides

 @param home - owner's home folder

 @param tool - tool folder inside the vendor folder

 @returns folder path, or the no-folder sentinel when the system has no usable base folder

 @example
 ```ts
 resolveToolFolder({ kind: 'config', platform: 'linux', environment: {}, home: '/home/owner', tool: 'advisor' });
 ```
 */
function resolveToolFolder(
  {
    kind,
    platform,
    environment,
    home,
    tool,
  }: {
    readonly kind: ToolFolderKind;
    readonly platform: NodeJS.Platform;
    readonly environment: Readonly<NodeJS.ProcessEnv>;
    readonly home: string;
    readonly tool: string;
  },
): string | typeof NO_FOLDER {
  if (platform === 'win32')
    return windowsToolFolder({
      kind,
      environment,
      tool,
    },);
  return unixToolFolder({
    kind,
    environment,
    home,
    tool,
  },);
}

//endregion Helpers

//region Public API

/**
 Resolves the four folders one tool keeps its files in.

 @param tool - name of the tool inside the vendor folder

 @param platform - system whose folder rules apply, defaulting to the running process's system

 @param environment - environment holding folder overrides, defaulting to the process environment

 @param home - owner's home folder, defaulting to the runtime's home folder

 @returns configuration, state, data and cache folders, each absent when its system has no usable base folder

 @example
 ```ts
 toolFolders({ tool: 'advisor', platform: 'win32', environment: { APPDATA: 'C:\\Users\\example\\AppData\\Roaming' }, home: 'C:\\Users\\example' });
 ```
 */
export function toolFolders(
  {
    tool,
    platform = process.platform,
    environment = process.env,
    home = homedir(),
  }: ToolFoldersOptions,
): ToolFolders {
  /**
   Configuration folder resolution, or the no-folder sentinel.
   */
  const config = resolveToolFolder({
    kind: 'config',
    platform,
    environment,
    home,
    tool,
  },);
  /**
   State folder resolution, or the no-folder sentinel.
   */
  const state = resolveToolFolder({
    kind: 'state',
    platform,
    environment,
    home,
    tool,
  },);
  /**
   Data folder resolution, or the no-folder sentinel.
   */
  const data = resolveToolFolder({
    kind: 'data',
    platform,
    environment,
    home,
    tool,
  },);
  /**
   Cache folder resolution, or the no-folder sentinel.
   */
  const cache = resolveToolFolder({
    kind: 'cache',
    platform,
    environment,
    home,
    tool,
  },);
  return {
    ...(config === NO_FOLDER ? {} : { config, }),
    ...(state === NO_FOLDER ? {} : { state, }),
    ...(data === NO_FOLDER ? {} : { data, }),
    ...(cache === NO_FOLDER ? {} : { cache, }),
  };
}

//endregion Public API
