/**
 The gate's own run on a machine that is not this workstation: the base image, the compile inside the test image, the
 suite and Clippy, each step printed with its length.

 The steps are the gate's own modules, in the order `native:test:container` runs them, and they are the reason a rented
 gate means what the workstation's gate means:

 - `bin/native-rented-gate-pid-namespace-controls.ts` runs the four controls that mount a procfs of a PID namespace of
   their own on the machine itself, outside the containers, before any container starts: the suite's container cannot run
   them, and the image it runs in states that they ran here
   (`doc/planning/cli-git-the-four-controls-the-gates-container-refuses-a-procfs-to-and-the-ways-to-run-them.md`,
   Option 1 of its Question 1);
 - `package/test-container/core/src/native-test-base.ts` pulls the CachyOS image this machine's CPU runs and builds the derived base under the
   `localhost/git-policy-native-test-base:<hash>` tag its own inputs name;
 - `bin/native-test-containerfile.ts` is the test image, built from that content-addressed base with the gate's own build
   bound and the host's seccomp profile with the two mount-number calls added;
 - the suite's container is started with the gate's own `podman run` arguments: the fixture tmpfs, no network, the
   syscall statement and the gate's container bounds, whose `--memory`, `--cpus` and `--pids-limit` are the ones this
   workstation measured;
 - Clippy runs in a container of its own from the repository's locked toolchain, after the suite rather than beside it,
   because this run bought one machine for the day and the suite is what it is for.

 The program ends with the gate's answer: zero only when the four PID-namespace controls, the suite and Clippy all passed.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  mkdir,
  mkdtemp,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  gateContainerArgumentsOf,
} from './native-gate-container-identity.ts';
import {
  fixtureRootArguments,
} from './native-gate-fixture-root.ts';
import {
  gateClippyToolchain,
} from './native-gate-clippy-toolchain.ts';
import {
  gateImageTagOf,
  nativeTestImageRepository,
} from './native-gate-image-tag.ts';
import {
  gateRunContainersOf,
} from './native-gate-run-containers.ts';
import {
  syscallProfileForTheGateContainers,
} from './native-gate-syscall-profile.ts';
import {
  diskWeightArguments,
} from './container-limits.ts';
import {
  buildTheTestImage,
  containerBoundsOf,
  ensureTheBase,
  pullTheBase,
} from './native-rented-gate-images.ts';
import {
  runThePidNamespaceControls,
} from './native-rented-gate-pid-namespace-controls.ts';
import {
  rentedGateStepDeadlineMilliseconds,
  stepOf,
} from './native-rented-gate-step.ts';
import { RENTED_MACHINE_ROOT, } from './native-rented-machine-prepare.ts';
import {
  runCommand,
} from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';

/**
 The folder this program's scratch folders are made in, under the machine root and never inside the tree it runs against.

 This program runs as root while the package's three TypeScript checks run as the machine's account beside it, so a
 scratch folder the program makes inside the tree is a folder the account's own programs cannot write. Measured on a
 rented gate machine on 2026-12-10: a scratch root at a folder named `.monochromatic` inside the account's node_modules,
 made here by `root`, left `package/git-policy/cli/node_modules/.monochromatic` standing `root:root 0755`, and each
 concurrent check's logger file sink answered `EACCES: permission denied` for that project directory for the whole gate
 (issue 6898,
 `doc/troubleshooting/a-root-run-gate-program-creates-a-folder-the-accounts-checks-cannot-write.md`).

 The machine root is the folder this machine keeps the gate's own logs and status in, which the account's checks never
 read, so a folder of root's work there costs the account nothing.
 */
export const GATE_SCRATCH_ROOT: string = `${RENTED_MACHINE_ROOT}/gate-scratch`;

/**
 The crate's own folder, found from this file so the run never depends on the directory it was started in.
 */
const CRATE_DIRECTORY: string = join(
  import.meta.dirname,
  '..',
);

/**
 A scratch folder of this run alone, made under a base folder this program's own default names.

 `mkdtemp` makes the folder, so two runs of this program on one machine never share one, and a run that ended without
 clearing its own folder leaves nothing a later run reads.

 @param base - the folder the run's own folder is made in, which a control names its own so nothing is written outside it

 @returns the whole path of the folder this run alone writes in

 @throws Error when the base folder cannot be made or the run's own folder cannot be made inside it

 @example
 ```ts
 const scratch = await scratchFolderOf({});
 ```
 */
export async function scratchFolderOf({ base = GATE_SCRATCH_ROOT, }: {
  readonly base?: string;
} = {},): Promise<string> {
  await mkdir(
    base,
    { recursive: true, },
  );
  return await mkdtemp(join(
    base,
    'run-',
  ),);
}

/**
 Whether this machine's kernel can set the disk-weight bound the gate's containers carry.

 Kernel 6.18.64 on Beam has no `CONFIG_BLK_CGROUP_IOCOST`, so `crun` refuses `--blkio-weight=10` with
 `open \`io.weight\` for writing: No such file or directory`. A probe container from the test image decides by the
 same runtime and flags the gate containers use, so a kernel with the file keeps the bound and a kernel without it
 starts its containers without that one bound. The measurement is in
 `doc/troubleshooting/crun-open-io-weight-fails-on-a-kernel-without-cgroup-io-weight.md`.

 @param image - image ID the probe container runs from

 @returns whether a container with the disk-weight arguments starts

 @example
 ```ts
 const available = await diskWeightIsAvailable({ image: built.image });
 ```
 */
async function diskWeightIsAvailable({ image }: { readonly image: string; },): Promise<boolean> {
  /**
   The probe's own result, whose nonzero status names the absent cgroup file.
   */
  const outcome = await runCommand({
    command: 'podman',
    args: [
      'run',
      '--rm',
      '--network=none',
      ...diskWeightArguments(),
      image,
      'true',
    ],
    allowFailure: true,
    capture: true,
  },);
  return outcome.status === 0;
}

/**
 One container's report, whose status is the status that container's program exited with.

 @param limits - the container's complete `podman run` limits, which the modules beside this one built

 @param args - the words after those limits: the image, and the command it runs

 @param name - the step's own name, as the report prints it

 @returns the report of that step

 @example
 ```ts
 const suite = await containerStepOf({ limits: bounds.suite, args: [image], name: 'suite' });
 ```
 */
async function containerStepOf({
  limits,
  args,
  name,
}: {
  readonly limits: readonly string[];
  readonly args: readonly string[];
  readonly name: string;
},): Promise<{ readonly status: number }> {
  return await stepOf({
    name,
    run: async function runTheContainer(): Promise<number> {
      return (await runCommand({
        command: 'podman',
        args: [
          'run',
          ...limits,
          ...args,
        ],
        allowFailure: true,
        deadlineMilliseconds: rentedGateStepDeadlineMilliseconds,
      },)).status ?? 1;
    },
  },);
}

/**
 Clippy's own container: the repository's locked toolchain mounted read-only, every target linted, warnings denied.

 @param image - the test image's ID, which Clippy runs from

 @param limits - Clippy's complete `podman run` limits

 @returns the report of the Clippy step

 @example
 ```ts
 const clippy = await clippyStepOf({ image, limits: bounds.clippy });
 ```
 */
async function clippyStepOf({
  image,
  limits,
}: {
  readonly image: string;
  readonly limits: readonly string[];
},): Promise<{ readonly status: number }> {
  /**
   The repository's locked Rust toolchain, whose sysroot the Clippy container mounts read-only.
   */
  const toolchain = await gateClippyToolchain({ startDirectory: CRATE_DIRECTORY, },);
  console.log(`The Clippy step runs the repository's locked Rust toolchain ${toolchain.toolchain}`,);
  return await containerStepOf({
    name: 'clippy',
    limits: [
      ...limits,
      '--security-opt',
      'label=disable',
      '--volume',
      `${toolchain.sysroot}:/toolchain:ro`,
      '--env',
      'PATH=/toolchain/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin',
      '--env',
      'RUSTC=/toolchain/bin/rustc',
      '--env',
      'RUSTDOC=/toolchain/bin/rustdoc',
    ],
    args: [
      image,
      '/toolchain/bin/cargo',
      'clippy',
      '--offline',
      '--locked',
      '--all-targets',
      '--',
      '-D',
      'warnings',
    ],
  },);
}

/**
 The status the four PID-namespace controls earned, as the step that runs them reports it.

 @returns zero when all four passed on the machine, one otherwise

 @example
 ```ts
 const status = await theFourPidNamespaceControlsStatus();
 ```
 */
async function theFourPidNamespaceControlsStatus(): Promise<number> {
  /**
   What the step answered, whose status is the four controls' own.
   */
  const outcome = await runThePidNamespaceControls({},);
  return outcome.status;
}

/**
 The gate's whole run on this machine, from the pull of the base to Clippy's status.

 @returns zero only when the suite and Clippy both passed, which is the gate's answer

 @example
 ```ts
 process.exitCode = await main();
 ```
 */
async function main(): Promise<number> {
  /**
   The scratch folder of this run, which stands under the machine root and never inside the tree.
   */
  const scratch = await scratchFolderOf({},);
  /**
   The four controls the suite's container cannot run, run on this machine first.

   The project's answer to that refusal is that the four run on the machine itself, outside the containers, so this is the
   gate's first step and not one inside a container: it costs the gate the fewest minutes when one of the four is broken,
   and its status is part of the gate's answer. A step that failed ends the gate here, because a red gate's suite would be
   an hour spent on a run that cannot publish; the step's own lines are already in the log, one per control.
   */
  const pidNamespaceControls = await stepOf({
    name: 'pid-namespace controls',
    run: theFourPidNamespaceControlsStatus,
  },);
  if (pidNamespaceControls.status !== 0) {
    console.log('the four PID-namespace controls did not all pass, so the gate fails before its suite container starts',);
    return 1;
  }
  /**
   The folder this run's own seccomp profile is written to, which the containers then carry.
   */
  const evidence = await mkdtemp(join(
    scratch,
    'evidence-',
  ),);
  /**
   The source snapshot image this run builds, tests and lints.
   */
  const testImage = `${nativeTestImageRepository}:${gateImageTagOf(process.env,)}`;
  /**
   The CachyOS base the registry holds now, which the pull reports.
   */
  const pulled = await pullTheBase();
  console.log(`The CachyOS base for this machine's CPU is ${pulled.cachyosImage}`,);
  /**
   The seccomp profile the gate's containers carry, and the statement that they allow the two mount-number calls.
   */
  const syscallProfile = await syscallProfileForTheGateContainers({ evidenceDirectory: evidence, },);
  for (const line of syscallProfile.lines)
    console.log(line,);
  /**
   The derived base's ID, whose build is a step of its own.
   */
  const base = await ensureTheBase({ pulled, },);
  /**
   The build context of the test image, which the build fills and then reads.
   */
  const context = await mkdtemp(join(
    scratch,
    'context-',
  ),);
  /**
   What the test image's build came to.
   */
  const built = await buildTheTestImage({
    base,
    context,
    testImage,
  },);
  if (built.kind === 'failed')
    return 1;
  /**
   Whether this machine's kernel exposes the disk-weight file the containers' shared bound needs.
   */
  const diskWeightAvailable = await diskWeightIsAvailable({ image: built.image, },);
  if (!diskWeightAvailable) {
    console.log(
      'this machine\'s kernel has no cgroup io.weight support (CONFIG_BLK_CGROUP_IOCOST), so the gate containers run without the disk weight bound',
    );
  }
  /**
   Each container's own `podman run` bounds, which are the gate's measured ones.
   */
  const bounds = containerBoundsOf({
    includeDiskWeight: diskWeightAvailable,
    syscallProfile,
  },);
  /**
   This run's own id, which every container's name carries, so a person reading the machine's `podman ps` sees the gate's
   names and stops only this run's containers.
   */
  const run = gateRunContainersOf({ evidenceDirectory: evidence, },);
  /**
   The suite's report, whose status is the gate's answer.
   */
  /**
   The suite container's own name and label, which this run's id carries and a listing of the machine's containers reads.
   */
  const { identity: suiteIdentity, } = run.suite;
  /**
   The suite's own step, whose status is the gate's first answer.
   */
  const suite = await containerStepOf({
    name: 'suite',
    limits: [
      ...gateContainerArgumentsOf({ identity: suiteIdentity, },),
      ...bounds.suite,
    ],
    args: [
      ...fixtureRootArguments(),
      built.image,
    ],
  },);
  /**
   Clippy's report, whose status is the gate's other answer.
   */
  /**
   Clippy's own name and label, which this run's id carries as the suite's does.
   */
  const { identity: clippyIdentity, } = run.clippy;
  /**
   Clippy's own step, whose status is the gate's other answer.
   */
  const clippy = await clippyStepOf({
    image: built.image,
    limits: [
      ...gateContainerArgumentsOf({ identity: clippyIdentity, },),
      ...bounds.clippy,
    ],
  },);
  return ((suite.status === 0) && (clippy.status === 0)) ? 0 : 1;
}

if (import.meta.main)
  process.exitCode = await main();
