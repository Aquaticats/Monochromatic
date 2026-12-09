/**
 Unit tests for the System Tray two-row plasmoid installer helpers.

 Every filesystem test creates a disposable folder under the harness scratch
 root and cleans it up with `await using` so real user configuration is never
 touched.

 @module
 */

import { lstatSync, } from 'node:fs';
import {
  chmod,
  lstat,
  mkdir,
  mkdtemp,
  readlink,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  buildAddWidgetScript,
  buildRemoveWidgetScript,
  InstallError,
  installPlasmoid,
  PLASMOID_ID,
  reconcilePlasmoidLink,
  removePlasmoidLink,
  SYSTEM_TRAY_PLUGIN_ID,
  uninstallPlasmoid,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Prefix for disposable test folders.
 */
const FOLDER_PREFIX = 'plasma-systemtray-two-rows-';

/**
 Disposable scratch folder returned to tests for `await using` cleanup.
 */
type DisposableScratch = {
  readonly path: string;
  readonly lockDirectories: string[];
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Create a disposable directory under the harness scratch root that restores
 permissions on locked subdirectories and deletes itself on scope exit.

 @returns Disposable handle holding the scratch folder path
 */
async function createScratchFolder(): Promise<DisposableScratch> {
  const path = await mkdtemp(join(
    scratchRoot(),
    FOLDER_PREFIX,
  ),);
  const lockDirectories: string[] = [];
  return {
    path,
    lockDirectories,
    async [Symbol.asyncDispose](): Promise<void> {
      await Promise.all(lockDirectories.map(async lockedPath => {
        await chmod(
          lockedPath,
          0o700,
        );
      },),);
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region Plasma script builders

    describe({
      name: buildAddWidgetScript.name,
      children: [
        it({
          name: 'targets System Tray panels and avoids duplicate widget insertion',
          fn: async () => {
            const script = buildAddWidgetScript();
            expect(script,).toContain(JSON.stringify(PLASMOID_ID,),);
            expect(script,).toContain(JSON.stringify(SYSTEM_TRAY_PLUGIN_ID,),);
            expect(script,).toContain('panel.addWidget(helperId);',);
            expect(script,).toContain('if (hasTray && !hasHelper)',);
          },
        },),
        it({
          name: 'escapes adversarial characters when encoding custom plasmoid IDs',
          fn: async () => {
            const awkwardId = 'org.test."quoted"\n\\;evil()';
            const script = buildAddWidgetScript({ plasmoidId: awkwardId, },);
            expect(script,).toContain(`const helperId = ${JSON.stringify(awkwardId,)};`,);
            expect(script,).not.toContain('\n\\;evil()',);
          },
        },),
      ],
    },),

    describe({
      name: buildRemoveWidgetScript.name,
      children: [
        it({
          name: 'removes matching widgets across all panels',
          fn: async () => {
            const script = buildRemoveWidgetScript();
            expect(script,).toContain(JSON.stringify(PLASMOID_ID,),);
            expect(script,).toContain('widget.remove();',);
          },
        },),
        it({
          name: 'escapes adversarial characters when encoding custom plasmoid IDs',
          fn: async () => {
            const awkwardId = 'org.test.\'single\'"double"\n\\';
            const script = buildRemoveWidgetScript({ plasmoidId: awkwardId, },);
            expect(script,).toContain(`const helperId = ${JSON.stringify(awkwardId,)};`,);
          },
        },),
      ],
    },),

    //endregion Plasma script builders

    //region Symlink management

    describe({
      name: reconcilePlasmoidLink.name,
      children: [
        it({
          name: 'creates a new symlink when absent and stays idempotent on repeat calls',
          fn: async () => {
            await using scratch = await createScratchFolder();
            const target = join(
              scratch.path,
              'plasmoid',
            );
            const linkPath = join(
              scratch.path,
              'installed-link',
            );
            await mkdir(target,);

            await reconcilePlasmoidLink({
              linkPath,
              plasmoidTarget: target,
            },);
            expect(await readlink(linkPath,),).toBe(target,);

            // Repeat call leaves the already-correct symlink in place.
            await reconcilePlasmoidLink({
              linkPath,
              plasmoidTarget: target,
            },);
            expect(await readlink(linkPath,),).toBe(target,);
          },
        },),
        it({
          name: 'replaces a stale symlink or existing file at linkPath',
          fn: async () => {
            await using scratch = await createScratchFolder();
            const oldTarget = join(
              scratch.path,
              'old',
            );
            const newTarget = join(
              scratch.path,
              'new',
            );
            const linkPath = join(
              scratch.path,
              'installed-link',
            );
            await mkdir(oldTarget,);
            await mkdir(newTarget,);
            await symlink(
              oldTarget,
              linkPath,
            );

            await reconcilePlasmoidLink({
              linkPath,
              plasmoidTarget: newTarget,
            },);
            expect(await readlink(linkPath,),).toBe(newTarget,);

            // Replace a regular file too.
            await rm(linkPath,);
            await writeFile(
              linkPath,
              'stale',
              'utf8',
            );
            await reconcilePlasmoidLink({
              linkPath,
              plasmoidTarget: newTarget,
            },);
            expect(await readlink(linkPath,),).toBe(newTarget,);
          },
        },),
        it({
          name: 'throws InstallError when linkPath parent cannot be traversed',
          skip: process.getuid?.() === 0,
          fn: async () => {
            await using scratch = await createScratchFolder();
            const lockedDir = join(
              scratch.path,
              'locked',
            );
            await mkdir(lockedDir,);
            scratch.lockDirectories.push(lockedDir,);
            await chmod(
              lockedDir,
              0o000,
            );

            let caught: unknown;
            try {
              await reconcilePlasmoidLink({
                linkPath: join(
                  lockedDir,
                  'link',
                ),
                plasmoidTarget: scratch.path,
              },);
            } catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(InstallError,);
          },
        },),
      ],
    },),

    describe({
      name: removePlasmoidLink.name,
      children: [
        it({
          name: 'removes an existing symlink and succeeds when already absent',
          fn: async () => {
            await using scratch = await createScratchFolder();
            const target = join(
              scratch.path,
              'plasmoid',
            );
            const linkPath = join(
              scratch.path,
              'installed-link',
            );
            await mkdir(target,);
            await symlink(
              target,
              linkPath,
            );

            await removePlasmoidLink({ linkPath, },);
            let exists = true;
            try {
              await lstat(linkPath,);
            } catch (error) {
              expect(error,).toBeInstanceOf(Error,);
              exists = false;
            }
            expect(exists,).toBe(false,);

            // Second removal is a no-op.
            await removePlasmoidLink({ linkPath, },);
          },
        },),
        it({
          name: 'throws InstallError when linkPath parent cannot be traversed',
          skip: process.getuid?.() === 0,
          fn: async () => {
            await using scratch = await createScratchFolder();
            const lockedDir = join(
              scratch.path,
              'locked',
            );
            await mkdir(lockedDir,);
            scratch.lockDirectories.push(lockedDir,);
            await chmod(
              lockedDir,
              0o000,
            );

            let caught: unknown;
            try {
              await removePlasmoidLink({
                linkPath: join(
                  lockedDir,
                  'link',
                ),
              },);
            } catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(InstallError,);
          },
        },),
      ],
    },),

    //endregion Symlink management

    //region Install and uninstall

    describe({
      name: installPlasmoid.name,
      children: [
        it({
          name: 'creates plasmoids directory, symlinks plasmoid, and evaluates add script',
          fn: async () => {
            await using scratch = await createScratchFolder();
            const homeDirectory = join(
              scratch.path,
              'home',
            );
            const packageDirectory = join(
              scratch.path,
              'pkg',
            );
            await mkdir(homeDirectory,);
            await mkdir(
              join(
                packageDirectory,
                'plasmoid',
              ),
              { recursive: true, },
            );

            const seenScripts: string[] = [];
            const output = await installPlasmoid({
              homeDirectory,
              packageDirectory,
              evaluatePlasmaScript({ script, },) {
                seenScripts.push(script,);
                return 'added=1 skipped=0\n';
              },
            },);

            const installedLink = join(
              homeDirectory,
              '.local/share/plasma/plasmoids',
              PLASMOID_ID,
            );
            expect(await readlink(installedLink,),).toBe(join(
              packageDirectory,
              'plasmoid',
            ),);
            expect(seenScripts,).toHaveLength(1,);
            expect(seenScripts[0],).toContain('panel.addWidget(helperId);',);
            expect(output,).toBe('added=1 skipped=0\n',);
          },
        },),
      ],
    },),

    describe({
      name: uninstallPlasmoid.name,
      children: [
        it({
          name: 'evaluates remove script before removing the symlink',
          fn: async () => {
            await using scratch = await createScratchFolder();
            const homeDirectory = join(
              scratch.path,
              'home',
            );
            const packageDirectory = join(
              scratch.path,
              'pkg',
            );
            await mkdir(homeDirectory,);
            await mkdir(
              join(
                packageDirectory,
                'plasmoid',
              ),
              { recursive: true, },
            );
            await installPlasmoid({
              homeDirectory,
              packageDirectory,
              evaluatePlasmaScript() {
                return 'added=1 skipped=0';
              },
            },);

            const installedLink = join(
              homeDirectory,
              '.local/share/plasma/plasmoids',
              PLASMOID_ID,
            );
            let linkExistedDuringScript = false;
            const seenScripts: string[] = [];
            const output = await uninstallPlasmoid({
              homeDirectory,
              evaluatePlasmaScript({ script, },) {
                seenScripts.push(script,);
                linkExistedDuringScript = lstatSync(installedLink,).isSymbolicLink();
                return 'removed=1\n';
              },
            },);

            expect(linkExistedDuringScript,).toBe(true,);
            expect(seenScripts,).toHaveLength(1,);
            expect(seenScripts[0],).toContain('widget.remove();',);
            expect(output,).toBe('removed=1\n',);

            let stillExists = true;
            try {
              await lstat(installedLink,);
            } catch (error) {
              expect(error,).toBeInstanceOf(Error,);
              stillExists = false;
            }
            expect(stillExists,).toBe(false,);
          },
        },),
      ],
    },),

    //endregion Install and uninstall
  ],
},);
