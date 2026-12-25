/**
 What one plain start of `page-weight` over a small built site does to the drive: the files it opens and reads, what
 it changes, and the programs it starts.

 A person runs `page-weight` over a built site and waits for its report, and the command reads every HTML page and
 every stylesheet those pages name. A fast drive hides that disk work, so it is counted and never timed:
 the built command is read once, each page and stylesheet is opened and read once, the shared stylesheet and asset
 are looked at once for both pages, each missing `.zst` companion is looked at once, nothing is changed,
 and no program besides Node is started.

 Node looks at the folders and manifests on its own module search and looks at the built command as often as its
 loader does; those looks and failed opens read nothing and are left out of the bound. A module the built command
 loads from `node_modules` is that module's own work, not this command's, and the counted folders hold only the
 built command and the fixture site.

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
  mkdir,
  realpath,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command the package README names, which a person runs.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/index.mjs', import.meta.url,),);

/**
 Folder of what the build wrote, whose files the command reads to start.
 */
const BUILD_FOLDER = fileURLToPath(new URL('../dist/final/node/', import.meta.url,),);

/**
 Name of one HTML page of the fixture site.
 */
const INDEX_PAGE = 'index.html';

/**
 Name of the second HTML page of the fixture site, which shares the stylesheet and asset with the first.
 */
const ABOUT_PAGE = 'about.html';

/**
 Name of the stylesheet both pages link.
 */
const STYLESHEET = 'styles.css';

/**
 Name of the asset both pages and the stylesheet name.
 */
const SHARED_ASSET = 'shared.svg';

/**
 Files of the small built site: two pages naming one stylesheet and one shared asset, with no `.zst` companions.
 */
const SITE_FILES: Readonly<Record<string, string>> = {
  [INDEX_PAGE]: `<!doctype html><link rel="stylesheet" href="/${STYLESHEET}"><img src="/${SHARED_ASSET}" alt="">`,
  [ABOUT_PAGE]: `<!doctype html><link rel="stylesheet" href="/${STYLESHEET}"><img src="/${SHARED_ASSET}" alt="">`,
  [STYLESHEET]: `body { background: url("/${SHARED_ASSET}"); }`,
  [SHARED_ASSET]: '<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8"/></svg>',
};

/**
 For a kind of work this test does not bound.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

/**
 One look at a path: the `stat` that learns an asset's size or whether its `.zst` companion is there.
 */
const ONE_LOOK = 1;

/**
 One failed open: Node asks for a manifest beside the built command where none is.
 */
const ONE_MISSING_MANIFEST = 1;

await describe({
  name: 'how much disk weighing a small site takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads each page and stylesheet once, looks at each shared asset and companion once, changes nothing and starts no other program',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'disk-work-of-page-weight-', },);
        /**
         Folder of the run, under the one name the kernel gives it.
         */
        const root = await realpath(scratch.path,);
        /**
         Home of the run, away from the built command.
         */
        const home = join(
          root,
          'home',
        );
        /**
         Small built site the command weighs.
         */
        const site = join(
          root,
          'site',
        );
        await Promise.all([
          mkdir(
            home,
            { recursive: true, },
          ),
          mkdir(
            site,
            { recursive: true, },
          ),
        ],);
        await Promise.all(Object.entries(SITE_FILES,)
          .map(function writeSiteFile([name, body,]: readonly [
            string,
            string,
          ],): Promise<void> {
            return writeFile(
              join(
                site,
                name,
              ),
              body,
            );
          },),);
        /**
         Built command under the name the kernel gives it.
         */
        const command = await realpath(COMMAND_PATH,);
        /**
         Folder of what the build wrote, under the name the kernel gives it.
         */
        const buildFolder = await realpath(BUILD_FOLDER,);
        /**
         Folder where Node looks for each external module beside the built command, where none is.
         */
        const nodeModulesBesideBuild = join(
          buildFolder,
          'node_modules',
        );
        /**
         Manifest Node asks for beside the built command, where none is.
         */
        const manifestBesideBuild = join(
          buildFolder,
          'package.json',
        );
        /**
         The two HTML pages, each read once.
         */
        const pagePaths = [
          join(
            site,
            INDEX_PAGE,
          ),
          join(
            site,
            ABOUT_PAGE,
          ),
        ];
        /**
         The stylesheet both pages link, read once and looked at once.
         */
        const stylesheetPath = join(
          site,
          STYLESHEET,
        );
        /**
         The asset both pages and the stylesheet name, looked at once.
         */
        const sharedAssetPath = join(
          site,
          SHARED_ASSET,
        );
        /**
         Paths of the `.zst` companions the wire-size probe looks for beside each file, where none is.
         */
        const absentCompanions = new Set(Object.keys(SITE_FILES,)
          .map(function companionOf(name: string,): string {
            return `${join(
              site,
              name,
            )}.zst`;
          },),);

        /**
         What one start may do to one path.

         @param path - path the start touched

         @returns the most allowed

         @example
         ```ts
         await allowed(stylesheetPath,);
         ```
         */
        async function allowed(path: string,): Promise<WorkAllowed> {
          // The built command is read whole once, and Node's loader looks at it as often as its own reads do.
          if (path === command) {
            return {
              ...await readingEachFileOnce(path,),
              stats: ANY_NUMBER,
            };
          }
          // Node looks at the folder holding the built command and at the module folders beside it while it resolves
          // each external package, where none holds a package.
          if ((path === buildFolder)
            || (path === nodeModulesBesideBuild)
            || path.startsWith(`${nodeModulesBesideBuild}/`,)) {
            return { stats: ANY_NUMBER, };
          }
          // Node asks for a manifest beside the built command, where none is; a failed open reads nothing.
          if (path === manifestBesideBuild) {
            return {
              failedOpens: ONE_MISSING_MANIFEST,
              stats: ANY_NUMBER,
            };
          }
          // The glob opens and lists the site folder once.
          if (path === site)
            return readingEachFileOnce(path,);
          // Each page and the shared stylesheet is opened and read once, and the wire-size probe looks at it once.
          if ((path === pagePaths[0])
            || (path === pagePaths[1])
            || (path === stylesheetPath)) {
            return {
              ...await readingEachFileOnce(path,),
              stats: ANY_NUMBER,
            };
          }
          // The shared asset is only looked at to learn its size, once for both pages.
          if (path === sharedAssetPath)
            return { stats: ONE_LOOK, };
          // Each file the job weighs is looked for its missing `.zst` companion once.
          if (absentCompanions.has(path,))
            return { stats: ONE_LOOK, };
          // Every other look costs no bytes and belongs to Node's own search.
          return { stats: ANY_NUMBER, };
        }

        const run = await expectDiskWorkOfRunWithin({
          what: 'one start of page-weight over a small built site',
          command: process.execPath,
          args: [
            command,
            site,
          ],
          env: {
            HOME: home,
            TMPDIR: home,
            PATH: '/usr/bin:/bin',
          },
          cwd: home,
          folders: [
            root,
            buildFolder,
          ],
          allowed,
          mustOpen: [
            command,
            ...pagePaths,
            stylesheetPath,
          ],
        },);
        // A run that did not weigh both pages and measure the shared asset once would report fewer pages or a different sum.
        expect(run.outputText,).toContain('pages:  2',);
        expect(run.outputText,).toContain(INDEX_PAGE,);
        expect(run.outputText,).toContain(ABOUT_PAGE,);
        expect(run.paths
          .get(sharedAssetPath,)
          ?.stats,).toBe(ONE_LOOK,);
      },
      timeout: 300_000,
    },),
  ],
},);
