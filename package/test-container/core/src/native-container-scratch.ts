/**
 Temporary files for the container verification checks.
 */
import {
  type DisposableTempDir,
  mkdir,
  mkdtempDisposable,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The package's shared scratch directory also holds logs.
 An empty `git-policy` directory below it made Cargo treat 192 vanished test paths as possible unmounted workspaces.
 Each check owns only its uniquely named child of this directory.
 */
export const nativeScratchBase: string = join(
  import.meta.dirname,
  '..',
  'node_modules',
  '.monochromatic',
);

/**
 Open one disposable build context directly under the shared scratch directory.

 @param prefix - First part of the run's private directory name

 @param base - Shared scratch folder, overridden by the isolated fixture

 @returns A fresh directory for `await using`

 @example
 ```ts
 await using context = await createNativeContext({ prefix: 'monochromatic-git-policy-cli-test-', });
 ```
 */
export async function createNativeContext({
  prefix,
  base = nativeScratchBase,
}: {
  readonly prefix: string;
  readonly base?: string;
},): Promise<DisposableTempDir> {
  await mkdir(
    base,
    { recursive: true, },
  );
  return await mkdtempDisposable(join(
    base,
    prefix,
  ),);
}
