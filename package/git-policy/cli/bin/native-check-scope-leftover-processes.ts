/**
 The processes a check leaves in its own scope after its command ended, how each is named, and the line that says so.

 A check's scope is a transient systemd scope whose control group holds the check's own children. A child a test starts
 and never ends stays there after the check's command has exited, and so does a commit service a fixture started directly
 without this session's manager; the scope stays active while such a process is in it. The runner reads the scope's
 `cgroup.procs` before ending the scope, so it can say which program was left, and then ends everything in the scope by
 the scope's name (`bin/native-capped-scope-command.ts`). Nothing here signals a process: the manager ends the scope and
 no process outside it is ever part of that signal.
 */
import {
  readFile,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait as waitUntil, } from '@monochromatic-dev/async-time-core/ts';
import { isMissing, } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/fs-guards.ts';

import { isRemoved, } from './cgroup-whole-readings.ts';
import { countedText, } from './native-check-scope-bound-lines.ts';
import { processLabelOf, } from './native-gate-container-processes.ts';

//region What a check left in its scope

/**
 One process still in a check's scope when its command ended.

 A process whose files vanished between the cgroup's listing and this reading is left out: it ended by itself and is not
 one the check left for the scope to end.
 */
export type ScopeLeftoverProcess = {
  /**
   The process number on this host, as the scope's `cgroup.procs` listed it.
   */
  readonly pid: number;
  /**
   What the process is, as its own argument array or its kernel command name names it: a test's name for a nextest
   process, otherwise the program's name and its first argument.
   */
  readonly program: string;
};

/**
 The statement that a check left no process in its scope, which a caller carries because this repository models absence
 without nullish unions.
 */
export const NO_LEFTOVER_PROCESS: unique symbol = Symbol('check that left no process in its scope',);

/**
 The statement that a process ended or holds no command line before it was named.
 */
const NO_PROGRAM_NAME: unique symbol = Symbol('process that ended or holds no command line',);

/**
 Tells whether an error is the kernel's answer for a cgroup or its file that is gone.

 @param error - the caught value

 @returns true when the cgroup or its file is gone or being removed
 */
function isGone(error: unknown,): boolean {
  return isMissing(error,) || isRemoved(error,);
}

/**
 The process numbers one `cgroup.procs` file holds.

 @param path - the process list file

 @returns the numbers it holds, empty when the file is gone
 */
async function numbersInFile(path: string,): Promise<readonly number[]> {
  try {
    /**
     The text of the process list.
     */
    const text = await readFile(
      path,
      'utf8',
    );
    /**
     The numbers read from it.
     */
    const numbers: number[] = [];
    for (const line of text.split('\n',)) {
      /**
       The trimmed line, empty after the last newline.
       */
      const trimmed = line.trim();
      if (trimmed === '')
        continue;
      /**
       The number the kernel wrote.
       */
      const pid = Number(trimmed,);
      if (Number.isInteger(pid,) && (pid > 0))
        numbers.push(pid,);
    }
    return numbers;
  }
  catch (error) {
    // A scope that ended before this look keeps no cgroup to list, which is no process left in its scope.
    if (isGone(error,))
      return [];
    throw error;
  }
}

/**
 The child cgroups inside one control group, which a container runtime may make below its scope.

 @param cgroupPath - the control group

 @returns each child cgroup's path, empty when the group is gone or holds none
 */
async function childCgroupsOf(cgroupPath: string,): Promise<readonly string[]> {
  try {
    /**
     The entries of the control group.
     */
    const entries = await readdir(
      cgroupPath,
      { withFileTypes: true, },
    );
    /**
     The directory entries, each a nested cgroup.
     */
    const children: string[] = [];
    for (const entry of entries) {
      if (entry.isDirectory())
        children.push(join(
          cgroupPath,
          entry.name,
        ),);
    }
    return children;
  }
  catch (error) {
    // A control group that went while it was being listed has no child cgroup to add.
    if (isGone(error,))
      return [];
    throw error;
  }
}

/**
 The process numbers one check scope's control group holds, from it and every child cgroup below it, each once.

 @param cgroupPath - the scope's control group

 @returns every process number the group lists, empty when the control group is gone or keeps no list
 */
async function processNumbersOf(cgroupPath: string,): Promise<readonly number[]> {
  /**
   The cgroups still to list, starting at the scope's own.
   */
  const pending: string[] = [cgroupPath,];
  /**
   The numbers read so far, each once.
   */
  const numbers = new Set<number>();
  while (pending.length > 0) {
    /**
     The next cgroup to list.
     */
    const current = pending.pop();
    if (current === undefined)
      break;
    /**
     The numbers this cgroup's own process list holds.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one process list per cgroup of the scope
    const listed = await numbersInFile(join(
      current,
      'cgroup.procs',
    ),);
    for (const pid of listed)
      numbers.add(pid,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- one child list per cgroup of the scope
    pending.push(...await childCgroupsOf(current,),);
  }
  return [...numbers,];
}

/**
 What one process is called, from its own files.

 A command line with no argument is what a zombie or a kernel thread has, which is no running program to name; a process
 whose files vanish while they are read ended by itself and names nothing.

 @param pid - the process number

 @returns the program's label, or nothing when the process ended or holds no command line

 @throws the error of a process whose files are there and cannot be read
 */
async function programOf(pid: number,): Promise<string | typeof NO_PROGRAM_NAME> {
  try {
    /**
     The process's own argument array, the program first.
     */
    const argv = (await readFile(
      join(
        '/proc',
        String(pid,),
        'cmdline',
      ),
      'utf8',
    ))
      .split('\0',)
      .filter(function named(argument,) {
        return argument !== '';
      },);
    /**
     What the argument array names the process.
     */
    const label = processLabelOf({ argv, },);
    return (typeof label) === 'symbol' ? NO_PROGRAM_NAME : label;
  }
  catch (error) {
    // A process that ended between the cgroup's listing and this read is one the scope no longer holds.
    if (isMissing(error,))
      return NO_PROGRAM_NAME;
    throw error;
  }
}

/**
 The processes still in one check's scope, in the order the cgroup lists them.

 @param cgroupPath - the scope's control group

 @returns each process the group lists and still has files for, empty when none is left

 @example
 ```ts
 const leftovers = await leftoverProcessesOf({ cgroupPath });
 ```
 */
export async function leftoverProcessesOf({
  cgroupPath,
}: {
  readonly cgroupPath: string;
},): Promise<readonly ScopeLeftoverProcess[]> {
  /**
   Every process number the scope's control group lists.
   */
  const pids = await processNumbersOf(cgroupPath,);
  /**
   The processes read so far.
   */
  const processes: ScopeLeftoverProcess[] = [];
  for (const pid of pids) {
    /**
     What this reader calls the process.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one read per process the scope lists
    const program = await programOf(pid,);
    if ((typeof program) === 'symbol')
      continue;
    processes.push({
      pid,
      program,
    },);
  }
  return processes;
}

/**
 Wait until no process is left in one check scope's control group, bounded.

 @param cgroupPath - the scope's control group

 @param deadlineMilliseconds - how long the wait may take before it gives up

 @param pollMilliseconds - how long between two looks

 @returns what was still left when the bound passed, empty when none was

 @example
 ```ts
 const stillThere = await waitForLeftoversGone({ cgroupPath, deadlineMilliseconds: 60_000 });
 ```
 */
export async function waitForLeftoversGone({
  cgroupPath,
  deadlineMilliseconds,
  pollMilliseconds = 50,
}: {
  readonly cgroupPath: string;
  readonly deadlineMilliseconds: number;
  readonly pollMilliseconds?: number;
},): Promise<readonly ScopeLeftoverProcess[]> {
  /**
   The moment this wait gives up.
   */
  const deadline = performance.now() + deadlineMilliseconds;
  /**
   Whether the wait still looks at the scope.
   */
  const state = { looking: true, };
  while (state.looking) {
    /**
     What the scope still holds at this look.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the wait polls the scope until it is empty or its bound passes
    const leftovers = await leftoverProcessesOf({ cgroupPath, },);
    if (leftovers.length === 0)
      return [];
    if (performance.now() >= deadline) {
      state.looking = false;
      return leftovers;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- one pause between two looks at the scope
    await waitUntil(pollMilliseconds,);
  }
  return [];
}

/**
 The distinct program names of the processes a check left, sorted so one run's line reads the same twice.

 @param processes - the processes a check left in its scope

 @returns the program names, each once, joined by commas

 @example
 ```ts
 leftoverProgramNamesOf({ processes }); // 'monochromatic-git-policy-cli service, node -e'
 ```
 */
export function leftoverProgramNamesOf({
  processes,
}: {
  readonly processes: readonly ScopeLeftoverProcess[];
},): string {
  /**
   The distinct program names read so far.
   */
  const names = new Set<string>();
  for (const process of processes)
    names.add(process.program,);
  return [...names,]
    .toSorted()
    .join(', ',);
}

/**
 The line a check prints when it left a process in its scope, and nothing when it left none.

 The check's own status stays what it was: this line says what the runner ended after the command returned, not a second
 verdict.

 @param task - the check, as the command line named it

 @param processes - the processes the check left in its scope

 @returns one sentence ending in a full stop, or {@link NO_LEFTOVER_PROCESS} when the check left none

 @example
 ```ts
 const left = leftoverProcessesLine({ task: '//package/a:b', processes });
 if (left !== NO_LEFTOVER_PROCESS) console.log(left);
 ```
 */
export function leftoverProcessesLine({
  task,
  processes,
}: {
  readonly task: string;
  readonly processes: readonly ScopeLeftoverProcess[];
},): string | typeof NO_LEFTOVER_PROCESS {
  if (processes.length === 0)
    return NO_LEFTOVER_PROCESS;
  /**
   What the left processes are called, each once.
   */
  const names = leftoverProgramNamesOf({ processes, },);
  return `${task}: left ${countedText({
    count: processes.length,
    singular: 'process',
    plural: 'processes',
  })} in its scope after the check ended: ${names}. The scope was ended, so no process of it is left.`;
}

//endregion What a check left in its scope
