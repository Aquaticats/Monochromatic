/**
 Installs the `task-run` launcher into this checkout's `.cache/toolchain-bin`.

 `chromapm plan` runs this script from the scope root after every install, as the `postinstall` step of the `node`
 row. The launcher is placed as a regular executable file rather than a symbolic link because the exposure farm's
 rebuild removes symbolic links no lock row declares; a regular file is left alone and is copied into a new worktree
 with the rest of `.cache`. It resolves the checkout from the caller's working folder, so the copy in any checkout runs
 that checkout's own source.

 @example
 ```bash
 node package/monorepo-task/cli/bin/install-task-run.ts
 ```
 */

import {
  chmod,
  mkdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';

/**
 The launcher's tracked source, relative to the checkout root the script runs in.
 */
const LAUNCHER_SOURCE = join(
  'package',
  'monorepo-task',
  'cli',
  'bin',
  'task-run.ts',
);

/**
 The checkout root, which `chromapm`'s postinstall step gives as its working folder.
 */
const scopeRoot = process.cwd();
/**
 The folder on `PATH` whose links every checkout's shell reaches.
 */
const exposureFolder = join(
  scopeRoot,
  '.cache',
  'toolchain-bin',
);
/**
 The command's path on that folder.
 */
const destination = join(
  exposureFolder,
  'task-run',
);
/**
 A sibling name the new file is written under before the rename that gives it its name.
 */
const staging = join(
  exposureFolder,
  `.task-run.${String(process.pid,)}.tmp`,
);

try {
  await mkdir(
    exposureFolder,
    { recursive: true, },
  );
  await writeFile(
    staging,
    await readFile(join(
      scopeRoot,
      LAUNCHER_SOURCE,
    ),),
    { mode: 0o755, },
  );
  await chmod(
    staging,
    0o755,
  );
  await rename(
    staging,
    destination,
  );
}
catch (error) {
  await rm(
    staging,
    { force: true, },
  ).catch(function ignoreCleanupFailure() {
    // The failure below names the install that could not be made; a failed cleanup of its sibling is not the cause.
  },);
  console.error(`task-run: could not install ${destination}: ${error instanceof Error ? error.message : String(error,)}`,);
  process.exitCode = 1;
}
