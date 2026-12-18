/**
 Installs the `task-run` launcher into this checkout's `.cache/chromapm-bin`, or into `.cache/toolchain-bin` while the
 checkout still carries only that folder.

 `chromapm.plan.jsonc` runs this script from the scope root after every install, as the `postinstall` step of the `node`
 row. The launcher is placed as a regular executable file rather than a symbolic link because the exposure farm's
 rebuild removes symbolic links no lock row declares; a regular file is left alone and is copied into a new worktree
 with the rest of `.cache`. Its code strips the types from `task-run-launcher.ts`, and the launcher resolves the
 checkout from the caller's working folder, so the copy in any checkout runs that checkout's own source.

 @example
 ```bash
 node package/monorepo-task/cli/src/install-task-run.ts
 ```
 */

import {
  chmod,
  mkdir,
  readFile,
  rename,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { stripTypeScriptTypes, } from 'node:module';
import { join, } from 'node:path';

/**
 The file name of the launcher in the target's folder.
 */
const LAUNCHER_NAME = 'task-run';

/**
 The file name of the tracked launcher source beside this script.
 */
const LAUNCHER_SOURCE_NAME = 'task-run-launcher.ts';

/**
 The mode the installed launcher is given: the owner may read, write and run it, and nobody else may.
 */
const EXECUTABLE_MODE = 0o755;

/**
 The prefix of the sibling name the new file is written under before the rename that gives it its name.
 */
const STAGING_PREFIX = '.task-run.';

/**
 The folder the new chromapm release writes, relative to the checkout root.
 */
const EXPOSURE_FOLDER_NAME = 'chromapm-bin';

/**
 The older exposure folder, relative to the checkout root, which the new chromapm keeps as a link and an older
 checkout still carries as a real folder.
 */
const LEGACY_EXPOSURE_FOLDER_NAME = 'toolchain-bin';

/**
 The checkout root, which `chromapm`'s postinstall step gives as its working folder.
 */
const scopeRoot = process.cwd();

/**
 Whether a directory stands at a path, following links.

 @param path - path a link may point at a directory

 @returns whether the path names a directory, following links
 */
async function isDirectory(path: string,): Promise<boolean> {
  try {
    return (await stat(path,)).isDirectory();
  }
  catch (error) {
    if ((Error.isError(error,)) && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 The folder on `PATH` whose links every checkout's shell reaches: the new folder when it is there, and the older folder
 while the checkout has only that one, which is the state before the new chromapm release is installed.

 @returns The absolute path of the exposure folder
 */
async function exposureFolderOf(): Promise<string> {
  /**
   The exposure folder the new chromapm release writes.
   */
  const next = join(
    scopeRoot,
    '.cache',
    EXPOSURE_FOLDER_NAME,
  );
  if (await isDirectory(next,))
    return next;
  /**
   The exposure folder an older checkout still carries.
   */
  const legacy = join(
    scopeRoot,
    '.cache',
    LEGACY_EXPOSURE_FOLDER_NAME,
  );
  if (await isDirectory(legacy,))
    return legacy;
  return next;
}

/**
 The folder on `PATH` whose links every checkout's shell reaches.
 */
const exposureFolder = await exposureFolderOf();

/**
 The command's path on that folder.
 */
const destination = join(
  exposureFolder,
  LAUNCHER_NAME,
);

/**
 A sibling name the new file is written under before the rename that gives it its name.
 */
const staging = join(
  exposureFolder,
  `${STAGING_PREFIX}${String(process.pid,)}.tmp`,
);

try {
  await mkdir(
    exposureFolder,
    { recursive: true, },
  );
  /**
   The launcher's TypeScript source path, beside this installer in the checkout.
   */
  const launcherSourcePath = join(
    import.meta.dirname,
    LAUNCHER_SOURCE_NAME,
  );
  /**
   The launcher's TypeScript source.
   */
  const source = await readFile(
    launcherSourcePath,
    'utf8',
  );
  await writeFile(
    staging,
    stripTypeScriptTypes(source,),
    { mode: EXECUTABLE_MODE, },
  );
  await chmod(
    staging,
    EXECUTABLE_MODE,
  );
  await rename(
    staging,
    destination,
  );
}
catch (error) {
  if (Error.isError(error,))
    console.error(`task-run: could not install ${destination}: ${error.message}`,);
  else
    console.error(`task-run: could not install ${destination}: ${String(error,)}`,);
  try {
    await rm(
      staging,
      { force: true, },
    );
  }
  catch (cleanupError) {
    console.error(`task-run: could not remove ${staging}: ${String(cleanupError,)}`,);
  }
  process.exitCode = 1;
}
