/**
 Tests that the shared pnpm store is mounted at every path this checkout's links can resolve to inside a container,
 read-only, and that the constant the mount derives from still matches the workspace setting that writes those links.

 @module
 */

import { readFileSync, } from 'node:fs';
import {
  mkdir,
  symlink,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  join,
  posix,
} from 'node:path';

import { scratchRoot, usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  pnpmStoreDirectory,
  pnpmStoreMountArguments,
  STORE_DIRECTORY_BELOW_CONTAINER_ROOT,
  STORE_DIRECTORY_FROM_HOME,
} from '../dist/final/node/index.mjs';

/**
 Home directory the cases name, so no case depends on the machine's own.
 */
const HOME = join(scratchRoot(), 'pnpm-store-mount-home',);

/**
 Store directory the cases expect under {@link HOME}.
 */
const STORE = join(
  HOME,
  STORE_DIRECTORY_FROM_HOME,
);

/**
 Text of the workspace file at the repository root, four folders above this test's package.
 */
const WORKSPACE_TEXT = readFileSync(
  join(
    import.meta.dirname,
    '..',
    '..',
    '..',
    '..',
    'pnpm-workspace.yaml',
  ),
  'utf8',
);

/**
 The mounts an option list carries, one per `--volume`, so a case names a mount instead of its position in the list.

 @param options - options as `pnpmStoreMountArguments` returns them, an option name before each mount argument

 @returns every mount argument, in the order the container reads them

 @example
 ```ts
 const mounts = mountsOf(['--volume', '/a:/a:ro']);
 // ['/a:/a:ro']
 ```
 */
function mountsOf(options: readonly string[],): readonly string[] {
  return options.filter((option,) => option !== '--volume',);
}

await describe({
  name: pnpmStoreDirectory.name,
  children: [
    it({
      name: 'puts the store under the home directory the setting names',
      fn: async () => {
        expect(pnpmStoreDirectory({ home: HOME, },),).toBe(STORE,);
      },
    },),
    it({
      name: 'defaults to the home directory of the runtime',
      fn: async () => {
        expect(pnpmStoreDirectory(),).toBe(join(
          homedir(),
          STORE_DIRECTORY_FROM_HOME,
        ),);
      },
    },),
  ],
},);

await describe({
  name: STORE_DIRECTORY_FROM_HOME,
  children: [
    it({
      name: 'is the setting pnpm-workspace.yaml writes, relative to the home directory',
      fn: async () => {
        /**
         Setting line of the workspace file, which the mount mirrors because it cannot read the file.
         */
        const setting = WORKSPACE_TEXT
          .split('\n',)
          .find((line,) => line.startsWith('storeDir:',),);
        expect(setting,).toBeDefined();
        expect(setting,).toBe(`storeDir: \${HOME}/${STORE_DIRECTORY_FROM_HOME}`,);
      },
    },),
  ],
},);

await describe({
  name: STORE_DIRECTORY_BELOW_CONTAINER_ROOT,
  children: [
    it({
      name: 'is the store spelled from the container root, where the climb of a link from a shallow mount stops',
      fn: async () => {
        expect(STORE_DIRECTORY_BELOW_CONTAINER_ROOT,).toBe(`/${STORE_DIRECTORY_FROM_HOME}`,);
      },
    },),
    it({
      name: 'names no home directory, so the cell\'s user does not decide whether it resolves',
      fn: async () => {
        expect(STORE_DIRECTORY_BELOW_CONTAINER_ROOT,).not.toContain(HOME,);
        expect(STORE_DIRECTORY_BELOW_CONTAINER_ROOT,).not.toContain('home',);
      },
    },),
    it({
      name: 'is where the links a checkout of this depth carries resolve once the checkout sits at one folder',
      fn: async () => {
        /**
         Links read out of this machine's main checkout, whose `pnpm install` wrote them relative: one entry at its root
         and one in a package, each with the climb count pnpm wrote. `readlink` printed them as
         `../../.local/share/pnpm/store/v11/links/...` and `../../../../../.local/...`.
         */
        const links = [
          { folder: 'node_modules', target: '../../.local/share/pnpm/store', },
          { folder: join('package', 'test-harness', 'core', 'node_modules',), target: '../../../../../.local/share/pnpm/store', },
        ];
        for (const link of links) {
          expect(
            posix.resolve('/', link.folder, link.target,),
          ).toBe(STORE_DIRECTORY_BELOW_CONTAINER_ROOT,);
        }
      },
    },),
  ],
},);

await describe({
  name: pnpmStoreMountArguments.name,
  children: [
    it({
      name: 'mounts the store at the path its links name and read-only',
      fn: async () => {
        expect(
          mountsOf(pnpmStoreMountArguments({
            home: HOME,
            physicalStoreDirectory: '',
          },),),
        ).toContain(`${STORE}:${STORE}:ro`,);
        expect(
          mountsOf(pnpmStoreMountArguments({
            home: HOME,
            physicalStoreDirectory: STORE,
          },),),
        ).toContain(`${STORE}:${STORE}:ro`,);
      },
    },),
    it({
      name: 'mounts the store below the container root, where a link of a /workspace mount lands',
      fn: async () => {
        expect(
          mountsOf(pnpmStoreMountArguments({
            home: HOME,
            physicalStoreDirectory: '',
          },),),
        ).toContain(`${STORE}:${STORE_DIRECTORY_BELOW_CONTAINER_ROOT}:ro`,);
      },
    },),
    it({
      name: 'reads the mount below the container root from the physical spelling, where the host gave one',
      fn: async () => {
        /**
         Physical store spelling on a host whose home is a symbolic link.
         */
        const physical = join(scratchRoot(), 'pnpm-store-mount-physical-home', STORE_DIRECTORY_FROM_HOME,);
        expect(
          mountsOf(pnpmStoreMountArguments({
            home: HOME,
            physicalStoreDirectory: physical,
          },),),
        ).toContain(`${physical}:${STORE_DIRECTORY_BELOW_CONTAINER_ROOT}:ro`,);
      },
    },),
    it({
      name: 'also mounts the physical spelling when the home directory is reached through a symbolic link',
      fn: async () => {
        /**
         Physical store spelling on a host whose home is a symbolic link.
         */
        const physical = join(scratchRoot(), 'pnpm-store-mount-physical-home', STORE_DIRECTORY_FROM_HOME,);
        expect(
          mountsOf(pnpmStoreMountArguments({
            home: HOME,
            physicalStoreDirectory: physical,
          },),),
        ).toContain(`${physical}:${physical}:ro`,);
      },
    },),
    it({
      name: 'canonicalizes a home directory reached through a symbolic link when a caller names no physical spelling',
      fn: async () => {
        /**
         Disposable directory holding both spellings of one home directory.
         */
        await using parent = await usingTempDirectory({ prefix: 'pnpm-store-mount-', },);
        /**
         Physical home directory the logical link resolves to.
         */
        const physicalHome = join(parent.path, 'physical-home',);
        /**
         Logical home path that is a symbolic link to the physical directory.
         */
        const logicalHome = join(parent.path, 'home-link',);
        await mkdir(physicalHome,);
        await symlink(physicalHome, logicalHome,);
        /**
         Store path in the physical spelling the mount must carry.
         */
        const physicalStore = join(physicalHome, STORE_DIRECTORY_FROM_HOME,);
        /**
         Store path in the logical spelling, which a link made outside pnpm-shadow can still name.
         */
        const logicalStore = join(logicalHome, STORE_DIRECTORY_FROM_HOME,);
        const mounts = mountsOf(pnpmStoreMountArguments({ home: logicalHome, },),);
        expect(mounts,).toContain(`${logicalStore}:${logicalStore}:ro`,);
        expect(mounts,).toContain(`${physicalStore}:${physicalStore}:ro`,);
        expect(mounts,).toContain(`${physicalStore}:${STORE_DIRECTORY_BELOW_CONTAINER_ROOT}:ro`,);
      },
    },),
    it({
      name: 'spells each host spelling the same on both sides, so a link that keeps the host depth lands on the store',
      fn: async () => {
        /**
         Mounts of a host whose store has one spelling.
         */
        const mounts = mountsOf(pnpmStoreMountArguments({
          home: HOME,
          physicalStoreDirectory: '',
        },),);
        expect(mounts,).toContain(`${STORE}:${STORE}:ro`,);
        /**
         Mounts that read the store from one path and put it at another, which is only the one below the root.
         */
        const elsewhere = mounts.filter((mount,) => {
          const [source, destination,] = mount.split(':',);
          return source
            !== destination;
        },);
        expect(elsewhere,).toEqual([`${STORE}:${STORE_DIRECTORY_BELOW_CONTAINER_ROOT}:ro`,],);
      },
    },),
    it({
      name: 'never mounts the store writable or relabelled',
      fn: async () => {
        /**
         Mounts of a host whose store has one spelling.
         */
        const mounts = mountsOf(pnpmStoreMountArguments({
          home: HOME,
          physicalStoreDirectory: '',
        },),);
        expect(mounts.length,).toBeGreaterThan(0,);
        for (const mount of mounts) {
          expect(mount.endsWith(':ro',),).toBe(true,);
          expect(mount.endsWith(',z',) || mount.endsWith(',Z',),).toBe(false,);
        }
      },
    },),
  ],
},);
