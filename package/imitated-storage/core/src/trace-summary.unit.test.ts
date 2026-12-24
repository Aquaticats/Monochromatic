/**
 Tests for what one start's calls add up to. The calls are made-up stand-ins.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  forcedFiles,
  opensOfFilesEndingIn,
  waitedOn,
} from './trace-summary.ts';
import type { Call, } from './trace.ts';

/**
 Calls of a main thread and of another one.
 */
const CALLS: readonly Call[] = [
  { thread: 'main', id: '1', name: 'openat', path: '/mnt/d/a.wav', atMs: 1_000, tookMs: 20, bytes: 0, },
  { thread: 'worker', id: '2', name: 'fsync', path: '/mnt/d/l-0123456789abcdef-1', atMs: 1_010, tookMs: 30, bytes: 0, },
  { thread: 'worker', id: '2', name: 'fdatasync', path: '/mnt/d/l-0123456789abcdef-2', atMs: 5_000, tookMs: 1, bytes: 0, },
];

await describe({
  name: '',
  children: [
    it({
      name: 'adds up what overlapped a wait, the longest call first',
      fn: async ({ expect, }) => {
        expect(waitedOn({ calls: CALLS, from: 1_005, to: 1_015, },),).toEqual({
          mainThreadMs: 20,
          mainThreadCalls: 1,
          longest: ['worker fsync /mnt/d/l-0123456789abcdef-1 30 ms', 'main openat /mnt/d/a.wav 20 ms',],
        },);
      },
    },),
    it({
      name: 'counts forced files without the device identifier, and opened files of one ending',
      fn: async ({ expect, }) => {
        expect(forcedFiles(CALLS,),).toEqual({ 'worker /mnt/d/l-<device>': 2, },);
        expect(opensOfFilesEndingIn({ calls: CALLS, ending: '.wav', },),).toBe(1,);
      },
    },),
  ],
},);
