/**
 The unit of the run that owns a `podman` hand-over: the run's own `pi-*.service` unit, even when the command that reached the
 hand-over runs in a scope the run started.

 Why the process's own control group is not enough: every brief tells a run to put a command in a `systemd-run --user --scope`, and the
 guard places that scope in the shared `agent-work.slice` as a sibling of the run's unit, not under its control group. The scope is
 therefore the last unit in the hand-over's own cgroup record, and a container labelled with that scope's name is named by a unit the
 launcher's cleanup never asks for and no other command of the run may reach. The shell that started the scope still runs in the run's
 unit, and every process chain from a command of the run reaches it, so the run's unit is read from the process's ancestors instead.

 What remains unchanged: a command whose own cgroup is already a run's `pi-*.service` unit keeps that unit, and a process whose chain
 reaches no run unit keeps the unit its own cgroup names, which is the behaviour the hand-over had before.

 @module
 */

import { unitOfThisProcess, } from './a-container-name-of-a-run.ts';
import { parentOfProcess, } from './processes-descended-from-a-process.ts';
import {
  READS_OF_A_PROCESS_FOLDER,
  type ReadsOfAProcessFolder,
} from './reads-of-a-process-folder.ts';
import { cgroupOf, } from './work-the-run-left-running.ts';

/**
 The prefix every run unit is started with.
 */
const RUN_UNIT_PREFIX = 'pi-';

/**
 The suffix a run's unit carries, which tells it from a scope an agent started.
 */
const RUN_UNIT_SUFFIX = '.service';

/**
 Where this machine keeps one record folder per process.
 */
const PROCESS_FOLDER_OF_THIS_MACHINE = '/proc';

/**
 How many ancestors one command's process chain may be followed through.

 A real command chain reaches the run's shell in a handful of steps, and a longer chain is a damaged or looping process table rather
 than a run's own ancestry, so reading stops instead of walking a whole host of processes.
 */
const MOST_ANCESTORS_OF_A_COMMAND = 256;

/**
 Says whether a unit name is one a run is started in.

 @param unit - a unit name from a cgroup record

 @returns whether it is a `pi-*.service` run unit

 @example
 ```ts
 const run = isARunUnit('pi-copy-route.service'); // true
 ```
 */
function isARunUnit(unit: string,): boolean {
  return unit.startsWith(RUN_UNIT_PREFIX,) && unit.endsWith(RUN_UNIT_SUFFIX,);
}

/**
 Finds the unit of the run that owns the current `podman` command: its own unit when its cgroup already names the run unit, otherwise
 the nearest ancestor process whose cgroup names a run unit.

 Walking from the command's own process, through a shell in a scope and its parent shell in the run unit, finds the run's unit even
 though the scope is a sibling in the slice. The walk is bounded and remembers every process number it read, so a record naming a
 loop ends the walk and falls back to the command's own unit.

 @param cgroup - the process's own cgroup text

 @param processFolder - the folder holding one record folder per process

 @param processNumber - the process number whose parent chain is read

 @param reads - how one process record is read

 @returns the run's unit, or the unit the command's own cgroup names when no ancestor is in one

 @example
 ```ts
 const unit = await runUnitOfAHandOver({ cgroup: '0::/user.slice/agent-work.slice/pi-copy-route.service' });
 ```
 */
export async function runUnitOfAHandOver({
  cgroup,
  processFolder = PROCESS_FOLDER_OF_THIS_MACHINE,
  processNumber = process.pid,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly cgroup: string;
  readonly processFolder?: string;
  readonly processNumber?: number;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<string> {
  /**
   The unit the command's own cgroup record names.
   */
  const ownUnit = unitOfThisProcess(cgroup,);
  if (isARunUnit(ownUnit,)) {
    return ownUnit;
  }
  /**
   The process whose parent is read next, starting at the command itself.
   */
  let currentNumber = processNumber;
  /**
   The process numbers already followed, so a damaged record naming a loop ends the walk.
   */
  const followed = new Set<number>([currentNumber,],);
  /* oxlint-disable eslint/no-await-in-loop -- each record names the next process whose record is read, so the next read waits on
     the last; see doc/lint/sequential-awaits.md */
  for (let step = 0; step < MOST_ANCESTORS_OF_A_COMMAND; step += 1) {
    /**
     The process number of the ancestor that started the current process.
     */
    const parent = await parentOfProcess({
      processFolder,
      pid: currentNumber,
      reads,
    },);
    if ((typeof parent) === 'symbol') {
      return ownUnit;
    }
    if (followed.has(parent,)) {
      return ownUnit;
    }
    followed.add(parent,);
    /**
     The control group record of that ancestor.
     */
    const parentCgroup = await cgroupOf({
      processFolder,
      entry: String(parent,),
      reads,
    },);
    /**
     The unit that ancestor's cgroup names.
     */
    const parentUnit = unitOfThisProcess(parentCgroup,);
    if (isARunUnit(parentUnit,)) {
      return parentUnit;
    }
    currentNumber = parent;
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return ownUnit;
}
