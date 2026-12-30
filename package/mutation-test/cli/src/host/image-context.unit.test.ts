/**
 Checks the runtime image build context is staged from the checkout without
 walking ignored trees or nested worktrees.

 The image is built from the staged folder rather than the repository root, so the
 staged copy must carry every source file `COPY . /baked` took and none of the
 ignored trees, including `.claude` where worktrees are mounted.
 */

import {
  access,
  mkdir,
  mkdtempDisposable,
  readFile,
  readlink,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import spawn from 'nano-spawn';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  createRuntimeImageContext,
  runtimeImageBuildArguments,
  stageRuntimeImageContext,
} from '../../dist/final/node/index.mjs';

/**
 The ignorefile the runtime image build applies, read from the package so a pattern
 removed there makes the staged-context check fail.
 */
const IGNOREFILE = await readFile(
  new URL(
    '../../runtime/containerignore',
    import.meta.url,
  ),
  'utf8',
);

/**
 Makes a throwaway checkout with source files and ignored trees, plus the image's
 runtime recipe files.

 @returns Disposable root of the fixture repository

 @example
 ```ts
 await using root = await makeCheckout();
 ```
 */
async function makeCheckout(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const root = await mkdtempDisposable(
    join(
      scratchRoot(),
      'mutation-image-source-',
    ),
  );
  await spawn(
    standingGitProgram,
    [
      '-C',
      root.path,
      'init',
      '--quiet',
    ],
    {
      cwd: root.path,
      env: fixtureGitEnvironment(),
    },
  );
  await mkdir(
    join(
      root.path,
      'package/mutation-test/cli/runtime',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root.path,
      'package/mutation-test/cli/runtime/containerignore',
    ),
    IGNOREFILE,
  );
  await writeFile(
    join(
      root.path,
      'package/mutation-test/cli/runtime/Containerfile',
    ),
    'FROM scratch\n',
  );
  await writeFile(
    join(
      root.path,
      'keep.txt',
    ),
    'kept\n',
  );
  await mkdir(
    join(
      root.path,
      'package/a',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root.path,
      'package/a/keep.ts',
    ),
    'export const kept = 1;\n',
  );
  await symlink(
    'keep.ts',
    join(
      root.path,
      'package/a/keep-link.ts',
    ),
  );
  await mkdir(
    join(
      root.path,
      '.claude/worktrees/stand/inner',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root.path,
      '.claude/worktrees/stand/inner/file.txt',
    ),
    'worktree\n',
  );
  await mkdir(
    join(
      root.path,
      'node_modules/dependency',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root.path,
      'node_modules/dependency/index.js',
    ),
    'ignored\n',
  );
  await mkdir(
    join(
      root.path,
      'dist',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root.path,
      'dist/out.js',
    ),
    'ignored\n',
  );
  await writeFile(
    join(
      root.path,
      '.env',
    ),
    'SECRET=1\n',
  );
  await writeFile(
    join(
      root.path,
      'doc.local.md',
    ),
    'local\n',
  );
  return root;
}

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

await describe({
  name: createRuntimeImageContext.name,
  children: [
    it({
      name: 'copies source files and leaves ignored trees and nested worktrees out of the context',
      fn: async () => {
        await using source = await makeCheckout();
        await using contexts = await mkdtempDisposable(
          join(
            scratchRoot(),
            'mutation-image-contexts-',
          ),
        );
        await using context = await createRuntimeImageContext({
          repoRoot: source.path,
          parentDirectory: contexts.path,
        },);
        /**
         Staged copy of the fixture source file.
         */
        const keepText = await readFile(
          join(
            context.path,
            'keep.txt',
          ),
          'utf8',
        );
        expect(keepText,).toBe('kept\n',);
        /**
         Staged copy of the nested source file.
         */
        const sourceText = await readFile(
          join(
            context.path,
            'package/a/keep.ts',
          ),
          'utf8',
        );
        expect(sourceText,).toBe('export const kept = 1;\n',);
        /**
         Staged copy of the Containerfile.
         */
        const containerfileText = await readFile(
          join(
            context.path,
            'package/mutation-test/cli/runtime/Containerfile',
          ),
          'utf8',
        );
        expect(containerfileText,).toBe('FROM scratch\n',);
        /**
         Staged symlink target.
         */
        const linkTarget = await readlink(
          join(
            context.path,
            'package/a/keep-link.ts',
          ),
        );
        expect(linkTarget,).toBe('keep.ts',);
        /**
         Paths that the ignorefile keeps out of the staged context.
         */
        const excludedPaths = [
          '.claude',
          'node_modules',
          'dist',
          '.env',
          'doc.local.md',
        ];
        /**
         Whether each excluded path exists in the staged context.
         */
        const presence = await Promise.all(excludedPaths.map(async function checkExcluded(relativePath: string,): Promise<boolean> {
          /**
           Absent path inside the staged context.
           */
          const excludedPath = join(
            context.path,
            relativePath,
          );
          return await exists(excludedPath,);
        },),);
        expect(presence,).toEqual([
          false,
          false,
          false,
          false,
          false,
        ],);
      },
    },),
    it({
      name: 'stages a sparse checkout without refusing tracked files it leaves out',
      fn: async () => {
        await using source = await makeCheckout();
        /**
         Tracked game file the sparse checkout leaves out of the working tree.
         */
        const gameIgnore = 'package/game/gold-inside-out/.gitignore';
        await mkdir(
          join(
            source.path,
            'package/game/gold-inside-out',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            source.path,
            gameIgnore,
          ),
          '/target/\n',
        );
        await spawn(
          standingGitProgram,
          [
            '-C',
            source.path,
            'add',
            gameIgnore,
          ],
          {
            cwd: source.path,
            env: fixtureGitEnvironment(),
          },
        );
        await spawn(
          standingGitProgram,
          [
            '-C',
            source.path,
            '-c',
            'user.name=Fixture',
            '-c',
            'user.email=fixture@example.com',
            'commit',
            '--quiet',
            '-m',
            'fixture',
            '--',
            gameIgnore,
          ],
          {
            cwd: source.path,
            env: fixtureGitEnvironment(),
          },
        );
        await spawn(
          standingGitProgram,
          [
            '-C',
            source.path,
            'sparse-checkout',
            'set',
            '--no-cone',
            '/*',
            '!/package/game/',
          ],
          {
            cwd: source.path,
            env: fixtureGitEnvironment(),
          },
        );
        expect(
          await exists(
            join(
              source.path,
              gameIgnore,
            ),
          ),
        ).toBe(false,);
        /**
         Disposable parent for the staged context.
         */
        await using contexts = await mkdtempDisposable(
          join(
            scratchRoot(),
            'mutation-image-sparse-contexts-',
          ),
        );
        await using context = await createRuntimeImageContext({
          repoRoot: source.path,
          parentDirectory: contexts.path,
        },);
        expect(
          await readFile(
            join(
              context.path,
              'keep.txt',
            ),
            'utf8',
          ),
        ).toBe('kept\n',);
        expect(
          await exists(
            join(
              context.path,
              'package/game',
            ),
          ),
        ).toBe(false,);
      },
    },),
    it({
      name: 'ignores a temporary file that vanishes before it is copied',
      fn: async () => {
        await using source = await makeCheckout();
        await writeFile(
          join(
            source.path,
            '.gitignore',
          ),
          '*.partial\n',
        );
        await writeFile(
          join(
            source.path,
            'job.partial',
          ),
          'temporary\n',
        );
        /**
         Disposable parent for the staged context.
         */
        await using contexts = await mkdtempDisposable(
          join(
            scratchRoot(),
            'mutation-image-vanished-temp-contexts-',
          ),
        );
        /**
         Context directory receiving the stage.
         */
        await using context = await mkdtempDisposable(
          join(
            contexts.path,
            'context-',
          ),
        );
        await stageRuntimeImageContext({
          repoRoot: source.path,
          contextDirectory: context.path,
          beforeCopy: async function removeTemporaryFile(): Promise<void> {
            await rm(
              join(
                source.path,
                'job.partial',
              ),
            );
          },
        },);
        /**
         Whether the vanished temporary file reached the context.
         */
        const temporaryPresent = await exists(
          join(
            context.path,
            'job.partial',
          ),
        );
        expect(temporaryPresent,).toBe(false,);
        /**
         Staged copy of a real source file.
         */
        const keepText = await readFile(
          join(
            context.path,
            'keep.txt',
          ),
          'utf8',
        );
        expect(keepText,).toBe('kept\n',);
      },
    },),
    it({
      name: 'fails when a repository source file vanishes before it is copied',
      fn: async () => {
        await using source = await makeCheckout();
        /**
         Disposable parent for the staged context.
         */
        await using contexts = await mkdtempDisposable(
          join(
            scratchRoot(),
            'mutation-image-vanished-source-contexts-',
          ),
        );
        /**
         Context directory receiving the stage.
         */
        await using context = await mkdtempDisposable(
          join(
            contexts.path,
            'context-',
          ),
        );
        let caught: unknown;
        try {
          await stageRuntimeImageContext({
            repoRoot: source.path,
            contextDirectory: context.path,
            beforeCopy: async function removeSourceFile(): Promise<void> {
              await rm(
                join(
                  source.path,
                  'package/a/keep.ts',
                ),
              );
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('package/a/keep.ts',);
        expect((caught as Error).message,).toContain('vanished',);
      },
    },),
    it({
      name: 'builds from the staged context with the recipe paths inside it',
      fn: async () => {
        const args = runtimeImageBuildArguments({
          contextDirectory: '/context',
          baseImage: 'docker.io/cachyos/cachyos-v4:latest',
          reference: 'localhost/mutation-test-runtime:fixture',
        },);
        expect(args[args.indexOf('--file',) + 1],).toBe('/context/package/mutation-test/cli/runtime/Containerfile',);
        expect(args[args.indexOf('--ignorefile',) + 1],).toBe('/context/package/mutation-test/cli/runtime/containerignore',);
        expect(args.at(-1,),).toBe('/context',);
      },
    },),
  ],
},);
