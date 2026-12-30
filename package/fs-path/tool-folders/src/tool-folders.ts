/**
 Says where one tool of this repository keeps its configuration, state, data and cache on Linux, macOS and Windows.

 It reads no disk. The system, the environment and the home folder are inputs, so every system is tested on Linux.

 @module
 */

import { homedir, } from 'node:os';
import {
  posix,
  win32,
} from 'node:path';

/**
 Folder that holds every tool of this repository below each base folder.
 */
const PUBLISHER_FOLDER = 'monochromatic-dev';

/**
 What `win32.parse` gives as the root of a path that names no drive and no server. Such a path means another place on
 every drive, so it says nowhere.
 */
const ROOTS_WITHOUT_A_DRIVE: ReadonlySet<string> = new Set([
  '/',
  '\\',
],);

/**
 Where one kind of file lies on each system.
 */
type FolderRule = {
  /**
   Variable that wins on every system when it holds an absolute path.
   */
  readonly xdgVariable: string;
  /**
   Folder below the home folder on Linux and macOS.
   */
  readonly unixDefault: string;
  /**
   Variable in which Windows names the folder.
   */
  readonly windowsVariable: string;
  /**
   Folder below the home folder that this variable names on a Windows nobody changed.
   */
  readonly windowsDefault: string;
};

/**
 Rule for configuration, which follows a person to another Windows computer.
 */
const CONFIG: FolderRule = {
  xdgVariable: 'XDG_CONFIG_HOME',
  unixDefault: '.config',
  windowsVariable: 'APPDATA',
  windowsDefault: String.raw`AppData\Roaming`,
};

/**
 What the kinds that stay on one Windows computer share.
 */
const WINDOWS_LOCAL = {
  windowsVariable: 'LOCALAPPDATA',
  windowsDefault: String.raw`AppData\Local`,
} as const;

/**
 Rule for state, such as a record of earlier calls.
 */
const STATE: FolderRule = {
  xdgVariable: 'XDG_STATE_HOME',
  unixDefault: '.local/state',
  ...WINDOWS_LOCAL,
};

/**
 Rule for data, such as programs a tool installed.
 */
const DATA: FolderRule = {
  xdgVariable: 'XDG_DATA_HOME',
  unixDefault: '.local/share',
  ...WINDOWS_LOCAL,
};

/**
 Rule for caches, which may be deleted at any time.
 */
const CACHE: FolderRule = {
  xdgVariable: 'XDG_CACHE_HOME',
  unixDefault: '.cache',
  ...WINDOWS_LOCAL,
};

/**
 The four folders of one tool. None of them has to exist.
 */
export type ToolFolders = {
  /**
   Folder of what a person sets.
   */
  readonly config: string;
  /**
   Folder of what the tool remembers.
   */
  readonly state: string;
  /**
   Folder of what the tool installs or keeps for a person.
   */
  readonly data: string;
  /**
   Folder of what the tool can make again.
   */
  readonly cache: string;
};

/**
 What decides the folders of one tool.
 */
export type ToolFoldersOptions = {
  /**
   Name of the tool's own folder.
   */
  readonly tool: string;
  /**
   System whose rule applies, the running one by default.
   */
  readonly platform?: NodeJS.Platform;
  /**
   Variables to read, those of this process by default.
   */
  readonly environment?: Readonly<NodeJS.ProcessEnv>;
  /**
   Absolute path of the person's home folder, that of the running system by default.
   */
  readonly home?: string;
};

/**
 Whether a variable names a folder, which only an absolute path does.

 @param value - text of the variable, absent when it is not set

 @param isWindows - whether the path follows the rules of Windows

 @returns whether the folder can be used

 @example
 ```ts
 namesAFolder({ value: 'relative', isWindows: false, }); // false
 ```
 */
function namesAFolder(
  {
    value,
    isWindows,
  }: {
    readonly value: string;
    readonly isWindows: boolean;
  },
): boolean {
  if (!isWindows)
    return posix.isAbsolute(value,);
  /**
   Drive or server the path starts with.
   */
  const { root, } = win32.parse(value,);
  return win32.isAbsolute(value,) && (!ROOTS_WITHOUT_A_DRIVE.has(root,));
}

/**
 Says where one tool keeps its configuration, state, data and cache.

 @param tool - name of the tool's own folder

 @param platform - system whose rule applies

 @param environment - variables that may name the base folders

 @param home - absolute path of the person's home folder

 @returns absolute path of each folder

 @example
 ```ts
 toolFolders({ tool: 'advisor', platform: 'linux', environment: {}, home: '/home/owner', }).config;
 // '/home/owner/.config/monochromatic-dev/advisor'
 ```
 */
export function toolFolders({
  tool,
  platform = process.platform,
  environment = process.env,
  home = homedir(),
}: ToolFoldersOptions,): ToolFolders {
  /**
   Whether the folders and paths are those of Windows.
   */
  const isWindows = platform === 'win32';
  /**
   Path functions of the asked system.
   */
  const paths = isWindows ? win32 : posix;

  /**
   Says where the tool keeps one kind of file.

   @param rule - places of this kind on each system

   @returns absolute path of the folder
   */
  function folderBy(rule: FolderRule,): string {
    /**
     Variables that may name the base folder, the first that does wins.
     */
    const variables = isWindows
      ? [
        rule.xdgVariable,
        rule.windowsVariable,
      ]
      : [rule.xdgVariable,];
    /**
     Base folder the variables name, absent when none of them does.
     */
    const named = variables
      .map(function valueOf(variable,) {
        return environment[variable] ?? '';
      },)
      .find(function isNamed(value,) {
        return namesAFolder({
          value,
          isWindows,
        },);
      },);
    return paths.join(
      named ?? paths.join(
        home,
        isWindows ? rule.windowsDefault : rule.unixDefault,
      ),
      PUBLISHER_FOLDER,
      tool,
    );
  }

  return {
    config: folderBy(CONFIG,),
    state: folderBy(STATE,),
    data: folderBy(DATA,),
    cache: folderBy(CACHE,),
  };
}
