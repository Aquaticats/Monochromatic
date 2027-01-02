/**
 That a refresh rebuilds only the plugins whose inputs a commit changed, and every plugin when the lock or catalog moved.

 A plugin's bundle inlines its own folder and its transitive workspace dependencies, and reads the checkout's lock and workspace
 catalog, so a commit that touches another package rebuilds nothing while one that touches any of those rebuilds the plugin it
 belongs to.
 */

import {
  mkdir,
  mkdtempDisposable,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type PiPluginsRefresh,
  bringTheBuiltFilesOfThePiPluginsUpToDate,
  stampIn,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 The folder every fixture checkout is made under, which is this account's own scratch and not the system's temporary folder.
 */
const SCRATCH_ROOT = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The prefix of one fixture checkout's folder, so a reader of the scratch root knows what made it.
 */
const CHECKOUT_FOLDER_PREFIX = 'pi-plugin-changed-inputs-';

/**
 A commit the fixtures call the first one main stood at.
 */
const FIRST_HEAD = '1'.repeat(40,);

/**
 A commit the fixtures call the one a merge landed.
 */
const SECOND_HEAD = '2'.repeat(40,);

/**
 The plugin whose own folder and dependencies a case moves, named as the record and every line name it.
 */
const ALPHA_NAME = 'package/pi-plugin/alpha';

/**
 The plugin that shares only the lock and catalog with alpha, and owns no dependency a case moves.
 */
const BETA_NAME = 'package/pi-plugin/beta';

/**
 The workspace folder a package sits in, below the checkout.
 */
const PACKAGE_FOLDERS = {
  alpha: ALPHA_NAME,
  beta: BETA_NAME,
  alphaCore: 'package/alpha/core',
  alphaLeaf: 'package/alpha/leaf',
  configRolldown: 'package/config/rolldown',
  fromSource: 'package/pi-plugin/from-source',
} as const;

/**
 A package neither alpha nor beta depends on, whose change is what an unrelated commit touches.
 */
const UNRELATED_PATH = `${PACKAGE_FOLDERS.fromSource}/src/index.ts`;

//endregion Constants

//region The fixture

/**
 One fixture checkout holding two plugins and the workspace packages they do and do not depend on.
 */
type Fixture = {
  /**
   The checkout's own folder, which the refresh reads and writes.
   */
  readonly mainCheckout: string;

  /**
   The commit `git rev-parse HEAD` answers, which a case changes to stand for a merge.
   */
  head: string;

  /**
   The paths `git diff --name-only` answers, which a case changes to say what a commit touched.
   */
  changed: readonly string[];

  /**
   The lines `git status --porcelain` answers: files of the main checkout that no commit holds.
   */
  notCommitted: readonly string[];

  /**
   The folders the stand-in bundler was asked to build, in the order it was asked.
   */
  readonly builtFolders: string[];

  /**
   How many builds the stand-in bundler ran, which makes every build write different bytes from the one before it.
   */
  builds: number;
};

/**
 The manifest text of a plugin whose `pi.extensions` names a built file.

 @param name - the workspace package's name

 @param dependencies - the workspace dependencies the manifest declares, by field

 @returns the manifest text

 @example
 ```ts
 const text = manifestOfPlugin({ name: '@monochromatic-dev/pi-plugin-alpha', },);
 ```
 */
function manifestOfPlugin({
  name,
  dependencies = {},
  devDependencies = {},
}: {
  readonly name: string;
  readonly dependencies?: Readonly<Record<string, string>>;
  readonly devDependencies?: Readonly<Record<string, string>>;
},): string {
  return JSON.stringify({
    name,
    pi: { extensions: ['./dist/final/node/index.mjs',], },
    dependencies,
    devDependencies,
  },);
}

/**
 Writes one package manifest and a source file into a fixture checkout.

 @param folder - the package's folder below the checkout

 @param manifest - the manifest text

 @example
 ```ts
 await writePackage({ fixture, folder: 'package/alpha/core', manifest: '{}', },);
 ```
 */
async function writePackage({
  fixture,
  folder,
  manifest,
}: {
  readonly fixture: Fixture;
  readonly folder: string;
  readonly manifest: string;
},): Promise<void> {
  await mkdir(
    join(
      fixture.mainCheckout,
      folder,
      'src',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      fixture.mainCheckout,
      folder,
      'package.json',
    ),
    manifest,
    'utf8',
  );
  await writeFile(
    join(
      fixture.mainCheckout,
      folder,
      'src',
      'index.ts',
    ),
    'export const value = 1;\n',
    'utf8',
  );
}

/**
 Makes a fixture checkout holding two plugins, the workspace packages alpha depends on directly and through another package, a
 build configuration package alpha declares as a development dependency, and a package neither depends on.

 @returns the fixture, whose folder is removed when the test's scope ends

 @example
 ```ts
 await using fixture = await makeFixture();
 ```
 */
async function makeFixture(): Promise<Fixture & AsyncDisposable> {
  await mkdir(SCRATCH_ROOT, { recursive: true, },);
  /**
   The checkout this test reads and writes, made fresh so no earlier case's record or claim reaches it.
   */
  const checkout = await mkdtempDisposable(join(SCRATCH_ROOT, CHECKOUT_FOLDER_PREFIX,),);
  /**
   The fixture the package writers fill before its folder list is complete.
   */
  const fixture: Fixture = {
    mainCheckout: checkout.path,
    head: FIRST_HEAD,
    changed: [],
    notCommitted: [],
    builtFolders: [],
    builds: 0,
  };
  await writePackage({
    fixture,
    folder: PACKAGE_FOLDERS.alpha,
    manifest: manifestOfPlugin({
      name: '@monochromatic-dev/pi-plugin-alpha',
      dependencies: { '@monochromatic-dev/alpha-core': 'workspace:*', },
      devDependencies: { '@monochromatic-dev/config-rolldown': 'workspace:*', },
    },),
  },);
  await writePackage({
    fixture,
    folder: PACKAGE_FOLDERS.beta,
    manifest: manifestOfPlugin({ name: '@monochromatic-dev/pi-plugin-beta', },),
  },);
  await writePackage({
    fixture,
    folder: PACKAGE_FOLDERS.alphaCore,
    manifest: JSON.stringify({
      name: '@monochromatic-dev/alpha-core',
      dependencies: { '@monochromatic-dev/alpha-leaf': 'workspace:*', },
    },),
  },);
  await writePackage({
    fixture,
    folder: PACKAGE_FOLDERS.alphaLeaf,
    manifest: JSON.stringify({ name: '@monochromatic-dev/alpha-leaf', },),
  },);
  await writePackage({
    fixture,
    folder: PACKAGE_FOLDERS.configRolldown,
    manifest: JSON.stringify({ name: '@monochromatic-dev/config-rolldown', },),
  },);
  await writePackage({
    fixture,
    folder: PACKAGE_FOLDERS.fromSource,
    manifest: JSON.stringify({
      name: '@monochromatic-dev/pi-plugin-from-source',
      pi: { extensions: ['./src/index.ts',], },
    },),
  },);
  return {
    ...fixture,
    async [Symbol.asyncDispose](): Promise<void> {
      /**
       The same folder, named on its own so the disposal does not read what the fixture still holds.
       */
      const folder = checkout.path;
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 The command runner a case gives the refresh, which answers git's questions from the fixture and makes the build's file itself.

 @param fixture - the checkout the answers come from

 @returns a runner that asks the machine nothing

 @example
 ```ts
 const run = runnerFor({ fixture, });
 ```
 */
function runnerFor({ fixture, }: { readonly fixture: Fixture },) {
  return async function runOneCommand(request: {
    readonly command: string;
    readonly words: readonly string[];
    readonly folder?: string;
  },): Promise<{
    readonly status: number;
    readonly stdout: string;
    readonly stderr: string;
  }> {
    if ((request.command === 'git') && (request.words.at(0,) === 'rev-parse')) {
      return {
        status: 0,
        stdout: `${fixture.head}\n`,
        stderr: '',
      };
    }
    if ((request.command === 'git') && (request.words.at(0,) === 'diff')) {
      return {
        status: 0,
        stdout: `${fixture.changed.join('\n',)}${fixture.changed.length === 0 ? '' : '\n'}`,
        stderr: '',
      };
    }
    if ((request.command === 'git') && (request.words.at(0,) === 'status')) {
      return {
        status: 0,
        stdout: fixture.notCommitted
          .map(function asALine(line: string,): string {
            return `${line}\n`;
          },)
          .join('',),
        stderr: '',
      };
    }
    if (request.command === process.execPath) {
      const folder = request.folder ?? '/nowhere';
      fixture.builtFolders.push(folder,);
      fixture.builds += 1;
      /**
       The built folder the stand-in bundler writes into.
       */
      const builtFolder = join(
        folder,
        'dist',
        'final',
        'node',
      );
      await mkdir(builtFolder, { recursive: true, },);
      await writeFile(
        join(builtFolder, 'index.mjs',),
        `stand-in-version: ${String(fixture.builds,)}\n`,
        'utf8',
      );
      return {
        status: 0,
        stdout: '',
        stderr: '',
      };
    }
    return {
      status: 0,
      stdout: '',
      stderr: '',
    };
  };
}

/**
 The folders below the checkout the latest refresh built, in the order the bundler was asked.

 @param fixture - the checkout whose builds are read

 @returns the folder names relative to the checkout

 @example
 ```ts
 const built = builtNamesOf({ fixture, });
 ```
 */
function builtNamesOf({ fixture, }: { readonly fixture: Fixture },): readonly string[] {
  /**
   The checkout's own path, so each built folder is named below it.
   */
  const prefix = `${fixture.mainCheckout}/`;
  return fixture.builtFolders.map(function belowCheckout(folder: string,): string {
    return folder.startsWith(prefix,) ? folder.slice(prefix.length,) : folder;
  },);
}

/**
 The lines of a refresh, as one text a case reads.

 @param refresh - what the refresh answered

 @returns its lines joined by a line break

 @example
 ```ts
 const said = linesOf({ refresh, });
 ```
 */
function linesOf({ refresh, }: { readonly refresh: PiPluginsRefresh },): string {
  return refresh.lines.join('\n',);
}

/**
 Brings a fixture to its first recorded commit, which every case about a later move starts from.

 @param fixture - the checkout to bring up to date

 @example
 ```ts
 await recordTheFirstCommit({ fixture, });
 ```
 */
async function recordTheFirstCommit({ fixture, }: { readonly fixture: Fixture },): Promise<void> {
  await bringTheBuiltFilesOfThePiPluginsUpToDate({
    mainCheckout: fixture.mainCheckout,
    run: runnerFor({ fixture, },),
  },);
  fixture.builtFolders.length = 0;
}

//endregion The fixture

await describe({
  name: '',
  children: [
    describe({
      name: bringTheBuiltFilesOfThePiPluginsUpToDate.name,
      children: [
        it({
          name: 'rebuilds both plugins when a checkout holds no record of a refresh',
          fn: async () => {
            await using fixture = await makeFixture();

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },).toSorted(),).toStrictEqual([ALPHA_NAME, BETA_NAME,],);
            expect(refresh.current,).toBe(true,);
            expect(refresh.lines.length,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'rebuilds no plugin when a commit changes only a package neither is built from',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [UNRELATED_PATH,];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },),).toStrictEqual([],);
            expect(refresh.lines,).toStrictEqual([],);
            expect(refresh.current,).toBe(true,);
            /**
             The record now naming the newer commit, so the next start asks nothing about it again.
             */
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp?.head,).toBe(SECOND_HEAD,);
          },
        },),
        it({
          name: 'rebuilds only the plugin whose own source changed',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [`${ALPHA_NAME}/src/index.ts`,];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },),).toStrictEqual([ALPHA_NAME,],);
            expect(refresh.rebuilt,).toStrictEqual([ALPHA_NAME,],);
          },
        },),
        it({
          name: 'rebuilds only the plugin whose workspace dependency changed',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [`${PACKAGE_FOLDERS.alphaCore}/src/index.ts`,];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },),).toStrictEqual([ALPHA_NAME,],);
            expect(refresh.rebuilt,).toStrictEqual([ALPHA_NAME,],);
          },
        },),
        it({
          name: 'rebuilds only the plugin whose dependency another dependency uses changed',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [`${PACKAGE_FOLDERS.alphaLeaf}/src/index.ts`,];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },),).toStrictEqual([ALPHA_NAME,],);
            expect(refresh.rebuilt,).toStrictEqual([ALPHA_NAME,],);
          },
        },),
        it({
          name: 'rebuilds only the plugin that declares a changed workspace build dependency',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [`${PACKAGE_FOLDERS.configRolldown}/src/index.ts`,];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },),).toStrictEqual([ALPHA_NAME,],);
            expect(refresh.rebuilt,).toStrictEqual([ALPHA_NAME,],);
          },
        },),
        it({
          name: 'rebuilds every plugin when the lock file changed',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = ['pnpm-lock.yaml',];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },).toSorted(),).toStrictEqual([ALPHA_NAME, BETA_NAME,],);
            expect(linesOf({ refresh, },),).toContain('2 of 2',);
            expect(refresh.current,).toBe(true,);
          },
        },),
        it({
          name: 'rebuilds every plugin when the workspace catalog changed',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = ['pnpm-workspace.yaml',];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },).toSorted(),).toStrictEqual([ALPHA_NAME, BETA_NAME,],);
            expect(linesOf({ refresh, },),).toContain('2 of 2',);
            expect(refresh.current,).toBe(true,);
          },
        },),
        it({
          name: 'rebuilds a plugin while a file that no plugin is built from is not committed',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [`${ALPHA_NAME}/src/index.ts`,];
            fixture.notCommitted = [
              `?? ${UNRELATED_PATH}`,
              '?? package/ssg/site/src/content/a-new-article.mdx',
            ];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },),).toStrictEqual([ALPHA_NAME,],);
            expect(refresh.current,).toBe(true,);
          },
        },),
        it({
          name: 'rebuilds a plugin while only the other plugin has a file that is not committed',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [`${ALPHA_NAME}/src/index.ts`,];
            fixture.notCommitted = [` M ${BETA_NAME}/src/index.ts`,];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },),).toStrictEqual([ALPHA_NAME,],);
            expect(refresh.current,).toBe(true,);
          },
        },),
        it({
          name: 'builds nothing while a file of a package the plugin uses is not committed',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [`${ALPHA_NAME}/src/index.ts`,];
            fixture.notCommitted = [` M ${PACKAGE_FOLDERS.alphaLeaf}/src/index.ts`,];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },),).toStrictEqual([],);
            expect(refresh.current,).toBe(false,);
            expect(refresh.lines.join('\n',),).toContain('1 changed path(s)',);
          },
        },),
        it({
          name: 'builds nothing while a file moved out of a package the plugin uses is not committed',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [`${ALPHA_NAME}/src/index.ts`,];
            fixture.notCommitted = [`R  ${PACKAGE_FOLDERS.alphaLeaf}/src/index.ts -> ${UNRELATED_PATH}`,];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },),).toStrictEqual([],);
            expect(refresh.current,).toBe(false,);
            expect(refresh.lines.join('\n',),).toContain('1 changed path(s)',);
          },
        },),
        it({
          name: 'builds nothing while the lock file has changes that are not committed',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [`${ALPHA_NAME}/src/index.ts`,];
            fixture.notCommitted = [' M pnpm-lock.yaml',];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },),).toStrictEqual([],);
            expect(refresh.current,).toBe(false,);
            expect(refresh.lines.join('\n',),).toContain('1 changed path(s)',);
          },
        },),
        it({
          name: 'records a commit whose changed package no plugin reads without asking again',
          fn: async () => {
            await using fixture = await makeFixture();
            await recordTheFirstCommit({ fixture, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [UNRELATED_PATH,];
            await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);
            fixture.changed = [];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(builtNamesOf({ fixture, },),).toStrictEqual([],);
            expect(refresh.current,).toBe(true,);
            /**
             The record the first refresh of this case wrote, which the second reads without a diff.
             */
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp?.head,).toBe(SECOND_HEAD,);
            expect(record.stamp?.files[ALPHA_NAME],).toHaveLength(64,);
          },
        },),
      ],
    },),
  ],
},);
