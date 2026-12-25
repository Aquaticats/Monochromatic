/**
 Starts the property campaign in the bounded Node container, for the `fuzz`
 and `smoke` tasks.

 The container mounts the repository read-only, the pnpm store read-only at
 its host path, and `dist/fuzz-failure` writable for replay records. `fuzz`
 accepts `--round-runs <runs>` and `--rounds <rounds>`; omitting `--rounds`
 runs until someone stops it. `smoke` passes `--rounds <rounds>` so the
 campaign ends by itself.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { mkdir, } from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { pathToFileURL, } from 'node:url';
import { parseArgs, } from 'node:util';

//region Container bounds

/**
 Container bounds for the campaign's Node process.
 */
const NODE_CONTAINER_BOUND = {
  cpus: 2,
  memory: '2g',
  pidsLimit: 512,
} as const;

/**
 Shape of the shared container-limit helper module.
 */
type ContainerLimitModule = {
  readonly containerLimitArguments: (bounds: typeof NODE_CONTAINER_BOUND,) => readonly string[];
};

/**
 Shape of the shared pnpm-store mount helper module.
 */
type PnpmStoreMountModule = {
  readonly pnpmStoreMountArguments: () => readonly string[];
};

/**
 Check that a loaded module exports the shared container-limit helper.

 @param loaded - Dynamically imported module value.

 @returns Whether the value has a callable `containerLimitArguments`.

 @example
 ```ts
 if (!isContainerLimitModule(loaded,)) throw new Error('missing helper');
 ```
 */
function isContainerLimitModule(loaded: unknown,): loaded is ContainerLimitModule {
  return ((typeof loaded) === 'object')
    && (loaded !== null)
    && ('containerLimitArguments' in loaded)
    && ((typeof loaded.containerLimitArguments) === 'function');
}

/**
 Check that a loaded module exports the shared pnpm-store mount helper.

 @param loaded - Dynamically imported module value.

 @returns Whether the value has a callable `pnpmStoreMountArguments`.

 @example
 ```ts
 if (!isPnpmStoreMountModule(loaded,)) throw new Error('missing helper');
 ```
 */
function isPnpmStoreMountModule(loaded: unknown,): loaded is PnpmStoreMountModule {
  return ((typeof loaded) === 'object')
    && (loaded !== null)
    && ('pnpmStoreMountArguments' in loaded)
    && ((typeof loaded.pnpmStoreMountArguments) === 'function');
}

//endregion Container bounds

//region Command line

/**
 This process's argument vector.
 */
const { argv, } = process;

/**
 Words the task forwarded after its command.
 */
const forwardedArgs = argv.slice(2,);

/**
 Where a literal separator stands among the forwarded words, or -1 when absent.
 */
const separatorAt = forwardedArgs.indexOf('--',);

/**
 Forwarded words with any literal separator removed.
 */
const args = (separatorAt === (-1))
  ? forwardedArgs
  : [
    ...forwardedArgs.slice(
      0,
      separatorAt,
    ),
    ...forwardedArgs.slice(separatorAt + 1,),
  ];

/**
 Command-line flags the task forwards to this script.
 */
const { values, } = parseArgs({
  args,
  options: {
    'round-runs': { type: 'string', },
    rounds: { type: 'string', },
  },
  strict: true,
  allowPositionals: false,
});

/**
 Runs per property per round; the campaign validates the value.
 */
const roundRuns = (values['round-runs'] ?? '10000').trim();

/**
 Requested number of rounds, or undefined when the task asks for none.
 */
const { rounds, } = values;

//endregion Command line

//region Container start

/**
 Package root, the tasks' working directory.
 */
const packageRoot = process.cwd();

/**
 Repository root, three directories above this package.
 */
const repoRoot = resolve(
  packageRoot,
  '../../..',
);

/**
 Writable mount receiving replay records.
 */
const failureDir = join(
  packageRoot,
  'dist',
  'fuzz-failure',
);

await mkdir(
  failureDir,
  { recursive: true, },
);

/**
 Node version whose major number tags the container image.
 */
const { node: nodeVersion, } = process.versions;

/**
 Node major version for the container image tag.
 */
const [nodeMajor = '',] = nodeVersion.split('.',);

/**
 Path of the shared container-limit helper beside this package.
 */
const containerLimitModulePath = resolve(
  packageRoot,
  '../../container-limit/core/src/index.ts',
);

/**
 URL of the shared container-limit helper module.
 */
const containerLimitModuleUrl = pathToFileURL(containerLimitModulePath,);

/**
 Dynamically imported container-limit helper module.
 */
const containerLimitModule: unknown = await import(containerLimitModuleUrl.href,);

if (!isContainerLimitModule(containerLimitModule,))
  throw new Error('container-limit core exports no containerLimitArguments function',);

/**
 Path of the shared pnpm-store mount helper beside this package.
 */
const pnpmStoreModulePath = resolve(
  packageRoot,
  '../../test-harness/core-matrix/src/pnpm-store-mount.ts',
);

/**
 URL of the shared pnpm-store mount helper module.
 */
const pnpmStoreModuleUrl = pathToFileURL(pnpmStoreModulePath,);

/**
 Dynamically imported pnpm-store mount helper module.
 */
const pnpmStoreModule: unknown = await import(pnpmStoreModuleUrl.href,);

if (!isPnpmStoreMountModule(pnpmStoreModule,))
  throw new Error('test-harness core-matrix exports no pnpmStoreMountArguments function',);

// DEEPMERGE_FUZZ_TARGET (src/target.ts) may point outside the repo, e.g. at a
// fork build; forward it as an absolute path and mount its directory read-only.
/**
 Target override passed into the container, when set.
 */
const { DEEPMERGE_FUZZ_TARGET: override, } = process.env;

/**
 Mount and environment arguments forwarding the target override, if any.
 */
const targetArgs = ((override === undefined) || (override === ''))
  ? []
  : [
    '--volume',
    `${dirname(resolve(override,),)}:${dirname(resolve(override,),)}:ro`,
    '--env',
    `DEEPMERGE_FUZZ_TARGET=${resolve(override,)}`,
  ];

/**
 Environment arguments passing the requested round count when one is given.
 */
const roundsArgs = ((rounds === undefined) || (rounds === ''))
  ? []
  : [
    '--env',
    `DEEPMERGE_FUZZ_ROUNDS=${rounds}`,
  ];

/**
 Campaign container process.
 */
const child = spawn(
  'podman',
  [
    'run',
    ...containerLimitModule.containerLimitArguments(NODE_CONTAINER_BOUND,),
    '--rm',
    '--init',
    '--security-opt',
    'label=disable',
    '--volume',
    `${repoRoot}:${repoRoot}:ro`,
    ...pnpmStoreModule.pnpmStoreMountArguments(),
    '--volume',
    `${failureDir}:${failureDir}:rw`,
    ...targetArgs,
    '--workdir',
    packageRoot,
    '--env',
    `DEEPMERGE_FUZZ_ROUND_RUNS=${roundRuns}`,
    '--env',
    `DEEPMERGE_FUZZ_FAILURE_DIR=${failureDir}`,
    ...roundsArgs,
    `docker.io/library/node:${nodeMajor}-slim`,
    'node',
    'src/campaign.ts',
  ],
  { stdio: 'inherit', },
);

/**
 Exit status and signal of the campaign container.
 */
const closed: readonly unknown[] = await once(
  child,
  'exit',
);

/**
 Exit code of the campaign container.
 */
const [code,] = closed;

if (code !== 0)
  throw new Error(`Fuzz campaign container exited with ${String(code,)}; see ${failureDir}`,);

//endregion Container start
