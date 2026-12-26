/**
 Writing the list of captures, wrapped at its semantic line breaks by the repository's own linter, so the written
 document passes the `markdown/semantic-line-breaks` rule that `monochromatic-lint.config.jsonc` sets to error.

 `renderCaptureList` writes one line per sentence, and the rule asks for a break after every break-point character that
 ends a written word, such as a comma, a semicolon or a colon. Rather than restate the rule here, the rendered text goes
 through the fix the rule ships, `monochromatic-lint --fix` on standard input, under the configuration the repository
 applies to the document's own path. That fix only adds breaks: run over the list on `main` at 2026-12-04T04:16-05:00,
 it took the document from 1,569 findings of the rule to none, and every character but whitespace stayed the same.

 @example
 ```ts
 import { writeCapturesDocument, } from './captures-document.ts';

 await writeCapturesDocument({ path: galleryPaths().capturesDocument, markdown: renderCaptureList({ desktop, },), },);
 ```

 @packageDocumentation
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  relative,
} from 'node:path';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pathExists, } from '@monochromatic-dev/music-player-desktop-e2e/ts/files.ts';

import { renderCaptureList, } from './capture-list.ts';
import {
  galleryPaths,
  REPOSITORY_ROOT,
} from './gallery-paths.ts';
import { PROGRAMS, } from './programs.ts';
import {
  readAndroidCapturesRecord,
  readCapturesRecord,
} from './records-readers.ts';

/**
 Wraps a Markdown document at its semantic line breaks with the repository's linter.

 @param markdown - document as the renderer wrote it

 @param path - where the document is written; the linter picks its rules by this path, read from the repository root,
 so the document is judged by the rules that will judge it once committed

 @returns the same document with the breaks the rule asks for, ending in one newline

 @throws CheckFailureError when the linter cannot start, or when a finding of severity error survives its fix

 @example
 ```ts
 await wrapAtSemanticLineBreaks({ markdown: 'One clause, and another.\n', path: galleryPaths().capturesDocument, },);
 // 'One clause,\nand another.\n'
 ```
 */
export async function wrapAtSemanticLineBreaks(
  {
    markdown,
    path,
  }: {
    readonly markdown: string;
    readonly path: string;
  },
): Promise<string> {
  /**
   Tagged logger naming the wrap.
   */
  const rl = tagged({
    tag: wrapAtSemanticLineBreaks.name,
    l: logger,
  },);
  /**
   The path the linter is told the text stands at, relative to the root it runs in.
   */
  const repositoryPath = relative(
    REPOSITORY_ROOT,
    path,
  );
  /**
   What the linter wrote back: the fixed document on standard output, and on standard error any finding its fix left.
   */
  const wrapped = await runCommand({
    command: PROGRAMS.monochromaticLint,
    args: [
      '--stdin',
      '--stdin-filename',
      repositoryPath,
      '--fix',
    ],
    cwd: REPOSITORY_ROOT,
    input: markdown,
  },);
  if (wrapped.status !== 0) {
    rl.error(`${PROGRAMS.monochromaticLint} ended ${String(wrapped.status,)} for ${repositoryPath}`,);
    throw new CheckFailureError(
      `${PROGRAMS.monochromaticLint} could not wrap ${repositoryPath} at its semantic line breaks (exit status `
        + `${String(wrapped.status,)}): ${wrapped.stderr} A finding of severity error that its --fix cannot repair `
        + 'comes from what renderCaptureList writes, so the renderer in src/capture-list.ts is where to change it; a '
        + `linter that cannot start is installed by "pants --no-pantsd run //:chromapm.install".`,
    );
  }
  rl.debug(`wrapped ${repositoryPath}: ${String(markdown.length,)} characters in, ${String(wrapped.stdout
    .length,)} out`,);
  return `${wrapped.stdout}\n`;
}

/**
 Writes the list of captures at its path, wrapped at its semantic line breaks, creating its folder when missing.

 @param markdown - list as `renderCaptureList` wrote it

 @param path - where the list is written

 @throws CheckFailureError when the wrap fails; the list is then left as it was

 @example
 ```ts
 await writeCapturesDocument({ path: galleryPaths().capturesDocument, markdown, },);
 ```
 */
export async function writeCapturesDocument(
  {
    markdown,
    path,
  }: {
    readonly markdown: string;
    readonly path: string;
  },
): Promise<void> {
  /**
   The list with the breaks the repository's rule asks for.
   */
  const wrapped = await wrapAtSemanticLineBreaks({
    markdown,
    path,
  },);
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    wrapped,
  );
}

/**
 Writes the list of captures from whichever capture records exist: the desktop half, the Android half, or both.

 Each capture writes the list when it finishes, so a reader who runs one platform's task gets that platform's images
 recorded with their pixel sizes and the width the README must give them, and the AVIF search rewrites it with the
 settings it kept.

 @throws CheckFailureError when no capture record exists at all

 @example
 ```ts
 await writeCaptureList();
 ```
 */
export async function writeCaptureList(): Promise<void> {
  /**
   The paths the list and the records live at.
   */
  const paths = galleryPaths();
  /**
   The desktop record, absent when that capture has not run.
   */
  const desktop = await pathExists(paths.capturesRecord,)
    ? await readCapturesRecord(paths.capturesRecord,)
    : undefined;
  /**
   The Android record, absent when that capture has not run.
   */
  const android = await pathExists(paths.androidCapturesRecord,)
    ? await readAndroidCapturesRecord(paths.androidCapturesRecord,)
    : undefined;
  if ((desktop === undefined) && (android === undefined))
    throw new CheckFailureError(
      `${paths.capturesRecord} and ${paths.androidCapturesRecord} are both missing; run a capture first`,
    );
  await writeCapturesDocument({
    path: paths.capturesDocument,
    markdown: renderCaptureList({
      ...desktop === undefined ? {} : {
        desktop: {
          images: desktop.images,
          summary: {
            avifSearched: desktop.images
              .every(function hasAvif(image,): boolean {
                return image.avifBytes !== undefined;
              },),
            commit: desktop.commit,
            host: desktop.host,
          },
        },
      },
      ...android === undefined ? {} : {
        android: {
          images: android.images,
          summary: {
            avifSearched: android.images
              .every(function hasAvif(image,): boolean {
                return image.avifBytes !== undefined;
              },),
            commit: android.commit,
            host: android.host,
          },
        },
      },
    },),
  },);
}

/**
 Whether the AVIF search measured every image of one half.

 @param images - that half's images

 @returns whether each image carries the size of the AVIF kept for it

 @example
 ```ts
 searchedEvery([{ avifBytes: 400, },]); // true
 ```
 */
export function searchedEvery(images: readonly { readonly avifBytes?: number }[],): boolean {
  return images.every(function hasAvif(image,): boolean {
    return image.avifBytes !== undefined;
  },);
}
