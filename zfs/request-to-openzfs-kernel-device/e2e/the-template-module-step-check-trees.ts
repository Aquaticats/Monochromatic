// The stand-in trees and step runs of the template module step's check.
//
// What:  writes one scenario's stand-in `/sys`, `modinfo` and control trees, then runs the template module step's own
//        shell against them and reads what it printed, ran and left loaded.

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
import { loadTheTemplateModuleStep, } from './load-the-template-module-step.ts';
import {
  MODULE_FILE,
  STAND_INS,
  TEMPLATE_RELEASE,
  type Scenario,
} from './the-template-module-step-check-stand-ins.ts';

//region The fixture folder

/**
 The fixture folder one run works in, which every run starts by emptying.
 */
export const THE_TEMPLATE_MODULE_STEP_CHECK_WORK: string = await useACheckFolder({
  name: 'template-module-step-check',
  place: 'template-module-step-check',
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
};

/**
 Write one scenario's stand-in trees and control files.

 @param work - the fixture folder one run works in, which this empties first

 @param scenario - what the run starts from

 @returns the stand-in `/sys` tree the step is handed

 @example
 ```ts
 await makeTrees({ work, scenario: { name: 'a fresh guest', files: { spl: '2.4.4-1', zfs: '2.4.4-1' } } });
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
  await Promise.all([
    mkdir(
      join(
        sys,
        'module',
      ),
      { recursive: true, },
    ),
    mkdir(
      join(
        root,
        'modinfo',
      ),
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
       The version the installed module file states.
       */
      const version = scenario.files?.[name];
      if (version !== undefined) {
        await writeFile(
          join(
            root,
            'modinfo',
            `${name}.version`,
          ),
          version,
        );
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
    },),
  );
  if (scenario.files
    ?.zfs
    !== undefined) {
    await writeFile(
      join(
        root,
        'modinfo',
        'zfs.filename',
      ),
      MODULE_FILE,
    );
  }
  /**
   The version each fresh load comes up as, when a scenario names one.
   */
  const {loadedVersions} = scenario;
  if (loadedVersions !== undefined) {
    await mkdir(
      join(
        root,
        'loaded-versions',
      ),
      { recursive: true, },
    );
    await Promise.all(
      ([
        'spl',
        'zfs',
      ] as const).map(async function writeLoadedVersion(name: 'spl' | 'zfs',): Promise<void> {
        /**
         The version a fresh load of this module comes up as.
         */
        const version = loadedVersions[name];
        if (version !== undefined) {
          await writeFile(
            join(
              root,
              'loaded-versions',
              name,
            ),
            version,
          );
        }
      },),
    );
  }
  if (scenario.unreadable !== undefined) {
    await writeFile(
      join(
        root,
        'modinfo',
        `${scenario.unreadable}.version.unreadable`,
      ),
      '',
    );
  }
  if (scenario.modprobe !== undefined) {
    await writeFile(
      join(
        root,
        'modprobe',
      ),
      scenario.modprobe,
    );
  }
  return {
    root,
    sys,
  };
}

//endregion The stand-in trees

//region Running the step

/**
 Run the template module step once against one scenario's trees.

 @param trees - the stand-in `/sys` tree the step is handed

 @param homeFolder - the check's own home and folders, which the shell is given

 @returns what the step printed, what it ran and what it left loaded

 @example
 ```ts
 await runTemplateModuleStep({ trees, homeFolder });
 ```
 */
export function runTemplateModuleStep({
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
    ...STAND_INS,
    ...loadTheTemplateModuleStep({
      label: 'check',
      release: TEMPLATE_RELEASE,
      sysDirectory: trees.sys,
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
