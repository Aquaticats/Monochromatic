/**
 Writing `playwright.Dockerfile`'s three bun arguments from `chromapm.lock.json`'s `bun` row, which is what the daily
 update runs in the same commit as the lock move.

 The write is one step of the toolchain group's own step (`src/daily-update-plan.ts`), and the file is one of the files
 that group owns, so the lock and the file land in one commit or neither lands. What is written, and what a file whose
 argument lines are not exactly one is refused with, is `playwright-dockerfile-bun-pin.ts`; this module reads the two
 files, decides whether anything changed, and writes.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type BunPin,
  bunPinFromLock,
  PLAYWRIGHT_DOCKERFILE_PATH,
  playwrightDockerfileWithBunPin,
} from './playwright-dockerfile-bun-pin.ts';

/**
 Repo-relative path of the lock whose `bun` row the file restates.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 What one write left: whether the file changed, and what the lock gives it now.
 */
export type BunPinWrite = {
  /**
   `wrote` when the file's text changed, `unchanged` when it already carried the lock's values.
   */
  readonly outcome: 'wrote' | 'unchanged';
  /**
   The version and the two digests the file carries after the write.
   */
  readonly pin: BunPin;
};

/**
 Rewrites the file's three bun arguments from the lock, and says whether that changed anything.

 The file is rendered whole before anything is written, so a refusal (a missing row, a doubled argument line) leaves the
 file exactly as it was: there is no state in which half of the three lines carry the new row.

 @param repository - repository root the two paths are joined onto

 @returns whether the file changed, and what it carries now

 @throws {@link Error} When the file is not there, when the lock does not answer a value the file needs, or when the file's
 line for one of the three arguments is absent or present more than once

 @example
 ```ts
 const { outcome, pin } = await writeBunPinFromLock({ repository: '/repo' });
 ```
 */
export async function writeBunPinFromLock({
  repository,
}: {
  readonly repository: string;
},): Promise<BunPinWrite> {
  /**
   Absolute path of the file the image is built from.
   */
  const path = join(
    repository,
    PLAYWRIGHT_DOCKERFILE_PATH,
  );
  /**
   The lock's whole text, whose `bun` row is what the file restates.
   */
  const lockText = await readFile(
    join(
      repository,
      LOCK_PATH,
    ),
    'utf8',
  );
  /**
   What the lock gives the file.
   */
  const pin = bunPinFromLock(lockText,);
  /**
   The file's whole text as it stands.
   */
  const before = await textOfBuildFile({
    path,
    repository,
  },);
  /**
   The file's whole text as the lock asks for it.
   */
  const text = playwrightDockerfileWithBunPin({
    dockerfileText: before,
    pin,
  },);
  if (text === before) return {
    outcome: 'unchanged',
    pin,
  };
  await writeFile(
    path,
    text,
    'utf8',
  );
  return {
    outcome: 'wrote',
    pin,
  };
}

/**
 Reads the file the image is built from, refusing with a sentence naming it when it is not there.

 A missing file is a refusal rather than a creation: this program may only rewrite the three argument lines of a file a
 person wrote, and creating an empty one would put a Dockerfile nobody asked for into the commit.

 @param path - absolute path of the file

 @param repository - repository root the refusal names, so a reader knows which checkout was read

 @returns the file's whole text

 @throws {@link Error} When nothing is at that path

 @example
 ```ts
 const text = await textOfBuildFile({ path, repository });
 ```
 */
async function textOfBuildFile({
  path,
  repository,
}: {
  readonly path: string;
  readonly repository: string;
},): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    throw new Error(
      `${PLAYWRIGHT_DOCKERFILE_PATH} is not there under ${repository}, so the daily update has no bun pin to write; `
        + 'nothing was written',
      { cause: error, },
    );
  }
}
