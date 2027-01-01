/**
 Tests for the disposable temporary-directory helpers in the Node-only
 `scratch-root` subpath.

 @module
 */

import {
  existsSync,
} from 'node:fs';
import {
  realpath,
  symlink,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';

import {
  scratchRoot,
  usingTempDirectory,
  usingTempDirectorySync,
} from '../dist/final/node/scratch-root.mjs';

await describe({
  name: 'temporary directory disposables',
  concurrency: 1,
  children: [
    describe({
      name: usingTempDirectory.name,
      children: [
        it({
          name: 'creates a directory under the scratch root and removes it on disposal',
          fn: async () => {
            /**
             Path of the created directory, retained to check removal.
             */
            let path = '';
            {
              await using directory = await usingTempDirectory({ prefix: 'temp-directory-', },);
              const { path: temporaryPath, } = directory;
              path = temporaryPath;
              expect(existsSync(path,),).toBe(true,);
              const root = scratchRoot();
              expect(path.startsWith(root,),).toBe(true,);
            }
            expect(existsSync(path,),).toBe(false,);
          },
        },),
        it({
          name: 'creates the directory under a caller-named parent',
          fn: async () => {
            await using parent = await usingTempDirectory({ prefix: 'temp-directory-parent-', },);
            await using child = await usingTempDirectory({
              parent: parent.path,
              prefix: 'child-',
            },);
            expect(dirname(child.path,),).toBe(parent.path,);
            expect(existsSync(child.path,),).toBe(true,);
          },
        },),
        it({
          name: 'removes the directory when work in between throws',
          fn: async () => {
            /**
             Path of the created directory, retained to check removal.
             */
            let path = '';
            /**
             Error thrown inside the scope.
             */
            const failure = new Error('scope failed',);
            try {
              await using directory = await usingTempDirectory({ prefix: 'temp-directory-throw-', },);
              const { path: temporaryPath, } = directory;
              path = temporaryPath;
              throw failure;
            }
            catch (error) {
              expect(error,).toBe(failure,);
            }
            expect(existsSync(path,),).toBe(false,);
          },
        },),
        it({
          name: 'canonicalises the path only when asked',
          fn: async () => {
            await using parent = await usingTempDirectory({ prefix: 'temp-directory-link-parent-', },);
            /**
             Symbolic link naming the existing parent.
             */
            const link = join(parent.path, 'link',);
            await symlink(
              parent.path,
              link,
              'dir',
            );
            await using uncanonical = await usingTempDirectory({
              parent: link,
              prefix: 'real-',
            },);
            expect(uncanonical.path.startsWith(link,),).toBe(true,);
            await using canonical = await usingTempDirectory({
              parent: link,
              prefix: 'real-',
              canonicalize: true,
            },);
            expect(canonical.path,).toBe(await realpath(canonical.path,),);
            expect(canonical.path.startsWith(parent.path,),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: usingTempDirectorySync.name,
      children: [
        it({
          name: 'creates a directory and removes it when the synchronous scope ends',
          fn: async () => {
            /**
             Path of the created directory, retained to check removal.
             */
            let path = '';
            {
              using directory = usingTempDirectorySync({ prefix: 'temp-directory-sync-', },);
              const { path: temporaryPath, } = directory;
              path = temporaryPath;
              expect(existsSync(path,),).toBe(true,);
            }
            expect(existsSync(path,),).toBe(false,);
          },
        },),
        it({
          name: 'canonicalises the sync path when asked',
          fn: async () => {
            await using parent = await usingTempDirectory({ prefix: 'temp-directory-sync-link-parent-', },);
            /**
             Symbolic link naming the existing parent.
             */
            const link = join(parent.path, 'link',);
            await symlink(
              parent.path,
              link,
              'dir',
            );
            using canonical = usingTempDirectorySync({
              parent: link,
              prefix: 'real-',
              canonicalize: true,
            },);
            expect(canonical.path,).toBe(await realpath(canonical.path,),);
            expect(canonical.path.startsWith(parent.path,),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
