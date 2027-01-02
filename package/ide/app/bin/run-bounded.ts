// What: the one bounded podman argv every IDE task runs, built from the container bound, the read-only root clippy
// config, the work directory, and the image.
// Why: the argv used to be copied into every task body, so a mount, env, or limit change had to be made in thirty-six
// places, and a missed copy only showed up when the task ran. The gpu arguments and the clippy config path live here for
// the same reason. The pure argv builder is tested in run-bounded.test.ts with node:test.
import type { ExecFileSyncOptions } from 'node:child_process';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
import { execFileProcess } from './async-child-process.ts';
import { gpuArguments } from './gpu-arguments.ts';
import type { ContainerBounds } from './container-bounds.ts';
import { pathDependencyVolumeArguments } from '../../../container-limit/core/src/crate-path-dependency-mounts.ts';

/**
 Run one file process for the default bounded executor.

 @param command - The program to run.

 @param args - The program arguments.

 @param options - The process options.

 @returns The process result.

 @internal
 */
async function executeProcess({
  command,
  args,
  options
}: {
  readonly command: string;
  readonly args: readonly string[];
  readonly options: ExecFileSyncOptions
}): Promise<unknown> {
  return (await execFileProcess({
    program: command,
    args,
    options
  }));
}

/**
 Limits and environment a run needs from the container bound.
 */
export type BoundedContainerLimits = Pick<ContainerBounds, 'limitArguments' | 'environmentArguments'>;

/**
 Everything one bounded argv is built from.

 - image - image the task runs in, already selected for the release or default build
 
 - containerLimits - limit and environment arguments from the container bound
 
 - rootClippyConfig - host path of the repository-root clippy.toml, mounted read-only

 - rootRustfmtConfig - host path of the repository-root rustfmt.toml, mounted read-only

 - workDirectory - host directory mounted at /work
 
 - network - whether the run reaches the network, off unless a task needs it
 
 - gpu - whether the run takes the host GPU's device arguments
 
 - command - command and arguments inside the container
 */
export type BoundedRun = {
  readonly image: string;
  readonly containerLimits: BoundedContainerLimits;
  readonly rootClippyConfig: string;
  readonly rootRustfmtConfig: string;
  readonly workDirectory: string;
  readonly network?: boolean;
  readonly gpu?: boolean;
  readonly command?: readonly string[];
};


/**
 The folder inside the `ide-cargo` volume where Cargo keeps what it compiled for one work directory.

 Every worktree is mounted at `/work`, and Cargo tells packages apart by their path and file times. With one folder for
 all of them, a run took what another worktree had just compiled: on 2027-01-02 a test run of one worktree passed with
 the program of another, in which the tests asked for did not exist. On the host Cargo names the folder after the
 workspace path itself (`{workspace-path-hash}`), which inside the container is the same for all.

 @param workDirectory - host directory mounted at `/work`

 @returns absolute path inside the container
 */
function buildFolderInContainer(workDirectory: string,): string {
  /**
   Names the host folder in characters a path may hold, and two folders never the same.
   */
  const nameOfTheHostFolder = createHash('sha256',)
    .update(resolve(workDirectory,),)
    .digest('hex',);
  return `/cargo/build/${nameOfTheHostFolder}`;
}

/**
 Build the podman argv of one bounded container run.


 @returns podman arguments, ready for `execFileSync('podman', arguments)`
 
 @param image - image, bound, clippy config, work directory, switches, and command
 
 @param containerLimits - The containerLimits field of the options.
 
 @param rootClippyConfig - The rootClippyConfig field of the options.

 @param rootRustfmtConfig - The rootRustfmtConfig field of the options.

 @param workDirectory - The workDirectory field of the options.

 @param network - The network field of the options.
 
 @param gpu - The gpu field of the options.
 
 @param command - The command field of the options.
 
 @internal
 */
export function boundedArguments({
  image,
  containerLimits,
  rootClippyConfig,
  rootRustfmtConfig,
  workDirectory,
  network = false,
  gpu = false,
  command = [],
}: BoundedRun,): string[] {
  return [
    'run',
    '--rm',
    ...(network ? [] : ['--network=none',]),
    ...(gpu ? gpuArguments : []),
    ...containerLimits.limitArguments,
    '--security-opt',
    'label=disable',
    '--volume',
    `${workDirectory}:/work`,
    ...pathDependencyVolumeArguments({
      crateFolder: workDirectory,
      containerCrateFolder: '/work',
      repositoryRoot: resolve(
        workDirectory,
        '../../..',
      ),
      mounts: [{
        hostFolder: 'package/ide/app',
        containerFolder: '/work',
      },],
    },),
    '--volume',
    'ide-cargo:/cargo',
    // The repository-root clippy.toml holds the fleet-wide disallowed-methods ban that [lints.clippy] only activates.
    // It is mounted read-only outside /work and named by CLIPPY_CONF_DIR: a mount over /work/clippy.toml would leave an
    // empty clippy.toml in the package directory on the host. Host clippy finds the file in an ancestor directory.
    '--volume',
    `${rootClippyConfig}:/clippy-conf/clippy.toml:ro`,
    '--env',
    'CLIPPY_CONF_DIR=/clippy-conf',
    // The repository-root rustfmt.toml decides the layout of every crate. rustfmt searches upward from each source
    // file in /work, so this mount at / is found; a mount over /work/rustfmt.toml would leave an empty file in the
    // package directory on the host.
    '--volume',
    `${rootRustfmtConfig}:/rustfmt.toml:ro`,
    '--workdir',
    '/work',
    '--env',
    `CARGO_BUILD_BUILD_DIR=${buildFolderInContainer(workDirectory,)}`,
    ...containerLimits.environmentArguments,
    '--env',
    'SLINT_EMIT_DEBUG_INFO=1',
    '--env',
    'HELIX_RUNTIME=/work/target/debug/runtime',
    image,
    ...command,
  ];
}

/**
 Runs one podman argv and returns what the command printed; the injected form lets a test read the argv instead of running a container.
 */
export type BoundedExecutor = ({
  command,
  args,
  options
}: {
  readonly command: string;
  readonly args: readonly string[];
  readonly options: ExecFileSyncOptions
}) => unknown;

/**
 Build the run helpers one task body uses.


 @returns `runBounded`, which runs one podman argv, and `runCargo`, which runs cargo inside it
 
 @param image - image, bound, clippy and rustfmt configs, work directory, and an optional executor for tests
 
 @param containerLimits - The containerLimits field of the options.

 @param rootClippyConfig - The rootClippyConfig field of the options.

 @param rootRustfmtConfig - The rootRustfmtConfig field of the options.

 @param workDirectory - The workDirectory field of the options.

 @param execute - The execute field of the options.
 
 @internal
 */
export function createRunBounded({
  image,
  containerLimits,
  rootClippyConfig,
  rootRustfmtConfig,
  workDirectory = process.cwd(),
  execute = executeProcess,
}: {
  readonly image: string;
  readonly containerLimits: BoundedContainerLimits;
  readonly rootClippyConfig: string;
  readonly rootRustfmtConfig: string;
  readonly workDirectory?: string;
  readonly execute?: BoundedExecutor;
},): {
  readonly runBounded: (options: {
    readonly args: readonly string[];
    readonly network?: boolean;
    readonly gpu?: boolean
  } & ExecFileSyncOptions) => unknown;
  readonly runCargo: (options: {
    readonly args: readonly string[];
    readonly network?: boolean;
    readonly gpu?: boolean
  } & ExecFileSyncOptions) => unknown;
} {
  /**
   Run one command inside a bounded container.
   
   @param args - command and arguments inside the container
   
   @param network - network and gpu switches plus the executor options the caller passes through
   
   @param gpu - The gpu field of the options.
   
   @returns The runBounded result.
   */
  function runBounded({
    args,
    network = false,
    gpu = false,
    ...options
  }: {
    readonly args: readonly string[];
    readonly network?: boolean;
    readonly gpu?: boolean
  } & ExecFileSyncOptions): unknown {
    return execute({
      command: 'podman',
      args: boundedArguments({
        image,
        containerLimits,
        rootClippyConfig,
        rootRustfmtConfig,
        workDirectory,
        network,
        gpu,
        command: args,
      }),
      options: {
        stdio: 'inherit',
        ...options,
      },
    });
  }

  /**
   Run cargo inside a bounded container.
   
   @param args - cargo arguments
   
   @param network - whether the run reaches the network
   
   @param gpu - whether the run takes the host GPU's device arguments
   
   @returns The runCargo result.
   */
  function runCargo({
    args,
    network = false,
    gpu = false,
    ...options
  }: {
    readonly args: readonly string[];
    readonly network?: boolean;
    readonly gpu?: boolean
  } & ExecFileSyncOptions): unknown {
    return runBounded({
      args: [
        'cargo',
        ...args,
      ],
      network,
      gpu,
      ...options,
    });
  }

  return {
    runBounded,
    runCargo,
  };
}
