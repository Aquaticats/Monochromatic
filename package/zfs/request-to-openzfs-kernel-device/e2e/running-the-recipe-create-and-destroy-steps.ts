// Running the recipe's own create and destroy steps as child programs, so several guests are made and removed side by side.
//
// What:  starts `run-fixture.ts create` or `run-fixture.ts destroy` with this run's options through asynchronous
//        `spawn`, captures the child's output in the step's log, and throws its own error when it exits nonzero.
// Why programs: the recipe's create step keeps its own failed-create removal and name refusal, and its destroy step
//        keeps its own name refusal; starting them as child programs frees this process's event loop so several
//        guests' creates and destroys overlap instead of running one after another.

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  open,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  trackChildProgram,
} from './the-suite-ends-its-machines-when-stopped.ts';
import {
  trackChildThatEndsWithTheArchive,
} from './tracked-child-programs.ts';

//region Constants

/**
 The recipe entry point the child program runs.
 */
const RUN_FIXTURE = join(
  import.meta.dirname,
  'run-fixture.ts',
);

/**
 The mode every child-program log is written with.
 */
const LOG_FILE_MODE = 0o600;

//endregion Constants

//region Option words

/**
 The option words that rebuild this run's options in the child recipe program.

 @param options - the run's options

 @returns the words after the child's step word

 @example
 ```ts
 recipeProgramOptionWords(options);
 ```
 */
function recipeProgramOptionWords(options: Options,): readonly string[] {
  /**
   The virtual machine needs the child program forwards.
   */
  const { vmNeeds, } = options;
  return [
    '--backend',
    options.backend
      .kind,
    '--name',
    options.name,
    '--log-dir',
    options.logDir,
    '--crate',
    options.crate,
    '--wrapper-repository',
    options.wrapperCrate,
    ...(options.keepGuest ? ['--keep-guest',] : []),
    ...((options.addTestsBuildDir === undefined) ? [] : [
      '--add-tests-build-dir',
      options.addTestsBuildDir,
    ]),
    ...((options.includeJoined === undefined) ? [] : ['--include-joined',]),
    ...((options.image === undefined) ? [] : [
      '--image',
      options.image,
    ]),
    ...((options.guestImage === undefined) ? [] : [
      '--guest-image',
      options.guestImage,
    ]),
    ...((options.vcpus === undefined) ? [] : [
      '--vcpus',
      options.vcpus,
    ]),
    ...((options.memoryGiB === undefined) ? [] : [
      '--memory',
      options.memoryGiB,
    ]),
    ...vmNeeds.flatMap(function needWords(need: string,): readonly string[] {
      return [
        '--needs-vm',
        need,
      ];
    },),
    ...((options.deleteAfter === undefined) ? [] : [
      '--delete-after',
      options.deleteAfter,
    ]),
    ...((options.kernelRelease === undefined) ? [] : [
      '--kernel-release',
      options.kernelRelease,
    ]),
    ...((options.rental === undefined) ? [] : [
      '--rental',
      options.rental,
    ]),
    ...((options.quotaWaitSeconds === undefined) ? [] : [
      '--quota-wait-seconds',
      options.quotaWaitSeconds,
    ]),
  ];
}

//endregion Option words

//region Running one child step

/**
 Run one recipe step as a child program and throw what its log said when it exits nonzero.

 @param options - the run's options

 @param step - the recipe step word

 @param logName - log file name under the run's log directory

 @throws Error naming the step, guest, status and the child's output when it exits nonzero

 @example
 ```ts
 await runRecipeStepAsAProgram({ options, step: 'create', logName: 'step10-create-program.log' });
 ```
 */
export async function runRecipeStepAsAProgram({
  options,
  step,
  logName,
  endsWithArchive = true,
}: {
  readonly options: Options;
  readonly step: 'create' | 'destroy';
  readonly logName: string;
  /**
   Whether the child ends when the archive build fails, as the archive's own children do; a prewarmed guest's child
   keeps going so the guest it made can be destroyed after the archive fails.
   */
  readonly endsWithArchive?: boolean;
},): Promise<void> {
  /**
   The child program's log path.
   */
  const logPath = join(
    options.logDir,
    logName,
  );
  /**
   The child program's output log, held open for the child's two streams.
   */
  await using output = await open(
    logPath,
    'w',
    LOG_FILE_MODE,
  );
  /**
   The child program running this recipe step.
   */
  const child = spawn(
    process.execPath,
    [
      RUN_FIXTURE,
      step,
      ...recipeProgramOptionWords(options,),
    ],
    {
      stdio: [
        'ignore',
        output.fd,
        output.fd,
      ],
    },
  );
  trackChildProgram(child,);
  if (endsWithArchive)
    trackChildThatEndsWithTheArchive(child,);
  /**
   What the child's close event carried: its exit status first.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  if (closed[0] !== 0) {
    /**
     What the child wrote to its log.
     */
    const said = (await readFile(
      logPath,
      'utf8',
    ))
      .trim();
    throw new Error(
      `the recipe's ${step} step for '${options.name}' exited ${String(closed[0],)}${(said === '') ? '' : `: ${said}`}; see ${logName}`,
    );
  }
}

/**
 Create the guest through the recipe's own create step program.

 @param options - the run's options

 @throws Error when the create step exits nonzero

 @example
 ```ts
 await createTheGuestAsAProgram({ options });
 ```
 */
export async function createTheGuestAsAProgram({
  options,
  endsWithArchive = true,
}: {
  readonly options: Options;
  readonly endsWithArchive?: boolean;
},): Promise<void> {
  await runRecipeStepAsAProgram({
    options,
    step: 'create',
    logName: 'step10-create-program.log',
    endsWithArchive,
  },);
}

/**
 Destroy the guest through the recipe's own destroy step program.

 @param options - the run's options

 @throws Error when the destroy step exits nonzero

 @example
 ```ts
 await destroyTheGuestAsAProgram({ options });
 ```
 */
export async function destroyTheGuestAsAProgram({
  options,
  endsWithArchive = true,
}: {
  readonly options: Options;
  readonly endsWithArchive?: boolean;
},): Promise<void> {
  await runRecipeStepAsAProgram({
    options,
    step: 'destroy',
    logName: 'step10-destroy-program.log',
    endsWithArchive,
  },);
}

//endregion Running one child step
