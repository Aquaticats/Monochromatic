/**
 Stages the disposable build context of `playwright.Dockerfile`.

 The file copies nothing, so its image does not depend on context files. Building from the
 repository root still makes podman mount an overlay over that directory, which fails while
 a worktree is mounted under `.claude`; a small folder holding only the Dockerfile avoids that.
 The folder lives under the checkout's gitignored `node_modules/.monochromatic`, never the
 system temporary directory whose backing device is unknowable.
 */

import {
  type DisposableTempDir,
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

/**
 Makes the parent folder that holds this run's Playwright build contexts.

 @returns Absolute folder under the checkout's ignored `node_modules/.monochromatic`

 @example
 ```ts
 await mkdir(playwrightBuildContextParent(), { recursive: true });
 ```
 */
export function playwrightBuildContextParent(): string {
  return join(
    process.cwd(),
    'node_modules',
    '.monochromatic',
    'playwright-image',
  );
}

/**
 Copies the Dockerfile into a fresh disposable context folder.

 @param dockerfile - Exact bytes of the Dockerfile

 @param dockerfilePath - Path used to derive the Dockerfile's name inside the context

 @param parentDirectory - Parent folder for the context; defaults to the checkout's ignored scratch folder

 @returns Disposable folder holding the Dockerfile, used as `podman build`'s final argument

 @example
 ```ts
 await using context = await createPlaywrightBuildContext({ dockerfile, dockerfilePath: 'playwright.Dockerfile' });
 ```
 */
export async function createPlaywrightBuildContext({
  dockerfile,
  dockerfilePath,
  parentDirectory,
}: {
  readonly dockerfile: Uint8Array;
  readonly dockerfilePath: string;
  readonly parentDirectory?: string;
},): Promise<DisposableTempDir> {
  /**
   Parent folder that holds the new context folder.
   */
  const parent = parentDirectory ?? playwrightBuildContextParent();
  await mkdir(
    parent,
    { recursive: true, },
  );
  /**
   New disposable context folder.
   */
  const context = await mkdtempDisposable(
    join(
      parent,
      'playwright-image-',
    ),
  );
  try {
    await writeFile(
      join(
        context.path,
        basename(dockerfilePath,),
      ),
      dockerfile,
    );
  }
  catch (error) {
    await context[Symbol.asyncDispose]();
    throw error;
  }
  return context;
}
