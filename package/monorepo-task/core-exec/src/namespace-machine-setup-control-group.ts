/**
 The control-group half of `.github/actions/namespace-machine-setup`: on a Namespace machine whose `/sys/fs/cgroup` is
 mounted writable, it makes a control group of the job's own below `/sys/fs/cgroup`, gives it to the job's account, and
 moves every process of the machine's root group into a child of it.

 A Namespace machine has no systemd and starts every process in the root group `/`. Two things of the job's tests need
 more: a test that reads `/proc/<pid>/cgroup` refuses a process whose control group is `/` (the libvirt placement tests of
 `package/mvm/cli`), and the systemd a rootless Podman container starts as its first process needs a control group it may
 write `/init.scope` in (the automatic cleaning test of `package/podman-shadow/cli`). The kernel refuses to turn a
 controller on for the children of a group that still holds processes, so the root group is emptied first, then the
 controllers are turned on at the root and in the job's folder, while the job's processes live in its `worker` child.

 Imports only `node:` modules and sibling files that do, because the action runs right after checkout with the runner's
 Node and no installed dependencies.

 @module
 */

import { join, } from 'node:path';

import {
  failWith,
  runProgram,
  runProgramOrEnd,
  say,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';

//region The tree the step makes

/**
 Mount point of the unified control-group tree on a Linux machine.
 */
const CGROUP_MOUNT = '/sys/fs/cgroup';

/**
 Name of the job's own control group under the mount point.
 */
const JOB_GROUP_NAME = 'github-job';

/**
 Name of the child of the job's group that holds the job's processes: the group's folder itself must stay empty for
 its controllers to be turned on for its children.
 */
const WORKER_GROUP_NAME = 'worker';

/**
 The control-group files of a group that the job's account must be able to write: add processes and threads, and turn
 controllers on for children.
 */
const WRITABLE_GROUP_FILES: readonly string[] = [
  'cgroup.threads',
  'cgroup.procs',
  'cgroup.subtree_control',
];

/**
 Controllers to turn on for the job's group: the processors, disk, memory and process count the container limits and
 the systemd in a container write.
 */
const JOB_CONTROLLERS: readonly string[] = [
  'cpu',
  'io',
  'memory',
  'pids',
];

/**
 What writes to `cgroup.subtree_control` enable those controllers.
 */
const CONTROLLERS_TEXT = `${JOB_CONTROLLERS
  .map(function enable(controller: string,): string {
    return `+${controller}`;
  },)
  .join(' ',)}\n`;

/**
 How many passes the step makes over the processes left in the root group: a process can start or exit between reading
 the list and moving it, so an entry that fails is read again, and one list that still names processes after this many
 passes is refused by name.
 */
const MOVE_PASSES = 5;

//endregion The tree the step makes

//region Running privileged programs

/**
 Runs one program as root and answers what it printed and its status, for the reads and writes whose refusal is
 explained by the caller.

 @param file - Program to run as root

 @param args - Its arguments

 @param cwd - The checkout the step runs in

 @param input - Text for its standard input

 @returns The status and the two captured streams

 @example
 ```ts
 const { status, stdout, } = await asRootQuietly({ file: 'cat', args: ['/sys/fs/cgroup/cgroup.procs'], cwd: process.cwd(), },);
 ```
 */
async function asRootQuietly({
  file,
  args,
  cwd,
  input,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly input?: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await runProgram({
    file: 'sudo',
    args: [
      file,
      ...args,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd,
    ...(input === undefined ? {} : { input, }),
  },);
}

/**
 Runs one program as root, ending the step with its own status when it fails.

 @param file - Program to run as root

 @param args - Its arguments

 @param cwd - The checkout the step runs in

 @example
 ```ts
 await asRoot({ file: 'mkdir', args: ['--parents', '/sys/fs/cgroup/github-job/worker'], cwd: process.cwd(), },);
 ```
 */
async function asRoot({
  file,
  args,
  cwd,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
}): Promise<void> {
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      file,
      ...args,
    ],
    discardStderr: false,
    cwd,
  },);
}

/**
 Turns control-group controllers on in one group's `cgroup.subtree_control`, and ends the step with a message naming the
 group, the kernel's answer and the likely reason when the kernel refuses.

 @param path - The group's `cgroup.subtree_control` file

 @param cwd - The checkout the step runs in

 @throws {@link StepExitError} With status 1 when the kernel refuses the write

 @example
 ```ts
 await enableControllers({ path: '/sys/fs/cgroup/github-job/cgroup.subtree_control', cwd: process.cwd(), },);
 ```
 */
async function enableControllers({
  path,
  cwd,
}: {
  readonly path: string;
  readonly cwd: string;
}): Promise<void> {
  /**
   What writing the file answered.
   */
  const written = await asRootQuietly({
    file: 'tee',
    args: [path,],
    cwd,
    input: CONTROLLERS_TEXT,
  },);
  if (written.status !== 0) {
    failWith({
      message: `::error::namespace-machine-setup: the kernel refused to turn controllers on in ${path} (${withoutTrailingLineBreaks(written.stderr,)}). A control group can give controllers to its children only while it holds no process, and only while its parent gives them to it; this machine's /sys/fs/cgroup must be mounted writable (the job's machine needs the namespace-features:container.privileged=true label).`,
      status: 1,
    },);
  }
}

//endregion Running privileged programs

//region Giving the job a control group of its own

/**
 Reads the process IDs of the root control group.

 @param cwd - The checkout the step runs in

 @returns One process ID per line that is not empty, or an empty list when the group holds none

 @throws {@link StepExitError} With status 1 when the file cannot be read

 @example
 ```ts
 const pids = await rootGroupPids({ cwd: process.cwd(), },);
 ```
 */
async function rootGroupPids({ cwd }: { readonly cwd: string; },): Promise<readonly string[]> {
  /**
   What reading the root group's process list answered.
   */
  const read = await asRootQuietly({
    file: 'cat',
    args: [join(
      CGROUP_MOUNT,
      'cgroup.procs',
    ),],
    cwd,
  },);
  if (read.status !== 0) {
    failWith({
      message: `::error::namespace-machine-setup: the root control group's process list could not be read (${withoutTrailingLineBreaks(read.stderr,)}).`,
      status: 1,
    },);
  }
  return read.stdout
    .split('\n',)
    .map(function withoutSpaces(line: string,): string {
      return line.trim();
    },)
    .filter(function isNotEmpty(line: string,): boolean {
      return line !== '';
    },);
}

/**
 Moves every process of the root control group into the job's worker child, reading the group's process list afresh
 after each pass and refusing by name one that still holds processes after {@link MOVE_PASSES} passes.

 @param workerGroup - The child of the job's group that holds the job's processes

 @param cwd - The checkout the step runs in

 @throws {@link StepExitError} With status 1 when a process stays in the root group

 @example
 ```ts
 await moveRootProcessesInto({ workerGroup: '/sys/fs/cgroup/github-job/worker', cwd: process.cwd(), },);
 ```
 */
async function moveRootProcessesInto({
  workerGroup,
  cwd,
}: {
  readonly workerGroup: string;
  readonly cwd: string;
},): Promise<void> {
  /* oxlint-disable eslint/no-await-in-loop, no-restricted-syntax/no-function-root-let -- each process is moved by one write and the list is re-read after each pass, so the remaining processes are one binding updated across passes. */
  /**
   The processes of the root group still to move, read afresh on every pass.
   */
  let remaining = await rootGroupPids({ cwd, },);
  for (let pass = 0; (remaining.length > 0) && (pass < MOVE_PASSES); pass += 1) {
    for (const pid of remaining) {
      await asRootQuietly({
        file: 'tee',
        args: [join(
          workerGroup,
          'cgroup.procs',
        ),],
        cwd,
        input: `${pid}\n`,
      },);
    }
    remaining = await rootGroupPids({ cwd, },);
  }
  /* oxlint-enable eslint/no-await-in-loop, no-restricted-syntax/no-function-root-let */
  if (remaining.length > 0) {
    failWith({
      message: `::error::namespace-machine-setup: the processes ${remaining.join(' ',)} could not be moved out of the root control group ${CGROUP_MOUNT} into ${workerGroup} after ${String(MOVE_PASSES,)} passes, and the kernel turns controllers on at the root only while it holds no process. The machine must allow moving the runner's processes there (it needs the namespace-features:container.privileged=true label).`,
      status: 1,
    },);
  }
}

/**
 Creates the job's control group and gives it to the job's account, then moves every process of the root group into the
 job's worker child and turns on the controllers at the root and for the job's group.

 The process that runs this step is one of the processes moved, so the step and every later step of the job run inside
 the job's group.

 @param identity - The runner's account and group identifiers

 @param cwd - The checkout the step runs in

 @throws {@link StepExitError} With status 1 or the failed program's own status when the machine refuses a step

 @example
 ```ts
 await giveControlGroup({ identity: userInfo(), cwd: process.cwd(), },);
 ```
 */
export async function giveControlGroup({
  identity,
  cwd,
}: {
  readonly identity: {
    readonly uid: number;
    readonly gid: number;
  };
  readonly cwd: string;
},): Promise<void> {
  /**
   The job's own control group.
   */
  const jobGroup = join(
    CGROUP_MOUNT,
    JOB_GROUP_NAME,
  );
  /**
   The child that holds the job's processes, under which their cgroups of their own begin.
   */
  const workerGroup = join(
    jobGroup,
    WORKER_GROUP_NAME,
  );
  /**
   The runner's user and group as `chown` takes them.
   */
  const owner = `${String(identity.uid,)}:${String(identity.gid,)}`;
  await asRoot({
    file: 'mkdir',
    args: [
      '--parents',
      jobGroup,
    ],
    cwd,
  },);
  await asRoot({
    file: 'mkdir',
    args: [
      '--parents',
      workerGroup,
    ],
    cwd,
  },);
  await moveRootProcessesInto({
    workerGroup,
    cwd,
  },);
  await enableControllers({
    path: join(
      CGROUP_MOUNT,
      'cgroup.subtree_control',
    ),
    cwd,
  },);
  await enableControllers({
    path: join(
      jobGroup,
      'cgroup.subtree_control',
    ),
    cwd,
  },);
  for (const group of [
    jobGroup,
    workerGroup,
  ]) {
    /* oxlint-disable eslint/no-await-in-loop -- the paths are one list of sibling entries of the group the kernel refuses to share, and each is one `chown`. */
    await asRoot({
      file: 'chown',
      args: [
        owner,
        group,
      ],
      cwd,
    },);
    for (const file of WRITABLE_GROUP_FILES) {
      await asRoot({
        file: 'chown',
        args: [
          owner,
          join(
            group,
            file,
          ),
        ],
        cwd,
      },);
    }
    /* oxlint-enable eslint/no-await-in-loop */
  }
  /**
   The world-writable mode a control-group folder gets when a container runtime creates one: libraries such as crun
   make the folders with mode 0755, and a child created in an unwritable parent cannot be entered so its controller
   files read empty.
   */
  const groupFolderMode = '0777';
  for (const group of [
    jobGroup,
    workerGroup,
  ]) {
    /* oxlint-disable eslint/no-await-in-loop -- the two folders are given the same mode in one step each. */
    await asRoot({
      file: 'chmod',
      args: [
        groupFolderMode,
        group,
      ],
      cwd,
    },);
    /* oxlint-enable eslint/no-await-in-loop */
  }
  say(`namespace-machine-setup: moved this job's processes into the control group ${workerGroup}, with controllers ${JOB_CONTROLLERS.join(' ',)} turned on for the job's group ${jobGroup}`,);
}

//endregion Giving the job a control group of its own
