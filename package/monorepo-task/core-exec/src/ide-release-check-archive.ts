/**
 The "Check the archive" step of a product's release workflow: opens the archive the way a user opens it. The programs
 inside it must be the verified ones, print the release's version and the notices the release carries, and the launcher
 entry must be valid. This checks the bytes that are attested.

 @module
 */

import {
  mkdtemp,
  stat,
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
  releaseArchivePathOf,
  releaseNoticesName,
  releaseStageName,
} from './product-release-layout.ts';
import { versionLineOf, } from './program-version-line.ts';
import { checkReleaseArchiveLinks, } from './release-archive-links.ts';
import { runProgramIntoFileOrEnd, } from './run-program-into-file.ts';

/**
 Mode bits that make a file executable by someone.
 */
const EXECUTABLE_BITS = 0o111;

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
 The built programs of the product: `PROGRAM` for one program, or `PROGRAM_DIR` holding each program by its name.

 @param product - The product released

 @returns Each built program's path

 @throws {@link StepExitError} With status 1 when the variable is not set

 @example
 ```ts
 const built = builtProgramPaths(IDE_RELEASE_PRODUCT,);
 ```
 */
function builtProgramPaths(product: ReleaseProduct,): readonly string[] {
  /**
   The product's program names.
   */
  const programNames = product.programs;
  if (programNames.length === 1) {
    return [requiredEnvironment('PROGRAM',),];
  }
  /**
   Folder holding the built programs of this release.
   */
  const folder = requiredEnvironment('PROGRAM_DIR',);
  return programNames
    .map(function inFolder(name: string,): string {
      return join(
        folder,
        name,
      );
    },);
}

/**
 Checks the archive of this leg. Reads `VERSION`, `ARCH`, `RUNNER_TEMP`, whose `<product.id>-assets` folder holds the
 archive and the notices, and `PROGRAM` (one verified executable) or `PROGRAM_DIR` (a folder holding each by its name).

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
  await checkReleaseArchiveLinks({ root, },);
  /**
   Each archived program, in the product's order.
   */
  const archivedPrograms = product.programs
    .map(function archived(name: string,): string {
      return join(
        root,
        releaseArchivePathOf({
          product,
          fileName: name,
        },),
      );
    },);
  /**
   The first program, whose notices the notice check reads.
   */
  const [firstArchived,] = archivedPrograms;
  if (firstArchived === undefined) {
    throw new Error(`The product ${product.id} names no program`,);
  }
  /**
   Each program's executability and version line, in product order.
   */
  const inspected = await Promise.all(archivedPrograms.map(async function inspect(
    archived: string,
    index: number,
  ): Promise<{
    readonly programName: string;
    readonly executable: boolean;
    readonly printed: string;
  }> {
    /**
     The program's file name.
     */
    const programName = product.programs[index] ?? '';
    /**
     The file's mode bits, whose execute bits a user needs.
     */
    const { mode, } = await stat(archived,);
    if ((mode & EXECUTABLE_BITS) === 0) {
      return {
        programName,
        executable: false,
        printed: '',
      };
    }
    return {
      programName,
      executable: true,
      printed: await versionLineOf(archived,),
    };
  },),);
  for (const {
    programName,
    executable,
    printed,
  } of inspected) {
    if (!executable) {
      say(`::error::The archived program ${programName} is not executable.`,);
      throw new StepExitError(1,);
    }
    say(printed,);
    /**
     The line it must print.
     */
    const expected = `${programName} ${version}`;
    if (printed !== expected) {
      say(`::error::The archived program printed '${printed}', expected '${expected}'.`,);
      throw new StepExitError(1,);
    }
  }
  /**
   Each verified built program's path.
   */
  const built = builtProgramPaths(product,);
  await Promise.all(archivedPrograms.map(async function compare(
    archived: string,
    index: number,
  ): Promise<void> {
    await runProgramOrEnd({
      file: 'cmp',
      args: [
        built[index] ?? '',
        archived,
      ],
      cwd: process.cwd(),
    },);
  },),);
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
  if (product.programPrintsLicenses) {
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
        firstArchived,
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
  }
  await runProgramOrEnd({
    file: 'desktop-file-validate',
    args: [join(
      root,
      releaseArchivePathOf({
        product,
        fileName: product.desktopEntry,
      },),
    ),],
    cwd: process.cwd(),
  },);
  /**
   The product's program names.
   */
  const programNames = product.programs;
  if (programNames.length === 1) {
    say('The archive holds the verified program, its notices and a valid launcher entry.',);
  }
  else {
    say('The archive holds the verified programs, its notices and a valid launcher entry.',);
  }
}
