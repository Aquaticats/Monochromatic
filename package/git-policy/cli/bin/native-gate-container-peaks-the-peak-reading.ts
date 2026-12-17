/**
 The container peak readings, their roles and their lines.
 */

import { appendFile, } from 'node:fs/promises';
import { wait as waitUntil, } from '@monochromatic-dev/async-time-core/ts';
import { isMissing, } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/fs-guards.ts';
import type { GateContainerRole, } from './native-gate-container-identity.ts';
import {
  type ContainerMemoryRead,
  type ContainerMemorySample,
  CGROUP_NOT_THERE,
  READING_NOT_WHOLE,
  containerCgroupPathOf,
  readContainerMemory,
} from './native-gate-container-cgroup-memory.ts';
import { gateMemoryPollMilliseconds, } from './native-gate-container-memory.ts';
import {
  type ContainerProcess,
  containerProcesses,
  gateProcessPollMilliseconds,
} from './native-gate-container-processes.ts';
import {
  type AppendedLogText,
  NO_CONTAINER_ID,
  NO_EVIDENCE_DIRECTORY,
  appendedLogText,
  evidenceDirectoryOf,
  readContainerId,
} from './native-gate-evidence-directory.ts';

/**
 How many of a container's heaviest processes one sample names.
 */
const namedProcessesPerSample = 8;

/**
 Longest partial log line this reader carries from one read to the next, so a line split across two reads is still read
 whole. An evidence line is shorter than this; a longer line is some other output and is not carried.
 */
const carriedLineLimit = 4_096;

/**
 What one run of this reader found.
 */
export type GatePeakOutcome = {
  /**
   How many sample lines it wrote.
   */
  readonly samples: number;
  /**
   The roles whose cgroup gave at least one sample.
   */
  readonly rolesRead: readonly GateContainerRole[];
  /**
   The roles it was still watching when its deadline came, which includes one that had written no ID yet.
   */
  readonly rolesStillRunning: readonly GateContainerRole[];
};

/**
 Everything one run of this reader keeps between two polls.
 */
export type PeakState = {
  /**
   Where the log has been read up to.
   */
  logRead: number;
  /**
   The evidence directory the log named, or {@link NO_EVIDENCE_DIRECTORY}.
   */
  evidence: string | typeof NO_EVIDENCE_DIRECTORY;
  /**
   The last line the log held that no newline ended yet.
   */
  carried: string;
  /**
   The ID of each role's container, by role.
   */
  readonly ids: Map<GateContainerRole, string>;
  /**
   The last figures each role's scope gave, which its end line repeats.
   */
  readonly lastSamples: Map<GateContainerRole, ContainerMemorySample>;
  /**
   The roles whose scope was read at least once and has gone since.
   */
  readonly ended: Set<GateContainerRole>;
  /**
   The last moment each role's processes were read, so one container's sample never spends the other's interval.
   */
  readonly processesReadAt: Map<GateContainerRole, number>;
  /**
   How many sample lines were written.
   */
  samples: number;
};

/**
 What one run of this reader is told.
 */
export type GatePeakRecording = {
  /**
   The gate's log, where the run's evidence directory is named.
   */
  readonly logPath: string;
  /**
   The file one JSON line per sample is appended to.
   */
  readonly outPath: string;
  /**
   The cgroup hierarchy's root, which a test points at a fixture tree.
   */
  readonly root?: string;
  /**
   The account whose user manager runs the containers.
   */
  readonly userId?: number;
  /**
   How long between two samples of one container.
   */
  readonly intervalMilliseconds?: number;
  /**
   How long between two reads of a container's processes.
   */
  readonly processIntervalMilliseconds?: number;
  /**
   When this stops even if a container is still running.
   */
  readonly deadlineMilliseconds: number;
  /**
   The containers to watch, which defaults to both of a gate's.
   */
  readonly roles?: readonly GateContainerRole[];
};

/**
 The heaviest processes of one running container, read at most once per process interval.

 @param state - what this run has read so far

 @param role - the container to read

 @param recording - what this run was told

 @returns its heaviest processes, or none when they were read within the interval already or its scope has gone
 */
async function processesOfRole({
  state,
  role,
  recording,
}: {
  readonly state: PeakState;
  readonly role: GateContainerRole;
  readonly recording: GatePeakRecording;
},): Promise<readonly ContainerProcess[]> {
  /**
   How long between two reads of this role's processes, which the command line may have set.
   */
  const intervalMilliseconds = recording.processIntervalMilliseconds ?? gateProcessPollMilliseconds;
  if ((Date.now() - (state.processesReadAt
    .get(role,)
    ?? 0)) < intervalMilliseconds)
    return [];
  state.processesReadAt
    .set(
    role,
    Date.now(),
    );
  /**
   The container's own scope.
   */
  const cgroupPath = containerCgroupPathOf({
    containerId: state.ids
      .get(role,)
      ?? '',
    ...(recording.root === undefined ? {} : { root: recording.root, }),
    ...(recording.userId === undefined ? {} : { userId: recording.userId, }),
  },);
  try {
    return await containerProcesses({
      cgroupPath,
      count: namedProcessesPerSample,
    },);
  }
  catch (error) {
    // A scope that went between the sample and this read leaves nothing to name, which the sample itself says.
    if (isMissing(error,))
      return [];
    throw error;
  }
}

/**
 Write one line for one role.

 @param state - what this run has read so far

 @param recording - what this run was told

 @param role - the container the line is about

 @param sample - the figures the line carries

 @param end - whether this is the last line that role's scope gives
 */
async function writeLine({
  state,
  recording,
  role,
  sample,
  end,
}: {
  readonly state: PeakState;
  readonly recording: GatePeakRecording;
  readonly role: GateContainerRole;
  readonly sample: ContainerMemorySample;
  readonly end: boolean;
},): Promise<void> {
  /**
   The processes to name beside the figures, which an end line does not need.
   */
  const processes = end
    ? []
    : await processesOfRole({
      state,
      role,
      recording,
    },);
  await appendFile(
    recording.outPath,
    `${JSON.stringify({
      role,
      end,
      ...sample,
      processes,
    })}\n`,
  );
}

/**
 Read one role's container once: its ID, its figures, and the line this sample becomes.

 @param state - what this run has read so far

 @param recording - what this run was told

 @param role - the container to read
 */
async function readRoleOnce({
  state,
  recording,
  role,
}: {
  readonly state: PeakState;
  readonly recording: GatePeakRecording;
  readonly role: GateContainerRole;
},): Promise<void> {
  if (state.ended
    .has(role,))
    return;
  /**
   The role's container ID, or the statement that it has written none yet.
   */
  const read = await readContainerId({
    evidence: state.evidence,
    role,
  },);
  if (read !== NO_CONTAINER_ID)
    state.ids
      .set(
      role,
      read,
      );
  /**
   The ID this role's container carries now.
   */
  const id = state.ids
    .get(role,);
  if (id === undefined)
    return;
  /**
   The container's own scope.
   */
  const cgroupPath = containerCgroupPathOf({
    containerId: id,
    ...(recording.root === undefined ? {} : { root: recording.root, }),
    ...(recording.userId === undefined ? {} : { userId: recording.userId, }),
  },);
  /**
   What that scope holds now, or the statement that this reading is no whole reading of it.

   A reading that answered less than the one kept loses a part of the group the kernel is removing, so it is no sample of
   this container: what the lines say is the last whole reading. It says nothing about whether the cgroup is gone, so the
   poll after it asks again, and a group whose directory really went answers that.
   */
  const sample: ContainerMemoryRead = await readContainerMemory({
    cgroupPath,
    replaces: state.lastSamples
      .get(role,)
      ?? CGROUP_NOT_THERE,
  },);
  if ((sample !== CGROUP_NOT_THERE) && (sample !== READING_NOT_WHOLE)) {
    state.lastSamples
      .set(
      role,
      sample,
      );
    await writeLine({
      state,
      recording,
      role,
      sample,
      end: false,
    },);
    state.samples += 1;
    return;
  }
  if (sample === READING_NOT_WHOLE)
    return;
  /**
   The last figures this role's scope gave, if it ever did.
   */
  const last = state.lastSamples
    .get(role,);
  if (last === undefined)
    return;
  // The scope's directory is gone, so the last whole reading this run kept is what the end line repeats, and a reader
  // needs no search for a role's final figures.
  await writeLine({
    state,
    recording,
    role,
    sample: last,
    end: true,
  },);
  state.ended
    .add(role,);
}

/**
 Read every role's container once, and wait one interval before the next poll.

 @param state - what this run has read so far

 @param recording - what this run was told

 @param roles - the containers to read

 @example
 ```ts
 pollOnce();
 ```
 */
export async function pollOnce({
  state,
  recording,
  roles,
}: {
  readonly state: PeakState;
  readonly recording: GatePeakRecording;
  readonly roles: readonly GateContainerRole[];
},): Promise<void> {
  if (state.evidence === NO_EVIDENCE_DIRECTORY) {
    /**
     What the gate appended to its log since the last look.
     */
    const appended: AppendedLogText = await appendedLogText({
      logPath: recording.logPath,
      fromByte: state.logRead,
    },);
    state.logRead = appended.fromByte;
    /**
     The text searched for the evidence line: what was carried from the last read, and what the gate appended.
     */
    const searched = `${state.carried}${appended.text}`;
    state.evidence = evidenceDirectoryOf({ logText: searched, },);
    state.carried = searched.slice(searched.lastIndexOf('\n',) + 1,);
    if (state.carried
      .length
      > carriedLineLimit)
      state.carried = '';
  }
  await Promise.all(roles.map(function each(role,) {
    return readRoleOnce({
      state,
      recording,
      role,
    },);
  },),);
  await waitUntil(recording.intervalMilliseconds ?? gateMemoryPollMilliseconds,);
}
