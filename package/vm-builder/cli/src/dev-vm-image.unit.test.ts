/**
 Checks the dev VM image build stages only the dotfiles its Containerfile copies and
 hands podman that staged folder as the build context.
 */

import {
  access,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { imageBuildArguments, } from '../dist/final/node/container-arguments.mjs';
import {
  createDevVmImageContext,
  devVmImageBuildArguments,
} from '../dist/final/node/dev-vm-image.mjs';

/**
 Reports whether a path exists.

 @param path - Path to probe

 @returns True when it is there

 @example
 ```ts
 expect(await exists('/missing')).toBe(false);
 ```
 */
async function exists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (Error.isError(error,))
      return false;
    throw error;
  }
}

/**
 Makes a throwaway repository with the dotfiles the Containerfile copies and extra files it does not.

 @returns Disposable repository root

 @example
 ```ts
 await using repo = await makeRepository();
 ```
 */
async function makeRepository(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const root = await mkdtempDisposable(
    join(
      scratchRoot(),
      'vm-builder-image-repo-',
    ),
  );
  await mkdir(
    join(
      root.path,
      'package/config/dotfiles/odytty/themes',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root.path,
      'package/config/dotfiles/odytty/odytty.conf',
    ),
    'odytty\n',
  );
  await writeFile(
    join(
      root.path,
      'package/config/dotfiles/odytty/themes/custom.theme',
    ),
    'theme\n',
  );
  await writeFile(
    join(
      root.path,
      'package/config/dotfiles/kdeglobals',
    ),
    'globals\n',
  );
  await writeFile(
    join(
      root.path,
      'package/config/dotfiles/xdg-terminals.list',
    ),
    'terminals\n',
  );
  await writeFile(
    join(
      root.path,
      'package/config/dotfiles/README.md',
    ),
    'not copied by the Containerfile\n',
  );
  return root;
}

await describe({
  name: createDevVmImageContext.name,
  children: [
    it({
      name: 'copies only the Containerfile dotfiles in their package layout',
      fn: async () => {
        await using repo = await makeRepository();
        await using context = await createDevVmImageContext({ repoRoot: repo.path, },);
        /**
         Staged OdyTTY config content.
         */
        const odytty = await readFile(
          join(
            context.path,
            'package/config/dotfiles/odytty/odytty.conf',
          ),
          'utf8',
        );
        expect(odytty,).toBe('odytty\n',);
        /**
         Staged theme content.
         */
        const theme = await readFile(
          join(
            context.path,
            'package/config/dotfiles/odytty/themes/custom.theme',
          ),
          'utf8',
        );
        expect(theme,).toBe('theme\n',);
        /**
         Staged KDE globals content.
         */
        const globals = await readFile(
          join(
            context.path,
            'package/config/dotfiles/kdeglobals',
          ),
          'utf8',
        );
        expect(globals,).toBe('globals\n',);
        /**
         Staged terminal list content.
         */
        const terminals = await readFile(
          join(
            context.path,
            'package/config/dotfiles/xdg-terminals.list',
          ),
          'utf8',
        );
        expect(terminals,).toBe('terminals\n',);
        /**
         Whether the unstaged README exists in the context.
         */
        const readmePresent = await exists(
          join(
            context.path,
            'package/config/dotfiles/README.md',
          ),
        );
        expect(readmePresent,).toBe(false,);
        expect(context.path,).toContain(join('node_modules', '.monochromatic', 'vm-builder-image', 'vm-builder-image-',),);
      },
    },),
    it({
      name: 'removes the staged context when its disposable ends',
      fn: async () => {
        await using repo = await makeRepository();
        /**
         Path of the staged context after its scope ends.
         */
        let contextPath = '';
        {
          await using context = await createDevVmImageContext({ repoRoot: repo.path, },);
          contextPath = context.path;
        }
        /**
         Whether the staged context still exists.
         */
        const present = await exists(contextPath,);
        expect(present,).toBe(false,);
      },
    },),
    it({
      name: 'passes the staged context, not the monorepo root, to podman build',
      fn: async () => {
        const args = devVmImageBuildArguments({
          packageDirectory: '/p',
          contextDirectory: '/staged-context',
        },);
        expect(args,).toEqual(imageBuildArguments({
          imageTag: 'localhost/monochromatic-dev:latest',
          containerfile: '/p/Containerfile',
          ignorefile: '/p/.containerignore',
          contextDirectory: '/staged-context',
        },),);
        expect(args.at(-1,),).toBe('/staged-context',);
        expect(args,).toContain('/p/Containerfile',);
        expect(args,).toContain('/p/.containerignore',);
      },
    },),
  ],
},);
