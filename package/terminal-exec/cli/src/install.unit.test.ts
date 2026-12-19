/**
 Tests for installing the account launcher, updating an installed copy, and the
 guards that keep a file no build wrote untouched.

 Every test creates its own home and build folders under the test scratch root.
 The legacy fixture holds the files the 2026-12-13 build wrote, so the test for
 an installed copy made before the manifest existed never reads the real home.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  lstat,
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  readlink,
  realpath,
  rm,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  InstallLauncherError,
  installLauncher,
} from '../dist/final/node/launch.mjs';

//region Fixtures

/**
 Package folder, the working directory of the task entry.
 */
const PACKAGE_ROOT = join(import.meta.dirname, '..',);

/**
 Built output folder the package task installs.
 */
const BUILT_DIRECTORY = fileURLToPath(new URL('../dist/final/node/', import.meta.url,),);

/**
 Task entry script sourced by `pants --no-pantsd export-codegen //package/terminal-exec/cli:install`.
 */
const INSTALL_ENTRY = join(import.meta.dirname, 'install.ts',);

/**
 Recorded 2026-12-13 build files used by the legacy test, base64 encoded so
 their bytes survive the repository's text-file line-ending policy.
 */
const PREVIOUS_BUILD_FIXTURE = join(
  import.meta.dirname,
  'account-installation-fixtures',
  'previous-build-files.json',
);

/**
 Name of the hidden bundle folder.
 */
const BUNDLE_DIRECTORY_NAME = '.terminal-launches';

/**
 Account command names both linked to the bundle entry point.
 */
const ACCOUNT_LINK_NAMES = ['terminal-exec', 'xdg-terminal-exec',] as const;

/**
 Relative target an account link carries.
 */
const LINK_TARGET = `${BUNDLE_DIRECTORY_NAME}/index.mjs`;

/**
 Manifest file the installation writes.
 */
const MANIFEST_FILE_NAME = '.terminal-exec-build.json';

/**
 Foreign diagnostic files that must stay beside the installed modules.
 */
const FOREIGN_FILES: Readonly<Record<string, string>> = {
  'sanitize-arguments.ts': 'console.log("sanitizer kept");\n',
  'terminal-warning.ts': '#!/usr/bin/env node\nconsole.log("warning kept");\n',
};

/**
 Built launcher files of the older fake build.
 */
const OLD_BUILD_FILES: Readonly<Record<string, string>> = {
  'index.mjs': "#!/usr/bin/env node\nimport './resolve-old.mjs';\nconsole.log('old entry');\n",
  'launch.mjs': 'export const build = "old";\n',
  'resolve-old.mjs': "console.log('old module');\n",
};

/**
 Built launcher files of the newer fake build.
 */
const NEW_BUILD_FILES: Readonly<Record<string, string>> = {
  'index.mjs': "#!/usr/bin/env node\nimport './resolve-new.mjs';\nconsole.log('new entry');\n",
  'launch.mjs': 'export const build = "new";\n',
  'resolve-new.mjs': "console.log('new module');\n",
};

/**
 Content of a hand-edited entry point that no build wrote.
 */
const HAND_EDITED_ENTRY = "#!/usr/bin/env node\nconsole.log('hand edited');\n";

/**
 Creates a disposable home folder.

 @returns the home folder, removed when the caller's scope ends
 */
async function disposableHome() {
  return await mkdtempDisposable(join(scratchRoot(), 'terminal-exec-install-',),);
}

/**
 Writes a fake built output folder.

 @param parent - disposable folder holding the build folder

 @param files - file name to complete contents

 @returns absolute path of the built folder
 */
async function makeBuild({
  parent,
  name,
  files,
}: {
  readonly parent: string;
  readonly name: string;
  readonly files: Readonly<Record<string, string>>;
},): Promise<string> {
  /**
   Folder holding the fake built modules.
   */
  const build = join(
    parent,
    name,
  );
  await mkdir(build,);
  await Promise.all(Object.entries(files,).map(async function writeBuilt([file, content,],) {
    await writeFile(
      join(
        build,
        file,
      ),
      content,
    );
  },),);
  return build;
}

/**
 Places the recorded previous-build files in a disposable home with the account
 links and the foreign diagnostics, like the 2026-12-13 account copy.

 @param home - disposable home to populate

 @returns nothing
 */
async function installPreviousCopy(home: string,): Promise<void> {
  /**
   Account bin folder.
   */
  const bin = join(
    home,
    '.local',
    'bin',
  );
  /**
   Bundle folder of the previous copy.
   */
  const bundle = join(
    bin,
    BUNDLE_DIRECTORY_NAME,
  );
  await mkdir(
    bundle,
    { recursive: true, },
  );
  await chmod(
    bundle,
    0o700,
  );
  /**
   Base64 contents of the recorded build files.
   */
  const previousFiles = JSON.parse(await readFile(
    PREVIOUS_BUILD_FIXTURE,
    'utf8',
  ),) as Readonly<Record<string, string>>;
  await writeFile(
    join(
      bundle,
      'index.mjs',
    ),
    Buffer.from(previousFiles['index.mjs'] ?? '', 'base64',),
    { mode: 0o700, },
  );
  await writeFile(
    join(
      bundle,
      'resolve-CsOW2cMX.mjs',
    ),
    Buffer.from(previousFiles['resolve-CsOW2cMX.mjs'] ?? '', 'base64',),
    { mode: 0o600, },
  );
  await Promise.all(Object.entries(FOREIGN_FILES,).map(async function writeForeign([name, content,],) {
    await writeFile(
      join(
        bundle,
        name,
      ),
      content,
      { mode: name === 'terminal-warning.ts' ? 0o700 : 0o600, },
    );
  },),);
  await Promise.all(ACCOUNT_LINK_NAMES.map(async function linkCommand(name,) {
    await symlink(
      LINK_TARGET,
      join(
        bin,
        name,
      ),
    );
  },),);
}

/**
 Lists a bundle folder's entry names with their contents and own stats.

 @param bundle - absolute bundle path

 @returns sorted rows of name, size, mode and bytes
 */
async function bundleSnapshot(bundle: string,): Promise<readonly string[]> {
  /**
   Deliberate entry names of the bundle folder.
   */
  const names = (await readdir(bundle,)).toSorted();
  return await Promise.all(names.map(async function snapshot(name,) {
    /**
     Absolute path of one entry.
     */
    const path = join(
      bundle,
      name,
    );
    /**
     Metadata of the entry.
     */
    const info = await lstat(path,);
    if (!info.isFile()) {
      return `${name} mode=${info.mode.toString(8,)} link=${await readlink(path,)}`;
    }
    return `${name} mode=${info.mode.toString(8,)} ${JSON.stringify((await readFile(path,)).toString('base64',),)}`;
  },),);
}

/**
 Runs the task entry against a disposable home.

 @param home - disposable home folder

 @returns status, stdout and stderr of the run
 */
function runTask({
  home,
  args = [],
}: {
  readonly home: string;
  readonly args?: readonly string[];
},) {
  return spawnSync(
    process.execPath,
    [INSTALL_ENTRY, ...args,],
    {
      cwd: PACKAGE_ROOT,
      encoding: 'utf8',
      env: {
        HOME: home,
        MONOCHROMATIC_LOG_DIRECTORY: join(
          home,
          'logs',
        ),
        PATH: `${dirname(process.execPath,)}${delimiter}/usr/bin`,
      },
    },
  );
}

//endregion Fixtures

await describe({
  name: 'account launcher installation',
  children: [
    it({
      name: 'installs the built modules and both account links into an empty home',
      fn: async () => {
        await using home = await disposableHome();
        await using work = await disposableHome();
        /**
         Fake built folder to install.
         */
        const build = await makeBuild({
          parent: work.path,
          name: 'dist',
          files: NEW_BUILD_FILES,
        },);
        /**
         Installation result.
         */
        const result = await installLauncher({
          home: home.path,
          builtDirectory: build,
        },);
        /**
         Account bin folder.
         */
        const bin = join(
          home.path,
          '.local',
          'bin',
        );
        /**
         Bundle folder.
         */
        const bundle = join(
          bin,
          BUNDLE_DIRECTORY_NAME,
        );
        expect(result.current,).toBe(false,);
        expect(result.changes.length,).toBeGreaterThan(0,);
        expect((await stat(bundle,)).mode & 0o777,).toBe(0o700,);
        expect((await stat(join(
          bundle,
          'index.mjs',
        ),)).mode & 0o777,).toBe(0o700,);
        expect((await stat(join(
          bundle,
          'launch.mjs',
        ),)).mode & 0o777,).toBe(0o600,);
        expect(await readFile(join(
          bundle,
          'index.mjs',
        ), 'utf8',),).toBe(NEW_BUILD_FILES['index.mjs'],);
        expect(await readFile(join(
          bundle,
          'resolve-new.mjs',
        ), 'utf8',),).toBe(NEW_BUILD_FILES['resolve-new.mjs'],);
        expect(await readFile(join(
          bundle,
          MANIFEST_FILE_NAME,
        ), 'utf8',),).toContain('resolve-new.mjs',);
        await Promise.all(ACCOUNT_LINK_NAMES.map(async function checkLink(name,) {
          /**
           Absolute path of one account command.
           */
          const linkPath = join(
            bin,
            name,
          );
          expect((await lstat(linkPath,)).isSymbolicLink(),).toBe(true,);
          expect(await readlink(linkPath,),).toBe(LINK_TARGET,);
        },),);
      },
    },),
    it({
      name: 'says nothing changed when the installed copy is current',
      fn: async () => {
        await using home = await disposableHome();
        await using work = await disposableHome();
        /**
         Fake built folder installed twice.
         */
        const build = await makeBuild({
          parent: work.path,
          name: 'dist',
          files: NEW_BUILD_FILES,
        },);
        await installLauncher({
          home: home.path,
          builtDirectory: build,
        },);
        /**
         Bundle folder.
         */
        const bundle = join(
          home.path,
          '.local',
          'bin',
          BUNDLE_DIRECTORY_NAME,
        );
        /**
         Entry point's own metadata before the second run.
         */
        const before = await stat(join(
          bundle,
          'index.mjs',
        ),);
        /**
         Second installation result.
         */
        const second = await installLauncher({
          home: home.path,
          builtDirectory: build,
        },);
        expect(second.current,).toBe(true,);
        expect(second.changes,).toEqual([],);
        /**
         Entry point's own metadata after the second run.
         */
        const after = await stat(join(
          bundle,
          'index.mjs',
        ),);
        expect(after.ino,).toBe(before.ino,);
        expect(after.mtimeMs,).toBe(before.mtimeMs,);
      },
    },),
    it({
      name: 'updates an installed copy, keeps old modules and foreign diagnostics working, and switches the entry point by one rename',
      fn: async () => {
        await using home = await disposableHome();
        await using work = await disposableHome();
        /**
         Older fake built folder.
         */
        const oldBuild = await makeBuild({
          parent: work.path,
          name: 'old',
          files: OLD_BUILD_FILES,
        },);
        /**
         Newer fake built folder.
         */
        const newBuild = await makeBuild({
          parent: work.path,
          name: 'new',
          files: NEW_BUILD_FILES,
        },);
        await installLauncher({
          home: home.path,
          builtDirectory: oldBuild,
        },);
        /**
         Account bin folder.
         */
        const bin = join(
          home.path,
          '.local',
          'bin',
        );
        /**
         Bundle folder of the installed copy.
         */
        const bundle = join(
          bin,
          BUNDLE_DIRECTORY_NAME,
        );
        await Promise.all(Object.entries(FOREIGN_FILES,).map(async function addForeign([name, content,],) {
          await writeFile(
            join(
              bundle,
              name,
            ),
            content,
            { mode: name === 'terminal-warning.ts' ? 0o700 : 0o600, },
          );
        },),);
        /**
         Entry point's own metadata before the update.
         */
        const beforeEntry = await stat(join(
          bundle,
          'index.mjs',
        ),);
        /**
         Foreign diagnostics' bytes and modes before the update.
         */
        const beforeForeign = await Promise.all(Object.keys(FOREIGN_FILES,).map(async function foreignState(name,) {
          /**
           Absolute path of one foreign file.
           */
          const path = join(
            bundle,
            name,
          );
          return {
            name,
            mode: (await stat(path,)).mode,
            bytes: await readFile(path,),
          };
        },),);
        /**
         Observations made in the moment before the entry point rename.
         */
        const observedBeforeSwitch: { before: readonly string[]; } = { before: [], };
        /**
         Update result.
         */
        const result = await installLauncher({
          home: home.path,
          builtDirectory: newBuild,
          async beforeEntryPointSwitch() {
            observedBeforeSwitch.before = [
              await readFile(join(
                bundle,
                'index.mjs',
              ), 'utf8',),
              await readFile(join(
                bundle,
                'resolve-new.mjs',
              ), 'utf8',),
              spawnSync(
                process.execPath,
                [join(
                  bundle,
                  'index.mjs',
                ),],
                { encoding: 'utf8', },
              ).stdout,
            ];
          },
        },);
        expect(result.current,).toBe(false,);
        expect(result.changes,).toContain(`replaced ${join(
          bundle,
          'index.mjs',
        )}`,);
        expect(observedBeforeSwitch.before[0],).toBe(OLD_BUILD_FILES['index.mjs'],);
        expect(observedBeforeSwitch.before[1],).toBe(NEW_BUILD_FILES['resolve-new.mjs'],);
        expect(observedBeforeSwitch.before[2],).toBe('old module\nold entry\n',);
        /**
         Entry point's own metadata after the update.
         */
        const afterEntry = await stat(join(
          bundle,
          'index.mjs',
        ),);
        expect(afterEntry.ino,).not.toBe(beforeEntry.ino,);
        expect(await readFile(join(
          bundle,
          'index.mjs',
        ), 'utf8',),).toBe(NEW_BUILD_FILES['index.mjs'],);
        expect(await readFile(join(
          bundle,
          'resolve-new.mjs',
        ), 'utf8',),).toBe(NEW_BUILD_FILES['resolve-new.mjs'],);
        expect(await readFile(join(
          bundle,
          'resolve-old.mjs',
        ), 'utf8',),).toBe(OLD_BUILD_FILES['resolve-old.mjs'],);
        /**
         Output of the new entry point after the switch.
         */
        const newRun = spawnSync(
          process.execPath,
          [join(
            bundle,
            'index.mjs',
          ),],
          { encoding: 'utf8', },
        );
        expect(newRun.stdout,).toBe('new module\nnew entry\n',);
        await Promise.all(beforeForeign.map(async function checkForeign(foreign,) {
          /**
           Absolute path of one foreign file.
           */
          const path = join(
            bundle,
            foreign.name,
          );
          expect((await stat(path,)).mode,).toBe(foreign.mode,);
          expect(await readFile(path,),).toEqual(foreign.bytes,);
        },));
        /**
         Output of the kept executable diagnostic after the update.
         */
        const warningRun = spawnSync(
          process.execPath,
          [join(
            bundle,
            'terminal-warning.ts',
          ),],
          { encoding: 'utf8', },
        );
        expect(warningRun.status,).toBe(0,);
        expect(warningRun.stdout,).toBe('warning kept\n',);
      },
    },),
    it({
      name: 'refuses a hand-edited installed file and leaves the bundle untouched',
      fn: async () => {
        await using home = await disposableHome();
        await using work = await disposableHome();
        /**
         Older fake built folder.
         */
        const oldBuild = await makeBuild({
          parent: work.path,
          name: 'old',
          files: OLD_BUILD_FILES,
        },);
        /**
         Newer fake built folder.
         */
        const newBuild = await makeBuild({
          parent: work.path,
          name: 'new',
          files: NEW_BUILD_FILES,
        },);
        await installLauncher({
          home: home.path,
          builtDirectory: oldBuild,
        },);
        /**
         Bundle folder.
         */
        const bundle = join(
          home.path,
          '.local',
          'bin',
          BUNDLE_DIRECTORY_NAME,
        );
        await writeFile(
          join(
            bundle,
            'index.mjs',
          ),
          HAND_EDITED_ENTRY,
          { mode: 0o700, },
        );
        /**
         Snapshot before the refused update.
         */
        const before = await bundleSnapshot(bundle,);
        let caught: unknown;
        try {
          await installLauncher({
            home: home.path,
            builtDirectory: newBuild,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(InstallLauncherError,);
        expect((caught as Error).message,).toContain(join(
          bundle,
          'index.mjs',
        ),);
        expect((caught as Error).message,).toContain('not written by a build of this package',);
        expect(await bundleSnapshot(bundle,),).toEqual(before,);
      },
    },),
    it({
      name: 'refuses a foreign file already occupying a name the build writes',
      fn: async () => {
        await using home = await disposableHome();
        await using work = await disposableHome();
        /**
         Fake built folder including launch.mjs.
         */
        const build = await makeBuild({
          parent: work.path,
          name: 'dist',
          files: NEW_BUILD_FILES,
        },);
        /**
         Bundle folder holding a foreign launch.mjs.
         */
        const bundle = join(
          home.path,
          '.local',
          'bin',
          BUNDLE_DIRECTORY_NAME,
        );
        await mkdir(
          bundle,
          { recursive: true, },
        );
        await writeFile(
          join(
            bundle,
            'launch.mjs',
          ),
          'hand written module\n',
        );
        let caught: unknown;
        try {
          await installLauncher({
            home: home.path,
            builtDirectory: build,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(InstallLauncherError,);
        expect((caught as Error).message,).toContain('launch.mjs',);
        expect((caught as Error).message,).toContain('not written by a build of this package',);
        expect(await readFile(join(
          bundle,
          'launch.mjs',
        ), 'utf8',),).toBe('hand written module\n',);
        expect((await readdir(bundle,)).toSorted(),).toEqual(['launch.mjs',],);
      },
    },),
    it({
      name: 'updates the recorded 2026-12-13 copy and keeps its foreign diagnostics',
      fn: async () => {
        await using home = await disposableHome();
        await installPreviousCopy(home.path,);
        /**
         Bundle folder of the previous copy.
         */
        const bundle = join(
          home.path,
          '.local',
          'bin',
          BUNDLE_DIRECTORY_NAME,
        );
        /**
         Previous resolver's bytes before the update.
         */
        const oldResolver = await readFile(join(
          bundle,
          'resolve-CsOW2cMX.mjs',
        ),);
        /**
         Installation result for the current build.
         */
        const result = await installLauncher({
          home: home.path,
          builtDirectory: BUILT_DIRECTORY,
        },);
        expect(result.current,).toBe(false,);
        /**
         Installed entry point bytes.
         */
        const installedIndex = await readFile(join(
          bundle,
          'index.mjs',
        ),);
        /**
         Built entry point bytes.
         */
        const builtIndex = await readFile(join(
          BUILT_DIRECTORY,
          'index.mjs',
        ),);
        expect(installedIndex,).toEqual(builtIndex,);
        /**
         Modules of the current build that copied into the bundle.
         */
        const builtModules = (await readdir(BUILT_DIRECTORY,)).filter(function isModule(name,) {
          return name.endsWith('.mjs',);
        },).toSorted();
        await Promise.all(builtModules.map(async function checkModule(name,) {
          /**
           Installed module bytes.
           */
          const installed = await readFile(join(
            bundle,
            name,
          ),);
          /**
           Built module bytes.
           */
          const built = await readFile(join(
            BUILT_DIRECTORY,
            name,
          ),);
          expect(installed,).toEqual(built,);
        },));
        /**
         Kept previous resolver bytes.
         */
        const keptResolver = await readFile(join(
          bundle,
          'resolve-CsOW2cMX.mjs',
        ),);
        expect(keptResolver,).toEqual(oldResolver,);
        await Promise.all(Object.entries(FOREIGN_FILES,).map(async function checkForeign([name, content,],) {
          /**
           Installed foreign file text.
           */
          const foreignText = await readFile(join(
            bundle,
            name,
          ), 'utf8',);
          expect(foreignText,).toBe(content,);
        },));
      },
    },),
    it({
      name: 'refuses a hand-edited file in the recorded 2026-12-13 copy',
      fn: async () => {
        await using home = await disposableHome();
        await installPreviousCopy(home.path,);
        /**
         Bundle folder of the previous copy.
         */
        const bundle = join(
          home.path,
          '.local',
          'bin',
          BUNDLE_DIRECTORY_NAME,
        );
        await writeFile(
          join(
            bundle,
            'index.mjs',
          ),
          HAND_EDITED_ENTRY,
          { mode: 0o700, },
        );
        let caught: unknown;
        try {
          await installLauncher({
            home: home.path,
            builtDirectory: BUILT_DIRECTORY,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(InstallLauncherError,);
        expect((caught as Error).message,).toContain('not written by a build of this package',);
        expect(await readFile(join(
          bundle,
          'index.mjs',
        ), 'utf8',),).toBe(HAND_EDITED_ENTRY,);
      },
    },),
    it({
      name: 'refuses an account path occupied by a regular file or a link to elsewhere',
      fn: async () => {
        await using home = await disposableHome();
        await using work = await disposableHome();
        /**
         Fake built folder.
         */
        const build = await makeBuild({
          parent: work.path,
          name: 'dist',
          files: NEW_BUILD_FILES,
        },);
        /**
         Account bin folder.
         */
        const bin = join(
          home.path,
          '.local',
          'bin',
        );
        await mkdir(
          bin,
          { recursive: true, },
        );
        await writeFile(
          join(
            bin,
            'terminal-exec',
          ),
          'other program\n',
        );
        let caughtRegular: unknown;
        try {
          await installLauncher({
            home: home.path,
            builtDirectory: build,
          },);
        }
        catch (error) {
          caughtRegular = error;
        }
        expect(caughtRegular,).toBeInstanceOf(InstallLauncherError,);
        expect((caughtRegular as Error).message,).toContain('not a symbolic link',);
        expect(await readdir(bin,),).toEqual(['terminal-exec',],);
        await using secondHome = await disposableHome();
        /**
         Second account bin folder.
         */
        const secondBin = join(
          secondHome.path,
          '.local',
          'bin',
        );
        await mkdir(
          secondBin,
          { recursive: true, },
        );
        await symlink(
          '/somewhere/else',
          join(
            secondBin,
            'terminal-exec',
          ),
        );
        let caughtLink: unknown;
        try {
          await installLauncher({
            home: secondHome.path,
            builtDirectory: build,
          },);
        }
        catch (error) {
          caughtLink = error;
        }
        expect(caughtLink,).toBeInstanceOf(InstallLauncherError,);
        expect((caughtLink as Error).message,).toContain('/somewhere/else',);
        expect(await readdir(secondBin,),).toEqual(['terminal-exec',],);
      },
    },),
    it({
      name: 'keeps links that already point at this copy and creates only a missing link',
      fn: async () => {
        await using home = await disposableHome();
        await using work = await disposableHome();
        /**
         Older fake built folder.
         */
        const oldBuild = await makeBuild({
          parent: work.path,
          name: 'old',
          files: OLD_BUILD_FILES,
        },);
        /**
         Newer fake built folder.
         */
        const newBuild = await makeBuild({
          parent: work.path,
          name: 'new',
          files: NEW_BUILD_FILES,
        },);
        await installLauncher({
          home: home.path,
          builtDirectory: oldBuild,
        },);
        /**
         Account bin folder.
         */
        const bin = join(
          home.path,
          '.local',
          'bin',
        );
        /**
         Absolute link target accepted as pointing at this copy.
         */
        const absoluteTarget = await realpath(join(
          bin,
          BUNDLE_DIRECTORY_NAME,
          'index.mjs',
        ),);
        /**
         Link path that points at the bundle absolutely.
         */
        const keptLink = join(
          bin,
          'terminal-exec',
        );
        /**
         Replacing the link with an absolute one checks the alternate spelling.
         */
        await rm(keptLink,);
        await symlink(
          absoluteTarget,
          keptLink,
        );
        /**
         Link stat before the update, whose number must stay the same.
         */
        const keptBefore = await lstat(keptLink,);
        /**
         The other link is removed so the update has to create it.
         */
        await rm(join(
          bin,
          'xdg-terminal-exec',
        ),);
        /**
         Update result.
         */
        const result = await installLauncher({
          home: home.path,
          builtDirectory: newBuild,
        },);
        expect(result.changes,).toContain(`created ${join(
          bin,
          'xdg-terminal-exec',
        )} -> ${LINK_TARGET}`,);
        expect(result.changes.some(function mentionsKept(change,) {
          return change.includes(keptLink,);
        },),).toBe(false,);
        /**
         Kept link stat after the update.
         */
        const keptAfter = await lstat(keptLink,);
        expect(keptAfter.ino,).toBe(keptBefore.ino,);
        /**
         Target the kept link still carries.
         */
        const keptTarget = await readlink(keptLink,);
        /**
         Target the newly created link carries.
         */
        const createdTarget = await readlink(join(
          bin,
          'xdg-terminal-exec',
        ),);
        expect(keptTarget,).toBe(absoluteTarget,);
        expect(createdTarget,).toBe(LINK_TARGET,);
      },
    },),
    it({
      name: 'keeps a link chained through the other account name',
      fn: async () => {
        await using home = await disposableHome();
        await using work = await disposableHome();
        /**
         Older fake built folder.
         */
        const oldBuild = await makeBuild({
          parent: work.path,
          name: 'old',
          files: OLD_BUILD_FILES,
        },);
        /**
         Newer fake built folder.
         */
        const newBuild = await makeBuild({
          parent: work.path,
          name: 'new',
          files: NEW_BUILD_FILES,
        },);
        await installLauncher({
          home: home.path,
          builtDirectory: oldBuild,
        },);
        /**
         Account bin folder.
         */
        const bin = join(
          home.path,
          '.local',
          'bin',
        );
        /**
         GIO name linked through the direct command name.
         */
        const chainedLink = join(
          bin,
          'xdg-terminal-exec',
        );
        await rm(chainedLink,);
        await symlink(
          'terminal-exec',
          chainedLink,
        );
        /**
         Link stat before the update.
         */
        const before = await lstat(chainedLink,);
        /**
         Update result.
         */
        const result = await installLauncher({
          home: home.path,
          builtDirectory: newBuild,
        },);
        expect(result.changes.some(function mentionsChained(change,) {
          return change.includes(chainedLink,);
        },),).toBe(false,);
        expect((await lstat(chainedLink,)).ino,).toBe(before.ino,);
        expect(await readlink(chainedLink,),).toBe('terminal-exec',);
      },
    },),
    it({
      name: 'refuses a bundle path that is not a directory',
      fn: async () => {
        await using home = await disposableHome();
        await using work = await disposableHome();
        /**
         Fake built folder.
         */
        const build = await makeBuild({
          parent: work.path,
          name: 'dist',
          files: NEW_BUILD_FILES,
        },);
        /**
         Account bin folder.
         */
        const bin = join(
          home.path,
          '.local',
          'bin',
        );
        await mkdir(
          bin,
          { recursive: true, },
        );
        /**
         Path occupied by a regular file instead of a directory.
         */
        const bundle = join(
          bin,
          BUNDLE_DIRECTORY_NAME,
        );
        await writeFile(
          bundle,
          'not a directory\n',
        );
        let caught: unknown;
        try {
          await installLauncher({
            home: home.path,
            builtDirectory: build,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(InstallLauncherError,);
        expect((caught as Error).message,).toContain('not a directory',);
        expect(await readFile(bundle, 'utf8',),).toBe('not a directory\n',);
      },
    },),
    ...[
      {
        manifest: '{not json',
        message: 'is not JSON',
      },
      {
        manifest: '[]',
        message: 'is not an object',
      },
      {
        manifest: '{}',
        message: 'has no string file digest record',
      },
      {
        manifest: '{"files":[]}',
        message: 'has no string file digest record',
      },
    ].map(function malformedManifest(fixture,) {
      return it({
        name: `refuses a malformed manifest: ${fixture.message} ${fixture.manifest}`,
        fn: async () => {
          await using home = await disposableHome();
          await using work = await disposableHome();
          /**
           Fake built folder installed first.
           */
          const build = await makeBuild({
            parent: work.path,
            name: 'dist',
            files: OLD_BUILD_FILES,
          },);
          await installLauncher({
            home: home.path,
            builtDirectory: build,
          },);
          /**
           Bundle folder.
           */
          const bundle = join(
            home.path,
            '.local',
            'bin',
            BUNDLE_DIRECTORY_NAME,
          );
          await writeFile(
            join(
              bundle,
              MANIFEST_FILE_NAME,
            ),
            fixture.manifest,
          );
          /**
           Snapshot before the refused update.
           */
          const before = await bundleSnapshot(bundle,);
          let caught: unknown;
          try {
            await installLauncher({
              home: home.path,
              builtDirectory: build,
            },);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(InstallLauncherError,);
          expect((caught as Error).message,).toContain(fixture.message,);
          expect(await bundleSnapshot(bundle,),).toEqual(before,);
        },
      },);
    },),
    it({
      name: 'refuses a built folder without index.mjs or that cannot be read',
      fn: async () => {
        await using home = await disposableHome();
        await using work = await disposableHome();
        /**
         Fake built folder holding no entry point.
         */
        const incomplete = join(
          work.path,
          'incomplete',
        );
        await mkdir(incomplete,);
        await writeFile(
          join(
            incomplete,
            'launch.mjs',
          ),
          'export const build = "none";\n',
        );
        let caughtMissing: unknown;
        try {
          await installLauncher({
            home: home.path,
            builtDirectory: incomplete,
          },);
        }
        catch (error) {
          caughtMissing = error;
        }
        expect(caughtMissing,).toBeInstanceOf(InstallLauncherError,);
        expect((caughtMissing as Error).message,).toContain('has no index.mjs',);
        let caughtAbsent: unknown;
        try {
          await installLauncher({
            home: home.path,
            builtDirectory: join(
              work.path,
              'absent',
            ),
          },);
        }
        catch (error) {
          caughtAbsent = error;
        }
        expect(caughtAbsent,).toBeInstanceOf(InstallLauncherError,);
        expect((caughtAbsent as Error).message,).toContain('cannot be read',);
      },
    },),
    it({
      name: 'task entry prints the changes, then says nothing changed, and refuses a hand-edited copy',
      fn: async () => {
        await using home = await disposableHome();
        /**
         First task run on an empty home.
         */
        const first = runTask({ home: home.path, args: [`--home=${home.path}`,], },);
        expect(first.status,).toBe(0,);
        expect(first.stdout,).toContain('created ');
        expect(first.stderr,).toBe('',);
        /**
         Second task run on the current copy.
         */
        const second = runTask({ home: home.path, },);
        expect(second.status,).toBe(0,);
        expect(second.stdout,).toContain('nothing changed',);
        expect(second.stderr,).toBe('',);
        /**
         Bundle folder.
         */
        const bundle = join(
          home.path,
          '.local',
          'bin',
          BUNDLE_DIRECTORY_NAME,
        );
        await writeFile(
          join(
            bundle,
            'index.mjs',
          ),
          HAND_EDITED_ENTRY,
          { mode: 0o700, },
        );
        /**
         Task run over the hand-edited entry point.
         */
        const refused = runTask({ home: home.path, },);
        expect(refused.status,).toBe(1,);
        expect(refused.stdout,).toBe('',);
        expect(refused.stderr,).toContain('not written by a build of this package',);
      },
    },),
    it({
      name: 'task entry rejects an unknown argument without installing',
      fn: async () => {
        await using home = await disposableHome();
        const refused = runTask({
          home: home.path,
          args: ['--unknown',],
        },);
        expect(refused.status,).toBe(1,);
        expect(refused.stdout,).toBe('',);
        expect(refused.stderr,).toContain('unknown argument',);
        expect(await readdir(home.path,),).toEqual([],);
      },
    },),
  ],
},);
