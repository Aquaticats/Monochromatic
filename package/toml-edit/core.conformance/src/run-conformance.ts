/**
 Run the upstream `toml-test` suite against this package's decode and encode
 adapters for TOML 1.0 and 1.1.

 The runner is resolved from the latest GitHub release by
 `./runner-release.ts` and cached under `node_modules/.monochromatic/toml-test`
 after its SHA-256 digest is verified. The runtime package is built first so
 the adapters import its built entry, and any nonzero runner exit fails
 the task.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  join,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';

import { resolveRunnerBinary, } from './runner-release.ts';

//region Names, paths and bounds

/**
 Repository root four levels above this package's `src` folder.
 */
const REPOSITORY_ROOT = fileURLToPath(
  new URL(
    '../../../../',
    import.meta.url,
  ),
);

/**
 Source folder holding the two adapter entry points.
 */
const ADAPTER_DIRECTORY = join(
  REPOSITORY_ROOT,
  'package',
  'toml-edit',
  'core.conformance',
  'src',
);

/**
 Source entry of the mise-free task CLI, used to build the runtime package the
 adapters import.
 */
const TASK_CLI_ENTRY = join(
  REPOSITORY_ROOT,
  'package',
  'monorepo-task',
  'cli',
  'src',
  'run.ts',
);

/**
 Task that builds the runtime package before the adapters import its artifact.
 */
const RUNTIME_BUILD_TASK = '//package/toml-edit/core:build';

/**
 TOML adapter selector and matching `toml-test` version label for each run.
 */
const TOML_VERSIONS: readonly {
  readonly adapterVersion: string;
  readonly runnerVersion: string;
}[] = [
  {
    adapterVersion: '1.0',
    runnerVersion: '1.0',
  },
  {
    adapterVersion: '1.1',
    runnerVersion: '1.1',
  },
];

/**
 Per-case timeout passed to the runner, because each case starts a fresh Node
 adapter process.
 */
const RUNNER_CASE_TIMEOUT = '30s';

/**
 Deadline for one child program run in milliseconds.
 A full TOML 1.0 and 1.1 conformance run took 50 s locally on 2026-12-17;
 ten minutes leaves room for a slower runner without waiting forever.
 */
const PROGRAM_TIMEOUT_MILLISECONDS = 600_000;

/**
 Environment shared by every runner call: silence the package's CRLF warning
 and any mise shim warning so clean adapter runs keep standard error empty.
 */
const RUNNER_ENVIRONMENT: NodeJS.ProcessEnv = {
  ...process.env,
  MISE_LOG_LEVEL: 'error',
  MONOCHROMATIC_WARN: 'false',
};

//endregion Names, paths and bounds

//region Child processes and runner calls

/**
 Run one child program with inherited streams and reject when it ends nonzero
 or cannot start.

 @param program - executable to start

 @param argumentWords - arguments passed to the program

 @param environment - environment for the child

 @param label - run label used in the thrown diagnostic

 @throws When the program cannot start or ends nonzero
 */
async function runProgram({
  program,
  argumentWords,
  environment,
  label,
}: {
  readonly program: string;
  readonly argumentWords: readonly string[];
  readonly environment: NodeJS.ProcessEnv;
  readonly label: string;
},): Promise<void> {
  /**
   Child process with inherited standard streams.
   */
  const child = spawn(
    program,
    [...argumentWords,],
    {
      stdio: 'inherit',
      env: environment,
      timeout: PROGRAM_TIMEOUT_MILLISECONDS,
    },
  );
  /**
   Child close event arguments: its exit status and terminating signal.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  /**
   Exit status reported by the close event.
   */
  const [status] = closed;
  if (((typeof status) !== 'number') || (status !== 0))
    throw new Error(`toml-test conformance: ${label} failed with status ${String(status,)}`,);
}

/**
 Build the runtime package whose built entry the adapters import.

 @throws When the build exits nonzero or cannot start
 */
async function buildRuntimePackage(): Promise<void> {
  await runProgram({
    program: process.execPath,
    argumentWords: [
      TASK_CLI_ENTRY,
      RUNTIME_BUILD_TASK,
    ],
    environment: {
      ...process.env,
      TASK_CLI_CHILD: '1',
    },
    label: 'runtime build',
  },);
}

/**
 Run the decoder and encoder adapters for one TOML version.

 @param runnerPath - cached runner executable

 @param adapterVersion - version label passed to the adapter

 @param runnerVersion - version label passed to the runner
 */
async function runVersion({
  runnerPath,
  adapterVersion,
  runnerVersion,
}: {
  readonly runnerPath: string;
  readonly adapterVersion: string;
  readonly runnerVersion: string;
},): Promise<void> {
  console.log(`toml-test conformance: TOML ${runnerVersion}`,);
  await runProgram({
    program: runnerPath,
    argumentWords: [
      'test',
      `-decoder=node ${join(
        ADAPTER_DIRECTORY,
        'decode.ts',
      )} ${adapterVersion}`,
      `-encoder=node ${join(
        ADAPTER_DIRECTORY,
        'encode.ts',
      )} ${adapterVersion}`,
      `-toml=${runnerVersion}`,
      `-timeout=${RUNNER_CASE_TIMEOUT}`,
    ],
    environment: RUNNER_ENVIRONMENT,
    label: `TOML ${runnerVersion}`,
  },);
}

//endregion Child processes and runner calls

await buildRuntimePackage();
/**
 Cached runner executable for this run.
 */
const runnerPath = await resolveRunnerBinary();
await runProgram({
  program: runnerPath,
  argumentWords: ['version',],
  environment: RUNNER_ENVIRONMENT,
  label: 'version',
},);
await Promise.all(
  TOML_VERSIONS.map(
    /**
     Runs one TOML version's decoder and encoder cases.

     @param version - adapter and runner version labels for one TOML version

     @returns completion of that version's runner calls
     */
    async function runTomlVersion(version,) {
      await runVersion({
        runnerPath,
        ...version,
      },);
    },
  ),
);
console.log('toml-test conformance: all decoder, encoder, and invalid cases passed for 1.0 and 1.1',);
