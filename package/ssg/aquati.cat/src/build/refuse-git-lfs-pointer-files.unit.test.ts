/**
 Tests for the refusal of Git LFS pointer files among the static files a build copies.

 Every fixture is written by this suite into its own throwaway folder: a real pointer, made the way Git LFS
 makes one from a body this suite chose, beside files that only resemble one. A real image is never read from
 the repository, because in a checkout that skipped Git LFS that image is itself a pointer.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  GIT_LFS_POINTER_FIRST_LINES,
  GIT_LFS_POINTER_SIZE_LIMIT_BYTES,
  GIT_LFS_PULL_FOR_THE_SITE,
  GitLfsPointerInBuildInputError,
  isGitLfsPointerFile,
  refuseGitLfsPointerFiles,
} from '../../dist/final/node/index.mjs';

//region The fixture

/**
 The eight bytes every PNG file opens with (PNG specification, section 5.2 "PNG signature"), standing for the
 start of a real image.
 */
const PNG_SIGNATURE = Uint8Array.from([
  0x89,
  0x50,
  0x4e,
  0x47,
  0x0d,
  0x0a,
  0x1a,
  0x0a,
],);

/**
 The body a fixture pointer stands for.
 */
const POINTED_BODY = 'a picture of a slinky\n';

/**
 A pointer's text for a body, in the key order the specification fixes: `version`, then `oid`, then `size`.

 @param versionLine - the pointer's first line

 @returns the pointer Git LFS would write for {@link POINTED_BODY} under that version line
 */
function pointerText(versionLine: string,): string {
  /**
   The body's sha256 in lower-case hex, which the `oid` key carries.
   */
  const digest = createHash('sha256',)
    .update(POINTED_BODY,)
    .digest('hex',);
  return `${versionLine}\noid sha256:${digest}\nsize ${String(Buffer.byteLength(POINTED_BODY,),)}\n`;
}

/**
 A logger that keeps every message, so a test can read what the refusal logged.

 @returns the logger and the messages it kept
 */
function recordingLogger(): { readonly l: Logger; readonly messages: string[]; } {
  /**
   Every message logged, at any level.
   */
  const messages: string[] = [];
  /**
   Keeps one message.

   @param message - the logged text
   */
  function keep(message: string,): void {
    messages.push(message,);
  }
  return {
    messages,
    l: {
      debug: keep,
      error: keep,
      fatal: keep,
      flush: async function flush(): Promise<void> {},
      info: keep,
      trace: keep,
      warn: keep,
    },
  };
}

/**
 Runs an operation that must fail and answers with what it threw.

 @param operation - the call under test

 @returns the thrown value
 */
async function errorFrom(operation: () => unknown,): Promise<unknown> {
  try {
    await operation();
  }
  catch (error) {
    return error;
  }
  throw new Error('the operation returned a value instead of throwing',);
}

//endregion The fixture

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: isGitLfsPointerFile.name,
      children: [
        ...GIT_LFS_POINTER_FIRST_LINES.map(function pointerCase(versionLine,) {
          return it({
            name: `answers true for a pointer whose first line is ${versionLine}`,
            fn: async () => {
              /**
               This test's own throwaway folder.
               */
              await using scratch = await mkdtempDisposable(join(
                scratchRoot(),
                'git-lfs-pointer-',
              ),);
              /**
               The pointer under test.
               */
              const filePath = join(
                scratch.path,
                'slinky.avif',
              );
              await writeFile(
                filePath,
                pointerText(versionLine,),
              );
              expect(await isGitLfsPointerFile(filePath,),).toBe(true,);
            },
          },);
        },),
        it({
          name: 'answers false for a file that opens with an image signature',
          fn: async () => {
            /**
             This test's own throwaway folder.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'git-lfs-pointer-',
            ),);
            /**
             A small file that starts as a PNG does.
             */
            const filePath = join(
              scratch.path,
              'wolf-s.png',
            );
            await writeFile(
              filePath,
              PNG_SIGNATURE,
            );
            expect(await isGitLfsPointerFile(filePath,),).toBe(false,);
          },
        },),
        it({
          name: 'answers false for an empty file, which is the pointer of an empty file',
          fn: async () => {
            /**
             This test's own throwaway folder.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'git-lfs-pointer-',
            ),);
            /**
             An empty file.
             */
            const filePath = join(
              scratch.path,
              'empty.txt',
            );
            await writeFile(
              filePath,
              '',
            );
            expect(await isGitLfsPointerFile(filePath,),).toBe(false,);
          },
        },),
        it({
          name: 'answers false for a file that opens with a version line but reaches the size limit',
          fn: async () => {
            /**
             This test's own throwaway folder.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'git-lfs-pointer-',
            ),);
            /**
             A pointer's text padded to exactly the size no pointer reaches.
             */
            const padded = pointerText(GIT_LFS_POINTER_FIRST_LINES[0] ?? '',)
              .padEnd(
                GIT_LFS_POINTER_SIZE_LIMIT_BYTES,
                'x',
              );
            /**
             The padded file.
             */
            const filePath = join(
              scratch.path,
              'notes.txt',
            );
            await writeFile(
              filePath,
              padded,
            );
            expect(Buffer.byteLength(padded,),).toBe(GIT_LFS_POINTER_SIZE_LIMIT_BYTES,);
            expect(await isGitLfsPointerFile(filePath,),).toBe(false,);
          },
        },),
        it({
          name: 'answers false for a small text file whose first line is something else',
          fn: async () => {
            /**
             This test's own throwaway folder.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'git-lfs-pointer-',
            ),);
            /**
             A text file that mentions the version line after its first line.
             */
            const filePath = join(
              scratch.path,
              'readme.txt',
            );
            await writeFile(
              filePath,
              `a note\n${pointerText(GIT_LFS_POINTER_FIRST_LINES[0] ?? '',)}`,
            );
            expect(await isGitLfsPointerFile(filePath,),).toBe(false,);
          },
        },),
        it({
          name: 'answers false for a version line with no newline after it',
          fn: async () => {
            /**
             This test's own throwaway folder.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'git-lfs-pointer-',
            ),);
            /**
             A file holding only the version line, which the specification's line format rules out.
             */
            const filePath = join(
              scratch.path,
              'one-line.txt',
            );
            await writeFile(
              filePath,
              GIT_LFS_POINTER_FIRST_LINES[0] ?? '',
            );
            expect(await isGitLfsPointerFile(filePath,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: refuseGitLfsPointerFiles.name,
      children: [
        it({
          name: 'passes files that are not pointers, and logs how many it checked',
          fn: async () => {
            /**
             This test's own throwaway folder.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'git-lfs-pointer-',
            ),);
            /**
             A real-looking image and a text file.
             */
            const files = [
              join(
                scratch.path,
                'icon-192.png',
              ),
              join(
                scratch.path,
                'robots.txt',
              ),
            ];
            await writeFile(
              files[0] ?? '',
              PNG_SIGNATURE,
            );
            await writeFile(
              files[1] ?? '',
              'User-agent: *\n',
            );
            /**
             The logger the refusal writes to.
             */
            const recorder = recordingLogger();
            await refuseGitLfsPointerFiles({
              files,
              l: recorder.l,
            },);
            expect(recorder.messages.join('\n',),).toContain(`checked ${String(files.length,)} static files`,);
          },
        },),
        it({
          name: 'throws naming every pointer, and no other file, with the command that downloads them',
          fn: async () => {
            /**
             This test's own throwaway folder.
             */
            await using scratch = await mkdtempDisposable(join(
              scratchRoot(),
              'git-lfs-pointer-',
            ),);
            /**
             One pointer per version line the specification names.
             */
            const pointers = GIT_LFS_POINTER_FIRST_LINES.map(function pointerPath(_versionLine, index,) {
              return join(
                scratch.path,
                `pointer-${String(index,)}.avif`,
              );
            },);
            await Promise.all(GIT_LFS_POINTER_FIRST_LINES.map(function writePointer(versionLine, index,) {
              return writeFile(
                pointers[index] ?? '',
                pointerText(versionLine,),
              );
            },),);
            /**
             A real-looking image beside the pointers.
             */
            const image = join(
              scratch.path,
              'wolf-s.png',
            );
            await writeFile(
              image,
              PNG_SIGNATURE,
            );
            /**
             What the refusal threw.
             */
            const thrown = await errorFrom(function refuseTheMixedList() {
              return refuseGitLfsPointerFiles({
                files: [
                  image,
                  ...pointers,
                ],
                l: recordingLogger().l,
              },);
            },);
            expect(thrown,).toBeInstanceOf(GitLfsPointerInBuildInputError,);
            if (!(thrown instanceof GitLfsPointerInBuildInputError))
              throw new Error('the refusal threw something other than its own error',);
            expect(thrown.pointerFiles,).toEqual(pointers,);
            for (const pointer of pointers)
              expect(thrown.message,).toContain(pointer,);
            expect(thrown.message,).not.toContain(image,);
            expect(thrown.message,).toContain(GIT_LFS_PULL_FOR_THE_SITE,);
          },
        },),
      ],
    },),
  ],
},);
