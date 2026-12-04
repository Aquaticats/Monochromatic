import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  ageSecondsOf,
  descendantsOf,
  isClaudeSession,
  mibOf,
  readProcess,
  readProcessDetails,
  readProcessOrNothing,
  readProcessTable,
  statPartsOf,
} from './process-table.ts';
import { NO_CONTROLLING_TERMINAL, } from './constants.ts';
import {
  FIXTURE_CONTROLLING_TERMINAL,
  makeHost,
  TOOL_CGROUP_LEAF,
  writeProcess,
  writeUptime,
} from './test-fixture.ts';

//region The fixture tree these controls read

/**
 Seconds since boot the fixture reports in these controls.
 */
const UPTIME_SECONDS = 1_000_000;

/**
 Process id of the session these controls write.
 */
const SESSION_PID = 40;

/**
 Process id of that session's child.
 */
const CHILD_PID = 41;

/**
 Process id of the child's own child.
 */
const GRANDCHILD_PID = 42;

/**
 Process id no fixture process holds, of a process that is simply not there.
 */
const ABSENT_PID = 999;

/**
 Resident memory each of the three fixture processes holds, in kB.
 */
const RESIDENT_KB = 100 * 1_024;

/**
 One `stat` line as the kernel writes it, with the fields after the program name: state first, the start time at field 22.

 @param pid - process id the line belongs to

 @param comm - program name between the parentheses

 @param parentPid - process id of the parent

 @param startTicks - start time in clock ticks since boot

 @returns the line, without a line ending
 */
function statLine({
  pid,
  comm,
  parentPid,
  startTicks,
}: Readonly<{
  pid: number;
  comm: string;
  parentPid: number;
  startTicks: number;
}>,): string {
  return `${String(pid,)} (${comm}) S ${String(parentPid,)} ${String(pid,)} ${String(pid,)} 0 -1 4194560 1 0 0 0 0 0 0 0 20 0 12 0 ${
    String(startTicks,)
  } 100 0`;
}

/**
 Writes one session, its child and its grandchild, so a walk has a tree to group.

 The session leads a POSIX session of its own, as a Claude Code process does; its child inherits that session and holds the
 session's terminal, the shape of a standing server; and the grandchild leads a session of its own with no terminal, the shape
 of a tool command and of a command hook.
 
 @param root - root of the fixture host
 */
async function writeTree({ root, }: Readonly<{ root: string }>,): Promise<void> {
  await writeUptime({
    root,
    seconds: UPTIME_SECONDS,
  },);
  await writeProcess({
    root,
    pid: SESSION_PID,
    comm: 'claude',
    parentPid: 1,
    startTicks: (UPTIME_SECONDS - 1_000) * 100,
    residentKb: RESIDENT_KB,
    cgroupLeaf: 'app-terminal.service',
    leadsOwnSession: true,
  },);
  await writeProcess({
    root,
    pid: CHILD_PID,
    comm: 'node',
    parentPid: SESSION_PID,
    startTicks: (UPTIME_SECONDS - 300) * 100,
    residentKb: 50 * 1_024,
    cgroupLeaf: 'app-terminal.service',
  },);
  await writeProcess({
    root,
    pid: GRANDCHILD_PID,
    comm: 'bash',
    parentPid: CHILD_PID,
    startTicks: (UPTIME_SECONDS - 30) * 100,
    residentKb: 40 * 1_024,
    cgroupLeaf: TOOL_CGROUP_LEAF,
    leadsOwnSession: true,
  },);
}

//endregion The fixture tree these controls read

await describe({
  name: 'process-table',
  children: [
    it({
      name: 'statPartsOf reads the name between its parentheses and the fields after it, even when the name holds either character',
      fn: async function statParts(): Promise<void> {
        /**
         A line whose program name holds both parentheses.
         */
        const odd = statPartsOf(statLine({
          pid: 4_242,
          comm: 'a (claude) name',
          parentPid: 1,
          startTicks: 900,
        },),);
        expect(odd.comm,).toBe('a (claude) name',);
        /**
         A plain line, whose fields the walk reads its parent and start time out of.
         */
        const plain = statPartsOf(statLine({
          pid: 4_242,
          comm: 'claude',
          parentPid: 1,
          startTicks: 900,
        },),);
        expect(plain.comm,).toBe('claude',);
        // The state is field 3, so it is the first field after the name; the parent is field 4 and the start is field 22.
        expect(plain.fields[0],).toBe('S',);
        expect(plain.fields[1],).toBe('1',);
        expect(plain.fields[19],).toBe('900',);
      },
    },),
    it({
      name: 'statPartsOf throws when the line holds no name between parentheses',
      fn: async function statLineWithoutName(): Promise<void> {
        expect(function withoutName(): unknown {
          return statPartsOf('no parentheses at all',);
        },).toThrow('holds no process name between parentheses',);
      },
    },),
    it({
      name: 'a walk groups every child under its parent, of every depth, and the table answers each process and its age',
      fn: async function walk(): Promise<void> {
        await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
        const { root, paths, } = host;
        await writeTree({ root, },);
        const table = await readProcessTable({ procRoot: paths.procRoot, },);
        expect(table.uptimeSeconds,).toBe(UPTIME_SECONDS,);
        // The three written processes; the fixture's meminfo and uptime files are not process directories.
        expect(table.processes.size,).toBe(3,);
        expect(table.childrenOf.get(SESSION_PID,),).toEqual([CHILD_PID,],);
        expect(descendantsOf({
          table,
          pid: SESSION_PID,
        },),).toHaveLength(2,);
        expect(descendantsOf({
          table,
          pid: GRANDCHILD_PID,
        },),).toEqual([],);
        expect(table.processes.get(CHILD_PID,)
          ?.comm,).toBe('node',);
        /**
         The child's own entry, which the age is read from.
         */
        const child = table.processes.get(CHILD_PID,);
        if (child === undefined) throw new Error(`${String(CHILD_PID,)} is not in the table`,);
        expect(ageSecondsOf({
          table,
          entry: child,
        },),).toBe(300,);
        // The child inherits the session's own session and holds its terminal, the shape of a standing server.
        expect(child.sessionPid,).toBe(SESSION_PID,);
        expect(child.controllingTerminal,).toBe(FIXTURE_CONTROLLING_TERMINAL,);
        // The grandchild leads a session of its own with no terminal, the shape of a tool command and of a command hook.
        expect(table.processes.get(GRANDCHILD_PID,)
          ?.sessionPid,).toBe(GRANDCHILD_PID,);
        expect(table.processes.get(GRANDCHILD_PID,)
          ?.controllingTerminal,).toBe(NO_CONTROLLING_TERMINAL,);
        expect(mibOf(RESIDENT_KB,),).toBe(100,);
      },
    },),
    it({
      name: 'a process that ended between the listing and its read is left out, and one that is gone answers no entries',
      fn: async function processThatEnded(): Promise<void> {
        await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
        const { root, paths, } = host;
        await writeTree({ root, },);
        expect(await readProcessOrNothing({
          procRoot: paths.procRoot,
          pid: ABSENT_PID,
        },),).toEqual([],);
        expect(await readProcessOrNothing({
          procRoot: paths.procRoot,
          pid: CHILD_PID,
        },),).toHaveLength(1,);
        await expect(readProcess({
          procRoot: paths.procRoot,
          pid: ABSENT_PID,
        },),).rejects.toThrow('ended while the process table was read',);
      },
    },),
    it({
      name: 'the details of the descendants carry their memory, their cgroup path and their executable name',
      fn: async function details(): Promise<void> {
        await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
        const { root, paths, } = host;
        await writeTree({ root, },);
        const read = await readProcessDetails({
          procRoot: paths.procRoot,
          pids: [
            CHILD_PID,
            GRANDCHILD_PID,
            CHILD_PID,
          ],
        },);
        // The child is asked for twice and read once, because the walk reads each process once.
        expect(read.size,).toBe(2,);
        expect(read.get(CHILD_PID,)
          ?.residentKb,).toBe(50 * 1_024,);
        expect(read.get(GRANDCHILD_PID,)
          ?.cgroupPath,
        ).toBe(`/user.slice/user-1000.slice/user@1000.service/app.slice/${TOOL_CGROUP_LEAF}`,);
        // The fixture writes no `exe` link, so the executable's name is absent rather than wrong.
        expect(read.get(GRANDCHILD_PID,)
          ?.program,).toBe('',);
      },
    },),
    it({
      name: 'a session is told by the program name the kernel holds, and nothing else is',
      fn: async function sessions(): Promise<void> {
        expect(isClaudeSession({
          pid: SESSION_PID,
          parentPid: 1,
          comm: 'claude',
          startTicks: 1,
          sessionPid: SESSION_PID,
          controllingTerminal: NO_CONTROLLING_TERMINAL,
        },),).toBe(true,);
        expect(isClaudeSession({
          pid: CHILD_PID,
          parentPid: SESSION_PID,
          comm: 'node',
          startTicks: 1,
          sessionPid: SESSION_PID,
          controllingTerminal: FIXTURE_CONTROLLING_TERMINAL,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'a proc root that is not there at all is an error rather than an empty host',
      fn: async function missingRoot(): Promise<void> {
        await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
        await expect(readProcessTable({ procRoot: join(host.root, 'no-such-proc',), },),).rejects.toThrow('no-such-proc',);
      },
    },),
  ],
},);
