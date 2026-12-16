import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  findByMostRecent,
  findCallingSession,
  SESSION_NOT_FOUND,
  walkProcessTreeFrom,
} from '../dist/final/node/index.mjs';
import {
  BY_PID_DIR,
  fakeIo,
  mappingJson,
  parseTestMapping,
} from './test-support.ts';

await describe({
  name: 'session-discovery traversal',
  children: [
    describe({
      name: walkProcessTreeFrom.name,
      children: [
        it({
          name: 'walks parents until a mapping is found',
          fn: async function testWalkProcessTree() {
            const mapping = await walkProcessTreeFrom({
              pid: 300,
              byPidDir: BY_PID_DIR,
              parseMapping: parseTestMapping,
              io: fakeIo({
                files: { [`${BY_PID_DIR}/200`]: mappingJson('session-200'), },
                mtimes: {},
                parents: new Map([
                  [300, 250,],
                  [250, 200,],
                ],),
              },),
            },);

            if (mapping === SESSION_NOT_FOUND)
              throw new Error('expected ancestor mapping',);
            expect(mapping.sessionId,).toBe('session-200',);
          },
        },),
        it({
          name: 'checks the PID 1 mapping at the root of a sandbox process tree',
          fn: async function testWalkProcessTreeFromPidOne() {
            /** Fake process tree rooted at PID 1 with a child process. */
            const io = fakeIo({
              files: { [`${BY_PID_DIR}/1`]: mappingJson('session-1'), },
              mtimes: {},
              parents: new Map([[300, 1,],],),
            },);
            const fromRoot = await walkProcessTreeFrom({
              pid: 1,
              byPidDir: BY_PID_DIR,
              parseMapping: parseTestMapping,
              io,
            },);
            const fromChild = await walkProcessTreeFrom({
              pid: 300,
              byPidDir: BY_PID_DIR,
              parseMapping: parseTestMapping,
              io,
            },);
            if ((fromRoot === SESSION_NOT_FOUND) || (fromChild === SESSION_NOT_FOUND))
              throw new Error('expected PID 1 mapping',);
            expect(fromRoot.sessionId,).toBe('session-1',);
            expect(fromChild.sessionId,).toBe('session-1',);
          },
        },),
      ],
    },),
    describe({
      name: findByMostRecent.name,
      children: [
        it({
          name: 'returns newest readable mapping',
          fn: async function testNewestMapping() {
            const mapping = await findByMostRecent({
              byPidDir: BY_PID_DIR,
              parseMapping: parseTestMapping,
              io: fakeIo({
                files: {
                  [`${BY_PID_DIR}/100`]: mappingJson('older'),
                  [`${BY_PID_DIR}/200`]: mappingJson('newer'),
                },
                mtimes: {
                  [`${BY_PID_DIR}/100`]: 1,
                  [`${BY_PID_DIR}/200`]: 2,
                },
                parents: new Map(),
              },),
            },);

            if (mapping === SESSION_NOT_FOUND)
              throw new Error('expected newest mapping',);
            expect(mapping.sessionId,).toBe('newer',);
          },
        },),
      ],
    },),
    describe({
      name: findCallingSession.name,
      children: [
        it({
          name: 'uses process tree before newest fallback',
          fn: async function testFindCallingSessionFromTree() {
            const mapping = await findCallingSession({
              startPid: 300,
              byPidDir: BY_PID_DIR,
              parseMapping: parseTestMapping,
              io: fakeIo({
                files: {
                  [`${BY_PID_DIR}/200`]: mappingJson('from-tree'),
                  [`${BY_PID_DIR}/500`]: mappingJson('newest'),
                },
                mtimes: {
                  [`${BY_PID_DIR}/200`]: 1,
                  [`${BY_PID_DIR}/500`]: 2,
                },
                parents: new Map([[300, 200,],],),
              },),
            },);

            if (mapping === SESSION_NOT_FOUND)
              throw new Error('expected tree mapping',);
            expect(mapping.sessionId,).toBe('from-tree',);
          },
        },),
        it({
          name: 'falls back to newest mapping when tree lookup fails',
          fn: async function testFindCallingSessionFallback() {
            const mapping = await findCallingSession({
              startPid: 300,
              byPidDir: BY_PID_DIR,
              parseMapping: parseTestMapping,
              io: fakeIo({
                files: { [`${BY_PID_DIR}/500`]: mappingJson('newest'), },
                mtimes: { [`${BY_PID_DIR}/500`]: 2, },
                parents: new Map(),
              },),
            },);

            if (mapping === SESSION_NOT_FOUND)
              throw new Error('expected fallback mapping',);
            expect(mapping.sessionId,).toBe('newest',);
          },
        },),
        it({
          name: 'uses the PID 1 mapping before falling back to a newer mapping',
          fn: async function testFindCallingSessionFromPidOne() {
            const mapping = await findCallingSession({
              startPid: 1,
              byPidDir: BY_PID_DIR,
              parseMapping: parseTestMapping,
              io: fakeIo({
                files: {
                  [`${BY_PID_DIR}/1`]: mappingJson('from-pid-one'),
                  [`${BY_PID_DIR}/500`]: mappingJson('newest'),
                },
                mtimes: {
                  [`${BY_PID_DIR}/1`]: 1,
                  [`${BY_PID_DIR}/500`]: 2,
                },
                parents: new Map(),
              },),
            },);

            if (mapping === SESSION_NOT_FOUND)
              throw new Error('expected PID 1 mapping',);
            expect(mapping.sessionId,).toBe('from-pid-one',);
          },
        },),
      ],
    },),
  ],
},);
