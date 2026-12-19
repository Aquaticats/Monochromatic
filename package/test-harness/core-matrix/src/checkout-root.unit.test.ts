/**
 The container bind-mount source is the checkout the matrix runs in: a linked worktree names itself, not the
 main checkout whose marker files stand above it on disk.
 */

import {
  mkdir,
  mkdtemp,
  realpath,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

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
import spawn from 'nano-spawn';

import { matrixCheckoutRoot, } from '../dist/final/node/index.mjs';

/**
 Disposable directory whose removal takes everything beneath it.
 */
type DisposableDirectory = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a disposable directory under the scratch root.

 @param prefix - directory name prefix

 @returns disposable directory

 @example
 ```ts
 await using directory = await makeDisposableDirectory('matrix-root-');
 ```
 */
async function makeDisposableDirectory(prefix: string,): Promise<DisposableDirectory> {
  /**
   Directory path returned by `mkdtemp`.
   */
  const path = await mkdtemp(join(scratchRoot(), prefix,),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        { force: true, recursive: true, },
      );
    },
  };
}

/**
 Runs Git in a fixture repository with no user or system configuration.

 @param args - Git arguments, starting with `-C` and the repository path

 @example
 ```ts
 await runFixtureGit(['-C', repo, 'init', '--initial-branch=main']);
 ```
 */
async function runFixtureGit(args: readonly string[],): Promise<void> {
  await spawn(
    standingGitProgram,
    [...args,],
    { env: fixtureGitEnvironment(), },
  );
}

await describe({
  name: matrixCheckoutRoot.name,
  children: [
    it({
      name: 'names the linked worktree the lookup runs in rather than the main checkout above it',
      fn: async () => {
        await using fixture = await makeDisposableDirectory('matrix-checkout-root-',);
        /**
         Main checkout that holds marker files the linked worktree does not track.
         */
        const mainCheckout = join(fixture.path, 'main',);
        /**
         Linked worktree nested below the main checkout, like the worktrees this repository creates.
         */
        const linkedWorktree = join(mainCheckout, '.claude', 'worktrees', 'linked',);
        await mkdir(join(mainCheckout, '.claude', 'worktrees',), { recursive: true, },);
        await runFixtureGit(['-C', mainCheckout, 'init', '--initial-branch=main',],);
        await writeFile(join(mainCheckout, 'mise.toml',), '[monorepo]\n',);
        await writeFile(join(mainCheckout, 'pnpm-workspace.yaml',), 'packages:\n  - package/*\n',);
        await runFixtureGit([
          '-C',
          mainCheckout,
          '-c',
          'user.name=fixture',
          '-c',
          'user.email=fixture@example.invalid',
          '-c',
          'commit.gpgsign=false',
          'commit',
          '--allow-empty',
          '--message=initial',
        ],);
        await runFixtureGit(['-C', mainCheckout, 'worktree', 'add', '--detach', linkedWorktree, 'HEAD',],);
        /**
         Built module path the child loads.
         */
        const artifactUrl = new URL('../dist/final/node/index.mjs', import.meta.url,).href;
        /**
         Child process run with its working directory inside the linked worktree.
         */
        const lookup = await spawn(
          process.execPath,
          [
            '--input-type=module',
            '--eval',
            `const { matrixCheckoutRoot } = await import(${JSON.stringify(artifactUrl,)}); process.stdout.write(await matrixCheckoutRoot());`,
          ],
          {
            cwd: linkedWorktree,
            env: fixtureGitEnvironment(),
          },
        );
        const foundRoot = await realpath(lookup.stdout.trim(),);
        const expectedRoot = await realpath(linkedWorktree,);
        expect(foundRoot,).toBe(expectedRoot,);
      },
    },),
  ],
},);
