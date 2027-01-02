/**
 Writes the folder mvm bakes its images from: `recipe.json`, `linux.sh` and
 `windows.ps1`, with every lock value already substituted as text.

 @module
 */

import {
  mkdir,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
  resolve,
} from 'node:path';

import { devToolsRecipeOf, } from './dev-tools-recipe.ts';
import type {
  DevToolsArchitecture,
  DevToolsSystem,
} from './dev-tools-recipe-systems.ts';
import {
  windowsDevToolsRecipeFor,
  type WindowsDevToolsRecipeBase,
} from './windows-dev-tools-recipe.ts';

//region Files

/**
 The three files of one recipe folder, before they are written.

 @example
 ```ts
 const files = await recipeFilesOf({ root: process.cwd(), windowsBase });
 ```
 */
export type RecipeFolderFiles = {
  readonly recipeJson: string;
  readonly linuxScript: string;
  readonly windowsScript: string;
};

/**
 The `recipe.json` manifest naming the three targets and their scripts.

 @returns canonical JSON with a trailing newline
 */
function recipeJsonTextOf(): string {
  /**
   The manifest object before it is written as JSON.
   */
  const manifest = {
    cachyos: {
      base: 'cachyos',
      script: 'linux.sh',
    },
    ubuntu: {
      base: 'ubuntu',
      script: 'linux.sh',
    },
    windows: {
      base: 'windows',
      script: 'windows.ps1',
    },
  };
  return `${JSON.stringify(
    manifest,
    null,
    2,
  )}\n`;
}

/**
 Builds the recipe folder's three files from one repository lock.

 @param root - folder holding `chromapm.lock.json`

 @param system - system the Linux script prepares

 @param architecture - architecture the Linux script's archives run on

 @param windowsBase - plain Windows template name and byte length the PowerShell digest covers

 @returns the three file texts

 @throws Error when the lock cannot be read or lacks a release the recipe needs

 @example
 ```ts
 const files = await recipeFilesOf({ root: process.cwd(), system: 'ubuntu', architecture: 'x64', windowsBase });
 ```
 */
export async function recipeFilesOf({
  architecture = 'x64',
  root,
  system = 'ubuntu',
  windowsBase,
}: {
  readonly architecture?: DevToolsArchitecture;
  readonly root: string;
  readonly system?: DevToolsSystem;
  readonly windowsBase: WindowsDevToolsRecipeBase;
},): Promise<RecipeFolderFiles> {
  return {
    linuxScript: (await devToolsRecipeOf({
      architecture,
      root,
      system,
    },)).script,
    recipeJson: recipeJsonTextOf(),
    windowsScript: (await windowsDevToolsRecipeFor({
      base: windowsBase,
      root,
    },)).script,
  };
}

/**
 Writes one recipe folder for mvm to bake from.

 @param outDir - folder that receives `recipe.json`, `linux.sh` and `windows.ps1`

 @param root - folder holding `chromapm.lock.json`

 @param system - system the Linux script prepares

 @param architecture - architecture the Linux script's archives run on

 @param windowsBase - plain Windows template name and byte length the PowerShell digest covers

 @returns the folder path

 @throws Error when the lock cannot be read or the folder cannot be written

 @example
 ```ts
 await writeRecipe({ outDir: 'dist/monochromatic-dev-tools', root: process.cwd(), windowsBase });
 ```
 */
export async function writeRecipe({
  architecture = 'x64',
  outDir,
  root,
  system = 'ubuntu',
  windowsBase,
}: {
  readonly architecture?: DevToolsArchitecture;
  readonly outDir: string;
  readonly root: string;
  readonly system?: DevToolsSystem;
  readonly windowsBase: WindowsDevToolsRecipeBase;
},): Promise<string> {
  /**
   The three files the folder holds.
   */
  const files = await recipeFilesOf({
    architecture,
    root,
    system,
    windowsBase,
  },);
  await mkdir(
    outDir,
    { recursive: true, },
  );
  await Promise.all([
    writeFile(
      join(
        outDir,
        'recipe.json',
      ),
      files.recipeJson,
      'utf8',
    ),
    writeFile(
      join(
        outDir,
        'linux.sh',
      ),
      files.linuxScript,
      'utf8',
    ),
    writeFile(
      join(
        outDir,
        'windows.ps1',
      ),
      files.windowsScript,
      'utf8',
    ),
  ],);
  return outDir;
}

/**
 The plain Windows template metadata one path names.

 @param plainTemplatePath - path of the plain Windows template

 @returns its base name and byte length

 @throws Error when the template cannot be read
 */
async function windowsBaseOfPath(plainTemplatePath: string,): Promise<WindowsDevToolsRecipeBase> {
  /**
   Metadata of the plain template file.
   */
  const metadata = await stat(plainTemplatePath,);
  return {
    name: basename(plainTemplatePath,),
    size: metadata.size,
  };
}

//endregion Files

//region Command line

/**
 Value of one long flag or its default.

 @param args - command line arguments after the script path

 @param flag - flag name with its leading dashes

 @param fallback - value used when the flag is absent

 @returns the flag's value or the fallback
 */
function flagValueOf({
  args,
  fallback,
  flag,
}: {
  readonly args: readonly string[];
  readonly fallback: string;
  readonly flag: string;
},): string {
  /**
   Position of the flag among the arguments.
   */
  const at = args.indexOf(flag,);
  return at === (-1) ? fallback : (args[at + 1] ?? fallback);
}

/**
 Reads one system word the command line names.

 @param word - system word given on the command line

 @returns the dev-tools system

 @throws Error when the word names no dev-tools system
 */
function systemOfWord(word: string,): DevToolsSystem {
  if ((word === 'ubuntu') || (word === 'cachyos'))
    return word;
  throw new Error(`no dev-tools system is named ${word}`,);
}

/**
 Reads one architecture word the command line names.

 @param word - architecture word given on the command line

 @returns the dev-tools architecture

 @throws Error when the word names no dev-tools architecture
 */
function architectureOfWord(word: string,): DevToolsArchitecture {
  if ((word === 'x64') || (word === 'arm64'))
    return word;
  throw new Error(`no dev-tools architecture is named ${word}`,);
}

/**
 Runs the recipe writer from the command line.

 @param args - arguments after the script path

 @returns process exit status

 @throws Error when the lock cannot be read or the recipe cannot be written
 */
async function main(args: readonly string[],): Promise<number> {
  /**
   Package root holding `dist`.
   */
  const packageRoot = resolve(
    import.meta.dirname,
    '..',
  );
  /**
   Folder holding the repository lock.
   */
  const root = flagValueOf({
    args,
    fallback: resolve(
      packageRoot,
      '../../..',
    ),
    flag: '--root',
  },);
  /**
   Folder the recipe is written to.
   */
  const outDir = flagValueOf({
    args,
    fallback: join(
      packageRoot,
      'dist',
      'monochromatic-dev-tools',
    ),
    flag: '--out',
  },);
  /**
   System the Linux script prepares.
   */
  const system = systemOfWord(flagValueOf({
    args,
    fallback: 'ubuntu',
    flag: '--system',
  },),);
  /**
   Architecture the Linux script's archives run on.
   */
  const architecture = architectureOfWord(flagValueOf({
    args,
    fallback: 'x64',
    flag: '--architecture',
  },),);
  /**
   Path of the plain Windows template, empty when none was given.
   */
  const windowsBasePath = flagValueOf({
    args,
    fallback: '',
    flag: '--windows-base',
  },);
  /**
   Plain Windows template metadata the PowerShell digest covers.
   */
  const windowsBase: WindowsDevToolsRecipeBase = (windowsBasePath === '')
    ? {
      name: 'windows',
      size: 0,
    }
    : await windowsBaseOfPath(windowsBasePath,);
  await writeRecipe({
    architecture,
    outDir,
    root,
    system,
    windowsBase,
  },);
  return 0;
}

if (import.meta.main)
  process.exitCode = await main(process.argv
    .slice(2,),);

//endregion Command line
