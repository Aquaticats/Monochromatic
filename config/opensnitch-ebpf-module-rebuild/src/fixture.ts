// Throwaway recipe, headers tree, account and installed objects, with a stand-in command runner that performs
// the few commands the rebuild runs. Every claim about the real machine rests on the container control.

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  userInfo,
} from 'node:os';
import {
  join,
} from 'node:path';

import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  BSDTAR,
  OBJECT_NAMES,
  RUNUSER,
  type Command,
  type CommandResult,
  type Paths,
  type RunCommand,
} from '../dist/final/node/index.mjs';

/**
 What one fixture should install and what its stand-in build should answer.
 */
export type FixtureOptions = Readonly<{
  release?: string;
  installedRelease?: string;
  buildOk?: boolean;
  buildOutput?: string;
  stageRelease?: string;
  packageListOk?: boolean;
  extractOk?: boolean;
}>;

/**
 A throwaway machine state and the commands the program ran against it.
 */
export type Fixture = AsyncDisposable & Readonly<{
  release: string;
  paths: Paths;
  recipeDir: string;
  commands: readonly Command[];
  run: RunCommand;
}>;

/**
 The marker bytes an object built for one release carries.

 @param release - the kernel release

 @returns the text to place in a stand-in object

 @example
 ```ts
 stagedObjectText({ release: '7.3.9-1-cachyos', },);
 ```
 */
export function stagedObjectText({
  release,
}: Readonly<{
  release: string;
}>): string {
  return `debug path /usr/lib/modules/${release}/build/include/linux/version.h\n`;
}

/**
 Writes the three stand-in objects into one object folder.

 @param objectDir - the folder to write them in

 @param release - the release each object names

 @example
 ```ts
 await writeObjects({ objectDir: '/o', release: '7.3.9-1-cachyos', },);
 ```
 */
export async function writeObjects({
  objectDir,
  release,
}: Readonly<{
  objectDir: string;
  release: string;
}>): Promise<void> {
  await mkdir(
    objectDir,
    {
      recursive: true,
    },
  );
  await Promise.all(OBJECT_NAMES.map(async function writesObject(name: string,) {
    await writeFile(
      join(
        objectDir,
        name,
      ),
      stagedObjectText({
        release,
      },),
      'utf8',
    );
  },),);
}

/**
 Creates a throwaway machine state whose owner is the current account.

 @param options - what should be installed and what the stand-in commands answer

 @returns the fixture, removing its root when its `await using` scope ends

 @example
 ```ts
 await using fixture = await makeFixture({},);
 ```
 */
export async function makeFixture(options: FixtureOptions = {},): Promise<Fixture> {
  /**
   The release every default fixture builds for.
   */
  const release = options.release ?? '7.3.9-1-cachyos';
  /**
   The root folder holding every path the program reads.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'opensnitch-ebpf-rebuild-',
  ),);
  /**
   The fake headers folder root.
   */
  const modulesDir = join(
    root,
    'modules',
  );
  /**
   The fake tree for the new release.
   */
  const treeDir = join(
    modulesDir,
    release,
    'build',
  );
  await mkdir(
    join(
      treeDir,
      'include',
      'config',
    ),
    {
      recursive: true,
    },
  );
  await writeFile(
    join(
      treeDir,
      'Makefile',
    ),
    'all:\n',
  );
  await writeFile(
    join(
      treeDir,
      'include',
      'config',
      'kernel.release',
    ),
    `${release}\n`,
  );
  /**
   The folder the installed objects live in.
   */
  const objectDir = join(
    root,
    'objects',
  );
  await mkdir(
    objectDir,
    {
      recursive: true,
    },
  );
  if (options.installedRelease !== undefined) {
    await writeObjects({
      objectDir,
      release: options.installedRelease,
    },);
  }
  /**
   The local recipe folder.
   */
  const recipeDir = join(
    root,
    'recipe',
  );
  await mkdir(
    recipeDir,
    {
      recursive: true,
    },
  );
  await writeFile(
    join(
      recipeDir,
      'PKGBUILD',
    ),
    'pkgname=fixture\n',
  );
  /**
   The stand-in account name.
   */
  const userName = 'fixture-builder';
  /**
   The account's home folder.
   */
  const home = join(
    root,
    'home',
  );
  /**
   The current account, whose uid owns every fixture folder.
   */
  const currentAccount = userInfo();
  /**
   The stand-in passwd file holding the current account's uid and gid.
   */
  const passwdPath = join(
    root,
    'passwd',
  );
  await writeFile(
    passwdPath,
    `${userName}:x:${String(currentAccount.uid,)}:${String(currentAccount.gid,)}:Fixture:${home}:/bin/sh\n`,
    'utf8',
  );
  /**
   The configuration file naming the recipe and the account.
   */
  const configPath = join(
    root,
    'config',
  );
  await writeFile(
    configPath,
    `recipe_dir=${recipeDir}\nbuild_user=${userName}\n`,
    'utf8',
  );
  /**
   The short-lived folder the program puts its shim and stage in.
   */
  const temporaryRoot = join(
    root,
    'run',
  );
  await mkdir(
    temporaryRoot,
    {
      recursive: true,
    },
  );
  /**
   The pointers a test passes into the rebuild.
   */
  const paths: Paths = {
    configPath,
    logPath: join(
      root,
      'log',
    ),
    passwdPath,
    modulesDir,
    objectDir,
    temporaryRoot,
  };
  /**
   Every command the stand-in runner received.
   */
  const commands: Command[] = [];
  /**
   The release the stand-in extractor writes into the staged objects.
   */
  const stageRelease = options.stageRelease ?? release;
  /**
   The stand-in command runner: it answers `makepkg` and `bsdtar` as the real tools do.

   @param command - the command to answer

   @returns what the stand-in tool printed and whether it succeeded
   */
  async function runs(command: Command,): Promise<CommandResult> {
    commands.push(command,);
    if (command.program === RUNUSER) {
      if (command.args
        .includes('--packagelist',)) {
        /**
         Whether the stand-in package listing answers yes.
         */
        const ok = options.packageListOk ?? true;
        return {
          ok,
          status: ok ? 0 : 1,
          output: ok ? `${recipeDir}/fixture.pkg.tar.zst\n` : 'packagelist failed\n',
        };
      }
      /**
       Whether the stand-in build answers yes.
       */
      const ok = options.buildOk ?? true;
      return {
        ok,
        status: ok ? 0 : 1,
        output: options.buildOutput ?? 'makepkg build output\n',
      };
    }
    if (command.program === BSDTAR) {
      /**
       Whether the stand-in extraction answers yes.
       */
      const ok = options.extractOk ?? true;
      if (!ok) {
        return {
          ok: false,
          status: 1,
          output: 'bsdtar failed\n',
        };
      }
      /**
       Where the extraction target flag sits in the command.
       */
      const directoryIndex = command.args
        .indexOf('--directory',);
      /**
       The directory `bsdtar` was asked to extract into.
       */
      const stageDir = command.args[directoryIndex + 1];
      if (stageDir === undefined) {
        return {
          ok: false,
          status: 1,
          output: 'no stage directory\n',
        };
      }
      await writeObjects({
        objectDir: join(
          stageDir,
          'usr',
          'lib',
          'opensnitchd',
          'ebpf',
        ),
        release: stageRelease,
      },);
      return {
        ok: true,
        status: 0,
        output: 'bsdtar extracted\n',
      };
    }
    return {
      ok: false,
      status: 1,
      output: `unexpected command ${command.program}\n`,
    };
  }
  return {
    release,
    paths,
    recipeDir,
    commands,
    run: runs,
    [Symbol.asyncDispose]: async function removesFixture(): Promise<void> {
      await rm(
        root,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}
