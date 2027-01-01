/**
 Tests for the guard that keeps an mvm test's images, machines and cache folders
 inside its disposable home.

 A child process loads mvm before it moves to its disposable home, the mistake
 that once deleted a real Windows template. The guard must end that child with a
 refusal naming the folder and leave a stand-in home's template byte for byte as
 it was; the same child without the guard deletes that stand-in template, so a
 green refusal proves the stand-in was a real target.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn, { SubprocessError, } from 'nano-spawn';

import {
  assertMvmFoldersInsideHome,
  type MvmFolders,
} from './fixture.mvm-folders-inside-home.ts';
import { it, } from './fixture.test-limits.ts';
import { finishedInTime, } from './fixture.wait-with-an-end.ts';

//region Fixtures

/**
 Name of the stand-in template a mistake would delete.
 */
const TEMPLATE_NAME = 'template-windows.qcow2';

/**
 Bytes the stand-in template holds until a test deletes it.
 */
const STAND_IN_TEMPLATE = 'stand-in template bytes, read by no program\n';

/**
 URL of the built package entry the child imports to load mvm.
 */
const DIST_MODULE_URL = pathToFileURL(join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'node',
  'index.mjs',
),).href;

/**
 URL of the guard module the child imports.
 */
const GUARD_MODULE_URL = pathToFileURL(join(
  import.meta.dirname,
  'fixture.mvm-folders-inside-home.ts',
),).href;

/**
 The mvm folders a home directory would compute, for direct guard cases.

 @param home - home the folders sit under

 @returns the three computed folders

 @example
 ```ts
 const folders = foldersInHome('/fixture/home');
 ```
 */
function foldersInHome(home: string,): MvmFolders {
  return {
    CACHE_DIR: join(home, 'cache', 'mvm',),
    IMAGES_DIR: join(home, 'cache', 'mvm', 'images',),
    VMS_DIR: join(home, '.local', 'share', 'mvm', 'vms',),
  };
}

/**
 Environment a child process runs with, its home and XDG folders all pointing
 inside one throwaway directory.

 @param home - throwaway home for the child

 @returns variables to pass to the child

 @example
 ```ts
 const env = childEnvironment('/fixture/stand-in-home');
 ```
 */
function childEnvironment(home: string,): Readonly<Record<string, string>> {
  return {
    HOME: home,
    XDG_CACHE_HOME: join(home, 'cache',),
    XDG_DATA_HOME: join(home, 'data',),
    XDG_RUNTIME_DIR: join(home, 'run',),
    XDG_STATE_HOME: join(home, 'state',),
  };
}

/**
 What one child process printed and how it ended.

 @module
 */
type ChildResult = {
  readonly exitCode: number;
  readonly stderr: string;
  readonly stdout: string;
};

/**
 Runs one child process with the given environment and script.

 @param env - home and XDG variables for the child

 @param script - module-typescript program the child runs

 @returns exit status and both output streams

 @example
 ```ts
 const result = await runChild({ env: childEnvironment(home), script });
 ```
 */
async function runChild({
  env,
  script,
}: {
  readonly env: Readonly<Record<string, string>>;
  readonly script: string;
},): Promise<ChildResult> {
  try {
    /**
     Completed child with exit status 0.
     */
    const result = await finishedInTime({
      running: spawn(
        process.execPath,
        [
          '--input-type=module-typescript',
          '-e',
          script,
        ],
        {
          env: {
            ...process.env,
            ...env,
          },
        },
      ),
    },);
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: result.stdout,
    };
  }
  catch (error: unknown) {
    if (!(error instanceof SubprocessError))
      throw error;
    return {
      exitCode: error.exitCode ?? 1,
      stderr: error.stderr,
      stdout: error.stdout,
    };
  }
}

/**
 The script that loads mvm before moving to a disposable home, optionally calls
 the guard, and then deletes the stand-in template.

 @param disposableHome - home the child switches to after loading mvm

 @param includeGuard - whether the script calls the guard before deleting

 @param templatePath - stand-in template the script deletes

 @returns module-typescript source for the child

 @example
 ```ts
 const script = mistakeScript({ disposableHome, includeGuard: true, templatePath });
 ```
 */
function mistakeScript({
  disposableHome,
  includeGuard,
  templatePath,
}: {
  readonly disposableHome: string;
  readonly includeGuard: boolean;
  readonly templatePath: string;
},): string {
  return [
    `const { assertMvmFoldersInsideHome, } = await import(${JSON.stringify(GUARD_MODULE_URL,)});`,
    `const mvm = await import(${JSON.stringify(DIST_MODULE_URL,)});`,
    `process.env.HOME = ${JSON.stringify(disposableHome,)};`,
    `process.env.XDG_CACHE_HOME = ${JSON.stringify(join(disposableHome, 'cache',),)};`,
    ...(includeGuard
      ? ['assertMvmFoldersInsideHome({ home: process.env.HOME, mvmFolders: mvm, });']
      : []),
    'const { rm, } = await import(\'node:fs/promises\');',
    `await rm(${JSON.stringify(templatePath,)});`,
    String.raw`process.stdout.write('REMOVED\n',);`,
  ].join('\n',);
}

/**
 The script that loads mvm with its disposable home already set and calls the
 guard, printing a marker when the guard accepts the folders.

 @returns module-typescript source for the child

 @example
 ```ts
 const result = await runChild({ env: childEnvironment(disposableHome), script: acceptScript() });
 ```
 */
function acceptScript(): string {
  return [
    `const { assertMvmFoldersInsideHome, } = await import(${JSON.stringify(GUARD_MODULE_URL,)});`,
    `const mvm = await import(${JSON.stringify(DIST_MODULE_URL,)});`,
    'assertMvmFoldersInsideHome({ home: process.env.HOME, mvmFolders: mvm, });',
    String.raw`process.stdout.write('ACCEPTED\n',);`,
  ].join('\n',);
}

/**
 Creates a throwaway root holding a stand-in home with a template file and a
 separate disposable home for the test.

 @param prefix - name prefix under the scratch root

 @returns the two homes, the template path, and the disposal removing the root

 @example
 ```ts
 await using scenario = await mistakeScenario('mvm-folders-mistake-');
 ```
 */
async function mistakeScenario(prefix: string,): Promise<AsyncDisposable & {
  readonly disposableHome: string;
  readonly standInHome: string;
  readonly templatePath: string;
}> {
  /**
   Disposable root of both homes.
   */
  const root = await mkdtempDisposable(join(scratchRoot(), prefix,),);
  /**
   Throwaway folder standing in for the account's real home.
   */
  const standInHome = join(root.path, 'stand-in-home',);
  /**
   The test's own disposable home, which mvm did not load with.
   */
  const disposableHome = join(root.path, 'disposable-home',);
  /**
   Path of the template a careless case would delete.
   */
  const templatePath = join(standInHome, 'cache', 'mvm', 'images', TEMPLATE_NAME,);
  await mkdir(
    join(standInHome, 'cache', 'mvm', 'images',),
    { recursive: true, },
  );
  await mkdir(
    disposableHome,
    { recursive: true, },
  );
  await writeFile(
    templatePath,
    STAND_IN_TEMPLATE,
  );
  return {
    disposableHome,
    standInHome,
    templatePath,
    async [Symbol.asyncDispose](): Promise<void> {
      await root[Symbol.asyncDispose]();
    },
  };
}

//endregion Fixtures

await describe({
  name: assertMvmFoldersInsideHome.name,
  children: [
    it({
      name: 'accepts images, machines and cache folders inside the disposable home',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-folders-accept-',),);
        expect(() => assertMvmFoldersInsideHome({
          home: home.path,
          mvmFolders: foldersInHome(home.path,),
        },),).not.toThrow();
      },
    },),
    it({
      name: 'refuses an images folder outside the disposable home and names it',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'mvm-folders-refuse-',),);
        /**
         Throwaway home whose folders mvm would compute instead.
         */
        const standInHome = join(root.path, 'stand-in-home',);
        /**
         The test's own disposable home.
         */
        const disposableHome = join(root.path, 'disposable-home',);
        /**
         Folders computed under the stand-in home.
         */
        const folders = foldersInHome(standInHome,);
        expect(() => assertMvmFoldersInsideHome({
          home: disposableHome,
          mvmFolders: folders,
        },),).toThrow(`mvm's images folder ${folders.IMAGES_DIR}`,);
        expect(() => assertMvmFoldersInsideHome({
          home: disposableHome,
          mvmFolders: folders,
        },),).toThrow(disposableHome,);
      },
    },),
    it({
      name: 'refuses a machines folder outside the disposable home and names it',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'mvm-folders-machines-',),);
        /**
         The test's own disposable home.
         */
        const home = join(root.path, 'home',);
        /**
         Folders whose cache and images folders are inside the home but whose
         machines folder is not.
         */
        const folders: MvmFolders = {
          ...foldersInHome(home,),
          VMS_DIR: join(root.path, 'elsewhere', '.local', 'share', 'mvm', 'vms',),
        };
        expect(() => assertMvmFoldersInsideHome({
          home,
          mvmFolders: folders,
        },),).toThrow(`mvm's machines folder ${folders.VMS_DIR}`,);
      },
    },),
    it({
      name: 'refuses a cache folder outside the disposable home and names it',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'mvm-folders-cache-',),);
        /**
         The test's own disposable home.
         */
        const home = join(root.path, 'home',);
        /**
         Folders whose images and machines folders are inside the home but whose
         cache folder is not.
         */
        const folders: MvmFolders = {
          ...foldersInHome(home,),
          CACHE_DIR: join(root.path, 'elsewhere', 'cache', 'mvm',),
        };
        expect(() => assertMvmFoldersInsideHome({
          home,
          mvmFolders: folders,
        },),).toThrow(`mvm's cache folder ${folders.CACHE_DIR}`,);
      },
    },),
    it({
      name: 'refuses a folder equal to the home or a sibling sharing its name prefix',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'mvm-folders-boundary-',),);
        /**
         The test's own disposable home.
         */
        const home = join(root.path, 'home',);
        /**
         A sibling folder whose name begins with the home path.
         */
        const sibling = join(`${home}-sibling`,);
        for (const folder of [home, sibling,]) {
          expect(() => assertMvmFoldersInsideHome({
            home,
            mvmFolders: {
              ...foldersInHome(home,),
              IMAGES_DIR: folder,
            },
          },),).toThrow('images folder',);
        }
      },
    },),
    it({
      name: 'accepts the folders mvm computes when it loads after the home is set',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'mvm-folders-loaded-after-',),);
        /**
         Disposable home the child loads mvm with.
         */
        const disposableHome = join(root.path, 'home',);
        await mkdir(disposableHome, { recursive: true, },);
        /**
         Child result: exit 0 and the acceptance marker when the guard passes.
         */
        const result = await runChild({
          env: childEnvironment(disposableHome,),
          script: acceptScript(),
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('ACCEPTED',);
        expect(result.stderr,).toBe('',);
      },
    },),
    it({
      name: 'ends a test that loaded mvm before its home with a refusal and leaves the stand-in template byte for byte',
      fn: async () => {
        await using scenario = await mistakeScenario('mvm-folders-mistake-',);
        /**
         Child result of the mistaken load order with the guard in place.
         */
        const result = await runChild({
          env: childEnvironment(scenario.standInHome,),
          script: mistakeScript({
            disposableHome: scenario.disposableHome,
            includeGuard: true,
            templatePath: scenario.templatePath,
          },),
        },);
        /**
         Images folder the guard must name, computed under the stand-in home.
         */
        const standInImages = join(scenario.standInHome, 'cache', 'mvm', 'images',);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain(`mvm's images folder ${standInImages}`,);
        expect(result.stderr,).toContain(scenario.disposableHome,);
        expect(await readFile(scenario.templatePath, 'utf8',),).toBe(STAND_IN_TEMPLATE,);
      },
    },),
    it({
      name: 'without the guard the same child deletes the stand-in template',
      fn: async () => {
        await using scenario = await mistakeScenario('mvm-folders-control-',);
        /**
         Child result of the same script with the guard left out, which must
         delete the stand-in template so the refusal case above can fail.
         */
        const result = await runChild({
          env: childEnvironment(scenario.standInHome,),
          script: mistakeScript({
            disposableHome: scenario.disposableHome,
            includeGuard: false,
            templatePath: scenario.templatePath,
          },),
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('REMOVED',);
        /**
         Files left in the stand-in images folder after the child ran.
         */
        const files = await readdir(join(
          scenario.standInHome,
          'cache',
          'mvm',
          'images',
        ),);
        expect(files,).not.toContain(TEMPLATE_NAME,);
      },
    },),
  ],
},);
