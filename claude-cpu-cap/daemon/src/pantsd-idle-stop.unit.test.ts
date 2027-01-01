import {
  mkdir,
  mkdtempDisposable,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  PANTSD_IDLE_MS,
  pantsdIsBusy,
  parseTcpTable,
  readProcessTable,
  socketInodesOf,
  stopIdlePantsDaemons,
  tcpRowsOf,
} from '../dist/final/node/index.mjs';
import {
  recordingEnding,
  recordingLogger,
  writeProcess,
} from './test-fixture.ts';

/**
 Process id of the daemon a control writes.
 */
const DAEMON_PID = 4_200;

/**
 Start ticks of that daemon.
 */
const DAEMON_START_TICKS = 99_000_000;

/**
 Inode of the daemon's listening socket.
 */
const LISTEN_INODE = 1_001;

/**
 Inode of the daemon's accepted client socket.
 */
const CLIENT_INODE = 1_002;

/**
 Time the first pass reads.
 */
const FIRST_NOW = 1_700_000_000_000;

/**
 Interval the recording ending uses; no control waits for it.
 */
const TEST_INTERVAL_MS = 20;

/**
 Fixture checkout folder the daemon's working directory link points to.
 */
const FIXTURE_CHECKOUT = join(scratchRoot(), 'claude-cpu-cap-checkout-home',);

/**
 TCP table header, the shape `/proc/<pid>/net/tcp` reports.
 */
const TCP_HEADER = '  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n';

/**
 One socket row for the daemon's TCP table.

 @param inode - socket inode

 @param state - two-character kernel state

 @returns one table row
 */
function tcpRow(inode: number, state: string,): string {
  return `   0: 0100007F:A093 00000000:0000 ${state} 00000000:00000000 00:00000000 00000000 0 0 ${String(inode,)} 1 0 0 10 0\n`;
}

/**
 Creates a disposable fixture root with an empty proc tree.

 @returns root and disposer
 */
async function makeRoot(): Promise<Readonly<{
  root: string;
  [Symbol.asyncDispose]: () => Promise<void>;
}>> {
  /**
   Disposable directory of this control.
   */
  const directory = await mkdtempDisposable(join(scratchRoot(), 'pantsd-idle-stop-',),);
  await mkdir(join(directory.path, 'proc',), { recursive: true, },);
  await writeFile(join(directory.path, 'proc', 'uptime',), '1000000.00 0.00\n',);
  return {
    root: directory.path,
    [Symbol.asyncDispose]: async function remove(): Promise<void> {
      await directory[Symbol.asyncDispose]();
    },
  };
}

/**
 Writes a fixture proc root with one Pants daemon and the chosen sockets and children.

 @param root - fixture root

 @param tcp - TCP table rows; defaults to the listener only

 @param sockets - socket inodes the daemon's descriptor links hold

 @param child - whether a child process also exists

 @param cwd - working directory link target

 @returns path of the fixture proc root
 */
async function writeDaemon({
  root,
  tcp = tcpRow(LISTEN_INODE, '0A',),
  sockets = [LISTEN_INODE,],
  child = false,
  cwd = FIXTURE_CHECKOUT,
}: Readonly<{
  root: string;
  tcp?: string;
  sockets?: readonly number[];
  child?: boolean;
  cwd?: string;
}>): Promise<string> {
  /**
   Proc root of the fixture.
   */
  const procRoot = join(root, 'proc',);
  await writeProcess({
    root,
    pid: DAEMON_PID,
    comm: 'pantsd [/work]',
    parentPid: 1,
    startTicks: DAEMON_START_TICKS,
    residentKb: 150_000,
    cgroupLeaf: 'app.slice',
  },);
  /**
   Descriptor directory of the daemon.
   */
  const fdDir = join(procRoot, String(DAEMON_PID,), 'fd',);
  await mkdir(fdDir, { recursive: true, },);
  await Promise.all(sockets.map(function writeFd(inode, index,): Promise<void> {
    return symlink(`socket:[${String(inode,)}]`, join(fdDir, String(index + 3,),),);
  },),);
  await mkdir(join(procRoot, String(DAEMON_PID,), 'net',), { recursive: true, },);
  await writeFile(join(procRoot, String(DAEMON_PID,), 'net', 'tcp',), `${TCP_HEADER}${tcp}`,);
  await symlink(cwd, join(procRoot, String(DAEMON_PID,), 'cwd',),);
  if (child) {
    await writeProcess({
      root,
      pid: DAEMON_PID + 1,
      comm: 'bash',
      parentPid: DAEMON_PID,
      startTicks: DAEMON_START_TICKS + 10,
      residentKb: 1_000,
      cgroupLeaf: 'app.slice',
    },);
  }
  return procRoot;
}

await describe({
  name: '',
  children: [
    describe({
      name: parseTcpTable.name,
      children: [
        it({
          name: 'reads inode and state from the kernel table and skips header and malformed rows',
          fn: async function parsesTcp() {
            /**
             Rows read from the fixture table.
             */
            const rows = parseTcpTable({ text: `${TCP_HEADER}${tcpRow(LISTEN_INODE, '0A',)}${tcpRow(CLIENT_INODE, '01',)}not a row\n0: 1 2 3 4 5 6 7 8 x\n`, },);
            expect(rows,).toEqual([
              { inode: LISTEN_INODE, state: '0A', },
              { inode: CLIENT_INODE, state: '01', },
            ],);
          },
        },),
      ],
    },),
    describe({
      name: socketInodesOf.name,
      children: [
        it({
          name: 'reads socket links and leaves out non-socket descriptors',
          fn: async function readsSockets() {
            await using fixture = await makeRoot();
            /**
             Proc root of this fixture.
             */
            const procRoot = await writeDaemon({ root: fixture.root, sockets: [LISTEN_INODE, CLIENT_INODE,], },);
            await symlink('/dev/null', join(procRoot, String(DAEMON_PID,), 'fd', '9',),);
            expect(await socketInodesOf({ procRoot, pid: DAEMON_PID, },),).toEqual([LISTEN_INODE, CLIENT_INODE,],);
            expect(await socketInodesOf({ procRoot, pid: 99_999, },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: tcpRowsOf.name,
      children: [
        it({
          name: 'reads tcp and tcp6 and says unreadable only when neither table can be read',
          fn: async function readsTcpTables() {
            await using fixture = await makeRoot();
            /**
             Proc root of this fixture.
             */
            const procRoot = await writeDaemon({ root: fixture.root, },);
            expect(await tcpRowsOf({ procRoot, pid: DAEMON_PID, },),).toEqual({
              state: 'read',
              rows: [{ inode: LISTEN_INODE, state: '0A', },],
            },);
            await writeFile(join(procRoot, String(DAEMON_PID,), 'net', 'tcp6',), `${TCP_HEADER}${tcpRow(CLIENT_INODE, '01',)}`,);
            expect(await tcpRowsOf({ procRoot, pid: DAEMON_PID, },),).toEqual({
              state: 'read',
              rows: [
                { inode: LISTEN_INODE, state: '0A', },
                { inode: CLIENT_INODE, state: '01', },
              ],
            },);
            await rm(join(procRoot, String(DAEMON_PID,), 'net',), { recursive: true, },);
            expect(await tcpRowsOf({ procRoot, pid: DAEMON_PID, },),).toEqual({ state: 'unreadable', },);
          },
        },),
      ],
    },),
    describe({
      name: pantsdIsBusy.name,
      children: [
        it({
          name: 'is idle for a listener alone and busy for a child, a connected client or unreadable sockets',
          fn: async function judgesBusy() {
            await using fixture = await makeRoot();
            /**
             Proc root of the listener-only fixture.
             */
            const procRoot = await writeDaemon({ root: fixture.root, },);
            /**
             Process table of the listener-only fixture.
             */
            const table = await readProcessTable({ procRoot, },);
            /**
             The daemon's entry in that table.
             */
            const entry = table.processes.get(DAEMON_PID,);
            if (entry === undefined) throw new Error('the fixture daemon is not in the process table',);
            expect(await pantsdIsBusy({ table, entry, procRoot, },),).toBe(false,);
            await using clientFixture = await makeRoot();
            /**
             Proc root of the client-socket fixture.
             */
            const clientProcRoot = await writeDaemon({
              root: clientFixture.root,
              sockets: [LISTEN_INODE, CLIENT_INODE,],
              tcp: `${tcpRow(LISTEN_INODE, '0A',)}${tcpRow(CLIENT_INODE, '01',)}`,
            },);
            /**
             Process table of the client-socket fixture.
             */
            const clientTable = await readProcessTable({ procRoot: clientProcRoot, },);
            /**
             The daemon's entry in that table.
             */
            const clientEntry = clientTable.processes.get(DAEMON_PID,);
            if (clientEntry === undefined) throw new Error('the fixture daemon is not in the process table',);
            expect(await pantsdIsBusy({ table: clientTable, entry: clientEntry, procRoot: clientProcRoot, },),).toBe(true,);
            await using childFixture = await makeRoot();
            /**
             Proc root of the child fixture.
             */
            const childProcRoot = await writeDaemon({ root: childFixture.root, child: true, },);
            /**
             Process table of the child fixture.
             */
            const childTable = await readProcessTable({ procRoot: childProcRoot, },);
            /**
             The daemon's entry in that table.
             */
            const childEntry = childTable.processes.get(DAEMON_PID,);
            if (childEntry === undefined) throw new Error('the fixture daemon is not in the process table',);
            expect(await pantsdIsBusy({ table: childTable, entry: childEntry, procRoot: childProcRoot, },),).toBe(true,);
            await rm(join(clientProcRoot, String(DAEMON_PID,), 'fd',), { recursive: true, },);
            expect(await pantsdIsBusy({ table: clientTable, entry: clientEntry, procRoot: clientProcRoot, },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: stopIdlePantsDaemons.name,
      children: [
        it({
          name: 'records idle time and ends the daemon after ten idle minutes, naming its checkout in the line',
          fn: async function stopsAfterIdle() {
            await using fixture = await makeRoot();
            /**
             Proc root of this fixture.
             */
            const procRoot = await writeDaemon({ root: fixture.root, },);
            /**
             Process table read once for both passes.
             */
            const table = await readProcessTable({ procRoot, },);
            /**
             Ending that records the signal instead of sending one.
             */
            const ending = recordingEnding({
              mode: 'end',
              intervalMs: TEST_INTERVAL_MS,
            },);
            /**
             Logger the pass writes to.
             */
            const l = recordingLogger();
            /**
             State after the first pass.
             */
            const first = await stopIdlePantsDaemons({ table, procRoot, state: {}, now: FIRST_NOW, ending, l, },);
            expect(ending.sent,).toEqual([],);
            expect(first,).toEqual({ [`${String(DAEMON_PID,)}:${String(DAEMON_START_TICKS,)}`]: FIRST_NOW, },);
            /**
             State after the second pass, at the idle threshold.
             */
            const second = await stopIdlePantsDaemons({ table, procRoot, state: first, now: FIRST_NOW + PANTSD_IDLE_MS, ending, l, },);
            expect(ending.sent,).toEqual([`SIGTERM ${String(DAEMON_PID,)}`,],);
            expect(second,).toEqual({},);
            expect(l.messages.info,).toContain(`[stopIdlePantsDaemons] PANTSD-IDLE-STOPPED pid=${String(DAEMON_PID,)} checkout=${FIXTURE_CHECKOUT} idle_ms=${String(PANTSD_IDLE_MS,)}`,);
          },
        },),
        it({
          name: 'a busy daemon resets its idle time and a refused or vanished signal logs the right line',
          fn: async function busyAndOutcomes() {
            await using fixture = await makeRoot();
            /**
             Proc root of the busy fixture.
             */
            const busyProcRoot = await writeDaemon({
              root: fixture.root,
              sockets: [LISTEN_INODE, CLIENT_INODE,],
              tcp: `${tcpRow(LISTEN_INODE, '0A',)}${tcpRow(CLIENT_INODE, '01',)}`,
            },);
            /**
             Process table of the busy fixture.
             */
            const busyTable = await readProcessTable({ procRoot: busyProcRoot, },);
            /**
             Ending that records any signal instead of sending one.
             */
            const busyEnding = recordingEnding({
              mode: 'end',
              intervalMs: TEST_INTERVAL_MS,
            },);
            /**
             Idle state naming the busy daemon's key.
             */
            const key = `${String(DAEMON_PID,)}:${String(DAEMON_START_TICKS,)}`;
            /**
             State after the busy pass.
             */
            const busyState = await stopIdlePantsDaemons({
              table: busyTable,
              procRoot: busyProcRoot,
              state: { [key]: FIRST_NOW - PANTSD_IDLE_MS, },
              now: FIRST_NOW,
              ending: busyEnding,
              l: recordingLogger(),
            },);
            expect(busyState,).toEqual({},);
            expect(busyEnding.sent,).toEqual([],);
            await using outcomeFixture = await makeRoot();
            /**
             Proc root of the outcome fixture.
             */
            const outcomeProcRoot = await writeDaemon({ root: outcomeFixture.root, },);
            /**
             Process table of the outcome fixture.
             */
            const outcomeTable = await readProcessTable({ procRoot: outcomeProcRoot, },);
            /**
             Logger of the refused signal pass.
             */
            const refusedLog = recordingLogger();
            /**
             State after a refused signal.
             */
            const refusedState = await stopIdlePantsDaemons({
              table: outcomeTable,
              procRoot: outcomeProcRoot,
              state: { [key]: FIRST_NOW - PANTSD_IDLE_MS, },
              now: FIRST_NOW,
              ending: {
                ...recordingEnding({
                  mode: 'end',
                  intervalMs: TEST_INTERVAL_MS,
                },),
                send: function refuse(): { state: 'refused'; reason: string; } {
                  return { state: 'refused', reason: 'Operation not permitted', };
                },
              },
              l: refusedLog,
            },);
            expect(refusedState,).toEqual({},);
            expect(refusedLog.messages.warn,).toContain(`[stopIdlePantsDaemons] PANTSD-IDLE-SIGNAL-REFUSED pid=${String(DAEMON_PID,)} checkout=${FIXTURE_CHECKOUT}: Operation not permitted`,);
            /**
             Logger of the vanished signal pass.
             */
            const goneLog = recordingLogger();
            /**
             State after a signal to a process that is gone.
             */
            const goneState = await stopIdlePantsDaemons({
              table: outcomeTable,
              procRoot: outcomeProcRoot,
              state: { [key]: FIRST_NOW - PANTSD_IDLE_MS, },
              now: FIRST_NOW,
              ending: {
                ...recordingEnding({
                  mode: 'end',
                  intervalMs: TEST_INTERVAL_MS,
                },),
                send: function gone(): { state: 'gone'; } {
                  return { state: 'gone', };
                },
              },
              l: goneLog,
            },);
            expect(goneState,).toEqual({},);
            expect(goneLog.messages.info,).toEqual([],);
            expect(goneLog.messages.warn,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
