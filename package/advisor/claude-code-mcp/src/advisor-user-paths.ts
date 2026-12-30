/**
 Paths of the Claude Code advisor server's files in the owner's folders.

 Settings live in the tool's configuration folder and the call ledger in its
 state folder, both inside `monochromatic-dev/advisor`, as
 `@monochromatic-dev/fs-path-tool-folders` resolves them for the running system.
 An absolute XDG folder still takes the place of the default one on Linux and
 macOS, and only an absolute XDG folder does so on Windows.

 @module
 */

import { homedir, } from 'node:os';
import {
  join,
  posix,
  win32,
} from 'node:path';
import {
  type ToolFolders,
  toolFolders,
} from '@monochromatic-dev/fs-path-tool-folders/ts';
import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

//region Constants

/**
 Vendor folder under the owner's configuration and state folders.
 */
const VENDOR_FOLDER_NAME = 'monochromatic-dev';

/**
 Server folder inside the vendor folder.
 */
const ADVISOR_FOLDER_NAME = 'advisor';

/**
 Settings file name inside the server folder.
 */
const SETTINGS_FILE_NAME = 'claude-code.jsonc';

/**
 Call ledger file name inside the server folder.
 */
const LEDGER_FILE_NAME = 'calls.jsonl';

/**
 Folder below the home folder the earlier Windows location kept settings in.
 */
const LEGACY_CONFIG_FOLDER = '.config';

//endregion Constants

//region Types

/**
 Sources for the owner's home and configuration folder overrides.

 Both default to the running process so callers normally pass nothing, while
 tests pass a disposable home and an empty environment.
 */
export type AdvisorUserPathOptions = {
  /**
   Owner's home folder, defaulting to the runtime's home folder.
   */
  readonly home?: string;
  /**
   Environment holding the folder overrides, defaulting to the process environment.
   */
  readonly environment?: Readonly<NodeJS.ProcessEnv>;
  /**
   System whose folder rules apply, defaulting to the running process's system.
   */
  readonly platform?: NodeJS.Platform;
};

//endregion Types

//region Helpers

/**
 Keeps only the absolute XDG overrides on Linux and macOS, matching the rule
 this package used before it shared the folder resolution.

 Windows keeps every value so the shared resolver applies its own absolute rule.

 @param platform - system deciding the folder rules

 @param environment - environment holding XDG overrides

 @returns environment with non-absolute non-Windows XDG overrides removed

 @example
 ```ts
 environmentWithUsableXdgOverrides({ platform: 'linux', environment: { XDG_CONFIG_HOME: 'relative' } });
 ```
 */
function environmentWithUsableXdgOverrides(
  {
    platform,
    environment,
  }: {
    readonly platform: NodeJS.Platform;
    readonly environment: Readonly<NodeJS.ProcessEnv>;
  },
): Readonly<NodeJS.ProcessEnv> {
  if (platform === 'win32')
    return environment;
  /**
   Configured XDG configuration folder, when it is absolute.
   */
  const config = environment.XDG_CONFIG_HOME;
  /**
   Configured XDG state folder, when it is absolute.
   */
  const state = environment.XDG_STATE_HOME;
  return {
    ...((config !== undefined) && posix.isAbsolute(config,) ? { XDG_CONFIG_HOME: config, } : {}),
    ...((state !== undefined) && posix.isAbsolute(state,) ? { XDG_STATE_HOME: state, } : {}),
  };
}

/**
 Resolves the advisor's folders through the shared tool-folder rule.

 @param options - owner's home folder, environment and system overrides

 @returns the advisor's four folders

 @example
 ```ts
 advisorFolders({ home: '/home/owner', environment: {}, platform: 'linux' });
 ```
 */
function advisorFolders(options: AdvisorUserPathOptions,): ToolFolders {
  /**
   Owner's home folder, defaulting to the runtime's home folder.
   */
  const home = options.home ?? homedir();
  /**
   Environment holding the folder overrides, defaulting to the process environment.
   */
  const environment = options.environment ?? process.env;
  /**
   System whose folder rules apply, defaulting to the running process's system.
   */
  const platform = options.platform ?? process.platform;
  return toolFolders({
    tool: ADVISOR_FOLDER_NAME,
    platform,
    environment: environmentWithUsableXdgOverrides({
      platform,
      environment,
    },),
    home,
  },);
}

/**
 Joins one file name inside a folder using the separator of the given system.

 @param folder - folder holding the file

 @param fileName - file name inside the folder

 @param platform - system deciding the separator

 @returns path of the file inside the folder

 @example
 ```ts
 fileInsideFolder({ folder: 'C:\\Users\\example\\AppData\\Roaming', fileName: 'claude-code.jsonc', platform: 'win32' });
 ```
 */
function fileInsideFolder(
  {
    folder,
    fileName,
    platform,
  }: {
    readonly folder: string;
    readonly fileName: string;
    readonly platform: NodeJS.Platform;
  },
): string {
  if (platform === 'win32')
    return win32.join(
      folder,
      fileName,
    );
  return posix.join(
    folder,
    fileName,
  );
}

//endregion Helpers

//region Public API

/**
 Resolve the settings file path inside the owner's configuration folder.

 @param options - owner's home folder, environment and system overrides

 @returns absolute settings file path

 @example
 ```ts
 advisorSettingsFilePath({ home: '/home/owner', environment: {} });
 ```
 */
export function advisorSettingsFilePath(options: AdvisorUserPathOptions = {},): string {
  return fileInsideFolder({
    folder: nonNullishOrThrow(advisorFolders(options,)
      .config,),
    fileName: SETTINGS_FILE_NAME,
    platform: options.platform ?? process.platform,
  },);
}

/**
 Resolve the call ledger path inside the owner's state folder.

 @param options - owner's home folder, environment and system overrides

 @returns absolute call ledger path

 @example
 ```ts
 advisorLedgerFilePath({ home: '/home/owner', environment: {} });
 ```
 */
export function advisorLedgerFilePath(options: AdvisorUserPathOptions = {},): string {
  return fileInsideFolder({
    folder: nonNullishOrThrow(advisorFolders(options,)
      .state,),
    fileName: LEDGER_FILE_NAME,
    platform: options.platform ?? process.platform,
  },);
}

/**
 Resolve the settings file path the earlier Windows version read under the home
 folder, used only when the new settings file is absent.

 @param options - owner's home folder and environment overrides

 @returns settings file path under the home folder's `.config` folder

 @example
 ```ts
 legacyAdvisorSettingsFilePath({ home: '/home/owner' });
 ```
 */
export function legacyAdvisorSettingsFilePath(options: AdvisorUserPathOptions = {},): string {
  /**
   Owner's home folder, defaulting to the runtime's home folder.
   */
  const home = options.home ?? homedir();
  return join(
    home,
    LEGACY_CONFIG_FOLDER,
    VENDOR_FOLDER_NAME,
    ADVISOR_FOLDER_NAME,
    SETTINGS_FILE_NAME,
  );
}

//endregion Public API
