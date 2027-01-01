/**
 The start-up files of the four shells of this machine, where the variables of the person put them.

 A fish configuration lives under `XDG_CONFIG_HOME`, with one `config.fish`, every `.fish` file of `conf.d` and the universal
 variables file. A zsh start-up file lives under `ZDOTDIR` when the person set it, otherwise in the home folder. A PowerShell 7
 profile lives under `XDG_CONFIG_HOME` in its `powershell` folder. The bash files stay in the home folder.

 @module
 */

import { readdir, } from 'node:fs/promises';
import {
  isAbsolute,
  join,
  relative,
} from 'node:path';
import { presenceFromFailure, } from './what-the-operating-system-answered.ts';
import { plainCauseOf, } from './rules-for-secret-values-and-their-sources.ts';
import { SecretEnvironmentUnreadableError, } from './secret-environment-unreadable-error.ts';
import type { EnvironmentOfThisMachine, } from './secret-values-in-the-files-of-this-machine.ts';

//region Types

/**
 Which shell reads a file, so one reader of each language is chosen.
 */
export type ShellStartFileKind = 'posix' | 'fish' | 'fish-universal' | 'powershell';

/**
 One start-up file of this machine and the shell that reads it.
 */
export type ShellStartFile = {
  /**
   The file's whole path.
   */
  readonly path: string;

  /**
   What a marker and a stop message name it as: its path from the home folder when it lies below it, otherwise its whole path.
   */
  readonly source: string;

  /**
   Which shell's reader reads it.
   */
  readonly kind: ShellStartFileKind;
};

//endregion Types

//region Paths

/**
 Names a file for a marker: its path from the home folder when it lies below it, otherwise its whole path.

 @param home - the home folder

 @param path - the file's whole path

 @returns the name a marker uses

 @example
 ```ts
 const source = sourceNameOfFile({ home: '/home/a', path: '/home/a/.zshrc', },); // '.zshrc'
 ```
 */
export function sourceNameOfFile({
  home,
  path,
}: {
  readonly home: string;
  readonly path: string
},): string {
  /**
   The file's path from the home folder.
   */
  const fromHome = relative(
    home,
    path,
  );
  return ((fromHome !== '') && (!fromHome.startsWith('..',))
    && (!isAbsolute(fromHome,)))
    ? fromHome
    : path;
}

/**
 The folder that holds a program's configuration: `XDG_CONFIG_HOME` when it names an absolute folder, otherwise `~/.config`.

 @param home - the home folder

 @param environment - the driver's own environment

 @returns the configuration folder

 @example
 ```ts
 const folder = configurationFolderOf({ home: '/home/a', environment: {}, },); // '/home/a/.config'
 ```
 */
function configurationFolderOf({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: EnvironmentOfThisMachine;
},): string {
  /**
   The value of `XDG_CONFIG_HOME`, when the person set a usable one.
   */
  const configured = environment.XDG_CONFIG_HOME;
  return ((typeof configured) === 'string') && (configured !== '')
    && isAbsolute(configured,)
    ? configured
    : join(
      home,
      '.config',
    );
}

/**
 The folder that holds a zsh start-up file: `ZDOTDIR` when set, otherwise the home folder.

 @param home - the home folder

 @param environment - the driver's own environment

 @returns the folder zsh reads its start-up files from

 @example
 ```ts
 const folder = zshFolderOf({ home: '/home/a', environment: {}, },); // '/home/a'
 ```
 */
function zshFolderOf({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: EnvironmentOfThisMachine;
},): string {
  /**
   The value of `ZDOTDIR`, when the person set one.
   */
  const configured = environment.ZDOTDIR;
  if (((typeof configured) !== 'string') || (configured === '')) {
    return home;
  }
  return isAbsolute(configured,)
    ? configured
    : join(
      home,
      configured,
    );
}

/**
 One path as a start file of one shell.

 @param home - the home folder a marker names it from

 @param path - the file's whole path

 @param kind - which shell reads it

 @returns the file record readers carry
 */
function startFileOf({
  home,
  path,
  kind,
}: {
  readonly home: string;
  readonly path: string;
  readonly kind: ShellStartFileKind;
},): ShellStartFile {
  return {
    path,
    source: sourceNameOfFile({
      home,
      path,
    },),
    kind,
  };
}

//endregion Paths

//region Files of each shell

/**
 The bash start-up files in the home folder, in the order the bash reader has always read them.

 @param home - the home folder

 @returns the bash files
 */
function bashStartFilesOf({ home, }: { readonly home: string },): readonly ShellStartFile[] {
  return [
    '.bashrc',
    '.bash_profile',
    '.profile',
  ].map(function bashFileOf(fileName,) {
    return startFileOf({
      home,
      path: join(
        home,
        fileName,
      ),
      kind: 'posix',
    },);
  },);
}

/**
 The zsh start-up files in the folder zsh reads them from.

 @param home - the home folder

 @param environment - the driver's own environment

 @returns the zsh files
 */
function zshStartFilesOf({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: EnvironmentOfThisMachine;
},): readonly ShellStartFile[] {
  /**
   The folder zsh reads them from.
   */
  const folder = zshFolderOf({
    home,
    environment,
  },);
  return [
    '.zshrc',
    '.zshenv',
    '.zprofile',
  ].map(function zshFileOf(fileName,) {
    return startFileOf({
      home,
      path: join(
        folder,
        fileName,
      ),
      kind: 'posix',
    },);
  },);
}

/**
 The files of a fish `conf.d` folder, sorted by name, or none when the folder is not there.

 @param home - the home folder a marker names them from

 @param confDFolder - the fish `conf.d` folder

 @returns the `.fish` files that are there

 @throws SecretEnvironmentUnreadableError when the folder is there and cannot be listed
 */
async function fishConfDFilesOf({
  home,
  confDFolder,
}: {
  readonly home: string;
  readonly confDFolder: string;
},): Promise<readonly ShellStartFile[]> {
  try {
    /**
     Every entry of the folder, with its file type.
     */
    const entries = await readdir(
      confDFolder,
      { withFileTypes: true, },
    );
    return entries
      .filter(function isFishFile(entry,) {
        return entry.name
          .endsWith('.fish',);
      },)
      .map(function entryNameOf(entry,) {
        return entry.name;
      },)
      .toSorted()
      .map(function confDFileOf(fileName,) {
        return startFileOf({
          home,
          path: join(
            confDFolder,
            fileName,
          ),
          kind: 'fish',
        },);
      },);
  }
  catch (error) {
    /**
     What the operating system said about the folder.
     */
    const presence = await presenceFromFailure({
      path: confDFolder,
      error,
    },);
    if ('absent' in presence) {
      return [];
    }
    throw new SecretEnvironmentUnreadableError({
      source: sourceNameOfFile({
        home,
        path: confDFolder,
      },),
      cause: plainCauseOf(error,),
    },);
  }
}

/**
 The fish files: its `config.fish`, every `.fish` file of `conf.d`, and its universal variables file.

 @param home - the home folder

 @param environment - the driver's own environment

 @returns the fish files
 */
async function fishStartFilesOf({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: EnvironmentOfThisMachine;
},): Promise<readonly ShellStartFile[]> {
  /**
   The folder fish keeps its configuration in.
   */
  const fishFolder = join(
    configurationFolderOf({
      home,
      environment,
    },),
    'fish',
  );
  return [
    startFileOf({
      home,
      path: join(
        fishFolder,
        'config.fish',
      ),
      kind: 'fish',
    },),
    ...await fishConfDFilesOf({
      home,
      confDFolder: join(
        fishFolder,
        'conf.d',
      ),
    },),
    startFileOf({
      home,
      path: join(
        fishFolder,
        'fish_variables',
      ),
      kind: 'fish-universal',
    },),
  ];
}

/**
 The PowerShell 7 profiles: the one for every host and the one for this host, in the `powershell` configuration folder.

 @param home - the home folder

 @param environment - the driver's own environment

 @returns the PowerShell profile files
 */
function powerShellStartFilesOf({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: EnvironmentOfThisMachine;
},): readonly ShellStartFile[] {
  /**
   The folder PowerShell 7 keeps its profiles in.
   */
  const folder = join(
    configurationFolderOf({
      home,
      environment,
    },),
    'powershell',
  );
  return [
    'profile.ps1',
    'Microsoft.PowerShell_profile.ps1',
  ].map(function profileOf(fileName,) {
    return startFileOf({
      home,
      path: join(
        folder,
        fileName,
      ),
      kind: 'powershell',
    },);
  },);
}

//endregion Files of each shell

/**
 Every start-up file of the four shells that a run must read, where the variables of the person put each.

 @param home - the home folder

 @param environment - the driver's own environment, which names `XDG_CONFIG_HOME` and `ZDOTDIR`

 @returns the files, in a fixed order

 @throws SecretEnvironmentUnreadableError when a fish `conf.d` folder is there and cannot be listed

 @example
 ```ts
 const files = await shellStartFilesOfMachine({ home: '/home/a', environment: {}, },);
 ```
 */
export async function shellStartFilesOfMachine({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: EnvironmentOfThisMachine;
},): Promise<readonly ShellStartFile[]> {
  return [
    ...bashStartFilesOf({ home, },),
    ...zshStartFilesOf({
      home,
      environment,
    },),
    ...await fishStartFilesOf({
      home,
      environment,
    },),
    ...powerShellStartFilesOf({
      home,
      environment,
    },),
  ];
}
