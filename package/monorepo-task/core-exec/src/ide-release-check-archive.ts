/**
 The "Check the archive" step of a product's release workflow: opens the archive the way a user opens it. The program
 inside it must be the verified one, print the release's version and the notices the release carries, and the launcher
 entry must be valid. This checks the bytes that are attested.

 @module
 */

import {
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  type ReleaseProduct,
  releaseNoticesName,
  releaseStageName,
} from './product-release-layout.ts';
import { versionLineOf, } from './program-version-line.ts';
import { runProgramIntoFileOrEnd, } from './run-program-into-file.ts';

/**
 Lists the files below a folder as `find . -type f` names them, in byte order.

 @param folder - Folder to list

 @returns The names

 @throws {@link StepExitError} With `find`'s status when it fails

 @example
 ```ts
 const files = await filesBelow('stage',);
 ```
 */
async function filesBelow(folder: string,): Promise<readonly string[]> {
  /**
   What `find` printed.
   */
  const printed = await runProgram({
    file: 'find',
    args: [
      '.',
      '-type',
      'f',
    ],
    captureStdout: true,
    cwd: folder,
  },);
  if (printed.status !== 0)
    throw new StepExitError(printed.status,);
  return withoutTrailingLineBreaks(printed.stdout,)
    .split('\n',)
    .toSorted();
}

/**
 Ends the step when the archive holds other files than a release archive holds, after printing how the two lists differ.

 @param root - The unpacked top folder

 @param work - A folder for the two lists

 @param expectedFiles - The files the product's archive holds

 @throws {@link StepExitError} With status 1 when the lists differ

 @example
 ```ts
 await checkContents({ root: 'unpacked/ide-0.2.0-linux-x64', work: 'unpacked', expectedFiles: IDE_ARCHIVE_FILES, },);
 ```
 */
async function checkContents(
  {
    root,
    work,
    expectedFiles,
  }: {
    readonly root: string;
    readonly work: string;
    readonly expectedFiles: readonly string[];
  },
): Promise<void> {
  /**
   The archive's files.
   */
  const listing = (await filesBelow(root,)).join('\n',);
  /**
   The files a release archive holds.
   */
  const expected = expectedFiles.join('\n',);
  if (listing === expected)
    return;
  say('::error::Unexpected archive contents.',);
  await writeFile(
    join(
      work,
      'expected-files',
    ),
    `${expected}\n`,
  );
  await writeFile(
    join(
      work,
      'archive-files',
    ),
    `${listing}\n`,
  );
  // The difference is for the reader of the log; its status only says that there is one.
  await runProgram({
    file: 'diff',
    args: [
      'expected-files',
      'archive-files',
    ],
    cwd: work,
  },);
  throw new StepExitError(1,);
}

/**
 Checks the archive of this leg. Reads `VERSION`, `ARCH`, `PROGRAM` (the verified executable) and `RUNNER_TEMP`, whose
 `<product.id>-assets` folder holds the archive and the notices.

 @param product - The product released

 @throws {@link StepExitError} With status 1 or the failing command's status

 @example
 ```ts
 await checkReleaseArchive(IDE_RELEASE_PRODUCT);
 ```
 */
export async function checkReleaseArchive(product: ReleaseProduct,): Promise<void> {
  /**
   The released version.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   The name of the archive's top folder.
   */
  const stageName = releaseStageName({
    product,
    version,
    arch: requiredEnvironment('ARCH',),
  },);
  /**
   The runner's temporary folder.
   */
  const temporary = requiredEnvironment('RUNNER_TEMP',);
  /**
   The folder of the release files.
   */
  const assets = join(
    temporary,
    `${product.id}-assets`,
  );
  /**
   The notices file the release carries.
   */
  const notices = join(
    assets,
    releaseNoticesName({
      product,
      version,
    },),
  );
  /**
   Where the archive is unpacked.
   */
  const extract = await mkdtemp(join(
    temporary,
    'tmp.',
  ),);
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      join(
        assets,
        `${stageName}.tar.gz`,
      ),
      '--directory',
      extract,
    ],
    cwd: process.cwd(),
  },);
  /**
   The unpacked top folder.
   */
  const root = join(
    extract,
    stageName,
  );
  await checkContents({
    root,
    work: extract,
    expectedFiles: product.archiveFiles,
  },);
  /**
   The archived program.
   */
  const archived = join(
    root,
    'bin',
    product.programName,
  );
  /**
   The version line the archived program prints.
   */
  const printed = await versionLineOf(archived,);
  say(printed,);
  /**
   The line it must print.
   */
  const expected = `${product.programName} ${version}`;
  if (printed !== expected) {
    say(`::error::The archived program printed '${printed}', expected '${expected}'.`,);
    throw new StepExitError(1,);
  }
  await runProgramOrEnd({
    file: 'cmp',
    args: [
      requiredEnvironment('PROGRAM',),
      archived,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'cmp',
    args: [
      notices,
      join(
        root,
        'THIRD-PARTY-LICENSES.txt',
      ),
    ],
    cwd: process.cwd(),
  },);
  /**
   What the archived program prints for its licenses.
   */
  const licenses = join(
    extract,
    'licenses-the-archived-program-prints',
  );
  await runProgramIntoFileOrEnd({
    file: 'env',
    args: [
      '--ignore-environment',
      archived,
      '--licenses',
    ],
    outputFile: licenses,
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'cmp',
    args: [
      licenses,
      notices,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'desktop-file-validate',
    args: [join(
      root,
      'share',
      'applications',
      product.desktopEntry,
    ),],
    cwd: process.cwd(),
  },);
  say('The archive holds the verified program, its notices and a valid launcher entry.',);
}
