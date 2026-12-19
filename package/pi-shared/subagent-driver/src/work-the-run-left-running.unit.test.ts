/**
 The work a run left running: what its own `process` tool reported, what the machine's process table shows of the work descended
 from the run in its folders, and the message that sends the agent back to it. The tests that put a real process in the run's folder
 start that process themselves and end it themselves, and no test here asks a service manager for anything: the manager's own side
 is a stand-in `run`.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  readlink,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type CommandOutput,
  FEED_PREVIEW_CHARACTERS,
  NO_PARENT_RECORD,
  preview,
  type PiRecord,
  READS_OF_A_PROCESS_FOLDER,
  type ReadsOfAProcessFolder,
  type RunCommand,
  cgroupOf,
  descendsFrom,
  parentOfProcess,
  startRecordOfPiRun,
  unitNamedBy,
  wakeMessageOf,
  workOutlivingTheTurnIn,
  workTheToolReportedIn,
  MASKING_NOTHING,
} from '../dist/final/node/index.mjs';

/**
 The folder the run works in, which its processes work in too.

 @returns the folder's path

 @example
 ```ts
 const folder = aWorktree();
 ```
 */
function aWorktree(): string {
  return '/repo/.claude/worktrees/pi-copy-route';
}

/**
 The run's own folder, where its feed is.

 @returns the folder's path

 @example
 ```ts
 const folder = aRunFolder();
 ```
 */
function aRunFolder(): string {
  return '/runs/copy-route-1';
}

/**
 The control group of the run's own unit, which the driver and Pi are in.

 @returns the control group's text, as the kernel writes it

 @example
 ```ts
 const cgroup = theRunsUnit();
 ```
 */
function theRunsUnit(): string {
  return '0::/user.slice/user-1000.slice/user@1000.service/app.slice/pi-copy-route.service';
}

/**
 The control group of a scope the agent made, which is not the run's own unit.

 @returns the control group's text, as the kernel writes it

 @example
 ```ts
 const cgroup = aScopeOfItsOwn();
 ```
 */
function aScopeOfItsOwn(): string {
  return '0::/user.slice/user-1000.slice/user@1000.service/app.slice/run-p486667-i392.scope';
}

/**
 One line of a feed written before the driver kept a tool's answer whole, holding the answer itself in `result`.

 A feed written now keeps only a preview of the answer there, which is why the driver writes a `processes` record beside it: the
 preview of an answer longer than a feed line is cut inside a JSON string and cannot be read back.

 @param details - what the tool's answer holds

 @param isError - whether the tool answered with an error

 @returns the feed line

 @example
 ```ts
 const line = aToolAnswer({ action: 'list', processes: [], },);
 ```
 */
function aToolAnswer(details: unknown, isError = false,): string {
  return JSON.stringify({
    kind: 'tool_end',
    tool: 'process',
    isError,
    result: JSON.stringify({ details, },),
  },);
}

/**
 What one answer of the `process` tool holds when the agent read a build's log: text longer than a feed line keeps, beside the
 process it is about.

 @param process - the process the answer is about

 @returns the answer

 @example
 ```ts
 const answer = aLongAnswerAbout(aProcess({},),);
 ```
 */
function aLongAnswerAbout(process: Readonly<Record<string, unknown>>,): PiRecord {
  return {
    content: [{
      type: 'text',
      // A real answer of this kind carries the tail of a build's log, which is what makes it longer than a feed line holds: the
      // preview of it ends inside a JSON string and cannot be read back.
      text: 'x'.repeat(FEED_PREVIEW_CHARACTERS.toolResult * 2,),
    },],
    details: {
      action: 'output',
      process,
    },
  };
}

/**
 Writes a feed through the driver's own record, from the events Pi emits, so a test reads what a real run left on disk rather
 than a shape a test made up.

 @param folder - the run folder a test owns

 @param answers - one `process` tool answer per event, in the order the run produced them

 @returns the feed's text, as a reader of it sees it

 @example
 ```ts
 const shown = await aFeedTheDriverWrote({ folder: '/runs/a-1', answers: [aLongAnswerAbout(aProcess({},),)], },);
 ```
 */
async function aFeedTheDriverWrote({
  folder,
  answers,
}: {
  readonly folder: string;
  readonly answers: readonly PiRecord[];
},): Promise<string> {
  /**
   The feed the driver writes.
   */
  const feedFile = join(folder, 'feed.jsonl',);
  /**
   The record of that run.
   */
  const record = startRecordOfPiRun({
    feedFile,
    mask: MASKING_NOTHING,
  },);
  for (const result of answers) {
    record.observe({
      event: {
        type: 'tool_execution_end',
        toolName: 'process',
        isError: false,
        result,
      },
      declineDialog: function declined() {
        // No dialog is asked in an event of this kind.
      },
    },);
  }
  await record.close();
  return await readFile(feedFile, 'utf8',);
}

/**
 One process, as the `process` tool records it.

 @param fields - what to override

 @returns the process

 @example
 ```ts
 const process = aProcess({},);
 ```
 */
function aProcess(fields: Readonly<Record<string, unknown>> = {},): Readonly<Record<string, unknown>> {
  return {
    id: 'proc_7adb',
    name: 'native-build-2',
    pid: 486_667,
    command: `cd ${aWorktree()} && systemd-run --user --scope -- pants --no-pantsd export-codegen //package/x:build`,
    cwd: aWorktree(),
    status: 'running',
    ...fields,
  };
}

/**
 A folder a test throws away.

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-work-left-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 The folder this machine keeps one entry per process in. A test reads the records of the processes it starts from here, and never
 lists the machine's processes from it.
 */
const REAL_PROCESS_FOLDER = '/proc';

/**
 Where a parent's process number sits in the fields that follow the program's name on a `/proc/<pid>/stat` line.
 */
const PARENT_AFTER_NAME = 1;

/**
 The first process an account's own processes descend from, where a chain of parents ends.
 */
const FIRST_PROCESS = 1;

/**
 How long a process these tests start lasts, which is far longer than a test takes: the process is there when the driver reads the
 process folder, and the test ends it by the number it was given.
 */
const REAL_PROCESS_SECONDS = 60;

/**
 The program the work a shell of a test's is told to run is, as the kernel names it in `comm`: the child such a shell starts, and
 the one a test reads the records of.
 */
const WORK_PROGRAM = 'sleep';

/**
 Milliseconds between two looks while a test waits for a process to be handed over, or to be gone.
 */
const LOOK_MILLISECONDS = 50;

/**
 How long a wait for a process to be handed over, or to be gone, may last: a process that never moves fails the test rather than
 holding the suite open.
 */
const HANDOVER_WAIT_MILLISECONDS = 20_000;

/**
 How long a control gives the wait it drives, which is far longer than the look between two reads and far shorter than the bound
 the wait is given for a real process: a control writes the records itself, so a state that does not end is spent here rather than
 holding the suite open.
 */
const CONTROL_WAIT_MILLISECONDS = 250;

/**
 The number a control writes into the process folder of its own, which is no number this machine has.
 */
const CONTROL_PID = 486_667;

/**
 The letters `/proc/<pid>/stat` writes for a process that has ended: `Z` for one that ended and has not been reaped, and `X` for one
 the kernel reports dead. A killed process keeps its entry in the process folder until whoever holds its parent reaps it, so the
 entry's absence says nothing about a process the kernel still holds, and this letter is what says the process itself is over.
 */
const STATE_LETTERS_OF_A_PROCESS_THAT_ENDED: ReadonlySet<string> = new Set<string>([
  'Z',
  'X',
]);

/**
 How long a login shell may take to reach the work it was given, which is the one wait of these that runs this machine's profile
 scripts inside the login shell: a script of theirs may run a child of its own, and the shell runs the work only afterwards.

 The bound is what a starved host may spend, not the measured cost: 8 login shells in flight at `CPUQuota=20%` reached their work
 in 1,385 to 1,801 ms over 3 rounds at load average 150 to 152, and one round of this file at the same cap spent the whole 20,000 ms
 this wait used to allow before failing with the shell's own state unread
 (`doc/troubleshooting/subagent-driver-suite-fails-under-host-load.md`, "A killed child a suite found still there").
 A wait that ends when the shell reaches the work costs nothing more than that.
 */
const SHELL_START_WAIT_MILLISECONDS = 60_000;

/**
 The records the kernel keeps of one process, which a test copies from the real process folder into its fixture.
 */
const RECORDS_OF_A_PROCESS: readonly string[] = [
  'stat',
  'cgroup',
  'comm',
];

/**
 Reads the process number of the process that started one real process, from this machine's own record of it.

 The test builds its fixture from what the kernel wrote rather than with the reader under test, so a fault in that reader cannot
 hide itself in a fixture built by it.

 @param pid - the real process

 @returns the process number of the process that started it

 @example
 ```ts
 const parent = await realParentOf({ pid: 486667, },);
 ```
 */
async function realParentOf({ pid, }: { readonly pid: number },): Promise<number> {
  /**
   The kernel's own record of the process.
   */
  const stat = await readFile(
    join(
      REAL_PROCESS_FOLDER,
      String(pid,),
      'stat',
    ),
    'utf8',
  );
  /**
   The fields that follow the program's name, of which the second is the parent.
   */
  const afterName = stat.slice(stat.lastIndexOf(')',) + 1,)
    .trim();
  return Number(afterName.split(' ',)[PARENT_AFTER_NAME],);
}

/**
 A real process a test starts and ends itself: the `sleep` program, ended by the number the test was given when it started it.

 @param folder - the folder it works in

 @returns its process number, and what ends it

 @example
 ```ts
 await using other = await startARealProcess({ folder: '/home/user/temp/agent/x/worktree', },);
 ```
 */
async function startARealProcess({ folder, }: { readonly folder: string },): Promise<{
  readonly pid: number;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The process, started from this test's own conversation.
   */
  const started = spawn(
    'sleep',
    [String(REAL_PROCESS_SECONDS,),],
    {
      cwd: folder,
      stdio: 'ignore',
    },
  );
  /**
   The number the operating system gave it.
   */
  const { pid, } = started;
  if (pid === undefined) {
    throw new Error('the operating system started no process, so this test has none to read',);
  }
  return {
    pid,
    async [Symbol.asyncDispose]() {
      started.kill('SIGKILL',);
      if ((started.exitCode === null) && (started.signalCode === null)) {
        await once(
          started,
          'exit',
        );
      }
    },
  };
}

/**
 A process a test started that has left the test's own process tree, with what ends it.
 */
type LeftTheRun = {
  /**
   The process number the kernel gave the background job when the test's own shell started it.
   */
  readonly pid: number;

  /**
   The folder it works in, as the kernel reports it.
   */
  readonly folder: string;

  /**
   Ends it by that number, which the test's shell got for the job it started, and waits for the process's own state to say it ended.
   */
  readonly stop: () => Promise<void>;

  /**
   The same, so a test that fails partway still ends what it started.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Waits, bounded, until the shell that started a process has gone and something else has taken that process in.

 @param pid - the process's number

 @param from - the process number the shell that started it had

 @returns nothing

 @throws when the process is still that shell's child when the bound is spent

 @example
 ```ts
 await waitToLeaveTheRun({ pid: 486667, from: 486601, },);
 ```
 */
async function waitToLeaveTheRun({
  pid,
  from,
}: {
  readonly pid: number;
  readonly from: number;
},): Promise<void> {
  /**
   When this wait must be over.
   */
  const deadline = Date.now() + HANDOVER_WAIT_MILLISECONDS;
  for (;;) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a look, then a pause, then the next look; see doc/lint/sequential-awaits.md
    if ((await realParentOf({ pid, },)) !== from) {
      return;
    }
    if (Date.now() >= deadline) {
      throw new Error(`${String(pid,)} is still the child of ${String(from,)}`,);
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the same wait, one look at a time; see doc/lint/sequential-awaits.md
    await wait(LOOK_MILLISECONDS,);
  }
}

/**
 Reads what the process folder holds of a process's control group, or nothing when it holds no such process.

 @param pid - the process number

 @returns the control group's text, or empty text when the process is gone

 @example
 ```ts
 const cgroup = await cgroupShownByMachine({ pid: 486667, },);
 ```
 */
async function cgroupShownByMachine({ pid, }: { readonly pid: number },): Promise<string> {
  return await cgroupOf({
    processFolder: REAL_PROCESS_FOLDER,
    entry: String(pid,),
  },);
}

/**
 Waits, bounded, until the kernel's own record of a process says the process has ended.

 The number a test holds is not the process. A look at the process folder answers for a process that ended and was not yet reaped
 exactly as it answers for one that runs, so a wait built out of the driver's looks waits on whoever reaps that process, which for the
 work this helper leaves behind is the user manager and no party to the test. The work is no child of the test either, so the kernel
 reports no event of its end here, and `endWithinTheHandoverWait`, the wait this file has for a process the test does own, has nothing
 to race. What this reads instead is the state the kernel writes for the process itself, after the program's name in
 `/proc/<pid>/stat`: `Z` is a process that ended and was not yet reaped, `X` one the kernel reports dead, and a folder that no longer
 holds the entry (`ENOENT`, or `ESRCH` for a record whose task the kernel released) is a process that ended too.

 The bound is not the subject of any test here: it is what turns a process that never ends into a failed test rather than a held
 suite. A killed process is `Z` at the look after its signal, and its entry left the folder 0 to 27 ms later over six rounds at
 `CPUQuota=100%` (`doc/troubleshooting/subagent-driver-suite-fails-under-host-load.md`, "What was measured: who ends the child, and
 when"), so the figure costs a state that lingers nothing at all.

 @param pid - the process's number

 @param reads - how one record of a process is read, which a test hands over its own of

 @param within - the bound this wait is given, which a test shortens

 @returns nothing, once the process's own record says it ended

 @throws Error when the bound is spent with the process's own state still naming one that runs, naming the number, the state it read
 and the bound

 @example
 ```ts
 await waitForTheProcessToEnd({ pid: 486667, },);
 ```
 */
async function waitForTheProcessToEnd({
  pid,
  reads = READS_OF_A_PROCESS_FOLDER,
  within = HANDOVER_WAIT_MILLISECONDS,
}: {
  readonly pid: number;
  readonly reads?: ReadsOfAProcessFolder;
  readonly within?: number;
},): Promise<void> {
  /**
   When this wait must be over.
   */
  const deadline = Date.now() + within;
  for (;;) {
    /**
     What the process's own record says of it, or {@link NO_STATE} when the folder no longer holds it.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- a look, then a pause, then the next look; see doc/lint/sequential-awaits.md
    const state = await statShownByMachine({ pid, reads, },);
    // A folder that no longer holds the entry is a process that ended, which {@link NO_STATE} is the answer for.
    if (((typeof state) === 'symbol') || STATE_LETTERS_OF_A_PROCESS_THAT_ENDED.has(state,)) {
      return;
    }
    if (Date.now() >= deadline) {
      throw new Error(
        `${String(pid,)} had not ended when the ${String(within,)} ms this test gives a process it ended was spent: `
          + `its state read ${state}, and only Z or X are a process that ended`,
      );
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the same wait, one look at a time; see doc/lint/sequential-awaits.md
    await wait(LOOK_MILLISECONDS,);
  }
}

/**
 Starts a real process that a shell of the test's puts in the background and leaves, so it is handed to whatever took it in when
 that shell exited and no chain of parents reaches the test.

 This is the shape an agent leaves behind with a background job in a `bash` call, a `setsid`, or a double fork, and it needs no
 service manager: the work is a `sleep` this test ends itself.

 @param folder - the folder the work runs in, where the shell writes the number it was given

 @returns the work's process number and folder, and what ends it

 @example
 ```ts
 await using left = await startAProcessThatLeavesTheRun({ folder: '/x/worktree', },);
 ```
 */
async function startAProcessThatLeavesTheRun({ folder, }: { readonly folder: string },): Promise<LeftTheRun> {
  /**
   The file the shell writes the background job's process number into, which the kernel gave it when it started that job.
   */
  const jobFile = join(folder, 'left-running-job-pid.txt',);
  /**
   The shell that starts the work and goes.
   */
  const caller = spawn(
    'sh',
    [
      '-c',
      `sleep ${String(REAL_PROCESS_SECONDS,)} > /dev/null 2>&1 & echo $! > ${jobFile}`,
    ],
    {
      cwd: folder,
      stdio: 'ignore',
    },
  );
  /**
   The number the kernel gave that shell.
   */
  const { pid: callerPid, } = caller;
  if (callerPid === undefined) {
    throw new Error('the operating system started no shell, so no work was started',);
  }
  await once(
    caller,
    'exit',
  );
  /**
   The work's process number, which the shell got for the job it started.
   */
  const pid = Number((await readFile(jobFile, 'utf8',)).trim(),);
  if ((!Number.isSafeInteger(pid,)) || (pid <= 0)) {
    throw new Error(`the shell wrote no process number into ${jobFile}`,);
  }
  /**
   Ends the work, by the number that shell got for it, and only that one.
   */
  async function stop(): Promise<void> {
    if ((await cgroupShownByMachine({ pid, },)) !== '') {
      process.kill(pid, 'SIGKILL',);
    }
    await waitForTheProcessToEnd({ pid, },);
  }
  // The work is the test's own however this wait ends, so a shell that never went still leaves no `sleep` behind: the number the
  // shell got is held here, and `await using` can register nothing while the helper has not returned.
  try {
    await waitToLeaveTheRun({
      pid,
      from: callerPid,
    },);
  }
  catch (error) {
    await stop();
    throw error;
  }
  return {
    pid,
    folder: await readlink(join(
      REAL_PROCESS_FOLDER,
      String(pid,),
      'cwd',
    ),),
    stop,
    [Symbol.asyncDispose]: stop,
  };
}

/**
 A shell started the way the `process` tool starts one, and the child it runs: both real, and both ended by the test that started
 them.

 The tool runs a command as a child of a shell it started, and that child keeps the shell's number and the shell as its parent; a
 real `systemd-run --user --scope` keeps both as well, as the first review's probe A measured (the payload kept the number
 `systemd-run` was given and the parent that started it, while its control group became the scope's), but it needs this machine's
 user manager, which no test here asks for. So this fixture keeps the tree and leaves the scope's control group out of it.

 Its ending waits on the shell's own end and never on a number leaving the process folder, because a killed process leaves that
 folder only once its parent reaps it and a shell that has gone leaves that to the service manager. Until 2026-11-29 the ending
 also signalled the group only when the name it had taken still had a control group, so a name that had gone by then left the
 shell running and the look at it failed at its bound: the 41.6 s failure of issue 6319, whose mechanism and measurement are in
 `doc/troubleshooting/subagent-driver-suite-fails-under-host-load.md`, "A killed child a suite found still there".
 */
type AShellAndItsChild = {
  /**
   The shell's process number, as the kernel gave it to the test.
   */
  readonly shellPid: number;

  /**
   The child's process number, which the kernel gave the shell when it started it.
   */
  readonly childPid: number;

  /**
   The program the kernel names for the child.
   */
  readonly childProgram: string;

  /**
   Ends the child by its own number and waits for the shell to end, which the kernel reports only after that shell has reaped the
   child it was waiting for.
   */
  readonly stop: () => Promise<void>;

  /**
   The same, so a test that fails partway still ends what it started.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Waits, bounded, for an event the kernel reports of a process the test itself started.

 Every look the driver makes at a process folder answers for a process that ended and was not yet reaped exactly as it answers for
 one that runs, so a wait built out of those looks is a wait on whoever reaps that process, and a test that owns the process has an
 event to wait for instead. A process the test does not own has no such event here, and `waitForTheProcessToEnd` reads that process's
 own state letter for it. The bound is not the subject of any test here: it is what turns a shell that never ends into a failed
 test rather than a held suite.

 @param ended - what the kernel reports, as a promise of the process's own ending

 @param named - the process that never ended, for the message

 @returns what that event answered

 @throws Error when the event has not come when the bound is spent

 @example
 ```ts
 await endWithinTheHandoverWait({ ended: once(shell, 'exit'), named: 'the shell 486667', },);
 ```
 */
async function endWithinTheHandoverWait<Ending>({
  ended,
  named,
}: {
  readonly ended: Promise<Ending>;
  readonly named: string;
},): Promise<Ending> {
  /**
   Which came first: the process's own end, or the bound.
   */
  const outcome = await Promise.race([
    ended,
    wait(
      HANDOVER_WAIT_MILLISECONDS,
      'still-there' as const,
      { ref: false, },
    ),
  ],);
  if (outcome === 'still-there') {
    throw new Error(`${named} had not ended ${String(HANDOVER_WAIT_MILLISECONDS,)} ms after the test ended it`,);
  }
  return outcome;
}

/**
 A state a process folder no longer holds, as a symbol so no letter of a state can be mistaken for it.

 The codes that answer a process that ended are the ones `PROCESS_ENDED_CODES` of `src/process-ended-codes.ts` names: `ENOENT`
 for an entry already removed, and `ESRCH` for a record the kernel no longer has a task for. The answer here is {@link NO_STATE}
 for that case, which a reader needs of a shell that comes and goes while the test waits.
 */
const NO_STATE: unique symbol = Symbol('this account may read no stat entry for the process number',);

/**
 Reads the children the kernel lists for a process, or empty text when that process's own entry has gone.

 The record is the one the kernel keeps per thread (`/proc/<pid>/task/<pid>/children`), so this reads the children of the shell's
 first thread, which is where a shell forks the command it was told to run.

 @param file - the kernel's own record of that process's children

 @returns what it listed, as the kernel wrote it, or empty text when that entry has gone

 @example
 ```ts
 const listed = await childrenListedIn({ file: '/proc/486667/task/486667/children' },);
 ```
 */
async function childrenListedIn({ file, }: { readonly file: string },): Promise<string> {
  try {
    return await readFile(
      file,
      'utf8',
    );
  }
  catch (error) {
    /**
     The code the operating system answered with.
     */
    const { code, } = error as NodeJS.ErrnoException;
    if ((code === 'ENOENT') || (code === 'ESRCH')) {
      return '';
    }
    throw error;
  }
}

/**
 Reads the state a process is in, as `/proc/<pid>/stat` writes it, or {@link NO_STATE} when the process folder no longer holds it.

 The state is the field after the program's name, which the kernel wraps in parentheses and which may hold a space and a parenthesis of
 its own, so the fields are counted from the last `)` rather than from the line's start.

 @param pid - the process's number

 @param reads - how one record of a process is read, which a test hands over its own of

 @returns the state's letter, such as `R` or `Z`, or {@link NO_STATE} when the entry has gone

 @example
 ```ts
 const state = await statShownByMachine({ pid: 486667, },);
 ```
 */
async function statShownByMachine({
  pid,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly pid: number;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<string | typeof NO_STATE> {
  try {
    /**
     The record's text, as the folder holds it.
     */
    const text = await reads.text(join(
      REAL_PROCESS_FOLDER,
      String(pid,),
      'stat',
    ),);
    /**
     The fields that follow the program's name, of which the first is the state.
     */
    const fields = text.slice(text.lastIndexOf(')',),)
      .trim()
      .split(' ',);
    return fields[1] ?? NO_STATE;
  }
  catch (error) {
    /**
     The code the operating system answered with.
     */
    const { code, } = error as NodeJS.ErrnoException;
    if ((code === 'ENOENT') || (code === 'ESRCH')) {
      return NO_STATE;
    }
    throw error;
  }
}

/**
 Reads the program the kernel names for a process, by its number.

 A process that ended between the listing that named it and this read is one the operating system no longer has: Linux answers
 `ESRCH` for a record whose task it released, and `ENOENT` for one already removed, and the driver counts both as a process
 that is gone (`PROCESS_ENDED_CODES` in `src/process-ended-codes.ts`). The answer here is empty text for that case, which is
 what a reader needs of a child that comes and goes while it waits for the one it owns.

 @param pid - the process's number

 @returns the program's name, or empty text when the process folder no longer holds it

 @example
 ```ts
 const program = await programShownByMachine({ pid: 486667, },);
 ```
 */
async function programShownByMachine({ pid, }: { readonly pid: number },): Promise<string> {
  try {
    return (await readFile(
      join(
        REAL_PROCESS_FOLDER,
        String(pid,),
        'comm',
      ),
      'utf8',
    )).trim();
  }
  catch (error) {
    /**
     The code the operating system answered with.
     */
    const { code, } = error as NodeJS.ErrnoException;
    if ((code === 'ENOENT') || (code === 'ESRCH')) {
      return '';
    }
    throw error;
  }
}

/**
 Waits, bounded, until a process has a child running the program given, which it reads from the kernel's own record of that
 process's children.

 The record is the one the kernel keeps per thread (`/proc/<pid>/task/<pid>/children`), and a shell forks the child this reads from
 its own thread. A login shell runs this machine's profile scripts first, and each of those forks a child of its own that ends
 before the work starts: the kernel lists such a child only while it lasts, so a child whose program can no longer be read is one
 of those and not the work the shell was told to run, and the wait goes on. The child that runs that program is the work itself,
 which lasts far longer than the test, so the test owns it by the time it reads anything of it.

 @param pid - the process whose child is waited for

 @param program - the program that child runs, as the kernel names it

 @returns the child's process number

 @throws Error when the process has no child running that program when the bound is spent

 @example
 ```ts
 const child = await waitForAChildRunning({ pid: 486667, program: 'sleep', },);
 ```
 */
async function waitForAChildRunning({
  pid,
  program,
}: {
  readonly pid: number;
  readonly program: string;
},): Promise<number> {
  /**
   The file the kernel writes that process's children into.
   */
  const childrenFile = join(
    REAL_PROCESS_FOLDER,
    String(pid,),
    'task',
    String(pid,),
    'children',
  );
  /**
   When this wait must be over.
   */
  const deadline = Date.now() + SHELL_START_WAIT_MILLISECONDS;
  for (;;) {
    /**
     The children the kernel lists for it and the state of its own entry, read as one look: both records are of the same moment,
     and the pause before the next look is what the bound is made of; see doc/lint/sequential-awaits.md.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- a look, then a pause, then the next look, which is what a bound on a child starting is */
    const [shown, shellState,] = await Promise.all([
      childrenListedIn({ file: childrenFile, },),
      statShownByMachine({ pid, },),
    ],);
    /**
     Those numbers, as the kernel wrote them.
     */
    const listed = shown.trim()
      .split(' ',);
    /**
     What the kernel's own record of the shell said, in the words a failure carries: the state, or that its entry has gone.
     */
    const stateShown = ((typeof shellState) === 'symbol') ? 'no state, so its entry has gone' : shellState;
    /**
     What this look found, which both failures answer with: a shell that never started the work is told apart by this from one
     that started it and lost it.
     */
    const found = `its children listed [${listed.filter((text,) => text !== '',).join(' ',)}] and its own state reads ${stateShown}`;
    // A shell whose own entry has gone is never going to run the work, so this says that now rather than at the bound.
    if ((typeof shellState) === 'symbol') {
      throw new Error(`${String(pid,)} ended before it ran the work: ${found}`,);
    }
    for (const childText of listed) {
      if (childText === '') {
        continue;
      }
      /**
       The program the kernel names for that child, or empty text when it ended before its name could be read.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- each child listed is read in turn until one runs the work
      const named = await programShownByMachine({ pid: Number(childText,), },);
      if (named === program) {
        return Number(childText,);
      }
    }
    if (Date.now() >= deadline) {
      throw new Error(
        `${String(pid,)} started no child running ${program} within ${String(SHELL_START_WAIT_MILLISECONDS,)} ms: ${found}`,
      );
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the same wait, one look at a time; see doc/lint/sequential-awaits.md
    await wait(LOOK_MILLISECONDS,);
  }
}

/**
 Starts a shell the way the `process` tool starts one, which runs a child that keeps working in the folder given.

 @param folder - the folder the shell and its child work in

 @returns the shell's number, the child's number and program, and what ends both

 @example
 ```ts
 await using work = await startAShellWhoseChildWorks({ folder: '/x/worktree', },);
 ```
 */
async function startAShellWhoseChildWorks({ folder, }: { readonly folder: string },): Promise<AShellAndItsChild> {
  // The shell is started as a process group of its own, which is what the tool does with the shell it runs a command in, so the
  // test can end the shell and its child together.
  const shell = spawn(
    'sh',
    [
      '-lc',
      `${WORK_PROGRAM} ${String(REAL_PROCESS_SECONDS,)}; :`,
    ],
    {
      cwd: folder,
      detached: true,
      stdio: 'ignore',
    },
  );
  /**
   The number the kernel gave that shell.
   */
  const { pid: startedPid, } = shell;
  if (startedPid === undefined) {
    throw new Error('the operating system started no shell, so no work was started',);
  }
  /**
   The shell's number, which the check above leaves a number for everything below it, a closure included.
   */
  const shellPid: number = startedPid;
  /**
   The child the shell runs, which keeps the folder and the parent it was given, and which is the work itself rather than one
   of the profile scripts a login shell runs first.
   */
  const childPid = await waitForAChildRunning({
    pid: shellPid,
    program: WORK_PROGRAM,
  },);

  /**
   Ends the work by the number the kernel gave it, and waits for the shell above it to end.

   The shell is waiting for that child, so its own end is the kernel's report that the child was reaped, and what this waits on is
   the tree the test started rather than a count of looks at a process folder. It cannot wait for the number to leave that folder:
   a killed process leaves it only once whichever process holds its parent reaps it, and a `sleep` a shell started leaves the
   folder after the manager that adopted it reaps it, which no test here asks anything of
   (`doc/troubleshooting/a-killed-orphan-stays-a-zombie-until-the-user-manager-reaps-it.md`).
   */
  async function stop(): Promise<void> {
    if ((await cgroupShownByMachine({ pid: childPid, },)) !== '') {
      process.kill(childPid, 'SIGKILL',);
    }
    if ((shell.exitCode !== null) || (shell.signalCode !== null)) {
      return;
    }
    try {
      await endWithinTheHandoverWait({
        ended: once(shell, 'exit',),
        named: `the shell ${String(shellPid,)}`,
      },);
    }
    catch (error) {
      // A shell that outlived its own child is ended through the group it leads, so a failed wait leaves no work of the test behind.
      try {
        process.kill(-shellPid, 'SIGKILL',);
      }
      catch (_error: unknown) {
        // The group is gone already, which is the state the failed wait reported, and the error below is the one worth reading.
      }
      throw error;
    }
  }
  return {
    shellPid,
    childPid,
    childProgram: (await readFile(
      join(
        REAL_PROCESS_FOLDER,
        String(childPid,),
        'comm',
      ),
      'utf8',
    )).trim(),
    stop,
    [Symbol.asyncDispose]: stop,
  };
}

/**
 Writes what the kernel records for one real process into a process folder a test owns.

 The process is real and each record is the one the kernel wrote for it; only the folder they are read from is the test's, which is
 the seam the driver has for every read of a process folder. A working folder is the fixture's, so a process working where the run
 does not is written the same way.

 @param folder - the process folder a test owns

 @param pid - the real process

 @param worksIn - the folder it works in, when the test's listing is to hold it

 @returns nothing

 @example
 ```ts
 await writeRecordsOfRealProcess({ folder: '/x/proc', pid: 486667, worksIn: '/x/worktree', },);
 ```
 */
async function writeRecordsOfRealProcess({
  folder,
  pid,
  worksIn,
}: {
  readonly folder: string;
  readonly pid: number;
  readonly worksIn?: string;
},): Promise<void> {
  /**
   The entry one process has in that folder.
   */
  const entry = join(
    folder,
    String(pid,),
  );
  await mkdir(entry, { recursive: true, },);
  await Promise.all(RECORDS_OF_A_PROCESS.map(async function copied(record,) {
    await writeFile(
      join(entry, record,),
      await readFile(
        join(
          REAL_PROCESS_FOLDER,
          String(pid,),
          record,
        ),
        'utf8',
      ),
    );
  },),);
  if (worksIn !== undefined) {
    await symlink(
      worksIn,
      join(entry, 'cwd',),
      'dir',
    );
  }
}

/**
 Reads the whole chain of processes that started one real process, from this machine's own records of them.

 @param pid - the real process

 @returns every process that started it, the one nearest it first, and never the first process itself

 @example
 ```ts
 const ancestors = await ancestorsOf({ pid: 486667, },);
 ```
 */
async function ancestorsOf({ pid, }: { readonly pid: number },): Promise<readonly number[]> {
  /**
   The chain read so far, whose last entry is the process whose parent is read next.
   */
  const chain = [pid,];
  for (;;) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each link names the process whose parent is read next
    const parent = await realParentOf({ pid: chain.at(-1,) ?? pid, },);
    if (parent <= FIRST_PROCESS) {
      return chain.slice(1,);
    }
    chain.push(parent,);
  }
}

/**
 Writes the record of every process that started the one given, so a fixture holds the whole chain a reader follows.

 An ancestor carries no working folder, so the listing of a fixture never counts one as a process working somewhere: only the chain
 of parents a reader walks is complete.

 @param folder - the process folder a test owns

 @param pid - the real process whose ancestors are written

 @returns nothing

 @example
 ```ts
 await writeParentChainOf({ folder: '/x/proc', pid: 486667, },);
 ```
 */
async function writeParentChainOf({
  folder,
  pid,
}: {
  readonly folder: string;
  readonly pid: number;
},): Promise<void> {
  await Promise.all((await ancestorsOf({ pid, },)).map(async function wrote(ancestor,) {
    /**
     The entry that ancestor has in the fixture.
     */
    const entry = join(
      folder,
      String(ancestor,),
    );
    await mkdir(entry, { recursive: true, },);
    await writeFile(
      join(entry, 'stat',),
      await readFile(
        join(
          REAL_PROCESS_FOLDER,
          String(ancestor,),
          'stat',
        ),
        'utf8',
      ),
    );
  },),);
}

/**
 Writes one process into a process folder a test owns.

 @param folder - the process folder

 @param pid - the process's number

 @param cgroup - the control group it is in

 @param worksIn - the folder it works in

 @param command - the program the kernel names for it

 @param parentPid - the process that started it, which a chain of parents follows

 @returns nothing

 @example
 ```ts
 await writeProcess({ folder: '/x/proc', pid: 12, cgroup: '0::/a.scope', worksIn: '/repo', command: 'bash', parentPid: 11, },);
 ```
 */
async function writeProcess({
  folder,
  pid,
  cgroup,
  worksIn,
  command,
  parentPid = FIRST_PROCESS,
}: {
  readonly folder: string;
  readonly pid: number;
  readonly cgroup: string;
  readonly worksIn: string;
  readonly command: string;
  readonly parentPid?: number;
},): Promise<void> {
  await mkdir(join(
    folder,
    String(pid,),
  ), { recursive: true, },);
  await writeFile(
    join(
      folder,
      String(pid,),
      'cgroup',
    ),
    `${cgroup}\n`,
  );
  await writeFile(
    join(
      folder,
      String(pid,),
      'comm',
    ),
    `${command}\n`,
  );
  await symlink(
    worksIn,
    join(
      folder,
      String(pid,),
      'cwd',
    ),
    'dir',
  );
  // The record of who started it, as the kernel writes its first four fields: the number, the program's name in parentheses, the
  // state, and the process that started it. A real one is `/proc/<pid>/stat`.
  await writeFile(
    join(
      folder,
      String(pid,),
      'stat',
    ),
    `${String(pid,)} (${command}) S ${String(parentPid,)}\n`,
  );
}

/**
 Writes the driver's own entry into a process folder a test owns, so the run's own unit is known.

 @param folder - the process folder

 @param cgroup - the control group of the run's own unit

 @returns nothing

 @example
 ```ts
 await writeSelf({ folder: '/x/proc', cgroup: theRunsUnit(), },);
 ```
 */
async function writeSelf({
  folder,
  cgroup,
}: {
  readonly folder: string;
  readonly cgroup: string;
},): Promise<void> {
  await mkdir(join(folder, 'self',), { recursive: true, },);
  await writeFile(
    join(folder, 'self', 'cgroup',),
    `${cgroup}\n`,
  );
}


/**
 A manager that answers what it says about every unit it is asked about.

 @param request - what it answers, and where to note what it was asked

 @returns how a command is run for this read

 @example
 ```ts
 const run = aManagerAnswering({ status: 0, stdout: 'active\n', asked, },);
 ```
 */
function aManagerAnswering({
  status,
  stdout,
  asked = [],
}: {
  readonly status: number;
  readonly stdout: string;
  readonly asked?: string[][];
},): RunCommand {
  return async function answered(request,) {
    asked.push([...request.words,],);
    return {
      status,
      stdout,
      stderr: '',
    } satisfies CommandOutput;
  };
}

/**
 Builds an error shaped like the one Node raises for a failed system call.

 @param code - the name the operating system gave the failure, such as `ESRCH`

 @param syscall - the call the message names

 @returns the error, carrying its code as a property of its own, as Node's does

 @example
 ```ts
 const refused = systemCallError({ code: 'ESRCH', syscall: 'read', },);
 ```
 */
function systemCallError({
  code,
  syscall,
}: {
  readonly code: string;
  readonly syscall: string;
},): NodeJS.ErrnoException {
  const error: NodeJS.ErrnoException = new Error(`${code}: no such process, ${syscall}`,);
  error.code = code;
  error.syscall = syscall;
  return error;
}

/**
 Reads of a process folder a test hands over, where one read answers an error instead of the record the folder holds.

 The folder is this machine's own reading apart from that one path, so a case says which record the kernel answers an error for
 and every other record is read as it really is.

 @param read - which read answers the error, a record's text or the folder a `cwd` link names

 @param suffix - the end of the path that read answers the error for

 @param thrown - what that read throws

 @returns the reads, for the folder a case wrote

 @example
 ```ts
 const reads = readsRefusing({ read: 'text', suffix: '/101/cgroup', thrown: refused, },);
 ```
 */
function readsRefusing({
  read,
  suffix,
  thrown,
}: {
  readonly read: 'text' | 'link';
  readonly suffix: string;
  readonly thrown: NodeJS.ErrnoException;
},): {
  readonly text: (path: string) => Promise<string>;
  readonly link: (path: string) => Promise<string>;
} {
  return {
    text: async function textOf(path: string,) {
      if ((read === 'text') && path.endsWith(suffix,)) {
        throw thrown;
      }
      return await readFile(path, 'utf8',);
    },
    link: async function linkAt(path: string,) {
      if ((read === 'link') && path.endsWith(suffix,)) {
        throw thrown;
      }
      return await readlink(path,);
    },
  };
}

/**
 Reads of a process folder a test stands in for, where one process's records answer what a case says rather than what this machine
 holds: the state its `stat` record carries, and the control group record beside it.

 The `stat` record is the kernel's first four fields, written the way `writeProcess` writes them: the number, the program's name in
 parentheses, the state, and the process that started it. The records are a stand-in for the kernel's own, written here rather than
 copied from a capture, and no claim about a real process rests on them.

 @param pid - the process number these reads answer for

 @param state - the state letter, or nothing when the folder no longer holds the entry

 @param cgroup - the control group record, which a process that ended and was not yet reaped still answers, or nothing when the
 kernel answers the record with `ENOENT`

 @returns the reads, for a process folder that holds nothing else

 @example
 ```ts
 const reads = readsOfAProcessState({ pid: 486667, state: 'Z', cgroup: aScopeOfItsOwn(), },);
 ```
 */
function readsOfAProcessState({
  pid,
  state,
  cgroup,
}: {
  readonly pid: number;
  readonly state?: string;
  readonly cgroup?: string;
},): ReadsOfAProcessFolder {
  /**
   The answer for a record the folder no longer holds, which is what the kernel gives for a process that is gone.
   */
  function gone(syscall: string,): NodeJS.ErrnoException {
    return systemCallError({ code: 'ENOENT', syscall, },);
  }
  return {
    text: async function textOf(path: string,) {
      if (path.endsWith(`/${String(pid,)}/stat`,)) {
        if (state === undefined) {
          throw gone('open',);
        }
        return `${String(pid,)} (${WORK_PROGRAM}) ${state} ${String(FIRST_PROCESS,)}\n`;
      }
      if (path.endsWith(`/${String(pid,)}/cgroup`,)) {
        if (cgroup === undefined) {
          throw gone('open',);
        }
        return `${cgroup}\n`;
      }
      throw gone('open',);
    },
    link: async function linkAt(_path: string,) {
      throw gone('readlink',);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: workTheToolReportedIn.name,
      children: [
        it({
          name: 'reads the process one tool answer names, and drops it once a later answer reports it ended',
          fn: async () => {
            /**
             A feed whose tool started a process and later reported it gone.
             */
            const shown = [
              aToolAnswer({
                action: 'start',
                process: aProcess({},),
              },),
              aToolAnswer({
                action: 'update',
                process: aProcess({},),
              },),
              aToolAnswer({
                action: 'list',
                processes: [aProcess({ status: 'exited', exitCode: 0, },),],
              },),
              '',
            ].join('\n',);
            expect(workTheToolReportedIn({ feedShown: shown, },),).toEqual([],);
          },
        },),
        it({
          name: 'reads one process out of a list, with the folder and command the tool recorded, and leaves a failed answer out',
          fn: async () => {
            /**
             A feed with a list of two processes, one of them running, and an answer the tool failed.
             */
            const shown = [
              aToolAnswer({
                action: 'list',
                processes: [
                  aProcess({},),
                  aProcess({
                    id: 'proc_8bce',
                    name: 'clippy',
                    pid: 486_668,
                    status: 'exited',
                  },),
                ],
              },),
              JSON.stringify({
                kind: 'tool_end',
                tool: 'process',
                isError: true,
                result: JSON.stringify({ details: { action: 'start', process: aProcess({ id: 'proc_bad', },), }, },),
              },),
              '',
            ].join('\n',);
            expect(workTheToolReportedIn({ feedShown: shown, },),).toEqual([{
              id: 'proc_7adb',
              name: 'native-build-2',
              pid: 486_667,
              command: `cd ${aWorktree()} && systemd-run --user --scope -- pants --no-pantsd export-codegen //package/x:build`,
              cwd: aWorktree(),
              status: 'running',
            },],);
          },
        },),
        it({
          name: 'reads the process a tool answered with from the feed the driver writes, where the answer is longer than a line keeps',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The feed a run of this driver leaves behind.
             */
            const shown = await aFeedTheDriverWrote({
              folder: folder.path,
              answers: [aLongAnswerAbout(aProcess({},),),],
            },);
            /**
             The tool_end line the feed kept, whose result is only a preview of that answer.
             */
            const toolEnd = shown.split('\n',)
              .filter((line,) => line !== '')
              .map((line,) => JSON.parse(line,) as PiRecord,)
              .find((entry,) => entry.kind === 'tool_end',);
            // The fixture is the defect: the line the feed keeps holds text that is no JSON document, so a reader parsing it
            // throws `Unterminated string in JSON`. The record beside it holds the answer whole.
            expect(function parsedTheLine() {
              return JSON.parse(String(toolEnd?.result,),) as unknown;
            },).toThrow(SyntaxError,);
            expect(workTheToolReportedIn({ feedShown: shown, },),).toEqual([{
              id: 'proc_7adb',
              name: 'native-build-2',
              pid: 486_667,
              command: `cd ${aWorktree()} && systemd-run --user --scope -- pants --no-pantsd export-codegen //package/x:build`,
              cwd: aWorktree(),
              status: 'running',
            },],);
          },
        },),
        it({
          name: 'reads no work from a feed that kept only a cut preview of the tool answer',
          fn: async () => {
            /**
             A feed written before the record of a whole tool answer existed, whose one answer is longer than a line keeps.
             */
            const shown = `${JSON.stringify({
              kind: 'tool_end',
              tool: 'process',
              isError: false,
              result: preview({
                value: aLongAnswerAbout(aProcess({},),),
                length: FEED_PREVIEW_CHARACTERS.toolResult,
              },),
            },)}\n`;
            expect(workTheToolReportedIn({ feedShown: shown, },),).toEqual([],);
          },
        },),
        it({
          name: 'reads the work a feed\'s whole records name while the driver is still writing the line after them',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A feed the driver wrote.
             */
            const written = await aFeedTheDriverWrote({
              folder: folder.path,
              answers: [aLongAnswerAbout(aProcess({},),),],
            },);
            /**
             The same feed as a reader sees it while the driver is still writing its next record.
             */
            const beingWritten = `${written}{"kind":"processes","processes":[{"id":"proc_9`;
            expect(workTheToolReportedIn({ feedShown: beingWritten, },),).toEqual([{
              id: 'proc_7adb',
              name: 'native-build-2',
              pid: 486_667,
              command: `cd ${aWorktree()} && systemd-run --user --scope -- pants --no-pantsd export-codegen //package/x:build`,
              cwd: aWorktree(),
              status: 'running',
            },],);
          },
        },),
        it({
          name: 'names a whole line that is no record rather than reading the run\'s work as none',
          fn: async () => {
            expect(
              () =>
                workTheToolReportedIn({
                  feedShown: `${aToolAnswer({ action: 'list', processes: [aProcess({},),], },)}\nnot a record at all\n`,
                },),
            ).toThrow(SyntaxError,);
          },
        },),
      ],
    },),
    describe({
      name: unitNamedBy.name,
      children: [
        it({
          name: 'reads the unit a command starts of its own, in either spelling, and answers nothing when it names none',
          fn: async () => {
            expect(unitNamedBy({ command: 'systemd-run --user --unit=pi-build -- true', },),).toEqual({ unit: 'pi-build', },);
            expect(unitNamedBy({ command: 'systemd-run --user --unit pi-build -- true', },),).toEqual({ unit: 'pi-build', },);
            expect(unitNamedBy({ command: 'systemd-run --user --scope -- true', },),).toEqual({},);
            expect(unitNamedBy({ command: 'pants --no-pantsd export-codegen //package/x:build', },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: cgroupOf.name,
      children: [
        it({
          name: 'answers no control group for a process that ended while its record was read, and hands back a read that failed for another reason',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes.
             */
            const processes = join(folder.path, 'proc',);
            await writeProcess({
              folder: processes,
              pid: 101,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'bash',
            },);
            // The record of a process the kernel has released: the folder is still listed while the read answers `ESRCH`, so the
            // process is gone rather than the read being one that failed.
            expect(await cgroupOf({
              processFolder: processes,
              entry: '101',
              reads: readsRefusing({
                read: 'text',
                suffix: '/101/cgroup',
                thrown: systemCallError({ code: 'ESRCH', syscall: 'read', },),
              },),
            },),).toBe('',);
            /**
             A read that failed for a reason that names no ended process.
             */
            const refused = systemCallError({ code: 'EIO', syscall: 'read', },);
            /**
             What the read threw, when it threw.
             */
            let thrown: unknown;
            try {
              await cgroupOf({
                processFolder: processes,
                entry: '101',
                reads: readsRefusing({
                  read: 'text',
                  suffix: '/101/cgroup',
                  thrown: refused,
                },),
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBe(refused,);
          },
        },),
      ],
    },),
    describe({
      name: waitForTheProcessToEnd.name,
      children: [
        it({
          name: 'keeps waiting while the state says the process runs, though the folder answers no control group, and names the state it read when the bound is spent',
          fn: async () => {
            /**
             The reads of the process folder this control stands in for: a process that runs, whose control group record the folder
             answers no more.
             */
            const reads = readsOfAProcessState({ pid: CONTROL_PID, state: 'R', },);
            // The evidence the wait read before this: the control group, which the folder answers as empty for a process that runs as
            // it does for one that ended, so that look calls this process ended.
            expect(await cgroupOf({ processFolder: REAL_PROCESS_FOLDER, entry: String(CONTROL_PID,), reads, },),).toBe('',);
            /**
             What the wait threw, when it threw.
             */
            let thrown: unknown;
            try {
              await waitForTheProcessToEnd({
                pid: CONTROL_PID,
                reads,
                within: CONTROL_WAIT_MILLISECONDS,
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBeInstanceOf(Error,);
            expect((thrown as Error).message,).toContain(`${String(CONTROL_PID,)} had not ended`,);
            expect((thrown as Error).message,).toContain('its state read R',);
            expect((thrown as Error).message,).toContain(`${String(CONTROL_WAIT_MILLISECONDS,)} ms`,);
          },
        },),
        it({
          name: 'reads a state of Z as a process that ended, though its control group record still answers',
          fn: async () => {
            /**
             The reads of the process folder this control stands in for: a process that ended and was not yet reaped, so its own
             record says `Z` while its control group record still answers.
             */
            const reads = readsOfAProcessState({
              pid: CONTROL_PID,
              state: 'Z',
              cgroup: aScopeOfItsOwn(),
            },);
            // The evidence the wait read before this: the control group, which still answers for a process the kernel holds and has not
            // let go of, so that look calls this process still there until whoever reaps it does.
            expect(await cgroupOf({ processFolder: REAL_PROCESS_FOLDER, entry: String(CONTROL_PID,), reads, },),).toBe(aScopeOfItsOwn(),);
            expect(await waitForTheProcessToEnd({
              pid: CONTROL_PID,
              reads,
              within: CONTROL_WAIT_MILLISECONDS,
            },),).toBeUndefined();
          },
        },),
        it({
          name: 'reads a folder that no longer holds the entry as a process that ended, whether the kernel answers ENOENT or ESRCH',
          fn: async () => {
            await waitForTheProcessToEnd({
              pid: CONTROL_PID,
              reads: readsOfAProcessState({ pid: CONTROL_PID, },),
              within: CONTROL_WAIT_MILLISECONDS,
            },);
            await waitForTheProcessToEnd({
              pid: CONTROL_PID,
              reads: {
                text: async function textOf() {
                  throw systemCallError({ code: 'ESRCH', syscall: 'read', },);
                },
                link: async function linkAt() {
                  throw systemCallError({ code: 'ESRCH', syscall: 'read', },);
                },
              },
              within: CONTROL_WAIT_MILLISECONDS,
            },);
          },
        },),
      ],
    },),
    describe({
      name: workOutlivingTheTurnIn.name,
      children: [
        it({
          name: 'names a scope the agent made that works in the run folders, and counts neither the run own unit nor another folder',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes, whose own entry is the run's unit.
             */
            const processes = join(folder.path, 'proc',);
            await writeSelf({
              folder: processes,
              cgroup: theRunsUnit(),
            },);
            // The run's own Pi, which the run's unit holds and which started the work below it.
            await writeProcess({
              folder: processes,
              pid: 100,
              cgroup: theRunsUnit(),
              worksIn: aWorktree(),
              command: 'node',
            },);
            // The build the agent started in a scope of its own, which left the run's unit and kept the run's folder and the
            // parent that started it.
            await writeProcess({
              folder: processes,
              pid: 101,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'bash',
              parentPid: 100,
            },);
            await writeProcess({
              folder: processes,
              pid: 102,
              cgroup: aScopeOfItsOwn(),
              worksIn: '/elsewhere',
              command: 'sleep',
              parentPid: 100,
            },);
            expect(await workOutlivingTheTurnIn({
              runFolder: folder.path,
              workingFolder: aWorktree(),
              processFolder: processes,
              ownProcess: 100,
              run: async function answered() {
                return {
                  status: 1,
                  stdout: 'inactive\n',
                  stderr: '',
                };
              },
            },),).toEqual(['101 bash',],);
            expect(await cgroupOf({
              processFolder: processes,
              entry: '100',
            },),).toBe(theRunsUnit(),);
            expect(await cgroupOf({
              processFolder: processes,
              entry: 'nobody',
            },),).toBe('',);
          },
        },),
        it({
          name: 'names the work the process tool reported while its number is still there, and asks no manager about it',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes, whose own entry is the run's unit.
             */
            const processes = join(folder.path, 'proc',);
            await writeSelf({
              folder: processes,
              cgroup: theRunsUnit(),
            },);
            await writeProcess({
              folder: processes,
              pid: 101,
              cgroup: theRunsUnit(),
              worksIn: aWorktree(),
              command: 'bash',
            },);
            await writeFile(
              join(folder.path, 'feed.jsonl',),
              `${aToolAnswer({ action: 'list', processes: [aProcess({ pid: 101, },),], },)}\n`,
            );
            expect(await workOutlivingTheTurnIn({
              runFolder: folder.path,
              workingFolder: aWorktree(),
              processFolder: processes,
              ownProcess: 100,
              run: async function answered() {
                return {
                  status: 1,
                  stdout: 'inactive\n',
                  stderr: '',
                };
              },
            },),).toEqual(['proc_7adb (native-build-2) 101 cd /repo/.claude/worktrees/pi-copy-route && systemd-run --user --scope -- pants --no-pantsd export-codegen //package/x:build',],);
          },
        },),
        it({
          name: 'asks the manager about a unit the tool named when the number it held has gone, and answers nothing when that unit is not active',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes, which holds no process of the run.
             */
            const processes = join(folder.path, 'proc',);
            await mkdir(processes, { recursive: true, },);
            await writeFile(
              join(folder.path, 'feed.jsonl',),
              `${aToolAnswer({
                action: 'start',
                process: aProcess({
                  command: 'systemd-run --user --unit=pi-build-2 -- pants --no-pantsd export-codegen //package/x:build',
                  pid: 999_999,
                },),
              },)}\n`,
            );
            /**
             What the manager was asked, and what it answers.
             */
            const asked: string[][] = [];
            /**
             A manager that holds the unit.
             */
            const holding = aManagerAnswering({
              status: 0,
              stdout: 'active\n',
              asked,
            },);
            expect(await workOutlivingTheTurnIn({
              runFolder: folder.path,
              workingFolder: aWorktree(),
              processFolder: processes,
              ownProcess: 100,
              run: holding,
            },),).toEqual(['proc_7adb (native-build-2) 999999 systemd-run --user --unit=pi-build-2 -- pants --no-pantsd export-codegen //package/x:build',],);
            expect(asked,).toEqual([[
              '--user',
              'is-active',
              'pi-build-2',
            ],],);
            /**
             A manager that holds nothing.
             */
            const holdingNothing = aManagerAnswering({
              status: 3,
              stdout: 'inactive\n',
            },);
            expect(await workOutlivingTheTurnIn({
              runFolder: folder.path,
              workingFolder: aWorktree(),
              processFolder: processes,
              ownProcess: 100,
              run: holdingNothing,
            },),).toEqual([],);
          },
        },),
        it({
          name: 'keeps a real process descended from the run that works in the run folder in a control group other than the run own unit',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The folder the run works in.
             */
            const workingFolder = join(folder.path, 'worktree',);
            await mkdir(workingFolder, { recursive: true, },);
            /**
             The process folder a test writes, whose own entry is the run's unit.
             */
            const processes = join(folder.path, 'proc',);
            await writeSelf({
              folder: processes,
              cgroup: theRunsUnit(),
            },);
            // The work the run started: a real process this test starts, which descends from this test's own process. The test's
            // own number plays the run's own, as the driver's number does for a run. The run's own unit is a stand-in name, because
            // a real unit is the manager's to make and a unit test asks no manager for one, and the control group is the one the
            // kernel reports for that process.
            await using build = await startARealProcess({ folder: workingFolder, },);
            await writeRecordsOfRealProcess({
              folder: processes,
              pid: build.pid,
              worksIn: workingFolder,
            },);
            /**
             What the fixture's own record says the kernel names that process, which the driver's line carries: the name of a process
             that has not run its program yet is the one of the process that started it, and the line is about descent either way.
             */
            const named = (await readFile(
              join(
                processes,
                String(build.pid,),
                'comm',
              ),
              'utf8',
            )).trim();
            expect(await workOutlivingTheTurnIn({
              runFolder: folder.path,
              workingFolder,
              processFolder: processes,
              ownProcess: process.pid,
              run: async function answered() {
                return {
                  status: 1,
                  stdout: 'inactive\n',
                  stderr: '',
                };
              },
            },),).toEqual([`${String(build.pid,)} ${named}`,],);
          },
        },),
        it({
          name: 'never counts a real process another session started that works in the run folder, which held two runs of 2026-11-19 on their wall clocks',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The folder the run works in.
             */
            const workingFolder = join(folder.path, 'worktree',);
            await mkdir(workingFolder, { recursive: true, },);
            /**
             The process folder a test writes, whose own entry is the run's unit.
             */
            const processes = join(folder.path, 'proc',);
            await writeSelf({
              folder: processes,
              cgroup: theRunsUnit(),
            },);
            // The run's own process: a real process of this test's that stands beside the other one rather than above it, as the
            // driver of a run stands beside another session's.
            await using theRun = await startARealProcess({ folder: folder.path, },);
            // The process another session started: a real process of this test's, working in the run's own folder, which descends
            // from this test and never from the run.
            await using anotherSession = await startARealProcess({ folder: workingFolder, },);
            await writeRecordsOfRealProcess({
              folder: processes,
              pid: anotherSession.pid,
              worksIn: workingFolder,
            },);
            // The whole chain above it, so the reader that follows parents reads a chain that ends at the first process rather than
            // one the fixture left short.
            await writeParentChainOf({
              folder: processes,
              pid: anotherSession.pid,
            },);
            expect(await workOutlivingTheTurnIn({
              runFolder: folder.path,
              workingFolder,
              processFolder: processes,
              ownProcess: theRun.pid,
              run: async function answered() {
                return {
                  status: 1,
                  stdout: 'inactive\n',
                  stderr: '',
                };
              },
            },),).toEqual([],);
          },
        },),
        it({
          name: 'never names a real process the run left behind that has left its own process tree, though it works in the run folder',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The folder the run works in.
             */
            const workingFolder = join(folder.path, 'worktree',);
            await mkdir(workingFolder, { recursive: true, },);
            /**
             The process folder a test writes, whose own entry is the run's unit.
             */
            const processes = join(folder.path, 'proc',);
            await writeSelf({
              folder: processes,
              cgroup: theRunsUnit(),
            },);
            // The work: a real `sleep` a shell of this test's puts in the background and leaves, as a bash call does with a
            // background job, a `setsid` or a double fork, so whatever took it in when that shell exited is its parent.
            await using left = await startAProcessThatLeavesTheRun({ folder: workingFolder, },);
            // The premises: it is alive, it works in the run's own folder, and no chain of parents reaches this test. The run's own
            // unit is a stand-in name, so the control group these records hold is the one the kernel wrote for a process outside it.
            expect(await cgroupShownByMachine({ pid: left.pid, },),).not.toBe('',);
            expect(left.folder,).toBe(workingFolder,);
            expect(await descendsFrom({
              processFolder: REAL_PROCESS_FOLDER,
              pid: left.pid,
              rootPid: process.pid,
            },),).toBe(false,);
            // The rule before descent counted it, because its folder and its control group matched: that is the shape this test
            // pins, and the driver names nothing for it now.
            await writeRecordsOfRealProcess({
              folder: processes,
              pid: left.pid,
              worksIn: workingFolder,
            },);
            /**
             What a manager would be asked, which is nothing: the feed is empty, so no record names a unit, and the process table's
             answer never asks one.
             */
            const askedOfAManager: string[][] = [];
            expect(await workOutlivingTheTurnIn({
              runFolder: folder.path,
              workingFolder,
              processFolder: processes,
              ownProcess: process.pid,
              run: aManagerAnswering({
                status: 3,
                stdout: 'inactive\n',
                asked: askedOfAManager,
              },),
            },),).toEqual([],);
            expect(askedOfAManager,).toEqual([],);
            // The test ends its own `sleep` by the number its shell got, and nothing else. What `stop` waits for is the process's
            // own state letter, `Z` or `X`, or an entry the folder no longer holds: a killed process the user manager has not reaped
            // yet still answers its control group record, and whoever reaps it is no party to the test. So the check here reads
            // the state of that one process and accepts an entry that has gone, rather than requiring the manager to have reaped it.
            await left.stop();
            /**
             What the kernel's record says of the process this test started, or that its entry has gone.
             */
            const stateAfterStop = await statShownByMachine({ pid: left.pid, },);
            expect(
              ((typeof stateAfterStop) === 'symbol')
                || STATE_LETTERS_OF_A_PROCESS_THAT_ENDED.has(stateAfterStop,),
            ).toBe(true,);
          },
        },),
        it({
          name: 'names a real child a shell started the way the process tool starts one, through the run own process tree',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The folder the run works in.
             */
            const workingFolder = join(folder.path, 'worktree',);
            await mkdir(workingFolder, { recursive: true, },);
            /**
             The process folder a test writes, whose own entry is the run's unit.
             */
            const processes = join(folder.path, 'proc',);
            await writeSelf({
              folder: processes,
              cgroup: theRunsUnit(),
            },);
            // The route the README recommends: work started as a child of a shell keeps the parent it was given, so the run's own
            // process tree holds it. A `systemd-run --user --scope` keeps the same tree (the first review's probe A measured the
            // payload keeping the number and the parent while its control group becomes the scope's), and a plain child is what a
            // test can start without this machine's user manager.
            await using work = await startAShellWhoseChildWorks({ folder: workingFolder, },);
            // The shell is the test's own child, as the tool's shell is the Pi's, so the test's number plays the run's own.
            expect(await realParentOf({ pid: work.shellPid, },),).toBe(process.pid,);
            expect(await realParentOf({ pid: work.childPid, },),).toBe(work.shellPid,);
            expect(await cgroupShownByMachine({ pid: work.childPid, },),).not.toBe('',);
            // Both are written into the fixture: the shell so the chain of parents has its link, and the child as the work itself,
            // which works in the run's folder.
            await writeRecordsOfRealProcess({
              folder: processes,
              pid: work.shellPid,
            },);
            await writeRecordsOfRealProcess({
              folder: processes,
              pid: work.childPid,
              worksIn: workingFolder,
            },);
            /**
             What a manager would be asked, which is nothing: the feed is empty, so no record names a unit.
             */
            const askedOfAManager: string[][] = [];
            expect(await workOutlivingTheTurnIn({
              runFolder: folder.path,
              workingFolder,
              processFolder: processes,
              ownProcess: process.pid,
              run: aManagerAnswering({
                status: 3,
                stdout: 'inactive\n',
                asked: askedOfAManager,
              },),
            },),).toEqual([`${String(work.childPid,)} ${work.childProgram}`,],);
            expect(askedOfAManager,).toEqual([],);
            // The test ends the shell and the child it started, and nothing else. Both are gone from the process folder once the
            // shell has ended, because the shell reaped the child it was waiting for before it went.
            await work.stop();
            expect(await cgroupShownByMachine({ pid: work.childPid, },),).toBe('',);
            expect(await cgroupShownByMachine({ pid: work.shellPid, },),).toBe('',);
          },
        },),
        it({
          name: 'treats ESRCH from any record of a process as the record being gone, keeping its program unknown but naming no work for its control group or its parent',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The folder the run works in.
             */
            const workingFolder = join(folder.path, 'worktree',);
            await mkdir(workingFolder, { recursive: true, },);
            /**
             The process folder a test writes, whose own entry is the run's unit.
             */
            const processes = join(folder.path, 'proc',);
            await writeSelf({
              folder: processes,
              cgroup: theRunsUnit(),
            },);
            // The work the run started: a process in a scope of its own that works in the run's folder and descends from the run.
            // The run's own Pi is written beside it, so the chain of parents reaches the process that plays the run's own.
            await writeProcess({
              folder: processes,
              pid: 100,
              cgroup: theRunsUnit(),
              worksIn: aWorktree(),
              command: 'node',
              parentPid: process.pid,
            },);
            await writeProcess({
              folder: processes,
              pid: 101,
              cgroup: aScopeOfItsOwn(),
              worksIn: workingFolder,
              command: 'bash',
              parentPid: 100,
            },);
            /**
             What the manager answers, which no case here asks it about a unit.
             */
            const run = aManagerAnswering({
              status: 3,
              stdout: 'inactive\n',
            },);
            /**
             Each record the driver reads of that process, with what the run is left waiting for when the kernel answers `ESRCH`
             for it: the program is unknown while the entry is there, and no control group or parent means no work of the run.
             */
            const records: readonly (readonly [string, readonly string[]])[] = [
              ['/101/comm', ['101 ?',],],
              ['/101/cgroup', [],],
              ['/101/stat', [],],
            ];
            for (const [record, leftRunning,] of records) {
              // A process that ended while one of its records was read is gone exactly as one whose record is already missing is:
              // the scan answers, rather than ending the run on a read that failed.
              // oxlint-disable-next-line eslint/no-await-in-loop -- one record after another, each a whole scan of the same folder; see doc/lint/sequential-awaits.md
              expect(await workOutlivingTheTurnIn({
                runFolder: folder.path,
                workingFolder,
                processFolder: processes,
                ownProcess: process.pid,
                run,
                reads: readsRefusing({
                  read: 'text',
                  suffix: record,
                  thrown: systemCallError({ code: 'ESRCH', syscall: 'read', },),
                },),
              },),).toEqual(leftRunning,);
            }
          },
        },),
      ],
    },),
    describe({
      name: descendsFrom.name,
      children: [
        it({
          name: 'reaches the run own process along a chain of parents, and answers nothing for a root the chain never names',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes.
             */
            const processes = join(folder.path, 'proc',);
            await writeProcess({
              folder: processes,
              pid: 300,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'bash',
              parentPid: 200,
            },);
            await writeProcess({
              folder: processes,
              pid: 200,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'systemd-run',
              parentPid: 100,
            },);
            await writeProcess({
              folder: processes,
              pid: 100,
              cgroup: theRunsUnit(),
              worksIn: aWorktree(),
              command: 'node',
              parentPid: 99,
            },);
            expect(await descendsFrom({
              processFolder: processes,
              pid: 300,
              rootPid: 100,
            },),).toBe(true,);
            expect(await descendsFrom({
              processFolder: processes,
              pid: 300,
              rootPid: 99,
            },),).toBe(true,);
            expect(await descendsFrom({
              processFolder: processes,
              pid: 300,
              rootPid: 777,
            },),).toBe(false,);
            // A process is no descendant of itself, which is what keeps the run's own process out of its own work.
            expect(await descendsFrom({
              processFolder: processes,
              pid: 100,
              rootPid: 100,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'ends at a record it cannot read rather than naming a process the run never started',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes.
             */
            const processes = join(folder.path, 'proc',);
            await writeProcess({
              folder: processes,
              pid: 300,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'bash',
              parentPid: 200,
            },);
            // The record of the process that started it is not there: one that ended while the read was under way leaves the same
            // hole in a process folder, and no chain then says where the process came from.
            expect(await descendsFrom({
              processFolder: processes,
              pid: 300,
              rootPid: 100,
            },),).toBe(false,);
            expect(await descendsFrom({
              processFolder: processes,
              pid: 404,
              rootPid: 100,
            },),).toBe(false,);
            await writeProcess({
              folder: processes,
              pid: 200,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'systemd-run',
              parentPid: 100,
            },);
            // Another account's process, whose folder this one may not read: the folder a link is in decides whether the link may
            // be read, so an unsearchable one is what such a process looks like from here. It is searchable again when this test
            // ends, whether it ends well or not, so the folder it made can be removed.
            await chmod(join(
              processes,
              '200',
            ), 0o000,);
            await using madeReadableAgain = {
              async [Symbol.asyncDispose]() {
                await chmod(join(
                  processes,
                  '200',
                ), 0o700,);
              },
            };
            expect(await descendsFrom({
              processFolder: processes,
              pid: 300,
              rootPid: 100,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'ends rather than following a record that names a process as its own ancestor, or two as each other',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes.
             */
            const processes = join(folder.path, 'proc',);
            await writeProcess({
              folder: processes,
              pid: 300,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'bash',
              parentPid: 300,
            },);
            await writeProcess({
              folder: processes,
              pid: 301,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'bash',
              parentPid: 302,
            },);
            await writeProcess({
              folder: processes,
              pid: 302,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'bash',
              parentPid: 301,
            },);
            // A process that names itself as the one that started it, and is the run's own process besides: no descendant of
            // itself either way.
            await writeProcess({
              folder: processes,
              pid: 500,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'bash',
              parentPid: 500,
            },);
            expect(await descendsFrom({
              processFolder: processes,
              pid: 300,
              rootPid: 100,
            },),).toBe(false,);
            expect(await descendsFrom({
              processFolder: processes,
              pid: 301,
              rootPid: 100,
            },),).toBe(false,);
            expect(await descendsFrom({
              processFolder: processes,
              pid: 500,
              rootPid: 500,
            },),).toBe(false,);
            expect(await descendsFrom({
              processFolder: processes,
              pid: 500,
              rootPid: 100,
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: parentOfProcess.name,
      children: [
        it({
          name: 'reads the parent from the fields after the program name, which may hold a space and a parenthesis of its own',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes.
             */
            const processes = join(folder.path, 'proc',);
            await writeProcess({
              folder: processes,
              pid: 300,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'node',
              parentPid: 200,
            },);
            expect(await parentOfProcess({
              processFolder: processes,
              pid: 300,
            },),).toBe(200,);
            await writeFile(
              join(
                processes,
                '300',
                'stat',
              ),
              '300 (a name with a space and a ) in it) S 201\n',
            );
            expect(await parentOfProcess({
              processFolder: processes,
              pid: 300,
            },),).toBe(201,);
          },
        },),
        it({
          name: 'names no parent for a record that holds none, for the first process, and for a process the folder does not hold',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes.
             */
            const processes = join(folder.path, 'proc',);
            await mkdir(join(processes, '300',), { recursive: true, },);
            await writeFile(join(
              processes,
              '300',
              'stat',
            ), 'not a record the kernel writes\n',);
            await mkdir(join(processes, '301',), { recursive: true, },);
            // The first process, which the kernel names no parent for.
            await writeFile(join(
              processes,
              '301',
              'stat',
            ), '301 (init) S 0\n',);
            expect(await parentOfProcess({
              processFolder: processes,
              pid: 300,
            },),).toBe(NO_PARENT_RECORD,);
            expect(await parentOfProcess({
              processFolder: processes,
              pid: 301,
            },),).toBe(NO_PARENT_RECORD,);
            expect(await parentOfProcess({
              processFolder: processes,
              pid: 404,
            },),).toBe(NO_PARENT_RECORD,);
          },
        },),
        it({
          name: 'names no parent for a record whose read answered ESRCH, and hands back a read that failed for another reason',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes.
             */
            const processes = join(folder.path, 'proc',);
            await writeProcess({
              folder: processes,
              pid: 300,
              cgroup: aScopeOfItsOwn(),
              worksIn: aWorktree(),
              command: 'node',
              parentPid: 200,
            },);
            // The record of a process the kernel released between the folder being listed and the record being read.
            expect(await parentOfProcess({
              processFolder: processes,
              pid: 300,
              reads: readsRefusing({
                read: 'text',
                suffix: '/300/stat',
                thrown: systemCallError({ code: 'ESRCH', syscall: 'read', },),
              },),
            },),).toBe(NO_PARENT_RECORD,);
            /**
             A read that failed for a reason that names no ended process.
             */
            const refused = systemCallError({ code: 'EIO', syscall: 'read', },);
            /**
             What the read threw, when it threw.
             */
            let thrown: unknown;
            try {
              await parentOfProcess({
                processFolder: processes,
                pid: 300,
                reads: readsRefusing({
                  read: 'text',
                  suffix: '/300/stat',
                  thrown: refused,
                },),
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBe(refused,);
          },
        },),
      ],
    },),
    describe({
      name: wakeMessageOf.name,
      children: [
        it({
          name: 'names every process that ended, says the driver watched the process table, and asks for the agent to go on',
          fn: async () => {
            /**
             The lines that named the work when the driver began to wait.
             */
            const work = ['proc_7adb (native-build-2) 486667 systemd-run --user --scope', '101 bash',];
            expect(wakeMessageOf({ work, },),).toContain('proc_7adb (native-build-2) 486667 systemd-run --user --scope',);
            expect(wakeMessageOf({ work, },),).toContain('- 101 bash',);
            expect(wakeMessageOf({ work, },),).toContain('`process` tool',);
            expect(wakeMessageOf({ work, },),).toContain('continue your task',);
          },
        },),
      ],
    },),
  ],
},);
