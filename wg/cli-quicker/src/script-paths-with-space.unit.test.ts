import {
  copyFile,
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Built sentinel launcher bundle exercised from a path containing a space.
 */
const SENTINEL_LAUNCH_BUNDLE = new URL(
  '../dist/final/node/bypass-watch-sentinel-launch.mjs',
  import.meta.url,
);

/**
 Built watcher process-group bundle exercised from a path containing a space.
 */
const WATCHER_GROUP_BUNDLE = new URL(
  '../dist/final/node/tunnel-bypass-watch-process-group.mjs',
  import.meta.url,
);

/**
 Identity of the watcher whose sentinel script path is read.
 */
const IDENTITY = {
  ownerId: 'owner-1',
  pid: 4_242,
  startTime: '9001',
} as const;

/**
 Shape of the sentinel launcher's script-argument function.
 */
type SentinelLaunchModule = {
  readonly sentinelScriptArguments: (call: {
    readonly statePath: string;
    readonly identity: typeof IDENTITY;
  },) => readonly string[];
};

/**
 Shape of the watcher process-group module's path constant.
 */
type WatcherGroupModule = {
  readonly WATCHER_PATH: string;
};

await describe({
  name: 'script paths under a checkout path with a space',
  children: [
    it({
      name: 'resolves the sentinel and watcher scripts to the literal path and not a percent-encoded URL pathname',
      fn: async () => {
        /**
         Folder whose name contains a space, standing in for such a checkout.
         */
        const directory = await mkdtemp(join(scratchRoot(), 'wgv path with space-',),);
        await using cleanup = {
          async [Symbol.asyncDispose](): Promise<void> {
            await rm(directory, { force: true, recursive: true, },);
          },
        };
        /**
         Directory holding the copied bundles.
         */
        const bundleDirectory = join(directory, 'dist',);
        await mkdir(bundleDirectory,);
        /**
         Copied sentinel launcher bundle.
         */
        const sentinelBundle = join(bundleDirectory, 'bypass-watch-sentinel-launch.mjs',);
        /**
         Copied watcher process-group bundle.
         */
        const watcherBundle = join(bundleDirectory, 'tunnel-bypass-watch-process-group.mjs',);
        await copyFile(SENTINEL_LAUNCH_BUNDLE, sentinelBundle,);
        await copyFile(WATCHER_GROUP_BUNDLE, watcherBundle,);
        /**
         Sentinel launcher loaded from the path containing a space.
         */
        const sentinelModule = await import(pathToFileURL(sentinelBundle,).href,) as SentinelLaunchModule;
        /**
         Watcher group module loaded from the path containing a space.
         */
        const watcherModule = await import(pathToFileURL(watcherBundle,).href,) as WatcherGroupModule;
        expect(sentinelModule.sentinelScriptArguments({
          statePath: '/run/wg-quicker/state.json',
          identity: IDENTITY,
        },)[0],).toBe(join(bundleDirectory, 'bypass-watch-sentinel.mjs',),);
        expect(watcherModule.WATCHER_PATH,).toBe(join(bundleDirectory, 'bypass-watch.mjs',),);
      },
    },),
  ],
},);
