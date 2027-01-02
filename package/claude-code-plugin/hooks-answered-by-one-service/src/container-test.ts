/**
 One real run in a container whose init is a system manager and whose account has a user manager: install the hooks service,
 ask a question over its address, replace its bundle and see the next question start a new process, kill that process and see
 the next question start another, then uninstall and find no unit file left.

 The container is disposable and capped, and its manager is its own; nothing here asks this computer's user manager anything.
 The image is the CachyOS base image the host processor runs, and the Node runtime inside is the release `chromapm.lock.json`
 pins, downloaded and checked by its sha256 as a matrix cell does.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  findRepositoryRoot,
  artifactOf,
} from './container-test-repository-root.ts';
import {
  PODMAN_BOUND_MILLISECONDS,
  requireSuccess,
  runOnHost,
} from './container-test-host-commands.ts';
import { runContainerProof, } from './container-test-exec-proof.ts';
import {
  podmanProgram,
  searchPathWithOnePodman,
} from './container-test-podman-program.ts';
import {
  CONTAINER_CHECKOUT,
  CONTAINER_HOME,
  CONTAINER_PACKAGE,
  stagedCheckoutOf,
} from './container-test-staged-checkout.ts';
import { CONTAINER_SCRIPT, } from './container-proof-script.ts';
import { SERVICE_PORT, } from './service-units.ts';

/**
 The machine id file the container mounts read-only, made up so no host identifier is used.
 */
const MADE_UP_MACHINE_ID = '00000000000000000000000000000001';

/**
 The CPUs the proof container gets.
 */
const CONTAINER_CPUS = 2;

/**
 The memory the proof container gets.
 */
const CONTAINER_MEMORY = '1g';

/**
 The process and thread limit the proof container gets.
 */
const CONTAINER_PIDS_LIMIT = 1_024;

/**
 The block I/O weight the proof container gets.
 */
const CONTAINER_BLOCK_IO_WEIGHT = 10;

/**
 Runs the whole container proof once and removes its container and scratch folder.

 @throws Error when any step does not reach what the proof needs

 @example
 ```ts
 await runProof();
 ```
 */
async function runProof(): Promise<void> {
  /**
   The repository root, from the package folder Pants starts this script in.
   */
  const repositoryRoot = await findRepositoryRoot({ start: process.cwd(), },);
  /**
   The package folder this script lives in.
   */
  const packageFolder = join(
    repositoryRoot,
    'package',
    'claude-code-plugin',
    'hooks-answered-by-one-service',
  );
  /**
   The image the host processor runs, resolved by the repository's own command.
   */
  const imageAnswer = await runOnHost({
    program: 'node',
    args: [
      join(
        repositoryRoot,
        'package',
        'test-harness',
        'core-matrix',
        'src',
        'bin',
        'cachyos-image.ts',
      ),
      '--image-name',
      'package/claude-code-plugin/hooks-answered-by-one-service',
    ],
    timeoutMilliseconds: 30_000,
  },);
  requireSuccess({
    what: 'resolving the CachyOS image',
    answer: imageAnswer,
  },);
  /**
   The image reference.
   */
  const image = imageAnswer.stdout
    .trim();
  /**
   The tool lock, whose Node artifact the container installs.
   */
  const lock = JSON.parse(await readFile(
    join(
      repositoryRoot,
      'chromapm.lock.json',
    ),
    'utf8',
  ),) as unknown;
  /**
   The pinned Node release the container installs.
   */
  const nodeArtifact = artifactOf({ lock, },);
  await mkdir(
    scratchRoot(),
    { recursive: true, },
  );
  /**
   The proof's own scratch folder, removed when the run ends.
   */
  const folder = await mkdtemp(join(
    scratchRoot(),
    'hooks-service-container-',
  ),);
  /**
   Removes the proof's scratch folder when the run ends.
   */
  await using _scratchCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        folder,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
  /**
   The machine id file mounted into the container.
   */
  const identityFile = join(
    folder,
    'machine-id',
  );
  await writeFile(
    identityFile,
    MADE_UP_MACHINE_ID,
    'utf8',
  );
  /**
   The checkout staged on the host and copied into the container.
   */
  const stagedCheckout = await stagedCheckoutOf({
    folder,
    packageFolder,
  },);
  /**
   The container's unique name.
   */
  const container = `hooks-service-container-${String(process.pid,)}-${String(Date.now(),)}`;
  /**
   The in-container script with this run's paths and Node artifact filled in.
   */
  const script = CONTAINER_SCRIPT
    .replaceAll(
    '%HOME%',
    CONTAINER_HOME,
    )
    .replaceAll(
    '%CHECKOUT%',
    CONTAINER_CHECKOUT,
    )
    .replaceAll(
    '%PACKAGE%',
    CONTAINER_PACKAGE,
    )
    .replaceAll(
    '%PORT%',
    String(SERVICE_PORT,),
    )
    .replaceAll(
    '%NODE_URL%',
    nodeArtifact.url,
    )
    .replaceAll(
    '%NODE_SHA%',
    nodeArtifact.sha256,
    );
  /**
   The podman program this proof runs.
   */
  const podman = await podmanProgram();
  /**
   The environment every podman call gets, with one podman entry on its search path.
   */
  const podmanEnvironment = {
    PATH: await searchPathWithOnePodman({ podman, },),
  };
  /**
   Removes the proof's container when the run ends.
   */
  await using _containerCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await runOnHost({
        program: podman,
        environment: podmanEnvironment,
        args: [
          'rm',
          '--force',
          '--time=0',
          container,
        ],
      },);
    },
  };
  /**
   What starting the container answered.
   */
  const started = await runOnHost({
    program: podman,
    environment: podmanEnvironment,
    args: [
      'run',
      '--detach',
      '--name',
      container,
      '--user=0',
      `--cpus=${String(CONTAINER_CPUS,)}`,
      `--memory=${CONTAINER_MEMORY}`,
      `--pids-limit=${String(CONTAINER_PIDS_LIMIT,)}`,
      `--blkio-weight=${String(CONTAINER_BLOCK_IO_WEIGHT,)}`,
      '--systemd=always',
      '--security-opt=label=disable',
      `--mount=type=bind,source=${identityFile},destination=/etc/machine-id,readonly`,
      `--mount=type=bind,source=${stagedCheckout},destination=/mnt/staged,readonly`,
      '--entrypoint=/usr/lib/systemd/systemd',
      image,
    ],
  },);
  requireSuccess({
    what: 'starting the container',
    answer: started,
  },);
  /**
   What the in-container proof answered and printed.
   */
  const proof = await runContainerProof({
    podman,
    environment: podmanEnvironment,
    container,
    script,
    timeoutMilliseconds: PODMAN_BOUND_MILLISECONDS,
  },);
  process.stdout
    .write(proof.stdout,);
  if (proof.stderr !== '') {
    process.stderr
      .write(proof.stderr,);
  }
  requireSuccess({
    what: 'the container proof',
    answer: proof,
  },);
  if (!proof.stdout
    .includes('PASS',)) {
    throw new Error(`the container proof printed no PASS line: ${proof.stdout}`,);
  }
}

await runProof();
