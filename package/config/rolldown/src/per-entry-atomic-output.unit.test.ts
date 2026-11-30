/**
 Guards that a per-entry Node flavor build reaches each emitted path by a rename.

 `perEntryNodeConfig` builds one self-contained bundle per entry, all of them into one output
 directory. Before this guard existed those configs handed the bundler the output directory
 itself, so each bundle was written in place: a reader that opened a plugin's entry while a
 rebuild wrote it could read a short file, and Pi drops a plugin whose entry does not parse with
 one line of its own
 (`doc/troubleshooting/a-merged-change-to-a-pi-plugin-is-not-loaded-because-pi-loads-a-built-file-nothing-rebuilds.md`).

 Every check here reads the path, not a hook's opinion of it: a build that replaces a file by
 writing beside it and renaming it into place hands the path a new inode, and a build that
 writes over the file keeps the one it found. That second fact is checked here too, as the
 control that keeps the first check from passing on any build at all.

 @module
 */

import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import {
  dirname,
  join,
  relative,
} from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type OutputOptions,
  type Plugin,
  rolldown,
  type RolldownOptions,
} from 'rolldown';

import { stagingDirectoryFor, } from './atomic-output-dir.ts';
import { perEntryNodeConfig, } from './index.node.ts';

//region Fixtures

/**
 Output directory every per-entry config writes into, package-root relative.
 */
const OUTPUT_DIRECTORY_NAME = 'dist/final/node';

/**
 Name of one entry's emitted chunk.
 */
const ENTRY_FILE_NAME = 'entry.mjs';

/**
 Name of the sibling entry's emitted chunk.
 */
const SIBLING_FILE_NAME = 'sibling.mjs';

/**
 Source file name of one fixture entry.
 */
const ENTRY_SOURCE_NAME = 'entry.ts';

/**
 Source file name of the sibling fixture entry.
 */
const SIBLING_SOURCE_NAME = 'sibling.ts';

/**
 Name of the staging directory every build of one output directory stages inside, relative to
 that directory's parent.
 */
const SHARED_STAGING_DIRECTORY_NAME = '.node.building';

/**
 One source entry of the fixture.
 */
type FixtureEntry = {
  readonly fileName: string;
  readonly marker: string;
};

/**
 Two entries the fixture's builds read, each emitting its own chunk.
 */
const FIXTURE_ENTRIES: readonly FixtureEntry[] = [
  {
    fileName: ENTRY_SOURCE_NAME,
    marker: 'first build',
  },
  {
    fileName: SIBLING_SOURCE_NAME,
    marker: 'sibling build',
  },
];

/**
 Disposable package fixture a per-entry build writes into.
 */
type PerEntryBuildFixture = {
  readonly path: string;
  readonly outputDirectory: string;
  [Symbol.dispose]: () => void;
};

/**
 Write one fixture entry's source with a marker in it.

 @param fixture - Fixture the source belongs to

 @param fileName - Source file name, package-root relative

 @param marker - Text the emitted chunk carries, which tells one build's output from another's

 @example
 ```ts
 writeEntry({ fixture, fileName: 'entry.ts', marker: 'second build' });
 ```
 */
function writeEntry({
  fixture,
  fileName,
  marker,
}: {
  readonly fixture: PerEntryBuildFixture;
  readonly fileName: string;
  readonly marker: string;
},): void {
  writeFileSync(
    join(
      fixture.path,
      fileName,
    ),
    `export const marker = ${JSON.stringify(marker,)};\n`,
  );
}

/**
 Create a disposable package directory carrying the fixture's two entry sources.

 No manifest is written on purpose: `packageExternals` reads the build cwd's manifest for the
 external list, and these checks are about where output lands, not about what stays external.

 @returns Disposable fixture outside repository state.

 @example
 ```ts
 using fixture = createPerEntryBuildFixture();
 ```
 */
function createPerEntryBuildFixture(): PerEntryBuildFixture {
  /**
   Fresh fixture directory under the test harness scratch root.
   */
  const path = mkdtempSync(join(scratchRoot(), 'per-entry-atomic-output-',),);
  /**
   Fixture the entry sources are written through, which needs its output directory first.
   */
  const fixture: PerEntryBuildFixture = {
    path,
    outputDirectory: join(
      path,
      OUTPUT_DIRECTORY_NAME,
    ),
    [Symbol.dispose]: function removeFixture(): void {
      rmSync(path, {
        force: true,
        recursive: true,
      },);
    },
  };
  for (const entry of FIXTURE_ENTRIES) {
    writeEntry({
      fixture,
      fileName: entry.fileName,
      marker: entry.marker,
    },);
  }
  return fixture;
}

//endregion Fixtures

//region Reading a path

/**
 What one path holds at one instant.
 */
type AbsentOutput = {
  readonly kind: 'absent';
};

/**
 What a present path holds: the inode a rename changes, and the text a reader gets.
 */
type PresentOutput = {
  readonly kind: 'present';
  readonly inode: number;
  readonly text: string;
};

/**
 What one path holds at one instant.
 */
type OutputObservation = AbsentOutput | PresentOutput;

/**
 Read what the path holds now, naming absence as its own state rather than an empty read.

 @param path - Path a build writes

 @returns The state of the path

 @example
 ```ts
 const before = observeOutput({ path: join(fixture.outputDirectory, ENTRY_FILE_NAME) });
 ```
 */
function observeOutput({ path, }: {
  readonly path: string;
},): OutputObservation {
  if (!existsSync(path,)) {
    return { kind: 'absent', };
  }
  return {
    kind: 'present',
    inode: statSync(path,).ino,
    text: readFileSync(
      path,
      'utf8',
    ),
  };
}

/**
 Read a path the last assertion said holds a file.

 @param path - Path a build wrote

 @returns The inode and text the path holds

 @throws Error when the path holds nothing

 @example
 ```ts
 const before = readPresentOutput({ path });
 ```
 */
function readPresentOutput({ path, }: {
  readonly path: string;
},): PresentOutput {
  /**
   What the path holds now.
   */
  const observation = observeOutput({ path, },);
  if (observation.kind === 'absent') {
    throw new Error(`${path} holds nothing after a build that was to put a bundle there`,);
  }
  return observation;
}

//endregion Reading a path

//region Running one build

/**
 Read the output options one config carries.

 A single-output config holds them as one object; a config with many outputs holds the first,
 which is how the bundler's command line writes one config of a per-entry build.

 @param config - Raw rolldown config of one bundle

 @returns Output options that config writes with

 @throws Error when the config carries no output options

 @example
 ```ts
 outputOptionsOf({ config });
 ```
 */
function outputOptionsOf({ config, }: {
  readonly config: RolldownOptions;
},): OutputOptions {
  /**
   The config's output options, as one object or a list.
   */
  const { output } = config;
  if (output === undefined) {
    throw new Error('a per-entry config carries its output options, and this one carries none',);
  }
  /**
   Output option list the config holds, one long.
   */
  const outputs: readonly OutputOptions[] = Array.isArray(output,) ? output : [output,];
  return outputs[0] ?? {};
}

/**
 Write one build's bundles to disk.

 @param config - Raw rolldown config of one bundle

 @param plugins - Plugins appended after the config's own, as a test subject

 @returns Nothing; the build's output is on disk when it settles

 @example
 ```ts
 await writeOneBundle({ config });
 ```
 */
async function writeOneBundle({
  config,
  plugins = [],
}: {
  readonly config: RolldownOptions;
  readonly plugins?: readonly Plugin[];
},): Promise<void> {
  // `RolldownBuild` closes itself, so a failed write cannot leave the bundler holding the
  // fixture's files open.
  await using build = await rolldown({
    ...config,
    plugins: [
      ...(config.plugins ?? []) as readonly Plugin[],
      ...plugins,
    ],
  },);
  await build.write(outputOptionsOf({ config, },),);
}

/**
 Run every config {@link perEntryNodeConfig} returns for the fixture's entries.

 The configs run one after another, as the bundler's command line runs them.

 @param fixture - Fixture the build reads and writes

 @returns Nothing; the build's output is on disk when it settles

 @example
 ```ts
 await buildPerEntryConfigs({ fixture });
 ```
 */
async function buildPerEntryConfigs({ fixture, }: {
  readonly fixture: PerEntryBuildFixture;
},): Promise<void> {
  /**
   One single-input config per fixture entry, all writing one output directory.
   */
  const configs = perEntryNodeConfig({
    entries: FIXTURE_ENTRIES.map(function toSourcePath(entry: FixtureEntry,): string {
      return join(
        fixture.path,
        entry.fileName,
      );
    },),
    outputDir: fixture.outputDirectory,
  },);
  // The bundler writes one config at a time, and the configs share one declaration plugin
  // instance, so writing them together would make that plugin read another build's work
  // (rolldown-plugin-dts 0.30.2, `planInlineExports`).
  for (const config of configs) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the configs share one declaration plugin instance, so one build must settle before the next starts
    await writeOneBundle({ config, },);
  }
}

//endregion Running one build

await describe({
  name: 'a per-entry Node flavor build of a package whose output is several bundles',
  concurrency: 1,
  children: [
    //region The path a reader imports

    it({
      name: 'puts each entry bundle in place by renaming it there, never by writing over it',
      fn: async function replacesEachBundleByRename(): Promise<void> {
        using fixture = createPerEntryBuildFixture();
        await buildPerEntryConfigs({ fixture, },);
        /**
         Path one entry's bundle is reachable at.
         */
        const entryPath = join(
          fixture.outputDirectory,
          ENTRY_FILE_NAME,
        );
        /**
         Path the sibling entry's bundle is reachable at.
         */
        const siblingPath = join(
          fixture.outputDirectory,
          SIBLING_FILE_NAME,
        );
        /**
         What the first build left at the entry's path.
         */
        const before = readPresentOutput({ path: entryPath, },);
        expect(before.text,).toContain('first build',);

        writeEntry({
          fixture,
          fileName: ENTRY_SOURCE_NAME,
          marker: 'second build',
        },);
        await buildPerEntryConfigs({ fixture, },);
        /**
         What the second build left at the entry's path.
         */
        const after = readPresentOutput({ path: entryPath, },);

        // The finished build put its own file at that name by replacing the name with one,
        // never by writing over the file the previous build left.
        expect(after.inode,).not.toBe(before.inode,);
        expect(after.text,).toContain('second build',);
        // A sibling config emits into the same directory, and no config removes what another
        // emitted: the sibling's bundle is whole and still its own.
        expect(readPresentOutput({ path: siblingPath, },).text,).toContain('sibling build',);
      },
    },),

    it({
      name: 'keeps the inode when a bundle is written in place, so the check above can fail',
      fn: async function writesInPlaceWhenNothingStages(): Promise<void> {
        using fixture = createPerEntryBuildFixture();
        /**
         Config the per-entry build handed the bundler before it staged anything: the output
         directory itself, with no cleaning and no staging plugin. This is a stand-in for that
         shape, written out here so the check above is measured against a build that does write
         in place.
         */
        const inPlaceConfig: RolldownOptions = {
          input: [
            join(
              fixture.path,
              ENTRY_SOURCE_NAME,
            ),
          ],
          output: {
            dir: fixture.outputDirectory,
            entryFileNames: '[name].mjs',
            chunkFileNames: '[name]-[hash].mjs',
            format: 'es',
            cleanDir: false,
          },
        };
        await writeOneBundle({ config: inPlaceConfig, },);
        /**
         Path the bundle is reachable at.
         */
        const outputPath = join(
          fixture.outputDirectory,
          ENTRY_FILE_NAME,
        );
        /**
         What the first build left there.
         */
        const before = readPresentOutput({ path: outputPath, },);
        writeEntry({
          fixture,
          fileName: ENTRY_SOURCE_NAME,
          marker: 'second build',
        },);
        await writeOneBundle({ config: inPlaceConfig, },);
        /**
         What the second build left there.
         */
        const after = readPresentOutput({ path: outputPath, },);

        expect(after.text,).toContain('second build',);
        // An in-place write truncates the file the previous build left and writes over it, so
        // the path keeps its inode. A staging build never does this, which is what makes the
        // inode a measurement of the rename rather than a fact about builds in general.
        expect(after.inode,).toBe(before.inode,);
      },
    },),

    //endregion The path a reader imports

    //region The staging folders the configs share

    it({
      name: 'stages every config in a folder of its own inside the shared staging directory',
      fn: async function stagesEachConfigApart(): Promise<void> {
        /**
         Output directory the fixture's configs would write into.
         */
        const outputDirectory = '/fixture/dist/final/node';
        /**
         Entry paths one package builds through this config, as its own config names them.
         */
        const entries: readonly string[] = [
          '/fixture/src/index.ts',
          '/fixture/src/answer-helper.ts',
        ];
        /**
         One config per entry.
         */
        const configs = perEntryNodeConfig({
          entries,
          outputDir: outputDirectory,
        },);
        /**
         Directories the configs stage their files in.
         */
        const stagingDirectories = configs.map(function stagingOf(config: RolldownOptions,): string {
          return outputOptionsOf({ config, },).dir ?? '';
        },);
        /**
         Directory every one of those staging directories sits inside.
         */
        const sharedStagingDirectory = stagingDirectoryFor({ finalDirectory: outputDirectory, },);

        // Every config stages beside the output directory's own folder, not in it: a rename
        // only replaces a name without a moment of absence inside one filesystem, and a
        // sibling always shares one.
        for (const stagingDirectory of stagingDirectories) {
          expect(stagingDirectory.startsWith(sharedStagingDirectory,),).toBe(true,);
        }
        // A folder per config, because a config clears its folder in `buildStart` and renames
        // its staged files in `writeBundle`: a shared folder would let one config delete files
        // another staged.
        expect(new Set(stagingDirectories,).size,).toBe(configs.length,);
        expect(stagingDirectories,).toEqual([
          stagingDirectoryFor({
            finalDirectory: outputDirectory,
            stagingFolder: 'index',
          },),
          stagingDirectoryFor({
            finalDirectory: outputDirectory,
            stagingFolder: 'answer-helper',
          },),
        ],);
      },
    },),

    it({
      name: 'leaves no staged file behind once every config settled',
      fn: async function removesTheStagingFolders(): Promise<void> {
        using fixture = createPerEntryBuildFixture();
        await buildPerEntryConfigs({ fixture, },);
        /**
         Directory every config of this build staged inside.
         */
        const sharedStagingDirectory = join(
          dirname(fixture.outputDirectory,),
          SHARED_STAGING_DIRECTORY_NAME,
        );

        /**
         Path the entry's bundle is reachable at.
         */
        const entryPath = join(
          fixture.outputDirectory,
          ENTRY_FILE_NAME,
        );
        /**
         Path the sibling entry's bundle is reachable at.
         */
        const siblingPath = join(
          fixture.outputDirectory,
          SIBLING_FILE_NAME,
        );

        // What a build staged is gone when it settles: a staging folder left behind would hold
        // a copy of every bundle under a name nothing reads.
        expect(existsSync(sharedStagingDirectory,),).toBe(false,);
        expect(existsSync(entryPath,),).toBe(true,);
        expect(existsSync(siblingPath,),).toBe(true,);
      },
    },),

    //endregion The staging folders the configs share

    //region An entry named by a path below the package root

    it({
      name: 'names a nested entry staging folder after its chunk, not after its folder',
      fn: async function stagesNestedEntryByChunkName(): Promise<void> {
        /**
         Directory the config writes into.
         */
        const outputDirectory = '/fixture/dist/final/node';
        /**
         The one config an entry two directories deep gets.
         */
        const configs = perEntryNodeConfig({
          entries: ['/fixture/src/tools/report.ts',],
          outputDir: outputDirectory,
        },);
        /**
         Output options that config carries.
         */
        const [nestedConfig,] = configs;
        if (nestedConfig === undefined) {
          throw new Error('one entry produces one config, and this call produced none',);
        }
        /**
         Directory the staged file sits in.
         */
        const stagingDirectory = outputOptionsOf({ config: nestedConfig, },).dir ?? '';

        // A staged file is renamed into the output directory's root, where the chunk name alone
        // names it, so the folder is the chunk's name and not the entry's path.
        expect(stagingDirectory,).toBe(stagingDirectoryFor({
          finalDirectory: outputDirectory,
          stagingFolder: 'report',
        },),);
        expect(relative(
          outputDirectory,
          stagingDirectory,
        ),).toBe('../.node.building/report',);
      },
    },),

    //endregion An entry named by a path below the package root
  ],
},);
