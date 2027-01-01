import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  desiredThreads,
  reconcileCap,
  MIN_THREADS,
  PERIOD_USEC,
  THREADS_LEFT_UNCAPPED,
} from '../dist/final/node/index.mjs';

import {
  makeHost,
  recordingLogger,
} from './test-fixture.ts';

/**
 Hardware threads of a host smaller than the one the watcher was written for, so a default that ignores the host's size
 shows.
 */
const SMALL_HOST_THREADS = 4;

await describe({
  name: 'cap',
  children: [
    describe({
      name: desiredThreads.name,
      children: [
        it({
          name: 'reads an integer inside the allowed range',
          fn: async function readsInteger() {
            /**
             Host whose cap file holds 28.
             */
            await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
            const { paths, } = host;
            expect(await desiredThreads({ capFile: paths.capFile, totalThreads: 32, l: recordingLogger(), },),).toBe(28,);
          },
        },),
        it({
          name: 'uses the default when the file is absent',
          fn: async function defaultsWhenAbsent() {
            /**
             Host with an unrelated cap file path.
             */
            await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
            const { root, } = host;
            expect(await desiredThreads({ capFile: `${root}/missing`, totalThreads: SMALL_HOST_THREADS, l: recordingLogger(), },),)
              .toBe(SMALL_HOST_THREADS - THREADS_LEFT_UNCAPPED,);
          },
        },),
        it({
          name: 'keeps the default at one thread or more on a host with none to spare',
          fn: async function keepsOneThread() {
            /**
             Host with an unrelated cap file path.
             */
            await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
            const { root, } = host;
            expect(await desiredThreads({ capFile: `${root}/missing`, totalThreads: MIN_THREADS, l: recordingLogger(), },),)
              .toBe(MIN_THREADS,);
          },
        },),
        it({
          name: 'uses the default and warns on zero, too many, or non-integer values',
          fn: async function warnsOnInvalid() {
            await Promise.all(['0', String(SMALL_HOST_THREADS + 1,), 'abc', '2.5',].map(async function checkBad(bad,) {
              /**
               Host whose cap file holds the bad value.
               */
              await using host = await makeHost({ threads: bad, cpuPressure: 0, },);
              const { paths, } = host;
              /**
               Recorder for this case.
               */
              const l = recordingLogger();
              expect(await desiredThreads({ capFile: paths.capFile, totalThreads: SMALL_HOST_THREADS, l, },),)
                .toBe(SMALL_HOST_THREADS - THREADS_LEFT_UNCAPPED,);
              expect(l.messages.warn[0],).toContain('CAP-FILE-INVALID',);
            },),);
          },
        },),
      ],
    },),
    describe({
      name: reconcileCap.name,
      children: [
        it({
          name: 'writes the quota into cpu.max and logs CAP-APPLIED when it differs',
          fn: async function appliesQuota() {
            /**
             Host whose cgroup starts unlimited.
             */
            await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
            const { paths, } = host;
            /**
             Recorder for the logged lines.
             */
            const l = recordingLogger();
            expect(await reconcileCap({ capFile: paths.capFile, cgroupFile: paths.cgroupFile, totalThreads: 32, l, },),)
              .toEqual({ threads: 28, applied: true, },);
            expect(await readFile(paths.cgroupFile, 'utf8',),).toBe(`${28 * PERIOD_USEC} ${PERIOD_USEC}`,);
            expect(l.messages.info[0],).toContain('CAP-APPLIED',);
          },
        },),
        it({
          name: 'leaves cpu.max alone when it already holds the wanted quota',
          fn: async function leavesEqual() {
            /**
             Host whose cgroup already holds the quota.
             */
            await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
            const { paths, } = host;
            await writeFile(paths.cgroupFile, `${28 * PERIOD_USEC} ${PERIOD_USEC}\n`,);
            /**
             Recorder for the logged lines.
             */
            const l = recordingLogger();
            expect(await reconcileCap({ capFile: paths.capFile, cgroupFile: paths.cgroupFile, totalThreads: 32, l, },),)
              .toEqual({ threads: 28, applied: false, },);
            expect(l.messages.info,).toEqual([],);
          },
        },),
        it({
          name: 'does nothing when the cgroup does not exist yet',
          fn: async function absentCgroup() {
            /**
             Host with a cgroup path that does not exist.
             */
            await using host = await makeHost({ threads: '28', cpuPressure: 0, },);
            const { root, paths, } = host;
            expect(await reconcileCap({ capFile: paths.capFile, cgroupFile: `${root}/no-cgroup/cpu.max`, totalThreads: 32, l: recordingLogger(), },),)
              .toEqual({ threads: 28, applied: false, },);
          },
        },),
      ],
    },),
  ],
},);
