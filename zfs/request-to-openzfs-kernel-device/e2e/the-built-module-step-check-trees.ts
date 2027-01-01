// The stand-in trees and step runs of the built module step's check.
//
// What:  writes one scenario's stand-in `/sys`, `/proc`, module and control trees, then runs the built module step's
//        own shell against them and reads what it printed, ran and left loaded.
// Why a fixture module:  the scenarios and the claims both read the same trees, and the tree's layout is what the
//        claims about the step's calls spell out.

import {
  mkdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  useACheckFolder,
  type TheHomeACheckWritesUnder,
} from './fixture.the-home-a-check-writes-under.ts';
import {
  NO_PUBLISHED_VERSION,
  runAModuleStepScript,
  type ModuleStepRun,
} from './fixture.the-module-step-check-run.ts';
import { loadTheBuiltModuleStep, } from './load-the-built-module-step.ts';
import {
  FIRST_MOUNT_SERIAL,
  STAND_INS,
  STAND_IN_KERNEL,
  type Scenario,
} from './the-built-module-step-check-stand-ins.ts';

//region The fixture folder

/**
 The fixture folder one run works in, which every run starts by emptying.
 */
export const THE_BUILT_MODULE_STEP_CHECK_WORK: string = await useACheckFolder({
  name: 'module-step-check',
  place: 'module-step-check',
},);

//endregion The fixture folder

//region The stand-in trees

/**
 Where one run's stand-in trees and control files live.
 */
export type Trees = {
  /**
   The scenario's fixture folder, which holds `calls.log` and the control files.
   */
  readonly root: string;
  /**
   The stand-in `/sys` tree the step is handed.
   */
  readonly sys: string;
  /**
   The stand-in `/proc` tree the step is handed.
   */
  readonly proc: string;
  /**
   The stand-in modules folder the step is handed.
   */
  readonly modules: string;
};

/**
 Write one scenario's stand-in trees and control files.

 @param work - the fixture folder one run works in, which this empties first

 @param scenario - what the run starts from

 @returns the three trees the step is handed

 @example
 ```ts
 await makeTrees({ work, scenario: { name: 'a fresh guest', built: { spl: '2.4.4-1', zfs: '2.4.4-1' } } });
 ```
 */
export async function makeTrees({
  work,
  scenario,
}: {
  readonly work: string;
  readonly scenario: Scenario;
},): Promise<Trees> {
  await rm(
    work,
    {
      recursive: true,
      force: true,
    },
  );
  /**
   The scenario's own fixture folder.
   */
  const root = work;
  await mkdir(
    root,
    { recursive: true, },
  );
  /**
   The stand-in `/sys` tree.
   */
  const sys = join(
    root,
    'sys',
  );
  /**
   The stand-in `/proc` tree.
   */
  const proc = join(
    root,
    'proc',
  );
  /**
   The stand-in modules folder.
   */
  const modules = join(
    root,
    'modules',
  );
  /**
   The folder holding the version each built module file states.
   */
  const built = join(
    root,
    'built',
  );
  await Promise.all([
    mkdir(
      join(
        modules,
        STAND_IN_KERNEL,
        'extra',
      ),
      { recursive: true, },
    ),
    mkdir(
      join(
        sys,
        'module',
      ),
      { recursive: true, },
    ),
    mkdir(
      join(
        proc,
        'spl',
        'kstat',
        'zfs',
      ),
      { recursive: true, },
    ),
    mkdir(
      join(
        proc,
        'self',
      ),
      { recursive: true, },
    ),
    mkdir(
      built,
      { recursive: true, },
    ),
    writeFile(
      join(
        root,
        'calls.log',
      ),
      '',
    ),
  ]);
  await Promise.all(
    ([
      'spl',
      'zfs',
    ] as const).map(async function writeOneModule(name: 'spl' | 'zfs',): Promise<void> {
      /**
       The version the built module file states, or absent when no module file is written.
       */
      const version = scenario.built?.[name];
      if (version !== undefined) {
        // The module file stands for the `.ko` this recipe installs. The stand-in reads
        // only its name and the version beside it, so an empty file is enough.
        await Promise.all([
          writeFile(
            join(
              modules,
              STAND_IN_KERNEL,
              'extra',
              `${name}.ko`,
            ),
            '',
          ),
          writeFile(
            join(
              built,
              `${name}.ko`,
            ),
            version,
          ),
        ]);
      }
      /**
       The version the loaded module publishes, or absent when it is not loaded.
       */
      const loaded = scenario.loaded?.[name];
      if (loaded !== undefined) {
        await mkdir(
          join(
            sys,
            'module',
            name,
          ),
          { recursive: true, },
        );
        if (loaded !== NO_PUBLISHED_VERSION) {
          await writeFile(
            join(
              sys,
              'module',
              name,
              'version',
            ),
            loaded,
          );
        }
      }
      /**
       The reference count the loaded module publishes.
       */
      const references = scenario.refcounts?.[name];
      if (references !== undefined) {
        await writeFile(
          join(
            sys,
            'module',
            name,
            'refcnt',
          ),
          references,
        );
      }
      /**
       What the stand-in `modprobe --remove` does for this module.
       */
      const removal = scenario.removals?.[name];
      if (removal !== undefined) {
        await writeFile(
          join(
            root,
            `remove-${name}`,
          ),
          removal,
        );
      }
      /**
       What the stand-in `insmod` does for this module.
       */
      const insert = scenario.inserts?.[name];
      if (insert !== undefined) {
        await writeFile(
          join(
            root,
            `insert-${name}`,
          ),
          insert,
        );
      }
    },),
  );
  if (scenario.unreadable !== undefined) {
    await writeFile(
      join(
        built,
        `${scenario.unreadable}.ko.unreadable`,
      ),
      '',
    );
  }
  await Promise.all(
    (scenario.pools ?? [])
      .map(async function writePool(pool: string,): Promise<void> {
        await mkdir(
          join(
            proc,
            'spl',
            'kstat',
            'zfs',
            pool,
          ),
          { recursive: true, },
        );
      },),
  );
  /**
   The datasets the stand-in mount table holds.
   */
  const mounts = scenario.mounts ?? [];
  // The mount table, in the kernel's own shape of /proc/self/mountinfo: a mountpoint
  // field, then ` - zfs <dataset> ` and the superblock's options. A stand-in, and only
  // the dataset name after ` - zfs ` is read.
  if (mounts.length > 0) {
    /**
     The mount table lines, one per mounted dataset.
     */
    const lines = mounts.map(function mountLine(
      dataset: string,
      index: number,
    ): string {
      /**
       The mountpoint field the stand-in mount table carries.
       */
      const mountpoint = join(
        root,
        'home',
        dataset.split('/')[1] ?? dataset,
      );
      return `53 ${String(index + FIRST_MOUNT_SERIAL,)} 0:46 / ${mountpoint} rw,relatime shared:214 - zfs ${dataset} rw,xattr,noacl,casesensitive`;
    },);
    await writeFile(
      join(
        proc,
        'self',
        'mountinfo',
      ),
      `${lines.join('\n',)}\n`,
      {
        encoding: 'utf8',
        flag: 'w',
      },
    );
  }
  return {
    root,
    sys,
    proc,
    modules,
  };
}

//endregion The stand-in trees

//region Running the step

/**
 Run the built module step once against one scenario's trees.

 @param trees - the three trees the step is handed

 @param homeFolder - the check's own home and folders, which the shell is given

 @returns what the step printed, what it ran and what it left loaded

 @example
 ```ts
 await runBuiltModuleStep({ trees, homeFolder });
 ```
 */
export function runBuiltModuleStep({
  trees,
  homeFolder,
}: {
  readonly trees: Trees;
  readonly homeFolder: TheHomeACheckWritesUnder;
},): Promise<ModuleStepRun> {
  /**
   The script the step's own shell lines are joined into.
   */
  const script = [
    'set -eu',
    `CHECK_ROOT=${trees.root}`,
    `STAND_IN_KERNEL=${STAND_IN_KERNEL}`,
    ...STAND_INS,
    ...loadTheBuiltModuleStep({
      label: 'check',
      sysDirectory: trees.sys,
      procDirectory: trees.proc,
      modulesDirectory: trees.modules,
    }),
  ].join('\n',);
  return runAModuleStepScript({
    script,
    root: trees.root,
    sysDirectory: trees.sys,
    homeFolder,
  },);
}

//endregion Running the step
