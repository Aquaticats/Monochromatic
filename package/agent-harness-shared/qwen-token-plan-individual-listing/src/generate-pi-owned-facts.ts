/**
 The build step that writes `src/generated/pi-owned-model-facts.ts` from the
 installed Pi, and the check a bundle run makes before it reads that file.

 Run as `node src/generate-pi-owned-facts.ts` by this package's `build:generate`
 task, and as `node src/generate-pi-owned-facts.ts --check` by
 `check:generated`, which the bundling step runs first so a checkout without the
 generated file fails with one line naming the task that writes it, never with a
 missing-import trace.

 What it decides: nothing. The ids are the table's, the facts are Pi's, and the
 window and cap are Pi's own fallback, asked of Pi's registry. Every failure this
 file can cause prints one line, because a build's failure is read by a person
 looking for the next command. @module
 */

import { access, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  InstalledPiUnreadableError,
  readInstalledPiFacts,
} from './facts-from-installed-pi/installed-pi.ts';
import { isRecord, } from './is-record.ts';
import {
  QwenCatalogRowDroppedError,
  QwenCatalogRowShapeError,
} from './facts-from-installed-pi/catalog-facts.ts';
import {
  writePiOwnedFactsFile,
  writtenLine,
} from './facts-from-installed-pi/write-facts-file.ts';

//region Paths

/**
 The generated module this step writes and the package imports.
 */
export const PI_OWNED_FACTS_FILE: URL = new URL(
  'generated/pi-owned-model-facts.generated.ts',
  import.meta.url,
);

/**
 Folder the step's own Pi probe writes its disposable models file in, which the
 probe removes before it returns. It sits under the package's ignored `.cache`
 folder, so a crashed run leaves nothing a commit could pick up.
 */
export const PI_OWNED_FACTS_SCRATCH: URL = new URL(
  '../.cache/generate-pi-owned-facts/',
  import.meta.url,
);

/**
 The package's own folder, which the one success line shows the written path
 relative to.
 */
const PACKAGE_DIRECTORY: URL = new URL(
  '../',
  import.meta.url,
);

//endregion Paths

//region The generated file's presence

/**
 Whether a path exists, asked asynchronously so a build never blocks the
 process on a file system call.

 @param path - absolute path to test

 @returns `true` when something is there

 @example
 ```ts
 const present = await isThere(target);
 ```
 */
async function isThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (isRecord(error,) && (error.code === 'ENOENT')) {
      return false;
    }
    throw error;
  }
}

//endregion The generated file's presence

//region Run

/**
 Whether this run only checks that the generated file is there.
 */
const checkOnly = process.argv
  .includes('--check',);

try {
  if (checkOnly) {
    if (!(await isThere(fileURLToPath(PI_OWNED_FACTS_FILE,),))) {
      // The one line a checkout without the generated file prints: name what to run.
      throw new InstalledPiUnreadableError(
        `${fileURLToPath(PI_OWNED_FACTS_FILE,)} is missing; run \`pants --no-pantsd export-codegen //package/agent-harness-shared/qwen-token-plan-individual-listing:build.generate\` to write it from the installed Pi, then build again`,
      );
    }
    process.stdout
      .write(
      `${fileURLToPath(PI_OWNED_FACTS_FILE,)} is present\n`,
      );
  }
  else {
    /**
     What the installed Pi says about the route: its catalog rows, its version,
     and the window and cap it composes for a model that declares neither.
     */
    const facts = await readInstalledPiFacts({
      scratchDirectory: PI_OWNED_FACTS_SCRATCH,
    },);
    /**
     What the write produced.
     */
    const write = await writePiOwnedFactsFile({
      targetFile: PI_OWNED_FACTS_FILE,
      facts,
      temporaryDirectory: fileURLToPath(PI_OWNED_FACTS_SCRATCH,),
    },);
    process.stdout
      .write(
      `${writtenLine({
        write,
        targetFile: PI_OWNED_FACTS_FILE,
        fromDirectory: PACKAGE_DIRECTORY,
      },)}\n`,
      );
  }
}
catch (error) {
  if (
    (!(error instanceof InstalledPiUnreadableError))
      && (!(error instanceof QwenCatalogRowDroppedError))
      && (!(error instanceof QwenCatalogRowShapeError))
  ) {
    throw error;
  }
  process.stderr
    .write(`${error.message}\n`,);
  process.exitCode = 1;
}

//endregion Run
