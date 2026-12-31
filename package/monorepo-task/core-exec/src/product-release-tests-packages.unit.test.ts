/**
 Exercises the step program that names a released product's Rust crates, `product-release-tests-packages.ts`, as the
 composite action runs it: over throwaway Git repositories whose manifests and `BUILD` files are real commits.

 The program runs through `github-actions-step-fixture.ts` and no module of the program is imported here.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { text as readText, } from 'node:stream/consumers';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  createStepFixture,
  type StepFixture,
} from './github-actions-step-fixture.ts';
import { runStepProgram, } from './recording-stand-in-programs-fixture.ts';

/**
 The step program under test.
 */
const PROGRAM = 'product-release-tests-packages.ts';

/**
 A crate's test target, as a `BUILD` file declares it.
 */
const CRATE_TEST = 'run_shell_command(\n    name="test",\n    command="cargo nextest run",\n)\n';

/**
 One crate's files: its test target and a manifest with `path =` entries.

 @param options - the crate folder and its relative path entries

 @returns the files by path

 @example
 ```ts
 crate({ folder: 'package/a/core-rust', paths: [] });
 ```
 */
function crate({
  folder,
  paths,
}: {
  readonly folder: string;
  readonly paths: readonly string[];
},): Readonly<Record<string, string>> {
  /**
   The manifest's dependency entries.
   */
  const entries = paths.map(function entry(
    path: string,
    index: number,
  ): string {
    return `dependency-${String(index,)} = { path = "${path}" }\n`;
  },)
    .join('',);
  return {
    [`${folder}/BUILD`]: CRATE_TEST,
    [`${folder}/Cargo.toml`]: `[package]\nname = "stand-in"\n\n[dependencies]\n${entries}`,
  };
}

/**
 The files of the released commit: both products, the crates they reach, and one crate neither reaches.
 */
const RELEASED_FILES: Readonly<Record<string, string>> = {
  'BUILD': '',
  ...crate({
    folder: 'package/browser-selector/desktop-app',
    paths: ['../shared-by-client-and-server', '../../debounced-folder-watch/core-rust',],
  },),
  ...crate({
    folder: 'package/browser-selector/shared-by-client-and-server',
    paths: [],
  },),
  ...crate({
    folder: 'package/debounced-folder-watch/core-rust',
    paths: [],
  },),
  ...crate({
    folder: 'package/ide/app',
    paths: ['../helper',],
  },),
  ...crate({
    folder: 'package/ide/helper',
    paths: [],
  },),
  ...crate({
    folder: 'package/music-player/desktop-app',
    paths: ['../../shared/core-rust',],
  },),
  'package/music-player/android-app/rust/Cargo.toml': '[package]\nname = "android"\n\n[dependencies]\nsearch-core = { path = "../../search-core" }\n',
  ...crate({
    folder: 'package/music-player/search-core',
    paths: [],
  },),
  ...crate({
    folder: 'package/shared/core-rust',
    paths: [],
  },),
  ...crate({
    folder: 'package/other/core-rust',
    paths: [],
  },),
};

/**
 Runs one Git command in a folder and answers what it wrote.

 @param args - its arguments

 @param cwd - the folder

 @returns standard output without its end of line

 @throws Error when Git fails

 @example
 ```ts
 await git({ args: ['status'], cwd: '/repo' });
 ```
 */
async function git({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<string> {
  /**
   The running program.
   */
  const child = spawn(
    standingGitProgram,
    [
      '-c',
      'user.name=stand-in',
      '-c',
      'user.email=stand-in@example.invalid',
      ...args,
    ],
    {
      cwd,
      env: fixtureGitEnvironment(),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  const [stdout, stderr, ended,] = await Promise.all([
    readText(child.stdout,),
    readText(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  if (Number(ended[0],) !== 0)
    throw new Error(`git ${args.join(' ',)} failed: ${stderr}`,);
  return stdout.trim();
}

/**
 Makes the fixture's checkout a Git repository holding one commit of the given files.

 @param fixture - the disposable runner

 @param files - the files by path

 @example
 ```ts
 await commit({ fixture, files: RELEASED_FILES });
 ```
 */
async function commit({
  fixture,
  files,
}: {
  readonly fixture: StepFixture;
  readonly files: Readonly<Record<string, string>>;
},): Promise<void> {
  await git({
    args: ['init', '--quiet',],
    cwd: fixture.checkout,
  },);
  await Promise.all(Object.entries(files,)
    .map(async function written([path, text,]: readonly [
      string,
      string
    ],): Promise<void> {
      await mkdir(
        join(
          fixture.checkout,
          dirname(path,),
        ),
        { recursive: true, },
      );
      await writeFile(
        join(
          fixture.checkout,
          path,
        ),
        text,
      );
    },),);
  await git({
    args: [
      'add',
      '--',
      ...Object.keys(files,),
    ],
    cwd: fixture.checkout,
  },);
  await git({
    args: [
      'commit',
      '--quiet',
      '--message=stand-in',
    ],
    cwd: fixture.checkout,
  },);
}

/**
 Runs the step program for one product over the fixture.

 @param fixture - the disposable runner

 @param product - the `RELEASED_PRODUCT` value

 @returns what the step left

 @example
 ```ts
 const run = await runPackages({ fixture, product: 'ide' });
 ```
 */
async function runPackages({
  fixture,
  product,
}: {
  readonly fixture: StepFixture;
  readonly product: string;
}) {
  return await runStepProgram({
    fixture,
    program: PROGRAM,
    env: { RELEASED_PRODUCT: product, },
  },);
}

await describe({
  name: PROGRAM,
  children: [
    it({
      name: 'names the IDE\'s crates and every crate they reach, sorted, as the packages output',
      fn: async function ideCrates() {
        await using fixture = await createStepFixture();
        await commit({ fixture, files: RELEASED_FILES, },);
        const run = await runPackages({ fixture, product: 'ide', },);
        expect(run.status,).toBe(0,);
        expect(run.githubOutput,).toBe('packages=package/ide/app package/ide/helper\n',);
        expect(run.stdout,).toContain('package/ide/app package/ide/helper',);
      },
    },),
    it({
      name: 'names the Browser Selector\'s crates and every crate they reach, sorted, as the packages output',
      fn: async function browserSelectorCrates() {
        await using fixture = await createStepFixture();
        await commit({ fixture, files: RELEASED_FILES, },);
        const run = await runPackages({ fixture, product: 'browser-selector', },);
        expect(run.status,).toBe(0,);
        expect(run.githubOutput,).toBe('packages=package/browser-selector/desktop-app package/browser-selector/shared-by-client-and-server package/debounced-folder-watch/core-rust\n',);
        expect(run.stdout,).toContain('package/browser-selector/desktop-app package/browser-selector/shared-by-client-and-server package/debounced-folder-watch/core-rust',);
      },
    },),
    it({
      name: 'names the music player\'s crates and every crate they reach, sorted, as the packages output',
      fn: async function playerCrates() {
        await using fixture = await createStepFixture();
        await commit({ fixture, files: RELEASED_FILES, },);
        const run = await runPackages({ fixture, product: 'music-player', },);
        expect(run.status,).toBe(0,);
        expect(run.githubOutput,).toBe('packages=package/music-player/desktop-app package/music-player/search-core package/shared/core-rust\n',);
      },
    },),
    it({
      name: 'refuses a crate whose tests another check has, naming the crate and the file that must ask that check',
      fn: async function leftOut() {
        await using fixture = await createStepFixture();
        await commit({
          fixture,
          files: {
            'BUILD': '',
            ...crate({
              folder: 'package/ide/app',
              paths: ['../../windows-firewall/windows-access-rust',],
            },),
            ...crate({
              folder: 'package/windows-firewall/windows-access-rust',
              paths: [],
            },),
          },
        },);
        const run = await runPackages({ fixture, product: 'ide', },);
        expect(run.status,).toBe(1,);
        expect(run.githubOutput,).toBe('',);
        expect(run.stderr,).toContain('package/windows-firewall/windows-access-rust',);
        expect(run.stderr,).toContain('leaves to another check',);
        expect(run.stderr,).toContain('product-release-tested-crates.ts',);
      },
    },),
    it({
      name: 'refuses when the Rust tests check tests no crate of the product',
      fn: async function noCrate() {
        await using fixture = await createStepFixture();
        await commit({
          fixture,
          files: {
            'package/ide/app/Cargo.toml': '[package]\nname = "stand-in"\n',
          },
        },);
        const run = await runPackages({ fixture, product: 'ide', },);
        expect(run.status,).toBe(1,);
        expect(run.githubOutput,).toBe('',);
        expect(run.stderr,).toContain('tests no crate of the IDE',);
        expect(run.stderr,).toContain('product-release-products.data.ts',);
      },
    },),
    it({
      name: 'refuses an unknown product, naming the file that lists them',
      fn: async function unknownProduct() {
        await using fixture = await createStepFixture();
        const run = await runPackages({ fixture, product: 'no-such-product', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('RELEASED_PRODUCT is no-such-product',);
        expect(run.stderr,).toContain('product-release-products.data.ts',);
      },
    },),
    it({
      name: 'refuses a checkout that holds no commit, naming the checkout step to check',
      fn: async function noCommit() {
        await using fixture = await createStepFixture();
        const run = await runPackages({ fixture, product: 'ide', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('HEAD is not a commit in this checkout',);
      },
    },),
  ],
},);
