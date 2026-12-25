/**
 The program every sandboxed step runs first, which links the step's dependencies from the checkout's own pnpm install.

 A sandbox holds no path back to its checkout.
 The program finds it through the working folder of the processes that led to it, which was looked at with a throwaway
 Pants 2.34.0 project on 2026-12-25: a sandboxed process's parent was `pantsd` working in the build root, and without
 the daemon it was Pants working in the folder the command was typed in.
 The tests here start the program through a stand-in that works in a made-up checkout in the same way.

 What it opens is counted and never timed, so the counting tests need Linux and `strace`.

 @module
 */

import {
  describe,
  type DiskWork,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  countDiskWork,
} from '@monochromatic-dev/test-harness-core/ts/count-disk-work-of-a-run.ts';
import {
  readdir,
  readFile,
  readlink,
  realpath,
  rm,
  stat,
} from 'node:fs/promises';
import {
  dirname,
  join,
  matchesGlob,
} from 'node:path';
import {
  pathToFileURL,
} from 'node:url';

import {
  checkoutFixture,
  type Fixture,
  linkAt,
  runThroughStandIn,
  SETUP_PROGRAM,
  STAND_IN_FOR_PANTS,
  writeAt,
} from './a-checkout-its-store-and-a-sandbox-fixture.ts';
import {
  lockfileText,
} from './a-made-up-pnpm-lockfile-fixture.ts';

/**
 The one root dependency most tests ask for.
 */
const ROOT_IMPORTERS = { '.': { pkg: '1.0.0', }, };

/**
 Its lockfile entry.
 */
const ROOT_LOCKED = [{ key: 'pkg@1.0.0', },];

/**
 Longest one test that starts several programs may take on a loaded computer.
 */
const TEST_TIMEOUT_MS = 300_000;

/**
 Entries of one package in the store that stand for the many a real store holds.
 */
const MANY_ENTRIES = 30;

/**
 Makes a fixture whose root importer links one store folder of `pkg`.

 @param fixture - folders of the test

 @returns that folder
 */
async function installOnePackage(fixture: Fixture,): Promise<string> {
  /**
   The store folder the checkout links.
   */
  const folder = await fixture.storeEntry({
    name: 'pkg',
    version: '1.0.0',
    hash: 'used',
  },);
  await Promise.all([
    linkAt({
      path: join(
        fixture.checkout,
        'node_modules/pkg',
      ),
      to: folder,
    },),
    fixture.describeInstall({
      importers: ROOT_IMPORTERS,
      locked: ROOT_LOCKED,
    },),
  ],);
  return folder;
}

/**
 The folder a link of the sandbox leads to.

 @param fixture - folders of the test

 @param link - link below the sandbox

 @returns the folder
 */
async function linkedInSandbox({
  fixture,
  link,
}: {
  readonly fixture: Fixture;
  readonly link: string;
},): Promise<string> {
  return await realpath(join(
    fixture.sandbox,
    link,
  ),);
}

/**
 Arguments that run the setup and then one line of JavaScript, as a step wraps its command.

 @param script - what the step runs

 @returns the arguments
 */
function wrapped(script: string,): readonly string[] {
  return [
    SETUP_PROGRAM,
    '--',
    'node',
    '-e',
    script,
  ];
}

/**
 The one line the setup writes about packages it did not link.

 @param fixture - folders of the test

 @param packages - what the line names

 @returns the line with its end
 */
function lineAbout({
  fixture,
  packages,
}: {
  readonly fixture: Fixture;
  readonly packages: string;
},): string {
  return `sandbox setup: not linked, because the install of ${fixture.checkout} does not have them as pnpm-lock.yaml names them: ${packages}; run pnpm install in ${fixture.checkout}\n`;
}

/**
 Adds to the root importer two dependencies the install knows nothing of, one under an alias, as after a merge that
 brings packages.

 @param fixture - folders of the test, its package `pkg` installed
 */
async function describeNewOnes(fixture: Fixture,): Promise<void> {
  await writeAt({
    path: join(
      fixture.home,
      '.local/share/pnpm/store/v11/links/@/pkg/1.0.0/used/node_modules/pkg/index.js',
    ),
    text: '',
  },);
  await fixture.describeInstall({
    importers: { '.': {
      alias: '@made-up/real@1.0.0',
      'new-one': '2.0.0',
      pkg: '1.0.0',
    }, },
    locked: [
      { key: '@made-up/real@1.0.0', },
      { key: 'new-one@2.0.0', },
      ...ROOT_LOCKED,
    ],
    installed: lockfileText({
      importers: ROOT_IMPORTERS,
      locked: ROOT_LOCKED,
    },),
  },);
}

/**
 Names linked at the root of the sandbox.

 @param fixture - folders of the test

 @returns them, sorted
 */
async function namesLinked(fixture: Fixture,): Promise<readonly string[]> {
  return (await readdir(join(
    fixture.sandbox,
    'node_modules',
  ),))
    .filter(function isPackage(name,): boolean {
      return name !== '.bin';
    },)
    .toSorted();
}

/**
 Adds up each kind of work over every counted path.

 @param work - what a run did

 @returns the sums by kind
 */
function totalsOf(work: DiskWork,): Readonly<Record<string, number>> {
  /**
   Sums so far.
   */
  const totals: Record<string, number> = {};
  for (const counts of work.paths
    .values()) {
    for (const [kind, amount,] of Object.entries(counts,))
      totals[kind] = (totals[kind] ?? 0) + (amount as number);
  }
  return totals;
}

/**
 Counts one setup over a store that holds the given number of folders of one package, the checkout linking one.

 @param entries - folders of the package in the store

 @returns the work by kind, and how often the linked folder's manifest was opened
 */
async function countedSetup(entries: number,): Promise<{
  readonly totals: Readonly<Record<string, number>>;
  readonly usedOpens: number;
}> {
  /**
   Folders of this run.
   */
  await using fixture = await checkoutFixture();
  /**
   Names of one length, so that no count differs by the length of a path.
   */
  const hashes = Array.from(
    { length: entries, },
    function hashOf(_entry, at,): string {
      return `entry-${String(at,)
        .padStart(
          String(MANY_ENTRIES,)
            .length,
          '0',
        )}`;
    },
  );
  /**
   Every store folder.
   */
  const folders = await Promise.all(hashes.map(async function makeEntry(hash,): Promise<string> {
    return await fixture.storeEntry({
      name: 'pkg',
      version: '1.0.0',
      hash,
    },);
  },),);
  /**
   The one the checkout's install links: the last in sort order.
   */
  const used = folders.at(-1,) ?? '';
  await Promise.all([
    linkAt({
      path: join(
        fixture.checkout,
        'node_modules/pkg',
      ),
      to: used,
    },),
    fixture.describeInstall({
      importers: ROOT_IMPORTERS,
      locked: ROOT_LOCKED,
    },),
  ],);
  /**
   What the run did to the store, the checkout and the sandbox.
   */
  const run = await countDiskWork({
    command: process.execPath,
    args: [
      '-e',
      STAND_IN_FOR_PANTS,
      fixture.sandbox,
      SETUP_PROGRAM,
    ],
    env: {
      PATH: process.env
        .PATH
        ?? '',
      HOME: fixture.home,
    },
    cwd: fixture.checkout,
    folders: [
      fixture.home,
      fixture.checkout,
      fixture.sandbox,
    ],
  },);
  return {
    totals: totalsOf(run,),
    usedOpens: run.paths
      .get(await realpath(join(
        used,
        'package.json',
      ),),)
      ?.opens
      ?? 0,
  };
}

/**
 The repository this package is in.
 */
const REPOSITORY = join(
  import.meta.dirname,
  '../../../..',
);

/**
 The files the packages of the lockfile load out of the checkout: what each folder a locked package links into ships,
 and its manifest.

 @returns the files, from the repository root
 */
async function filesLoadedOutOfTheCheckout(): Promise<readonly string[]> {
  /**
   The lockfile's lines from its `snapshots` table on.
   */
  const lines = (await readFile(
    join(
      REPOSITORY,
      'pnpm-lock.yaml',
    ),
    'utf8',
  ))
    .split('\nsnapshots:\n',)
    .at(-1,)
    ?.split('\n',)
    ?? [];
  /**
   Folders a locked package links into.
   */
  const folders = new Set(lines
    .filter(function isLink(line,): boolean {
      return line.includes(': link:',);
    },)
    .map(function folderOf(line,): string {
      return line.slice(line.indexOf(': link:',) + ': link:'.length,);
    },),);
  /**
   What each folder ships.
   */
  const shipped = await Promise.all([...folders,].map(async function filesOf(folder,): Promise<readonly string[]> {
    /**
     The linked package's manifest.
     */
    const { files, } = JSON.parse(await readFile(
      join(
        REPOSITORY,
        folder,
        'package.json',
      ),
      'utf8',
    ),) as { readonly files: readonly string[]; };
    /**
     Each shipped entry, a folder as the files under it.
     */
    const entries = await Promise.all(files
      .filter(function isLoaded(entry,): boolean {
        return entry !== 'LICENSES';
      },)
      .map(async function expanded(entry,): Promise<readonly string[]> {
        /**
         The entry on disk.
         */
        const path = join(
          REPOSITORY,
          folder,
          entry,
        );
        return (await stat(path,)).isDirectory()
          ? (await readdir(path,)).map(function below(name,): string {
            return join(
              folder,
              entry,
              name,
            );
          },)
          : [join(
            folder,
            entry,
          ),];
      },),);
    return [
      join(
        folder,
        'package.json',
      ),
      ...entries.flat(),
    ];
  },),);
  return shipped.flat();
}

/**
 The patterns the root `BUILD` file lists for one of its `files` targets.

 @param name - target name

 @returns its patterns
 */
async function rootPatternsOf(name: string,): Promise<readonly string[]> {
  /**
   What follows the target's name, to the end of the target.
   */
  const target = (await readFile(
    join(
      REPOSITORY,
      'BUILD',
    ),
    'utf8',
  ))
    .split(`name="${name}",`,)
    .at(1,)
    ?.split('\n)',)
    .at(0,)
    ?? '';
  return target.split('"',)
    .filter(function isQuoted(_part, at,): boolean {
      return (at % 2) === 1;
    },);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'what a sandboxed step is cached by',
      children: [
        it({
          name: 'holds every file the packages of the lockfile load out of the checkout',
          fn: async () => {
            /**
             The files, and the patterns of what every sandboxed step is given.
             */
            const [loaded, patterns,] = await Promise.all([
              filesLoadedOutOfTheCheckout(),
              rootPatternsOf('sandbox_root_inputs',),
            ],);
            expect(loaded.length,).toBeGreaterThan(0,);
            expect(loaded.filter(function isMissed(path,): boolean {
              return !patterns.some(function holds(pattern,): boolean {
                return matchesGlob(
                  path,
                  pattern,
                );
              },);
            },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'the folder a store dependency is linked to',
      children: [
        it({
          name: 'is the one the checkout links, although one that sorts before it leads into a folder that is there',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            /**
             A shim folder of another checkout, and one of this checkout.
             */
            const shims = [
              join(
                dirname(fixture.checkout,),
                'another-checkout/package/pnpm-override/shim',
              ),
              join(
                fixture.checkout,
                'package/pnpm-override/shim',
              ),
            ];
            /**
             One store folder for each, the other checkout's first in sort order.
             */
            const [others, own,] = await Promise.all(shims.map(async function entryFor(shim, at,): Promise<string> {
              await writeAt({
                path: join(
                  shim,
                  'package.json',
                ),
                text: '{}',
              },);
              /**
               The store folder leading to that shim.
               */
              const folder = await fixture.storeEntry({
                name: 'pkg',
                version: '1.0.0',
                hash: at === 0 ? 'aaaa' : 'zzzz',
              },);
              await linkAt({
                path: join(
                  dirname(folder,),
                  'shim',
                ),
                to: shim,
              },);
              return folder;
            },),);
            await Promise.all([
              linkAt({
                path: join(
                  fixture.checkout,
                  'node_modules/pkg',
                ),
                to: own ?? '',
              },),
              fixture.describeInstall({
                importers: ROOT_IMPORTERS,
                locked: [{
                  key: 'pkg@1.0.0',
                  dependencies: { shim: 'link:package/pnpm-override/shim', },
                },],
              },),
            ],);
            expect(await runThroughStandIn({ fixture, },),).toStrictEqual({
              succeeded: true,
              errorText: '',
            },);
            expect(await linkedInSandbox({
              fixture,
              link: 'node_modules/pkg',
            },),).toBe(await realpath(own ?? '',),);
            expect(own,).not.toBe(others,);
          },
        },),
        it({
          name: 'is the one the root links when pnpm left the importer without a link for the same version',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            /**
             The folder the root links.
             */
            const folder = await installOnePackage(fixture,);
            await fixture.describeInstall({
              importers: {
                ...ROOT_IMPORTERS,
                'package/a': { pkg: '1.0.0', },
              },
              locked: ROOT_LOCKED,
            },);
            expect((await runThroughStandIn({ fixture, },)).succeeded,).toBe(true,);
            expect(await linkedInSandbox({
              fixture,
              link: 'package/a/node_modules/pkg',
            },),).toBe(await realpath(folder,),);
          },
        },),
        it({
          name: 'follows an alias and links the commands of the package, although the lockfiles differ elsewhere',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            /**
             The folder of the package the alias names.
             */
            const folder = await fixture.storeEntry({
              name: '@made-up/real',
              version: '1.0.0',
              hash: 'used',
              manifest: { bin: { 'made-up-command': 'run.js', }, },
            },);
            await writeAt({
              path: join(
                folder,
                'run.js',
              ),
              text: '',
            },);
            /**
             The install's lockfile, which holds one package more.
             */
            const importers = { '.': { alias: '@made-up/real@1.0.0', }, };
            await Promise.all([
              linkAt({
                path: join(
                  fixture.checkout,
                  'node_modules/alias',
                ),
                to: folder,
              },),
              fixture.describeInstall({
                importers,
                locked: [{ key: '@made-up/real@1.0.0', },],
                installed: lockfileText({
                  importers,
                  locked: [
                    { key: '@made-up/real@1.0.0', },
                    { key: 'elsewhere@1.0.0', },
                  ],
                },),
              },),
            ],);
            expect(await runThroughStandIn({ fixture, },),).toStrictEqual({
              succeeded: true,
              errorText: '',
            },);
            expect(await linkedInSandbox({
              fixture,
              link: 'node_modules/alias',
            },),).toBe(await realpath(folder,),);
            /**
             The command's link.
             */
            const command = join(
              fixture.sandbox,
              'node_modules/.bin/made-up-command',
            );
            expect(await readlink(command,),).toBe('../alias/run.js',);
          },
        },),
      ],
    },),
    describe({
      name: 'finding the checkout',
      children: [
        it({
          name: 'finds it from a folder below its root, where a Pants without its daemon may work',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            await installOnePackage(fixture,);
            await writeAt({
              path: join(
                fixture.checkout,
                'package/a/package.json',
              ),
              text: '{}',
            },);
            expect(await runThroughStandIn({
              fixture,
              startIn: 'package/a',
            },),).toStrictEqual({
              succeeded: true,
              errorText: '',
            },);
          },
        },),
        it({
          name: 'passes over a process that works in the sandbox, which has a pants.toml of its own',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            await installOnePackage(fixture,);
            expect(await runThroughStandIn({
              fixture,
              nodeArguments: [
                '-e',
                STAND_IN_FOR_PANTS,
                fixture.sandbox,
                SETUP_PROGRAM,
              ],
            },),).toStrictEqual({
              succeeded: true,
              errorText: '',
            },);
          },
        },),
        it({
          name: 'refuses when no process up to the first works in a build root, or /proc does not answer',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            /**
             The module of the program, which also runs from source.
             */
            const moduleUrl = pathToFileURL(join(
              import.meta.dirname,
              'find-the-checkout-a-sandbox-was-made-from.ts',
            ),)
              .href;
            /**
             Asks for the checkout, starting at the first process and at one that cannot exist.
             */
            const asked = await Promise.all([
              1,
              Number.MAX_SAFE_INTEGER,
            ].map(async function askFrom(startProcess,) {
              return await runThroughStandIn({
                fixture,
                nodeArguments: [
                  '--input-type=module',
                  '-e',
                  `const { checkoutOfSandbox } = await import(${JSON.stringify(moduleUrl,)});`
                    + `checkoutOfSandbox({ sandboxRoot: process.cwd(), startProcess: ${String(startProcess,)} });`,
                ],
              },);
            },),);
            expect(asked.map(function succeeded(run,) {
              return run.succeeded;
            },),).toStrictEqual([
              false,
              false,
            ],);
            expect(asked[0]?.errorText,).toContain('could not tell which checkout',);
            expect(asked[0]?.errorText,).toContain('start the step with pants from inside the checkout, on Linux',);
            expect(asked[1]?.errorText,).toContain('could not tell which checkout',);
            expect(asked[1]?.errorText,).toContain('a system without /proc, such as macOS or Windows',);
          },
        },),
      ],
    },),
    describe({
      name: 'a package the install does not have as the lockfile names it',
      children: [
        it({
          name: 'is left out and named on one line, and a step that does not load it runs',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            await installOnePackage(fixture,);
            await describeNewOnes(fixture,);
            expect(await runThroughStandIn({
              fixture,
              nodeArguments: wrapped('require("pkg")',),
            },),).toStrictEqual({
              succeeded: true,
              errorText: lineAbout({
                fixture,
                packages: '@made-up/real@1.0.0, new-one@2.0.0',
              },),
            },);
            expect(await namesLinked(fixture,),).toStrictEqual(['pkg',],);
          },
        },),
        it({
          name: 'fails a step that loads it, with that line in the output',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            await installOnePackage(fixture,);
            await describeNewOnes(fixture,);
            /**
             What the failed step wrote.
             */
            const run = await runThroughStandIn({
              fixture,
              nodeArguments: wrapped('require("new-one")',),
            },);
            expect(run.succeeded,).toBe(false,);
            expect(run.errorText,).toContain(lineAbout({
              fixture,
              packages: '@made-up/real@1.0.0, new-one@2.0.0',
            },),);
            expect(run.errorText,).toContain("Cannot find module 'new-one'",);
          },
        },),
        ...[
          {
            name: 'is left out when the install gave the importer another version, which is never linked instead',
            wanted: ROOT_LOCKED,
            installed: ROOT_LOCKED,
            importers: { '.': { pkg: '0.9.0', }, },
          },
          {
            name: 'is left out when a package it depends on differs',
            wanted: [
              {
                key: 'pkg@1.0.0',
                dependencies: { dep: '2.0.0', },
              },
              { key: 'dep@2.0.0', },
            ],
            installed: [
              {
                key: 'pkg@1.0.0',
                dependencies: { dep: '2.0.0', },
              },
              {
                key: 'dep@2.0.0',
                integrity: 'sha512-another',
              },
            ],
            importers: ROOT_IMPORTERS,
          },
          {
            name: 'is left out when the integrity of the package differs',
            wanted: ROOT_LOCKED,
            installed: [{
              key: 'pkg@1.0.0',
              integrity: 'sha512-another',
            },],
            importers: ROOT_IMPORTERS,
          },
        ].map(function leftOutCase({
          name,
          wanted,
          installed,
          importers,
        },) {
          return it({
            name,
            timeout: TEST_TIMEOUT_MS,
            fn: async () => {
              await using fixture = await checkoutFixture();
              await installOnePackage(fixture,);
              await fixture.describeInstall({
                importers: ROOT_IMPORTERS,
                locked: wanted,
                installed: lockfileText({
                  importers,
                  locked: installed,
                },),
              },);
              expect(await runThroughStandIn({ fixture, },),).toStrictEqual({
                succeeded: true,
                errorText: lineAbout({
                  fixture,
                  packages: 'pkg@1.0.0',
                },),
              },);
              expect(await namesLinked(fixture,),).toStrictEqual([],);
            },
          },);
        },),
        it({
          name: 'is left out when its link is missing although the lockfiles are the same',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            await installOnePackage(fixture,);
            await rm(join(
              fixture.checkout,
              'node_modules/pkg',
            ),);
            expect(await runThroughStandIn({ fixture, },),).toStrictEqual({
              succeeded: true,
              errorText: lineAbout({
                fixture,
                packages: 'pkg@1.0.0',
              },),
            },);
          },
        },),
        it({
          name: 'is left out for each of two packages that share the part that differs',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            /**
             Both ask for the root.
             */
            const importers = { '.': {
              first: '1.0.0',
              second: '1.0.0',
            }, };
            /**
             Both reach `shared`, and only what `shared` depends on differs.
             */
            const locked = [
              {
                key: 'first@1.0.0',
                dependencies: { shared: '1.0.0', },
              },
              {
                key: 'second@1.0.0',
                dependencies: { shared: '1.0.0', },
              },
              {
                key: 'shared@1.0.0',
                dependencies: { deep: '1.0.0', },
              },
              { key: 'deep@1.0.0', },
            ];
            await Promise.all([
              ...[
                'first',
                'second',
              ].map(async function install(name,): Promise<void> {
                await linkAt({
                  path: join(
                    fixture.checkout,
                    'node_modules',
                    name,
                  ),
                  to: await fixture.storeEntry({
                    name,
                    version: '1.0.0',
                    hash: 'used',
                  },),
                },);
              },),
              fixture.describeInstall({
                importers,
                locked,
                installed: lockfileText({
                  importers,
                  locked: [
                    ...locked.slice(
                      0,
                      -1,
                    ),
                    {
                      key: 'deep@1.0.0',
                      integrity: 'sha512-another',
                    },
                  ],
                },),
              },),
            ],);
            expect(await runThroughStandIn({ fixture, },),).toStrictEqual({
              succeeded: true,
              errorText: lineAbout({
                fixture,
                packages: 'first@1.0.0, second@1.0.0',
              },),
            },);
          },
        },),
        it({
          name: 'is not found at another version in a folder above the importer',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            /**
             The version the root takes, which is installed.
             */
            const rootVersion = await installOnePackage(fixture,);
            await writeAt({
              path: join(
                rootVersion,
                'index.js',
              ),
              text: '',
            },);
            await fixture.describeInstall({
              importers: {
                ...ROOT_IMPORTERS,
                'package/a': { pkg: '2.0.0', },
              },
              locked: [
                ...ROOT_LOCKED,
                { key: 'pkg@2.0.0', },
              ],
            },);
            /**
             A step that loads the package as a file of the importer would.
             */
            const run = await runThroughStandIn({
              fixture,
              nodeArguments: wrapped('require("node:module").createRequire(process.cwd() + "/package/a/x.js")("pkg")',),
            },);
            expect(run.succeeded,).toBe(false,);
            expect(run.errorText,).toContain(`pkg@2.0.0 is not installed in ${fixture.checkout}; run pnpm install in ${fixture.checkout}`,);
          },
        },),
        it({
          name: 'stops no step for a cycle of dependencies that both lockfiles hold alike',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            await installOnePackage(fixture,);
            /**
             Two packages that depend on each other.
             */
            const cycle = [
              {
                key: 'pkg@1.0.0',
                dependencies: { dep: '2.0.0', },
              },
              {
                key: 'dep@2.0.0',
                dependencies: { pkg: '1.0.0', },
              },
            ];
            await fixture.describeInstall({
              importers: ROOT_IMPORTERS,
              locked: cycle,
              installed: lockfileText({
                importers: ROOT_IMPORTERS,
                locked: [
                  ...cycle,
                  { key: 'elsewhere@1.0.0', },
                ],
              },),
            },);
            expect(await runThroughStandIn({ fixture, },),).toStrictEqual({
              succeeded: true,
              errorText: '',
            },);
          },
        },),
        it({
          name: 'is every package when the checkout has no node_modules, which refuses the step',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            await installOnePackage(fixture,);
            await rm(
              join(
                fixture.checkout,
                'node_modules',
              ),
              { recursive: true, },
            );
            /**
             What the refused run wrote.
             */
            const run = await runThroughStandIn({ fixture, },);
            expect(run.succeeded,).toBe(false,);
            expect(run.errorText,).toContain(`${fixture.checkout} has no pnpm install, so no package can be linked`,);
            expect(run.errorText,).toContain(`run pnpm install in ${fixture.checkout}`,);
          },
        },),
      ],
    },),
    describe({
      name: 'disk work',
      children: [
        it({
          name: 'reads the manifest of a package once, however many importers ask for it',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            await using fixture = await checkoutFixture();
            /**
             The one store folder, linked at the root.
             */
            const folder = await installOnePackage(fixture,);
            await fixture.describeInstall({
              importers: {
                ...ROOT_IMPORTERS,
                'package/a': { pkg: '1.0.0', },
                'package/b': { pkg: '1.0.0', },
              },
              locked: ROOT_LOCKED,
            },);
            /**
             What the run did to the store.
             */
            const run = await countDiskWork({
              command: process.execPath,
              args: [
                '-e',
                STAND_IN_FOR_PANTS,
                fixture.sandbox,
                SETUP_PROGRAM,
              ],
              env: {
                PATH: process.env
                  .PATH
                  ?? '',
                HOME: fixture.home,
              },
              cwd: fixture.checkout,
              folders: [fixture.home,],
            },);
            /**
             The manifest as the kernel names it.
             */
            const manifest = await realpath(join(
              folder,
              'package.json',
            ),);
            expect(run.paths
              .get(manifest,)
              ?.opens,).toBe(1,);
          },
        },),
        it({
          name: 'is the same over a store with many folders of one package as over one with a single folder',
          timeout: TEST_TIMEOUT_MS,
          fn: async () => {
            /**
             Both runs.
             */
            const [single, many,] = await Promise.all([
              countedSetup(1,),
              countedSetup(MANY_ENTRIES,),
            ],);
            expect(single.usedOpens,).toBeGreaterThan(0,);
            expect(many,).toStrictEqual(single,);
          },
        },),
      ],
    },),
  ],
},);
