/**
 Who owns what a run leaves in the account's cache folder, and how it is handed back.

 Both rootful steps of the pipeline run through `sudo podman`. `podman run` maps container root to host root when no
 user namespace is asked for (`podman-run(1)`, `--userns`: "Otherwise, --userns=host is assumed"), and this
 repository passes no `--userns`, so every file bootc-image-builder writes into the folder mounted at `/output` is
 owned by `root:root` on the host. The folder itself is made by the account, which is what lets the account remove
 it once its contents are handed back.

 The ownership change runs after every path through the rootful steps, including a converter that failed, because a
 failed build's files are exactly the ones nobody thinks to repair: without it the account cannot list and remove
 them without `sudo`.
 */
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  type CommandRunner,
  exec,
} from './exec.ts';
import { l, } from './logger.ts';

/**
 Resolves the login name that owns what a run hands back.

 The owner is read from the environment (`USER`), with `user` as the fallback when it is unset, so the copy belongs to
 the account that ran the pipeline on any host rather than to a fixed account name. Both entry points resolve the
 owner through this function, so `:run` and `:import` cannot hand the same image to different accounts.

 @param env - environment to read, normally `process.env`; a test passes a fixture instead

 @returns Login name `sudo chown` hands files to

 @example
 ```ts
 const owner = resolveCurrentUser({ env: process.env });
 ```
 */
export function resolveCurrentUser(
  { env, }: { readonly env: Readonly<NodeJS.ProcessEnv>; },
): string {
  return env.USER ?? 'user';
}

/**
 Hands a whole directory back to the account running the pipeline.

 `chown` walks the tree, so it also covers the files a rootful container created in directories that already
 belonged to the account.

 @param cacheDirectory - folder the rootful steps may have written root-owned files into

 @param owner - login name the folder is handed back to

 @param runner - command runner; tests pass one that records the call instead of changing ownership

 @throws `SubprocessError` from {@link exec} when the ownership change fails

 @example
 ```ts
 await handBackCacheFolder({ cacheDirectory: '/home/user/.cache/monochromatic-dev/vm-builder', owner: 'user', },);
 ```
 */
export async function handBackCacheFolder(
  {
    cacheDirectory,
    owner,
    runner = exec,
  }: {
    readonly cacheDirectory: string;
    readonly owner: string;
    readonly runner?: CommandRunner;
  },
): Promise<void> {
  /**
   Logger for this call.
   */
  const rl = tagged({
    tag: handBackCacheFolder.name,
    l,
  },);
  rl.debug(`handing ${cacheDirectory} back to ${owner}`,);
  console.log(`[vm-builder] handing ${cacheDirectory} back to ${owner}...`,);
  await runner({
    cmd: 'sudo',
    args: [
      'chown',
      '--recursive',
      `${owner}:${owner}`,
      cacheDirectory,
    ],
  },);
}
