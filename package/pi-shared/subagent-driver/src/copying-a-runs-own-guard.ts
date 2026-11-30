/**
 This run's own copy of the guard, made when the run is armed: the files the guard's entry reaches, the one package it imports, and the
 record of which commit they were copied from.

 Why a copy and not a link: until 2026-11-30 each link of a run's guard pointed at a file of the main checkout, so the guard of every
 running round was whatever that checkout held at the moment of a call, and a merge changed it under twenty-four rounds at once
 (`doc/troubleshooting/a-merge-changed-the-guard-of-the-rounds-it-was-starting.md`). A copy is made once, at arming, and reads nothing
 outside the run's own folder after that.

 Every copied file is byte for byte the file it was copied from, and a test compares them: what a run executes is what the checkout
 held when the run started, neither a rewritten nor a rebuilt form of it. That is also why the one import from another package is
 answered by a package the copy carries rather than by an edit to the file that writes it.

 @module
 */

import {
  chmod,
  mkdir,
  readFile,
  readdir,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { createHash, } from 'node:crypto';
import {
  dirname,
  join,
  relative,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import {
  ARMED_FROM_FILE_NAME,
  FILES_THE_GUARDS_COPY_HOLDS,
  GUARD_ENTRY_FILE_NAME,
  type APackageTheGuardsCopyHolds,
  PACKAGES_THE_GUARDS_COPY_HOLDS,
  THE_GUARDS_SOURCE_FOLDER_NAME,
  THE_GUARDS_SOURCE_PACKAGE_JSON,
  THE_GUARDS_SOURCE_PACKAGE_JSON_NAME,
} from './names-of-a-runs-own-guard.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { errorCodeOf, } from './error-code-of.ts';
import { gitRunnerOf, } from './git-command.ts';
import { runCommandWithChildProcess, } from './run-command.ts';

//region Constants

/**
 The mode of a copied file the kernel never runs: this account reads it, and no other account reads it at all.
 */
const COPIED_FILE_MODE = 0o600;

/**
 The mode of the copied entry, which the shell runs to ask what a call comes to, so the kernel has to be able to run it.
 */
const COPIED_ENTRY_MODE = 0o700;

/**
 The folder every Node package keeps its files in when another package imports it, relative to the folder that imports.
 */
const NODE_MODULES_FOLDER_NAME = 'node_modules';

/**
 The folder inside a run's copy that holds the packages its guard imports, which the copy's `node_modules` reaches through a link.
 */
export const THE_PACKAGES_THE_GUARD_IMPORTS_FOLDER_NAME = 'the-packages-the-guard-imports';

/**
 How many folders above a package's file its manifest may sit.
 */
const PACKAGE_ROOT_STEPS = 4;

/**
 The folder a manifest sits in, read from the file's own folder outward.
 */
const STEPS_ABOVE_A_FILE: readonly string[] = [
  '.',
  '..',
  '../..',
  '../../..',
  '../../../..',
];

//endregion Constants

//region Types

/**
 The commit a run's guard was made from, or why this driver could not say which one it was.
 */
export type TheCommitAGuardsCopyWasMadeFrom =
  | { readonly commit: string }
    | { readonly unknown: string };

/**
 One file of the copy, and the digest of its bytes.
 */
export type AFileOfTheGuardsCopy = {
  /**
   The file's name inside the copy, which is its name in the folder it was copied from.
   */
  readonly name: string;

  /**
   The SHA-256 of its bytes, which is what says two copies are the same code.
   */
  readonly sha256: string;
};

/**
 What one copying of the guard produced.
 */
export type TheGuardsCopy = {
  /**
   The folder the copy is in.
   */
  readonly folder: string;

  /**
   The entry a shell asks, inside that folder.
   */
  readonly entry: string;

  /**
   The digest of the copy's own bytes: one digest over every file's name and its own digest, so a change to any file changes it.
   */
  readonly digest: string;

  /**
   The commit the copy was made from, or why the driver could not say.
   */
  readonly madeFrom: TheCommitAGuardsCopyWasMadeFrom;

  /**
   The files the copy holds, in the order they were written.
   */
  readonly files: readonly AFileOfTheGuardsCopy[];
};

/**
 One package the copy carries, resolved from the specifier its files import.
 */
type APackageResolved = {
  /**
   The package's name, which is the folder the copy keeps it under.
   */
  readonly packageName: string;

  /**
   The subpath the specifier names, without the leading `./`, which is the key the copy's `exports` map answers.
   */
  readonly subpath: string;

  /**
   The folder holding the file the specifier resolves to, whose files the copy carries.
   */
  readonly sourceFolder: string;

  /**
   The file's path inside the package, which the copy keeps at the same place so its own `exports` map would answer it too.
   */
  readonly pathInThePackage: string;
};

//endregion Types



//region Resolving the package the guard imports

/**
 Finds the folder of a package the copied files import, from the folder a file of it sits in.

 The walk is bounded: a package's manifest is at its root, and four folders above a source file is further than any layout this
 repository uses puts one.

 @param folder - the folder the resolved file sits in

 @param packageName - the name that manifest has to carry

 @returns the package's root folder

 @throws Error when no folder above the file holds a manifest of that name, because the copy would then be a package Node cannot
 place

 @example
 ```ts
 const root = await packageRootAbove({ folder: '/repo/package/caught-value/core/src', packageName: '@monochromatic-dev/caught-value-core' });
 ```
 */
async function packageRootAbove({ folder, packageName, }: {
  readonly folder: string;
  readonly packageName: string;
},): Promise<string> {
  /**
   The folder being read, and how many folders above the file have been read.
   */
  const reading = folder;
  for (let steps = 0; steps <= PACKAGE_ROOT_STEPS; steps += 1) {
    /**
     The manifest candidate at this folder.
     */
    const candidate = join(
      reading,
      STEPS_ABOVE_A_FILE[steps] ?? '.',
    );
    /**
     What that folder's manifest says, when it holds one this code can read.
     */
    const manifest = await manifestOf({ folder: candidate, },);
    if (manifest === packageName) {
      return candidate;
    }
  }
  throw new Error(
    `this run's guard cannot be armed: the package ${packageName} has no manifest naming itself in the folders above ${folder}, so the copy of the guard would import a package Node could not place. Nothing was started.`,
  );
}

/**
 Reads the name a folder's `package.json` carries.

 @param folder - the folder to read

 @returns the name, or nothing when the folder holds no manifest this code can read

 @example
 ```ts
 const name = await manifestOf({ folder: '/repo/package/caught-value/core' });
 ```
 */
async function manifestOf({ folder, }: { readonly folder: string },): Promise<string> {
  try {
    /**
     What the manifest says.
     */
    const manifest: unknown = JSON.parse(await readFile(join(folder, THE_GUARDS_SOURCE_PACKAGE_JSON_NAME,), 'utf8',),);
    return ((typeof manifest === 'object') && (manifest !== null) && ('name' in manifest) && ((typeof manifest.name) === 'string'))
      ? manifest.name
      : '';
  }
  catch (error) {
    // A folder with no manifest, or one this code cannot read, is not the package's root: the walk goes on.
    if (['ENOENT', 'ENOTDIR',].includes(errorCodeOf(error,),)) {
      return '';
    }
    throw error;
  }
}

/**
 Resolves one package the copied files import, so the copy can carry it.

 The specifier is resolved from this module, which is a file of the same package as the files being copied, so what it answers is what
 those files' own `import` names. A run's copy cannot resolve it itself: a run folder sits inside no package, so a bare specifier would
 travel up from it into nothing.

 @param one - the package as the names of the guard describe it

 @returns where the copy reads it and where inside the package it keeps it

 @throws Error when the specifier resolves to no file, because a copy that left it to the resolver would read a checkout after arming

 @example
 ```ts
 const resolved = await packageOf({ specifier: '@monochromatic-dev/caught-value-core/ts', packageName: '@monochromatic-dev/caught-value-core', subpath: 'ts' });
 ```
 */
async function packageOf({ specifier, packageName, subpath, }: APackageTheGuardsCopyHolds,): Promise<APackageResolved> {
  /**
   What the specifier resolves to for a file of this package.
   */
  const resolved = fileURLToPath(import.meta.resolve(specifier,),);
  /**
   The package's own root folder.
   */
  const root = await packageRootAbove({
    folder: dirname(resolved,),
    packageName,
  },);
  return {
    packageName,
    subpath,
    sourceFolder: dirname(resolved,),
    pathInThePackage: relative(
      root,
      resolved,
    ),
  };
}

//endregion Resolving the package the guard imports

//region Copying it

/**
 Copies the guard's files into the folder of this run, writes the package its entry imports, and records the commit they came from.

 The entry keeps a mode the kernel can run, because the shell starts it, and every other file is readable by this account alone. A
 copying that runs twice over one run folder writes the same bytes again, which a start that is retried needs.

 @param folder - the guard's own folder inside the run folder, which the caller has made

 @param sourceFolder - the folder the guard's files are read from

 @returns the copy's folder and entry, its digest, the files it holds, and the commit it was made from

 @throws Error when a file the entry reaches is not in `sourceFolder`, or when one cannot be written, because a copy that lacks a file
 is a guard that fails at the call that needs it rather than at the start that should have refused

 @example
 ```ts
 const copy = await copyOfTheGuardMadeIn({ folder: '/runs/copy-route-4/stand-ins-for-the-system-manager', sourceFolder: '/repo/package/pi-shared/subagent-driver/src' });
 ```
 */
export async function copyOfTheGuardMadeIn({
  folder,
  sourceFolder,
}: {
  readonly folder: string;
  readonly sourceFolder: string;
},): Promise<TheGuardsCopy> {
  /**
   The folder the copy's files are written into.
   */
  const copyFolder = join(
    folder,
    THE_GUARDS_SOURCE_FOLDER_NAME,
  );
  await mkdir(
    copyFolder,
    { recursive: true, },
  );
  /**
   Each file of the copy, as it was written: the name it keeps, and the digest of the bytes it was written with.
   */
  const files = await Promise.all(FILES_THE_GUARDS_COPY_HOLDS.map(async function copyOne(name,): Promise<AFileOfTheGuardsCopy> {
    /**
     The file's bytes, as the folder they were read from holds them, or a sentence naming the file this run's guard is missing.
     */
    let bytes: Buffer;
    try {
      bytes = await readFile(join(sourceFolder, name,),);
    }
    catch (error) {
      throw new Error(
        `this run's guard cannot be armed: ${name} is not readable in ${sourceFolder} (${errorCodeOf(error,) || caughtValueText(error,)}), so this run has no entry a call could be answered by. Nothing was started.`,
      );
    }
    /**
     Where the copy keeps it.
     */
    const written = join(
      copyFolder,
      name,
    );
    await writeFile(
      written,
      bytes,
      { mode: (name === GUARD_ENTRY_FILE_NAME) ? COPIED_ENTRY_MODE : COPIED_FILE_MODE, },
    );
    // `writeFile` keeps the mode of a file that is already there, so the mode is stated every time rather than only when it is new.
    await chmod(
      written,
      (name === GUARD_ENTRY_FILE_NAME) ? COPIED_ENTRY_MODE : COPIED_FILE_MODE,
    );
    return {
      name,
      sha256: createHash('sha256',).update(bytes,).digest('hex',),
    };
  },),);
  await writeFile(
    join(
      copyFolder,
      THE_GUARDS_SOURCE_PACKAGE_JSON_NAME,
    ),
    THE_GUARDS_SOURCE_PACKAGE_JSON,
    { mode: COPIED_FILE_MODE, },
  );
  /**
   Every package the copied files import, resolved and carried, so that no call of the copy reads a file of a checkout.
   */
  const packages = await Promise.all(PACKAGES_THE_GUARDS_COPY_HOLDS.map(async function resolveOne(one,) {
    return await packageOf(one,);
  },),);
  await Promise.all(packages.map(async function carryOne(one,) {
    /**
     The package's own folder inside the copy, trained by the folder that holds every package the guard imports.
     */
    const carried = join(
      copyFolder,
      THE_PACKAGES_THE_GUARD_IMPORTS_FOLDER_NAME,
      one.packageName,
    );
    /**
     The folder inside it the copied files go, which keeps the package's own layout so its `exports` map still names them.
     */
    const sourcesInside = join(
      carried,
      dirname(one.pathInThePackage,),
    );
    await mkdir(sourcesInside, { recursive: true, },);
    /**
     Every file of the folder the specifier resolved to, so that a file beside it is carried rather than looked for later.
     */
    const beside = await readdir(one.sourceFolder,);
    await Promise.all(beside.map(async function carryAFile(name,) {
      await writeFile(
        join(
          sourcesInside,
          name,
        ),
        await readFile(join(one.sourceFolder, name,),),
        { mode: COPIED_FILE_MODE, },
      );
    },),);
    await writeFile(
      join(
        carried,
        THE_GUARDS_SOURCE_PACKAGE_JSON_NAME,
      ),
      `${JSON.stringify(
        {
          name: one.packageName,
          type: 'module',
          exports: { [`./${one.subpath}`]: `./${one.pathInThePackage}`, },
        },
        undefined,
        2,
      )}\n`,
      { mode: COPIED_FILE_MODE, },
    );
    /**
     The link the copied files' own `import` reaches, inside the copy: it resolves to the folder above, which is outside the
     `node_modules` a link sits in, and Node strips the types of a file there and refuses to strip one under `node_modules`.
     */
    const link = join(
      copyFolder,
      NODE_MODULES_FOLDER_NAME,
      one.packageName,
    );
    await mkdir(dirname(link,), { recursive: true, },);
    await rm(
      link,
      { force: true, },
    );
    await symlink(
      relative(
        dirname(link,),
        carried,
      ),
      link,
    );
  },),);
  /**
   The commit the copy was made from, read from the folder it was copied out of.
   */
  const madeFrom = await commitOfTheFolder({ folder: sourceFolder, },);
  /**
   The digest of the whole copy: every file's name and its own digest, in the order the copy wrote them.
   */
  const digest = createHash('sha256',)
    .update(files.map(function oneLine(one,) {
      return `${one.name}\0${one.sha256}\n`;
    },).join('',),)
    .digest('hex',);
  await writeFile(
    join(
      copyFolder,
      ARMED_FROM_FILE_NAME,
    ),
    `${JSON.stringify(
      {
        madeFrom,
        copiedFrom: sourceFolder,
        digest,
        files,
      },
      undefined,
      2,
    )}\n`,
    { mode: COPIED_FILE_MODE, },
  );
  return {
    folder: copyFolder,
    entry: join(
      copyFolder,
      GUARD_ENTRY_FILE_NAME,
    ),
    digest,
    madeFrom,
    files,
  };
}

/**
 Reads the commit of the repository a folder is in.

 A checkout that has uncommitted changes is not the commit it names, and this says so rather than letting a reader believe the copy is
 that commit's code: what a run executes is the files as they were, which the digests beside this record name exactly.

 @param folder - the folder to ask git about

 @returns the commit, or why git could not answer

 @example
 ```ts
 const madeFrom = await commitOfTheFolder({ folder: '/repo/package/pi-shared/subagent-driver/src' });
 ```
 */
async function commitOfTheFolder({ folder, }: { readonly folder: string },): Promise<TheCommitAGuardsCopyWasMadeFrom> {
  /**
   How git answers a commit's id.
   */
  const answered = await gitRunnerOf({ run: runCommandWithChildProcess, },)({
    words: ['rev-parse', 'HEAD',],
    folder,
  },);
  if (answered.status !== 0) {
    return {
      unknown: `git rev-parse HEAD answered ${String(answered.status,)} in ${folder}: ${answered.stderr.trim() || answered.stdout.trim() || answered.problem || 'no words at all'}`,
    };
  }
  return { commit: answered.stdout.trim(), };
}
