import { scratchParent, } from '@monochromatic-dev/scratch-parent/ts';
import {
  type TemporaryDirectory,
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
/**
 A private temp directory removed automatically when the scope exits.
 
 Implements {@link Symbol.asyncDispose} so it can be bound with `await using`,
 guaranteeing cleanup without an explicit `try...finally`.
 */
export type TempDir = TemporaryDirectory;

/**
 Creates a root-only temp directory that deletes itself on scope exit.
 
 Used for transient scripts such as `nft -f` and `ip -batch` input;
 the WireGuard peer configuration, private key included, reaches `wg addconf`
 through a pipe and is never written into this directory.
 
 @returns A disposable wrapper around the created directory.
 
 @example
 ```ts
 await using dir = await makeTempDir();
 // use dir.path ...
 ```
 */
export async function makeTempDir(): Promise<TempDir> {
  return usingTempDirectory({
    parent: await scratchParent({ name: 'wg-quicker', },),
    prefix: 'wg-quicker-',
  },);
}
