/**
 Refuses to build from Git LFS pointer files where the site's pictures, fonts and documents should be.

 `.gitattributes` stores raster images, fonts and PDFs in Git LFS, so a checkout that never downloaded the LFS objects
 holds a short text file, the pointer, at each such file's path. The build copies whatever sits at that path into
 `dist/`, and a visitor's browser then receives the pointer's text as the picture. The publish of 2026-12-04
 served every image of the site that way:
 `https://aquati.cat/portfolio-website-homepage.2ea16bb0a7.avif` answered 131 bytes beginning
 `version https://git-lfs.github.com/spec/v1`. Nothing after the build noticed, because the file exists and
 answers 200.

 The pointer's shape comes from the Git LFS specification (`docs/spec.md` in `git-lfs/git-lfs` at
 `8e6e9f1894d8ec89b74222c3fc00cb183959afd9`): a pointer is smaller than 1024 bytes, its first key is always
 `version`, and parsers compare the version by simple string comparison.
 An empty file is the pointer for an empty file, so an empty file is never refused.

 @module
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { Logger, } from '../lib/types.ts';

/**
 Size every Git LFS pointer stays below: "Pointer files must be less than 1024 bytes in size" (the specification
 named in this module's documentation).
 */
export const GIT_LFS_POINTER_SIZE_LIMIT_BYTES = 1_024;

/**
 First lines a Git LFS pointer opens with: the version Git LFS writes, and the pre-release one the
 specification says Git LFS still reads.
 */
export const GIT_LFS_POINTER_FIRST_LINES: readonly string[] = [
  'version https://git-lfs.github.com/spec/v1',
  'version https://hawser.github.com/spec/v1',
];

/**
 The command that downloads the site's LFS objects into a checkout, which every remedy names.
 */
export const GIT_LFS_PULL_FOR_THE_SITE = 'git lfs pull --include="package/ssg/aquati.cat/**"';

/**
 One static file with whether it is a Git LFS pointer.
 */
type PointerVerdict = {
  /**
   The file, as the build named it.
   */
  readonly filePath: string;
  /**
   Whether the file is a pointer.
   */
  readonly pointer: boolean;
};

/**
 A file the build would copy to visitors is a Git LFS pointer, not the file it stands for.
 */
export class GitLfsPointerInBuildInputError extends Error {
  /**
   The pointer files found, as the build named them.
   */
  readonly pointerFiles: readonly string[];

  /**
   Build one pointer error.

   @internal

   @param message - what was found and how to fix it

   @param pointerFiles - the files that are pointers, so a caller can list them without parsing the message
   */
  constructor(
    {
      message,
      pointerFiles,
    }: {
      readonly message: string;
      readonly pointerFiles: readonly string[];
    },
  ) {
    super(message,);
    this.name = 'GitLfsPointerInBuildInputError';
    this.pointerFiles = pointerFiles;
  }
}

/**
 Whether a file is a Git LFS pointer.

 @param filePath - file to read; only a file under the pointer size limit is read at all

 @returns whether the file's first line is a pointer's version line

 @example
 ```ts
 await isGitLfsPointerFile('src/content/slinky.avif'); // true in a checkout that skipped LFS
 ```
 */
export async function isGitLfsPointerFile(filePath: string,): Promise<boolean> {
  /**
   The file's size, which rules out every real image before any byte is read.
   */
  const { size, } = await stat(filePath,);
  if ((size === 0) || (size >= GIT_LFS_POINTER_SIZE_LIMIT_BYTES))
    return false;
  /**
   The whole file, which is small enough to be a pointer.
   */
  const text = await readFile(
    filePath,
    'utf8',
  );
  /**
   Offset of the first newline; a pointer's every line ends in one.
   */
  const firstNewline = text.indexOf('\n',);
  if (firstNewline === (-1))
    return false;
  return GIT_LFS_POINTER_FIRST_LINES.includes(text.slice(
    0,
    firstNewline,
  ),);
}

/**
 Refuses a build whose static files include a Git LFS pointer.

 @param files - every file the build copies into `dist/` unchanged

 @param l - parent logger for tagged output

 @throws GitLfsPointerInBuildInputError when any of the files is a pointer, naming each one and the command
 that downloads them

 @example
 ```ts
 await refuseGitLfsPointerFiles({ files: ['public/icon-192.png'], l: rootLogger });
 ```
 */
export async function refuseGitLfsPointerFiles(
  {
    files,
    l,
  }: {
    readonly files: readonly string[];
    readonly l: Logger;
  },
): Promise<void> {
  /**
   Function-scoped logger tagged with this function's name.
   */
  const childLogger = tagged({
    tag: refuseGitLfsPointerFiles.name,
    l,
  },);
  /**
   Each file with whether it is a pointer, read concurrently.
   */
  const verdicts = await Promise.all(files.map(async function verdictOf(filePath,): Promise<PointerVerdict> {
    return {
      filePath,
      pointer: await isGitLfsPointerFile(filePath,),
    };
  },),);
  /**
   The files that are pointers.
   */
  const pointerFiles = verdicts
    .filter(function isPointer(verdict: PointerVerdict,) {
      return verdict.pointer;
    },)
    .map(function pathOf(verdict: PointerVerdict,) {
      return verdict.filePath;
    },);
  if (pointerFiles.length === 0) {
    childLogger.info(`checked ${String(files.length,)} static files: none is a Git LFS pointer`,);
    return;
  }
  childLogger.error(`${String(pointerFiles.length,)} static files are Git LFS pointers`,);
  throw new GitLfsPointerInBuildInputError({
    pointerFiles,
    message: [
      `${String(pointerFiles.length,)} of the files the build copies to visitors are Git LFS pointer files, `
        + 'not the files they stand for:',
      ...pointerFiles.map(function asListItem(filePath,) {
        return `  - ${filePath}`;
      },),
      'A pointer is the short text Git keeps in place of a file stored in Git LFS (the patterns are in '
        + '.gitattributes at the repository root). A checkout that did not download the LFS objects leaves one at '
        + 'each such path, and the site would serve that text where the picture, font or document should be.',
      'Download the objects into this checkout, then build again:',
      `  ${GIT_LFS_PULL_FOR_THE_SITE}`,
      'If git answers that "lfs" is not a git command, install Git LFS (https://git-lfs.com) and run '
        + '"git lfs install" first.',
      'In the site-publish workflow, the build job\'s "Fetch the site\'s pictures, fonts and documents from Git LFS" step runs that '
        + 'command; this error there means the step did not run or did not reach these paths.',
    ]
      .join('\n',),
  },);
}
