/**
 The stand-in programs the whole-path run finds through the checkout folders the daily update puts first on search path,
 and the committed plugin bundle file the run's update commit leaves behind.

 @module
 */

import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  FAKE_CARGO_SHADOW,
  FAKE_PANTS,
  FAKE_PNPM,
} from './daily-update-whole-path-scripts-fixture.ts';

/**
 Repository-relative path of the guardrail plugin's committed bundle file.
 */
export const GUARDRAIL_BUNDLE_FILE = 'package/claude-code-plugin/guardrail/bundle/node/index.mjs';

/**
 Text of the guardrail bundle the fixture commits before the run.
 */
export const OLD_GUARDRAIL_BUNDLE = '// old bundle\n';

/**
 Permission bits of a stand-in program: the owner may read, write and run it, others may read and run it.
 */
const EXECUTABLE_MODE = 0o755;

/**
 Writes one stand-in program into a checkout folder.

 @param folder - absolute folder of the stand-in

 @param name - program name

 @param content - script text starting with a shebang

 @throws Error when the folder or file cannot be written

 @example
 ```ts
 await putCheckoutProgram({ folder: '/r/.cache/pnpm-shadow-bin', name: 'pnpm', content: FAKE_PNPM, },);
 ```
 */
async function putCheckoutProgram({
  folder,
  name,
  content,
}: {
  readonly folder: string;
  readonly name: string;
  readonly content: string;
},): Promise<void> {
  /**
   Absolute path of the program.
   */
  const path = join(
    folder,
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    path,
    content,
  );
  await chmod(
    path,
    EXECUTABLE_MODE,
  );
}

/**
 Lays out the checkout folders' stand-in programs and the committed guardrail bundle file.

 @param root - absolute path of the fixture repository

 @throws Error when a program or file cannot be written

 @example
 ```ts
 await layOutCheckoutPrograms({ root: '/r', },);
 ```
 */
export async function layOutCheckoutPrograms({
  root,
}: {
  readonly root: string;
},): Promise<void> {
  /**
   Absolute path of the committed guardrail bundle file.
   */
  const bundlePath = join(
    root,
    GUARDRAIL_BUNDLE_FILE,
  );
  await Promise.all([
    putCheckoutProgram({
      folder: join(
        root,
        'package',
        'monorepo-task',
        'core-exec',
        'src',
        'on-search-path-before-the-locked-pants',
      ),
      name: 'pants',
      content: FAKE_PANTS,
    },),
    putCheckoutProgram({
      folder: join(
        root,
        '.cache',
        'pnpm-shadow-bin',
      ),
      name: 'pnpm',
      content: FAKE_PNPM,
    },),
    putCheckoutProgram({
      folder: join(
        root,
        '.cache',
        'cargo-shadow-bin',
      ),
      name: 'cargo-shadow',
      content: FAKE_CARGO_SHADOW,
    },),
    (async function writeBundle(): Promise<void> {
      await mkdir(
        dirname(bundlePath,),
        { recursive: true, },
      );
      await writeFile(
        bundlePath,
        OLD_GUARDRAIL_BUNDLE,
      );
    })(),
  ],);
}
