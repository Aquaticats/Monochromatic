/**
 What one plain start of catalog-tighten does to the drive: the files it opens and reads, what it changes, and the
 programs it starts.

 A person waits for catalog-tighten after dependency updates, and it reads the installed version of every catalog entry
 from the monorepo root and every workspace package. A fast drive hides that disk work, so it is counted and never timed:
 the workspace file, each package's installed manifest and each source file of the tool may be opened once and read
 whole once, nothing may be written, and the only program started is the pnpm it asks for modulesDir.

 The start counted is the one `//:catalog.tighten` makes, from the source: the package builds no command.

 Linux and `strace` only.

 @module
 */

import {
  describe,
  expect,
  it,
  type WorkAllowed,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectDiskWorkOfRunWithin,
  readingEachFileOnce,
} from '@monochromatic-dev/test-harness-core/ts/expect-disk-work-of-a-run.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  chmod,
  mkdir,
  realpath,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Program the root task `//:catalog.tighten` starts.
 */
const COMMAND_PATH = fileURLToPath(new URL('./index.ts', import.meta.url,),);

/**
 This package's folder, whose sources the run loads.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('../', import.meta.url,),);

/**
 Folder of the sources, none of whose folders holds a manifest.
 */
const SOURCE_FOLDER = fileURLToPath(new URL('./', import.meta.url,),);

/**
 Permission bits of a stand-in program.
 */
const RUNNABLE = 0o700;

/**
 Name of the catalog entry installed at the same version as its floor, so the workspace has nothing to tighten.
 */
const INSTALLED_PACKAGE = 'installed-pkg';

/**
 Catalog floor matching the installed version.
 */
const CATALOG_FLOOR = '>=1.0.0';

/**
 Version of the installed package, equal to the catalog floor.
 */
const INSTALLED_VERSION = '1.0.0';

/**
 Workspace packages the run scans for installed versions.
 */
const WORKSPACE_PACKAGES = [
  'consumer-a',
  'consumer-b',
] as const;

/**
 For a kind of work this test does not bound.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

await describe({
  name: 'how much disk a catalog-tighten run takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads each file once, changes nothing and starts only the pnpm it asks for modulesDir',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'disk-work-of-a-catalog-tighten-', },);
        /**
         Folder of the run, under the one name the kernel gives it.
         */
        const root = await realpath(scratch.path,);
        /**
         Small workspace the run tightens nothing in.
         */
        const repository = join(
          root,
          'repository',
        );
        /**
         Home of the run, away from the counted workspace.
         */
        const home = join(
          root,
          'home',
        );
        /**
         Folder of the stand-in for pnpm, outside the counted workspace.
         */
        const binFolder = join(
          root,
          'bin',
        );
        await Promise.all([
          mkdir(
            repository,
            { recursive: true, },
          ),
          mkdir(
            home,
            { recursive: true, },
          ),
          mkdir(
            binFolder,
            { recursive: true, },
          ),
        ],);
        /**
         Stand-in for `pnpm`: the same script as `asset/readme/files/pnpm`, answering the default modulesDir
         `src/settings.ts` falls back to when pnpm prints no configured value.
         */
        const pnpm = join(
          binFolder,
          'pnpm',
        );
        await writeFile(
          pnpm,
          "#!/bin/sh\nprintf 'node_modules\\n'\n",
        );
        await chmod(
          pnpm,
          RUNNABLE,
        );
        /**
         Workspace file whose catalog entry is already tight.
         */
        const workspaceYaml = join(
          repository,
          'pnpm-workspace.yaml',
        );
        await writeFile(
          workspaceYaml,
          [
            'packages:',
            "  - 'package/*/*'",
            '',
            'catalog:',
            `  '${INSTALLED_PACKAGE}': '${CATALOG_FLOOR}'`,
            '',
          ].join('\n',),
        );
        /**
         Installed manifest of the catalog entry.
         */
        const installedManifest = `${JSON.stringify({
          name: INSTALLED_PACKAGE,
          version: INSTALLED_VERSION,
        },)}\n`;
        /**
         Manifest the monorepo root's node_modules holds.
         */
        const rootInstalledManifest = join(
          repository,
          'node_modules',
          INSTALLED_PACKAGE,
          'package.json',
        );
        await mkdir(
          join(
            repository,
            'node_modules',
            INSTALLED_PACKAGE,
          ),
          { recursive: true, },
        );
        await writeFile(
          rootInstalledManifest,
          installedManifest,
        );
        /**
         Each workspace package's installed manifest, read once by the run.
         */
        const packageInstalledManifests = await Promise.all(
          WORKSPACE_PACKAGES
            .map(async function writePackage(name,): Promise<string> {
              /**
               Folder of one installed package inside this workspace package.
               */
              const folder = join(
                repository,
                'package',
                'grp',
                name,
                'node_modules',
                INSTALLED_PACKAGE,
              );
              await mkdir(
                folder,
                { recursive: true, },
              );
              /**
               Manifest inside that installed package.
               */
              const manifest = join(
                folder,
                'package.json',
              );
              await writeFile(
                manifest,
                installedManifest,
              );
              return manifest;
            },),
        );
        /**
         Cargo catalog path, which the run checks for once and finds absent.
         */
        const rustCatalog = join(
          repository,
          'rust-catalog.toml',
        );
        /**
         Program under the name the kernel gives it.
         */
        const command = await realpath(COMMAND_PATH,);
        /**
         Environment of the run: the stand-in pnpm first on the search path, and no host configuration.
         */
        const env = {
          HOME: home,
          TMPDIR: root,
          PATH: `${binFolder}:/usr/bin:/bin`,
        };
        const run = await expectDiskWorkOfRunWithin({
          what: 'one start of catalog-tighten',
          command: process.execPath,
          args: [command,],
          env,
          cwd: repository,
          folders: [
            PACKAGE_FOLDER,
            repository,
          ],
          allowed: async function allowed(path: string,): Promise<WorkAllowed> {
            // The run checks for a Cargo catalog once; a workspace without rust-catalog.toml is ordinary.
            if (path === rustCatalog) {
              return {
                ...await readingEachFileOnce(path,),
                failedOpens: 1,
              };
            }
            // Node asks each folder it loads a module from for a manifest, and no source folder has one.
            if (path.startsWith(SOURCE_FOLDER,) && path.endsWith('/package.json',)) {
              return {
                failedOpens: 1,
                stats: ANY_NUMBER,
              };
            }
            return {
              ...await readingEachFileOnce(path,),
              // Node resolves the program's path and looks at the folders it starts in; looks read nothing.
              stats: ANY_NUMBER,
            };
          },
          mustOpen: [
            command,
            workspaceYaml,
            rootInstalledManifest,
            ...packageInstalledManifests,
            join(
              repository,
              'package',
            ),
            join(
              repository,
              'package',
              'grp',
            ),
          ],
          programs: [pnpm,],
        },);
        // A run that failed before reporting its entries would read little and prove nothing.
        expect(run.outputText,).toContain(`OK    ${INSTALLED_PACKAGE}: ${CATALOG_FLOOR} -- installed ${INSTALLED_VERSION} (already tight)`,);
        expect(run.outputText,).toContain('No catalog entries to tighten.',);
      },
      timeout: 300_000,
    },),
  ],
},);
