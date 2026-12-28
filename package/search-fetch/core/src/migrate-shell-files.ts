/**
 Locates the shell start files the one-time credential migration reads and cleans.

 Bash and zsh keep their start file in the home folder (zsh under `ZDOTDIR` when the person set it), fish keeps
 `config.fish` and every `conf.d/*.fish` under `XDG_CONFIG_HOME`, and PowerShell 7 keeps its profiles in the
 `powershell` folder there.

 @module
 */

import {
  readdir,
  stat,
} from 'node:fs/promises';
import {
  isAbsolute,
  join,
  relative,
} from 'node:path';
import {
  isMissingFile,
  type Present,
} from './migrate-file-reads.ts';

//region Types

/**
 Which shell syntax a start file uses.
 */
export type ShellKind = 'posix' | 'fish' | 'pwsh';

/**
 One existing start file the migration may clean.
 */
export type ShellStartFile = {
  /**
   Absolute path of the file.
   */
  readonly path: string;

  /**
   Path shown in the migration message: relative to home when it lies below it.
   */
  readonly label: string;

  /**
   Syntax the file uses.
   */
  readonly kind: ShellKind;
};

//endregion Types

//region Paths

/**
 Path relative to home when it lies below it, otherwise the whole path.

 @param home - disposable or real home folder

 @param path - file path

 @returns label the migration prints

 @example
 ```ts
 labelOfFile({ home: '/home/a', path: '/home/a/.zshrc', }); // '.zshrc'
 ```
 */
function labelOfFile({
  home,
  path,
}: {
  readonly home: string;
  readonly path: string;
}): string {
  /**
   Path from the home folder.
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
 Configuration folder of fish and PowerShell: `XDG_CONFIG_HOME` when absolute, otherwise `~/.config`.

 @param home - home folder

 @param environment - process environment

 @returns configuration folder

 @example
 ```ts
 configurationFolderOf({ home: '/home/a', environment: {}, }); // '/home/a/.config'
 ```
 */
function configurationFolderOf({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
}): string {
  /**
   Value of `XDG_CONFIG_HOME`.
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
 Folder zsh reads its start file from: `ZDOTDIR` when set, otherwise the home folder.

 @param home - home folder

 @param environment - process environment

 @returns folder holding `.zshrc`

 @example
 ```ts
 zshFolderOf({ home: '/home/a', environment: {}, }); // '/home/a'
 ```
 */
function zshFolderOf({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
}): string {
  /**
   Value of `ZDOTDIR`.
   */
  const configured = environment.ZDOTDIR;
  if (((typeof configured) !== 'string') || (configured === ''))
    return home;
  return isAbsolute(configured,)
    ? configured
    : join(
      home,
      configured,
    );
}

/**
 Narrows a candidate path to a present start file when the path is an existing regular file.

 @param candidate - path, label, and syntax to test

 @returns presence-tagged start file

 @throws when stat fails for a reason other than a missing file
 */
async function existingFileOf(candidate: ShellStartFile,): Promise<Present<ShellStartFile>> {
  try {
    /**
     File metadata.
     */
    const metadata = await stat(candidate.path,);
    return metadata.isFile()
      ? {
        present: true,
        value: candidate,
      }
      : { present: false, };
  }
  catch (error: unknown) {
    if (isMissingFile(error,))
      return { present: false, };
    throw error;
  }
}

//endregion Paths

//region Files of each shell

/**
 Fish start files that exist: `config.fish` first, then sorted `conf.d/*.fish`.

 @param home - home folder

 @param environment - process environment

 @returns existing fish start files

 @example
 ```ts
 await fishStartFilesOf({ home: '/home/a', environment: {}, });
 ```
 */
async function fishStartFilesOf({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
}): Promise<readonly ShellStartFile[]> {
  /**
   Fish configuration folder.
   */
  const fishFolder = join(
    configurationFolderOf({
      home,
      environment,
    },),
    'fish',
  );
  /**
   Conf.d file names, sorted, empty when the folder is absent.
   */
  const confDNames = await (async function readConfDNames(): Promise<readonly string[]> {
    try {
      /**
       Conf.d entries.
       */
      const entries = await readdir(
        join(
          fishFolder,
          'conf.d',
        ),
        { withFileTypes: true, },
      );
      return entries
        .filter(function isFishFile(entry,) {
          return entry.isFile()
            && entry.name
              .endsWith('.fish',);
        },)
        .map(function nameOfEntry(entry,) {
          return entry.name;
        },)
        .toSorted();
    }
    catch (error: unknown) {
      if (isMissingFile(error,))
        return [];
      throw error;
    }
  })();
  /**
   Candidate fish start files, kept only when they exist.
   */
  const candidates: ShellStartFile[] = [
    join(
      fishFolder,
      'config.fish',
    ),
    ...confDNames.map(function confDPath(name,) {
      return join(
        fishFolder,
        'conf.d',
        name,
      );
    },),
  ].map(function withLabel(path,): ShellStartFile {
    return {
      path,
      label: labelOfFile({
        home,
        path,
      },),
      kind: 'fish',
    };
  },);
  /**
   Existing fish files in order.
   */
  const existing = (await Promise.all(candidates.map(function existingCandidate(candidate,) {
    return existingFileOf(candidate,);
  },),))
    .flatMap(function presentValue(file,) {
      return file.present ? [file.value,] : [];
    },);
  return existing;
}

/**
 PowerShell 7 profiles that exist: the all-hosts profile and the current-host profile.

 @param home - home folder

 @param environment - process environment

 @returns existing PowerShell profile files

 @example
 ```ts
 await powerShellStartFilesOf({ home: '/home/a', environment: {}, });
 ```
 */
async function powerShellStartFilesOf({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
}): Promise<readonly ShellStartFile[]> {
  /**
   Folder PowerShell 7 keeps profiles in.
   */
  const folder = join(
    configurationFolderOf({
      home,
      environment,
    },),
    'powershell',
  );
  /**
   Candidate profile records.
   */
  const candidates: readonly ShellStartFile[] = [
    'profile.ps1',
    'Microsoft.PowerShell_profile.ps1',
  ].map(function profileRecord(name,): ShellStartFile {
    /**
     Whole path of this profile.
     */
    const path = join(
      folder,
      name,
    );
    return {
      path,
      label: labelOfFile({
        home,
        path,
      },),
      kind: 'pwsh',
    };
  },);
  /**
   Existing profile files.
   */
  const existing = (await Promise.all(candidates.map(function existingCandidate(candidate,) {
    return existingFileOf(candidate,);
  },),))
    .flatMap(function presentValue(file,) {
      return file.present ? [file.value,] : [];
    },);
  return existing;
}

/**
 Candidate bash and zsh start files, when they exist.

 @param home - home folder

 @param environment - process environment

 @returns existing bash and zsh start files
 */
async function posixStartFilesOf({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
}): Promise<readonly ShellStartFile[]> {
  /**
   Folder zsh reads `.zshrc` from.
   */
  const zshFolder = zshFolderOf({
    home,
    environment,
  },);
  /**
   Candidate POSIX start file paths.
   */
  const paths: readonly string[] = [
    join(
      home,
      '.bashrc',
    ),
    join(
      zshFolder,
      '.zshrc',
    ),
  ];
  /**
   Existing POSIX files.
   */
  const existing = (await Promise.all(paths.map(function existingPath(path,) {
    return existingFileOf({
      path,
      label: labelOfFile({
        home,
        path,
      },),
      kind: 'posix',
    },);
  },),))
    .flatMap(function presentValue(file,) {
      return file.present ? [file.value,] : [];
    },);
  return existing;
}

//endregion Files of each shell

/**
 Every existing start file of the four shells, in a fixed order, each with its syntax and printed label.

 @param home - home folder

 @param environment - process environment naming `XDG_CONFIG_HOME` and `ZDOTDIR`

 @returns existing start files

 @throws when a fish `conf.d` folder exists and cannot be listed, or a file cannot be statted for another reason

 @example
 ```ts
 await existingShellStartFiles({ home: '/home/a', environment: {}, });
 ```
 */
export async function existingShellStartFiles({
  home,
  environment,
}: {
  readonly home: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
}): Promise<readonly ShellStartFile[]> {
  return [
    ...await posixStartFilesOf({
      home,
      environment,
    },),
    ...await fishStartFilesOf({
      home,
      environment,
    },),
    ...await powerShellStartFilesOf({
      home,
      environment,
    },),
  ];
}
