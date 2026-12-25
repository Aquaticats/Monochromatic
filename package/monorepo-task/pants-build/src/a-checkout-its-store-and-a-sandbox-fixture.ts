/**
 A made-up checkout with its pnpm install, a package store and a sandbox made from that checkout, for tests of the
 sandbox setup program.

 The layout follows a real one: the store keeps one folder for each graph hash under
 `links/@/<name>/<version>/`, the checkout's `node_modules` links into one of them, pnpm records the lockfile of its
 install in `node_modules/.pnpm/lock.yaml`, and the sandbox holds copies of `pants.toml`, the lockfile and
 `sandbox-deps.json`.

 @module
 */

import {
  execFile,
} from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
} from 'node:path';
import {
  promisify,
} from 'node:util';

import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 The program under test, which Pants runs from source.
 */
export const SETUP_PROGRAM: string = join(
  import.meta.dirname,
  'sandbox-setup.ts',
);

/**
 What stands in for the Pants process: it works where it was started and runs a program in another folder, as Pants
 runs a sandboxed step from the sandbox while itself working in the checkout. A stand-in: nothing about Pants rests on
 it beyond the working folder, which `sandbox-setup.unit.test.ts` says how it was seen.
 Its arguments are the folder to run in, then what Node is given there.
 */
export const STAND_IN_FOR_PANTS: string = "const { spawnSync } = require('node:child_process');"
  + "const run = spawnSync(process.execPath, process.argv.slice(2), { cwd: process.argv[1], stdio: 'inherit' });"
  + 'process.exitCode = run.status ?? 1;';

/**
 One package of the made-up lockfile.
 */
export type LockedPackage = {
  /**
   Snapshot key, as `name@version`.
   */
  readonly key: string;

  /**
   Dependencies of the snapshot: name to version, key of an alias, or `link:` path.
   */
  readonly dependencies?: Readonly<Record<string, string>>;

  /**
   Integrity recorded for the package, to make two lockfiles differ there.
   */
  readonly integrity?: string;
};

/**
 Text of a lockfile with the tables pnpm writes.

 @param importers - each importer's dependencies, name to version

 @param locked - packages of the lockfile

 @returns lockfile text

 @example
 ```ts
 lockfileText({ importers: { '.': { pkg: '1.0.0', }, }, locked: [{ key: 'pkg@1.0.0', },], });
 ```
 */
export function lockfileText({
  importers,
  locked,
}: {
  readonly importers: Readonly<Record<string, Readonly<Record<string, string>>>>;
  readonly locked: readonly LockedPackage[];
},): string {
  /**
   Quotes a key as pnpm does.

   @param key - name or snapshot key

   @returns the key as written

   @example
   ```ts
   written('@types/node');
   ```
   */
  function written(key: string,): string {
    return key.startsWith('@',) ? `'${key}'` : key;
  }
  return [
    "lockfileVersion: '9.0'",
    '',
    'importers:',
    '',
    ...Object.entries(importers,)
      .flatMap(function importerLines([importer, dependencies,],): readonly string[] {
        return [
          `  ${importer}:`,
          '    dependencies:',
          ...Object.entries(dependencies,)
            .flatMap(function dependencyLines([name, version,],): readonly string[] {
              return [
                `      ${written(name,)}:`,
                `        specifier: ${version}`,
                `        version: ${version}`,
              ];
            },),
        ];
      },),
    '',
    'packages:',
    '',
    ...locked.flatMap(function packageLines({
      key,
      integrity = 'sha512-made-up',
    },): readonly string[] {
      return [
        `  ${written(key,)}:`,
        `    resolution: {integrity: ${integrity}}`,
        '',
      ];
    },),
    'snapshots:',
    '',
    ...locked.flatMap(function snapshotLines({
      key,
      dependencies,
    },): readonly string[] {
      if (dependencies === undefined) {
        return [
          `  ${written(key,)}: {}`,
          '',
        ];
      }
      return [
        `  ${written(key,)}:`,
        '    dependencies:',
        ...Object.entries(dependencies,)
          .map(function dependencyLine([name, version,],): string {
            return `      ${written(name,)}: ${version}`;
          },),
        '',
      ];
    },),
  ].join('\n',);
}

/**
 Writes one file, making its folders.

 @param path - file

 @param text - its contents

 @example
 ```ts
 await writeAt({ path, text, });
 ```
 */
export async function writeAt({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    text,
  );
}

/**
 Makes one link with a relative target, as pnpm writes them, making its folders.

 @param path - link

 @param to - folder it leads to

 @example
 ```ts
 await linkAt({ path, to, });
 ```
 */
export async function linkAt({
  path,
  to,
}: {
  readonly path: string;
  readonly to: string;
},): Promise<void> {
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await symlink(
    relative(
      dirname(path,),
      to,
    ),
    path,
  );
}

/**
 The made-up folders of one test.
 */
export type Fixture = AsyncDisposable & {
  /**
   Home folder, under which the store stands where pnpm puts it.
   */
  readonly home: string;

  /**
   The checkout.
   */
  readonly checkout: string;

  /**
   The sandbox made from it.
   */
  readonly sandbox: string;

  /**
   Makes one store folder of a package and answers the folder of the package in it.
   */
  readonly storeEntry: (entry: {
    readonly name: string;
    readonly version: string;
    readonly hash: string;
    readonly manifest?: Readonly<Record<string, unknown>>;
  },) => Promise<string>;

  /**
   Writes the sandbox's manifest and lockfile and the lockfile of the checkout's install.
   */
  readonly describeInstall: (description: {
    readonly importers: Readonly<Record<string, Readonly<Record<string, string>>>>;
    readonly locked: readonly LockedPackage[];
    readonly installed?: string;
  },) => Promise<void>;
};

/**
 Makes the folders of one test: an empty store, a checkout and a sandbox, each with its `pants.toml`.

 @returns the folders, removed when disposed

 @example
 ```ts
 await using fixture = await checkoutFixture();
 ```
 */
export async function checkoutFixture(): Promise<Fixture> {
  /**
   Folder everything of this test is made in.
   */
  const directory = await mkdtempDisposable(join(
    scratchRoot(),
    'sandbox-setup-',
  ),);
  /**
   Its path.
   */
  const root = directory.path;
  /**
   Home folder of the made-up account.
   */
  const home = join(
    root,
    'home',
  );
  /**
   The checkout.
   */
  const checkout = join(
    root,
    'checkout',
  );
  /**
   The sandbox.
   */
  const sandbox = join(
    root,
    'sandbox',
  );
  await Promise.all([
    checkout,
    sandbox,
  ].map(async function makeBuildRoot(folder,): Promise<void> {
    await writeAt({
      path: join(
        folder,
        'pants.toml',
      ),
      text: '[GLOBAL]\n',
    },);
  },),);
  return {
    home,
    checkout,
    sandbox,
    storeEntry: async function storeEntry({
      name,
      version,
      hash,
      manifest = {},
    },): Promise<string> {
      /**
       Folder of the package inside its store folder.
       */
      const folder = join(
        home,
        '.local/share/pnpm/store/v11/links',
        name.startsWith('@',) ? '' : '@',
        name,
        version,
        hash,
        'node_modules',
        name,
      );
      await writeAt({
        path: join(
          folder,
          'package.json',
        ),
        text: JSON.stringify({
          name,
          version,
          ...manifest,
        },),
      },);
      return folder;
    },
    describeInstall: async function describeInstall({
      importers,
      locked,
      installed,
    },): Promise<void> {
      /**
       The sandbox's lockfile.
       */
      const wanted = lockfileText({
        importers,
        locked,
      },);
      /**
       The manifest as `write:sandbox-deps` makes it from that lockfile.
       */
      const manifest = {
        packages: Object.fromEntries(Object.entries(importers,)
          .map(function importerEntry([importer, dependencies,],): readonly [
            string,
            unknown,
          ] {
            return [
              importer,
              Object.fromEntries(Object.entries(dependencies,)
                .map(function storeDependency([name, version,],): readonly [
                  string,
                  unknown,
                ] {
                  return [
                    name,
                    {
                      kind: 'store',
                      version,
                    },
                  ];
                },),),
            ];
          },),),
      };
      await Promise.all([
        writeAt({
          path: join(
            sandbox,
            'pnpm-lock.yaml',
          ),
          text: wanted,
        },),
        writeAt({
          path: join(
            sandbox,
            'sandbox-deps.json',
          ),
          text: JSON.stringify(manifest,),
        },),
        writeAt({
          path: join(
            checkout,
            'node_modules/.pnpm/lock.yaml',
          ),
          text: installed ?? wanted,
        },),
        ...Object.keys(importers,)
          .filter(function isBelowRoot(importer,): boolean {
            return importer !== '.';
          },)
          .map(async function writeImporter(importer,): Promise<void> {
            await writeAt({
              path: join(
                sandbox,
                importer,
                'package.json',
              ),
              text: '{}',
            },);
          },),
      ],);
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await directory[Symbol.asyncDispose]();
    },
  };
}

/**
 What one run of the setup did.
 */
export type SetupRun = {
  readonly succeeded: boolean;
  readonly errorText: string;
};

/**
 Runs a program from the checkout through the stand-in for Pants.

 @param fixture - folders of the test

 @param startIn - folder below the checkout the stand-in works in

 @param nodeArguments - what Node is given in the sandbox

 @returns whether it succeeded and what it wrote to standard error

 @example
 ```ts
 await runThroughStandIn({ fixture, });
 ```
 */
export async function runThroughStandIn({
  fixture,
  startIn = '.',
  nodeArguments = [SETUP_PROGRAM,],
}: {
  readonly fixture: Fixture;
  readonly startIn?: string;
  readonly nodeArguments?: readonly string[];
},): Promise<SetupRun> {
  try {
    await promisify(execFile,)(
      process.execPath,
      [
        '-e',
        STAND_IN_FOR_PANTS,
        fixture.sandbox,
        ...nodeArguments,
      ],
      {
        cwd: join(
          fixture.checkout,
          startIn,
        ),
        env: {
          PATH: process.env
            .PATH
            ?? '',
          HOME: fixture.home,
        },
      },
    );
    return {
      succeeded: true,
      errorText: '',
    };
  }
  catch (error) {
    return {
      succeeded: false,
      errorText: String((error as { stderr?: unknown; }).stderr ?? error,),
    };
  }
}
